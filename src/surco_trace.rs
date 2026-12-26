//! Scripted input and per-frame timing for demo runs. Never built into the
//! distributed program: the module only exists with the `demo` feature.
//!
//! `SURCO_WHEEL` picks the gesture (`mouse`, `touchpad`, `none`),
//! `SURCO_NEXT_MS` skips to the next song at that interval, and
//! `SURCO_BASELINE` bypasses Surco's wheel filter.
use egui::{Event, MouseWheelUnit, RawInput, TouchPhase};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gesture {
    None,
    Mouse,
    Touchpad,
}

#[derive(Clone, Default)]
struct Frame {
    /// Seconds since the trace began, as drawing starts.
    at: f64,
    /// The same moment on the system's clock, to match other recordings.
    clock: f64,
    /// Time spent laying out and painting the interface, in milliseconds.
    ui_ms: f32,
    /// eframe's own measure of the previous frame, without the wait for vsync.
    cpu_ms: f32,
    scrolled: f32,
    /// Everything the scripted device has asked for so far, in lines.
    asked: f32,
}

#[derive(Clone)]
pub struct Trace {
    start: Instant,
    gesture: Gesture,
    pub baseline: bool,
    next_every: Option<Duration>,
    skips: u32,
    tick: u32,
    asked: f32,
    drawing: Option<Instant>,
    frames: Vec<Frame>,
    /// The pause before this frame, and before the previous one.
    waited: Duration,
    previous: Duration,
}

/// Lines the scripted touchpad has moved by `t`: two-second swipes that slow
/// down like Windows' inertia, two downwards and then two upwards.
fn swipe(t: f32) -> f32 {
    const TRAVEL: f32 = 14.0;
    let whole = (t / 2.0).floor();
    let sign = |n: f32| {
        if (n as i32 / 2) % 2 == 0 { -1.0 } else { 1.0 }
    };
    let done: f32 = (0..whole as i32).map(|n| sign(n as f32) * TRAVEL).sum();
    let part = 1.0 - (1.0 - t / 2.0 + whole).powi(3);
    done + sign(whole) * TRAVEL * part
}

impl Trace {
    pub fn from_env() -> Option<Self> {
        let gesture = match std::env::var("SURCO_WHEEL").ok().as_deref() {
            Some("touchpad") => Gesture::Touchpad,
            Some("none") => Gesture::None,
            Some(_) => Gesture::Mouse,
            None => return None,
        };
        Some(Self {
            start: Instant::now(),
            gesture,
            baseline: std::env::var_os("SURCO_BASELINE").is_some(),
            next_every: std::env::var("SURCO_NEXT_MS")
                .ok()
                .and_then(|ms| ms.parse().ok())
                .map(Duration::from_millis),
            skips: 0,
            tick: 0,
            asked: 0.0,
            drawing: None,
            frames: Vec::with_capacity(4096),
            waited: Duration::ZERO,
            previous: Duration::ZERO,
        })
    }

    /// Adds what the scripted device sends by now, shaped like winit's
    /// Windows events: whole lines for a wheel, fractions for a touchpad.
    pub fn input(&mut self, ctx: &egui::Context, raw: &mut RawInput) {
        raw.focused = true;
        let elapsed = self.start.elapsed().as_secs_f32();
        let mut send = |lines: f32| {
            self.asked += lines;
            let at = ctx.content_rect().center();
            raw.events.push(Event::PointerMoved(at));
            raw.events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: egui::vec2(0.0, lines),
                phase: TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
                source: egui::MouseWheelSource::Unknown,
            });
        };
        match self.gesture {
            Gesture::None => {}
            Gesture::Mouse => {
                let tick = (elapsed * 12.0) as u32;
                if tick > self.tick {
                    self.tick = tick;
                    send(if (tick / 22).is_multiple_of(2) {
                        -1.0
                    } else {
                        1.0
                    });
                }
            }
            Gesture::Touchpad => {
                // Precision touchpads report about 125 times a second, in
                // units of 1/120 of a line.
                let tick = (elapsed * 125.0) as u32;
                for n in self.tick..tick {
                    let units = |n: u32| (swipe(n as f32 / 125.0) * 120.0).round();
                    let moved = units(n + 1) - units(n);
                    if moved != 0.0 {
                        send(moved / 120.0);
                    }
                }
                self.tick = tick;
            }
        }
    }

    /// Whether the next song is due.
    pub fn skip_due(&mut self) -> bool {
        let Some(every) = self.next_every else {
            return false;
        };
        let due = (self.start.elapsed().as_millis() / every.as_millis().max(1)) as u32;
        std::mem::replace(&mut self.skips, due) < due
    }

    pub fn repaint(&self, ctx: &egui::Context) {
        if self.gesture == Gesture::Mouse {
            // The wheel filter has to ask for its own frames.
            ctx.request_repaint_after(Duration::from_millis(82));
        } else {
            ctx.request_repaint();
        }
    }

    /// The pause before this frame, which eframe counts as its own work.
    pub fn waited(&mut self, pause: Duration) {
        self.waited = pause;
    }

    pub fn begin(&mut self, cpu_seconds: Option<f32>) {
        let before = std::mem::replace(&mut self.previous, self.waited);
        self.drawing = Some(Instant::now());
        self.frames.push(Frame {
            at: self.start.elapsed().as_secs_f64(),
            clock: clock(),
            cpu_ms: (cpu_seconds.unwrap_or_default() - before.as_secs_f32()) * 1000.0,
            asked: self.asked,
            ..Frame::default()
        });
    }

    pub fn end(&mut self, scrolled: Option<f32>) {
        if let (Some(began), Some(frame)) = (self.drawing.take(), self.frames.last_mut()) {
            frame.ui_ms = began.elapsed().as_secs_f32() * 1000.0;
            frame.scrolled = scrolled.unwrap_or_default();
        }
    }

    pub fn csv(&self) -> String {
        let mut out = String::from("at,clock,ui_ms,cpu_ms,scrolled,asked\n");
        for f in &self.frames {
            out.push_str(&format!(
                "{:.6},{:.6},{:.3},{:.3},{:.3},{:.4}\n",
                f.at, f.clock, f.ui_ms, f.cpu_ms, f.scrolled, f.asked
            ));
        }
        out
    }
}

/// Seconds on the clock the compositor's own timestamps use.
#[cfg(windows)]
fn clock() -> f64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn QueryPerformanceCounter(count: *mut i64) -> i32;
        fn QueryPerformanceFrequency(count: *mut i64) -> i32;
    }
    let (mut count, mut frequency) = (0i64, 1i64);
    // SAFETY: each writes one integer; neither fails since Windows XP.
    unsafe {
        QueryPerformanceCounter(&mut count);
        QueryPerformanceFrequency(&mut frequency);
    }
    count as f64 / frequency as f64
}

#[cfg(not(windows))]
fn clock() -> f64 {
    0.0
}

//! Windows mouse wheel: integrate each detent over a short time interval.
//! Point-based input and zoom pass through unchanged.
//!
//! winit reports Windows touchpads in lines too, as fractions of a detent.
//! Those already follow the finger, so they are only spread over a few
//! frames, enough to even out reports that fall between two of them.
use egui::{Event, MouseWheelUnit, RawInput, TouchPhase, Vec2};
use std::time::{Duration, Instant};

const DURATION: f32 = 0.166;
/// How long a touchpad's small steps are spread over.
const FINE_DURATION: f32 = 0.032;
/// A swipe can send a whole line among its fractions: it is still a
/// touchpad for this long after the last fraction.
const FINE_HOLD: Duration = Duration::from_millis(250);

struct Pulse {
    delta: Vec2,
    progress: f32,
    duration: f32,
}

/// Whether a line delta is finer than a wheel's detents.
fn is_fine(lines: Vec2) -> bool {
    (lines - lines.round()).abs().max_elem() > 0.001
}

#[derive(Default)]
pub struct Wheel {
    last: Option<Instant>,
    pulses: Vec<Pulse>,
    fine_at: Option<Instant>,
    modifiers: egui::Modifiers,
}

fn curve(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    // Some initial velocity gives immediate feedback; zero velocity at rest.
    t * (0.60 + t * (1.80 - 1.40 * t))
}

impl Wheel {
    fn advance(&mut self, input: Vec2, duration: f32, dt: f32) -> Vec2 {
        if input != Vec2::ZERO {
            self.pulses.retain(|pulse| pulse.delta.dot(input) > 0.0);
            self.pulses.push(Pulse {
                delta: input,
                progress: 0.0,
                duration,
            });
        }
        let mut delta = Vec2::ZERO;
        self.pulses.retain_mut(|pulse| {
            let old = pulse.progress;
            pulse.progress = (old + dt / pulse.duration).min(1.0);
            delta += pulse.delta * (curve(pulse.progress) - curve(old));
            pulse.progress < 1.0
        });
        delta
    }

    pub fn filter(
        &mut self,
        ctx: &egui::Context,
        raw: &mut RawInput,
        hz: u32,
        reduced: bool,
        mode: u8,
    ) {
        if !cfg!(windows)
            || reduced
            || mode == 0
            || !raw.focused
            || raw.events.iter().any(|e| match e {
                Event::PointerButton { pressed: true, .. }
                | Event::PointerGone
                | Event::WindowFocused(false) => true,
                Event::MouseWheel {
                    unit, modifiers, ..
                } => *unit != MouseWheelUnit::Line || modifiers.ctrl || modifiers.command,
                _ => false,
            })
        {
            self.pulses.clear();
            self.last = None;
            return;
        }
        let step = ctx.options(|o| o.input_options.line_scroll_speed);
        let mut input = Vec2::ZERO;
        let mut fine = false;
        raw.events.retain(|e| {
            if let Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta,
                phase: TouchPhase::Move,
                modifiers,
                ..
            } = e
            {
                if self.modifiers.shift != modifiers.shift {
                    self.pulses.clear();
                }
                self.modifiers = *modifiers;
                fine |= is_fine(*delta);
                input += *delta * step;
                return false;
            }
            true
        });
        if input == Vec2::ZERO && self.pulses.is_empty() {
            self.last = None;
            return;
        }
        let now = Instant::now();
        if fine {
            self.fine_at = Some(now);
        }
        let duration = if self
            .fine_at
            .is_some_and(|at| now.duration_since(at) < FINE_HOLD)
        {
            FINE_DURATION
        } else if mode == 2 {
            DURATION / 1.48
        } else {
            DURATION
        };
        let initial = 1.0 / (if hz == 0 { 144 } else { hz.clamp(45, 480) }) as f32;
        let elapsed = self
            .last
            .replace(now)
            .map_or(initial, |t| now.duration_since(t).as_secs_f32());
        if elapsed > 0.18 {
            self.pulses.clear();
        }
        let dt = if self.pulses.is_empty() {
            initial
        } else {
            elapsed.min(0.035)
        };
        let movement = self.advance(input, duration, dt);
        // egui filters coarse Point events again. Feed a single frame's
        // integral in small pieces so it doesn't accumulate a second tail.
        let parts = (movement.length() / 7.5).ceil().clamp(1.0, 128.0) as usize;
        if movement != Vec2::ZERO {
            raw.events.extend((0..parts).map(|_| Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: movement / parts as f32,
                phase: TouchPhase::Move,
                modifiers: self.modifiers,
                source: egui::MouseWheelSource::Unknown,
            }));
        }
        if !self.pulses.is_empty() {
            ctx.request_repaint();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_preserves_distance_without_idle_repaints() {
        for hz in [60, 120, 144, 165, 240] {
            let mut wheel = Wheel::default();
            let mut sum = 0.0;
            for i in 0..hz {
                let step = wheel.advance(
                    egui::vec2(0., if i == 0 || i == 3 { 100. } else { 0. }),
                    DURATION,
                    1. / hz as f32,
                );
                assert!(step.y >= -0.001);
                sum += step.y;
            }
            assert!((sum - 200.).abs() < 0.01);
            assert!(wheel.pulses.is_empty());
        }
    }
    #[test]
    fn reversing_cancels_momentum_immediately() {
        let mut w = Wheel::default();
        w.advance(egui::vec2(0., 300.), DURATION, 0.007);
        assert!(w.advance(egui::vec2(0., -100.), DURATION, 0.007).y < 0.);
    }

    fn lines(ctx: &egui::Context, wheel: &mut Wheel, delta: f32) -> f32 {
        let mut raw = RawInput {
            focused: true,
            events: vec![Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: egui::vec2(0.0, delta),
                phase: TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
                source: egui::MouseWheelSource::Unknown,
            }],
            ..Default::default()
        };
        wheel.filter(ctx, &mut raw, 144, false, 1);
        wheel.pulses.last().map_or(0.0, |pulse| pulse.duration)
    }

    #[cfg(windows)]
    #[test]
    fn a_touchpad_keeps_up_with_the_finger_and_a_wheel_stays_smooth() {
        let ctx = egui::Context::default();
        assert_eq!(lines(&ctx, &mut Wheel::default(), 1.0), DURATION);
        assert_eq!(lines(&ctx, &mut Wheel::default(), -3.0), DURATION);
        let mut touchpad = Wheel::default();
        assert_eq!(lines(&ctx, &mut touchpad, 0.125), FINE_DURATION);
        // A whole line in the middle of a swipe is no wheel detent.
        assert_eq!(lines(&ctx, &mut touchpad, 1.0), FINE_DURATION);
    }
}

//! The full-screen visuals: a journey through many abstract designs, in the
//! cover's colours, that moves with the drums, the bass and the noise.
//!
//! The graphics card does the drawing (`src/voyage/*`). This file decides
//! where the journey is, tells the card, and puts the picture on screen.
use crate::app::App;
use crate::model::Action;
use crate::surco_ear::{BANDS, Pace};
use crate::surco_gesture::Gestures;
use crate::surco_listen::{Heard, Listener};
use crate::theme::{self, Icon};
use eframe::egui_glow::{CallbackFn, Painter};
use eframe::glow::{self, HasContext};
use egui::{Color32, Rect, Ui, vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// How a design is drawn.
#[derive(Clone, Copy)]
enum Kind {
    /// By a program of its own, point by point. The number says how much of a
    /// body its lights and darks get; 0 for one that has its own.
    Scene(&'static str, f32),
    /// As a sculpture of many small faces, lit and with shadows.
    Solid(Solid),
    /// As trails of light in space: which paths they take.
    Ribbons(i32),
}

#[derive(Clone, Copy)]
struct Solid {
    source: &'static str,
    /// Steps along and across each part, and how many parts.
    grid: [i32; 3],
    /// How far it reaches, how far the eye stands, how much that looks down
    /// and how much it wanders.
    view: [f32; 4],
}

impl Solid {
    /// The grid its shadow is drawn from: a fine one can do with less.
    fn coarse(&self) -> [i32; 3] {
        match self.grid {
            [along, across, 1] if across > 300 => [along / 2, across / 2, 1],
            [along, across, parts] if across <= 4 && along > 300 => [along / 2, across, parts],
            [along, across, parts] if parts > 20_000 => [along, across, parts / 2],
            grid => grid,
        }
    }
}

struct Design {
    name: &'static str,
    kind: Kind,
    /// The music it is for, from calm (0) to nothing but noise (1).
    mood: f32,
    /// What it leaves behind: how many seconds that lasts, how it grows,
    /// turns and drifts, whether it adds up, how bright it is, and how much
    /// sky shows behind it all.
    wake: [f32; 7],
}

const fn design(name: &'static str, kind: Kind, mood: f32, wake: [f32; 7]) -> Design {
    Design {
        name,
        kind,
        mood,
        wake,
    }
}

macro_rules! scene {
    ($name:literal) => {
        scene!($name, 0.0)
    };
    ($name:literal, $deep:literal) => {
        Kind::Scene(
            include_str!(concat!("../voyage/scenes/", $name, ".frag")),
            $deep,
        )
    };
}

macro_rules! solid {
    ($name:literal, $grid:expr, $view:expr) => {
        Kind::Solid(Solid {
            source: include_str!(concat!("../voyage/solids/", $name, ".glsl")),
            grid: $grid,
            view: $view,
        })
    };
}

// `work/taller.py` reads these lines too: one design a line.
#[rustfmt::skip]
const DESIGNS: [Design; 26] = [
    design("plumes", scene!("plumes"), 0.70, [0.06, 0.0, 0.0, 0.0, 0.0, 0.05, 0.0]),
    design("vault", scene!("vault"), 0.60, [0.08, 0.0, 0.0, 0.0, 0.0, 0.06, 0.0]),
    design("mirror", scene!("mirror", 0.55), 0.45, [0.16, 0.35, 0.10, 0.0, 0.0, 0.25, 0.3]),
    design("whirl", scene!("whirl", 0.9), 0.65, [0.28, -0.2, 0.3, 0.0, 0.0, 0.4, 0.4]),
    design("storm", scene!("storm", 0.5), 1.00, [0.16, 0.3, 0.0, 1.5, 0.0, 0.25, 0.0]),
    design("ink", scene!("ink"), 0.15, [3.20, 0.05, 0.02, 2.2, 1.0, 1.0, 0.25]),
    design("oil", scene!("oil", 0.9), 0.28, [0.08, 0.0, 0.0, 0.3, 0.0, 0.1, 0.0]),
    design("mercury", scene!("mercury", 0.9), 0.30, [0.08, 0.0, 0.0, 0.0, 0.0, 0.1, 0.0]),
    design("marble", scene!("marble", 1.0), 0.45, [0.08, 0.0, 0.0, 0.2, 0.0, 0.1, 0.0]),
    design("strata", scene!("strata"), 0.35, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("rush", Kind::Ribbons(0), 0.75, [0.16, 0.6, 0.0, 0.0, 0.0, 0.3, 0.8]),
    design("wind", Kind::Ribbons(1), 0.80, [0.35, 0.0, 0.0, 0.4, 0.0, 0.35, 0.8]),
    design("ferro", solid!("ferro", [720, 552, 1], [5.4, 4.0, 1.28, 0.8]), 0.88, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("folds", solid!("folds", [860, 540, 1], [5.4, 4.0, 1.28, 0.6]), 0.12, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("columns", solid!("columns", [6, 4, 2576], [5.4, 4.0, 1.20, 0.9]), 0.75, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("rings", solid!("rings", [420, 12, 104], [4.4, 6.0, 0.55, 0.7]), 0.60, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("quill", solid!("quill", [420, 3, 104], [5.4, 4.0, 1.30, 0.6]), 0.25, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("scales", solid!("scales", [7, 4, 7644], [5.4, 3.8, 1.27, 0.8]), 0.58, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("slices", solid!("slices", [420, 4, 72], [4.6, 5.0, 0.35, 0.8]), 0.42, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("shell", solid!("shell", [2600, 180, 1], [4.4, 5.0, 0.70, 0.6]), 0.30, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("origami", solid!("origami", [136, 104, 1], [5.4, 4.0, 1.28, 0.7]), 0.50, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("fur", solid!("fur", [5, 1, 84000], [5.4, 4.0, 1.28, 0.8]), 0.22, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("coral", solid!("coral", [1900, 44, 7], [4.0, 4.5, 1.06, 0.6]), 0.20, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("loom", solid!("loom", [420, 8, 108], [5.4, 3.8, 1.29, 0.7]), 0.35, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("shards", solid!("shards", [5, 3, 3432], [4.4, 4.2, 0.25, 0.8]), 0.85, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    design("knots", solid!("knots", [460, 30, 27], [4.0, 5.2, 0.20, 0.5]), 0.55, [0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
];
impl Design {
    /// Whether it is nothing but what motion leaves behind.
    fn only_trails(&self) -> bool {
        self.wake[4] > 0.0
    }
}

/// How far the camera stands and how much it looks down, for each kind of
/// trail.
const TRAIL_VIEWS: [[f32; 2]; 2] = [[0.0, 0.0], [5.0, 0.1]];
const RIBBONS: i32 = 176;
const RIBBON_POINTS: i32 = 192;
/// How many points wide the picture is that the shadows come from.
const SHADOW: i32 = 2048;

/// Which designs may come now.
type Ready = [bool; DESIGNS.len()];

/// How long it takes to become the next one when the music turns.
const TURN: f32 = 1.1;
/// How much of its strength the music keeps when it is to move them softly.
const CALM: f32 = 0.45;

/// How the listener wants the journey to go.
#[derive(Clone, Copy, Debug)]
struct Plan {
    /// How long a design stays: from the first on, a strong beat may end it.
    stay: [f32; 2],
    /// From when on the music may end the stay before that.
    early: f32,
    /// How long it takes to become the next one.
    travel: f32,
    /// How strongly the music moves it all.
    force: f32,
}

impl Plan {
    fn of(settings: &crate::settings::Settings) -> Self {
        let seconds = f32::from(settings.surco_visual_seconds);
        let (stay, early) = if settings.surco_visual_seconds == 0 {
            // One for each song.
            ([f32::INFINITY; 2], f32::INFINITY)
        } else if settings.surco_visual_beat {
            let stay = [
                (seconds - 4.0).max(0.7 * seconds),
                (seconds + 3.0).min(1.2 * seconds),
            ];
            (stay, (seconds - 12.0).max(0.2 * seconds))
        } else {
            ([seconds; 2], f32::INFINITY)
        };
        Self {
            stay,
            early,
            travel: [1.2, 3.0, 6.0][usize::from(settings.surco_visual_pace.min(2))],
            force: if settings.surco_visual_calm {
                CALM
            } else {
                1.0
            },
        }
    }
}

/// What can be drawn, of what the listener chose. With nothing chosen that
/// can be drawn here, any will do.
fn allowed(off: &[String], ready: Ready, still: bool) -> Ready {
    let shows = |at: usize| !(still && DESIGNS[at].only_trails());
    let chosen = |at: usize| shows(at) && !off.iter().any(|name| name == DESIGNS[at].name);
    let any = (0..DESIGNS.len()).any(chosen);
    std::array::from_fn(|at| ready[at] && if any { chosen(at) } else { shows(at) })
}

/// The designs, by the name they are saved under.
#[cfg(test)]
pub(super) fn names() -> impl ExactSizeIterator<Item = &'static str> {
    DESIGNS.iter().map(|design| design.name)
}

/// The design on screen, or on its way there.
pub(super) fn current(app: &App) -> Option<&'static str> {
    let route = app.surco_voyage.route.as_ref()?;
    Some(DESIGNS[route.to.design].name)
}
/// The rows of the spectrum's past, and how many go by in a second.
const PAST: usize = 128;
const ROWS: f32 = 60.0;
/// How long the controls stay after the pointer rests.
const CONTROLS: f64 = 2.5;
/// How long the card keeps what a preview needed.
const LINGER: f64 = 5.0;

/// How strongly an attack `age` seconds old still pushes: up within a frame
/// or two, so that it is a push and not a jump, and down as fast as `fall`.
fn push((age, force): (f32, f32), fall: f32) -> f32 {
    force * (1.0 - (-age * 90.0).exp()) * (-age * fall).exp()
}

/// The music as the designs feel it at one moment.
#[derive(Clone, Copy, Debug, Default)]
struct Pulse {
    attack: f32,
    restraint: f32,
    kick: f32,
    beat: f32,
    snare: f32,
    hat: f32,
    note: f32,
    chaos: f32,
    /// The beat to come: it gathers before it and lets go as it falls.
    wind: f32,
    /// The bass, without edges.
    bass: f32,
    /// To which side the last snare throws the picture.
    side: f32,
    /// What holds between attacks: how full each part is, how high the bass
    /// note, how loud, and every band.
    low: f32,
    mid: f32,
    high: f32,
    pitch: f32,
    power: f32,
    /// How empty the music is: then the journey nearly stands still.
    rest: f32,
    punch: [f32; 4],
    spectrum: [f32; BANDS],
}

/// How much the beat to come is felt: it grows over the last part of the way
/// there, and is gone as soon as it falls, with no jump.
fn wind(pace: Pace) -> f32 {
    if pace.every <= 0.0 {
        return 0.0;
    }
    let gone = (1.0 - pace.next / pace.every).clamp(0.0, 1.0);
    let near = ((gone - 0.45) / 0.55).max(0.0);
    let after = (-gone * pace.every * 30.0).exp();
    pace.trust * (near * near * (3.0 - 2.0 * near)).max(after)
}

impl Pulse {
    fn of(heard: &Heard) -> Self {
        let strongest = |hits: &[(f32, f32)], fall: f32| {
            hits.iter().map(|hit| push(*hit, fall)).fold(0.0, f32::max)
        };
        // Noise boils up with each drum and settles between them, or else it
        // would drown them. Without drums it is all there is.
        let since = heard.beats[0].0.min(heard.snares[0].0);
        let alone = ((since - 0.7) / 0.9).clamp(0.0, 1.0);
        Self {
            attack: heard.tone.attack,
            restraint: heard.tone.restraint,
            kick: strongest(&heard.beats, 6.5),
            beat: strongest(&heard.beats, 2.4),
            snare: strongest(&heard.snares, 6.5),
            hat: push(heard.hat, 14.0),
            note: push(heard.note, 6.5),
            chaos: heard.tone.chaos * (0.34 + 0.66 * push((since, 1.0), 5.0).max(alone)),
            wind: wind(heard.tone.pace),
            bass: heard.tone.low,
            side: 1.0,
            low: heard.tone.low,
            mid: heard.tone.mid,
            high: heard.tone.high,
            pitch: heard.tone.pitch,
            power: heard.tone.power,
            rest: heard.tone.expression.rest,
            punch: heard.tone.punch,
            spectrum: heard.tone.spectrum,
        }
    }

    /// Goes from one moment to the next. The sound comes in packets, slower
    /// than a fast monitor draws, so what holds between attacks is eased, or
    /// it would move in steps.
    fn follow(&mut self, heard: &Heard, side: f32, dt: f32) {
        let ease =
            |from: f32, to: f32, seconds: f32| from + (to - from) * (1.0 - (-dt / seconds).exp());
        let mut now = Self::of(heard);
        now.wind = ease(self.wind, now.wind, 0.010);
        now.bass = ease(
            self.bass,
            now.bass,
            if now.bass > self.bass { 0.035 } else { 0.130 },
        );
        now.low = ease(self.low, now.low, 0.012);
        now.mid = ease(self.mid, now.mid, 0.012);
        now.high = ease(self.high, now.high, 0.012);
        now.pitch = ease(self.pitch, now.pitch, 0.060);
        now.power = ease(self.power, now.power, 0.030);
        now.rest = ease(self.rest, now.rest, 0.200);
        for (now, before) in now.spectrum.iter_mut().zip(self.spectrum) {
            *now = ease(before, *now, 0.012);
        }
        // An attack pushes as hard as it sounds, whether or not it could be
        // told which drum it is.
        for (now, before) in now.punch.iter_mut().zip(self.punch) {
            *now = ease(before, *now, 0.010);
        }
        let [deep, crack, hiss, note] = now.punch;
        now.kick = now.kick.max(deep);
        now.snare = now.snare.max(crack);
        now.hat = now.hat.max(hiss);
        now.note = now.note.max(note);
        // Lead with the sound itself. Let the slower instrument decisions
        // colour that motion without launching a second full push.
        now.attack = ease(self.attack, now.attack, 0.009);
        now.kick = 0.55 * now.kick + 0.45 * now.attack;
        now.snare *= 0.65 + 0.35 * now.attack;
        now.note *= 0.65 + 0.35 * now.attack;
        // Keep the voice in colour and flow. Ease back into full movement
        // promptly on the next drum, without flickering between syllables.
        let time = if now.restraint < self.restraint {
            0.009
        } else {
            0.055
        };
        now.restraint = ease(self.restraint, now.restraint, time);
        let drums = 1.0 - 0.94 * now.restraint;
        now.kick *= drums;
        now.beat *= drums;
        now.snare *= drums;
        now.hat *= 1.0 - 0.85 * now.restraint;
        now.wind *= drums;
        now.note *= 1.0 - 0.55 * now.restraint;
        // Let a newly confirmed melody reach existing scenes once. The
        // drum and the note envelopes can overlap without adding two notes.
        now.note = now.note.max(0.85 * heard.tone.expression.attack());
        // The one before throws to the other side: what is left of it hands
        // over to the new one, so that neither jumps.
        let [new, old] = heard.snares.map(|hit| push(hit, 6.5));
        now.side = ease(
            self.side,
            side * (new - old + 0.002) / (new + old + 0.002),
            0.015,
        );
        *self = now;
    }

    /// The same moment with its attacks `by` as strong.
    fn softened(mut self, by: f32) -> Self {
        for value in [
            &mut self.attack,
            &mut self.kick,
            &mut self.beat,
            &mut self.snare,
            &mut self.hat,
            &mut self.note,
            &mut self.wind,
            &mut self.chaos,
        ] {
            *value *= by;
        }
        self
    }

    /// How fast the journey goes: on its own when nothing sounds. It holds
    /// its breath before the beat, and each drum thrusts it forward. `roam` is
    /// how fast it goes on its own.
    fn thrust(&self, roam: f32) -> f32 {
        let heard = 0.14 * (self.power + self.chaos) + 0.26 * self.bass;
        let steady = roam + heard * (1.0 - 0.6 * self.rest);
        steady * (1.0 - 0.6 * self.wind) + 5.0 * self.kick + 3.2 * self.snare + 1.2 * self.note
    }
}

/// How fast the journey goes without any sound, and how much of its time goes
/// by while the music is paused.
const ROAM: f32 = 0.58;
const PAUSED: f32 = 0.75;

/// The liquids that already boil by themselves roam less, so that the drums
/// still stand out in them.
fn roam(design: usize) -> f32 {
    // Before the first design there is none.
    match DESIGNS.get(design).map(|design| design.name) {
        Some("storm" | "ink") => 0.20,
        _ => ROAM,
    }
}

/// One stay at a design. Its seed makes it another picture each time.
#[derive(Clone, Copy, Debug)]
struct Visit {
    design: usize,
    seed: f32,
    time: f32,
    flow: f32,
}

/// Where the journey is.
#[derive(Clone, Debug)]
struct Route {
    /// Its own time and the distance gone, which slow down with the music
    /// but never stop.
    time: f64,
    flow: f64,
    speed: f32,
    from: Visit,
    to: Visit,
    /// How far along the way between the two, from 0 to 1, and how long that
    /// way is in seconds. At 0 it stays at `to`.
    morph: f32,
    travel: f32,
    again: bool,
    stayed: f32,
    /// The noise of the last moments.
    wild: f32,
    /// The designs, from the one gone longest to the last one shown.
    order: Vec<usize>,
    seed: u32,
    /// The music as it was shown last.
    pulse: Pulse,
    side: f32,
    gestures: Gestures,
    snare: f32,
    beat: f32,
    turn: f32,
    beats: u32,
    past: Vec<[f32; BANDS]>,
    late: f32,
}

impl Route {
    fn new(seed: u32, ready: &Ready) -> Self {
        let nowhere = Visit {
            design: usize::MAX,
            seed: 0.0,
            time: 0.0,
            flow: 0.0,
        };
        let mut route = Self {
            time: 20.0,
            flow: 0.0,
            speed: 0.0,
            from: nowhere,
            to: nowhere,
            morph: 0.0,
            travel: TURN,
            again: false,
            stayed: 0.0,
            wild: 0.3,
            order: Vec::new(),
            seed: seed | 1,
            pulse: Pulse::default(),
            side: 1.0,
            gestures: Gestures::default(),
            snare: 99.0,
            beat: 99.0,
            turn: 99.0,
            beats: 0,
            past: vec![[0.0; BANDS]; PAST],
            late: 0.0,
        };
        route.to = route.next(ready);
        // The card looks up both ends, also before the first change.
        route.from = route.to;
        route
    }

    fn random(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    /// One of those that suit the music and were gone longest, never the same
    /// twice in a row. A long wall of noise stays among the wild ones.
    fn next(&mut self, ready: &Ready) -> Visit {
        if self.order.is_empty() {
            self.order = (0..DESIGNS.len()).collect();
            for i in (1..self.order.len()).rev() {
                let other = self.random() as usize % (i + 1);
                self.order.swap(i, other);
            }
        }
        let among = |reach: f32| -> Vec<usize> {
            (self.order.iter().enumerate())
                .filter(|(_, design)| ready[**design] && **design != self.to.design)
                .filter(|(_, design)| (DESIGNS[**design].mood - self.wild).abs() < reach)
                .map(|(at, _)| at)
                .collect()
        };
        let mut fit = among(0.42);
        if fit.is_empty() {
            fit = among(f32::INFINITY);
        }
        let oldest = fit.len().div_ceil(3).max(1);
        let at = fit.get(self.random() as usize % oldest).copied();
        let design = self.order.remove(at.unwrap_or(0));
        self.order.push(design);
        #[cfg(feature = "demo")]
        let design = std::env::var("SURCO_DESIGN")
            .ok()
            .and_then(|name| DESIGNS.iter().position(|design| design.name == name))
            .unwrap_or(design);
        let seed = (self.random() % 4096) as f32 / 4096.0;
        Visit {
            design,
            seed,
            time: 20.0 + 60.0 * seed,
            flow: 37.0 + 50.0 * seed,
        }
    }

    fn leave(&mut self, travel: f32, ready: &Ready) {
        let elsewhere = (0..DESIGNS.len()).any(|at| ready[at] && at != self.to.design);
        if !elsewhere {
            // The only one there is stays.
            self.stayed = 0.0;
        } else if self.morph == 0.0 {
            self.from = self.to;
            self.to = self.next(ready);
            self.morph = f32::EPSILON;
            self.travel = travel;
        }
    }

    /// Skips the way: with reduced motion the next one is just there.
    fn arrive(&mut self) {
        self.morph = 0.0;
        self.again = false;
    }

    /// Leaves at once, even on the way to somewhere.
    fn hurry(&mut self, ready: &Ready) {
        if self.morph == 0.0 {
            self.leave(TURN, ready);
        } else {
            self.travel = self.travel.min(0.3);
            self.again = true;
        }
    }

    /// Moves on by `dt` seconds, with music or without it.
    fn step(&mut self, dt: f32, heard: &Heard, playing: bool, ready: &Ready, plan: &Plan) {
        if heard.snares[0].0 < self.snare {
            self.side = -self.side;
        }
        self.snare = heard.snares[0].0;
        self.pulse.follow(heard, self.side, dt);
        let (power, wind) = (self.pulse.power, self.pulse.wind);
        (self.gestures).follow(&heard.tone.expression, power, wind, dt);
        let speed = if playing { 1.0 } else { PAUSED };
        self.speed += (speed - self.speed) * (1.0 - (-dt / 0.8).exp());
        let time = dt * self.speed;
        let pulse = self.pulse.softened(plan.force);
        self.time += f64::from(time);
        self.flow += f64::from(time * pulse.thrust(ROAM));
        for visit in [&mut self.from, &mut self.to] {
            visit.time += time;
            visit.flow += time * pulse.thrust(roam(visit.design));
        }
        let (age, force) = heard.beats[0];
        let (new, turned) = (
            age < self.beat,
            heard.turn.0 < self.turn && heard.turn.0 < 1.0,
        );
        self.beat = age;
        self.turn = heard.turn.0;
        self.beats = (self.beats + u32::from(new)) % 4096;
        if playing {
            self.wild += (heard.tone.chaos - self.wild) * (1.0 - (-dt / 1.5).exp());
            self.late += dt * ROWS;
            while self.late >= 1.0 {
                self.late -= 1.0;
                self.past.rotate_right(1);
                self.past[0] = self.pulse.spectrum;
            }
        }
        if self.morph > 0.0 {
            self.morph += dt / self.travel;
            if self.morph >= 1.0 {
                self.morph = 0.0;
                self.stayed = 0.0;
                if std::mem::take(&mut self.again) {
                    self.leave(TURN, ready);
                }
            }
        } else if playing {
            self.stayed += dt;
            let far = |at: usize| (DESIGNS[at].mood - self.wild).abs();
            // It is not for this music, and there is one that is.
            let astray = far(self.to.design) > 0.50
                && (0..DESIGNS.len()).any(|at| ready[at] && far(at) < 0.42);
            let (early, [first, last]) = (plan.early, plan.stay);
            if (turned && self.stayed > early)
                || (astray && self.stayed > early + if new { 1.0 } else { 3.0 })
            {
                self.leave(TURN.min(plan.travel), ready);
            } else if self.stayed > last || (self.stayed > first && new && force > 0.7) {
                self.leave(plan.travel, ready);
            }
        }
    }
}

/// Four colours that go together, from the cover's, as light rather than as
/// they are stored.
fn colours(tint: Option<Color32>, palette: &[Color32], time: f32) -> [[f32; 3]; 4] {
    use egui::ecolor::HsvaGamma;
    let main = tint.unwrap_or(Color32::from_rgb(60, 90, 235));
    let hue = |c: &Color32| crate::images::has_hue([c.r(), c.g(), c.b()]);
    let mut own: Vec<HsvaGamma> = palette
        .iter()
        .copied()
        .filter(hue)
        .map(HsvaGamma::from)
        .collect();
    if own.is_empty() {
        own.push(HsvaGamma::from(main));
    }
    let grey = own[0].s < 0.10;
    let apart = |a: f32, b: f32| {
        let d = (a - b).abs().fract();
        d.min(1.0 - d)
    };
    // The cover's own hues first; neighbours of the main one, and one from
    // across the wheel, fill in for a cover of few colours.
    let first = own[0].h;
    let mut hues = vec![first];
    for hue in
        own.iter()
            .map(|c| c.h)
            .chain([first + 0.09, first - 0.10, first + 0.42, first + 0.20])
    {
        if hues.len() < 4 && hues.iter().all(|had| apart(*had, hue) > 0.055) {
            hues.push(hue);
        }
    }
    std::array::from_fn(|i| {
        let drift = 0.035 * (time * 0.03 + i as f32 * 1.7).sin();
        let colour = HsvaGamma {
            h: (hues.get(i).copied().unwrap_or(first) + drift).rem_euclid(1.0),
            s: if grey {
                [0.14, 0.52, 0.30, 0.68][i]
            } else {
                [0.88, 0.80, 0.90, 0.72][i]
            },
            v: [0.95, 0.90, 0.88, 0.98][i],
            a: 1.0,
        };
        let light = egui::Rgba::from(Color32::from(colour));
        [light.r(), light.g(), light.b()]
    })
}

/// Everything the card needs to draw one moment.
struct Shot {
    from: Visit,
    to: Visit,
    morph: f32,
    /// The journey as a whole, for what does not change with the design.
    whole: Visit,
    beats: u32,
    step: f32,
    /// One picture that does not move: nothing of the last one stays in it.
    still: bool,
    heard: Heard,
    pulse: Pulse,
    gestures: Gestures,
    past: Vec<[f32; BANDS]>,
    /// How far the past has slid towards its next row, as a part of it all.
    slip: f32,
    colours: [[f32; 3]; 4],
    blur: f32,
    hand: [f32; 4],
}

impl Shot {
    /// What there is to see of a journey now.
    fn of(route: &Route, heard: Heard, step: f32, force: f32, colours: [[f32; 3]; 4]) -> Self {
        let mut shot = Self {
            from: route.from,
            to: route.to,
            morph: route.morph,
            whole: Visit {
                design: route.to.design,
                seed: 0.0,
                time: (route.time % 4096.0) as f32,
                flow: (route.flow % 4096.0) as f32,
            },
            beats: route.beats,
            step,
            still: false,
            pulse: route.pulse,
            gestures: route.gestures,
            heard,
            past: route.past.clone(),
            slip: route.late / PAST as f32,
            colours,
            blur: 0.0,
            hand: [0.0; 4],
        };
        if force < 1.0 {
            shot.pulse = shot.pulse.softened(force);
            shot.gestures = shot.gestures.softened(force);
            for hit in shot.heard.beats.iter_mut().chain(&mut shot.heard.snares) {
                hit.1 *= force;
            }
            let music = &mut shot.heard.tone.expression;
            for value in [&mut music.force, &mut music.bass_attack, &mut music.impact] {
                *value *= force;
            }
        }
        shot
    }

    /// Puts it on screen.
    fn paint(self, painter: &egui::Painter, rect: Rect, card: &Arc<Mutex<Card>>) {
        let (card, wake) = (Arc::clone(card), painter.ctx().clone());
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(CallbackFn::new(move |info, painter| {
                let mut card = card.lock().unwrap_or_else(|broken| broken.into_inner());
                if !card.draw(painter, &info, &self) {
                    wake.request_repaint_after(BUILDING);
                }
            })),
        });
    }
}

/// One design moving on the page where they are chosen.
struct Preview {
    route: Route,
    hand: Hand,
    seen: f64,
}

/// The pointer on the visuals: things move out of its way while it moves, and
/// a press runs through them.
#[derive(Clone, Copy, Default)]
struct Hand {
    /// From the middle, 1 at the top and the bottom.
    at: [f32; 2],
    there: f32,
    press: f32,
    moved: f64,
}

impl Hand {
    fn follow(&mut self, input: &egui::InputState, rect: Rect, dt: f32) {
        let over = input.pointer.hover_pos().filter(|at| rect.contains(*at));
        if let Some(at) = over {
            let from = (at - rect.center()) * 2.0 / rect.height().max(1.0);
            let to = [from.x, -from.y];
            if self.there < 0.02 {
                self.at = to;
            }
            // It drags a little, as through something thick.
            let ease = 1.0 - (-dt / 0.07).exp();
            for (at, to) in self.at.iter_mut().zip(to) {
                *at += (to - *at) * ease;
            }
            if input.pointer.delta() != egui::Vec2::ZERO || input.pointer.any_down() {
                self.moved = input.time;
            }
        }
        self.feel(
            over.is_some() && input.time - self.moved < 1.5,
            over.is_some() && input.pointer.any_down(),
            dt,
        );
    }

    fn feel(&mut self, there: bool, down: bool, dt: f32) {
        let towards =
            |value: f32, to: f32, time: f32| value + (to - value) * (1.0 - (-dt / time).exp());
        self.there = towards(self.there, f32::from(there), if there { 0.25 } else { 0.8 });
        self.press = towards(self.press, f32::from(down), if down { 0.09 } else { 0.45 });
    }

    fn numbers(self) -> [f32; 4] {
        [self.at[0], self.at[1], self.there, self.press]
    }
}

#[derive(Default)]
pub struct Voyage {
    listener: Listener,
    route: Option<Route>,
    seen: Option<f64>,
    song: Option<String>,
    colours: Option<[[f32; 3]; 4]>,
    controls_until: f64,
    hand: Hand,
    /// When full screen first had something to show.
    shown: Option<f64>,
    preview: Option<Preview>,
    /// When the main window was first drawn.
    opened: Option<f64>,
    card: Arc<Mutex<Card>>,
}

impl Voyage {
    /// Whether this computer's graphics cannot draw it.
    fn failed(&self) -> bool {
        self.card().failed
    }

    fn card(&self) -> std::sync::MutexGuard<'_, Card> {
        self.card
            .lock()
            .unwrap_or_else(|broken| broken.into_inner())
    }
}

/// Paints the visuals over the whole window. Returns whether they could be.
fn paint(app: &mut App, ui: &Ui, rect: Rect) -> bool {
    if app.surco_voyage.failed() {
        return false;
    }
    let ctx = ui.ctx();
    let now = app.now_playing();
    let playing = now.as_ref().is_some_and(|now| now.playing);
    let song = now.as_ref().map(|now| now.uri.clone());
    if let Some(now) = now {
        app.tint_for(now.art_small.or(now.art_url).as_deref());
    }
    let palette: Vec<Color32> = app
        .now_playing_palette()
        .unwrap_or_default()
        .iter()
        .map(|&[r, g, b]| Color32::from_rgb(r, g, b))
        .collect();
    let tint = app.now_playing_tint();
    // Only this computer's player can be heard from here.
    let own = app.targets_own_soloist() || cfg!(feature = "demo");
    let time = ctx.input(|input| input.time);
    let still = crate::motion::reduced(ctx);
    let blur = ctx.animate_bool_with_time(
        egui::Id::unique("surco-voyage-blur"),
        !app.settings.surco_visuals_only,
        crate::motion::seconds(ctx, 0.9),
    );
    let voyage = &mut app.surco_voyage;
    let heard = if playing && own && !still {
        voyage.listener.hear()
    } else {
        Heard::default()
    };
    let (mut built, complete) = {
        let card = voyage.card();
        (card.ready, card.complete())
    };
    if !built.contains(&true) {
        // Before the first moment is drawn, any may be the first.
        built = [true; DESIGNS.len()];
    }
    let plan = Plan::of(&app.settings);
    let ready = allowed(&app.settings.surco_visuals_off, built, still);
    let route = voyage.route.get_or_insert_with(|| {
        let seed = std::time::SystemTime::UNIX_EPOCH
            .elapsed()
            .map_or(7, |at| at.subsec_nanos() ^ at.as_secs() as u32);
        Route::new(seed, &ready)
    });
    if ready.contains(&true) && !ready[route.to.design] {
        // It turned out not to work on this card, or it is not wanted now.
        let wanted = built[route.to.design];
        route.leave(if wanted { TURN } else { 0.3 }, &ready);
        if voyage.shown.is_none() {
            route.arrive();
        }
    }
    if voyage.song != song {
        // Another song, another place.
        if voyage.song.is_some() && song.is_some() && !still {
            route.leave(TURN, &ready);
        }
        voyage.song = song;
    }
    let dt = voyage
        .seen
        .map_or(0.0, |seen| (time - seen).clamp(0.0, 0.1)) as f32;
    voyage.seen = Some(time);
    if still {
        route.arrive();
    }
    if !still {
        route.step(dt, &heard, playing, &ready, &plan);
    }
    let moving = !still;
    let target = colours(tint, &palette, route.time as f32);
    let mut changing = false;
    let shown = voyage.colours.get_or_insert(target);
    let ease = if still { 1.0 } else { 1.0 - (-dt / 1.2).exp() };
    for (colour, target) in shown.iter_mut().flatten().zip(target.iter().flatten()) {
        *colour += (target - *colour) * ease;
        changing |= (target - *colour).abs() > 0.01;
    }
    let mut shot = Shot::of(route, heard, dt, plan.force, *shown);
    shot.blur = blur * blur * (3.0 - 2.0 * blur);
    // Behind the words the pointer has other things to do.
    ctx.input(|input| voyage.hand.follow(input, rect, dt));
    shot.hand = voyage.hand.numbers();
    shot.hand[2] *= 1.0 - blur;
    shot.hand[3] *= 1.0 - blur;
    if still {
        // A picture that does not move is one at rest.
        shot.still = true;
        shot.pulse = Pulse::of(&heard);
        shot.gestures = Gestures::default();
        shot.hand = [0.0; 4];
    }
    let there = voyage.card().ready[shot.to.design];
    shot.paint(ui.painter(), rect, &voyage.card);
    if !complete {
        ctx.request_repaint_after(BUILDING);
    }
    if !there {
        // The card is still getting it ready: what was behind stays, and the
        // window never stops for it.
        voyage.shown = None;
        return false;
    }
    let since = time - *voyage.shown.get_or_insert(time);
    let veil = 1.0 - since as f32 / crate::motion::seconds(ctx, 0.35).max(0.001);
    if veil > 0.0 {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_black_alpha((veil * 255.0) as u8));
        ctx.request_repaint();
    }
    if moving || changing {
        // Behind the words half of a fast monitor's rate looks the same.
        let most = match app.screen_hz {
            hz if hz >= 100 && blur > 0.99 => hz / 2,
            _ => 0,
        };
        let rate = app.visualiser_fps().map(|fps| match (fps, most) {
            (0, most) => most,
            (fps, 0) => fps,
            (fps, most) => fps.min(most),
        });
        theme::visualiser_frame(ctx, rate);
    }
    true
}

/// Paints the visuals behind the cover and the words, softened.
pub(super) fn behind(app: &mut App, ui: &Ui) -> bool {
    paint(app, ui, ui.ctx().viewport_rect())
}

/// Whether the visuals have the whole screen to themselves.
pub(super) fn is_alone(app: &App) -> bool {
    app.settings.surco_visuals_only
        && app.lyrics_fullscreen.is_some()
        && app.now_playing().is_some()
        && !app.surco_voyage.failed()
}

/// The visuals and nothing else. The controls come back with the pointer.
pub(super) fn alone(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let rect = ctx.viewport_rect();
    let under = ui.painter().add(egui::Shape::Noop);
    let ground = if paint(app, ui, rect) {
        Color32::BLACK
    } else {
        // Not a dead screen while the first design is being built.
        let tint = app.now_playing_tint().unwrap_or(Color32::BLACK);
        tint.lerp_to_gamma(Color32::BLACK, 0.75)
    };
    ui.painter()
        .set(under, egui::Shape::rect_filled(rect, 0.0, ground));
    let (moved, now) = ctx.input(|input| {
        (
            input.pointer.delta() != egui::Vec2::ZERO || input.pointer.any_down(),
            input.time,
        )
    });
    let busy = app.show_devices || app.dialog.is_some() || app.volume_preview.is_some();
    if moved || busy {
        app.surco_voyage.controls_until = now + CONTROLS;
    }
    let left = app.surco_voyage.controls_until - now;
    if left <= 0.0 {
        ctx.set_cursor_icon(egui::CursorIcon::None);
        return;
    }
    ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    super::player_bar::show(app, ui);
    let top = Rect::from_min_max(
        rect.min + vec2(48.0, theme::titlebar_inset(&ctx) + 24.0),
        rect.max - vec2(48.0, 0.0),
    );
    let mut header = ui.new_child(egui::UiBuilder::new().max_rect(top));
    header.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
        buttons(app, ui);
    });
}

/// The switch between the two views, and the way out. Laid out from the right.
pub(super) fn buttons(app: &mut App, ui: &mut Ui) {
    let palette = theme::Palette::dark();
    let leave = crate::i18n::gettext(app.locale, "Leave full screen (Esc)");
    if theme::icon_button(ui, Icon::Shrink, 18.0, palette.text, palette.text, &leave).clicked() {
        app.actions.push(Action::SetLyricsFullscreen(false));
    }
    if app.surco_voyage.failed() {
        return;
    }
    ui.add_space(8.0);
    let alone = app.settings.surco_visuals_only;
    let names = [
        crate::i18n::say(app.locale, "Cover and lyrics", "Portada y letra"),
        crate::i18n::say(app.locale, "Only visuals", "Solo visuales"),
    ];
    for (name, on) in [(names[1], alone), (names[0], !alone)] {
        if theme::pill_button(ui, &palette, name, on)
            .on_hover_text(crate::i18n::say(
                app.locale,
                "Change the view (V)",
                "Cambiar de vista (V)",
            ))
            .clicked()
            && !on
        {
            app.actions.push(Action::ToggleSurcoVisuals);
        }
    }
    if alone
        && theme::icon_button(
            ui,
            Icon::Refresh,
            18.0,
            palette.text,
            palette.text,
            crate::i18n::say(
                app.locale,
                "Go to another design (N)",
                "Ir a otro diseño (N)",
            ),
        )
        .clicked()
    {
        app.actions.push(Action::NextSurcoVisual);
    }
    for (icon, hint, action) in [
        (
            Icon::EyeOff,
            crate::i18n::say(app.locale, "Remove this design", "Quitar este diseño"),
            Action::HideSurcoVisual,
        ),
        (
            Icon::LayoutGrid,
            crate::i18n::say(app.locale, "Choose the designs", "Elegir los diseños"),
            Action::ChooseSurcoVisuals,
        ),
    ] {
        if alone && theme::icon_button(ui, icon, 18.0, palette.text, palette.text, hint).clicked() {
            app.actions.push(action);
        }
    }
}

/// A quiet pop song nobody hears, to show how a design moves.
fn made_up(time: f64) -> Heard {
    const BEAT: f64 = 0.56;
    let since = |every: f64, from: f64| (time - from).rem_euclid(every) as f32;
    let wave = |speed: f64, from: f64| 0.5 + 0.5 * (time * speed + from).sin() as f32;
    let mut heard = Heard::default();
    let beat = since(BEAT, 0.0);
    heard.beats = std::array::from_fn(|i| (beat + i as f32 * BEAT as f32, 0.75));
    let snare = since(2.0 * BEAT, BEAT);
    heard.snares = [(snare, 0.7), (snare + 2.0 * BEAT as f32, 0.7)];
    heard.hat = (since(0.5 * BEAT, 0.0), 0.5);
    heard.note = (since(1.5 * BEAT, 0.2), 0.6);
    let tone = &mut heard.tone;
    tone.pace = Pace {
        every: BEAT as f32,
        next: BEAT as f32 - beat,
        trust: 0.8,
    };
    (tone.low, tone.mid, tone.high) = (0.6 * wave(1.1, 0.0), wave(0.7, 2.0), 0.6 * wave(1.7, 4.0));
    (tone.pitch, tone.power, tone.chaos) = (wave(0.5, 1.0), 0.6, 0.3);
    tone.spectrum = std::array::from_fn(|i| 0.7 * wave(1.3, i as f64 * 0.55));
    let (long, lead) = (4.0 * BEAT, &mut tone.expression);
    lead.id = (time / long) as u32 + 1;
    lead.age = since(long, 0.0);
    lead.duration = lead.age.min(1.1);
    lead.force = 0.8;
    lead.hold = (1.0 - lead.age / 1.1).max(0.0);
    lead.bend = 0.4 * lead.hold * (time * 5.0).sin() as f32;
    heard
}

/// Shows a design moving over its picture, with the song that plays here or,
/// without one, with a made-up one.
pub(super) fn preview(app: &mut App, ui: &Ui, rect: Rect, name: &str) {
    let ctx = ui.ctx();
    let Some(design) = DESIGNS.iter().position(|design| design.name == name) else {
        return;
    };
    if app.surco_voyage.failed() || crate::motion::reduced(ctx) {
        return;
    }
    let time = ctx.input(|input| input.time);
    let plan = Plan::of(&app.settings);
    let own = app.targets_own_soloist() && app.now_playing().is_some_and(|now| now.playing);
    let voyage = &mut app.surco_voyage;
    let heard = if own {
        voyage.listener.hear()
    } else {
        made_up(time)
    };
    let only: Ready = std::array::from_fn(|at| at == design);
    if (voyage.preview.as_ref()).is_none_or(|preview| preview.route.to.design != design) {
        let route = Route::new(design as u32 * 97 + 5, &only);
        voyage.preview = Some(Preview {
            route,
            hand: Hand::default(),
            seen: time,
        });
    }
    let Some(preview) = &mut voyage.preview else {
        return;
    };
    let dt = (time - preview.seen).clamp(0.0, 0.1) as f32;
    preview.seen = time;
    preview.route.step(dt, &heard, true, &only, &plan);
    let hue = egui::ecolor::Hsva::new(design as f32 * 0.38 % 1.0, 0.8, 0.9, 1.0);
    let colours = colours(Some(hue.into()), &[], time as f32);
    let mut shot = Shot::of(&preview.route, heard, dt, plan.force, colours);
    ctx.input(|input| preview.hand.follow(input, rect, dt));
    shot.hand = preview.hand.numbers();
    shot.paint(ui.painter(), rect, &voyage.card);
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

/// Starts towards the next design now.
pub(crate) fn skip(app: &mut App) {
    let off = &app.settings.surco_visuals_off;
    let ready = allowed(off, app.surco_voyage.card().ready, false);
    if let Some(route) = &mut app.surco_voyage.route {
        route.hurry(&ready);
    }
}

/// Gets the designs ready while the main window is used, a little in each
/// frame, so that full screen opens on one. Not in the first seconds, when
/// everything else is starting too.
pub(super) fn prepare(app: &mut App, ui: &Ui) {
    let time = ui.input(|input| input.time);
    let voyage = &mut app.surco_voyage;
    let left = *voyage.opened.get_or_insert(time) + SETTLING - time;
    if voyage.card().complete() {
        return;
    }
    if left > 0.0 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left));
        return;
    }
    let card = Arc::clone(&voyage.card);
    ui.painter().add(egui::PaintCallback {
        rect: ui.ctx().viewport_rect(),
        callback: Arc::new(CallbackFn::new(move |_, painter| {
            let mut card = card.lock().unwrap_or_else(|broken| broken.into_inner());
            if let Err(error) = card.build(painter.gl(), usize::MAX) {
                log::warn!("the visuals cannot be drawn here: {}", error.trim());
                card.clear(painter.gl());
                card.failed = true;
            }
        })),
    });
    ui.ctx().request_repaint_after(BUILDING);
}

/// Gives the card's memory back once full screen is left.
pub(super) fn put_away(app: &mut App, ui: &Ui) {
    let time = ui.input(|input| input.time);
    let voyage = &mut app.surco_voyage;
    if let Some(preview) = &voyage.preview {
        // The pointer may be on its way to another design.
        let left = preview.seen + LINGER - time;
        if left > 0.0 {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(left));
            return;
        }
    }
    let previewed = voyage.preview.take().is_some();
    voyage.shown = None;
    if voyage.seen.take().is_none() && !previewed {
        return;
    }
    let card = Arc::clone(&voyage.card);
    ui.painter().add(egui::PaintCallback {
        rect: ui.ctx().viewport_rect(),
        callback: Arc::new(CallbackFn::new(move |_, painter| {
            card.lock()
                .unwrap_or_else(|broken| broken.into_inner())
                .rest(painter.gl());
        })),
    });
}

/// How long after opening the designs start to be built, in seconds.
const SETTLING: f64 = 4.0;
/// How often the driver is asked whether it has built more.
const BUILDING: std::time::Duration = std::time::Duration::from_millis(40);

/// What is kept on the graphics card.
#[derive(Default)]
struct Card {
    failed: bool,
    /// The programs all designs share, until the driver has them all.
    making: Option<Making>,
    tools: Option<Tools>,
    sheets: Option<Sheets>,
    turn: usize,
    /// The design on its way in that is already on its sheet.
    coming: Option<usize>,
    ready: Ready,
}

/// Which of two designs that become one another are drawn this time. Two
/// sculptures at once are too much for a fast monitor, so there they take
/// turns, each at half its rate, while the change between them runs at all of
/// it.
fn taking_turns(turn: usize, new: bool, now: [usize; 2], step: f32) -> [bool; 2] {
    let solid = |design: usize| matches!(DESIGNS[design].kind, Kind::Solid(_));
    if new || step <= 0.0 || step > 0.011 || !now.into_iter().any(solid) {
        return [true; 2];
    }
    [turn == 0, turn != 0]
}

/// A program and where its values go, each looked up once.
struct Program {
    id: glow::Program,
    places: RefCell<HashMap<&'static str, Option<glow::UniformLocation>>>,
}

/// A program the driver is still building.
#[derive(Clone, Copy)]
struct Started {
    id: glow::Program,
    shaders: [glow::Shader; 2],
}

/// The programs all designs share, on their way.
struct Making {
    started: [Started; 8],
    aside: bool,
    asked: std::time::Instant,
}

struct Tools {
    empty: glow::VertexArray,
    /// The programs of the designs that have one, as they get ready.
    scenes: Vec<Option<Program>>,
    /// The designs whose programs the driver has not been given yet.
    untold: Vec<usize>,
    waiting: Vec<(usize, Started)>,
    asked: std::time::Instant,
    /// Whether the driver builds programs aside, and tells when they are done.
    aside: bool,
    relief: Program,
    lens: Program,
    ribbons: Program,
    feed: Program,
    blend: Program,
    soft: Program,
    meter: Program,
    finish: Program,
    past: glow::Texture,
}

#[derive(Clone, Copy)]
struct Sheet {
    texture: glow::Texture,
    target: glow::Framebuffer,
    size: [i32; 2],
}

/// Where the sculptures are drawn, with smooth edges, and their shadows.
struct Smooth {
    target: glow::Framebuffer,
    parts: [glow::Renderbuffer; 2],
    shadow: glow::Texture,
    from_light: glow::Framebuffer,
}

struct Sheets {
    size: [i32; 2],
    smooth: Option<Smooth>,
    raw: Sheet,
    one: Sheet,
    two: Sheet,
    both: Sheet,
    trails: [Sheet; 2],
    glows: Vec<Sheet>,
    meter: Sheet,
}

/// Drivers keep what they built, by its text. With `SURCO_FRESH` a run gets
/// texts of its own, to time a first start again.
#[cfg(feature = "demo")]
fn fresh() -> String {
    match std::env::var("SURCO_FRESH") {
        Ok(run) => format!("\n#define FRESH_{run} 1\n"),
        Err(_) => String::new(),
    }
}
#[cfg(not(feature = "demo"))]
fn fresh() -> &'static str {
    ""
}

/// SAFETY, for everything below that calls the card: it runs in egui's paint
/// callback, on the thread and context that own these objects.
///
/// Hands a program to the driver without waiting for it.
fn start(gl: &glow::Context, vertex: &str, fragment: &str) -> Result<Started, String> {
    unsafe {
        let id = gl.create_program()?;
        let shaders = [
            gl.create_shader(glow::VERTEX_SHADER)?,
            gl.create_shader(glow::FRAGMENT_SHADER)?,
        ];
        for (shader, source) in shaders.into_iter().zip([vertex, fragment]) {
            gl.shader_source(shader, &format!("#version 330\n{source}{}", fresh()));
            gl.compile_shader(shader);
            gl.attach_shader(id, shader);
        }
        gl.link_program(id);
        Ok(Started { id, shaders })
    }
}

/// Takes a program that was started, once it is done.
fn take(gl: &glow::Context, Started { id, shaders }: Started) -> Result<Program, String> {
    unsafe {
        let built = gl.get_program_link_status(id);
        let mut errors = String::new();
        for shader in shaders {
            if !built {
                errors += &gl.get_shader_info_log(shader);
            }
            gl.detach_shader(id, shader);
            gl.delete_shader(shader);
        }
        if built {
            return Ok(Program {
                id,
                places: RefCell::default(),
            });
        }
        errors += &gl.get_program_info_log(id);
        gl.delete_program(id);
        Err(errors)
    }
}

const COMMON: &str = include_str!("../voyage/common.glsl");
const FULL: &str = include_str!("../voyage/full.vert");

fn scene(source: &str) -> String {
    [COMMON, source, include_str!("../voyage/design.frag")].join("\n")
}

/// A sculpture's own two programs' worth of source: its shape and its matter.
fn solid(source: &str) -> [String; 2] {
    let shared = [COMMON, include_str!("../voyage/solid.glsl"), source].join("\n");
    [
        [
            "#define VERTEX",
            &shared,
            include_str!("../voyage/solid.vert"),
        ]
        .join("\n"),
        [
            include_str!("../voyage/solid.frag"),
            &shared,
            include_str!("../voyage/solid_end.frag"),
        ]
        .join("\n"),
    ]
}

impl Making {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        let with = |source: &str| [COMMON, source].join("\n");
        // All of them at once: the driver may build them side by side.
        let started = [
            start(gl, FULL, &with(include_str!("../voyage/relief.frag")))?,
            start(gl, FULL, &with(include_str!("../voyage/lens.frag")))?,
            start(
                gl,
                &with(include_str!("../voyage/ribbon.vert")),
                include_str!("../voyage/ribbon.frag"),
            )?,
            start(gl, FULL, &with(include_str!("../voyage/feed.frag")))?,
            start(gl, FULL, &with(include_str!("../voyage/blend.frag")))?,
            start(gl, FULL, include_str!("../voyage/soft.frag"))?,
            start(
                gl,
                include_str!("../voyage/meter.vert"),
                include_str!("../voyage/meter.frag"),
            )?,
            start(gl, FULL, &with(include_str!("../voyage/final.frag")))?,
        ];
        let aside = [
            "GL_KHR_parallel_shader_compile",
            "GL_ARB_parallel_shader_compile",
        ]
        .iter()
        .any(|name| gl.supported_extensions().contains(*name));
        Ok(Self {
            started,
            aside,
            asked: std::time::Instant::now(),
        })
    }

    fn done(&self, gl: &glow::Context) -> bool {
        !self.aside
            || self
                .started
                .iter()
                .all(|started| unsafe { gl.get_program_completion_status(started.id) })
    }

    fn finish(self, gl: &glow::Context) -> Result<Tools, String> {
        let [relief, lens, ribbons, feed, blend, soft, meter, finish] =
            self.started.map(|started| take(gl, started));
        Ok(Tools {
            empty: unsafe { gl.create_vertex_array()? },
            scenes: DESIGNS.iter().map(|_| None).collect(),
            untold: (0..DESIGNS.len())
                .filter(|at| !matches!(DESIGNS[*at].kind, Kind::Ribbons(_)))
                .rev()
                .collect(),
            waiting: Vec::new(),
            asked: self.asked,
            aside: self.aside,
            relief: relief?,
            lens: lens?,
            ribbons: ribbons?,
            feed: feed?,
            blend: blend?,
            soft: soft?,
            meter: meter?,
            finish: finish?,
            past: table(gl, [BANDS, PAST])?,
        })
    }
}

impl Tools {
    /// Gives the driver one more design and takes those that are done, never
    /// waiting for it where it builds aside. `wanted` goes before the rest.
    fn collect(
        &mut self,
        gl: &glow::Context,
        wanted: usize,
        ready: &mut [bool],
    ) -> Result<(), String> {
        let mut one = false;
        let mut at = 0;
        while at < self.waiting.len() {
            let (design, started) = self.waiting[at];
            let done = if self.aside {
                unsafe { gl.get_program_completion_status(started.id) }
            } else {
                !std::mem::replace(&mut one, true)
            };
            if !done {
                at += 1;
                continue;
            }
            self.waiting.swap_remove(at);
            match take(gl, started) {
                Ok(program) => {
                    self.scenes[design] = Some(program);
                    ready[design] = true;
                }
                Err(error) => log::warn!(
                    "the design {} cannot be drawn here: {}",
                    DESIGNS[design].name,
                    error.trim()
                ),
            }
        }
        let next = match self.untold.iter().position(|design| *design == wanted) {
            Some(at) => Some(self.untold.remove(at)),
            None => self.untold.pop(),
        };
        if let Some(design) = next {
            let started = match DESIGNS[design].kind {
                Kind::Scene(source, _) => start(gl, FULL, &scene(source))?,
                Kind::Solid(Solid { source, .. }) => {
                    let [shape, matter] = solid(source);
                    start(gl, &shape, &matter)?
                }
                Kind::Ribbons(_) => return Ok(()),
            };
            self.waiting.push((design, started));
        } else if self.waiting.is_empty() {
            log::info!(
                "The visuals were ready {} ms after they were asked for",
                self.asked.elapsed().as_millis()
            );
        }
        Ok(())
    }

    /// Whether every design has been built, or could not be.
    fn complete(&self) -> bool {
        self.untold.is_empty() && self.waiting.is_empty()
    }
}

fn check(gl: &glow::Context) -> Result<(), String> {
    let status = unsafe { gl.check_framebuffer_status(glow::FRAMEBUFFER) };
    if status == glow::FRAMEBUFFER_COMPLETE {
        Ok(())
    } else {
        Err(format!("incomplete framebuffer {status:#x}"))
    }
}

/// An empty picture, of light or of plain numbers.
fn texture(
    gl: &glow::Context,
    size: [i32; 2],
    (inside, parts, kind): (u32, u32, u32),
) -> Result<glow::Texture, String> {
    unsafe {
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            inside as i32,
            size[0],
            size[1],
            0,
            parts,
            kind,
            glow::PixelUnpackData::Slice(None),
        );
        for (name, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        Ok(texture)
    }
}

/// A table of numbers that the designs read as a picture.
fn table(gl: &glow::Context, size: [usize; 2]) -> Result<glow::Texture, String> {
    let size = size.map(|side| side as i32);
    texture(gl, size, (glow::R32F, glow::RED, glow::FLOAT))
}

fn fill(gl: &glow::Context, table: glow::Texture, width: usize, numbers: &[f32]) {
    let bytes: Vec<u8> = numbers.iter().flat_map(|n| n.to_ne_bytes()).collect();
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(table));
        gl.tex_sub_image_2d(
            glow::TEXTURE_2D,
            0,
            0,
            0,
            width as i32,
            (numbers.len() / width) as i32,
            glow::RED,
            glow::FLOAT,
            glow::PixelUnpackData::Slice(Some(&bytes)),
        );
    }
}

impl Sheet {
    fn new(gl: &glow::Context, size: [i32; 2]) -> Result<Self, String> {
        let texture = texture(gl, size, (glow::RGBA16F, glow::RGBA, glow::HALF_FLOAT))?;
        unsafe {
            let target = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(texture),
                0,
            );
            check(gl)?;
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            Ok(Self {
                texture,
                target,
                size,
            })
        }
    }

    fn delete(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.target);
            gl.delete_texture(self.texture);
        }
    }

    fn paint_on(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.target));
            gl.viewport(0, 0, self.size[0], self.size[1]);
        }
    }
}

impl Smooth {
    fn new(gl: &glow::Context, size: [i32; 2]) -> Result<Self, String> {
        unsafe {
            let target = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target));
            let samples = gl.get_parameter_i32(glow::MAX_SAMPLES).min(4);
            let part = |format, slot| -> Result<glow::Renderbuffer, String> {
                let part = gl.create_renderbuffer()?;
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(part));
                gl.renderbuffer_storage_multisample(
                    glow::RENDERBUFFER,
                    samples,
                    format,
                    size[0],
                    size[1],
                );
                gl.framebuffer_renderbuffer(
                    glow::FRAMEBUFFER,
                    slot,
                    glow::RENDERBUFFER,
                    Some(part),
                );
                Ok(part)
            };
            let parts = [
                part(glow::RGBA16F, glow::COLOR_ATTACHMENT0)?,
                part(glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT)?,
            ];
            check(gl)?;
            let depth = (
                glow::DEPTH_COMPONENT24,
                glow::DEPTH_COMPONENT,
                glow::UNSIGNED_INT,
            );
            let shadow = texture(gl, [SHADOW; 2], depth)?;
            for (name, value) in [
                (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE),
                (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
            }
            let from_light = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(from_light));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::TEXTURE_2D,
                Some(shadow),
                0,
            );
            gl.draw_buffer(glow::NONE);
            gl.read_buffer(glow::NONE);
            check(gl)?;
            Ok(Self {
                target,
                parts,
                shadow,
                from_light,
            })
        }
    }

    fn delete(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.target);
            gl.delete_framebuffer(self.from_light);
            gl.delete_texture(self.shadow);
            self.parts
                .into_iter()
                .for_each(|part| gl.delete_renderbuffer(part));
        }
    }
}

impl Sheets {
    fn new(gl: &glow::Context, size: [i32; 2]) -> Result<Self, String> {
        let part = |by: i32| Sheet::new(gl, size.map(|side| (side / by).max(1)));
        let meter = part(i32::MAX)?;
        unsafe {
            // A first guess, so that it does not open with a flash.
            gl.clear_color(0.15, 0.15, 0.15, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
        Ok(Self {
            size,
            smooth: None,
            raw: part(1)?,
            one: part(1)?,
            two: part(1)?,
            both: part(1)?,
            trails: [part(1)?, part(1)?],
            glows: (1..=5)
                .map(|halvings| part(1 << halvings))
                .collect::<Result<_, _>>()?,
            meter,
        })
    }

    fn delete(self, gl: &glow::Context) {
        for sheet in [self.raw, self.one, self.two, self.both, self.meter]
            .into_iter()
            .chain(self.trails)
            .chain(self.glows)
        {
            sheet.delete(gl);
        }
        if let Some(smooth) = self.smooth {
            smooth.delete(gl);
        }
    }
}

/// Sets a program's values by name. One the driver dropped is no error.
struct Values<'a> {
    gl: &'a glow::Context,
    program: &'a Program,
}

impl Values<'_> {
    fn at(&self, name: &'static str) -> Option<glow::UniformLocation> {
        let mut places = self.program.places.borrow_mut();
        *places
            .entry(name)
            .or_insert_with(|| unsafe { self.gl.get_uniform_location(self.program.id, name) })
    }
    fn number(&self, name: &'static str, value: f32) {
        unsafe { self.gl.uniform_1_f32(self.at(name).as_ref(), value) };
    }
    fn whole(&self, name: &'static str, value: i32) {
        unsafe { self.gl.uniform_1_i32(self.at(name).as_ref(), value) };
    }
    fn picture(&self, name: &'static str, slot: u32, texture: glow::Texture) {
        unsafe {
            self.gl.active_texture(glow::TEXTURE0 + slot);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        }
        self.whole(name, slot as i32);
    }
}

/// The camera's turn as columns: around, then down.
fn camera(yaw: f32, pitch: f32) -> [f32; 9] {
    let ((sa, ca), (sb, cb)) = (yaw.sin_cos(), pitch.sin_cos());
    [ca, sa * sb, -sa * cb, 0.0, cb, sb, sa, -ca * sb, ca * cb]
}

/// One moment being drawn: what every program is told.
struct Desk<'a> {
    gl: &'a glow::Context,
    tools: &'a Tools,
    shot: &'a Shot,
    size: [i32; 2],
}

impl Desk<'_> {
    /// Takes a program up and tells it the music, at one stay's own time.
    fn take_up<'b>(&'b self, program: &'b Program, visit: &Visit) -> Values<'b> {
        let (gl, shot) = (self.gl, self.shot);
        let (heard, pulse) = (&shot.heard, &shot.pulse);
        let music = heard.tone.expression;
        unsafe { gl.use_program(Some(program.id)) };
        let values = Values { gl, program };
        for (name, value) in [
            ("uTime", visit.time),
            ("uFlow", visit.flow),
            ("uSeed", visit.seed),
            ("uAspect", self.size[0] as f32 / self.size[1] as f32),
            ("uPixels", self.size[1] as f32 * 0.5),
            ("uKick", pulse.kick),
            ("uBeat", pulse.beat),
            ("uSnare", pulse.snare),
            ("uHat", pulse.hat),
            ("uNote", pulse.note),
            ("uLeadId", music.id as f32),
            ("uLeadAge", music.age),
            ("uLeadAttack", music.attack()),
            ("uLeadForce", music.force),
            ("uLeadHold", music.hold),
            ("uLeadDuration", music.duration),
            ("uLeadBend", music.bend),
            ("uVoice", music.voice),
            ("uBassAttack", music.bass_attack),
            ("uTension", music.tension),
            ("uImpact", music.impact),
            ("uRest", music.rest),
            ("uLoad", shot.gestures.load),
            ("uWind", pulse.wind),
            ("uBass", pulse.bass),
            ("uSide", pulse.side),
            ("uLow", pulse.low),
            ("uMid", pulse.mid),
            ("uHigh", pulse.high),
            ("uPitch", pulse.pitch),
            ("uPower", pulse.power),
            ("uChaos", pulse.chaos),
            ("uCount", shot.beats as f32),
            ("uSlip", shot.slip),
        ] {
            values.number(name, value);
        }
        let ages = heard.beats.map(|beat| beat.0);
        let hits = heard.beats.map(|beat| beat.1);
        let (acts, arcs) = (shot.gestures.acts(), shot.gestures.arcs());
        unsafe {
            gl.uniform_4_f32_slice(values.at("uAct[0]").as_ref(), acts.as_flattened());
            gl.uniform_4_f32_slice(values.at("uArc[0]").as_ref(), arcs.as_flattened());
            gl.uniform_4_f32_slice(values.at("uAges").as_ref(), &ages);
            gl.uniform_4_f32_slice(values.at("uHand").as_ref(), &shot.hand);
            gl.uniform_4_f32_slice(values.at("uHits").as_ref(), &hits);
            gl.uniform_1_f32_slice(values.at("uSpec[0]").as_ref(), &pulse.spectrum);
            gl.uniform_3_f32_slice(values.at("uPal").as_ref(), shot.colours.as_flattened());
        }
        values.picture("uPast", 8, self.tools.past);
        values
    }

    fn cover(&self) {
        unsafe { self.gl.draw_arrays(glow::TRIANGLES, 0, 3) };
    }

    /// Draws one stay on a sheet.
    fn design(&self, visit: &Visit, on: &Sheet, raw: &Sheet, smooth: Option<&Smooth>) {
        let gl = self.gl;
        on.paint_on(gl);
        unsafe {
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
        let view = |values: &Values, [away, pitch]: [f32; 2]| {
            values.number("uAway", away - 0.22 * self.shot.pulse.kick);
            let pitch = pitch + 0.08 * (visit.time * 0.13).sin();
            unsafe {
                gl.uniform_matrix_3_f32_slice(
                    values.at("uCam").as_ref(),
                    false,
                    &camera(visit.time * 0.07, pitch),
                );
            }
        };
        match DESIGNS[visit.design].kind {
            Kind::Scene(_, deep) => {
                let Some(program) = &self.tools.scenes[visit.design] else {
                    return;
                };
                if deep > 0.0 {
                    raw.paint_on(gl);
                }
                self.take_up(program, visit);
                self.cover();
                if deep > 0.0 {
                    on.paint_on(gl);
                    let values = self.take_up(&self.tools.relief, visit);
                    values.picture("uSheet", 0, raw.texture);
                    values.number("uDeep", deep);
                    self.cover();
                }
            }
            Kind::Solid(solid) => {
                if let (Some(program), Some(smooth)) = (&self.tools.scenes[visit.design], smooth) {
                    self.sculpt(program, visit, &solid, smooth, raw);
                    on.paint_on(gl);
                    let values = self.take_up(&self.tools.lens, visit);
                    values.picture("uSharp", 0, raw.texture);
                    values.number("uFocus", solid.view[1] * 0.93);
                    let texel = self.size.map(|side| 1.0 / side as f32);
                    unsafe { gl.uniform_2_f32_slice(values.at("uTexel").as_ref(), &texel) };
                    self.cover();
                }
            }
            Kind::Ribbons(form) => {
                let values = self.take_up(&self.tools.ribbons, visit);
                values.whole("uForm", form);
                view(&values, TRAIL_VIEWS[form as usize]);
                unsafe {
                    gl.enable(glow::BLEND);
                    gl.blend_equation(glow::FUNC_ADD);
                    gl.blend_func(glow::ONE, glow::ONE);
                    gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, RIBBON_POINTS, RIBBONS);
                    gl.disable(glow::BLEND);
                }
            }
        }
    }

    /// Draws a sculpture twice: from the light, for its shadows, and from here.
    fn sculpt(&self, program: &Program, visit: &Visit, solid: &Solid, smooth: &Smooth, on: &Sheet) {
        let gl = self.gl;
        let values = self.take_up(program, visit);
        values.picture("uShadow", 9, smooth.shadow);
        let draw = |[along, across, parts]: [i32; 3], from_light: bool| unsafe {
            values.whole("uFromLight", i32::from(from_light));
            let grid = [along, across, parts].map(|steps| steps as f32);
            gl.uniform_3_f32_slice(values.at("uGrid").as_ref(), &grid);
            let points = 2 * (along + 1);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, points, across * parts);
        };
        let [wide, high] = self.size;
        unsafe {
            gl.uniform_4_f32_slice(values.at("uView").as_ref(), &solid.view);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.depth_func(glow::LESS);
            gl.clear_depth_f32(1.0);

            // What is read as its shadow cannot be bound while it is drawn.
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(smooth.from_light));
            gl.viewport(0, 0, SHADOW, SHADOW);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            draw(solid.coarse(), true);
            gl.bind_texture(glow::TEXTURE_2D, Some(smooth.shadow));

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(smooth.target));
            gl.viewport(0, 0, wide, high);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            draw(solid.grid, false);
            gl.disable(glow::DEPTH_TEST);

            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(smooth.target));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(on.target));
            let (light, plain) = (glow::COLOR_BUFFER_BIT, glow::NEAREST);
            gl.blit_framebuffer(0, 0, wide, high, 0, 0, wide, high, light, plain);
        }
    }
}

impl Card {
    fn draw(&mut self, painter: &Painter, info: &egui::PaintCallbackInfo, shot: &Shot) -> bool {
        if self.failed {
            return false;
        }
        let gl = painter.gl();
        let before = unsafe { gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING) };
        let drawn = self.try_draw(gl, before, info, shot);
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.bind_framebuffer(glow::FRAMEBUFFER, before);
            gl.bind_vertex_array(None);
            gl.active_texture(glow::TEXTURE0);
        }
        if let Err(error) = &drawn {
            log::warn!("the visuals cannot be drawn here: {}", error.trim());
            self.clear(gl);
            self.failed = true;
        }
        drawn.unwrap_or(false)
    }

    /// Goes one step further with the programs, `wanted` before the other
    /// designs. Whether the ones all designs share are there.
    fn build(&mut self, gl: &glow::Context, wanted: usize) -> Result<bool, String> {
        if let Some(tools) = &mut self.tools {
            if !tools.complete() {
                tools.collect(gl, wanted, &mut self.ready)?;
            }
            return Ok(true);
        }
        match self.making.take() {
            None => self.making = Some(Making::new(gl)?),
            Some(making) if making.done(gl) => {
                self.tools = Some(making.finish(gl)?);
                for (ready, design) in self.ready.iter_mut().zip(&DESIGNS) {
                    *ready = matches!(design.kind, Kind::Ribbons(_));
                }
                return Ok(true);
            }
            making => self.making = making,
        }
        Ok(false)
    }

    /// Whether there is nothing left to build.
    fn complete(&self) -> bool {
        self.failed || self.tools.as_ref().is_some_and(Tools::complete)
    }

    /// Lets go of the sheets, which take the most, and keeps the programs:
    /// building them again would make the next full screen wait.
    fn rest(&mut self, gl: &glow::Context) {
        if let Some(sheets) = self.sheets.take() {
            sheets.delete(gl);
        }
        self.coming = None;
    }

    fn try_draw(
        &mut self,
        gl: &glow::Context,
        window: Option<glow::Framebuffer>,
        info: &egui::PaintCallbackInfo,
        shot: &Shot,
    ) -> Result<bool, String> {
        let view = info.viewport_in_pixels();
        if view.width_px < 2 || view.height_px < 2 {
            return Ok(true);
        }
        // Past this many lines the difference no longer shows, only the cost.
        let scale = (1440.0 / view.height_px as f32).min(1.0);
        let size = [view.width_px, view.height_px].map(|side| (side as f32 * scale) as i32);
        if !self.build(gl, shot.to.design)? || !self.ready[shot.to.design] {
            return Ok(false);
        }
        if self
            .sheets
            .as_ref()
            .is_none_or(|sheets| sheets.size != size)
        {
            if let Some(old) = self.sheets.take() {
                old.delete(gl);
            }
            self.sheets = Some(Sheets::new(gl, size)?);
            self.coming = None;
        }
        let (Some(tools), Some(sheets)) = (&self.tools, &mut self.sheets) else {
            return Err("nothing to draw with".into());
        };
        let (from, to) = (&shot.from, &shot.to);
        let there = self.ready[from.design];
        let morph = if there { shot.morph } else { 0.0 };
        let now = [if morph > 0.0 { from } else { to }.design, to.design];
        let solid = |design: usize| matches!(DESIGNS[design].kind, Kind::Solid(_));
        if sheets.smooth.is_none() && now.into_iter().any(solid) {
            sheets.smooth = Some(Smooth::new(gl, size)?);
        }
        let sheets = &*sheets;
        fill(gl, tools.past, BANDS, shot.past.as_flattened());
        let desk = Desk {
            gl,
            tools,
            shot,
            size,
        };
        unsafe {
            gl.bind_vertex_array(Some(tools.empty));
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
        }

        let coming = (morph > 0.0).then_some(to.design);
        let new = coming.is_none() || self.coming != coming || shot.still;
        let due = taking_turns(self.turn, new, now, shot.step);
        self.coming = coming;
        if due[0] {
            let first = if morph > 0.0 { from } else { to };
            desk.design(first, &sheets.one, &sheets.raw, sheets.smooth.as_ref());
        }
        let ease = morph * morph * (3.0 - 2.0 * morph);
        let mut wake = DESIGNS[to.design].wake;
        let mut picture = &sheets.one;
        if morph > 0.0 {
            if due[1] {
                desk.design(to, &sheets.two, &sheets.raw, sheets.smooth.as_ref());
            }
            sheets.both.paint_on(gl);
            let values = desk.take_up(&tools.blend, to);
            values.picture("uOne", 0, sheets.one.texture);
            values.picture("uTwo", 1, sheets.two.texture);
            values.number("uMorph", ease);
            desk.cover();
            picture = &sheets.both;
            for (value, before) in wake.iter_mut().zip(DESIGNS[from.design].wake) {
                *value = before + (*value - before) * ease;
            }
        }
        let [keep, zoom, twist, warp, add, bright, sky] = wake;
        // How much of the last moment is left, for what fades in `time` seconds.
        let settle = |time: f32| match shot.still {
            true => 0.0,
            false => (-shot.step / time).exp(),
        };

        // What is the same through every design runs on the journey's own time.
        let (old, new) = (&sheets.trails[self.turn], &sheets.trails[1 - self.turn]);
        self.turn = 1 - self.turn;
        new.paint_on(gl);
        let values = desk.take_up(&tools.feed, &shot.whole);
        values.picture("uOld", 0, old.texture);
        values.picture("uNow", 1, picture.texture);
        for (name, value) in [
            ("uKeep", settle(keep.max(0.01))),
            ("uStep", if shot.still { 1.0 } else { shot.step }),
            ("uZoom", zoom),
            ("uTwist", twist),
            ("uWarp", warp),
            ("uAdd", add),
        ] {
            values.number(name, value);
        }
        desk.cover();

        let values = Values {
            gl,
            program: &tools.soft,
        };
        unsafe { gl.use_program(Some(tools.soft.id)) };
        let mut last = picture;
        values.picture("uToo", 1, new.texture);
        values.number("uMixed", add);
        for sheet in &sheets.glows {
            sheet.paint_on(gl);
            values.picture("uFrom", 0, last.texture);
            unsafe {
                gl.uniform_2_f32(
                    values.at("uTexel").as_ref(),
                    1.0 / last.size[0] as f32,
                    1.0 / last.size[1] as f32,
                );
            }
            desk.cover();
            values.number("uMixed", 0.0);
            last = sheet;
        }

        // The eye gets used to how light it is, slower than a beat.
        sheets.meter.paint_on(gl);
        let values = Values {
            gl,
            program: &tools.meter,
        };
        unsafe {
            gl.use_program(Some(tools.meter.id));
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        }
        values.picture("uGlow4", 0, last.texture);
        values.number("uFollow", 1.0 - settle(0.6));
        desk.cover();

        unsafe {
            gl.disable(glow::BLEND);
            // A preview can be half scrolled out of its page.
            let clip = info.clip_rect_in_pixels();
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(
                clip.left_px,
                clip.from_bottom_px,
                clip.width_px,
                clip.height_px,
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, window);
            gl.viewport(
                view.left_px,
                view.from_bottom_px,
                view.width_px,
                view.height_px,
            );
        }
        let values = desk.take_up(&tools.finish, &shot.whole);
        values.picture("uScene", 0, picture.texture);
        values.picture("uTrail", 1, new.texture);
        for (at, name) in ["uGlow1", "uGlow2", "uGlow3", "uGlow4"]
            .into_iter()
            .enumerate()
        {
            values.picture(name, 2 + at as u32, sheets.glows[at + 1].texture);
        }
        values.picture("uMeter", 6, sheets.meter.texture);
        values.number("uBlur", shot.blur);
        // One that adds up is its trails; the rest have them behind.
        values.number("uSceneGain", 1.0 - 0.85 * add);
        values.number("uTrailGain", bright);
        values.number("uSky", sky);
        desk.cover();
        Ok(true)
    }

    fn clear(&mut self, gl: &glow::Context) {
        if let Some(sheets) = self.sheets.take() {
            sheets.delete(gl);
        }
        self.ready = Default::default();
        if let Some(making) = self.making.take() {
            for Started { id, shaders } in making.started {
                unsafe {
                    for shader in shaders {
                        gl.delete_shader(shader);
                    }
                    gl.delete_program(id);
                }
            }
        }
        if let Some(tools) = self.tools.take() {
            let whole = [
                tools.relief,
                tools.lens,
                tools.ribbons,
                tools.feed,
                tools.blend,
                tools.soft,
                tools.meter,
                tools.finish,
            ];
            let scenes = tools.scenes.into_iter().flatten().chain(whole);
            let waiting = tools.waiting.into_iter().map(|(_, started)| {
                for shader in started.shaders {
                    unsafe { gl.delete_shader(shader) };
                }
                started.id
            });
            unsafe {
                for id in scenes.map(|program| program.id).chain(waiting) {
                    gl.delete_program(id);
                }
                gl.delete_texture(tools.past);
                gl.delete_vertex_array(tools.empty);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [bool; DESIGNS.len()] = [true; DESIGNS.len()];
    const DT: f32 = 1.0 / 72.0;

    fn usual() -> Plan {
        Plan::of(&crate::settings::Settings::default())
    }

    fn noisy(chaos: f32) -> Heard {
        let mut heard = Heard::default();
        heard.tone.chaos = chaos;
        heard
    }

    /// It visits every design, never jumps, and rests when the music does.
    #[test]
    fn every_sculpture_brings_its_shape_and_its_matter() {
        for design in &DESIGNS {
            let Kind::Solid(solid) = design.kind else {
                continue;
            };
            let name = design.name;
            assert!(solid.source.contains("Spot form("), "{name}");
            assert!(solid.source.contains("Matter matter("), "{name}");
            let faces = |[along, across, parts]: [i32; 3]| 2 * along * across * parts;
            assert!((0..=2_000_000).contains(&faces(solid.grid)), "{name}");
            // The shadow is of the same thing, with as much or less in it.
            assert!(faces(solid.coarse()) <= faces(solid.grid), "{name}");
            assert!(solid.coarse().iter().all(|steps| *steps > 0), "{name}");
        }
    }

    #[test]
    fn two_sculptures_take_turns_only_where_frames_are_short() {
        let at = |name: &str| names().position(|design| design == name).unwrap_or(0);
        let (heavy, light) = ([at("quill"), at("ferro")], [at("ink"), at("storm")]);
        let fast = 1.0 / 144.0;
        // Both have to be there before either can wait.
        assert_eq!(taking_turns(0, true, heavy, fast), [true; 2]);
        assert_eq!(taking_turns(0, false, heavy, fast), [true, false]);
        assert_eq!(taking_turns(1, false, heavy, fast), [false, true]);
        assert_eq!(taking_turns(0, false, heavy, 1.0 / 60.0), [true; 2]);
        assert_eq!(taking_turns(0, false, light, fast), [true; 2]);
    }

    #[test]
    fn the_hand_comes_and_goes_without_a_jump() {
        let mut hand = Hand::default();
        let mut last = 0.0;
        for _ in 0..144 {
            hand.feel(true, false, 1.0 / 144.0);
            assert!(hand.there >= last && hand.there - last < 0.05);
            last = hand.there;
        }
        assert!(hand.there > 0.9 && hand.press == 0.0);
        hand.feel(true, true, 0.1);
        assert!(hand.press > 0.5);
        for _ in 0..(144 * 5) {
            hand.feel(false, false, 1.0 / 144.0);
        }
        assert!(hand.there < 0.01 && hand.press < 0.01);
    }

    #[test]
    fn the_journey_visits_every_design_and_rests_with_the_music() {
        for seed in [1, 77, 4_000_000_000] {
            let mut route = Route::new(seed, &ALL);
            let (mut seen, mut last) = (vec![route.to.design], route.to.design);
            for i in 0..(72 * 60 * 24) {
                let morph = route.morph;
                // Quiet and noisy songs, three minutes each.
                let chaos = [0.2, 0.8][i / (72 * 180) % 2];
                route.step(DT, &noisy(chaos), true, &ALL, &usual());
                assert!(route.morph == 0.0 || route.morph - morph < 0.02);
                if route.to.design != last {
                    last = route.to.design;
                    seen.push(last);
                }
            }
            for (at, design) in DESIGNS.iter().enumerate() {
                assert!(seen.contains(&at), "never at {}", design.name);
            }
            assert!(seen.windows(2).all(|pair| pair[0] != pair[1]), "{seen:?}");
        }
    }

    /// Without a sound, or paused, it goes on by itself, and a drum still
    /// stands out of that.
    #[test]
    fn it_never_stands_still() {
        let silence = Heard::default();
        for playing in [true, false] {
            let mut route = Route::new(5, &ALL);
            for _ in 0..72 * 4 {
                route.step(DT, &silence, playing, &ALL, &usual());
            }
            let (time, flow) = (route.time, route.flow);
            for _ in 0..72 {
                route.step(DT, &silence, playing, &ALL, &usual());
            }
            assert!(route.time - time > 0.7, "{}", route.time - time);
            assert!(route.flow - flow > 0.25, "{}", route.flow - flow);
        }
        let mut drum = noisy(0.0);
        drum.beats[0] = (0.03, 0.9);
        assert!(Pulse::of(&drum).thrust(ROAM) > 5.0 * Pulse::of(&silence).thrust(ROAM));
    }

    /// Noise takes it to the wild designs, and silence out of them.
    #[test]
    fn noise_leads_to_the_wild_designs() {
        let mood = |route: &Route| DESIGNS[route.to.design].mood;
        for seed in [3, 50, 999] {
            let mut route = Route::new(seed, &ALL);
            let mut moods = Vec::new();
            for (chaos, seconds) in [(1.0, 240), (0.0, 240)] {
                let mut sum = 0.0;
                for i in 0..72 * seconds {
                    let mut heard = noisy(chaos);
                    heard.beats[0] = ((i % 36) as f32 * DT, 0.5);
                    route.step(DT, &heard, true, &ALL, &usual());
                    sum += mood(&route);
                }
                moods.push(sum / (72 * seconds) as f32);
            }
            assert!(moods[0] > 0.68 && moods[1] < 0.32, "{moods:?}");
        }
    }

    /// A design the card has not built yet waits for its turn.
    #[test]
    fn it_only_goes_where_the_card_is_ready() {
        let mut ready = [false; DESIGNS.len()];
        ready[4] = true;
        ready[9] = true;
        let mut route = Route::new(12, &ALL);
        for _ in 0..20 {
            route.morph = 0.0;
            route.leave(TURN, &ready);
            assert!(ready[route.to.design]);
        }
    }

    /// Full screen can open with every design built, and the preview starts on
    /// one alone: nothing was left before, but the card asks for both ends.
    #[test]
    fn both_ends_of_a_journey_are_designs_from_the_first_picture() {
        for seed in 0..200 {
            let one: Ready = std::array::from_fn(|at| at == seed as usize % DESIGNS.len());
            for ready in [ALL, one] {
                let mut route = Route::new(seed, &ready);
                for _ in 0..3 {
                    let heard = Heard::default();
                    let shot = Shot::of(&route, heard, DT, 1.0, [[0.0; 3]; 4]);
                    assert!(ready[shot.from.design] && ready[shot.to.design]);
                    route.step(DT, &heard, true, &ready, &usual());
                    route.hurry(&ready);
                }
            }
        }
    }

    /// A strong beat ends a stay that has lasted, a turn of the song ends any.
    #[test]
    fn a_strong_beat_or_a_turn_of_the_song_opens_the_next_design() {
        let (mut route, plan) = (Route::new(5, &ALL), usual());
        route.wild = DESIGNS[route.to.design].mood;
        let mut heard = noisy(route.wild);
        for i in 0..(72 * 12) {
            heard.beats[0] = ((i % 36) as f32 * DT, 0.9);
            if route.stayed < plan.stay[0] {
                assert_eq!(route.morph, 0.0);
            }
            route.step(DT, &heard, true, &ALL, &usual());
        }
        assert!(route.morph > 0.0 && route.travel == plan.travel);
        while route.morph > 0.0 || route.stayed < 3.5 {
            route.step(DT, &heard, true, &ALL, &usual());
        }
        heard.turn = (0.0, 1.0);
        route.step(DT, &heard, true, &ALL, &usual());
        assert!(route.morph > 0.0 && route.travel == TURN);
    }

    /// Only what was chosen comes, for as long as was asked.
    #[test]
    fn the_listener_chooses_the_designs_and_how_long_they_stay() {
        let off: Vec<String> = names()
            .filter(|name| !["folds", "storm", "coral"].contains(name))
            .map(str::to_owned)
            .collect();
        let ready = allowed(&off, ALL, false);
        assert_eq!(ready.iter().filter(|ready| **ready).count(), 3);
        let mut settings = crate::settings::Settings {
            surco_visual_beat: false,
            surco_visual_seconds: 40,
            ..Default::default()
        };
        let plan = Plan::of(&settings);
        let (mut route, mut changes, mut last) = (Route::new(9, &ready), Vec::new(), 0.0);
        let mut heard = noisy(0.9);
        for i in 0..72 * 200 {
            let now = i as f32 * DT;
            heard.beats[0] = (now % 0.5, 1.0);
            heard.turn = (now % 7.0, 1.0);
            let before = route.to.design;
            route.step(DT, &heard, true, &ready, &plan);
            assert!(ready[route.to.design]);
            if route.to.design != before {
                changes.push(now - last);
                last = now;
            }
        }
        // Forty seconds, and the way there.
        assert!(changes.len() == 4, "{changes:?}");
        assert!(
            changes.iter().all(|stay| (39.0..44.0).contains(stay)),
            "{changes:?}"
        );

        settings.surco_visual_seconds = 0;
        settings.surco_visual_beat = true;
        let (plan, first) = (Plan::of(&settings), route.to.design);
        route.arrive();
        for i in 0..72 * 300 {
            heard.turn = ((i as f32 * DT) % 7.0, 1.0);
            route.step(DT, &heard, true, &ready, &plan);
        }
        assert_eq!(route.to.design, first, "one for the whole song");
    }

    /// The one that is left stays, and with none left any will do.
    #[test]
    fn one_design_alone_stays_and_none_means_all() {
        let mut off: Vec<String> = names().skip(1).map(str::to_owned).collect();
        let ready = allowed(&off, ALL, false);
        let mut route = Route::new(4, &ready);
        route.hurry(&ready);
        for _ in 0..72 * 60 {
            route.step(DT, &noisy(0.0), true, &ready, &usual());
            assert_eq!((route.to.design, route.morph), (0, 0.0));
        }
        off.push(names().next().unwrap().to_owned());
        assert_eq!(allowed(&off, ALL, false), ALL);
        // What only motion draws cannot be all there is without motion.
        let trails = |at: usize| DESIGNS[at].only_trails();
        let off: Vec<String> = (0..DESIGNS.len())
            .filter(|at| !trails(*at))
            .map(|at| DESIGNS[at].name.to_owned())
            .collect();
        let still = allowed(&off, ALL, true);
        assert!((0..DESIGNS.len()).all(|at| still[at] != trails(at)));
    }

    /// Softly, the same drum moves it less, and the made-up song moves it.
    #[test]
    fn a_calm_journey_answers_the_same_drum_more_softly() {
        let mut heard = made_up(0.03);
        assert!(heard.beats[0].0 < 0.04 && heard.tone.expression.id == 1);
        heard.tone.attack = 1.0;
        let mut pulse = Pulse::default();
        for _ in 0..6 {
            pulse.follow(&heard, 1.0, 1.0 / 144.0);
        }
        let calm = pulse.softened(CALM);
        assert!(calm.kick < 0.5 * pulse.kick && calm.thrust(ROAM) < 0.7 * pulse.thrust(ROAM));
        assert_eq!(calm.low, pulse.low);
    }

    /// Asked again on the way, it hurries there and goes on.
    #[test]
    fn asking_twice_goes_two_designs_on() {
        let mut route = Route::new(8, &ALL);
        let mut seen = vec![route.to.design];
        route.hurry(&ALL);
        seen.push(route.to.design);
        route.hurry(&ALL);
        for _ in 0..72 {
            route.step(DT, &noisy(0.4), true, &ALL, &usual());
        }
        seen.push(route.to.design);
        seen.dedup();
        assert_eq!(seen.len(), 3);
    }

    /// With reduced motion nothing steps, so the next design must be there
    /// at once, and it cannot be one that only motion draws.
    #[test]
    fn without_motion_the_next_design_is_just_there() {
        let ready = std::array::from_fn(|design| !DESIGNS[design].only_trails());
        assert!(ready.contains(&false));
        let mut route = Route::new(21, &ALL);
        for _ in 0..60 {
            let before = route.to.design;
            route.hurry(&ready);
            route.arrive();
            assert_ne!(route.to.design, before);
            assert!(ready[route.to.design]);
            assert_eq!(route.morph, 0.0);
        }
    }

    /// What is drawn just before the beat grows without a jump, also where
    /// one beat hands over to the next.
    #[test]
    fn the_beat_to_come_gathers_and_lets_go() {
        let at = |next: f32| {
            let (every, trust) = (0.5, 1.0);
            wind(Pace { every, next, trust })
        };
        assert!(at(0.45) < 0.3 && at(0.30) < 0.05);
        assert!(at(0.10) > 0.5 && at(0.01) > 0.95 && at(0.499) > 0.9);
        assert_eq!(wind(Pace::default()), 0.0);
    }

    /// The sound comes in packets; the picture moves on in between.
    #[test]
    fn what_holds_between_attacks_moves_without_steps() {
        let mut heard = Heard::default();
        let mut shown = Pulse::default();
        heard.tone.low = 1.0;
        heard.tone.attack = 1.0;
        heard.tone.punch = [1.0, 0.0, 0.0, 0.0];
        let mut last = 0.0;
        for _ in 0..14 {
            shown.follow(&heard, 1.0, 1.0 / 144.0);
            assert!(shown.low > last && shown.low - last < 0.5);
            last = shown.low;
        }
        // Within a tenth of a second it is all there, and an attack that no
        // drum was told from pushes as well.
        assert!(shown.low > 0.99 && shown.kick > 0.99);
        assert_eq!(shown.snare, 0.0);
    }

    #[test]
    fn an_accent_moves_the_first_frame_and_late_labels_cannot_double_it() {
        let mut heard = Heard::default();
        let mut shown = Pulse::default();
        heard.tone.attack = 1.0;
        shown.follow(&heard, 1.0, 1.0 / 144.0);
        assert!((0.2..0.3).contains(&shown.kick));
        heard.tone.attack = 0.0;
        heard.tone.punch = [1.0; 4];
        for _ in 0..16 {
            shown.follow(&heard, 1.0, 1.0 / 144.0);
        }
        assert!((0.5..0.6).contains(&shown.kick));
        assert!(shown.snare < 0.7 && shown.note < 0.7);
    }

    #[test]
    fn isolated_syllables_keep_colour_without_a_drum_thrust() {
        let mut heard = Heard::default();
        let mut shown = Pulse::default();
        heard.tone.restraint = 1.0;
        heard.tone.mid = 0.9;
        for _ in 0..45 {
            shown.follow(&heard, 1.0, 1.0 / 144.0);
        }
        heard.tone.attack = 1.0;
        heard.tone.punch = [1.0; 4];
        for _ in 0..8 {
            shown.follow(&heard, 1.0, 1.0 / 144.0);
            assert!(shown.mid > 0.8 && shown.kick < 0.1 && shown.snare < 0.1);
            assert!(shown.thrust(0.10) < 1.3);
        }
        heard.tone.restraint = 0.0;
        for _ in 0..4 {
            shown.follow(&heard, 1.0, 1.0 / 144.0);
        }
        assert!(shown.kick > 0.9 && shown.snare > 0.9);
    }

    /// Between drums the noise and the journey hold back; on them they surge.
    #[test]
    fn drums_thrust_the_journey_and_stand_out_of_the_noise() {
        let at = |age: f32| {
            let mut heard = noisy(1.0);
            heard.beats[0] = (age, 0.9);
            Pulse::of(&heard)
        };
        assert!(at(0.03).thrust(ROAM) > 4.0 * at(0.5).thrust(ROAM));
        assert!(at(0.03).chaos > 1.7 * at(0.5).chaos);
        // With no drums at all, nothing but noise is left.
        assert!(at(9.0).chaos > 0.99);
        assert_eq!(push((0.0, 1.0), 6.5), 0.0);
        assert!(push((0.02, 1.0), 6.5) > 0.7);
        assert_eq!(push((99.0, 1.0), 6.5), 0.0);
    }

    #[test]
    fn four_distinct_colours_come_from_any_cover() {
        for cover in [Color32::RED, Color32::BLUE, Color32::BROWN, Color32::GOLD] {
            let colours = colours(Some(cover), &[cover], 0.0);
            for (i, a) in colours.iter().enumerate() {
                for b in &colours[..i] {
                    let apart: f32 = a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum();
                    assert!(apart > 0.05, "{cover:?}: {colours:?}");
                }
            }
        }
        let greys = colours(Some(Color32::GRAY), &[Color32::WHITE], 0.0);
        assert!(greys[0].iter().all(|c| (c - greys[0][0]).abs() < 0.15));
    }
}

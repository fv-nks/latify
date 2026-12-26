//! What the music sets free in the visuals. A leading note, or a great blow
//! when no note leads, becomes an event with weight: it starts fast, goes a
//! little too far and settles late. The designs decide what it does to them.
//!
//! It only reads what the ear already found (`src/surco_ear/lead.rs`).
use crate::surco_ear::Expression;

/// How many may be under way at once.
pub const ACTS: usize = 3;

#[derive(Clone, Copy, Debug)]
struct Act {
    /// Its own number, from 0 to 1, from which each design draws a place and a
    /// direction.
    seed: f32,
    age: f32,
    force: f32,
    /// How far it has opened and how fast it goes on.
    open: f32,
    speed: f32,
    /// How far its note is bent, which has weight too, and how fast it turns.
    bend: f32,
    turn: f32,
    /// How much of its note still sounds.
    held: f32,
    /// Whether the note that sounds now is its own.
    leads: bool,
}

impl Default for Act {
    fn default() -> Self {
        Self {
            seed: 0.0,
            age: 99.0,
            force: 0.0,
            open: 0.0,
            speed: 0.0,
            bend: 0.0,
            turn: 0.0,
            held: 0.0,
            leads: false,
        }
    }
}

/// The last events, and what gathers until the next one.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gestures {
    acts: [Act; ACTS],
    note: Option<u32>,
    impact: f32,
    since: f32,
    count: u32,
    pub load: f32,
}

/// The same numbers for the same event, with nothing in common from one to
/// the next.
fn scatter(count: u32) -> f32 {
    let mut n = count.wrapping_mul(0x9E37_79B1);
    n ^= n >> 15;
    n = n.wrapping_mul(0x85EB_CA77);
    n ^= n >> 13;
    (n % 4096) as f32 / 4096.0
}

fn ease(from: &mut f32, to: f32, dt: f32, seconds: f32) {
    *from += (to - *from) * (1.0 - (-dt / seconds).exp());
}

impl Gestures {
    pub fn follow(&mut self, music: &Expression, power: f32, wind: f32, dt: f32) {
        // A spring needs small steps: a slow frame takes several.
        let steps = (dt / 0.007).ceil().clamp(1.0, 16.0);
        for step in 0..steps as u32 {
            self.step(music, power, wind, dt / steps, step == 0);
        }
    }

    fn step(&mut self, music: &Expression, power: f32, wind: f32, dt: f32, first: bool) {
        self.since += dt;
        if first {
            // What sounded before anyone looked is not news.
            let new = self.note.is_some_and(|note| note != music.id) && music.id != 0;
            let blow = music.impact > 0.45 && self.impact <= 0.45 && self.since > 0.9;
            self.note = Some(music.id);
            self.impact = music.impact;
            if new {
                self.strike(music.force, true);
            } else if blow {
                self.strike(0.8 * music.impact, false);
            }
        }
        // The longer nothing is set free, the harder the next one breaks out.
        let want = 0.75 * (self.since / 3.5).min(1.0) * (0.35 + 0.65 * power)
            + 0.6 * music.tension
            + 0.12 * wind;
        let want = want.min(1.0);
        let time = if want > self.load { 0.9 } else { 0.07 };
        ease(&mut self.load, want, dt, time);
        for act in &mut self.acts {
            act.age = (act.age + dt).min(99.0);
            let hold = if act.leads { music.hold } else { 0.0 };
            let time = if hold > act.held { 0.05 } else { 0.22 };
            ease(&mut act.held, hold, dt, time);
            // The blow itself, and then what the note still holds open.
            let blow = (-7.0 * (act.age - 0.05).max(0.0)).exp();
            let want = act.force * blow.max(0.62 * act.held * (-0.35 * act.age).exp());
            // It gives way at once and comes back slowly.
            let (pull, drag) = if want > act.open {
                (24.0, 0.52)
            } else {
                (6.5, 0.85)
            };
            act.speed += dt * (pull * pull * (want - act.open) - 2.0 * drag * pull * act.speed);
            act.open += dt * act.speed;
            let bend = if act.leads {
                music.bend
            } else {
                act.bend * (-1.2 * dt).exp()
            };
            act.turn += dt * (196.0 * (bend - act.bend) - 12.6 * act.turn);
            act.bend += dt * act.turn;
        }
    }

    fn strike(&mut self, force: f32, leads: bool) {
        // It takes the place of the one that is most at rest.
        let busy = |act: &Act| act.open.abs() + if act.age < 0.3 { 0.5 } else { 0.0 };
        let mut rest = 0;
        for at in 1..ACTS {
            if busy(&self.acts[at]) < busy(&self.acts[rest]) {
                rest = at;
            }
        }
        self.count = self.count.wrapping_add(1);
        for act in &mut self.acts {
            act.leads = false;
        }
        self.acts[rest] = Act {
            seed: scatter(self.count),
            age: 0.0,
            force: (force * (0.62 + 0.55 * self.load)).min(1.0),
            leads,
            ..Act::default()
        };
        self.since = 0.0;
    }

    /// The same events, `by` as strong.
    pub fn softened(mut self, by: f32) -> Self {
        for act in &mut self.acts {
            act.force *= by;
            act.open *= by;
            act.speed *= by;
        }
        self
    }

    /// Number, age, force and how far open: `uAct` in `src/voyage/common.glsl`.
    pub fn acts(&self) -> [[f32; 4]; ACTS] {
        self.acts
            .map(|act| [act.seed, act.age, act.force, act.open])
    }

    /// Bend, speed and what still sounds: `uArc`.
    pub fn arcs(&self) -> [[f32; 4]; ACTS] {
        self.acts.map(|act| [act.bend, act.speed, act.held, 0.0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(gestures: &mut Gestures, music: &Expression, seconds: f32) -> Vec<f32> {
        (0..(seconds * 144.0) as usize)
            .map(|_| {
                gestures.follow(music, 0.8, 0.0, 1.0 / 144.0);
                gestures.acts().map(|act| act[3]).into_iter().sum()
            })
            .collect()
    }

    fn note(id: u32) -> Expression {
        Expression {
            id,
            force: 0.9,
            hold: 1.0,
            ..Expression::default()
        }
    }

    #[test]
    fn a_note_breaks_out_once_and_comes_to_rest() {
        let mut gestures = Gestures::default();
        let quiet = play(&mut gestures, &Expression::default(), 4.0);
        assert!(quiet.iter().all(|open| open.abs() < 1e-6));
        let load = gestures.load;
        assert!(load > 0.4, "{load}");
        let held = play(&mut gestures, &note(1), 1.0);
        let peak = held.iter().copied().fold(0.0, f32::max);
        let at = held.iter().position(|open| *open == peak).unwrap();
        assert!(peak > 0.7 && at < 32, "{peak} after {at} frames");
        // It starts within two frames, without a jump, and what gathered is gone.
        assert!(held[1] > 0.01);
        assert!(held.windows(2).all(|two| (two[1] - two[0]).abs() < 0.14));
        // A held note keeps it open; without it, it closes.
        assert!(held[143] > 0.25 && gestures.load < load);
        let after = play(
            &mut gestures,
            &Expression {
                hold: 0.0,
                ..note(1)
            },
            2.5,
        );
        assert!(after.last().unwrap().abs() < 0.02);
    }

    #[test]
    fn a_short_note_lets_go_sooner_and_no_two_are_alike() {
        let run = |hold| {
            let mut gestures = Gestures::default();
            play(&mut gestures, &Expression::default(), 1.0);
            play(&mut gestures, &Expression { hold, ..note(1) }, 0.8)[114]
        };
        assert!(run(1.0) > 3.0 * run(0.0));
        let seeds: Vec<f32> = (1..200).map(scatter).collect();
        let (left, near) = seeds.windows(2).fold((0, 0), |(left, near), two| {
            (
                left + usize::from(two[0] < 0.5),
                near + usize::from((two[1] - two[0]).abs() < 0.05),
            )
        });
        assert!((80..120).contains(&left) && near < 40, "{left} {near}");
    }

    #[test]
    fn a_bend_arrives_with_weight_and_slow_frames_agree() {
        let finish = |fps: f32| {
            let mut gestures = Gestures::default();
            gestures.follow(&Expression::default(), 0.8, 0.0, 1.0 / fps);
            let bent = Expression {
                bend: 2.0,
                ..note(1)
            };
            let mut most = 0.0_f32;
            for _ in 0..(fps * 0.6) as usize {
                gestures.follow(&bent, 0.8, 0.0, 1.0 / fps);
                most = most.max(gestures.arcs().map(|arc| arc[0]).into_iter().sum());
            }
            let open: f32 = gestures.acts().map(|act| act[3]).into_iter().sum();
            (most, open)
        };
        let (fast, slow) = (finish(144.0), finish(30.0));
        // It goes past the note and swings back.
        assert!(fast.0 > 2.05 && fast.0 < 2.8, "{fast:?}");
        assert!((fast.1 - slow.1).abs() < 0.05, "{fast:?} {slow:?}");
        assert!(slow.0.is_finite() && slow.0 < 2.9);
    }

    #[test]
    fn a_great_blow_is_an_event_too_but_only_now_and_then() {
        let mut gestures = Gestures::default();
        let mut events = 0;
        for beat in 0..8 {
            for frame in 0..36 {
                let impact = (0.9 - frame as f32 * 0.03).max(0.0);
                let before = gestures.count;
                let music = Expression {
                    impact,
                    ..Expression::default()
                };
                gestures.follow(&music, 0.8, 0.0, 1.0 / 144.0);
                events += gestures.count - before;
            }
            assert!(events > 0 || beat < 4);
        }
        assert!((1..=3).contains(&events), "{events}");
    }
}

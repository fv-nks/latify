//! Turns music into the few numbers the full-screen visuals move with: each
//! drum, the bass, how full every part is and how much noise there is.
//!
//! It works sample by sample and knows nothing of where the sound comes from,
//! so a made-up song tests it exactly (`src/surco_listen.rs` brings the real
//! one).

#[path = "surco_ear/lead.rs"]
mod lead;
pub use lead::Expression;

pub const BANDS: usize = 32;
pub const RATE: f32 = 48_000.0;
const SIZE: usize = 1024;
const HALF: usize = SIZE / 2;
/// A new look every 5.3 ms.
const HOP: usize = 256;
const STEP: f32 = HOP as f32 / RATE;
/// The deep part is heard apart, slower: one sample in eight, 43 ms at once.
const DEEP: usize = 256;
const EVERY: usize = 8;
/// How many looks back the tempo is sought in: five and a half seconds.
const MEMORY: usize = 1024;
/// How many beats in a row the pulse may give by itself, in a mix too dense to
/// tell the drum and in a clear one, where no drum means there is none. A song
/// has to show a drum before it gives any.
const KEPT: [u32; 2] = [6, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A bass drum, or whatever carries the beat.
    Beat,
    Snare,
    Hat,
    /// A bass note begins.
    Note,
    /// The song turns into another part: the band comes in, or it all stops.
    Turn,
}

/// An attack: when, counted in samples since the start, and how hard.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub kind: Kind,
    pub at: u64,
    pub force: f32,
}

/// The beat as it goes on by itself, which tells the next one before it falls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pace {
    /// Seconds from one beat to the next, or 0 until that is known.
    pub every: f32,
    /// Seconds until the next one.
    pub next: f32,
    /// How sure this is, from 0 to 1.
    pub trust: f32,
}

/// What holds between attacks, each from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub expression: Expression,
    pub pace: Pace,
    /// How full each part is, between its own quietest and loudest of late.
    pub low: f32,
    pub mid: f32,
    pub high: f32,
    /// How high the bass note is.
    pub pitch: f32,
    /// How loud this is for this song.
    pub power: f32,
    /// How much of it is noise: walls of distortion, feedback, hiss.
    pub chaos: f32,
    /// Short rise in broadband energy, before we can identify a drum.
    pub attack: f32,
    /// How far to pull back drum motion when the accompaniment drops out.
    pub restraint: f32,
    /// How hard the deep, the snare's part, the hiss and the notes have just
    /// struck: up with the sound itself, as far as it grows, and down again
    /// within a quarter second.
    pub punch: [f32; 4],
    pub spectrum: [f32; BANDS],
}

impl Default for Tone {
    fn default() -> Self {
        Self {
            expression: Expression::default(),
            pace: Pace::default(),
            low: 0.0,
            mid: 0.0,
            high: 0.0,
            pitch: 0.4,
            power: 0.0,
            chaos: 0.0,
            attack: 0.0,
            restraint: 0.0,
            punch: [0.0; 4],
            spectrum: [0.0; BANDS],
        }
    }
}

impl Tone {
    /// Keep estimated beats for tempo tracking, but do not start a new
    /// wave or change the scene on a syllable in a quiet passage.
    pub fn shows(&self, kind: Kind) -> bool {
        self.restraint < 0.75 || matches!(kind, Kind::Note | Kind::Turn)
    }
}

fn toward(value: &mut f32, target: f32, seconds: f32) {
    *value += (target - *value) * (1.0 - (-STEP / seconds).exp());
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let x = ((x - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Watches one part of the sound for sudden rises.
#[derive(Clone, Copy, Debug, Default)]
struct Onset {
    usual: f32,
    /// The strongest rise of the last few seconds.
    best: f32,
    last: u64,
    armed: bool,
    /// The attack that is still growing: since when, and how far it got.
    growing: Option<(u64, f32)>,
}

/// What a rise must pass to count.
struct Bar {
    least: f32,
    /// Times the usual of the last second.
    times: f32,
    /// A share of the strongest of the last few.
    share: f32,
    /// Seconds since the one before.
    rest: f32,
}

impl Onset {
    /// It counts only once the rise has fallen back since the last one, so a
    /// bass line does not pass for the drum over it.
    fn see(&mut self, rise: f32, bar: &Bar, now: u64) -> Option<f32> {
        let least = bar
            .least
            .max(self.usual * bar.times)
            .max(self.best * bar.share);
        // After a while without any, the strongest was of another passage.
        let quiet = now.saturating_sub(self.last) as f32 > 1.7 * RATE;
        self.best *= (-STEP / if quiet { 0.8 } else { 5.0 }).exp();
        self.usual += (rise.min(least * 2.0) - self.usual) * (STEP / 0.9);
        if rise > self.best {
            self.best += (rise - self.best) * 0.6;
        }
        if rise < least * 0.6 {
            self.armed = true;
        }
        let rested = now.saturating_sub(self.last) as f32 >= bar.rest * RATE;
        if rise > least && self.armed && rested {
            self.armed = false;
            self.last = now;
            return Some((rise / self.best).clamp(0.45, 1.0));
        }
        None
    }

    /// The same, but it waits up to 11 ms for the attack to reach its height,
    /// which tells how hard it is. Returns since when it grew too.
    fn see_whole(&mut self, rise: f32, bar: &Bar, now: u64) -> Option<(u64, f32)> {
        if self.see(rise, bar, now).is_some() {
            self.growing = Some((now, rise));
            return None;
        }
        let (since, most) = self.growing?;
        if rise > most && now - since < 2 * HOP as u64 {
            self.growing = Some((since, rise));
            return None;
        }
        self.growing = None;
        let force = most.max(rise) / self.best.max(1e-6);
        Some((since, force.clamp(0.25, 1.0)))
    }
}

/// One stretch of the sound, from `from` to `to` hertz: how suddenly it grows,
/// as the ear hears it, in decibels and against how loud it has been.
#[derive(Clone, Copy, Debug)]
struct Zone {
    keep: [f32; 2],
    held: [f32; 3],
    sum: f32,
    /// The power of each of the last looks, newest first.
    past: [f32; 8],
    peak: f32,
}

impl Zone {
    fn new(from: f32, to: f32) -> Self {
        let keep = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / RATE).exp();
        Self {
            keep: [keep(from), keep(to)],
            held: [0.0; 3],
            sum: 0.0,
            past: [0.0; 8],
            peak: 0.0,
        }
    }

    fn pass(&mut self, x: f32) {
        let [from, to] = self.keep;
        self.held[0] += to * (x - self.held[0]);
        self.held[1] += to * (self.held[0] - self.held[1]);
        self.held[2] += from * (self.held[1] - self.held[2]);
        self.sum += (self.held[1] - self.held[2]).powi(2);
    }

    /// How much it has just grown, from 0 to 1 at fifteen decibels. What stays
    /// far below its own loudest of late counts little.
    fn look(&mut self) -> f32 {
        self.past.rotate_right(1);
        self.past[0] = std::mem::take(&mut self.sum) / HOP as f32;
        let now = self.past[..3].iter().sum::<f32>() / 3.0;
        let before = self.past[3..].iter().sum::<f32>() / 5.0;
        self.peak = (self.peak * (-STEP / 5.0).exp()).max(now);
        if self.peak < 1e-9 {
            return 0.0;
        }
        let floor = self.peak * 0.003;
        let rise = 10.0 * ((now + floor) / (before + floor)).log10();
        let near = 1.0 + 10.0 * (now / self.peak).max(1e-9).log10() / 20.0;
        (rise * near.max(0.0) / 15.0).clamp(0.0, 1.0)
    }
}

/// Leaves only what is below the lowest notes of most instruments, where a
/// bass drum has its weight.
#[derive(Clone, Copy, Debug, Default)]
struct Lowpass(f32, f32);

impl Lowpass {
    fn pass(&mut self, x: f32) -> f32 {
        // Two poles at 110 Hz, with no resonance.
        let k = std::f32::consts::TAU * 110.0 / RATE;
        let step = k * (x - self.0 - std::f32::consts::SQRT_2 * self.1);
        self.1 += step;
        self.0 += k * self.1;
        self.0
    }
}

/// Where a level lies between its own quietest and loudest of the last
/// seconds. In a mix that is always full, the little that moves then shows
/// whole.
#[derive(Clone, Copy, Debug)]
struct Range {
    least: f32,
    most: f32,
    level: f32,
}

impl Default for Range {
    fn default() -> Self {
        Self {
            least: -60.0,
            most: -40.0,
            level: 0.0,
        }
    }
}

impl Range {
    /// `db` now; the level falls back over `fall` seconds.
    fn follow(&mut self, db: f32, fall: f32) -> f32 {
        const LEAST_SPAN: f32 = 9.0;
        let (rise, sink) = (
            if db > self.most { 0.03 } else { 9.0 },
            if db < self.least { 0.10 } else { 5.0 },
        );
        toward(&mut self.most, db, rise);
        toward(&mut self.least, db, sink);
        let span = (self.most - self.least).clamp(LEAST_SPAN, 30.0);
        let level = ((db - self.most + span) / span).clamp(0.0, 1.0).powf(1.7);
        let time = if level > self.level { 0.006 } else { fall };
        toward(&mut self.level, level, time);
        self.level
    }
}

/// Finds the pulse behind the attacks, to keep it through a passage so dense
/// that the drum drowns in it.
struct Pulse {
    rises: Vec<f32>,
    at: usize,
    /// In looks.
    period: f32,
    next: f32,
    trust: f32,
    /// How many times in a row the attacks fell elsewhere.
    astray: u32,
}

impl Default for Pulse {
    fn default() -> Self {
        Self {
            rises: vec![0.0; MEMORY],
            at: 0,
            period: 0.0,
            next: 0.0,
            trust: 0.0,
            astray: 0,
        }
    }
}

impl Pulse {
    /// Attacks are seen this many looks after they sound.
    const LATE: f32 = 2.4;

    fn pace(&self) -> Pace {
        if self.period <= 0.0 {
            return Pace::default();
        }
        let next = (self.next - Self::LATE).rem_euclid(self.period);
        Pace {
            every: self.period * STEP,
            next: next * STEP,
            trust: smooth(0.10, 0.42, self.trust),
        }
    }

    /// How much harder an attack must be to count right now: less where the
    /// beat falls, more where no part of it does.
    fn doubt(&self) -> f32 {
        if self.period <= 0.0 {
            return 1.0;
        }
        let near = |part: f32| {
            let part = self.period * part;
            let off = self.next.rem_euclid(part);
            let apart = off.min(part - off) * STEP / 0.034;
            (-apart * apart).exp()
        };
        let on = (0.56 * near(1.0))
            .max(0.42 * near(0.5))
            .max(0.36 * near(0.25));
        1.0 + self.pace().trust * (0.40 - on)
    }

    /// Whether a beat is due right now.
    fn due(&mut self, rise: f32) -> bool {
        self.rises[self.at % MEMORY] = rise;
        self.at += 1;
        if self.at.is_multiple_of(94) && self.at >= MEMORY / 2 {
            self.seek();
        }
        self.next -= 1.0;
        if self.period > 0.0 && self.next <= 0.0 {
            self.next += self.period;
            return true;
        }
        false
    }

    fn seek(&mut self) {
        // From 60 to 200 beats a minute.
        const SHORT: usize = 56;
        const LONG: usize = 188;
        let mean = self.rises.iter().sum::<f32>() / MEMORY as f32;
        // Oldest first.
        let past: Vec<f32> = (0..MEMORY)
            .map(|i| (self.rises[(self.at + i) % MEMORY] - mean).max(-mean))
            .collect();
        let alike = |lag: usize| {
            past[lag..]
                .iter()
                .zip(&past)
                .map(|(a, b)| a * b)
                .sum::<f32>()
                / (MEMORY - lag) as f32
        };
        let whole = alike(0).max(1e-9);
        let same: Vec<f32> = (0..=LONG * 2 + 1).map(alike).collect();
        // A tempo repeats at twice its length too. People tap near two a
        // second, which settles which of the two it is.
        let score = |lag: usize| {
            let usual = (lag as f32 * STEP / 0.48).log2();
            (same[lag] + 0.6 * same[lag * 2].max(same[lag * 2 + 1])) * (-usual * usual * 0.55).exp()
        };
        let best = |from: usize, to: usize| {
            (from.max(SHORT)..=to.min(LONG)).max_by(|a, b| score(*a).total_cmp(&score(*b)))
        };
        let Some(mut found) = best(SHORT, LONG) else {
            return;
        };
        // The tempo it already had stays until another is clearly better.
        let had = self.period.round() as usize;
        if let Some(near) = best(had.saturating_sub(3), had + 3)
            && score(near) * 1.15 > score(found)
        {
            found = near;
        }
        let best = found;
        let (before, here, after) = (same[best - 1], same[best], same[best + 1]);
        let bend = before - 2.0 * here + after;
        let off = if bend < 0.0 {
            (0.5 * (before - after) / bend).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let period = best as f32 + off;
        let trust = (here / whole).clamp(0.0, 1.0);
        self.trust += (trust - self.trust) * 0.5;
        // Where in it the attacks fall, the newest counting most.
        let sum = |from: usize| {
            let (mut at, mut sum, mut weight) = (from as f32, 0.0, 1.0);
            while (at as usize) + 1 < MEMORY {
                let i = MEMORY - 1 - at as usize;
                sum += weight * past[i].max(past[i - 1]);
                weight *= 0.92;
                at += period;
            }
            sum
        };
        let ago = (0..best).max_by(|a, b| sum(*a).total_cmp(&sum(*b)));
        let next = period - ago.unwrap_or(0) as f32;
        if (period - self.period).abs() > period * 0.05 {
            (self.period, self.next, self.astray) = (period, next, 0);
            return;
        }
        // The same tempo slides into place: a jump would be seen.
        self.period += (period - self.period) * 0.4;
        let half = period * 0.5;
        let off = (next - self.next + half).rem_euclid(period) - half;
        if off.abs() < period * 0.15 {
            self.next += off * 0.4;
            self.astray = 0;
        } else {
            self.astray += 1;
            if self.astray > 3 {
                (self.next, self.astray) = (next, 0);
            }
        }
    }
}

/// Watches how the last second and a half differs from what came before.
#[derive(Clone, Copy, Debug, Default)]
struct Part {
    now: [f32; 3],
    before: [f32; 3],
    last: u64,
}

impl Part {
    fn see(&mut self, look: [f32; 3], now: u64) -> Option<f32> {
        for ((now, before), look) in self.now.iter_mut().zip(&mut self.before).zip(look) {
            toward(now, look, 0.8);
            toward(before, *now, 5.0);
        }
        let apart = (0..3)
            .map(|i| (self.now[i] - self.before[i]).abs())
            .sum::<f32>();
        if apart > 0.42 && now.saturating_sub(self.last) as f32 > 9.0 * RATE {
            self.last = now;
            self.before = self.now;
            return Some(apart.min(1.0));
        }
        None
    }
}

/// Turns sound into [`Tone`] and [`Hit`]s, sample by sample, so no attack
/// falls between two frames of the picture.
pub struct Ear {
    window: Vec<f32>,
    turns: Vec<(f32, f32)>,
    ring: Vec<f32>,
    pub count: u64,
    /// The last four spectra, each note against its own loudest of late.
    past: [Vec<f32>; 4],
    peaks: Vec<f32>,
    /// The loudest it has been of late: everything is measured against it, so
    /// the volume does not matter.
    loudest: f32,
    deepest: f32,
    height: f32,
    top: f32,
    energy: f32,
    recent: [f32; 5],
    foundation: f32,
    accents: f32,
    roll: f32,
    /// How far the deep part swings in each of the last looks, newest first.
    swings: [f32; 7],
    deep: [Lowpass; 2],
    slow: Vec<f32>,
    slow_window: Vec<f32>,
    slow_turns: Vec<(f32, f32)>,
    slow_sum: f32,
    /// How loud the drum's part was in each of the last looks, newest first.
    thump: [f32; 6],
    dense: f32,
    /// How long the deep part takes to swing back, for its pitch.
    rising: bool,
    crossed: u64,
    struck: [f32; 3],
    struck_usual: f32,
    /// The beater's click in the last looks, and in the drums of late.
    clicks: [f32; 3],
    click: f32,
    beat: Onset,
    note: Onset,
    snare: Onset,
    hat: Onset,
    any: Onset,
    pulse: Pulse,
    snaps: [f32; 3],
    /// The deep, the middle, the bright and the hiss, and what each does in a
    /// mix clear enough to hear them apart.
    zones: [Zone; 4],
    clear: [Onset; 4],
    grown: [[f32; 4]; 5],
    waiting: Option<u64>,
    /// How many beats in a row were only the pulse's.
    kept: u32,
    last_beat: u64,
    last_snare: u64,
    last_hat: u64,
    ranges: [Range; 3],
    loudness: f32,
    rough: f32,
    ceiling: f32,
    part: Part,
    lead: lead::Tracker,
    pub tone: Tone,
}

impl Default for Ear {
    fn default() -> Self {
        Self {
            window: (0..SIZE)
                .map(|i| 0.5 - 0.5 * (i as f32 * std::f32::consts::TAU / SIZE as f32).cos())
                .collect(),
            turns: circle(SIZE),
            ring: vec![0.0; SIZE],
            count: 0,
            past: std::array::from_fn(|_| vec![0.0; HALF]),
            peaks: vec![0.0; HALF],
            loudest: 0.0,
            deepest: 0.0,
            height: 0.0,
            top: 0.0,
            energy: 0.0,
            recent: [0.0; 5],
            foundation: 0.0,
            accents: 0.0,
            roll: 0.0,
            swings: [0.0; 7],
            deep: [Lowpass::default(); 2],
            slow: vec![0.0; DEEP],
            // Leans on the newest, to hear a drum sooner.
            slow_window: (0..DEEP)
                .map(|i| {
                    let (at, turn) = (i as f32 / DEEP as f32, std::f32::consts::FRAC_PI_2);
                    let part = if at < 0.8 { at / 0.8 } else { (1.0 - at) / 0.2 };
                    (part * turn).sin().powi(2)
                })
                .collect(),
            slow_turns: circle(DEEP),
            slow_sum: 0.0,
            thump: [-60.0; 6],
            dense: 0.0,
            rising: false,
            crossed: 0,
            struck: [0.0; 3],
            struck_usual: 0.0,
            clicks: [0.0; 3],
            click: 0.0,
            beat: Onset::default(),
            note: Onset::default(),
            snare: Onset::default(),
            hat: Onset::default(),
            any: Onset::default(),
            pulse: Pulse::default(),
            snaps: [0.0; 3],
            zones: [
                Zone::new(25.0, 125.0),
                Zone::new(160.0, 900.0),
                Zone::new(1_800.0, 6_000.0),
                Zone::new(7_500.0, 15_000.0),
            ],
            clear: [Onset::default(); 4],
            grown: [[0.0; 4]; 5],
            waiting: None,
            kept: KEPT[0],
            last_beat: 0,
            last_snare: 0,
            last_hat: 0,
            ranges: [Range::default(); 3],
            loudness: -60.0,
            rough: 0.0,
            ceiling: -60.0,
            part: Part::default(),
            lead: lead::Tracker::default(),
            tone: Tone::default(),
        }
    }
}

/// The sine and cosine of each step of half a turn back in `size` steps a turn.
fn circle(size: usize) -> Vec<(f32, f32)> {
    let turn = std::f32::consts::TAU / size as f32;
    (0..size / 2)
        .map(|k| (-turn * k as f32).sin_cos())
        .collect()
}

/// The first bin of each band, from 40 Hz to 14 kHz.
fn band_edge(band: usize) -> f32 {
    40.0 * 350f32.powf(band as f32 / BANDS as f32) / (RATE / SIZE as f32)
}

/// The bin where a frequency lies.
const fn bin(hz: usize) -> usize {
    hz * SIZE / RATE as usize
}

impl Ear {
    /// Carry the timestamp of the last FFT hop to the packet boundary.
    pub fn packet_tone(&self) -> Tone {
        let mut tone = self.tone;
        tone.expression
            .advance((self.count % HOP as u64) as f32 / RATE);
        tone
    }

    pub fn hear(&mut self, samples: impl IntoIterator<Item = f32>, hits: &mut Vec<Hit>) {
        for sample in samples {
            let sample = if sample.is_finite() { sample } else { 0.0 };
            self.ring[(self.count % SIZE as u64) as usize] = sample;
            self.top = self.top.max(sample.abs());
            self.energy += sample * sample;
            let deep = self.deep.iter_mut().fold(sample, |x, part| part.pass(x));
            self.swings[0] = self.swings[0].max(deep.abs());
            self.slow_sum += sample;
            self.zones.iter_mut().for_each(|zone| zone.pass(sample));
            self.count += 1;
            if self.count.is_multiple_of(EVERY as u64) {
                let at = (self.count / EVERY as u64) as usize % DEEP;
                self.slow[at] = std::mem::take(&mut self.slow_sum) / EVERY as f32;
            }
            let rising = if self.rising {
                deep > -0.02 * self.deepest
            } else {
                deep > 0.02 * self.deepest
            };
            if rising && !self.rising {
                let hz = RATE / self.count.saturating_sub(self.crossed).max(1) as f32;
                self.crossed = self.count;
                if (28.0..200.0).contains(&hz) {
                    let height = (hz / 32.0).log2() / 2.4;
                    self.tone.pitch += (height.clamp(0.0, 1.0) - self.tone.pitch) * 0.14;
                }
            }
            self.rising = rising;
            if self.count.is_multiple_of(HOP as u64) {
                self.look(hits);
            }
        }
    }

    /// How much the drum's part grew over the last 27 ms, from 0 to 1 at
    /// twelve decibels.
    fn thump(&mut self) -> f32 {
        let start = (self.count / EVERY as u64) as usize + 1;
        let mut re: Vec<f32> = (0..DEEP)
            .map(|i| self.slow[(start + i) % DEEP] * self.slow_window[i])
            .collect();
        let mut im = vec![0.0; DEEP];
        fourier(&mut re, &mut im, &self.slow_turns);
        // A syllable can have a sharp edge, and a fading chord can have
        // bass. Only give the full drum gesture to a mix with both weight
        // and fresh accents. Keep evidence across the spaces between hits.
        let bottom = (1..=3).map(|i| re[i] * re[i] + im[i] * im[i]).sum::<f32>();
        let weight = bottom.sqrt() / (DEEP as f32 * 0.25 * self.height.max(1e-5));
        self.foundation = (self.foundation * (-STEP / 0.24).exp()).max(weight);
        self.accents = (self.accents * (-STEP / 0.36).exp()).max(self.tone.attack);
        let drums = smooth(0.048, 0.095, self.foundation) * smooth(0.02, 0.15, self.accents);
        self.tone.restraint = 1.0 - drums;
        // From 70 to 210 Hz: under it bass guitars never rest.
        let power = (3..=8).map(|i| re[i] * re[i] + im[i] * im[i]).sum::<f32>();
        let floor = (self.height * self.height * 0.02).max(1e-9);
        self.thump.rotate_right(1);
        self.thump[0] = 10.0 * (power + floor).log10();
        ((self.thump[0] - self.thump[5]) / 12.0).clamp(0.0, 1.0)
    }

    /// The last 1,024 samples as the size of each frequency in them.
    fn sizes(&self) -> Vec<f32> {
        let start = (self.count % SIZE as u64) as usize;
        let mut re: Vec<f32> = (0..SIZE)
            .map(|i| self.ring[(start + i) % SIZE] * self.window[i])
            .collect();
        let mut im = vec![0.0; SIZE];
        fourier(&mut re, &mut im, &self.turns);
        (0..HALF)
            .map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt())
            .collect()
    }

    fn follow_attack(&mut self) {
        // Compare one hop with the loudest of the preceding 27 ms. A
        // sustained bass wave must not trigger again on every half cycle.
        let level = (std::mem::take(&mut self.energy) / HOP as f32).sqrt();
        let before = self.recent.iter().copied().fold(0.0, f32::max);
        self.recent.rotate_right(1);
        self.recent[0] = level;
        let rise = (level - before) / self.height.max(self.top).max(1e-5);
        self.tone.attack = (self.tone.attack * (-STEP * 9.0).exp()).max(smooth(0.035, 0.27, rise));
    }

    fn look(&mut self, hits: &mut Vec<Hit>) {
        self.follow_attack();
        let size = self.sizes();
        let peak = size[1..].iter().copied().fold(0.0, f32::max);
        self.loudest = (self.loudest * (-STEP / 9.0).exp()).max(peak);
        // Below this it is silence, whose noise must not count as music.
        if self.loudest < 1e-4 {
            self.past.iter_mut().for_each(|past| past.fill(0.0));
            self.pulse.due(0.0);
            self.foundation = 0.0;
            self.accents = 0.0;
            self.roll = 0.0;
            self.lead = lead::Tracker::default();
            let pitch = self.tone.pitch;
            self.tone = Tone {
                pitch,
                restraint: 1.0,
                ..Tone::default()
            };
            return;
        }
        let rises = self.attacks(&size);
        let treble = size[bin(6_000)..bin(12_000)]
            .iter()
            .map(|x| x * x)
            .sum::<f32>()
            .sqrt();
        let snap = smooth(0.04, 0.10, treble / self.loudest);
        self.levels(&size);
        self.drums(rises, hits, snap);
        self.lead
            .follow(&size, self.loudest, self.foundation, &mut self.tone);
        if let Some(force) = self.part.see(
            [self.tone.power, self.tone.chaos, self.tone.high * 0.5],
            self.count,
        ) {
            hits.push(self.hit(Kind::Turn, force));
        }
    }

    fn hit(&self, kind: Kind, force: f32) -> Hit {
        Hit {
            kind,
            at: self.count,
            force,
        }
    }

    /// How much each part grew just now: the body of a snare, its rattle,
    /// the cymbals above, and all of it.
    ///
    /// Every frequency counts against its own loudest of the last seconds,
    /// which is what lets a drum through a wall of guitars.
    fn attacks(&mut self, size: &[f32]) -> [f32; 5] {
        let floor = self.loudest * 0.003;
        let fade = (-STEP / 2.5).exp();
        let now: Vec<f32> = size
            .iter()
            .zip(&mut self.peaks)
            .map(|(size, peak)| {
                *peak = (*peak * fade).max(*size).max(floor);
                (size / *peak).sqrt()
            })
            .collect();
        // Against 21 ms ago, so that a slow attack still shows whole, and its
        // neighbours too, so that a sliding note is not one.
        let old = &self.past[3];
        let rise = |from: usize, to: usize| {
            (from..to)
                .map(|i| (now[i] - old[i - 1].max(old[i]).max(old[i + 1])).max(0.0))
                .sum::<f32>()
                / (to - from) as f32
        };
        let clear = (bin(1_800)..bin(7_500))
            .map(|i| (now[i].powi(2) - old[i].powi(2)).max(0.0))
            .sum::<f32>()
            / (bin(7_500) - bin(1_800)) as f32;
        let rises = [
            rise(bin(170), bin(800)),
            // In the clear a snare holds what the click of another drum only
            // touches, and its size tells them apart. In a dense mix the
            // smaller scale is the steadier one.
            clear * (1.0 - self.dense) + rise(bin(1_800), bin(7_500)) * self.dense,
            rise(bin(8_000), bin(15_000)),
            rise(bin(190), bin(5_600)),
            rise(bin(1_500), bin(4_500)),
        ];
        self.past.rotate_right(1);
        self.past[0] = now;
        rises
    }

    fn levels(&mut self, size: &[f32]) {
        let power = |from: usize, to: usize| {
            size[from..to].iter().map(|size| size * size).sum::<f32>() / (to - from) as f32
        };
        let db = |power: f32| 10.0 * power.max(1e-12).log10();
        self.tone.low = self.ranges[0].follow(db(power(1, 4)), 0.10);
        self.tone.mid = self.ranges[1].follow(db(power(bin(250), bin(2_200))), 0.12);
        self.tone.high = self.ranges[2].follow(db(power(bin(3_200), bin(14_000))), 0.08);

        // How loud, against the loudest the song has been.
        let square = self.ring.iter().map(|x| x * x).sum::<f32>() / SIZE as f32;
        toward(&mut self.loudness, db(square), 0.30);
        let time = if self.loudness > self.ceiling {
            0.2
        } else {
            45.0
        };
        toward(&mut self.ceiling, self.loudness, time);
        self.tone.power = (1.0 + (self.loudness - self.ceiling) / 18.0).clamp(0.0, 1.0);

        // Notes stand apart from each other; noise fills the gaps between
        // them. Short stretches, each weighed by how much of it is heard.
        let (mut sum, mut weight) = (0.0, 1e-9);
        for from in (bin(230)..bin(9_000)).step_by(8) {
            let part = &size[from..from + 8];
            let mean = part.iter().map(|x| x * x).sum::<f32>() / 8.0 + 1e-12;
            let log = part.iter().map(|x| (x * x + 1e-12).ln()).sum::<f32>() / 8.0;
            let heard = mean.sqrt() * (from as f32).powf(0.75);
            sum += heard * log.exp() / mean;
            weight += heard;
        }
        toward(&mut self.rough, sum / weight, 0.18);
        toward(&mut self.dense, smooth(0.40, 0.55, self.rough), 0.5);
        let chaos = smooth(0.37, 0.57, self.rough) * smooth(0.30, 0.80, self.tone.power);
        let time = if chaos > self.tone.chaos { 0.25 } else { 0.7 };
        toward(&mut self.tone.chaos, chaos, time);

        for (band, value) in self.tone.spectrum.iter_mut().enumerate() {
            let from = (band_edge(band) as usize).max(1);
            let to = (band_edge(band + 1).ceil() as usize).clamp(from + 1, HALF);
            let top = size[from..to].iter().copied().fold(0.0, f32::max);
            // High notes carry less power than they seem to.
            let lift = 1.0 + 5.0 * band as f32 / BANDS as f32;
            let level = (1.0 + 20.0 * (top * lift / self.loudest).max(1e-5).log10() / 42.0)
                .clamp(0.0, 1.0)
                .powi(2);
            toward(value, level, if level > *value { 0.012 } else { 0.16 });
        }
    }

    fn drums(
        &mut self,
        [body, rattle, cymbal, all, click]: [f32; 5],
        hits: &mut Vec<Hit>,
        treble: f32,
    ) {
        // How far the deep part swings: the furthest of the last 21 ms, which
        // holds still through a long note.
        self.swings.rotate_right(1);
        let depth = self.swings[..4].iter().copied().fold(0.0, f32::max);
        let before = self.swings[3..].iter().copied().fold(0.0, f32::max);
        self.swings[0] = 0.0;
        self.height = (self.height * (-STEP / 5.0).exp()).max(self.top);
        self.top = 0.0;
        self.deepest = (self.deepest * (-STEP / 5.0).exp())
            .max(depth)
            .max(self.height * 0.1);
        let swell = (depth - before).max(0.0) / self.deepest;
        // A drum is struck: the rest of the sound jumps with it. A deep note
        // that only swells, or two that beat against each other, do not.
        self.struck = [all, self.struck[0], self.struck[1]];
        let struck = self.struck.iter().copied().fold(0.0, f32::max);
        let sudden = (struck / (self.struck_usual * 1.9).max(1e-3)).min(1.0);
        let thump = self.thump();
        // A snare roll can bring the band back before the bass arrives.
        let snap_back = smooth(0.16, 0.38, rattle) * smooth(0.45, 0.90, self.tone.attack);
        self.roll = (self.roll * (-STEP / 0.105).exp()).max(snap_back * treble);
        self.tone.restraint *= 1.0 - self.roll;
        // In a dense mix nothing else jumps, and only the drum's own weight
        // tells it.
        let low = swell * sudden * sudden * (1.0 - self.dense) + thump * self.dense;
        self.struck_usual +=
            (all.min(self.struck_usual * 3.0 + 0.01) - self.struck_usual) * (STEP / 0.9);

        let at = self.count;
        let doubt = self.pulse.doubt();
        let since = at.saturating_sub(self.last_beat) as f32 / RATE;
        let kick = self.beat.see(
            low,
            &Bar {
                least: 0.13,
                times: 2.2,
                share: 0.48 * doubt,
                rest: 0.13,
            },
            at,
        );
        // A bass note lacks the click that this song's drums have: it is a
        // gentler push, or none.
        self.clicks = [click, self.clicks[0], self.clicks[1]];
        let click = self.clicks.iter().copied().fold(0.0, f32::max);
        let kick = kick.and_then(|force| {
            let part = (click / self.click.max(1e-3)).min(1.0);
            self.click += (click - self.click) * if click > self.click { 0.3 } else { 0.08 };
            let drum = smooth(0.25, 0.75, part).max(self.dense * 0.6);
            (drum > 0.15).then_some(force * (0.35 + 0.65 * drum))
        });
        // A snare is a rattle with some body: a cymbal alone has none.
        let snap = rattle * (body / (rattle * 0.25).max(1e-3)).min(1.0).sqrt();
        // Three looks together, so that the grain of the noise around it
        // evens out.
        self.snaps = [snap, self.snaps[0], self.snaps[1]];
        let even = self.snaps.iter().sum::<f32>() / 3.0;
        let snap = snap + (even - snap) * self.dense;
        let with_kick = kick.is_some() || since < 0.03 || low > self.beat.best * 0.4;
        let snare = self.snare.see(
            snap,
            &Bar {
                least: 0.05,
                times: 2.0,
                // Over a kick, only one as strong as the last ones.
                share: if with_kick {
                    0.92
                } else {
                    (0.62 + 0.16 * self.dense) * doubt
                },
                rest: 0.16,
            },
            at,
        );
        let hat = self.hat.see(
            cymbal,
            &Bar {
                least: 0.05,
                times: 1.8,
                share: 0.20,
                rest: 0.07,
            },
            at,
        );
        let note = self.note.see(
            swell,
            &Bar {
                least: 0.10,
                times: 1.8,
                share: 0.25,
                rest: 0.11,
            },
            at,
        );
        // Where the parts can be told apart, what grows in each is heard as it
        // is, and that tells one drum from another.
        let dense = self.dense > 0.5;
        let grew = std::array::from_fn(|i| self.zones[i].look());
        let clear = self.parts(grew, doubt, [kick, snare, hat], with_kick);
        // Against its own best, each by the measure that tells it better.
        let share = |x: f32, best: f32, least: f32| (x / best.max(least)).min(1.0);
        let of = |i: usize| share(grew[i], self.clear[i].best, 0.15);
        let (deep, crack) = (
            share(low, self.beat.best, 0.13),
            share(snap, self.snare.best, 0.05),
        );
        let now = if dense {
            [deep, crack, share(cymbal, self.hat.best, 0.05), 0.6 * of(1)]
        } else {
            [
                of(0),
                (of(1) * of(2)).sqrt() * smooth(0.10, 0.50, crack),
                of(3),
                of(1),
            ]
        };
        for (punch, now) in self.tone.punch.iter_mut().zip(now) {
            *punch = (*punch * (-STEP * 7.0).exp()).max(now * now.sqrt());
        }
        let [kick, snare, hat, note] = if dense {
            let now = |force: f32| (at, force);
            [kick.map(now), snare.map(now), hat.map(now), note.map(now)]
        } else {
            clear
        };
        // Music without drums moves too: with no beat for a while, any clear
        // attack counts as a gentler one.
        let any = self.any.see(
            all,
            &Bar {
                least: 0.05,
                times: 2.0,
                share: 0.35,
                rest: 0.18,
            },
            at,
        );
        // The pulse goes on where the drum cannot be told apart. It waits a
        // moment, in case the drum itself comes.
        if self.pulse.due(low * 2.0 + snap * 3.0 + all) {
            self.waiting = Some(at + (0.011 * RATE) as u64);
        }
        self.tone.pace = self.pulse.pace();
        let hit = |kind, (at, force)| Hit { kind, at, force };
        if let Some(whole) = kick
            && since > 0.10
        {
            self.last_beat = at;
            (self.waiting, self.kept) = (None, 0);
            hits.push(hit(Kind::Beat, whole));
        } else if self.waiting.is_some_and(|due| at >= due) {
            self.waiting = None;
            if self.pulse.trust > 0.30 && since > 0.22 && self.kept < KEPT[usize::from(!dense)] {
                self.last_beat = at;
                self.kept += 1;
                hits.push(self.hit(Kind::Beat, 0.22 + 0.30 * self.pulse.trust));
            }
        } else if let Some(force) = any
            && since > 1.2
        {
            hits.push(self.hit(Kind::Beat, force * 0.7));
        }
        if let Some(whole) = snare {
            (self.waiting, self.kept) = (None, 0);
            hits.push(hit(Kind::Snare, whole));
        }
        if let Some(whole) = hat {
            hits.push(hit(Kind::Hat, whole));
        }
        if let Some(whole) = note {
            hits.push(hit(Kind::Note, whole));
        }
    }

    /// The kick, the snare, the hat and the note that begin now, by which
    /// parts of the sound grow: since when, and how hard.
    /// `told` is what the finer look at every frequency makes of it: right
    /// about which drum it is, but only where the sound does grow.
    fn parts(
        &mut self,
        grew: [f32; 4],
        doubt: f32,
        told: [Option<f32>; 3],
        with_kick: bool,
    ) -> [Option<(u64, f32)>; 4] {
        let bar = |least, share, rest| Bar {
            least,
            times: 2.0,
            share,
            rest,
        };
        let bars = [
            bar(0.18, 0.36 * doubt, 0.11),
            bar(0.15, 0.36 * doubt, 0.10),
            bar(0.15, 0.34 * doubt, 0.10),
            bar(0.15, 0.25, 0.07),
        ];
        self.grown.rotate_right(1);
        self.grown[0] = grew;
        let whole: [_; 4] =
            std::array::from_fn(|i| self.clear[i].see_whole(grew[i], &bars[i], self.count));
        // How far each part got within the last 27 ms, against its best.
        let part = |i: usize| {
            let most = self.grown.iter().map(|grew| grew[i]).fold(0.0, f32::max);
            (most / self.clear[i].best.max(bars[i].least)).min(1.0)
        };
        let [deep, middle, bright] = [part(0), part(1), part(2)];
        let crack = self.snaps.iter().copied().fold(0.0, f32::max) / self.snare.best.max(0.05);
        // A bass note comes softer and without the click of a drum.
        let low = whole[0].map(|(at, force)| {
            let struck = smooth(0.15, 0.50, bright.max(middle));
            (at, force * (0.40 + 0.60 * struck))
        });
        let told = told.map(|force| force.map(|force| (self.count, force)));
        let kick = low
            .filter(|(_, force)| *force > 0.48)
            .or(told[0].filter(|_| deep > 0.35));
        // A snare is bright and has a body. The click of a kick is less.
        let snare = whole[2]
            .filter(|_| middle > 0.30 && crack > 0.50 && deep < 0.30 && !with_kick)
            .map(|(at, force)| (at, force * (0.55 + 0.45 * middle)))
            .or(told[1].filter(|_| bright > 0.35 && middle > 0.15))
            .filter(|_| self.count - self.last_snare > (0.12 * RATE) as u64);
        if snare.is_some() {
            self.last_snare = self.count;
        }
        let note = low
            .or(whole[1])
            .filter(|_| snare.is_none() && kick.is_none());
        let hiss = part(3);
        let hat = whole[3]
            .or(told[2].filter(|_| hiss > 0.12))
            .filter(|_| self.count - self.last_hat > (0.07 * RATE) as u64);
        if hat.is_some() {
            self.last_hat = self.count;
        }
        [kick, snare, hat, note]
    }
}

/// In place, for a length that is a power of two, with its [`circle`].
fn fourier(re: &mut [f32], im: &mut [f32], turns: &[(f32, f32)]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        let every = n / (half * 2);
        for k in 0..half {
            let (sin, cos) = turns[k * every];
            for a in (k..n).step_by(half * 2) {
                let b = a + half;
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}

/// Made-up songs whose every hit is known, to test the ear and to look at the
/// visuals without an account.
#[cfg(any(test, feature = "demo"))]
pub mod songs {
    use super::RATE;
    use std::f32::consts::TAU;

    pub fn noise(sample: u64) -> f32 {
        let x = sample.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        ((x ^ (x >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 40) as f32 / 8_388_608.0 - 1.0
    }

    fn phase(sample: u64, hz: f64) -> f32 {
        (sample as f64 / f64::from(RATE) * hz).fract() as f32
    }

    pub fn tone(sample: u64, hz: f64) -> f32 {
        (phase(sample, hz) * TAU).sin()
    }

    /// Falls from 160 to 50 Hz, as a drum does, with the click of the beater.
    /// `at` is seconds since struck.
    fn kick(sample: u64, at: f32) -> f32 {
        let phase = 50.0 * at + 110.0 * 0.035 * (1.0 - (-at / 0.035).exp());
        (phase * TAU).sin() * (-at / 0.13).exp()
            + 0.35 * tone(sample, 2_900.0) * noise(sample / 5) * (-at / 0.006).exp()
    }

    fn snare(sample: u64, at: f32) -> f32 {
        noise(sample) * (-at / 0.07).exp() + 0.7 * (at * 190.0 * TAU).sin() * (-at / 0.05).exp()
    }

    /// 120 beats a minute: a kick on each, a snare on every other one, hats
    /// and a held chord.
    pub fn pop(sample: u64) -> f32 {
        let t = sample as f32 / RATE;
        let chord = tone(sample, 110.0)
            + tone(sample, 220.0) * 0.6
            + tone(sample, 277.2) * 0.4
            + tone(sample, 329.6) * 0.4;
        0.55 * kick(sample, t % 0.5)
            + 0.14 * snare(sample, (t + 0.5) % 1.0)
            + 0.04 * noise(sample) * (-(t % 0.25) / 0.02).exp()
            + 0.05 * chord
    }

    /// 150 beats a minute under a wall of distorted guitars and hiss: a kick
    /// every 0.8 s, a snare halfway between, a bass that never rests.
    pub fn rock(sample: u64) -> f32 {
        let t = sample as f32 / RATE;
        let saw = |hz: f64| phase(sample, hz) * 2.0 - 1.0;
        let root = [82.4, 82.4, 98.0, 73.4][(t / 3.2) as usize % 4];
        let wall = (2.6
            * (saw(root)
                + saw(root * 1.498)
                + saw(root * 2.003)
                + saw(root * 2.995)
                + 1.3 * noise(sample)))
        .tanh();
        let bass = (3.0 * saw(root * 0.5)).tanh() * (0.55 + 0.45 * (-(t % 0.2) / 0.08).exp());
        let mix = 0.30 * wall
            + 0.20 * bass
            + 0.62 * kick(sample, t % 0.8)
            + 0.42 * snare(sample, (t + 0.4) % 0.8)
            + 0.07 * noise(sample) * (-(t % 0.2) / 0.03).exp();
        (1.5 * mix).tanh() * 0.8
    }

    /// Nothing but noise that swells and tears.
    pub fn storm(sample: u64) -> f32 {
        let t = sample as f32 / RATE;
        let howl = (4.0 * (tone(sample, 1_310.0) + tone(sample, 1_742.0) * (t * 0.9).sin())).tanh();
        let swell = 0.75 + 0.25 * (t * 1.7).sin() * (t * 0.6).cos();
        (2.2 * (noise(sample) + 0.35 * howl) * swell).tanh() * 0.7
    }

    /// Plucked strings, with no drum at all.
    pub fn strings(sample: u64) -> f32 {
        let t = sample as f32 / RATE;
        let note = [330.0, 392.0, 494.0, 587.0][(t / 0.6) as usize % 4];
        // As a string sounds: the note and its first overtones.
        let string: f32 = (1..=5)
            .map(|n| (t % 0.6 * note * n as f32 * TAU).sin() / n as f32)
            .sum();
        string * (-(t % 0.6) / 0.25).exp() * 0.2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Heard {
        hits: Vec<Hit>,
        tones: Vec<Tone>,
    }

    impl Heard {
        fn new(seconds: f32, sound: impl Fn(u64) -> f32) -> Self {
            let (mut ear, mut hits, mut tones) = (Ear::default(), Vec::new(), Vec::new());
            for hop in 0..(seconds * RATE) as u64 / HOP as u64 {
                ear.hear(
                    (hop * HOP as u64..(hop + 1) * HOP as u64).map(&sound),
                    &mut hits,
                );
                tones.push(ear.tone);
            }
            Self { hits, tones }
        }

        fn times(&self, kind: Kind) -> Vec<f32> {
            self.hits
                .iter()
                .filter(|hit| hit.kind == kind)
                .map(|hit| hit.at as f32 / RATE)
                .collect()
        }

        /// The mean of the last seconds.
        fn mean(&self, what: impl Fn(&Tone) -> f32) -> f32 {
            let last = &self.tones[self.tones.len() / 2..];
            last.iter().map(what).sum::<f32>() / last.len() as f32
        }
    }

    #[test]
    fn a_sudden_accent_leads_the_drum_decision_and_a_held_note_settles() {
        for gain in [0.01, 0.7] {
            let heard = Heard::new(1.0, |i| {
                if i < 24 * HOP as u64 {
                    0.0
                } else {
                    gain * songs::tone(i, 65.0)
                }
            });
            assert_eq!(heard.tones[23].attack, 0.0);
            assert!(heard.tones[24].attack > 0.95);
            assert!(heard.tones[120..].iter().all(|tone| tone.attack < 0.02));
        }
    }

    #[test]
    fn isolated_notes_do_not_drive_drums_but_a_returning_band_does() {
        for gain in [0.02, 0.7] {
            let heard = Heard::new(4.0, |i| {
                gain * if i < 2 * RATE as u64 {
                    songs::strings(i)
                } else {
                    songs::pop(i)
                }
            });
            let at = |time: f32| heard.tones[(time / STEP) as usize];
            for t in [0.64, 1.24, 1.84] {
                let tone = at(t);
                assert!(!tone.shows(Kind::Beat) && !tone.shows(Kind::Snare));
                assert!(tone.shows(Kind::Note) && tone.shows(Kind::Turn));
            }
            assert!(at(2.04).shows(Kind::Beat));
        }
    }

    /// How many of the hits at `from`, `from + every`... are found within
    /// 55 ms, and how many of those found are none. The first five seconds do
    /// not count: it is still getting to know the song.
    fn score(found: &[f32], from: f32, every: f32, until: f32) -> (usize, usize, usize) {
        let near = |at: f32, hit: f32| (-0.015..0.055).contains(&(hit - at));
        let real: Vec<f32> = (0..)
            .map(|i| from + every * i as f32)
            .skip_while(|at| *at < 5.0)
            .take_while(|at| *at < until - 0.1)
            .collect();
        let right = real
            .iter()
            .filter(|at| found.iter().any(|hit| near(**at, *hit)))
            .count();
        let wrong = found
            .iter()
            .filter(|hit| **hit > 5.0 && !real.iter().any(|at| near(*at, **hit)))
            .count();
        (right, real.len(), wrong)
    }

    /// Every beat, once, within two hundredths of a second, at any volume.
    #[test]
    fn it_marks_every_beat_and_nothing_else() {
        for volume in [1.0, 0.01] {
            let beats = Heard::new(20.0, |i| songs::pop(i) * volume).times(Kind::Beat);
            let late: Vec<f32> = beats.iter().map(|at| at % 0.5 * 1_000.0).collect();
            // All but the one it was not there yet to hear start.
            assert_eq!(beats.len(), 39, "{beats:?}");
            assert!(late.iter().all(|late| *late < 20.0), "{late:?}");
        }
    }

    #[test]
    fn it_tells_the_drums_apart() {
        let heard = Heard::new(20.0, songs::pop);
        let (right, real, wrong) = score(&heard.times(Kind::Snare), 0.5, 1.0, 20.0);
        assert!(
            right + 1 >= real && wrong <= 1,
            "snare {right}/{real}, {wrong} wrong"
        );
        let (right, real, wrong) = score(&heard.times(Kind::Hat), 0.0, 0.25, 20.0);
        assert!(
            right * 10 >= real * 9 && wrong <= 4,
            "hats {right}/{real}, {wrong} wrong"
        );
    }

    /// Under a wall of guitars the drums still come through.
    #[test]
    fn it_finds_the_drums_in_a_wall_of_noise() {
        let heard = Heard::new(30.0, songs::rock);
        let beats = heard.times(Kind::Beat);
        let (right, real, _) = score(&beats, 0.0, 0.8, 30.0);
        // Those between two kicks fall on the song's own pulse.
        let (on, _, off) = score(&beats, 0.0, 0.2, 30.0);
        println!("rock: kicks {right}/{real}; {on} on the pulse, {off} off it");
        assert!(right * 10 >= real * 9, "kicks {right}/{real}: {beats:.2?}");
        assert!(off <= 5, "{off} off the pulse: {beats:.2?}");
        let snares = heard.times(Kind::Snare);
        let (right, real, wrong) = score(&snares, 0.4, 0.8, 30.0);
        println!("rock: snares {right}/{real}, {wrong} wrong");
        assert!(
            right * 20 >= real * 17,
            "snares {right}/{real}: {snares:.2?}"
        );
        assert!(wrong <= 10, "{wrong} wrong: {snares:.2?}");
    }

    /// Noise reads as noise, and a chord or a plucked string does not.
    #[test]
    fn it_tells_noise_from_notes() {
        let chaos = |sound: fn(u64) -> f32| Heard::new(12.0, sound).mean(|tone| tone.chaos);
        let all = [songs::storm, songs::rock, songs::pop, songs::strings].map(chaos);
        println!(
            "chaos: storm {:.2}, rock {:.2}, pop {:.2}, strings {:.2}",
            all[0], all[1], all[2], all[3]
        );
        assert!(all[0] > 0.8 && all[1] > 0.45, "{all:?}");
        assert!(all[2] < 0.35 && all[3] < 0.1, "{all:?}");
    }

    /// Even in a mix that is always full, the levels move with what is played.
    #[test]
    fn a_dense_mix_still_moves() {
        let heard = Heard::new(16.0, songs::rock);
        let tones = &heard.tones[heard.tones.len() / 2..];
        for (name, level) in [
            ("low", (|tone| tone.low) as fn(&Tone) -> f32),
            ("mid", |tone| tone.mid),
            ("high", |tone| tone.high),
        ] {
            let all: Vec<f32> = tones.iter().map(level).collect();
            let least = all.iter().copied().fold(1.0, f32::min);
            let most = all.iter().copied().fold(0.0, f32::max);
            println!("{name}: {least:.2} to {most:.2}");
            assert!(most - least > 0.45, "{name}: {least} to {most}");
        }
    }

    /// The band comes in, and the picture is told.
    #[test]
    fn it_notices_where_a_song_turns() {
        let heard = Heard::new(40.0, |i| {
            if i < 20 * RATE as u64 {
                songs::strings(i) * 0.4
            } else {
                songs::rock(i)
            }
        });
        let turns = heard.times(Kind::Turn);
        println!("turns: {turns:.1?}");
        assert!(
            turns.iter().any(|at| (20.0..22.0).contains(at)),
            "{turns:?}"
        );
        assert!(
            turns.iter().filter(|at| **at > 6.0).count() <= 2,
            "{turns:?}"
        );
    }

    /// A busy bass under the drum, as loud as most mixes have it.
    #[test]
    fn a_bass_line_is_not_taken_for_the_drum() {
        let heard = Heard::new(20.0, |i| {
            let t = i as f32 / RATE;
            let note = [55.0, 65.4, 82.4, 73.4][(t / 0.25) as usize % 4];
            let bass = (t * note * std::f32::consts::TAU).sin() * (-(t % 0.25) / 0.2).exp();
            songs::pop(i) + 0.16 * bass
        });
        let beats = heard.times(Kind::Beat);
        let (right, real, wrong) = score(&beats, 0.0, 0.5, 20.0);
        assert!(
            right + 1 >= real && wrong <= 1,
            "{right}/{real}, {wrong}: {beats:?}"
        );
    }

    /// It tells when the next beat falls, by the tempo alone, and claims no
    /// tempo where there is none.
    #[test]
    fn it_tells_the_beat_before_it_falls() {
        for (song, every) in [(songs::pop as fn(u64) -> f32, 0.5), (songs::strings, 0.6)] {
            let heard = Heard::new(16.0, song);
            for (hop, tone) in heard.tones.iter().enumerate().skip(1_500) {
                let pace = tone.pace;
                let falls = (hop + 1) as f32 * STEP + pace.next;
                let off = (falls / every - (falls / every).round()) * every;
                assert!(pace.trust > 0.8, "{pace:?}");
                assert!(off.abs() < 0.025, "{off} s off at {falls}");
            }
        }
        let storm = Heard::new(16.0, songs::storm);
        assert!(storm.mean(|tone| tone.pace.trust) < 0.2);
    }

    /// Every attack pushes as far as it sounds, drum or not, and is gone
    /// before the next.
    #[test]
    fn every_attack_pushes_as_it_sounds() {
        let heard = Heard::new(16.0, songs::strings);
        let push = |from: f32, to: f32| {
            let hops = (12.0 + from) / STEP;
            let long = ((to - from) / STEP) as usize;
            heard.tones[hops as usize..][..long]
                .iter()
                .map(|tone| tone.punch.iter().copied().fold(0.0, f32::max))
                .fold(0.0, f32::max)
        };
        assert!(push(0.0, 0.05) > 0.8, "{}", push(0.0, 0.05));
        assert!(push(0.45, 0.59) < 0.15, "{}", push(0.45, 0.59));
    }

    /// The bass note's height follows the bass.
    #[test]
    fn a_higher_bass_note_reads_higher() {
        let pitch = |hz: f64| Heard::new(3.0, move |i| 0.3 * songs::tone(i, hz)).mean(|t| t.pitch);
        let [low, mid, high] = [41.2, 61.7, 98.0].map(pitch);
        assert!(low + 0.1 < mid && mid + 0.1 < high, "{low} {mid} {high}");
    }

    /// A held chord, or silence, has no beat.
    #[test]
    fn held_notes_and_silence_have_no_beat() {
        let held = Heard::new(8.0, |i| {
            0.2 * songs::tone(i, 65.4) + 0.1 * songs::tone(i, 130.8) + 0.1 * songs::tone(i, 392.0)
        })
        .times(Kind::Beat);
        assert!(held.iter().all(|at| *at < 0.1), "{held:?}");
        let silence = Heard::new(3.0, |_| 0.0);
        assert!(silence.hits.is_empty());
        assert_eq!(silence.mean(|tone| tone.power + tone.low + tone.chaos), 0.0);
    }

    /// Plucked notes without any drum still move the picture.
    #[test]
    fn music_without_drums_still_has_attacks() {
        let plucked = Heard::new(12.0, songs::strings).times(Kind::Beat);
        assert!(plucked.len() >= 14, "{plucked:?}");
    }
}

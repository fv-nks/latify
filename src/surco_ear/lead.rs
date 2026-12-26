//! Follow a prominent pitched line independently of the drum clock.
use super::{RATE, SIZE, STEP, Tone, smooth, toward};

#[derive(Clone, Copy, Debug, Default)]
pub struct Expression {
    pub id: u32,
    pub age: f32,
    pub force: f32,
    pub hold: f32,
    pub bend: f32,
    pub duration: f32,
    pub bass_attack: f32,
    pub voice: f32,
    pub tension: f32,
    pub impact: f32,
    pub rest: f32,
}

impl Expression {
    /// One short impulse. Force stays fixed so shaders can animate the tail.
    pub fn attack(&self) -> f32 {
        self.force * (-14.0 * (self.age - LATENCY).max(0.0)).exp()
    }

    /// Called on a copy. Advance on the display clock between audio packets,
    /// and let sustained values go if capture stalls.
    pub fn advance(&mut self, seconds: f32) {
        if self.id != 0 {
            self.age = (self.age + seconds).min(99.0);
        }
        let fade = (-12.0 * (seconds - 0.04).max(0.0)).exp();
        for v in [
            &mut self.hold,
            &mut self.voice,
            &mut self.tension,
            &mut self.impact,
            &mut self.bass_attack,
            &mut self.rest,
        ] {
            *v *= fade;
        }
    }
}

// Centre of the FFT window plus two hops confirming the line.
const LATENCY: f32 = (SIZE / 2) as f32 / RATE + 2.0 * STEP;

#[derive(Default)]
pub(super) struct Tracker {
    pitch: f32,
    origin: f32,
    gap: f32,
    candidate: f32,
    streak: u32,
    bed: f32,
    level: f32,
    history: Vec<[f32; 144]>,
    cursor: usize,
}

#[derive(Default, Clone, Copy)]
struct Line {
    hz: f32,
    strength: f32,
}

const BIN: f32 = RATE / SIZE as f32;

// Fit the centre of a local peak between FFT bins. Higher harmonics
// carry finer pitch information, even when the fundamental is masked.
fn line(size: &[f32], loudest: f32, last: f32) -> Line {
    let mut peaks = [0.0; 144];
    for i in 3..peaks.len() - 1 {
        let [a, b, c] = [size[i - 1], size[i], size[i + 1]];
        if b > a && b >= c && b > 0.012 * loudest {
            let offset = (c - a) / (2.0 * (2.0 * b - a - c)).max(1e-10);
            peaks[i] = i as f32 + offset;
        }
    }
    let mut best = Line::default();
    let mut high = 0.0;
    for i in 4..=34 {
        if peaks[i] == 0.0 {
            continue;
        }
        // The first or second harmonic may be the stronger one.
        for divisor in [1.0, 2.0] {
            let root = peaks[i] / divisor;
            if !(155.0..=790.0).contains(&(root * BIN)) {
                continue;
            }
            let (mut score, mut weight, mut sum, mut found) = (0.0, 0.0, 0.0, 0);
            for n in 1..=8 {
                let h = n as f32;
                let f = root * h;
                let j = f.round() as usize;
                let k = if peaks[j] > 0.0 {
                    j
                } else if peaks[j - 1] > 0.0 {
                    j - 1
                } else {
                    j + 1
                };
                let error = (peaks[k] - f).abs();
                if error > 0.85 {
                    continue;
                }
                let power = (size[k] / loudest).min(0.14) * (1.0 - error);
                if n >= 2 {
                    score += power;
                    if power > 0.021 {
                        found += 1;
                    }
                }
                let w = power * h;
                weight += w;
                sum += w * peaks[k] / h;
            }
            if found < 3 {
                continue;
            }
            let hz = BIN * sum / weight;
            let rank = score
                * if (hz - last).abs() < last * 0.05 {
                    1.35
                } else {
                    1.0
                };
            if rank > high {
                high = rank;
                best = Line {
                    hz,
                    strength: score,
                };
            }
        }
    }
    best
}

impl Tracker {
    pub(super) fn follow(&mut self, size: &[f32], loudest: f32, foundation: f32, t: &mut Tone) {
        let l = line(size, loudest, self.pitch);
        let e = &mut t.expression;
        // Compare the upper partials to the same bands 48 ms earlier.
        // A drum under a sustained note should not restart the note.
        if self.history.is_empty() {
            self.history.resize(9, [0.0; 144]);
        }
        let old = &mut self.history[self.cursor];
        let mut gain = 0.0;
        let mut total = 0.0;
        if l.hz > 0.0 {
            for n in 2..=8 {
                let j = (l.hz * n as f32 / BIN).round() as usize;
                let peak = |bins: &[f32]| bins[j - 1].max(bins[j]).max(bins[j + 1]);
                let now = peak(size);
                gain += (now - peak(old)).max(0.0);
                total += now;
            }
        }
        old.copy_from_slice(&size[..144]);
        self.cursor = (self.cursor + 1) % self.history.len();
        let growth = gain / total.max(1e-8);
        let backing = smooth(0.025, 0.10, foundation);
        let close = self.pitch > 0.0 && (l.hz - self.pitch).abs() < self.pitch * 0.052;
        let strong = l.strength > 0.195 && backing > 0.45;
        let same = (l.hz - self.candidate).abs() < self.candidate * 0.045;
        self.streak = if !strong {
            0
        } else if same {
            self.streak.saturating_add(1)
        } else {
            1
        };
        self.candidate = l.hz;
        if e.id != 0 {
            e.age = (e.age + STEP).min(99.0);
        }
        // A single opportunity per stable onset. A late drum cannot
        // reopen the gate just because the same line is still present.
        let new = self.streak == 3
            && t.attack > 0.10
            && t.restraint < 0.55
            && t.mid > 0.35
            && growth > 0.22
            && (e.id == 0 || e.age > 0.36)
            && !close;
        if new {
            self.pitch = l.hz;
            self.origin = l.hz;
            self.gap = 0.0;
            e.id = e.id % 4095 + 1;
            e.age = LATENCY;
            e.duration = e.age;
            e.force = (l.strength * 1.6 + t.attack * 0.5 + growth * 0.35).min(1.0);
            e.bend = 0.0;
            e.hold = 0.0;
        }
        if new || (close && l.strength > 0.095) {
            toward(&mut self.pitch, l.hz, 0.019);
            self.gap = 0.0;
            e.duration = e.age;
            let semitones = 12.0 * (self.pitch / self.origin).log2();
            toward(&mut e.bend, semitones.clamp(-5.0, 5.0), 0.026);
        } else {
            self.gap += STEP;
            if self.gap > 0.105 {
                self.pitch = 0.0;
            }
        }
        let sounding = self.pitch > 0.0 && self.gap < 0.045;
        toward(
            &mut e.hold,
            if sounding { 1.0 } else { 0.0 },
            if sounding { 0.02 } else { 0.09 },
        );
        e.bass_attack = t.punch[0] * (1.0 - t.restraint);
        toward(
            &mut e.voice,
            (1.0 - backing) * t.mid * (1.0 - t.chaos),
            0.09,
        );
        let level = t.power * (0.4 * t.mid + 0.3 * t.low + 0.3 * t.high);
        toward(&mut self.level, level, 0.14);
        toward(&mut self.bed, level, 1.5);
        toward(
            &mut e.tension,
            smooth(0.01, 0.33, self.level - self.bed),
            0.16,
        );
        e.impact = (e.impact * (-STEP / 0.19).exp())
            .max(t.attack * backing * smooth(0.04, 0.35, level - self.bed));
        toward(&mut e.rest, (1.0 - backing) * (1.0 - 0.6 * t.power), 0.18);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spectrum(root: usize) -> [f32; 144] {
        let mut bins = [0.0; 144];
        for n in 1..=7 {
            bins[root * n] = 0.12;
        }
        bins
    }

    fn mix() -> Tone {
        Tone {
            attack: 0.35,
            mid: 0.8,
            restraint: 0.0,
            ..Tone::default()
        }
    }

    #[test]
    fn one_attack_through_a_bend_then_a_new_note() {
        let mut tracker = Tracker::default();
        let mut tone = mix();
        for i in 0..100 {
            let mut bins = spectrum(6);
            // Move each partial toward the next bin, proportionally to pitch.
            for n in 1..=7 {
                // Parabolic peak centred at a shift of 1% of the root.
                let x = n as f32 * 0.06 * (i as f32 / 36.0).min(1.0);
                for k in 0..3 {
                    bins[6 * n + k - 1] = 0.12 - 0.05 * (k as f32 - 1.0 - x).powi(2);
                }
            }
            tracker.follow(&bins, 1.0, 0.2, &mut tone);
        }
        let e = tone.expression;
        assert_eq!(e.id, 1);
        assert!(
            e.hold > 0.99 && e.duration > 0.5 && (e.bend - 12.0 * 1.01_f32.log2()).abs() < 0.02,
            "{e:?}"
        );
        assert!(e.attack() < 0.002);
        for _ in 0..60 {
            tracker.follow(&[0.0; 144], 1.0, 0.2, &mut tone);
        }
        assert!(tone.expression.hold < 0.06);
        for _ in 0..3 {
            tracker.follow(&spectrum(8), 1.0, 0.2, &mut tone);
        }
        assert_eq!(tone.expression.id, 2);
        assert_eq!(tone.expression.bend, 0.0);
    }

    #[test]
    fn exposed_line_drum_and_late_accent_do_not_launch() {
        for (root, foundation, attack) in [(6, 0.0, 0.5), (0, 0.3, 0.5), (6, 0.3, 0.0)] {
            let mut tracker = Tracker::default();
            let mut tone = mix();
            for i in 0..100 {
                tone.attack = if i < 30 { attack } else { 1.0 };
                tracker.follow(&spectrum(root), 1.0, foundation, &mut tone);
            }
            assert_eq!(tone.expression.id, 0);
        }
    }

    #[test]
    fn packet_and_display_time_do_not_accumulate_across_reads() {
        let mut ear = super::super::Ear::default();
        ear.hear(
            std::iter::repeat_n(0.0, 3 * super::super::HOP + 144),
            &mut Vec::new(),
        );
        ear.tone.expression = Expression {
            id: 1,
            age: LATENCY,
            hold: 1.0,
            force: 1.0,
            ..Expression::default()
        };
        let mut reading = ear.packet_tone().expression;
        reading.advance(0.007);
        assert!((reading.age - LATENCY - 0.010).abs() < 1e-6);
        assert!(reading.attack() > 0.85);
        reading.advance(1.0);
        assert!(reading.hold < 0.001 && reading.attack() < 0.001);
        assert!((ear.packet_tone().expression.age - LATENCY - 0.003).abs() < 1e-6);
    }
}

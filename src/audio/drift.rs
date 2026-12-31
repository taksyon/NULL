//! Machines and water that never sound the same twice: fans, servers, steam, showers, pipes and fire
//! out of a few seconds of recording each, without a loop that anybody could hear.
//!
//! A recording played round and round has its louder moment in the same place every time, and
//! after the third round the ear waits for it. Three things are done against that here:
//!
//! - Two layers of the same recording, the second one slower and therefore longer and deeper,
//!   like a second machine of another size behind the first.
//! - Each layer leaves its place every few seconds for another one, far away in the recording,
//!   and takes about a second for the change (`Wander`, as the rain does it, only slower).
//! - Level and colour wander by about a decibel, each in its own time of many seconds, the way
//!   a real fan answers to the pressure in its duct.
//!
//! And no two places are alike: where the nearest machine stands decides how fast it runs and
//! how dull it is, by a few percent. All of it follows from dice that are thrown in the mixer,
//! so no rule of the game depends on it.
use super::beds::Wander;
use super::dsp::{Dice, OnePole, RATE};
use crate::V;

/// How long a layer stays with one stretch of its recording, and how long a change takes.
const STAY: (f32, f32) = (1.6, 5.2);
const CHANGE: f32 = 0.9;
/// The second layer: how much slower it runs, and the shares of both. The squares of the
/// shares add up to one, so two layers are as loud as the one recording was.
const SECOND: f32 = 0.87;
const SHARES: (f32, f32) = (0.8, 0.6);
/// How far the level wanders up and down, and how much of the treble the colour can take away.
const SWELL: f32 = 0.11;
const SHADE: f32 = 0.4;
/// How much faster or slower a machine runs in another place.
const DETUNE: f32 = 0.035;

/// A number between -1 and 1 that goes somewhere else every few seconds, in a straight line.
/// It is asked once in 32 samples.
struct Sway {
    value: f32,
    step: f32,
    left: f32,
    pace: (f32, f32),
}

impl Sway {
    fn new(pace: (f32, f32)) -> Self {
        Self { value: 0., step: 0., left: 0., pace }
    }
    #[inline]
    fn next(&mut self, dice: &mut Dice) -> f32 {
        if self.left <= 0. {
            self.left = dice.range(self.pace.0, self.pace.1) * RATE / 32.;
            self.step = (dice.range(-1., 1.) - self.value) / self.left;
        }
        self.left -= 1.;
        self.value += self.step;
        self.value
    }
}

/// One kind of machine, or water, going on for ever.
pub struct Drift {
    layers: [Wander; 2],
    level: Sway,
    colour: Sway,
    tone: OnePole,
    /// How strong it is before and after the shade, over the last half second. A hiss loses
    /// much more by a shade than a rumble does, and what it loses is given back.
    strength: (f32, f32),
    /// Counts the samples until level and shade are looked at again, and what they are now.
    tick: u32,
    shade: f32,
    aim: f32,
    gain: f32,
    dice: Dice,
    /// Speed and dullness of the place, and what they are on their way to.
    here: (f32, f32),
    goal: (f32, f32),
}

impl Drift {
    /// `seed` keeps two of them on the same recording apart.
    pub fn new(name: &str, seed: u32) -> Self {
        let mut dice = Dice::new(0x9e37 ^ seed.wrapping_mul(0x2545f491));
        let layers = [0, 1].map(|_| Wander::slow(name, dice.range(0., 0.99), STAY, CHANGE));
        Self { layers, level: Sway::new((5., 13.)), colour: Sway::new((7., 19.)), tone: OnePole::default(), strength: (0., 0.), tick: 0, shade: 0., aim: 1., gain: 1., dice, here: (1., 0.5), goal: (1., 0.5) }
    }
    /// Says where the machine stands that is heard best, once for every block of sound.
    /// A change of place arrives within seconds, so walking from one fan to the next bends nothing.
    pub fn stands(&mut self, at: V, frames: usize) {
        let cell = |x: f32| (x * 0.5).round() as i32 as u32;
        let mut n = cell(at.0).wrapping_mul(0x9e3779b1) ^ cell(at.1).wrapping_mul(0x85ebca6b) ^ cell(at.2).wrapping_mul(0xc2b2ae35);
        n ^= n >> 15;
        n = n.wrapping_mul(0x2c1b3c6d);
        n ^= n >> 13;
        let (a, b) = ((n & 0xffff) as f32 / 65535., (n >> 16) as f32 / 65535.);
        self.goal = (1. + DETUNE * (2. * a - 1.), b);
        let k = 1. - (-(frames as f32) / (2.5 * RATE)).exp();
        self.here.0 += (self.goal.0 - self.here.0) * k;
        self.here.1 += (self.goal.1 - self.here.1) * k;
    }
    /// The next sample. `pace` slows it down while Overclock runs.
    #[inline]
    pub fn next(&mut self, pace: f32) -> f32 {
        let speed = pace * self.here.0;
        let raw = self.layers[0].next(speed, &mut self.dice) * SHARES.0 + self.layers[1].next(speed * SECOND, &mut self.dice) * SHARES.1;
        // Level, shade and what the shade costs move slowly: once in 32 samples is often enough,
        // and steps that small are far below anything a click needs.
        if self.tick == 0 {
            let level = 1. + SWELL * self.level.next(&mut self.dice);
            // Half of the colour belongs to the place, half of it wanders.
            self.shade = SHADE * (0.5 * self.here.1 + 0.25 * (1. + self.colour.next(&mut self.dice)));
            let back = (self.strength.0 / (self.strength.1 + 1e-9)).min(4.).sqrt();
            self.aim = level * back;
        }
        self.tick = (self.tick + 1) % 32;
        self.gain += (self.aim - self.gain) * 0.01;
        let low = self.tone.low(raw, 0.13);
        let shaded = raw + (low - raw) * self.shade;
        const K: f32 = 2. / RATE;
        self.strength.0 += K * (raw * raw - self.strength.0);
        self.strength.1 += K * (shaded * shaded - self.strength.1);
        shaded * self.gain
    }
}

#[cfg(test)]
mod tests {
    use super::super::beds::Looper;
    use super::*;

    const NAMES: [&str; 6] = ["loop_fan", "loop_servers", "loop_water", "loop_steam", "loop_shower", "loop_fire"];

    /// How much treble there is, fifty times a second, less its own slow average: what the ear
    /// takes for the rhythm of a noise.
    fn rhythm(sound: &[f32]) -> Vec<f32> {
        let all: Vec<f32> = sound.chunks_exact(882).map(|c| c.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>().sqrt()).collect();
        all.windows(51).map(|w| w[25] - w.iter().sum::<f32>() / 51.).collect()
    }
    /// The strongest likeness of a rhythm with itself, some time later: 1 is a loop. And after how many seconds.
    fn likeness(lone: &[f32], lags: std::ops::Range<usize>) -> (f32, f32) {
        let power: f32 = lone.iter().map(|x| x * x).sum::<f32>() / lone.len() as f32;
        lags.step_by(1).map(|lag| {
            let sum: f32 = lone.iter().zip(&lone[lag..]).map(|(a, b)| a * b).sum();
            (sum / (lone.len() - lag) as f32 / power, lag as f32 / 50.)
        }).fold((0., 0.), |a, b| if b.0 > a.0 { b } else { a })
    }
    fn db(ratio: f32) -> f32 {
        10. * ratio.log10()
    }
    fn power(sound: &[f32]) -> f32 {
        sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32
    }

    /// Six minutes of each machine, compared with itself at every distance from one second to
    /// three minutes. The plain loops are the same to more than 90 percent each time they come round.
    #[test]
    fn no_machine_and_no_water_repeats_within_minutes() {
        for (i, name) in NAMES.into_iter().enumerate() {
            let mut loops = Looper::new(name, 0.);
            let old: Vec<f32> = (0..60 * RATE as usize).map(|_| loops.next(1.)).collect();
            let (before, round) = likeness(&rhythm(&old), 50..1500);
            let mut drift = Drift::new(name, i as u32);
            let new: Vec<f32> = (0..360 * RATE as usize).map(|_| drift.next(1.)).collect();
            let (after, when) = likeness(&rhythm(&new), 50..9000);
            println!("{name}: a loop is like itself to {before:.2} after {round:.1} s, now at most {after:.2} after {when:.1} s");
            assert!(before > 0.8, "{name}: the measure does not see the loop: {before}");
            assert!(after < 0.3, "{name}: {after} after {when} s");
            // Not the same samples either: half a second from the start is found nowhere later on.
            let first = &new[..RATE as usize / 2];
            let same = (RATE as usize..new.len() - first.len()).step_by(7).any(|at| first.iter().zip(&new[at..]).all(|(a, b)| (a - b).abs() < 1e-4));
            assert!(!same, "{name} plays its beginning once more");
        }
    }

    #[test]
    fn they_are_as_loud_as_the_loops_were_and_nothing_clips() {
        for (i, name) in NAMES.into_iter().enumerate() {
            let mut loops = Looper::new(name, 0.);
            let old: Vec<f32> = (0..60 * RATE as usize).map(|_| loops.next(1.)).collect();
            let peak = |s: &[f32]| s.iter().fold(0f32, |a, b| a.max(b.abs()));
            // In any place: three of them, wide apart.
            for at in [V(0., 0., 0.), V(-9., 12., -40.), V(14., -6., 3.)] {
                let mut drift = Drift::new(name, i as u32);
                drift.stands(at, 1 << 20);
                let new: Vec<f32> = (0..240 * RATE as usize).map(|_| drift.next(1.)).collect();
                let change = db(power(&new) / power(&old));
                // Ten seconds at a time it never strays far either: no pumping.
                let (low, high) = new.chunks(10 * RATE as usize).map(|c| db(power(c) / power(&old))).fold((9f32, -9f32), |a, d| (a.0.min(d), a.1.max(d)));
                println!("{name} at {at:?}: {change:+.2} dB, ten seconds between {low:+.2} and {high:+.2}, peak {:.2} (loop {:.2})", peak(&new), peak(&old));
                assert!(change.abs() < 1.5, "{name}: {change} dB");
                assert!(low > -3. && high < 3., "{name}: {low} to {high} dB");
                assert!(peak(&new) < 1. && peak(&new) < peak(&old) * 1.6, "{name}: peak {}", peak(&new));
            }
        }
    }

    /// All of them at arm's length at once, through the real mixer, for a minute.
    #[test]
    fn a_room_full_of_machines_stays_in_range() {
        use super::super::{Ambience, Hum, Mixer};
        let kinds = [Hum::Fan, Hum::Servers, Hum::Water, Hum::Steam, Hum::Shower, Hum::Fire];
        let scene = Ambience { indoors: 1., power: 1., height: 12., hums: kinds.map(|k| (V(1., 0., 0.), k, 1., 0.)).to_vec(), ..Default::default() };
        let mut out = vec![0.; 60 * RATE as usize * 2];
        Mixer::default().mix(&mut out, 1., 0., &scene);
        let peak = out.iter().fold(0f32, |a, b| a.max(b.abs()));
        println!("six machines one metre away: peak {peak:.2}, {:+.1} dB of full scale on average", db(power(&out)));
        assert!(peak < 0.99, "peak {peak}");
        assert!(power(&out[out.len() / 2..]) > 1e-4, "they are silent");
    }

    /// The mixer may spend 10 ms on a second of sound, all in all. One machine may take a tenth of that.
    #[test]
    fn a_machine_costs_little() {
        let mut drift = Drift::new("loop_fan", 0);
        let mut loops = Looper::new("loop_fan", 0.);
        // The best of many runs, with a rest in between while other tests keep the machine busy:
        // those can only make it look slower.
        let time = |f: &mut dyn FnMut() -> f32| {
            let mut best = f32::MAX;
            for n in 0..120 {
                if n >= 8 {
                    if best < 0.8 {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(60));
                }
                let clock = std::time::Instant::now();
                let sum: f32 = (0..RATE as usize).map(|_| f()).sum();
                std::hint::black_box(sum);
                best = best.min(clock.elapsed().as_secs_f32() * 1000.);
            }
            best
        };
        let (new, old) = (time(&mut || drift.next(1.)), time(&mut || loops.next(1.)));
        println!("one second of a machine takes {new:.2} ms, of a plain loop {old:.2} ms");
        if !cfg!(debug_assertions) {
            assert!(new < 1., "{new} ms");
        }
    }

    #[test]
    fn every_place_has_machines_of_its_own() {
        let run = |at: V| {
            let mut drift = Drift::new("loop_fan", 0);
            drift.stands(at, 1 << 20);
            drift.here
        };
        let (a, b, c) = (run(V(0., 0., 0.)), run(V(-9., 12., -40.)), run(V(0.3, 0.2, -0.3)));
        assert!(a != b, "two rooms sound alike");
        assert!(a == c, "a step aside changes the fan");
        assert!((a.0 - 1.).abs() <= DETUNE && (b.0 - 1.).abs() <= DETUNE);
        // Walking over does not bend the pitch: after one block it has hardly moved.
        let mut drift = Drift::new("loop_fan", 0);
        drift.stands(V(0., 0., 0.), 1 << 20);
        drift.stands(V(-9., 12., -40.), 64);
        assert!((drift.here.0 - a.0).abs() < 0.0001);
    }
}

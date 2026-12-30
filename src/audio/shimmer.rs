//! The faint electric shimmer of the mist at the target of a Glitch, for as long as one aims.
//!
//! It is made of grains: snippets of a few hundredths of a second, cut out of recordings of a
//! sizzling wire, of the tubes in a corridor and of an arc. They ring in three narrow bands,
//! as if they fell on glass. Each band climbs, and when it gets too high to be heard another one
//! has long begun further down. So it rises all the time and never arrives, like the squares of
//! the mist (mist.rs).
//!
//! It is meant to be missed when it stops rather than noticed while it is there. Only the
//! player hears it: it is no noise in the sense of the rules.
use super::bank::{bank, Clip};
use super::dsp::{cutoff, Dice, Glide, OnePole, Svf, Tune, RATE};
use super::Ambience;
use std::f32::consts::TAU;

/// Loudness of all of it, small: in a quiet room one can just hear it.
const LEVEL: f32 = 0.28;
/// Where a band begins, in Hz, and how clearly it rings.
const FOOT: f32 = 1500.;
const RING: f32 = 9.;
/// Grains that may sound at the same time, and how many begin in a second.
const MOST: usize = 10;
const EACH: f32 = 62.;
/// Seconds in which a layer climbs all the way, how many octaves that is, and how many layers
/// there are, one above the other.
const CLIMB: f32 = 2.6;
const OCTAVES: f32 = 2.;
const LAYERS: usize = 3;

#[derive(Clone, Copy)]
struct Grain {
    clip: usize,
    layer: usize,
    position: f32,
    speed: f32,
    /// How far it has come, from 0 to 1, and by how much in each sample.
    age: f32,
    step: f32,
    ears: [f32; 2],
}

pub struct Shimmer {
    dice: Dice,
    clips: [Clip; 3],
    grains: Vec<Grain>,
    level: Glide,
    /// Seconds until the next grain.
    wait: f32,
    /// How far the layers have climbed, from 0 to 1, and whose turn it is.
    height: f32,
    turn: usize,
    /// The bands, for each ear.
    bands: [[Svf; 2]; LAYERS],
    /// Nothing low: that would be a machine.
    low: [OnePole; 2],
}

impl Default for Shimmer {
    fn default() -> Self {
        Self {
            dice: Dice::new(0x51a7_33e9),
            clips: ["loop_sizzle", "loop_tubes", "loop_arc"].map(|name| bank().clip(name)),
            grains: Vec::with_capacity(MOST),
            level: Glide::at(0.),
            wait: 0.,
            height: 0.,
            turn: 0,
            bands: Default::default(),
            low: Default::default(),
        }
    }
}

impl Shimmer {
    /// How far a layer has climbed, from 0 to 1.
    fn up(&self, layer: usize) -> f32 {
        (self.height + layer as f32 / LAYERS as f32).fract()
    }
    fn sow(&mut self) {
        self.turn = (self.turn + 1) % LAYERS;
        let up = self.up(self.turn);
        // Each layer comes in from below and leaves above, and nobody hears either.
        let loud = (up * TAU * 0.5).sin().powi(2);
        let clip = [0, 0, 1, 2][self.dice.pick(4)];
        let data = &self.clips[clip];
        let long = self.dice.range(0.016, 0.048);
        let speed = data.speed * 0.8 * (up * OCTAVES).exp2() * self.dice.range(0.97, 1.03);
        let room = data.data.len() as f32 - speed * long * RATE - 2.;
        if room <= 0. || self.grains.len() >= MOST {
            return;
        }
        let side = self.dice.range(0.15, 0.85);
        let gain = loud * self.dice.range(0.4, 1.);
        self.grains.push(Grain { clip, layer: self.turn, position: self.dice.range(0., room), speed, age: 0., step: 1. / (long * RATE), ears: [gain * (1. - side).sqrt(), gain * side.sqrt()] });
    }

    pub fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], scene: &Ambience) {
        let frames = out.len();
        // It comes up with the mist and is cut off by the jump.
        self.level.aim(scene.mist * LEVEL, if scene.mist > 0. { 0.10 } else { 0.03 }, frames);
        if self.level.silent() {
            self.grains.clear();
            self.height = 0.;
            return;
        }
        let seconds = frames as f32 / RATE;
        self.height = (self.height + seconds / CLIMB).fract();
        self.wait -= seconds;
        while self.wait <= 0. {
            // Never at equal distances, or it would hum.
            self.wait += self.dice.range(0.2, 1.8) / EACH;
            self.sow();
        }
        let tone = cutoff(1500.);
        let tunes: [Tune; LAYERS] = std::array::from_fn(|i| Tune::new(FOOT * (self.up(i) * OCTAVES).exp2(), RING));
        for (frame, echo) in out.iter_mut().zip(echo.iter_mut()) {
            let level = self.level.next();
            let mut layers = [[0.; 2]; LAYERS];
            for g in &mut self.grains {
                if g.age >= 1. {
                    continue;
                }
                let swell = 0.5 - 0.5 * (g.age * TAU).cos();
                let sample = self.clips[g.clip].read(g.position) * swell;
                (g.age, g.position) = (g.age + g.step, g.position + g.speed);
                layers[g.layer][0] += sample * g.ears[0];
                layers[g.layer][1] += sample * g.ears[1];
            }
            for i in 0..2 {
                let mut ear = 0.;
                for (k, tune) in tunes.iter().enumerate() {
                    // A little of the grain itself stays, or it would sound like a flute.
                    ear += self.bands[k][i].run(layers[k][i], tune).1 + 0.07 * layers[k][i];
                }
                let sample = self.low[i].high(ear, tone) * level;
                frame[i] += sample;
                echo[i] += sample * 0.35;
            }
        }
        self.grains.retain(|g| g.age < 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::super::dsp::BLOCK;
    use super::*;

    /// What one hears of it in so many seconds, one ear.
    fn run(s: &mut Shimmer, seconds: f32, mist: f32) -> Vec<f32> {
        let scene = Ambience { mist, ..Default::default() };
        let mut all = Vec::new();
        for _ in 0..(seconds * RATE) as usize / BLOCK {
            let (mut out, mut echo) = ([[0.; 2]; BLOCK], [[0.; 2]; BLOCK]);
            s.mix(&mut out, &mut echo, &scene);
            all.extend(out.map(|f| f[0]));
        }
        all
    }
    fn loud(x: &[f32]) -> f32 {
        (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
    }

    /// It is there while one aims, without a gap, and gone a moment after the jump. It is always
    /// much quieter than a quiet room.
    #[test]
    fn the_shimmer_is_faint_steady_and_ends_with_the_aim() {
        let mut s = Shimmer::default();
        assert_eq!(loud(&run(&mut s, 0.2, 0.)), 0.);
        run(&mut s, 0.3, 1.);
        let all = run(&mut s, 8., 1.);
        let parts: Vec<f32> = all.chunks((RATE * 0.25) as usize).map(loud).collect();
        let (low, high) = parts.iter().fold((9f32, 0f32), |(l, h), x| (l.min(*x), h.max(*x)));
        println!("shimmer {:.5} on average, {low:.5} to {high:.5}", loud(&all));
        assert!((0.0008..0.006).contains(&loud(&all)) && high < 4. * low, "{} from {low} to {high}", loud(&all));
        // No clicks: grains begin and end at nothing.
        assert!(all.windows(2).all(|w| (w[1] - w[0]).abs() < 0.03));
        let end = run(&mut s, 0.4, 0.);
        assert!(loud(&end[end.len() / 2..]) < 1e-5, "it goes on after the jump");
    }

    /// Compared with what one hears anyway, and only where it sounds, above 2500 Hz: in a quiet
    /// room it comes close to that, and in the rain it is far below.
    #[test]
    fn it_never_drowns_the_steps_of_a_guard() {
        use crate::audio::Mixer;
        let above = |x: &[f32]| {
            let (mut a, mut b, k) = (OnePole::default(), OnePole::default(), cutoff(2500.));
            loud(&x.iter().map(|x| b.high(a.high(*x, k), k)).collect::<Vec<_>>())
        };
        let mine = above(&run(&mut Shimmer::default(), 6., 1.)[RATE as usize..]);
        let around = |scene: Ambience| {
            let (mut mixer, mut all) = (Mixer::default(), vec![0.; 6 * 2 * RATE as usize]);
            mixer.mix(&mut all, 1., 0., &scene);
            above(&all.chunks(2).skip(RATE as usize * 2).map(|x| x[0]).collect::<Vec<_>>())
        };
        let room = around(Ambience { indoors: 1., room: 0.4, power: 1., ..Default::default() });
        let street = around(Ambience { height: 2., power: 1., ..Default::default() });
        println!("shimmer {mine:.5}, a room {room:.5}, the street {street:.5}");
        assert!(mine < 2.5 * room && mine < 0.5 * street, "shimmer {mine:.5}, a room {room:.5}, the street {street:.5}");
    }

    /// `NULL_DEMO=shimmer.wav dev/test -v demo_shimmer` writes ten seconds of it, ten times louder than
    /// in the game, to look at and to listen to.
    #[test]
    fn demo_shimmer() {
        let Ok(path) = std::env::var("NULL_DEMO") else { return };
        let all = run(&mut Shimmer::default(), 10., 1.);
        super::super::tests::write_wav(&path, &all.iter().flat_map(|x| [x * 10.; 2]).collect::<Vec<_>>());
    }
}

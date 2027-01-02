//! The sound of a slide, for as long as the slide lasts.
//!
//! A body dragged over a floor is cloth and boots on grit, and that recording is short. So
//! it is only the start. Under it lie things that can go on: hiss for grit, running water
//! for a wet street, air for cloth. How much of each, and how bright, is the floor. On steel
//! a narrow band of the same noise rings, as a grating does under something dragged.
//!
//! Loudness and pitch follow how hard the slide is (skid.rs of the game), which begins and
//! ends at nothing. A slide that stops early takes its sound with it within a few
//! hundredths of a second, and the boot that ends it is a cue of its own.
use super::bank::{bank, Clip};
use super::beds::Looper;
use super::dsp::{cutoff, Glide, OnePole, Svf, Tune};
use super::{Ambience, Floor};

/// How much there is of the dragged cloth, the grit, the water, the air and the ring of
/// steel, and where the brightness ends in Hz.
struct Recipe([f32; 5], f32);

fn recipe(floor: Floor) -> Recipe {
    match floor {
        Floor::Water => Recipe([0.55, 0.05, 1.5, 0.10, 0.], 7000.),
        Floor::Stone | Floor::Glass => Recipe([0.9, 0.10, 0., 0.12, 0.], 5200.),
        Floor::Metal | Floor::Duct => Recipe([0.7, 0.12, 0., 0.10, 0.55], 6400.),
        Floor::Carpet => Recipe([0.62, 0., 0., 0.40, 0.], 380.),
    }
}

pub struct Skid {
    /// The recording of a drag, played once from the moment the slide begins.
    drag: Clip,
    at: f32,
    grit: Looper,
    water: Looper,
    air: Looper,
    level: Glide,
    pace: Glide,
    parts: [Glide; 5],
    bright: Glide,
    dull: [OnePole; 2],
    ring: Svf,
    on: bool,
    floor: Floor,
}

impl Default for Skid {
    fn default() -> Self {
        Self {
            drag: bank().clip("slide"),
            at: f32::MAX,
            grit: Looper::new("loop_sizzle", 0.23),
            water: Looper::new("loop_shower", 0.48),
            air: Looper::new("loop_rush", 0.71),
            level: Glide::default(),
            pace: Glide::at(1.),
            parts: Default::default(),
            bright: Glide::at(5000.),
            dull: Default::default(),
            ring: Svf::default(),
            on: false,
            floor: Floor::Stone,
        }
    }
}

impl Skid {
    pub fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], scene: &Ambience, pace: f32) {
        let frames = out.len();
        let now = scene.skid.is_some();
        let (floor, much) = scene.skid.unwrap_or((self.floor, 0.));
        let much = much.clamp(0., 1.);
        if now && !self.on {
            // A new slide. The weight coming down is a cue, so the drag starts just behind
            // its own first moment. On a floor of another kind it starts as that floor.
            self.at = 0.03 * super::dsp::RATE * self.drag.speed;
            if self.level.silent() {
                let Recipe(parts, bright) = recipe(floor);
                self.parts = parts.map(Glide::at);
                self.bright = Glide::at(bright);
            }
        }
        (self.on, self.floor) = (now, floor);
        // Up as fast as the body gets down. Down a little slower, or it would click, but an
        // early end is still heard as an end.
        self.level.aim(much.sqrt(), if now { 0.03 } else { 0.045 }, frames);
        if self.level.silent() {
            return;
        }
        let Recipe(parts, bright) = recipe(floor);
        for (glide, aim) in self.parts.iter_mut().zip(parts) {
            glide.aim(aim, 0.05, frames);
        }
        self.bright.aim(bright * (0.55 + 0.45 * much), 0.05, frames);
        self.pace.aim((0.8 + 0.3 * much) * pace.sqrt(), 0.05, frames);
        let tone = cutoff(self.bright.ahead(frames));
        let steel = Tune::new(2100. * (0.85 + 0.15 * much), 9.);
        let last = self.drag.data.len() as f32 - 2.;
        for (frame, echo) in out.iter_mut().zip(echo.iter_mut()) {
            let level = self.level.next();
            let speed = self.pace.next();
            self.bright.next();
            let [drag, grit, water, air, ring] = [0, 1, 2, 3, 4].map(|i| self.parts[i].next());
            let cloth = if self.at < last {
                self.at += speed * 0.9 * self.drag.speed;
                self.drag.read(self.at.min(last))
            } else {
                0.
            };
            let bed = self.grit.next(speed) * grit + self.water.next(speed * 1.1) * water + self.air.next(speed * 1.3) * air;
            let rung = self.ring.run(bed + cloth * 0.5, &steel).1 * ring * 0.12;
            let sample = (self.dull[0].low(cloth * drag + bed, tone) + rung) * level * 0.5;
            // It is under the listener: a little wider than one point, and hardly any room.
            let wide = self.dull[1].low(sample, 0.02);
            frame[0] += sample + 0.25 * wide;
            frame[1] += sample - 0.25 * wide;
            echo[0] += sample * 0.12;
            echo[1] += sample * 0.12;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::dsp::{BLOCK, RATE};
    use super::*;

    /// What one ear hears in so many seconds.
    fn run(s: &mut Skid, seconds: f32, now: Option<(Floor, f32)>) -> Vec<f32> {
        let scene = Ambience { skid: now, ..Default::default() };
        let mut all = Vec::new();
        for _ in 0..(seconds * RATE) as usize / BLOCK {
            let (mut out, mut echo) = ([[0.; 2]; BLOCK], [[0.; 2]; BLOCK]);
            s.mix(&mut out, &mut echo, &scene, 1.);
            all.extend(out.map(|f| f[0]));
        }
        all
    }
    fn loud(x: &[f32]) -> f32 {
        (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
    }
    /// Share of what is heard that lies above about 2 kHz.
    fn bright(x: &[f32]) -> f32 {
        let (mut low, k) = (OnePole::default(), cutoff(2000.));
        let high: Vec<f32> = x.iter().map(|x| x - low.low(*x, k)).collect();
        loud(&high) / loud(x).max(1e-9)
    }

    #[test]
    fn a_slide_is_heard_for_as_long_as_it_lasts_and_not_longer() {
        for floor in [Floor::Water, Floor::Stone, Floor::Metal, Floor::Carpet] {
            let mut s = Skid::default();
            assert_eq!(loud(&run(&mut s, 0.1, None)), 0., "before anybody slides");
            // A whole slide, in tenths of a second. No recording of a drag is that long.
            let whole: Vec<Vec<f32>> = (0..7).map(|_| run(&mut s, 0.1, Some((floor, 0.8)))).collect();
            let parts: Vec<f32> = whole.iter().map(|x| loud(x)).collect();
            let jump = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0., f32::max);
            println!("{floor:?} {parts:.4?}");
            assert!(parts.iter().all(|l| *l > 0.006 && *l < 0.2), "{floor:?} {parts:?}");
            // It ends early: nearly nothing after a tenth of a second, nothing after three.
            let end = run(&mut s, 0.3, None);
            let n = end.len();
            assert!(loud(&end[n / 3..n / 2]) < 0.1 * parts[6], "{floor:?} runs on");
            assert!(loud(&end[n * 5 / 6..]) < 1e-4, "{floor:?} never ends");
            // No step in the wave that the slide itself did not have: it would be a click.
            assert!(jump(&end) <= whole.iter().map(|x| jump(x)).fold(0., f32::max), "{floor:?} clicks");
        }
    }

    #[test]
    fn every_floor_slides_in_its_own_voice_and_a_hard_slide_is_louder() {
        let heard = |floor, much| {
            let mut s = Skid::default();
            run(&mut s, 0.15, Some((floor, much)));
            run(&mut s, 0.4, Some((floor, much)))
        };
        let [wet, stone, metal, carpet] = [Floor::Water, Floor::Stone, Floor::Metal, Floor::Carpet].map(|f| heard(f, 1.));
        println!("wet {:.4} {:.2}  stone {:.4} {:.2}  metal {:.4} {:.2}  carpet {:.4} {:.2}", loud(&wet), bright(&wet), loud(&stone), bright(&stone), loud(&metal), bright(&metal), loud(&carpet), bright(&carpet));
        assert!(bright(&wet) > bright(&stone), "water hisses");
        assert!(bright(&carpet) < 0.7 * bright(&stone), "carpet is dull");
        assert!(loud(&carpet) < loud(&stone), "carpet is quiet");
        assert!(loud(&metal) > loud(&stone) * 0.8);
        let soft = heard(Floor::Stone, 0.2);
        assert!(loud(&soft) < 0.7 * loud(&stone));
    }
}

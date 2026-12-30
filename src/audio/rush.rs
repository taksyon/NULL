//! Wind in the ears of somebody who falls, or rides down a rope.
//!
//! The faster, the louder and the brighter. It buffets each ear by itself, and at speed
//! the coat begins to flap. A plain jump makes none of it, and it ends the moment the
//! feet are on something again.
use super::beds::Looper;
use super::dsp::{cutoff, Dice, Glide, OnePole, RATE};
use super::Ambience;

pub struct Rush {
    dice: Dice,
    /// The same air, begun in different places and at different speeds, so that it is
    /// all around the head and not in the middle of it.
    air: [Looper; 2],
    coat: [Looper; 2],
    level: Glide,
    /// Pressure on each ear, where that is heading and for how long.
    buffet: [Glide; 2],
    heading: [f32; 2],
    wait: [f32; 2],
    dull: [OnePole; 2],
}

impl Default for Rush {
    fn default() -> Self {
        Self {
            dice: Dice::new(0x0a17_f10c),
            air: [Looper::new("loop_rush", 0.), Looper::new("loop_rush", 0.41)],
            coat: [Looper::new("loop_flap", 0.1), Looper::new("loop_flap", 0.6)],
            level: Glide::default(),
            buffet: [Glide::at(1.); 2],
            heading: [1.; 2],
            wait: [0.; 2],
            dull: Default::default(),
        }
    }
}

impl Rush {
    pub fn mix(&mut self, out: &mut [[f32; 2]], scene: &Ambience, pace: f32) {
        let frames = out.len();
        let fast = scene.rush.clamp(0., 1.6);
        // Builds up with the fall, but stops at once: the boots are down, or on somebody. What
        // follows is a blow, and nothing of the air may lie over it.
        let slide = if fast > self.level.value() { 0.1 } else if fast > 0. { 0.05 } else { 0.008 };
        self.level.aim(fast, slide, frames);
        if self.level.silent() {
            return;
        }
        let now = self.level.value();
        for i in 0..2 {
            self.wait[i] -= frames as f32 / RATE;
            if self.wait[i] <= 0. {
                self.wait[i] = self.dice.range(0.05, 0.22);
                self.heading[i] = self.dice.range(0.55, 1.2);
            }
            self.buffet[i].aim(self.heading[i], 0.05, frames);
        }
        let tone = cutoff(260. + 5600. * now * now);
        let speed = (0.75 + 0.45 * now) * pace.sqrt();
        for frame in out.iter_mut() {
            let level = self.level.next();
            for i in 0..2 {
                let air = self.air[i].next(speed * [1., 1.07][i]);
                let coat = self.coat[i].next(speed * [1.25, 1.36][i]);
                let gust = self.buffet[i].next();
                frame[i] += self.dull[i].low(air, tone) * gust * level * 0.62
                    + coat * level * level * 0.3;
            }
        }
    }
}

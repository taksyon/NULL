//! The ARC while it burns: from the launcher on the wrist, and from whoever it holds.
//!
//! An arc that hangs on alternating current goes out and strikes again with every half
//! wave, a hundred times a second. That is the rough buzz everybody knows from a
//! Jacob's ladder. So the recording of a real welding arc is let through in a hundred
//! short bursts a second here, no two of them equally strong, each begun by the snap of
//! a real discharge, over the hum of a coil and the crackle of an old transformer. When
//! the arc is weak it strikes less often, so pitch and loudness both follow
//! `Game::arc.on`.
use super::bank::{bank, Clip};
use super::beds::Looper;
use super::dsp::{cutoff, Dice, Glide, OnePole, RATE};
use super::voice::{hear, Placement};
use super::{Ambience, Listener, V};

/// Strikes a second when the arc is about to die, and at full strength.
const STRIKES: (f32, f32) = (74., 104.);
/// Loudness at the hand, in the left ear and the right: the launcher is on the left.
const HAND: [f32; 2] = [0.4, 0.28];
/// Loudness beside the other end, and how far away that has halved.
const TARGET: (f32, f32) = (0.36, 4.);

/// One end of the arc.
struct End {
    burn: Looper,
    /// The snap of one strike, and how far into it we are.
    snap: Clip,
    played: f32,
    /// Where the present half wave is, 0..1, and how hard it struck.
    phase: f32,
    strength: f32,
}

impl End {
    fn new(snap: &str, start: f32) -> Self {
        let snap = bank().clip(snap);
        Self { burn: Looper::new("loop_arc", start), snap, played: 1e6, phase: start, strength: 1. }
    }
    /// The next sample. `rate` is strikes per sample.
    #[inline]
    fn next(&mut self, speed: f32, rate: f32, dice: &mut Dice) -> f32 {
        self.phase += rate;
        if self.phase >= 1. {
            self.phase -= 1.;
            self.strength = dice.range(0.4, 1.);
            self.played = 0.;
        }
        // Strikes hard, then starves until the current turns round.
        let burst = (self.phase * 14.).min(1.) * (-2.6 * self.phase).exp();
        // The last few per cent take the edge off the jump back to zero.
        let close = ((1. - self.phase) * 14.).min(1.);
        self.played += speed;
        let snap = self.snap.read(self.played) * self.strength;
        self.burn.next(speed) * (0.1 + 2.2 * burst * close * self.strength) + snap * 0.9
    }
}

pub struct Arcing {
    dice: Dice,
    /// At the hand and at the target. Two of them, because one sound in two places
    /// would cancel itself out in part.
    ends: [End; 2],
    hum: Looper,
    crackle: Looper,
    level: Glide,
    /// Where the other end was last, and how much is in between. It dies away there and
    /// not beside the ear.
    last: (V, f32),
    /// The target's share for each ear, and its treble lost on the way.
    there: [Glide; 2],
    dull: [OnePole; 2],
    /// The arc never burns evenly: how well it does right now, where that is heading
    /// and for how long.
    steady: Glide,
    heading: f32,
    wait: f32,
}

impl Default for Arcing {
    fn default() -> Self {
        Self {
            dice: Dice::new(0xe1ec_7c0d),
            ends: [End::new("arc_pop_0", 0.), End::new("arc_pop_1", 0.53)],
            hum: Looper::new("loop_mains", 0.2),
            crackle: Looper::new("loop_sizzle", 0.3),
            level: Glide::default(),
            last: (V(0., 0., 0.), 0.),
            there: Default::default(),
            dull: Default::default(),
            steady: Glide::at(1.),
            heading: 1.,
            wait: 0.,
        }
    }
}

impl Arcing {
    pub fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], scene: &Ambience) {
        let frames = out.len();
        let on = scene.arc.map_or(0., |(on, at, muffle)| {
            self.last = (at, muffle);
            on
        });
        let (at, muffle) = self.last;
        let on = on.clamp(0., 1.);
        self.level.aim(on, 0.012, frames);
        if self.level.silent() {
            return;
        }
        self.wait -= frames as f32 / RATE;
        if self.wait <= 0. {
            // Now and then it nearly tears off.
            let slips = self.dice.pick(9) == 0;
            self.heading = if slips { 0.2 } else { self.dice.range(0.6, 1.) };
            self.wait = if slips { 0.035 } else { self.dice.range(0.03, 0.16) };
        }
        self.steady.aim(self.heading, 0.012, frames);
        let burning = on * self.steady.value();
        let rate = (STRIKES.0 + (STRIKES.1 - STRIKES.0) * burning) / RATE;
        let speed = 0.78 + 0.27 * burning;

        let listener = Listener { ear: scene.ear, yaw: scene.yaw };
        let place = Placement { at: Some(at), gain: TARGET.0, reach: TARGET.1, send: 0., muffle };
        let heard = hear(&place, &listener);
        for i in 0..2 {
            self.there[i].aim(heard.gain[i], 0.03, frames);
        }
        let tone = heard.tone.map(cutoff);
        for (frame, echo) in out.iter_mut().zip(echo.iter_mut()) {
            // How well it burns shows in the loudness, not only in the pitch.
            let level = self.level.next() * (0.35 + 0.65 * self.steady.next());
            let near = self.ends[0].next(speed, rate, &mut self.dice)
                + self.hum.next(0.9 + 0.1 * speed) * 0.13
                + self.crackle.next(1.1) * 0.3;
            // A little out of step with the hand.
            let far = self.ends[1].next(speed * 1.06, rate, &mut self.dice);
            for i in 0..2 {
                let there = self.dull[i].low(far, tone[i]) * self.there[i].next();
                let sample = (near * HAND[i] + there) * level;
                frame[i] += sample;
                echo[i] += sample * 0.3;
            }
        }
    }
}

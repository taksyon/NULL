//! What the left hand is up to, and since when.
//!
//! It fires the launcher, makes the gestures of the powers, shakes itself out after the
//! ARC, and does small things when there is nothing to do. This file only counts the
//! seconds. Like the rest of [`Poise`] it never feeds back into the rules. What it looks
//! like is in arm_left.rs.
use super::*;

data! {
    /// The last shot and the last power, in seconds since they began.
    #[derive(Copy, Debug, PartialEq)]
    struct Deed {
        shot: f32,
        /// What of the shot was left out at its beginning, and whether it only clicked.
        skip: f32,
        dud: bool,
        cast: f32,
        power: usize,
        inward: bool,
    }
}
impl Deed {
    /// Nothing has happened for a long time.
    pub const NONE: Deed = Deed { shot: 99., skip: 0., dud: false, cast: 99., power: 0, inward: false };

    pub fn of(p: &Poise) -> Deed {
        Deed { shot: p.shot, skip: p.skip, dud: p.dud, cast: p.cast, power: p.power, inward: p.inward }
    }
    /// The same deeds without the later one.
    pub fn earlier(self) -> Deed {
        if self.shoots() { Deed { shot: 99., ..self } } else { Deed { cast: 99., ..self } }
    }
    /// The shot is the later one of the two.
    pub fn shoots(&self) -> bool {
        self.shot - self.skip <= self.cast
    }
    /// Seconds since the key of the later one was pressed.
    pub fn age(&self) -> f32 {
        (self.shot - self.skip).min(self.cast)
    }
    /// How far the latest deed has taken over from what the arm did before, 0..1. A shot cannot wait, and the first
    /// picture after the key already shows the arm on its way. The powers may take the
    /// hand along softly.
    pub fn takeover(&self) -> f32 {
        match *self {
            d if d.shoots() => 1. - (1. - ((d.age() + 0.002) / 0.045).min(1.)).powi(3),
            Deed { cast, power: 0 | 3, .. } => smooth(cast / 0.06),
            Deed { cast, .. } => smooth(cast / 0.12),
        }
    }
    /// The same deeds, some seconds later.
    pub fn later(self, t: f32) -> Deed {
        Deed { shot: self.shot + t, cast: self.cast + t, ..self }
    }
}

/// Small things to do, and how many seconds they take: the fingers close one after the
/// other, the hand is stretched, the thumb rubs over the finger tips, a glance at the
/// lights of the launcher. tools/arm_left.py has the clips in the same order.
pub const ROLL: [f32; 4] = [1.15, 2.0, 2.2, 2.2];
/// Seconds of rest before the next one, at least and at most.
const REST: (f32, f32) = (8., 20.);

/// S-curve from 0 to 1.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A number from 0 to just under 1 that looks random, always the same for the same `i`.
fn rand(i: u32) -> f32 {
    let x = (i ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b);
    let x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    ((x ^ (x >> 16)) & 0xffff) as f32 / 65536.
}

impl Poise {
    /// The key for FIRE: the arm is on its way to the target. `skip` is how much of that way
    /// lies behind it, because the arm is still out from the last shot.
    pub fn raises(&mut self, skip: f32) {
        self.before = Deed::of(self);
        (self.shot, self.skip, self.dud) = (skip, skip, false);
    }
    /// The fist is closed, with or without a round in the launcher. Some shots have no key of
    /// their own, like the spike in the middle of a double drop kill: the arm is there at once.
    fn closes(&mut self) {
        if (self.shot - trigger::REACH).abs() > 0.02 {
            self.raises(trigger::REACH);
        }
        // From here on the clip and the shot run side by side, to the step.
        self.shot = trigger::REACH;
    }
    /// A round leaves the launcher.
    pub fn fires(&mut self) {
        self.closes();
        self.fired = 0.;
    }
    /// A power begins.
    pub fn casts(&mut self, power: usize, inward: bool) {
        self.before = Deed::of(self);
        (self.cast, self.power, self.inward) = (0., power, inward);
    }
    /// The trigger is pulled, but there is nothing left to fire.
    pub fn clicks(&mut self) {
        self.closes();
        self.dud = true;
        self.click = 0.;
    }
    /// Move on by one step. `arc` is how strongly the ARC burns, `calm` whether the hand
    /// has nothing better to do.
    pub fn idle_hand(&mut self, arc: f32, calm: bool, dt: f32) {
        if arc > 0.35 {
            self.spent = 0.;
            self.strain += (1. - self.strain) * (7. * dt).min(1.);
        } else {
            self.spent += dt;
            if self.spent > 2. {
                self.strain = 0.;
            }
        }
        self.dry += ((self.click < 0.4) as u8 as f32 - self.dry) * (if self.click < 0.4 { 30. } else { 7. } * dt).min(1.);
        let calm = calm && arc <= 0. && self.click > 2.5 && self.shot.min(self.cast).min(self.spent) > 2.5;
        self.leisure += (calm as u8 as f32 - self.leisure) * (9. * dt).min(1.);
        self.fidget += dt;
        self.lull = if calm { self.lull + dt } else { 0. };
        // Every wait is different, and never the same thing twice in a row.
        let luck = |k: u32| rand(self.whims.wrapping_mul(37).wrapping_add(k));
        if self.lull > REST.0 + (REST.1 - REST.0) * luck(5) {
            self.whim = (self.whim + 1 + (luck(11) * (ROLL.len() - 1) as f32) as usize) % ROLL.len();
            (self.lull, self.fidget) = (0., 0.);
            self.whims = self.whims.wrapping_add(1);
        }
    }
}

impl Game {
    /// Nothing for the left hand to do: no fight, nobody in its grip, no hurry.
    pub fn at_leisure(&self) -> bool {
        let p = &self.poise;
        let still = matches!(self.motion.act, Act::Idle | Act::Walk | Act::Run | Act::Prowl);
        still && self.menace <= 0. && !self.aim && !self.block && self.grab.is_none() && self.carry.is_none() && p.swing > 3. && p.look < 0.01 && p.hurled > 3.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn street() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.energy = 100.;
        g
    }

    #[test]
    fn a_new_gesture_remembers_the_one_before() {
        let mut g = street();
        g.power(1);
        for _ in 0..24 {
            g.tick(DT, &[0; 512]);
        }
        g.fire();
        assert!(g.poise.shot == 0. && g.poise.before.power == 1);
        assert!((g.poise.before.cast - 0.2).abs() < 0.03);
        let on = g.poise.before.later(0.05);
        assert!(on.cast > g.poise.before.cast && on.shot > 90.);
    }

    #[test]
    fn an_idle_hand_finds_something_to_do_every_8_to_20_seconds() {
        let mut p = Poise::default();
        let (mut since, mut last, mut seen) = (0., None, [0; ROLL.len()]);
        for _ in 0..(300. / DT) as usize {
            let before = p.whims;
            p.idle_hand(0., true, DT);
            since += DT;
            if p.whims != before {
                assert!((REST.0 - 0.1..REST.1 + 0.1).contains(&since), "{since}");
                assert_ne!(last, Some(p.whim));
                (since, last) = (0., Some(p.whim));
                seen[p.whim] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n > 1), "{seen:?}");
        // Not in the middle of something.
        let before = p.whims;
        for _ in 0..(60. / DT) as usize {
            p.idle_hand(0., false, DT);
        }
        assert!(p.whims == before && p.leisure < 0.01);
    }

    #[test]
    fn the_hand_is_shaken_out_after_the_arc() {
        let mut p = Poise::default();
        for _ in 0..120 {
            p.idle_hand(1., false, DT);
        }
        assert!(p.spent == 0. && p.strain > 0.9);
        for _ in 0..60 {
            p.idle_hand(0., false, DT);
        }
        assert!((p.spent - 0.5).abs() < 0.02 && p.strain > 0.9);
    }
}

//! VEIL, the power BLACKOUT: how much of the player is a hologram right now.
//!
//! The rules only know `Game::cloak`, the seconds during which nobody sees the player.
//! This file watches that number and works out what it looks like:
//!
//! * Coming: the body turns into a hologram, from the left hand up the arm and over the
//!   rest, within a third of a second (`on`).
//! * The last second and a half: single pieces turn solid for a moment, in a rhythm that
//!   gets faster, so that the end can be felt coming (`patches`).
//! * Going: the pieces flicker back (`back`).
//! * An attack without the upgrade cuts the veil short. It burns away from the hand that
//!   did it (`burn`), and is gone when the rules say so.
//!
//! Nothing in here changes the rules. hologram.rs draws it.

/// From 0 to 1 without a jerk at either end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Seconds until the whole body is a hologram, and until it is solid again.
const COMING: f32 = 0.35;
const GOING: f32 = 0.42;
/// How long before the end it begins to stutter.
const STUTTER: f32 = 1.5;
/// The stutters: seconds left when one begins, how long it lasts, and how much of the
/// body it shows.
const STUTTERS: [(f32, f32, f32); 6] =
    [(1.42, 0.058, 0.32), (1.02, 0.066, 0.38), (0.70, 0.066, 0.45), (0.45, 0.058, 0.52), (0.26, 0.050, 0.60), (0.12, 0.042, 0.68)];

data! {
    #[derive(Copy, Default, Debug, PartialEq)]
    struct Veil {
        /// How far the hologram has come, 0..1.
        on: f32,
        /// How much of the body is solid again at the end, 0..1.
        back: f32,
        /// How much an attack has burnt away, 0..1, and how much more per second.
        burn: f32,
        pace: f32,
        /// It burns from the right hand, the one with the blade.
        right: bool,
        /// Seconds the veil still lasts.
        left: f32,
    }
}

impl Veil {
    /// Move on by `dt` seconds. `cloak` is how long the rules still hide the player, and
    /// `blade` whether the latest attack was one with the blade.
    pub fn follow(&mut self, cloak: f32, blade: bool, dt: f32) {
        let before = std::mem::replace(&mut self.left, cloak);
        if cloak > before && self.burn > 0. {
            // Put on again while the last one burnt. What is solid by now fades again.
            (self.on, self.back, self.burn) = (1., self.back.max(self.burn), 0.);
        }
        if cloak > 0. {
            if self.on > 0. && self.burn <= 0. && before - cloak > dt + 0.05 {
                (self.pace, self.right) = (1. / cloak, blade);
                self.burn = 0.001;
            }
            self.on = (self.on + dt / COMING).min(1.);
            self.back = (self.back - dt / COMING).max(0.);
        } else if self.burn <= 0. && self.on > 0. {
            self.back += dt / GOING;
        }
        if self.burn > 0. {
            // Burnt away stays burnt away until the rules are done as well.
            self.burn = (self.burn + dt * self.pace).min(1.);
        }
        if cloak <= 0. && (self.back >= 1. || self.burn > 0.) {
            *self = Self { left: cloak, ..Self::default() };
        }
    }
    /// Is any part of the body a hologram?
    pub fn any(&self) -> bool {
        self.on > 0.
    }
    /// Is every part of it one? `calm` is for eyes that cannot take flashes.
    pub fn whole(&self, calm: bool) -> bool {
        self.on >= 1. && self.burn <= 0. && self.patches(calm) <= 0.
    }
    /// How much of the body is gone, 0..1. For its shadows.
    pub fn gone(&self) -> f32 {
        self.on * (1. - self.back) * (1. - self.burn)
    }
    /// How much of the body shows as solid pieces, 0..1.
    pub fn patches(&self, calm: bool) -> f32 {
        if calm {
            // Without any flicker: pieces come one after the other and stay.
            let early = if self.on > 0. && self.burn <= 0. { 0.32 * smooth(1. - self.left / STUTTER) } else { 0. };
            return early + (1. - early) * self.back;
        }
        self.back.max(self.stutter().map_or(0., |i| STUTTERS[i].2))
    }
    /// Which of the stutters is going on.
    pub fn stutter(&self) -> Option<usize> {
        let now = |&(from, long, _): &(f32, f32, f32)| self.left <= from && self.left > from - long;
        if self.on < 1. || self.burn > 0. { None } else { STUTTERS.iter().position(now) }
    }
    /// How far the fire of an attack has come. Most goes at once, a few scraps hold on
    /// until the rules let everybody see the player again.
    pub fn front(&self) -> f32 {
        1. - (1. - self.burn).powi(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    /// A veil that lasts `seconds`, cut down to `cut` seconds after `when`.
    fn play(seconds: f32, when: f32, cut: f32) -> Vec<Veil> {
        let (mut v, mut cloak, mut all) = (Veil::default(), seconds, Vec::new());
        for i in 0..((seconds + 1.) / DT) as usize {
            if (i as f32 * DT - when).abs() < DT * 0.5 {
                cloak = cloak.min(cut);
            }
            v.follow(cloak, true, DT);
            all.push(v);
            cloak = (cloak - DT).max(0.);
        }
        all
    }
    fn at(all: &[Veil], t: f32) -> &Veil {
        &all[(t / DT) as usize]
    }

    #[test]
    fn the_veil_comes_stutters_and_goes() {
        let all = play(5., 99., 0.);
        assert!(at(&all, 0.1).gone() < 0.5 && at(&all, 0.4).whole(false));
        assert!(all[60..400].iter().all(|v| v.whole(false) && v.whole(true)));
        // Three stutters or more, each of them short.
        let solid: Vec<bool> = all[..597].iter().map(|v| v.on >= 1. && v.patches(false) > 0.).collect();
        let starts = solid.windows(2).filter(|w| !w[0] && w[1]).count();
        assert!(starts == STUTTERS.len(), "{starts}");
        assert!(solid.iter().filter(|s| **s).count() < 45);
        assert!(all.iter().any(|v| v.back > 0.) && !all.last().unwrap().any());
    }

    /// Without flashes everything goes in one direction only.
    #[test]
    fn the_calm_veil_never_flickers() {
        let all = play(5., 99., 0.);
        let last = all.iter().rposition(|v| v.any()).unwrap();
        for w in all[60..=last].windows(2) {
            assert!(w[1].patches(true) >= w[0].patches(true) && w[1].patches(true) - w[0].patches(true) < 0.05);
        }
    }

    #[test]
    fn attacks_burn_it_away_in_time() {
        for cut in [0.6, 1.5] {
            let all = play(5., 2., cut);
            assert!(at(&all, 1.9).burn == 0. && at(&all, 2.05).burn > 0. && at(&all, 2.05).right);
            assert!(at(&all, 2. + cut * 0.5).front() > 0.8);
            assert!(!at(&all, 2. + cut + 0.05).any(), "solid when the rules say so");
        }
        // Cast again in the middle: nothing jumps back to solid.
        let (mut v, mut cloak) = (Veil::default(), 5.);
        for i in 0..240 {
            cloak = match i {
                100 => 0.6,
                130 => 5.,
                _ => cloak - DT,
            };
            let was = v.gone();
            v.follow(cloak, false, DT);
            assert!((v.gone() - was).abs() < 0.12, "{i}: {was} {}", v.gone());
        }
        assert!(v.whole(false));
    }
}

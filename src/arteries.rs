//! The blood of an assassination: where somebody is opened, which way it flies, and how
//! much of it comes with every beat of the heart.
//!
//! An ordinary cut throws its drops away from the blow. Here somebody is held, and the
//! player's eyes are a hand's breadth from the wound. So every wound has its own jets: a
//! throat sprays a fan forward and up, where it catches the light even on a dark street, and
//! then beats on in thin strings. None of them ever flies at the player's eyes.
//!
//! The drops themselves, the marks they leave and the option BLOOD belong to stains.rs.
use super::*;
use crate::assassin::{facing, Way};
use crate::ragdoll::{ANKLE, HAND, HEAD, JOINTS, SHOULDER, WAIST};
use crate::stains::Jet;

/// Where somebody bleeds.
#[derive(Clone, Copy, PartialEq)]
pub enum Wound {
    Throat,
    Chest,
    Collar,
    Right,
    Left,
}

/// When it bleeds, from where, and which way it flies, seen from the victim.
pub fn gushes(way: Way) -> &'static [(f32, Wound, V)] {
    use Wound::*;
    match way {
        Way::Hush => &[(0.35, Throat, V(0.15, 0., 1.)), (0.42, Throat, V(-0.25, 0., 1.)), (0.53, Throat, V(0.1, 0., 1.)), (0.68, Throat, V(-0.1, 0., 1.))],
        Way::Through => &[(0.335, Chest, V(0., 0., 1.)), (0.51, Chest, V(-0.2, 0., 1.)), (0.63, Chest, V(0.1, 0., 1.))],
        Way::Kneel => &[(0.415, Collar, V(-0.4, 0., 1.)), (0.53, Collar, V(-0.8, 0., 1.)), (0.635, Collar, V(-0.5, 0., 1.))],
        Way::Rim => &[(0.35, Right, V(-0.5, 0., 1.)), (0.52, Right, V(-0.4, 0., 1.)), (0.62, Right, V(-0.8, 0., 1.))],
        Way::Chin => &[(0.335, Throat, V(-1., 0., 0.1)), (0.50, Throat, V(1., 0., 0.1)), (0.60, Throat, V(-1., 0., 0.2))],
        Way::Seat => &[(0.35, Left, V(1., 0., 0.25)), (0.545, Throat, V(-0.15, 0., 1.)), (0.64, Throat, V(0.2, 0., 1.)), (0.78, Throat, V(0., 0., 1.))],
    }
}

impl Game {
    /// Somebody whose joints `j` are here and who looks `ahead` is `opened`, or bleeds once
    /// more from the same place.
    pub fn open_vein(&mut self, i: usize, j: &[V; JOINTS], ahead: V, from: Wound, way: V, opened: bool) {
        let mid = (j[SHOULDER] + j[SHOULDER + 1]) * 0.5;
        let neck = mid.mix(j[HEAD], 0.45);
        let right = facing(X * -1., ahead);
        // In the world for the drops. On the standing body for the mark on the clothes, and how
        // far that spreads: a throat soaks a whole collar, a blade behind the collarbone less.
        let (at, on, much) = match from {
            Wound::Throat => (neck + ahead * 0.08, V(0., 1.45, 0.06), 0.75),
            Wound::Chest => (mid.mix(j[WAIST], 0.55) + ahead * 0.17, V(0.03, 1.18, -0.13), 0.65),
            Wound::Collar => (neck.mix(j[SHOULDER + 1], 0.5) + Y * 0.08, V(-0.10, 1.45, -0.04), 0.6),
            Wound::Right => (neck + right * 0.12, V(-0.09, 1.47, -0.02), 0.6),
            Wound::Left => (neck - right * 0.10, V(0.09, 1.47, 0.), 0.6),
        };
        let stain = self.fresh(at).filter(|_| !opened).unwrap_or_else(|| self.wound(at));
        if opened {
            self.wounds(i, on, much);
        }
        let a = way.unit();
        let jet = |way, wide, pace, size, many, row| Jet { way, wide, pace, size, many, row };
        let jets = match (from, opened) {
            // The first beat empties itself in a fan, high enough to stand against the light.
            (Wound::Throat, true) => vec![
                jet(a * 0.9 + Y * 0.60, 0.34, (2.2, 6.5), (2., 9.), 48, 8),
                jet(a + Y * 0.15, 0.55, (2., 6.), (1.8, 7.), 26, 1),
                jet(a * 0.7 + Y * 0.2, 0.5, (0.8, 2.4), (14., 30.), 5, 1),
            ],
            // Then the heart goes on for a while, in thin strings.
            (Wound::Throat, false) => vec![
                jet(a * 0.75 + Y * 0.75, 0.12, (2.4, 4.4), (2.4, 8.), 26, 13),
                jet(a * 0.8 - Y * 0.1, 0.4, (0.6, 2.), (8., 20.), 4, 1),
            ],
            // The point of the blade comes out at the front, and some of it runs back along it.
            (Wound::Chest, _) => vec![
                jet(a + Y * 0.12, 0.30, (3., 8.), (2., 10.), 30, 5),
                jet(a * 0.9 + Y * 0.2, 0.4, (1.6, 4.), (12., 28.), 4, 1),
                jet(ahead * -0.4 + right * 0.7 - Y * 0.1, 0.5, (0.8, 2.4), (2., 9.), 14, 1),
            ],
            (Wound::Collar, _) => vec![
                jet(Y * 0.9 + a * 0.5, 0.42, (1.6, 3.8), (2., 8.), 30, 6),
                jet(a + Y * 0.45, 0.4, (2., 5.5), (2., 8.), 24, 6),
                jet(a * 0.6 + Y * 0.3, 0.6, (0.6, 1.8), (10., 24.), 4, 1),
            ],
            (Wound::Right | Wound::Left, _) => vec![
                jet(a + Y * 0.35, 0.26, (2.2, 6.), (2., 8.), 34, 8),
                jet(a * 0.7 + Y * 0.7, 0.5, (1.2, 3.), (1.8, 6.), 16, 1),
                jet(a * 0.8 + Y * 0.1, 0.5, (0.8, 2.2), (10., 26.), 4, 1),
            ],
        };
        self.gush(Some(stain), at, &jets);
    }
    /// Somebody has come to rest, and what is left in them runs out. Not any sooner: while two
    /// arms hold them upright they are as still as the dead, and the pool would look for a
    /// floor right there.
    pub fn bleed_out(&mut self, i: usize, sits: bool) {
        let Some(j) = self.limp(i).map(|l| l.joints) else { return };
        let luck = chance(self.beat.wrapping_mul(97).wrapping_add(i as u32));
        self.pool_under(i, j.mid(SHOULDER), luck, -0.6);
        if !sits {
            return;
        }
        // On a chair it runs down them first, and drips off from a hand or between the feet.
        // Often a table stands over those, so it takes the place with the most free floor.
        let size = 0.42 + 0.16 * luck;
        let places = [j.p[HAND + 1], j.mid(ANKLE), j.p[HAND]].map(|q| {
            let floor = q - Y * below(&self.w, q, 1.2);
            let edge = self.around(floor, size).unwrap_or_default();
            ((edge[0] + edge[2]) * (edge[1] + edge[3]), floor, edge)
        });
        let (room, floor, edge) = places.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        if let Some(s) = self.stains.last_mut() {
            (s.p, s.edge, s.from, s.age) = (floor, edge, None, -1.6);
            (s.marks[0].p, s.marks[0].wide) = (floor, size);
            // A sofa drinks all of it.
            s.left = if room > 0.1 { 1. } else { 0. };
        }
    }
}

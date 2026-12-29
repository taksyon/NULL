//! The sleeper hold on somebody who stands: one arm around the throat, the other hand
//! pressing the head into it.
//!
//! Like clinch.rs, which does the same for a leap from above, this asks the victim's
//! skeleton where the neck is and bends the player's arms until they are there. Only for
//! the arms in front of the camera: seen from outside the clip of the whole body does it.
use super::clinch::{put_hand, Grab};
use super::*;

/// Neck and head of whoever is being held, in the world.
#[derive(Clone, Copy)]
pub(super) struct Throat {
    neck: V,
    head: V,
}

impl Cast {
    /// Measure whoever the player holds, exactly as they will be drawn.
    pub(super) fn throat(&self, g: &Game) -> Option<Throat> {
        let i = g.poise.victim.filter(|_| g.poise.grab > 0.)?;
        let is_person = super::super::super::stage::is_person;
        if !g.guards.get(i).is_some_and(is_person) {
            return None;
        }
        let place = g.guards[..i].iter().filter(|b| is_person(b)).count();
        let a = super::super::super::stage::people(g, false).into_iter().nth(place)?;
        let role = role(a.look);
        let model = &self.models[role.model].body;
        let p = model.place(&self.library, &a.motion, &role, a.p, a.facing, None);
        let at = |bone: usize| {
            let q = model.bind[bone].at;
            let row = |r: usize| p[bone * 3 + r][0] * q.0 + p[bone * 3 + r][1] * q.1 + p[bone * 3 + r][2] * q.2 + p[bone * 3 + r][3];
            V(row(0), row(1), row(2))
        };
        Some(Throat { neck: at(Bone::NECK), head: at(Bone::HEAD) })
    }
}

/// How much the hands belong to the victim, 0..1.
pub(super) fn weight(g: &Game) -> f32 {
    smooth((g.poise.grab - 0.04) / 0.90)
}

/// Lay the hold over the arms that `bones` already has. `worlds` places the skeleton for
/// the left and the right arm.
pub(super) fn hold(g: &Game, t: &Throat, worlds: [Frame; 2], bind: &[Frame; JOINTS], bones: &mut [Frame; JOINTS]) {
    let w = weight(g);
    if w <= 0. {
        return;
    }
    let ahead = g.dir().flat().unit();
    let right = V(-ahead.2, 0., ahead.0);
    // They fight it. The arms give a little and close again.
    let c = g.poise.clock;
    let shake = ahead * ((c * 21.).sin() * 0.004) + Y * ((c * 27.).sin() * 0.003) + right * ((c * 6.3).sin() * 0.007);
    let around = Grab {
        at: t.neck + ahead * 0.12 - right * 0.02 + Y * 0.04 + shake,
        fingers: (right * -0.90 - ahead * 0.35 + Y * 0.12).unit(),
        back: (ahead * 0.85 + Y * 0.30 - right * 0.35).unit(),
    };
    // Flat on the back of the head, where the player can see it. Beside the head most of
    // the hand would be hidden behind the helmet.
    let press = Grab {
        at: t.head + Y * 0.135 - ahead * 0.20 - right * 0.06 + shake * 0.6,
        fingers: (Y * 0.70 + right * 0.60 + ahead * 0.37).unit(),
        back: (ahead * -0.95 + Y * 0.30 - right * 0.15).unit(),
    };
    // The right shoulder leans into the hold, so that the elbow is bent and the arm comes
    // into view beside the neck. Forward and down, never up: the sleeve is open where the
    // shoulder ends, and from above one would look into it.
    let lean = worlds[1].inverse().turn.rotate(right * 0.06 - Y * 0.06 + ahead * 0.14) * w;
    for i in arm_bones::<JOINTS>(RIGHT, 0) {
        bones[i].at = bones[i].at + lean;
    }
    for (arm, hand, world, out) in [(LEFT, press, worlds[0], V(0.9, -0.8, -0.1)), (RIGHT, around, worlds[1], V(-1., 0., 0.))] {
        let home = world.inverse();
        let side = if arm == LEFT { -1. } else { 1. };
        let x = hand.fingers;
        let y = (hand.back - x * x.dot(hand.back)).unit() * -1.;
        let goal = home.then(Frame { turn: Quat::from_axes([x, y, armor::cross(x, y)]), at: hand.at });
        // They get there on a small bow: around the shoulder, not through it.
        let bow = home.turn.rotate(right * (0.10 * side) + Y * 0.05) * (4. * w * (1. - w));
        let goal = Frame { at: bones[arm + 3].at.mix(goal.at, w) + bow, ..goal };
        put_hand(bones, bind, arm, goal, Y, out.unit(), w, 0.24);
    }
}

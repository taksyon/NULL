//! How much room a person takes up for a round: as tall as the posture they are in, with a
//! head that is narrower than the shoulders.
//!
//! Rounds, bolts and the claw used to be tested against one upright box of 1.76 m, whoever
//! it was and whatever they did. A round a hand's width over the lowered helmet of a guard
//! who aims counted as a hit, and so did one over somebody who kneels with the hands over the
//! head, or one past the ear. The tallest guard, on the other hand, could not be hit in the
//! upper half of the helmet.
//!
//! The picture has springs that the rules must not ask (drill.rs). So this file has numbers of
//! its own, measured on the bodies as drawn (silhouette.rs prints them and compares), and it
//! errs on the tall side: while somebody goes down the box follows late, when they come up it
//! is there at once.
use crate::motion::{Act, Look};
use crate::*;

/// The top of the helmet of an ordinary guard who stands, in metres. All heights below are his.
const STANDS: f32 = 1.775;
/// Kneeling with the hands over the head.
const COWERS: f32 = 1.02;
/// On a chair, and bent over a desk with a pen.
const SITS: f32 = 1.49;
const WRITES: f32 = 1.57;
/// Low on bent knees.
const SNEAKS: f32 = 1.49;
/// Somebody armed who is after something keeps the knees bent and the head down.
const WARY: f32 = 1.735;
/// The cheek on the stock.
const AIMS: f32 = 1.70;
/// Somebody who cowers, as two boxes: how far ahead of the heels the middle is, half the width, and
/// the height where the low one ends and the upper one begins. All in metres.
const KNEES: (f32, f32, f32) = (0.15, 0.28, 0.70);
const BACK: (f32, f32, f32) = (0.25, 0.26, 0.60);
/// Seconds until a body has arrived in a lower posture.
const DOWN: f32 = 0.47;

/// How tall somebody is against an ordinary guard.
fn scale(look: Look) -> f32 {
    match look {
        Look::Enforcer => 1.071,
        Look::Civilian(_) | Look::Worker(_) | Look::Executive(_) | Look::Voss => 1.012,
        _ => 1.,
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Thrown back by a blow: the head whips, the knees take the weight, and up again.
const STAGGERS: [(f32, f32); 8] = [(0., STANDS), (0.10, 1.75), (0.30, 1.69), (0.42, 1.60), (0.50, 1.54), (0.72, 1.56), (0.82, 1.66), (0.92, STANDS)];

fn staggers(t: f32) -> f32 {
    let next = STAGGERS.iter().position(|k| k.0 > t).unwrap_or(STAGGERS.len());
    match (STAGGERS.get(next.wrapping_sub(1)), STAGGERS.get(next)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0),
        _ => STANDS,
    }
}

/// The top of the head in one act that has been going on for `t` seconds.
fn settled(act: Act, t: f32, tense: bool, fights: bool) -> f32 {
    match act {
        Act::Cower => COWERS,
        Act::Sit | Act::Desk => SITS,
        Act::Write => WRITES,
        Act::Sneak | Act::Prowl => SNEAKS,
        Act::Stagger => staggers(t),
        // In a fight the head stays down between the shots as well. For the first moment of
        // each change the shoulders come up once.
        Act::Aim | Act::Walk | Act::Run if fights && t > 0.3 => AIMS,
        _ if tense => WARY,
        _ => STANDS,
    }
}

impl Guard {
    /// How high the top of the head or helmet is above the soles right now, in metres. Never
    /// less than what is drawn.
    pub fn crown(&self) -> f32 {
        let m = &self.motion;
        // Knees and head of somebody armed are lower from the first suspicion on, but the body
        // needs a second for that.
        let tense = self.look.armed() && matches!(self.mind, Mind::Suspicious | Mind::Investigate | Mind::Combat | Mind::Search) && self.since > 1.2;
        let fights = tense && self.mind == Mind::Combat;
        let now = settled(m.act, m.time, tense, fights);
        // What they did before is not over yet: as tall as that at first.
        let before = settled(m.last, 9., tense, false);
        let high = if before > now { before + (now - before) * smooth((m.time - 0.05) / (DOWN - 0.05)) } else { now };
        high * scale(self.look)
    }
}

impl Game {
    /// The room somebody takes up for whatever flies: trunk and legs, and the head on top.
    /// Machines, the two special opponents and whoever lies on the floor are one box, twice.
    pub fn shape(&self, i: usize) -> [Block; 2] {
        let g = &self.guards[i];
        let whole = self.figure(i);
        let plain = g.machine() || matches!(g.look, Look::Hunter | Look::Protector) || self.limp(i).is_some_and(|l| l.rise < heave::MELT);
        if plain {
            return [whole; 2];
        }
        let top = g.crown();
        // Below the chin the old width stays: arms, a weapon, knees.
        let neck = (top - 0.30).max(0.5);
        let trunk = Block { p: g.b.p + Y * (neck * 0.5), h: V(HUMAN.0, neck * 0.5, HUMAN.2), kind: Kind::Body };
        if top < 1.3 {
            // Kneeling with the hands over the head: bent forward, so hardly anything is over the
            // heels. One box for knees, shins and elbows, a narrower one farther ahead for the back
            // and the head. Measured against the body as drawn (silhouette.rs): one box around the
            // heels let 10 % of the rounds on the body through and called 79 % air a hit, these two
            // 3 % and 55 %.
            let ahead = g.face.flat().unit();
            let low = Block { p: g.b.p + ahead * KNEES.0 + Y * (KNEES.2 * 0.5), h: V(KNEES.1, KNEES.2 * 0.5, KNEES.1), kind: Kind::Body };
            let back = Block { p: g.b.p + ahead * BACK.0 + Y * ((top + BACK.2) * 0.5), h: V(BACK.1, (top - BACK.2) * 0.5, BACK.1), kind: Kind::Body };
            return [low, back];
        }
        let m = &g.motion;
        if m.act == Act::Stagger || m.last == Act::Stagger && m.time < DOWN {
            // A head that is thrown about can be anywhere over the shoulders.
            return [Block { p: g.b.p + Y * (top * 0.5), h: V(HUMAN.0, top * 0.5, HUMAN.2), kind: Kind::Body }; 2];
        }
        // The head is ahead of the heels, more so over a weapon, and then a shoulder is up beside it.
        let (lean, wide) = if top < STANDS * scale(g.look) - 0.02 { (0.08, 0.25) } else { (0.03, 0.21) };
        let middle = g.b.p + g.face.flat().unit() * lean + Y * (top - 0.19);
        [trunk, Block { p: middle, h: V(wide, 0.19, wide), kind: Kind::Body }]
    }
    /// How far it is from `e` along `d` to somebody, or 999 for a miss.
    pub fn struck(&self, i: usize, e: V, d: V) -> f32 {
        let [trunk, head] = self.shape(i);
        trunk.ray(e, d).min(head.ray(e, d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// A round along the line of sight of somebody 8 m away, at this height over the floor.
    fn round(g: &Game, high: f32) -> bool {
        let p = g.guards[1].b.p;
        g.struck(1, p + V(0., high, 8.), V(0., 0., -1.)) < 99.
    }

    #[test]
    fn a_round_over_the_lowered_helmet_of_a_guard_who_aims_misses() {
        let mut g = arena();
        g.guards[1].face = Z;
        assert!(round(&g, 1.74) && !round(&g, 1.80), "upright he is as tall as he is drawn");
        g.b.p = V(0., 0., 7.);
        // He comes closer between his shots. Wait for a moment in which he stands and aims.
        for i in 0..900 {
            g.hp = 100.;
            run(&mut g, 1. / 120.);
            if i > 300 && g.guards[1].motion.act == Act::Aim && g.guards[1].motion.time > 0.5 {
                break;
            }
        }
        let who = &g.guards[1];
        assert!(who.mind == Mind::Combat && who.motion.act == Act::Aim, "{:?} {:?}", who.mind, who.motion.act);
        // The old box ended at 1.76 m, the helmet is at 1.67 m now.
        assert!(!round(&g, 1.74), "the shape is {} m tall", who.crown());
        assert!(round(&g, 1.66) && round(&g, 1.2) && round(&g, 0.1));
    }

    #[test]
    fn whoever_kneels_with_the_hands_over_the_head_is_hit_low_and_missed_above() {
        let mut g = arena();
        (g.guards[1].look, g.guards[1].role) = (Look::Civilian(0), Role::Civilian);
        g.b.p = V(0., 0., -30.);
        for i in 0..120 {
            g.guards[1].mind = Mind::Cower;
            run(&mut g, 1. / 120.);
            // On the way down the shape is never lower than a kneeling body.
            assert!(g.guards[1].crown() > 1., "step {i}");
        }
        assert!(round(&g, 0.9) && !round(&g, 1.15), "{}", g.guards[1].crown());
    }

    #[test]
    fn the_tallest_guard_can_be_hit_in_the_helmet() {
        let mut g = arena();
        g.guards[1].look = Look::Enforcer;
        assert!(round(&g, 1.86) && !round(&g, 1.95));
    }

    #[test]
    fn machines_and_whoever_lies_on_the_floor_keep_their_box() {
        let mut g = arena();
        g.guards[1].role = Role::Drone;
        assert_eq!(g.shape(1)[0].h, g.figure(1).h);
        assert_eq!(g.shape(1)[1].p, g.figure(1).p);
    }
}

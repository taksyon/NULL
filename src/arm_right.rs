//! The right arm in front of the camera: the blade, bottles and cans.
//!
//! The clips come from tools/arm_right.py. This file only decides which of them are to be
//! seen right now and how much of each, from the least to the most urgent. The left arm
//! has its own file.
use super::*;
use crate::cuts::Stroke;
use crate::render::streak::{moments, only_fast, Row, LOW, TIP};

/// Order of the clips in null_right.nac.
#[derive(Clone, Copy)]
pub(super) enum Play {
    Rest,
    /// Small signs of life at rest: the fingers let go and close again one after the
    /// other, or the wrist rolls once.
    Ripple,
    Roll,
    Creep,
    Ready,
    Low,
    /// Sprinting: the arm pumps, one time around for two steps, and the blade lies back along
    /// the forearm (`Poise.grip`, `turned`).
    Dash,
    /// Sliding with the blade held as always: it lies across, low, and the floor shakes it a
    /// little.
    Slide,
    Down,
    Back,
    Sweep,
    Up,
    Over,
    Cross,
    Thrust,
    Guard,
    Choke,
    /// Only the fingers of these count.
    Bottle,
    Can,
    /// One finger after the other, for pictures.
    Wave,
    /// Only the fingers of these count, too: the fist around the blade held the other way
    /// round, and the hand that lets the handle turn in it.
    Turned,
    Loose,
    /// Sliding with the blade along the forearm, as it was carried at the sprint before.
    Skid,
}
pub(super) const NAMES: [&str; 23] = [
    "rest", "ripple", "roll", "creep", "ready", "low", "dash", "slide", "cut_a", "cut_b", "cut_c", "cut_d", "cut_e", "cut_f",
    "thrust", "guard", "choke", "bottle", "can", "wave", "turned", "loose", "skid",
];

/// Whether the hand does something small out of boredom at this moment: which clip, and how
/// many seconds into it. Once in every [`TURN`] seconds, never at the same point of it, so
/// that 8 to 20 seconds lie in between.
fn idle(clock: f32) -> Option<(Play, f32)> {
    let turn = (clock / TURN).floor();
    // Two numbers without any pattern, 0..1.
    let chance = |k: f32| ((turn * 12.9898 + k).sin() * 43758.547).rem_euclid(1.);
    let t = clock - turn * TURN - 2. - chance(0.) * 6.;
    let (play, length) = if chance(4.7) < 0.7 { (Play::Ripple, 1.4) } else { (Play::Roll, 1.8) };
    (t > 0. && t < length).then_some((play, t))
}
const TURN: f32 = 14.;
/// The part of the round of the pump (`PUMP` in tools/arm_right.py) that the arm holds in the air.
const LEAP: f32 = 0.06;
/// And the part where the fist is lowest and farthest back: where the arm of somebody who stands holds it.
const HELD: f32 = 0.59;

fn stroke(s: Stroke) -> Play {
    match s {
        Stroke::Down => Play::Down,
        Stroke::Back => Play::Back,
        Stroke::Over => Play::Over,
        Stroke::Up => Play::Up,
        Stroke::Thrust => Play::Thrust,
        Stroke::Sweep => Play::Sweep,
        Stroke::Cross => Play::Cross,
    }
}

impl Arms {
    fn right(&self, p: Play) -> &ClipOf<JOINTS> {
        &self.right.clips[p as usize]
    }
    /// The whole pose, of which only the right arm counts. `ago` is how many seconds in the
    /// past to look at a cut, for the smear behind the edge.
    pub(super) fn right_arm(&self, g: &Game, d: &Deeds, ago: f32) -> ArmPose {
        let p = &g.poise;
        let mut pose = self.right(Play::Rest).seconds(p.clock);
        if let Some((play, t)) = idle(p.clock) {
            pose.lay(&self.right(play).seconds(t), RIGHT, 1.);
        }
        // Low when sneaking, the point up front while there is a fight.
        pose.lay(&self.right(Play::Ready).at(0.), RIGHT, smooth(p.armed));
        pose.lay(&self.right(Play::Creep).at(0.), RIGHT, d.sneak * (1. - 0.6 * p.armed));
        // The arm is in the run as long as the blade lies along it (`carried`), whatever the
        // feet do: off the ground, and when a sprint ends, where the steps are slower before
        // the blade turns back. In the pose of a walk the fist and the forearm would cover it.
        let dash = carried(p.grip);
        pose.lay(&self.right(Play::Dash).cycle(g.motion.cycle), RIGHT, dash);
        // Off the ground nothing pumps: the arm is held where the pump has the fist highest and
        // farthest ahead, as a runner carries it through a leap. `footing` takes a fifth of a
        // second either way, so the arm eases into it at take-off and out of it at the landing.
        pose.lay(&self.right(Play::Dash).cycle(LEAP), RIGHT, dash * smooth(1. - p.footing));
        // Nor when the body stands although the blade still lies along the arm, stopped dead by
        // a wall: the steps end wherever they are, and the arm would wait for the flip frozen
        // in the middle of a pump. It sinks to where the pump has the fist lowest and farthest
        // back (`HELD`), which is closest to where it rests afterwards.
        pose.lay(&self.right(Play::Dash).cycle(HELD), RIGHT, dash * stood(g.motion.speed) * p.footing);
        // Its fingers are around a handle that lies the other way. Whether it does is not a
        // matter of how much of the run shows.
        let fist = if p.grip > OVER { Play::Turned } else { Play::Rest };
        pose.lay_fingers(&self.right(fist).at(0.), RIGHT, dash);
        // A slide leaves the blade the way it finds it: out of a sprint along the arm.
        let along = carried(p.grip);
        pose.lay(&self.right(Play::Slide).seconds(p.lain), RIGHT, d.slide * (1. - along));
        // A slide that ends in a crouch leaves the blade along the arm for a moment longer. Until
        // it has turned, the forearm stays the bar it was: the pose of sneaking is made for a
        // blade held as always, and with this one the hand would sink out of the picture.
        // A fall with CROUCH held brings it there before the boots touch (`Poise.brace`).
        pose.lay(&self.right(Play::Skid).seconds(p.lain), RIGHT, d.slide.max(d.sneak).max(smooth(p.brace)) * along);
        pose.lay(&self.right(Play::Guard).at(0.), RIGHT, p.guard);
        for ((cut, moment, w), t) in p.cuts.layers(p.swing - ago).into_iter().zip([p.swing + p.cuts.age, p.swing]) {
            // A throw is over for this arm as soon as there is something in the hand again.
            if p.hand.empty() || (t - p.tossed).abs() > 0.001 {
                pose.lay(&self.right(stroke(cut.stroke)).seconds(moment), RIGHT, w);
            }
        }
        pose.lay(&self.right(Play::Low).at(0.), RIGHT, p.carry.max(d.sunk * (1. - smooth(d.cut.max(p.guard)))));
        // On the way to take something else (righthand.rs). hero.rs does the rest of the way.
        pose.lay(&self.right(Play::Low).at(0.), RIGHT, p.hand.low());
        pose.lay(&self.right(Play::Choke).at(0.), RIGHT, p.grab);
        // The flip of the blade (`turned`): whichever way the handle lies, the fingers are
        // around it, and while it turns three of them make room.
        if p.grip > OVER {
            pose.lay_fingers(&self.right(Play::Turned).at(0.), RIGHT, 1.);
        }
        // Not in a cut: there is no time for it, and the fist would be open as the edge lands.
        pose.lay_fingers(&self.right(Play::Loose).at(0.), RIGHT, parted(p.grip) * (1. - d.cut));
        if let Some(thing) = &p.hand.thing {
            // A bottle is thicker than a handle.
            let around = if thing.kind == toss::Junk::Can { Play::Can } else { Play::Bottle };
            pose.lay_fingers(&self.right(around).at(0.), RIGHT, 1.);
        }
        pose
    }
    /// How much of a trace the edge leaves `t` seconds into a cut, 0..1. While the arm winds up
    /// there is nothing to see yet.
    pub(in super::super) fn edge(t: f32) -> f32 {
        smooth((t - 0.026) / 0.010) * (1. - smooth((t - 0.092) / 0.035))
    }
    /// Where the edge was during the last moments of a cut, the present first. `place` puts
    /// the blade into the world, given the bones and how long ago. Nothing when there is no cut.
    pub(in super::super) fn streak(&self, g: &Game, place: impl Fn(&[Frame; JOINTS], f32) -> Frame) -> Vec<Row> {
        let p = &g.poise;
        if p.swing > 0.25 || !p.hand.blade || p.tossed < 0.5 || g.slays() {
            return Vec::new();
        }
        let deeds = Deeds::of(g);
        let mut rows: Vec<Row> = moments(p.swing)
            .map(|ago| {
                let blade = place(&self.body.bones(self.parents(), &self.right_arm(g, &deeds, ago)), ago);
                let point = |p: V| blade.at + blade.turn.rotate(p);
                Row { low: point(LOW), tip: point(TIP), fast: Self::edge(p.swing - ago), ago }
            })
            .collect();
        only_fast(&mut rows);
        rows
    }
    /// How much farther from the palm than the blade a bottle or a can lies, in metres.
    /// tools/arm_right.py prints these numbers.
    pub(in super::super) fn thicker(g: &Game) -> f32 {
        match &g.poise.hand.thing {
            Some(thing) if thing.kind == toss::Junk::Can => 0.0381,
            Some(_) => 0.0232,
            None => 0.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hand is bored now and then, not all the time, and both small movements turn up.
    #[test]
    fn a_resting_hand_moves_every_now_and_then() {
        let (mut gap, mut kinds, mut busy) = (0., [0; 2], false);
        for i in 0..36000 {
            let now = idle(i as f32 / 60.);
            if let (Some((play, t)), false) = (now, busy) {
                assert!(t < 0.02 && (i < 1200 || (6.0..21.).contains(&gap)), "{t} {gap}");
                kinds[matches!(play, Play::Roll) as usize] += 1;
            }
            busy = now.is_some();
            gap = if busy { 0. } else { gap + 1. / 60. };
        }
        assert!(kinds[0] > kinds[1] && kinds[1] > 4, "{kinds:?}");
    }

    /// The thumb comes round the handle and lies on the first two fingers, and the four fingers
    /// lie side by side. Whatever the arm does with the blade.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_thumb_lies_across_the_fingers_around_the_handle() {
        let (arms, _) = arms::tests::arms();
        let bind = &arms.body.bind;
        for play in [Play::Rest, Play::Roll, Play::Creep, Play::Ready, Play::Dash, Play::Slide, Play::Down, Play::Back, Play::Sweep, Play::Up, Play::Over, Play::Cross, Play::Thrust, Play::Guard, Play::Skid, Play::Turned] {
            for i in 0..8 {
                let bones = arms.body.bones(arms.parents(), &arms.right(play).seconds(i as f32 * 0.08));
                // Points along the two outer bones of a finger. Its end has no joint: it goes on
                // a little less far than the bone before it did.
                let outer = |f: usize| -> Vec<V> {
                    let j = fingers::<JOINTS>(RIGHT)[f];
                    let on = bones[j[2]].turn.rotate(bind[j[2]].turn.inverse().rotate((bind[j[2]].at - bind[j[1]].at) * 0.8));
                    let (a, b, c) = (bones[j[1]].at, bones[j[2]].at, bones[j[2]].at + on);
                    (0..=10).map(|k| k as f32 / 10.).flat_map(|t| [a + (b - a) * t, b + (c - b) * t]).collect()
                };
                let apart = |f: usize, g: usize| {
                    let other = outer(g);
                    outer(f).iter().flat_map(|a| other.iter().map(|b| (*a - *b).len())).fold(9., f32::min)
                };
                // Bones are in the middle of a finger, and each finger is 16 to 21 mm thick.
                // With the blade held the other way round the handle lies steeper across the palm
                // and lifts the index finger with it: the thumb that holds the middle finger
                // down is that much farther from the index.
                let high = if matches!(play, Play::Dash | Play::Skid | Play::Turned) { 0.0205 } else { 0.0175 };
                for (f, g, near) in [(0, 1, high), (0, 2, 0.0175), (1, 2, 0.021), (2, 3, 0.021), (3, 4, 0.021)] {
                    let gap = apart(f, g);
                    assert!((0.010..near).contains(&gap), "clip {} step {i}, fingers {f} and {g}: {gap} m", play as usize);
                }
                // Seen from the hand itself: which way the thumb points, and which way the palm looks.
                let knuckle = |f: usize| fingers::<JOINTS>(RIGHT)[f][0];
                let hand = bones[Bone::R_HAND].at;
                let along = (bones[knuckle(2)].at - hand).unit();
                let side = bones[knuckle(1)].at - bones[knuckle(2)].at;
                let side = (side - along * side.dot(along)).unit();
                let palm = crate::render::mesh::cross(side, along);
                let least = |f: usize, way: V| outer(f).iter().map(|p| (*p - hand).dot(way)).fold(9., f32::min);
                // The thumb goes all the way over the index finger and holds the middle one down.
                assert!(least(0, side) < least(1, side) - 0.004, "clip {} step {i}: the thumb ends on the index finger", play as usize);
                // The tips of the other three are back at the palm, so nothing of the handle shows
                // between them and the hand.
                for f in 2..5 {
                    let up = least(f, palm);
                    assert!((0.010..0.030).contains(&up), "clip {} step {i}: finger {f} ends {up} m above the palm", play as usize);
                }
            }
        }
    }
}

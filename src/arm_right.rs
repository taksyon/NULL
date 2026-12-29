//! The right arm in front of the camera: the blade, bottles and cans.
//!
//! The clips come from tools/arm_right.py. This file only decides which of them are to be
//! seen right now and how much of each, from the least to the most urgent. The left arm
//! has its own file.
use super::*;
use crate::cuts::Stroke;
use crate::render::streak::{Row, LOW, ROWS, STEP, TIP};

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
    /// Sprinting: the arm pumps, one time around for two steps.
    Dash,
    Down,
    Back,
    Over,
    Up,
    Thrust,
    Guard,
    Choke,
    /// Only the fingers of these count.
    Bottle,
    Can,
    /// One finger after the other, for pictures.
    Wave,
}
pub(super) const NAMES: [&str; 17] = [
    "rest", "ripple", "roll", "creep", "ready", "low", "dash", "cut_a", "cut_b", "cut_c", "cut_d", "thrust", "guard",
    "choke", "bottle", "can", "wave",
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

fn stroke(s: Stroke) -> Play {
    match s {
        Stroke::Down => Play::Down,
        Stroke::Back => Play::Back,
        Stroke::Over => Play::Over,
        Stroke::Up => Play::Up,
        Stroke::Thrust => Play::Thrust,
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
        pose.lay(&self.right(Play::Dash).cycle(g.motion.cycle), RIGHT, d.dash);
        pose.lay(&self.right(Play::Guard).at(0.), RIGHT, p.guard);
        for ((cut, moment, w), t) in p.cuts.layers(p.swing - ago).into_iter().zip([p.swing + p.cuts.age, p.swing]) {
            // A throw is over for this arm as soon as there is something in the hand again.
            if p.hand.empty() || (t - p.tossed).abs() > 0.001 {
                pose.lay(&self.right(stroke(cut.stroke)).seconds(moment), RIGHT, w);
            }
        }
        pose.lay(&self.right(Play::Low).at(0.), RIGHT, p.carry.max(d.hang * (1. - smooth(d.cut.max(p.guard)))));
        // On the way to take something else (righthand.rs). hero.rs does the rest of the way.
        pose.lay(&self.right(Play::Low).at(0.), RIGHT, p.hand.low());
        pose.lay(&self.right(Play::Choke).at(0.), RIGHT, p.grab);
        if let Some(thing) = &p.hand.thing {
            // A bottle is thicker than a handle.
            let around = if thing.kind == toss::Junk::Can { Play::Can } else { Play::Bottle };
            pose.lay_fingers(&self.right(around).at(0.), RIGHT, 1.);
        }
        pose
    }
    /// Where the edge was during the last moments of a cut, the present first. `place` puts
    /// the blade into the world, given the bones. Nothing when there is no cut.
    pub(in super::super) fn streak(&self, g: &Game, place: impl Fn(&[Frame; JOINTS]) -> Frame) -> Vec<Row> {
        let p = &g.poise;
        // While the arm winds up there is nothing to see yet.
        let edge = |t: f32| smooth((t - 0.046) / 0.018) * (1. - smooth((t - 0.17) / 0.06));
        if p.swing > 0.40 || !p.hand.blade || p.tossed < 0.5 {
            return Vec::new();
        }
        let deeds = Deeds::of(g);
        let mut rows: Vec<Row> = (0..ROWS)
            .map(|i| {
                let ago = i as f32 * STEP;
                let blade = place(&self.body.bones(self.parents(), &self.right_arm(g, &deeds, ago)));
                let point = |p: V| blade.at + blade.turn.rotate(p);
                Row { low: point(LOW), tip: point(TIP), fast: edge(p.swing - ago) }
            })
            .collect();
        // The clip has corners where one pose ends and the next begins. Nobody sees them on
        // the blade itself, but here they would lie next to each other.
        for _ in 0..3 {
            let old = rows.clone();
            for i in 1..ROWS - 1 {
                let mid = |f: fn(&Row) -> V| (f(&old[i - 1]) + f(&old[i + 1])) * 0.25 + f(&old[i]) * 0.5;
                (rows[i].low, rows[i].tip) = (mid(|r| r.low), mid(|r| r.tip));
            }
        }
        // Only what is really fast leaves a trace: nothing at 5 m/s, everything at 16.
        for i in 0..ROWS {
            let (a, b) = (rows[i.min(ROWS - 2)].tip, rows[(i + 1).min(ROWS - 1)].tip);
            rows[i].fast *= smooth(((a - b).len() / STEP - 5.) / 11.);
        }
        rows
    }
    /// How much farther from the palm than the blade a bottle or a can lies, in metres.
    /// tools/arm_right.py prints these numbers.
    pub(in super::super) fn thicker(g: &Game) -> f32 {
        match &g.poise.hand.thing {
            Some(thing) if thing.kind == toss::Junk::Can => 0.0279,
            Some(_) => 0.0131,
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
}

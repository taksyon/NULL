//! The right arm in front of the camera: the blade, bottles and cans.
//!
//! The clips come from tools/arm_right.py. This file only decides which of them are to be
//! seen right now and how much of each, from the least to the most urgent. The left arm
//! has its own file.
use super::*;

/// Order of the clips in null_right.nac.
#[derive(Clone, Copy)]
pub(super) enum Play {
    Rest,
    Creep,
    Ready,
    Low,
    Dash,
    CutA,
    CutB,
    Guard,
    Choke,
    /// Only the fingers of these count.
    Bottle,
    Can,
    /// One finger after the other, for pictures.
    Wave,
}
pub(super) const NAMES: [&str; 12] =
    ["rest", "creep", "ready", "low", "dash", "cut_a", "cut_b", "guard", "choke", "bottle", "can", "wave"];

impl Arms {
    fn right(&self, p: Play) -> &ClipOf<JOINTS> {
        &self.right.clips[p as usize]
    }
    /// The whole pose, of which only the right arm counts.
    pub(super) fn right_arm(&self, g: &Game, d: &Deeds) -> ArmPose {
        let p = &g.poise;
        let mut pose = self.right(Play::Rest).seconds(p.clock);
        // Low when sneaking, the point up front while there is a fight.
        pose.lay(&self.right(Play::Ready).at(0.), RIGHT, smooth(p.armed));
        pose.lay(&self.right(Play::Creep).at(0.), RIGHT, d.sneak * (1. - 0.6 * p.armed));
        pose.lay(&self.right(Play::Dash).at(0.), RIGHT, d.dash);
        pose.lay(&self.right(Play::Guard).at(0.), RIGHT, p.guard);
        let swing = if p.left { Play::CutB } else { Play::CutA };
        pose.lay(&self.right(swing).seconds(p.swing.min(CUT)), RIGHT, d.cut);
        pose.lay(&self.right(Play::Low).at(0.), RIGHT, d.away * (1. - smooth(d.cut.max(p.guard) * g.climber.grip)));
        pose.lay(&self.right(Play::Choke).at(0.), RIGHT, p.grab);
        if let Some(thing) = &g.held {
            // A bottle is thicker than a handle.
            let around = if thing.kind == toss::Junk::Can { Play::Can } else { Play::Bottle };
            pose.lay_fingers(&self.right(around).at(0.), RIGHT, 1.);
        }
        pose
    }
    /// How much farther from the palm than the blade a bottle or a can lies, in metres.
    /// tools/arm_right.py prints these numbers.
    pub(in super::super) fn thicker(g: &Game) -> f32 {
        match &g.held {
            Some(thing) if thing.kind == toss::Junk::Can => 0.0279,
            Some(_) => 0.0131,
            None => 0.,
        }
    }
}

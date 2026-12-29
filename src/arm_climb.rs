//! Both arms in front of the camera while climbing: ladders, pipes, bundles, ropes.
//!
//! The clips come from tools/arm_climb.py. While a hand holds on, it belongs to this
//! file. When it has something better to do, the other hand stays where it is.
use super::*;

/// Order of the clips in null_climb.nac.
#[derive(Clone, Copy)]
pub(super) enum Play {
    /// Both hands on an edge, from high above the head down to the feet.
    Reach,
    /// Only the fingers of these count.
    Rung,
    #[allow(dead_code)] // Ready to use, nobody asks for them yet.
    Pipe,
    #[allow(dead_code)]
    Ledge,
}
pub(super) const NAMES: [&str; 4] = ["reach", "rung", "pipe", "ledge"];

impl Arms {
    fn climb(&self, p: Play) -> &ClipOf<JOINTS> {
        &self.climb.clips[p as usize]
    }
    /// How much the left and the right hand hold on to something, 0..1. On a pipe both
    /// hands show in front of the wall, unless one of them has something better to do or
    /// the eyes look elsewhere.
    pub(super) fn holding(&self, g: &Game, d: &Deeds) -> [f32; 2] {
        let seen = smooth(g.climber.grip) * smooth((1.5 - g.climber.turn.abs()) / 0.6) * (1. - g.poise.grab);
        let busy = [Arms::left_busy(g, d), d.cut.max(g.poise.guard)];
        busy.map(|b| seen * (1. - smooth(b)))
    }
    /// Hand over hand up a pipe or a ladder (pipes.rs). The hands take turns: each stays
    /// where it is while the body rises past it, then reaches for the next hold. The
    /// metres climbed drive all of it, so it runs backwards on the way down and stops
    /// with the player. The body seen from outside does the same in `Hero::scale`.
    pub(super) fn climbing(&self, g: &Game) -> ArmPose {
        let clip = self.climb(Play::Reach);
        let last = (clip.frames.len() - 1) as f32;
        let frame = |h: f32| clip.at((1. - h / LEDGE).clamp(0., 1.) * last);
        // On a rope both hands stay up.
        let rides = g.climber.line.is_some();
        let hands = if rides { [LEDGE, LEDGE - 0.05] } else { [handhold(g, 0.), handhold(g, 0.5)] };
        let around = self.climb(Play::Rung).at(0.);
        let mut pose = frame(hands[1]);
        pose.lay(&frame(hands[0]), LEFT, 1.);
        for (arm, inwards) in [(LEFT, -0.15), (RIGHT, 0.15)] {
            // Closer together than on a ledge.
            pose.bend(self.parents(), arm + 1, Quat::yaw(inwards));
            pose.lay_fingers(&around, arm, 1.);
        }
        pose
    }
}

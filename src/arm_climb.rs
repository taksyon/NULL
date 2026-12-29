//! Both arms in front of the camera while climbing: ladders, pipes, chains, ropes, ledges.
//!
//! The clips come from tools/arm_climb.py and are only about fingers: closed around a
//! rung, flat on a surface, open on the way to the next hold. Where the hands are is
//! decided in holds.rs, how the arms get there in grasp.rs. When a hand has something
//! better to do, it belongs to the other two files again and the other hand holds on.
use super::*;
use crate::holds::{Grip, Shape};

/// Order of the clips in null_climb.nac. The first five are the shapes of holds.rs.
#[derive(Clone, Copy)]
pub(super) enum Play {
    Rung,
    Pipe,
    Chain,
    Edge,
    Flat,
    /// On the way to the next hold.
    Open,
}
pub(super) const NAMES: [&str; 6] = ["rung", "pipe", "chain", "edge", "flat", "open"];

impl Arms {
    fn grip_of(&self, s: Shape) -> &PoseOf<JOINTS> {
        let clip = match s {
            Shape::Rung => Play::Rung,
            Shape::Pipe => Play::Pipe,
            Shape::Chain => Play::Chain,
            Shape::Edge => Play::Edge,
            Shape::Flat => Play::Flat,
        };
        &self.climb.clips[clip as usize].frames[0]
    }
    /// How much the left and the right hand hold on to something, 0..1.
    pub(super) fn holding(grips: &[[Option<Grip>; 2]; 2]) -> [f32; 2] {
        grips.map(|hand| hand.iter().flatten().map(|g| g.w).fold(0., f32::max))
    }
    /// Close the fingers of one hand around what it holds, each in its own time.
    pub(super) fn close(&self, pose: &mut ArmPose, grips: &[Option<Grip>; 2], arm: usize) {
        let open = &self.climb.clips[Play::Open as usize].frames[0];
        for g in grips.iter().flatten() {
            let (a, b, t) = g.shape;
            let (a, b) = (self.grip_of(a), self.grip_of(b));
            for (finger, wide) in fingers::<JOINTS>(arm).iter().zip(g.open) {
                for &k in *finger {
                    let closed = a.turn[k].mix(b.turn[k], t);
                    pose.turn[k] = pose.turn[k].mix(closed.mix(open.turn[k], wide), g.w);
                }
            }
        }
    }
}

//! From the joints of a limp body (ragdoll.rs) to the bones of a drawn person.
//!
//! The joints say where hips, knees, elbows and so on are. A bone also has a way it is
//! turned around its own length, and that is what this file finds out: the trunk turns
//! as a whole, limbs swing out of it the shortest way, and knees and elbows decide which
//! side of a leg or an arm looks ahead. Only directions are used, so people of any size
//! keep their own proportions.
use super::*;
use crate::heave::Droop;
use crate::ragdoll::{cross, ANKLE, ELBOW, HAND, HEAD, HIP, KNEE, SHOULDER, TOE, WAIST};

/// The shortest turn that brings direction `a` to direction `b`.
fn arc(a: V, b: V) -> Quat {
    let (a, b) = (a.unit(), b.unit());
    let (axis, w) = (cross(a, b), 1. + a.dot(b));
    if w < 1e-4 {
        // Exactly the other way: any axis at a right angle will do.
        let side = if a.0.abs() < 0.7 { cross(a, X) } else { cross(a, Y) }.unit();
        return Quat([side.0, side.1, side.2, 0.]);
    }
    Quat([axis.0, axis.1, axis.2, w]).unit()
}
fn about(axis: V, angle: f32) -> Quat {
    let (s, c) = (angle * 0.5).sin_cos();
    Quat([axis.0 * s, axis.1 * s, axis.2 * s, c])
}
/// The frame of a part of the trunk: the left side, up, and ahead.
fn trunk(left: V, up: V) -> Quat {
    let x = left.unit();
    let y = (up - x * x.dot(up)).unit();
    Quat::from_axes([x, y, cross(x, y)])
}

/// Two bones with a hinge between them. `turn` is how the part they hang from is turned,
/// `was` and `now` are their directions in the unposed mesh and in the world, `hinge`
/// the axis they bend around in the unposed mesh, `free` how far the first one may be
/// twisted for it.
fn limb(turn: Quat, was: [V; 2], now: [V; 2], hinge: V, free: f32) -> [Quat; 2] {
    let mut upper = arc(turn.rotate(was[0]), now[0]).then(turn);
    let along = now[0].unit();
    let bend = cross(along, now[1].unit());
    // The more it is bent, the more it matters which way.
    let sure = smooth((bend.len() - 0.08) / 0.4);
    if sure > 0. {
        let have = upper.rotate(hinge);
        let have = (have - along * have.dot(along)).unit();
        let want = bend.unit();
        let angle = cross(have, want).dot(along).atan2(have.dot(want));
        upper = about(along, angle.clamp(-free, free) * sure).then(upper);
    }
    [upper, arc(upper.rotate(was[1]), now[1]).then(upper)]
}

impl Body {
    /// The pose of a limp body. `world` is the way the actor is turned and `scale` how
    /// much larger it is drawn.
    pub(super) fn hang(&self, lib: &Library, d: &Droop, world: Quat, scale: f32) -> Pose {
        let back = world.inverse();
        let q = d.p.map(|p| back.rotate(p) * (1. / scale));
        let mid = |a: usize| (q[a] + q[a + 1]) * 0.5;
        let bind = |i: usize| self.bind[i].at;
        // Hands and fingers of somebody who has been lying there for a while.
        let loose = &lib.clips[FALL];
        let mut pose = loose.frames[loose.frames.len() - 1].clone();
        pose.root = (mid(HIP) - Y * self.lift) * (1. / self.hip);

        let hips = trunk(q[HIP] - q[HIP + 1], q[WAIST] - mid(HIP));
        let chest = trunk(q[SHOULDER] - q[SHOULDER + 1], mid(SHOULDER) - q[WAIST]);
        // How each bone is turned away from where it is in the unposed mesh.
        let mut turn = [hips; BONES];
        turn[Bone::SPINE] = hips.mix(chest, 0.3);
        turn[Bone::SPINE1] = hips.mix(chest, 0.7);
        turn[Bone::CHEST] = chest;
        let neck = mid(SHOULDER) + chest.rotate(V(0., 0.075, 0.));
        let head = arc(chest.rotate(V(0., 0.163, 0.030)), q[HEAD] - neck).then(chest);
        let head = about((q[HEAD] - neck).unit(), d.twist).then(head);
        turn[Bone::NECK] = chest.mix(head, 0.5);
        turn[Bone::HEAD] = head;
        let arms = Bone::L_ARM..Bone::L_LEG;
        turn[arms].fill(chest);
        let own = self.bind.map(|f| f.turn);
        for (side, arm, leg) in [(0, Bone::L_ARM, Bone::L_LEG), (1, Bone::R_ARM, Bone::R_LEG)] {
            let was = [bind(arm + 2) - bind(arm + 1), bind(arm + 3) - bind(arm + 2)];
            let now = [q[ELBOW + side] - q[SHOULDER + side], q[HAND + side] - q[ELBOW + side]];
            let [upper, fore] = limb(chest, was, now, cross(was[0], Z).unit(), 1.3);
            turn[arm + 1] = upper;
            turn[arm + 2] = fore;
            let was = [bind(leg + 1) - bind(leg), bind(leg + 2) - bind(leg + 1)];
            let now = [q[KNEE + side] - q[HIP + side], q[ANKLE + side] - q[KNEE + side]];
            let [thigh, shin] = limb(hips, was, now, X, 0.9);
            turn[leg] = thigh;
            turn[leg + 1] = shin;
            let foot = arc(shin.rotate(bind(leg + 3) - bind(leg + 2)), q[TOE + side] - q[ANKLE + side]).then(shin);
            turn[leg + 2] = foot;
            turn[leg + 3] = foot;
        }
        pose.turn[0] = turn[0].then(own[0]);
        for i in 1..BONES {
            // Wrists and fingers keep the pose they have.
            let hand = (Bone::L_ARM + 3..Bone::R_ARM).contains(&i) || (Bone::R_HAND..Bone::L_LEG).contains(&i);
            if !hand {
                let from = lib.parents[i];
                pose.turn[i] = turn[from].then(own[from]).inverse().then(turn[i].then(own[i]));
            }
        }
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ragdoll::Joints;

    /// Whatever the joints do, the drawn bones end where the joints are.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn bones_follow_the_joints() {
        let lib = super::super::tests::library();
        super::super::tests::each(|look, role, _, body| {
            let level = [(usize::MAX, Block::new(V(0., -1., 0.), V(9., 1., 9.)))];
            for start in [Joints::standing(O, Z), Joints::slung(O, Z)] {
                let mut j = start;
                j.push(V(1., 2., 3.));
                j.spin(V(2., 1., -1.));
                for step in 0..240 {
                    if step % 20 == 0 {
                        for world in [Quat::yaw(0.), Quat::yaw(2.)] {
                            let d = Droop { p: j.p, share: 1., knee: 0., stand: 0., grip: false, awake: false, twist: 0., age: 1. };
                            let pose = body.hang(&lib, &d, world, role.scale);
                            let bones = body.bones(&lib.parents, &pose);
                            let at = |b: usize| world.rotate(bones[b].at) * role.scale;
                            // Proportions differ from person to person, so allow a hand's width.
                            for (bone, joint) in [(Bone::L_LEG + 1, KNEE), (Bone::R_LEG + 2, ANKLE + 1), (Bone::L_ARM + 2, ELBOW), (Bone::R_ARM + 1, SHOULDER + 1)] {
                                let off = (at(bone) - j.p[joint]).len();
                                assert!(off < 0.16, "{look:?} step {step} bone {bone}: {off}");
                            }
                        }
                    }
                    j.step(&level, 1. / 120.);
                }
            }
        });
    }
}

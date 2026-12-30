//! Fixed-step motion against axis-aligned solids.
//!
//! The game always advances in steps of 1/120 s, whatever the frame rate, so a
//! jump covers the same distance on every machine. From lowest to highest level:
//! `sweep` moves a box and stops it at solids, `step` adds gravity, and `stride`
//! adds walking up and down stairs.
use super::*;

data! {
    #[derive(Copy, Debug)]
    struct Body {
        /// Position of the feet (bottom centre of the box).
        p: V,
        /// Velocity in metres per second.
        v: V,
        /// Standing on something as of the last step.
        ground: bool,
    }
}
/// A body at rest with its feet at `p`.
pub fn body(p: V) -> Body {
    Body {
        p,
        v: O,
        ground: false,
    }
}
// Collision sizes, as half extents. HUMAN is 1.76 m tall.
pub const HUMAN: V = V(0.31, 0.88, 0.31);
/// Crouched, sliding and crawling through ducts.
pub const LOW: V = V(0.31, 0.53, 0.31);
/// Cargo crates.
pub const BOX: V = V(0.55, 0.55, 0.55);
pub const DRONE: V = V(0.34, 0.16, 0.34);
/// Stair risers and thresholds are climbed without a jump.
pub const CLIMB: f32 = 0.36;

/// Collision box of a body whose feet are at `p`.
pub fn bounds(p: V, h: V) -> Block {
    Block {
        p: p + Y * h.1,
        h,
        kind: Kind::Body,
    }
}
/// Solids close enough to matter for one body this step.
pub fn near(scene: &[Block], p: V, h: V, reach: f32) -> Vec<Block> {
    let zone = Block {
        h: h + V(reach, reach, reach),
        ..bounds(p, h)
    };
    scene
        .iter()
        .copied()
        .filter(|b| b.overlaps(zone))
        .collect()
}
/// Fall and move for one step. Returns the hardest impact, if any: the index of
/// the solid that was hit and the velocity lost against it.
pub fn step(b: &mut Body, h: V, w: &[Block], dt: f32) -> Option<(usize, V)> {
    b.v.1 = (b.v.1 - 22. * dt).max(-38.);
    sweep(b, h, w, dt)
}
/// Movement without gravity. X, Z and Y are resolved one after another, so
/// running into a wall at an angle slides along it instead of stopping dead.
pub fn sweep(b: &mut Body, h: V, w: &[Block], dt: f32) -> Option<(usize, V)> {
    let mut impact = None;
    let mut peak = 0.;
    b.ground = false;
    for axis in [X, Z, Y] {
        let s = b.v.dot(axis);
        if s == 0. {
            continue;
        }
        let mut next = b.p + axis * (s * dt);
        for (index, block) in w.iter().enumerate() {
            if bounds(next, h).overlaps(*block) {
                if s.abs() > peak {
                    peak = s.abs();
                    impact = Some((index, axis * s));
                }
                // Place the body flush against the face it ran into.
                let end = block.p.dot(axis) - s.signum() * (block.h + h).dot(axis) - axis.1 * h.1;
                next = next + axis * (end - next.dot(axis));
                b.v = b.v - axis * b.v.dot(axis);
                if axis == Y && s < 0. {
                    b.ground = true
                }
            }
        }
        b.p = next;
    }
    impact
}
/// Walk with automatic step-up and step-down. Returns the same impact as `step`.
pub fn stride(b: &mut Body, h: V, w: &[Block], dt: f32) -> Option<(usize, V)> {
    // Try an ordinary step first. Most of the time that is all there is to do.
    let start = *b;
    let impact = step(b, h, w, dt);
    if !start.ground || start.v.1 > 0.5 {
        return impact;
    }
    // Blocked while walking? Retry from a stair's height above the floor, then
    // drop back down. Keep that result only if it got further and landed higher.
    let wanted = start.v.flat() * dt;
    let moved = (b.p - start.p).flat();
    if wanted.len() > 1e-5 && (wanted - moved).len() > 1e-5 {
        let mut up = start;
        up.p.1 += CLIMB;
        if !w.iter().any(|s| s.overlaps(bounds(up.p, h))) {
            up.v.1 = 0.;
            sweep(&mut up, h, w, dt);
            let ahead = (up.p - start.p).flat().dot(wanted.unit());
            up.v = V(up.v.0, -(CLIMB + 0.02) / dt, up.v.2);
            let horizontal = up.v.flat();
            up.v = V(0., up.v.1, 0.);
            sweep(&mut up, h, w, dt);
            if up.ground
                && up.p.1 > start.p.1 + 0.01
                && ahead > moved.dot(wanted.unit()) + 1e-5
            {
                up.v = horizontal;
                *b = up;
                return None;
            }
        }
    }
    // Stay planted when walking down stairs instead of skipping each tread.
    if !b.ground && b.v.1 <= 0. {
        let mut down = *b;
        down.v = V(0., -CLIMB / dt, 0.);
        sweep(&mut down, h, w, dt);
        if down.ground {
            down.v = b.v.flat();
            *b = down;
        }
    }
    impact
}

/// Around the edge of a door frame. A body is a box here, and a box that touches a frame
/// with a finger's width of its shoulder stops dead, in the middle of an escape. People turn
/// that shoulder in without thinking about it. `wish` is where the player wants to go.
pub fn shoulder(b: &mut Body, h: V, wish: V, w: &[Block], dt: f32) {
    let (along, across) = if wish.0.abs() > wish.2.abs() { (X, Z) } else { (Z, X) };
    let (pace, drift) = (wish.dot(along), wish.dot(across));
    // Only for somebody who stands on the floor, was stopped, and does not already slide
    // along whatever it was.
    if !b.ground || pace.abs() < 1. || b.v.dot(along).abs() > 0.2 * pace.abs() || drift.abs() > 1.5 {
        return;
    }
    // A sill or a step behind the frame is nothing that stops anybody.
    let free = |p: V| [0.04, CLIMB].iter().any(|up| !w.iter().any(|s| s.overlaps(bounds(p + Y * *up, h))));
    let floor = |p: V| w.iter().any(|s| s.overlaps(bounds(p - Y * CLIMB, h)));
    // The first steps of a run are slow as well, with nothing in the way.
    if free(b.p + along * (0.02 * pace.signum())) {
        return;
    }
    let first = if drift < 0. { -1. } else { 1. };
    // The shorter way, and no further than a shoulder is wide.
    let way = [0.06, 0.12, 0.18, 0.24].into_iter().find_map(|far| {
        [first, -first].into_iter().find(|side| {
            let beside = b.p + across * (far * side);
            let ahead = beside + along * (0.25 * pace.signum());
            free(beside) && free(ahead) && floor(ahead)
        })
    });
    if let Some(side) = way {
        let mut aside = Body { v: across * (side * pace.abs().min(5.) * 0.5), ..*b };
        sweep(&mut aside, h, w, dt);
        b.p = aside.p;
    }
}
/// Move every crate. `scene` must end with one block per crate, in order; those
/// blocks are updated here so later crates and sight rays see the new positions.
/// Returns the impacts that were loud enough to hear, as (place, radius).
pub fn cargo_step(boxes: &mut [Body], scene: &mut [Block], dt: f32) -> Vec<(V, f32)> {
    let mut sounds = Vec::new();
    if boxes.is_empty() {
        return sounds;
    }
    let start = scene.len() - boxes.len();
    let last = scene.len() - 1;
    for i in 0..boxes.len() {
        // Exclude self without allocating a collision list per crate.
        scene.swap(start + i, last);
        let collision = step(&mut boxes[i], BOX, &scene[..last], dt);
        scene.swap(start + i, last);
        scene[start + i] = bounds(boxes[i].p, BOX);
        if let Some((index, velocity)) = collision {
            let mut speed = velocity.len();
            if index >= start && velocity.1 == 0. {
                let j = if index == start + i {
                    boxes.len() - 1
                } else {
                    index - start
                };
                let normal = velocity.unit();
                let other = boxes[j].v.dot(normal);
                speed = (speed - other).max(0.);
                // Equal masses, restitution 0.2. Preserve tangential motion.
                let impulse = speed * 0.6;
                boxes[j].v = boxes[j].v + normal * impulse;
                boxes[i].v = boxes[i].v + velocity - normal * impulse;
            }
            if speed > 3.5 {
                sounds.push((boxes[i].p + Y * BOX.1, (speed * 1.5).min(15.)));
            }
        }
        let b = &mut boxes[i];
        if b.ground {
            b.v = b.v - b.v.flat() * (dt * 6.)
        }
    }
    sounds
}
/// Where a climb would end if the player grabbed the ledge in front of them.
///
/// Only a lip touching the player's forward face counts, and there must be room
/// for the whole lift and the short step onto the deck. Thin railings and sills
/// (under 0.6 m deep) are vaulted: the same lift, then a landing on the far side.
/// Where only a crouched body fits, such as on ducts, the climb ends in a
/// crouch. The second value tells which it is.
pub fn mantle_goal(p: V, forward: V, scene: &[Block]) -> Option<(V, bool)> {
    for block in scene {
        let rise = block.p.1 + block.h.1 - p.1;
        if !(0.12..=1.9).contains(&rise) || !bounds(p + forward * 0.08, HUMAN).overlaps(*block) {
            continue;
        }
        let lift = p + Y * rise;
        let depth = 2. * block.h.dot(forward.abs());
        let reach = if depth < 0.6 { depth + 0.7 } else { 0.74 };
        // A girder with nothing behind it is not vaulted: feet on top (footing.rs).
        if let Some(goal) = footing::astride(p, forward, block, scene) {
            let room = |size: V| {
                let up = bounds(p, size + Y * (rise * 0.5));
                let way = (goal - lift).abs() * 0.5;
                let across = bounds((goal + lift) * 0.5, size + way);
                !scene.iter().any(|b| b.overlaps(up) || b.overlaps(across))
            };
            if let Some(size) = [HUMAN, LOW].into_iter().find(|s| room(*s)) {
                return Some((goal, size == LOW));
            }
            continue;
        }
        let goal = lift + forward * reach;
        let inset = goal - block.p;
        if depth >= 0.6
            && (inset.0.abs() + 0.12 > block.h.0 || inset.2.abs() + 0.12 > block.h.2)
        {
            continue;
        }
        for size in [HUMAN, LOW] {
            // Vaulting always happens with the knees up, but ends standing.
            let low = size == LOW && depth >= 0.6;
            if size == HUMAN && depth < 0.6 {
                continue;
            }
            // `up` is the space swept while rising, `across` while moving forward.
            let up = bounds(p, size + Y * (rise * 0.5));
            let across = bounds(
                (goal + lift) * 0.5,
                size + V(forward.0.abs(), 0., forward.2.abs()) * (reach * 0.5),
            );
            if !scene.iter().any(|b| b.overlaps(up) || b.overlaps(across)) {
                return Some((goal, low));
            }
        }
    }
    None
}

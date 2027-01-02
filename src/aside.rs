//! Moves the body seen from outside away from a crate or wall it slides along.
//!
//! The rules know the player as an upright box. Sliding, the body in the picture lies back
//! and leans on one arm, and that arm and shoulder reach farther to the side than the box
//! does: beside a row of crates they were inside the wood. The rules stay as they are. Only
//! the picture moves over, by as much as the deepest joint is inside, and never far.

use super::*;

/// How thick a limb is around its joint, in metres.
const THICK: f32 = 0.12;
/// The farthest the picture moves away from where the rules have the player.
const MOST: f32 = 0.36;

/// How far the body has to move sideways so that none of `joints` is inside `walls`. Both
/// are measured from the same place. Floors and anything else that is left quickest by
/// going up or down do not count: nobody is pushed off the ground they lie on.
pub(super) fn shift(walls: &[Block], joints: &[V]) -> V {
    // The deepest joint on each of the four sides decides, so a crowd of joints inside the
    // same crate does not add up.
    let (mut low, mut high) = ([0f32; 2], [0f32; 2]);
    // How deep a point is inside a solid on each axis. Nothing below zero is inside.
    let depth = |b: &Block, at: V| {
        let d = at - b.p;
        [b.h.0 + THICK - d.0.abs(), b.h.1 + THICK - d.1.abs(), b.h.2 + THICK - d.2.abs()]
    };
    for b in walls {
        for j in joints {
            let d = *j - b.p;
            let inside = depth(b, *j);
            if inside.iter().any(|i| *i <= 0.) || inside[1] <= inside[0].min(inside[2]) {
                continue;
            }
            // Out through the nearest face, unless that face is the seam between two crates
            // of a row: the way out of one would lead into the next, and the body was
            // pushed along the row and back at every seam.
            let way = |axis: usize| inside[axis * 2] * [d.0, d.2][axis].signum();
            let free = |axis: usize| {
                let to = *j + [X, Z][axis] * (way(axis) + 0.02 * way(axis).signum());
                !walls.iter().any(|o| {
                    let i = depth(o, to);
                    i.iter().all(|i| *i > 0.) && i[1] > i[0].min(i[2])
                })
            };
            let near = if inside[0] < inside[2] { 0 } else { 1 };
            let axis = if free(near) || !free(1 - near) { near } else { 1 - near };
            let out = way(axis);
            low[axis] = low[axis].min(out);
            high[axis] = high[axis].max(out);
        }
    }
    // Between two crates there is no good side. Then it stays in the middle.
    let v = V(low[0] + high[0], 0., low[1] + high[1]);
    v * (MOST / v.len().max(MOST))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_sliding_along_a_crate_is_moved_out_of_it_and_never_off_the_floor() {
        let floor = Block { p: V(0., -0.5, 0.), h: V(9., 0.5, 9.), kind: Kind::Body };
        let crate_ = Block { p: V(0.9, 0.5, 0.), h: V(0.5, 0.5, 2.), kind: Kind::Body };
        let walls = [floor, crate_];
        // Hips on the ground beside it, one shoulder 6 cm inside its face.
        let joints = [V(0., 0.1, 0.), V(0.46, 0.5, 0.3), V(-0.3, 0.3, 0.2)];
        let v = shift(&walls, &joints);
        assert!((v.0 + 0.06 + THICK).abs() < 0.001 && v.1 == 0. && v.2 == 0., "{v:?}");
        assert!(joints.iter().all(|j| (j.0 + v.0 - crate_.p.0).abs() >= crate_.h.0 + THICK - 0.001));
        // Free of everything: nothing moves.
        assert!(shift(&walls, &[V(0., 0.1, 0.), V(-0.4, 0.5, 0.)]).len() == 0.);
        // Deep inside: only so far, the rest is for the rules to prevent.
        assert!((shift(&walls, &[V(0.8, 0.5, 0.)]).len() - MOST).abs() < 0.001);
        // Two crates in a row, and a joint just inside the seam between them: out to the
        // side, not along the row into the other crate.
        let next = Block { p: V(0.9, 0.5, 4.), ..crate_ };
        let v = shift(&[floor, crate_, next], &[V(0.46, 0.5, 1.97)]);
        assert!(v.2 == 0. && (v.0 + 0.06 + THICK).abs() < 0.001, "{v:?}");
        // Squeezed from both sides by the same amount: stay.
        let other = Block { p: V(-0.9, 0.5, 0.), ..crate_ };
        assert!(shift(&[crate_, other], &[V(0.46, 0.5, 0.), V(-0.46, 0.5, 0.)]).len() < 0.001);
    }
}

//! Leaves out furniture and walls on other floors of the tower, when the floor in between
//! hides them.
//!
//! hidden.rs asks the graphics card which walls are in view, and every question costs a little.
//! For a thousand chairs, papers and cups that would be too many of them. But most of what is
//! in front of the eyes and still out of sight stands a storey higher or lower, and that much
//! can be worked out: project the thing onto the floor in between and see whether there is
//! concrete everywhere. Through the atrium, the stairs and the glass floor of the penthouse
//! one still looks.
use super::*;

/// One floor of the tower: its height, and the pieces it was cut into around its holes.
struct Plate {
    y: f32,
    pieces: Vec<[f32; 4]>,
}

fn plates() -> &'static [Plate] {
    static PLATES: std::sync::OnceLock<Vec<Plate>> = std::sync::OnceLock::new();
    PLATES.get_or_init(|| {
        FLOOR[1..]
            .iter()
            .map(|&y| {
                let floor = |b: &&Block| {
                    let edge = b.p.1 + b.h.1;
                    !b.kind.clear() && b.kind.floor() && (edge - y).abs() < 0.02 && b.h.1 < 0.35 && b.h.0.min(b.h.2) > 0.2
                };
                let pieces = level().w.iter().filter(floor).map(|b| [b.p.0 - b.h.0, b.p.0 + b.h.0, b.p.2 - b.h.2, b.p.2 + b.h.2]);
                Plate { y: y - 0.05, pieces: pieces.collect() }
            })
            .collect()
    })
}

/// Is a box around `p`, `h` to every side, out of sight because of a floor in between?
pub(super) fn hides(eye: V, p: V, h: V) -> bool {
    plates().iter().any(|plate| {
        let up = plate.y - eye.1;
        // The floor has to lie between the eye and all of the box.
        if up * (p.1 - plate.y) <= 0. || (p.1 - plate.y).abs() <= h.1 {
            return false;
        }
        // The shadow of the box on the floor, with the eye as the lamp.
        let mut area = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for i in 0..8 {
            let side = |bit: i32, h: f32| if i & bit == 0 { h } else { -h };
            let to = p + V(side(1, h.0), side(2, h.1), side(4, h.2)) - eye;
            let k = up / to.1;
            let (x, z) = (eye.0 + to.0 * k, eye.2 + to.2 * k);
            area = [area[0].min(x), area[1].max(x), area[2].min(z), area[3].max(z)];
        }
        // The pieces do not overlap. So the shadow is whole if they add up to all of it.
        let part = |q: &[f32; 4]| (area[1].min(q[1]) - area[0].max(q[0])).max(0.) * (area[3].min(q[3]) - area[2].max(q[2])).max(0.);
        let (whole, sum) = ((area[1] - area[0]) * (area[3] - area[2]), plate.pieces.iter().map(part).sum::<f32>());
        (sum - whole).abs() < 0.001 * whole
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_floor_hides_the_furniture_above_it_but_not_what_is_seen_through_the_atrium() {
        let chair = V(0.4, 0.5, 0.4);
        let boardroom = V(-13., 20.5, -52.);
        // From the network room below it, and from the penthouse above.
        assert!(hides(V(-13., 16.6, -50.), boardroom, chair));
        assert!(hides(V(-9., 26.6, -50.), boardroom, chair));
        // From the same storey.
        assert!(!hides(V(-13., 21.6, -47.), boardroom, chair));
        // Up and down the middle of the tower.
        assert!(!hides(V(0., 16.6, -52.), V(0., 21., -47.), chair));
        assert!(!hides(V(0., 26.6, -52.), V(0., 5.5, -52.), chair));
        // From the street the floors do not count, one looks in from the side.
        assert!(!hides(V(0., 1.6, -20.), V(0., 5.5, -34.6), chair));
    }
    #[test]
    fn nothing_that_a_ray_can_reach_counts_as_hidden() {
        // Many eyes and many boxes: whenever a box is called hidden, no line of sight to any
        // corner of it may slip past the floors.
        let mut tried = 0;
        for i in 0..4000 {
            let r = |j: u32| chance(i * 11 + j);
            let eye = V(r(0) * 34. - 17., 1.6 + 5. * (r(1) * 5.99).floor(), -69. + 34. * r(2));
            let p = V(r(3) * 34. - 17., 0.8 + 5. * (r(4) * 5.99).floor(), -69. + 34. * r(5));
            let mut h = V(0.2 + r(6) * 0.6, 0.2 + r(7) * 0.3, 0.2 + r(8) * 0.6);
            if i % 3 == 0 {
                // As large as a chunk of walls.
                h = V(0.5 + r(6) * 3., 0.2 + r(7) * 2., 0.5 + r(8) * 3.);
            }
            if !hides(eye, p, h) {
                continue;
            }
            tried += 1;
            for k in 0..27 {
                let side = |step: i32, h: f32| h * (k / step % 3 - 1) as f32;
                let q = p + V(side(1, h.0), side(3, h.1), side(9, h.2));
                let blocked = plates().iter().any(|plate| {
                    let k = (plate.y - eye.1) / (q.1 - eye.1);
                    let at = eye + (q - eye) * k;
                    (0. ..1.).contains(&k) && plate.pieces.iter().any(|a| at.0 >= a[0] - 0.01 && at.0 <= a[1] + 0.01 && at.2 >= a[2] - 0.01 && at.2 <= a[3] + 0.01)
                });
                assert!(blocked, "{eye:?} sees {q:?}");
            }
        }
        assert!(tried > 1000, "{tried}");
    }
}

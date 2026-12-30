//! Thin things with as few corners as the eye needs: cables, rings, wires, rods.
//!
//! A cable is nine millimetres thick, and from three metres away that is five dots on the
//! screen. It has to be round all along its way, but nobody sees whether its end has a
//! chamfer. Hundreds of them hang in a street, and each is drawn up to four times: for the
//! depth, for the picture, for the mirror of the road, for the shadow of the sun. That is why
//! the bench (carpenter.rs) takes everything thin from here.
use super::*;
use mesh::{cross, emit};
use std::f32::consts::TAU;

/// Thinner than this, a rod gets flat ends, and a cable no ends at all.
pub(super) const THIN: f32 = 0.020;

/// A tube along the points `at(0)` to `at(n)`, which lie in one plane: `across` is at right
/// angles to it. The light runs around it without a step. If it is `closed`, the last point is
/// the first one again.
pub(super) fn hose(batch: &mut Batch, n: i32, at: &dyn Fn(i32) -> V, across: V, (r, sides): (f32, usize), closed: bool) {
    let points: Vec<(V, V)> = (0..=n)
        .map(|i| {
            let (a, z) = if closed { (i - 1, i + 1) } else { ((i - 1).max(0), (i + 1).min(n)) };
            (at(i), cross((at(z) - at(a)).unit(), across).unit())
        })
        .collect();
    let turn: Vec<(f32, f32)> = (0..=sides).map(|k| (TAU * (k % sides) as f32 / sides as f32).sin_cos()).collect();
    for pair in points.windows(2) {
        for k in turn.windows(2) {
            for ((p, side), (s, c)) in [(pair[0], k[0]), (pair[0], k[1]), (pair[1], k[1]), (pair[1], k[0])] {
                let out = across * c + side * s;
                emit(batch, p + out * r, out);
            }
        }
    }
}

/// A rod or a cone between two places, with flat ends if they are thick enough to be seen.
/// `sides` is an even number.
pub(super) fn stick(batch: &mut Batch, a: V, b: V, (r, end): (f32, f32), sides: usize) {
    let long = (b - a).len().max(1e-5);
    let d = (b - a) * (1. / long);
    let u = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
    let v = cross(d, u);
    let out: Vec<V> = (0..=sides)
        .map(|k| {
            let (s, c) = (TAU * (k % sides) as f32 / sides as f32).sin_cos();
            u * c + v * s
        })
        .collect();
    let lean = d * ((r - end) / long);
    for k in out.windows(2) {
        for (n, p, w) in [(k[0], a, r), (k[1], a, r), (k[1], b, end), (k[0], b, end)] {
            emit(batch, p + n * w, (n + lean).unit());
        }
    }
    if r.max(end) < 0.004 {
        return;
    }
    for k in 0..(sides - 2) / 2 {
        for i in [2 * k + 3, 2 * k + 2, 2 * k + 1, 0] {
            emit(batch, a + out[i] * r, d * -1.);
        }
        for i in [0, 2 * k + 1, 2 * k + 2, 2 * k + 3] {
            emit(batch, b + out[i] * end, d);
        }
    }
}

/// How many sides a cable or a rod of this radius needs.
pub(super) fn sides(r: f32) -> usize {
    if r < 0.0035 {
        4
    } else if r < 0.008 {
        6
    } else if r < 0.014 {
        8
    } else {
        10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every quad looks away from the line it goes around, seen from its own four corners.
    fn looks_outwards(batch: &Batch, heart: &dyn Fn(V) -> V) {
        for i in (0..batch.count()).step_by(4) {
            let [a, b, c, d] = [0, 1, 2, 3].map(|k| batch.place(i + k));
            let face = cross(c - a, d - b);
            let mid = (a + b + c + d) * 0.25;
            assert!(face.dot(mid - heart(mid)) > 0., "a piece at {mid:?} is inside out");
        }
    }

    #[test]
    fn rods_and_cables_show_their_outside() {
        let (a, b) = (V(1., 2., 3.), V(1.4, 2.2, 2.7));
        let mut rod = Batch::default();
        stick(&mut rod, a, b, (0.01, 0.006), 8);
        looks_outwards(&rod, &|p| a.mix(b, ((p - a).dot(b - a) / (b - a).dot(b - a)).clamp(0.05, 0.95)));
        let mut ring = Batch::default();
        let at = |k: i32| {
            let (s, c) = (k as f32 * TAU / 12.).sin_cos();
            V(c, s, 0.) * 0.3
        };
        hose(&mut ring, 12, &at, Z, (0.02, 6), true);
        looks_outwards(&ring, &|p| V(p.0, p.1, 0.).unit() * 0.3);
        assert_eq!(ring.count(), 12 * 6 * 4);
    }
}

//! Flat circles for all kinds of marks.
use super::*;

pub(super) fn ring(batch: &mut Batch, p: V, u: V, v: V, r: f32, w: f32, c: u32, count: usize) {
    let normal = V(
        u.1 * v.2 - u.2 * v.1,
        u.2 * v.0 - u.0 * v.2,
        u.0 * v.1 - u.1 * v.0,
    );
    batch.normal(normal.0, normal.1, normal.2);
    batch.color(c, 1.);
    for i in 0..count {
        for (j, k) in [(i, r - w), (i, r), (i + 1, r), (i + 1, r - w)] {
            let a = std::f32::consts::TAU * j as f32 / count as f32;
            batch.vertex(p + (u * a.cos() + v * a.sin()) * k);
        }
    }
}

//! What nobody sweeps up: paper, flattened boxes, crushed cans, bits of cable,
//! crumbs of concrete.
//!
//! Like wiring.rs this works without a list of places. It goes to every point where
//! somebody could walk, throws dice for how untidy the place is, and lays something
//! flat on the floor. None of it is solid: it is only there to be walked over.
use super::*;
use fittings::{skin::*, storey, Builder};

/// How many things lie around one point of the path network, on average.
fn mess(p: V) -> f32 {
    if crate::homes::inside(p) {
        return 0.8;
    }
    let indoors = level().zones.iter().find(|z| z.holds(p + Y)).is_some_and(|z| z.open < 0.5);
    match storey(p.1) {
        -1 => 1.3,
        // The street, and the lobby that is swept every hour.
        0 if !indoors => 1.0,
        0 => 0.12,
        // Offices, labs, archive.
        1 => 0.35,
        2 => 0.16,
        3 => 0.3,
        _ => 0.,
    }
}

pub(super) fn run(b: &mut Builder, l: &Level) {
    for (k, node) in l.nav.nodes.iter().enumerate() {
        let seed = k as i32 * 53;
        let mess = mess(*node);
        if mess <= 0. {
            continue;
        }
        // Only what is close by can be in the way.
        let near: Vec<&Block> = l.w.iter().filter(|s| (s.p.0 - node.0).abs() < s.h.0 + 2.4 && (s.p.2 - node.2).abs() < s.h.2 + 2.4).collect();
        for i in 0..4 {
            let r = |j: i32| rand(seed + i * 17 + j);
            if r(0) * 4. > mess {
                continue;
            }
            let p = *node + V((r(1) - 0.5) * 3., 0., (r(2) - 0.5) * 3.);
            // The floor, at the middle and at four corners. On steps they differ.
            let floor = |x: f32, z: f32| {
                let from = p + V(x, 0.45, z);
                let far = near.iter().map(|s| s.ray(from, Y * -1.)).fold(9., f32::min);
                from.1 - far
            };
            let y = floor(0.003, 0.002);
            let level = [(0.3, 0.3), (-0.3, 0.3), (0.3, -0.3), (-0.3, -0.3)].iter().all(|(x, z)| (floor(*x, *z) - y).abs() < 0.004);
            let p = V(p.0, y, p.2);
            // Not on the shaft of a lift, in water, or in the only way through a grate.
            let clear = near.iter().all(|s| !matches!(s.kind, Kind::Lift | Kind::Vent | Kind::Grid) || (s.p - p).flat().len() > 1.6);
            let wet = l.pools.iter().any(|(a, c)| p.0 > a.0 - 0.3 && p.0 < c.0 + 0.3 && p.2 > a.2 - 0.3 && p.2 < c.2 + 0.3 && p.1 < c.1 + 0.3);
            if !level || !clear || wet || (y - node.1).abs() > 0.4 {
                continue;
            }
            // Nice floors only see paper.
            let kinds = if mess < 0.5 { 0.39 } else { 1. };
            lay(b, p + Y * 0.005, r(3) * kinds, seed + i * 17 + 5);
        }
    }
}

/// Put one thing down. `kind` runs from 0 to 1.
fn lay(b: &mut Builder, p: V, kind: f32, seed: i32) {
    let r = |i: i32| rand(seed + i * 7);
    let (s, c) = (r(0) * std::f32::consts::TAU).sin_cos();
    let (u, v) = (V(c, 0., s), V(-s, 0., c));
    // A flat piece, `long` by `wide`, a hair above the one below it.
    let sheet = |batch: &mut Batch, mid: V, long: f32, wide: f32, tint: u32| {
        batch.color(tint, 1.);
        batch.normal(0., 1., 0.);
        // The order of the corners decides which side is up.
        batch.quad(mid - u * (long * 0.5) - v * (wide * 0.5), v * wide, u * long);
    };
    if kind < 0.40 {
        // Paper, sometimes a second sheet. Most of it has something printed on it.
        let shade = [0x8f8a7a, 0x7d7a70, 0x9a927c, 0x6f6a5e, 0x84592f, 0x5b2f3c, 0x2f5a5c][(r(1) * if r(2) > 0.6 { 7. } else { 4. }) as usize];
        b.round(p, V(0.5, 0.02, 0.5), PLASTER, |batch| {
            sheet(batch, p, 0.29, 0.21, shade);
            if r(3) > 0.35 {
                sheet(batch, p + Y * 0.001 - u * 0.10, 0.03, 0.15, 0x24221e);
                for k in 0..4 {
                    sheet(batch, p + Y * 0.001 + u * (0.01 + 0.032 * k as f32), 0.008, 0.10 + 0.06 * r(10 + k), 0x4c483f);
                }
            }
            if r(4) > 0.7 {
                let (u2, v2) = (u * 0.8 + v * 0.6, v * 0.8 - u * 0.6);
                batch.color(shade, 1.);
                batch.normal(0., 1., 0.);
                batch.quad(p + Y * 0.002 + v * 0.12 - u2 * 0.14 - v2 * 0.1, v2 * 0.21, u2 * 0.29);
            }
        });
    } else if kind < 0.55 {
        // A box somebody trod flat, and slept on.
        let tint = [0x5c4a33, 0x4e3f2d, 0x66533a][(r(1) * 3.) as usize];
        let (long, wide) = (0.55 + 0.5 * r(2), 0.38 + 0.25 * r(3));
        b.round(p, V(1., 0.02, 1.), PLASTER, |batch| {
            sheet(batch, p, long, wide, tint);
            // The fold and a strip of tape.
            sheet(batch, p + Y * 0.001 + u * (long * 0.18), 0.012, wide, 0x33291c);
            sheet(batch, p + Y * 0.0015, long * 0.9, 0.05, 0x7a6748);
        });
    } else if kind < 0.70 {
        // A can that met a boot.
        let tint = [0x7c2f2b, 0x2d5d63, 0x8a8f92, 0x7d6a2a][(r(1) * 4.) as usize];
        b.round(p + Y * 0.012, V(0.14, 0.03, 0.14), PLATE, |batch| {
            tube(batch, p + Y * 0.001, p + Y * 0.014 + u * 0.004, 0.036, 0.034, tint, 12);
            tube(batch, p + Y * 0.014 + u * 0.004, p + Y * 0.017 + u * 0.004, 0.030, 0.026, 0x8a8f92, 12);
        });
    } else if kind < 0.84 {
        // An end of cable, curled.
        let tint = [0x16181b, 0x4a1f1a, 0x1c3038][(r(1) * 3.) as usize];
        let bend = 0.5 + 1.8 * r(2);
        b.round(p, V(0.6, 0.03, 0.6), LEATHER, |batch| {
            let mut at = p + Y * 0.004;
            let mut a = r(3) * 6.;
            for _ in 0..7 {
                let next = at + V(a.cos(), 0., a.sin()) * 0.075;
                tube(batch, at, next, 0.007, 0.007, tint, 6);
                at = next;
                a += bend * 0.55;
            }
        });
    } else {
        // Crumbs of concrete, in a little family.
        b.round(p, V(0.5, 0.08, 0.5), CONCRETE, |batch| {
            for k in 0..6 {
                let q = |j: i32| rand(seed + 60 + k * 9 + j);
                let at = p + V(q(0) - 0.5, 0., q(1) - 0.5) * 0.42;
                let size = 0.012 + 0.034 * q(2) * q(3);
                let lean = V(q(4) - 0.5, 0.9, q(5) - 0.5) * (size * 1.5);
                tube(batch, at - Y * 0.004, at + lean, size, size * 0.55, 0x5a5c5c, 5);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_street_is_dirty_and_the_penthouse_is_not() {
        let l = level();
        let mut b = Builder::new(&l.w);
        run(&mut b, l);
        // Without Lethe House in the east, where nobody sweeps on any floor.
        let count = |level: i32| b.cells.iter().filter(|(k, _)| k.1 == level && k.0 < 6).map(|(_, c)| c.patches.len()).sum::<usize>();
        let counts: Vec<usize> = (-1..6).map(count).collect();
        assert!(counts[0] > 100 && counts[1] > 100, "{counts:?}");
        assert_eq!(counts[5] + counts[6], 0, "{counts:?}");
        assert!(counts.iter().sum::<usize>() < 7000, "{counts:?}");
    }
}

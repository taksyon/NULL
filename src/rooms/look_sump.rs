//! The sump below the generator hall: a basin where all the water of the tower ends up.
//!
//! What tells that this is water and not a grey floor is everything it has done: a line of lime
//! for every height it ever had, slime below that, rust running down from every bolt. And that
//! somebody fights it: two pumps, a sluice with a wheel, sandbags at the lowest edge.
use super::ironwork::*;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use level::plans::under::{SUMP, SUMP_FLOOR, SUMP_WATER};
use mesh::{cross, emit};

const FLOOR: f32 = level::UNDER;
const NUT: Tone = (0x4a3c2c, 0.9);

pub fn build(b: &mut Builder) {
    basin(b);
    kerb(b);
    pumps(b);
    sluice(b);
    sandbags(b);
    flotsam(b);
}

/// The four sides of an oblong basin that are seen from its middle: from, to, and the direction
/// they look.
fn sides([x0, x1, z0, z1]: [f32; 4]) -> [(V, V, V); 4] {
    [
        (V(x0, 0., z0), V(x1, 0., z0), Z),
        (V(x0, 0., z1), V(x1, 0., z1), Z * -1.),
        (V(x0, 0., z0), V(x0, 0., z1), X),
        (V(x1, 0., z0), V(x1, 0., z1), X * -1.),
    ]
}

fn basin(b: &mut Builder) {
    for (a, z, out) in sides(SUMP) {
        // From below: slime, the damp above the water, and three old water lines.
        band(b, (a, z), out, (SUMP_FLOOR, SUMP_WATER + 0.12), 0.07, 0.004, Paint(CONCRETE, 0x1a2016, 0.25));
        band(b, (a, z), out, (SUMP_WATER + 0.1, SUMP_WATER + 0.3), 0.12, 0.003, Paint(CONCRETE, 0x2d2f22, 0.45));
        for (h, w, tint) in [(0.31, 0.012, 0x6e6a5a), (0.4, 0.02, 0x5c5748), (0.52, 0.009, 0x67614f)] {
            band(b, (a, z), out, (SUMP_WATER + h, SUMP_WATER + h + w), 0.012, 0.005, Paint(CONCRETE, tint, 1.1));
        }
        // Rust that ran down from the edge iron.
        let long = (z - a).len();
        for i in 0..(long / 0.7) as i32 {
            let r = |j: i32| chance((a.0 * 7. + a.2 * 3.) as i32 as u32 + (i * 5 + j) as u32);
            let p = a + (z - a) * ((i as f32 + r(0)) * 0.7 / long).min(0.97);
            let wide = (z - a).unit() * (0.03 + 0.08 * r(1));
            band(b, (p, p + wide), out, (FLOOR - 0.12 - 0.42 * r(2), FLOOR - 0.05), 0.02, 0.006, Paint(CONCRETE, 0x3a2415, 0.8));
        }
    }
    // Floor boards of the steps are slippery as well.
    let [x0, _, _, z1] = SUMP;
    for i in 0..3 {
        let top = FLOOR - 0.3 * (i + 1) as f32;
        let (a, e) = (z1 - 0.34 * (i + 1) as f32, z1 - 0.34 * i as f32);
        b.slab(V(x0 + 0.005, top, a), V(x0 + 1.1, top + 0.004, e), Paint(CONCRETE, if i == 0 { 0x3c3a2f } else { 0x22271b }, if i == 0 { 0.7 } else { 0.3 }));
        cluster(b, V(x0, top - 0.02, a), V(x0 + 1.1, top + 0.01, a + 0.05), PLATE, |batch| crate_of(batch, V(x0, top - 0.05, a - 0.006), V(x0 + 1.1, top + 0.006, a + 0.05), (0x54402c, 1.)));
    }
    // A staff to read the height of the water from, black and white in hands.
    let p = V(9.7, 0., SUMP[2] + 0.012);
    let mut k = Bench::new(b, V(p.0, SUMP_FLOOR + 0.2, p.2), 0.);
    k.board(V(0., 0.6, 0.), V(0.14, 1.2, 0.02), 0.002, plain(0x7b7766, 0.9));
    k.b.fine = true;
    for i in 0..12 {
        let left = i % 2 == 0;
        k.board(V(if left { -0.035 } else { 0.035 }, 0.05 + 0.1 * i as f32, 0.0105), V(0.07, 0.05, 0.002), 0.001, plain(0x1b1a17, 0.9));
    }
    k.b.fine = false;
    // The ladder into it, with handles above the edge.
    let foot = V(SUMP[1] - 0.13, SUMP_FLOOR, -39.1);
    ladder(b, foot, FLOOR + 0.02, X * -1., 0x4d3f2c);
    let was = std::mem::replace(&mut b.fine, true);
    for s in [-0.21, 0.21] {
        pipe(b, &[V(foot.0, FLOOR - 0.05, foot.2 + s), V(foot.0, FLOOR + 0.92, foot.2 + s), V(foot.0 + 0.45, FLOOR + 0.92, foot.2 + s), V(foot.0 + 0.45, FLOOR, foot.2 + s)], 0.019, 0.14, metal(0x7a6420, 0.9));
    }
    b.fine = was;
}

/// A low kerb around the basin in yellow and black, most of which has been kicked off, and a
/// handrail on the side where people walk past.
fn kerb(b: &mut Builder) {
    for &(_, low, high) in level::plans::under::KERB {
        let size = high - low;
        let along = if size.0 > size.2 { X } else { Z };
        let long = size.dot(along);
        b.slab(low, high, Paint(CONCRETE, 0x4d4a42, 1.));
        let n = (long / 0.3).round() as i32;
        let side = V(size.0, 0., size.2) - along * long;
        cluster(b, low, high + Y * 0.005, CONCRETE, |batch| {
            for i in 0..n {
                let r = |j: i32| chance((low.0 * 17. + low.2 * 5.) as i32 as u32 + (i * 3 + j) as u32);
                if r(0) < 0.34 {
                    continue;
                }
                let a = low + along * (long * i as f32 / n as f32) + Y * (size.1 + 0.002);
                let step = along * (long / n as f32);
                let slant = along * 0.12;
                let (e, f) = (side * (0.12 * r(1)), side * (1. - 0.2 * r(2)));
                let c = if i % 2 == 0 { 0x7d671d } else { 0x1b1a16 };
                batch.color(c, 1.);
                for q in [a + e, a + step * 0.98 + e, a + step * 0.98 + f + slant, a + f + slant] {
                    emit(batch, V(q.0.min(high.0), q.1, q.2.min(high.2)), Y);
                }
            }
        });
    }
    let (_, low, high) = level::plans::under::GUARD;
    let x = (low.0 + high.0) * 0.5;
    railing(b, &[V(x, low.1, low.2), V(x, low.1, high.2)], high.1 - low.1, Paint(PLATE, 0x5c5330, 1.));
    // A chain where the steps begin.
    let was = std::mem::replace(&mut b.fine, true);
    let line: Vec<V> = (0..=10)
        .map(|i| {
            let t = i as f32 / 10.;
            V(x, FLOOR + 0.94 - 0.42 * 4. * t * (1. - t) * 0.5, high.2 + (SUMP[3] - high.2) * t)
        })
        .collect();
    for w in line.windows(2) {
        chain(b, w[0], w[1], 0.055, 0x5d574b);
    }
    let post = V(x, FLOOR, SUMP[3]);
    cluster(b, post - V(0.05, 0., 0.05), post + V(0.05, 1., 0.05), PLATE, |batch| {
        rod(batch, post, post + Y * 1., 0.02, (0x5c5330, 1.), 8);
    });
    b.fine = was;
}

/// Two pumps, what they suck in and where they send it.
fn pumps(b: &mut Builder) {
    let rust = metal(0x51402e, 0.9);
    let grey = metal(0x55513f, 0.85);
    let y = FLOOR + 3.35;
    let mut last = O;
    for (i, x) in [7.4, 9.8].into_iter().enumerate() {
        let up = pump(b, V(x, FLOOR, -44.83), 0., 1.76, [0x4c4334, 0x35464c][i]);
        // Down into the water, with a basket at the end that keeps the rags out.
        let mouth = V(x - 0.88 + 0.12, FLOOR + 0.62, -44.83);
        let deep = V(mouth.0 - 0.2, SUMP_FLOOR + 0.25, SUMP[2] + 0.42);
        pipe(b, &[mouth, V(deep.0, mouth.1, mouth.2), V(deep.0, mouth.1, deep.2), deep], 0.085, 0.17, rust);
        cluster(b, deep - V(0.2, 0.2, 0.2), deep + V(0.2, 0.1, 0.2), PLATE, |batch| {
            rod(batch, deep - Y * 0.16, deep + Y * 0.02, 0.14, (0x33291d, 1.1), 14);
        });
        // Up, through a valve, and into the main.
        pipe(b, &[up, V(up.0, y, up.2)], 0.075, 0.1, grey);
        cluster(b, V(up.0 - 0.4, up.1, up.2 - 0.2), V(up.0 + 0.4, up.1 + 1.3, up.2 + 0.6), PLATE, |batch| {
            valve(batch, V(up.0, FLOOR + 1.72, up.2), Y, Z, 0.075, (0x4c463a, 0.95), [OXIDE, YELLOW][i]);
            flange(batch, V(up.0, FLOOR + 2.5, up.2), Y, 0.075, (0x4c463a, 0.95));
        });
        last = up;
    }
    pipe(b, &[V(6.6, y, last.2), V(11.5, y, last.2), V(11.5, -0.1, last.2)], 0.11, 0.24, grey);
    cluster(b, V(6.4, y - 0.2, last.2 - 0.2), V(6.7, y + 0.2, last.2 + 0.2), PLATE, |batch| {
        rod(batch, V(6.56, y, last.2), V(6.6, y, last.2), 0.17, NUT, 18);
        bolt_circle(batch, V(6.56, y, last.2), X * -1., 0.14, 8, 0.013, NUT);
    });
    for x in [7.9, 10.6] {
        cluster(b, V(x - 0.03, y - 0.2, last.2 - 0.2), V(x + 0.03, -0.1, last.2 + 0.2), PLATE, |batch| {
            ring(batch, V(x, y, last.2), (Y, Z), 0.12, 0.008, (0x453f35, 1.), (18, 5));
            rod(batch, V(x, y + 0.12, last.2), V(x, -0.1, last.2), 0.009, (0x453f35, 1.), 6);
        });
    }
    // The box that starts them, with a cable to a float on the water.
    let mut k = Bench::new(b, V(11.8, FLOOR, -43.5), -90.);
    k.board(V(0., 1.42, 0.09), V(0.42, 0.56, 0.18), 0.012, plain(0x4b4f47, 0.75));
    k.b.fine = true;
    for (i, u) in [-0.1, 0.1].into_iter().enumerate() {
        k.drum(V(u, 1.56, 0.18), V(u, 1.56, 0.195), (0.022, 0.018), if i == 0 { Paint(GLOW, 0x56c878, 1.) } else { plain(0x3a1712, 0.4) }, 12);
        k.drum(V(u, 1.44, 0.18), V(u, 1.44, 0.2), (0.026, 0.022), plain([0x1f3a26, 0x5a1c14][i], 0.6), 14);
        k.drum(V(u, 1.3, 0.18), V(u, 1.3, 0.2), (0.03, 0.028), plain(0x171614, 0.5), 14);
        k.board(V(u, 1.3, 0.208), V(0.012, 0.05, 0.016), 0.004, plain(0x171614, 0.5));
    }
    k.board(V(0., 1.65, 0.181), V(0.26, 0.05, 0.002), 0.001, plain(0x8a8672, 0.8));
    k.b.fine = false;
    let was = std::mem::replace(&mut b.fine, true);
    pipe(b, &[V(11.72, FLOOR + 1.14, -43.42), V(11.72, FLOOR + 0.5, -43.42), V(11.5, FLOOR + 0.02, -43.3), V(11.05, FLOOR + 0.16, -43.2), V(10.6, SUMP_WATER + 0.05, -43.)], 0.008, 0.12, plain(0x15140f, 0.7));
    cluster(b, V(10.4, SUMP_WATER - 0.1, -43.1), V(10.7, SUMP_WATER + 0.1, -42.9), PLASTER, |batch| cone(batch, V(10.6, SUMP_WATER + 0.05, -43.), V(10.45, SUMP_WATER - 0.03, -42.96), (0.03, 0.07), (0x7a3a14, 3.6), 14));
    b.fine = was;
}

/// A gate in the wall of the basin that lets the water of the street in, or keeps it out.
fn sluice(b: &mut Builder) {
    let x = SUMP[1];
    let (z, mid) = (-41.4, SUMP_WATER + 0.02);
    let iron = (0x3f3527, 1.);
    // Frame and gate.
    cluster(b, V(x - 0.16, SUMP_FLOOR, z - 0.6), V(x, FLOOR, z + 0.6), PLATE, |batch| {
        for s in [-1., 1.] {
            crate_of(batch, V(x - 0.1, SUMP_FLOOR, z + s * 0.5 - 0.06), V(x, FLOOR + 0.1, z + s * 0.5 + 0.06), iron);
        }
        crate_of(batch, V(x - 0.07, mid - 0.42, z - 0.44), V(x - 0.04, mid + 0.34, z + 0.44), (0x35301f, 0.9));
        for y in [-0.24, 0.02, 0.28] {
            crate_of(batch, V(x - 0.12, mid + y - 0.025, z - 0.44), V(x - 0.07, mid + y + 0.025, z + 0.44), iron);
        }
        crate_of(batch, V(x - 0.13, FLOOR + 0.04, z - 0.58), V(x + 0.02, FLOOR + 0.14, z + 0.58), iron);
        // The screw that lifts it.
        rod(batch, V(x - 0.06, mid + 0.3, z), V(x - 0.06, FLOOR + 1.42, z), 0.022, (0x6b6350, 0.6), 10);
    });
    // The pedestal with its wheel, high enough for two people to lean on.
    let p = V(x - 0.06, FLOOR + 0.14, z);
    cluster(b, p - V(0.3, 0., 0.3), p + V(0.3, 1.2, 0.3), PLATE, |batch| {
        for (u, v) in [(-0.08, -0.12), (-0.08, 0.12), (0.12, -0.12), (0.12, 0.12)] {
            bar(batch, p + V(u, 0., v), p + V(u * 0.5, 0.78, v * 0.5), X, (0.05, 0.05), (0x4b4a2c, 1.));
        }
        rod(batch, p + Y * 0.74, p + Y * 0.94, 0.12, (0x4b4a2c, 0.95), 18);
        bolt_circle(batch, p + Y * 0.94, Y, 0.095, 6, 0.013, NUT);
        handwheel(batch, p + Y * 1.06, Y, 0.31, (OXIDE, 0.95));
    });
    // What comes through although it is shut.
    for (dz, w, long) in [(0.32, 0.05, 0.32), (0.4, 0.03, 0.42), (-0.36, 0.022, 0.26)] {
        let top = mid + 0.34;
        cluster(b, V(x - 0.14, top - long, z + dz - w), V(x - 0.05, top, z + dz + w), CONCRETE, |batch| {
            batch.color(0x5c645e, 0.05);
            let n = 8;
            let at = |i: i32, s: f32| {
                let t = i as f32 / n as f32;
                V(x - 0.045 - 0.07 * t.sqrt(), top - long * t, z + dz + s * w * (1. + 0.35 * (t * 9.).sin()))
            };
            for i in 0..n {
                for q in [at(i, -1.), at(i, 1.), at(i + 1, 1.), at(i + 1, -1.)] {
                    emit(batch, q, X * -0.94 + Y * 0.33);
                }
            }
        });
    }
}

/// Bags of sand where the water has already come over once.
fn sandbags(b: &mut Builder) {
    let (_, low, high) = level::plans::under::SANDBAGS;
    let mid = (low + high) * 0.5;
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 0.);
    let long = high.0 - low.0;
    for row in 0..3 {
        let n = [4, 4, 2][row];
        for i in 0..n {
            let r = |j: i32| k.dice(row as i32 * 20 + i * 5 + j);
            let u = -long * 0.5 + 0.3 + (long - 0.55) * (i as f32 + if row == 1 { 0.32 } else { 0. }) / 4.;
            let (turn, tint) = (10. * (r(0) - 0.5), [0x4c4232, 0x453c2e, 0x53483a, 0x3a3427][(r(1) * 3.99) as usize]);
            let mut bag = k.part(V(u.min(long * 0.5 - 0.27), 0.075 + 0.125 * row as f32, 0.02 * (r(2) - 0.5)), turn, 5. * (r(3) - 0.5));
            bag.cushion(O, V(0.54, 0.16, 0.34), Paint(CARPET, tint, 4.1));
            bag.b.fine = true;
            // Sewn shut at one end.
            bag.board(V(0.275, 0.005, 0.), V(0.05, 0.012, 0.2), 0.004, Paint(CARPET, tint, 4.2));
            bag.b.fine = false;
        }
    }
}

/// What floats: boards, a drum, a film of oil. All of it has gathered in one corner.
fn flotsam(b: &mut Builder) {
    let y = SUMP_WATER;
    for (x, z, turn, tilt, long, wide) in [(9.9, -42.9, 24., 3., 1.5, 0.14), (9.55, -43.3, -58., -4., 0.9, 0.18), (10.2, -42.2, 80., 2., 0.7, 0.1)] {
        let mut k = Bench::new(b, V(x, y, z), turn);
        let mut board = k.part(O, 0., tilt);
        board.board(O, V(long, 0.03, wide), 0.006, Paint(WOOD, 0x33291e, 0.6));
    }
    let _ = cross(X, Y);
}

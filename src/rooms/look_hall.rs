//! The generator hall as one sees it: two turbines, their pipes, the switchgear and the cabin.
//!
//! Unit 1 is a small steam turbine as they were built two hundred years ago, and as they were
//! still running in the basements of 2189: a casing in two halves that grows with the steam in
//! it, a wide hood where the steam is thin, a bearing, the generator and its exciter, all on one
//! shaft. Unit 2 is the same machine with its lid off. Nobody has had time to put it back.
use super::ironwork::*;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use level::plans::under::{self as plan, CABIN, LID, SHAFT, TRENCH, UNITS};
use mesh::{cross, emit};

const BED: f32 = level::UNDER + 0.5;
const FLOOR: f32 = level::UNDER;
/// Aluminium paint that has seen fifty years of heat and oil.
const CASING: Paint = plain(0x57534a, 0.62);
const NUT: Tone = (0x4a443a, 0.9);

pub fn build(b: &mut Builder) {
    let [one, two] = UNITS;
    bed(b, one);
    bed(b, two);
    running(b, one);
    opened(b, two);
    lid(b);
    hoist(b);
    oil_skid(b);
    instrument_desk(b);
    walls(b);
    floor(b);
    rails(b, -17.8, 4.15);
    wagon(b);
    pipework(b);
    switchgear(b);
    main_switch(b);
    catwalk(b);
    small_lamps(b);
    workbench(b);
    cabin(b);
}

/// The concrete block below a turbine, with plates to walk on and an oily edge.
fn bed(b: &mut Builder, c: V) {
    b.slab(V(c.0 - 1.8, FLOOR, c.2 - 4.), V(c.0 + 1.8, BED, c.2 + 4.), Paint(CONCRETE, 0x4b4740, 0.95));
    // Angle iron all around the upper edge.
    let iron = (0x57503f, 1.);
    for s in [-1., 1.] {
        cluster(b, V(c.0 + s * 1.8 - 0.05, BED - 0.09, c.2 - 4.), V(c.0 + s * 1.8 + 0.05, BED + 0.012, c.2 + 4.), PLATE, |batch| {
            crate_of(batch, V(c.0 + s * 1.76 - 0.05, BED, c.2 - 4.01), V(c.0 + s * 1.76 + 0.05, BED + 0.01, c.2 + 4.01), iron);
            crate_of(batch, V(c.0 + s * 1.806 - 0.006, BED - 0.09, c.2 - 4.01), V(c.0 + s * 1.806 + 0.006, BED + 0.01, c.2 + 4.01), iron);
        });
        cluster(b, V(c.0 - 1.8, BED - 0.09, c.2 + s * 4. - 0.05), V(c.0 + 1.8, BED + 0.012, c.2 + s * 4. + 0.05), PLATE, |batch| {
            crate_of(batch, V(c.0 - 1.8, BED, c.2 + s * 3.96 - 0.05), V(c.0 + 1.8, BED + 0.01, c.2 + s * 3.96 + 0.05), iron);
            crate_of(batch, V(c.0 - 1.8, BED - 0.09, c.2 + s * 4.006 - 0.006), V(c.0 + 1.8, BED + 0.01, c.2 + s * 4.006 + 0.006), iron);
        });
        // Tread plates to stand on, none of them quite in line.
        for i in 0..5 {
            let r = chance((c.0 * 7.) as i32 as u32 + i * 3 + if s > 0. { 50 } else { 0 });
            let z = c.2 - 3.88 + 1.55 * i as f32;
            let x = c.0 + s * 1.43 + 0.012 * (r - 0.5);
            b.slab(V(x - 0.27, BED + 0.001, z), V(x + 0.27, BED + 0.012 + 0.005 * r, z + 1.535), Paint(TREAD, 0x4e4a43, 0.8 + 0.3 * r));
        }
    }
    // The bed plate of the machine itself.
    b.slab(V(c.0 - 1.12, BED, c.2 - 3.95), V(c.0 + 1.12, BED + 0.06, c.2 + 3.95), Paint(PLATE, 0x3f3a32, 1.));
}

/// One half of the joint around a casing: a thick flat edge that follows its outline, with a bolt
/// every hand's width. `s` is the side, `up` whether this is the upper half.
fn joint(b: &mut Builder, c: V, outline: &[(f32, f32, f32)], up: bool, bolted: bool) {
    let (low, high) = if up { (0.004, 0.09) } else { (-0.09, -0.004) };
    let (from, to) = (outline[0].0, outline[outline.len() - 1].1);
    let wide = outline.iter().map(|o| o.2).fold(0., f32::max);
    for s in [-1., 1.] {
        let (p, q) = (V(c.0 + s * wide - 0.2, SHAFT + low, c.2 + from), V(c.0 + s * wide + 0.2, SHAFT + high, c.2 + to));
        cluster(b, p, q, PLATE, |batch| {
            for &(z0, z1, r) in outline {
                let (x0, x1) = (c.0 + s * (r - 0.1), c.0 + s * (r + 0.15));
                crate_of(batch, V(x0.min(x1), SHAFT + low, c.2 + z0), V(x0.max(x1), SHAFT + high, c.2 + z1), (0x585342, 0.8));
                if up {
                    // The packing between the two halves, black with old oil.
                    let x1 = c.0 + s * (r + 0.135);
                    crate_of(batch, V(x0.min(x1), SHAFT - 0.004, c.2 + z0), V(x0.max(x1), SHAFT + 0.004, c.2 + z1), (0x12100d, 1.2));
                }
            }
        });
        if !bolted {
            continue;
        }
        trifles(b, p, q, PLATE, |batch| {
            let (y, n) = if up { (SHAFT + high, Y) } else { (SHAFT + low, Y * -1.) };
            for &(z0, z1, r) in outline {
                let x = c.0 + s * (r + 0.09);
                bolts(batch, V(x, y, c.2 + z0 + 0.07), V(x, y, c.2 + z1 - 0.07), 0.15, n, 0.03, NUT);
            }
        });
    }
}

/// The high pressure casing: (metres along the shaft from the middle of the unit, radius).
const HIGH: [(f32, f32); 15] = [
    (-3.52, 0.), (-3.52, 0.34), (-3.42, 0.38), (-3.4, 0.55), (-3.3, 0.6), (-2.95, 0.61), (-2.89, 0.7), (-2.5, 0.71), (-2.44, 0.8), (-1.78, 0.81), (-1.7, 0.77),
    (-1.36, 0.66), (-1.3, 0.55), (-1.1, 0.5), (-0.86, 0.48),
];
const HIGH_JOINT: [(f32, f32, f32); 4] = [(-3.42, -2.92, 0.6), (-2.92, -2.47, 0.71), (-2.47, -1.72, 0.81), (-1.72, -1.1, 0.64)];
/// The hood of the low pressure part.
const HOOD: f32 = 1.3;
const HOOD_JOINT: [(f32, f32, f32); 1] = [(-0.87, 1.22, HOOD)];

fn running(b: &mut Builder, c: V) {
    let shaft = Axle::new(V(c.0, SHAFT, c.2), Z);
    shaft.shell(b, &HIGH, (0., 360.), 44, CASING);
    shaft.shadow(b, (-3.4, -1.3), 0.6, false, CASING);
    joint(b, c, &HIGH_JOINT, true, true);
    joint(b, c, &HIGH_JOINT, false, true);
    steam_chest(b, c);
    hood(b, c, &shaft);
    standard(b, c);
    bearing(b, c, &shaft, true);
    generator(b, c, &shaft);
    small_pipes(b, c);
    exhaust(b, V(c.0, 0., c.2 + 0.3), SHAFT + 1.26);
}

/// Where the steam comes in: a chest with four valves on top of the casing, one main pipe on
/// either side, and a stop valve in each at the height of a hand.
fn steam_chest(b: &mut Builder, c: V) {
    let at = V(c.0, SHAFT + 0.88, c.2 - 2.4);
    let mut k = Bench::new(b, at, 0.);
    k.board(O, V(1.02, 0.32, 0.42), 0.05, CASING);
    k.board(V(0., -0.19, 0.), V(0.62, 0.14, 0.34), 0.02, CASING);
    let low = at - V(0.56, 0.2, 0.3);
    trifles(b, low, at + V(0.56, 0.62, 0.3), PLATE, |batch| {
        for i in 0..4 {
            let p = at + V(-0.36 + 0.24 * i as f32, 0.16, 0.);
            rod(batch, p, p + Y * 0.05, 0.095, (0x56524a, 0.9), 18);
            bolt_circle(batch, p + Y * 0.05, Y, 0.075, 6, 0.012, NUT);
            rod(batch, p + Y * 0.05, p + Y * 0.12, 0.05, (0x56524a, 0.9), 14);
            // Springs that shut the valves when nobody holds them open.
            for t in 0..6 {
                ring(batch, p + Y * (0.15 + 0.03 * t as f32), (X, Z), 0.042, 0.008, (0x6b5a3a, 0.7), (12, 5));
            }
            rod(batch, p + Y * 0.12, p + Y * 0.42, 0.012, (BARE, 0.5), 8);
            rod(batch, p + Y * 0.32, p + Y * 0.345, 0.055, (0x4a463e, 0.9), 14);
            bar(batch, p + Y * 0.4 - Z * 0.05, p + Y * 0.4 + Z * 0.12, X, (0.03, 0.05), (0x4a463e, 0.9));
        }
        // The cam shaft above them and its bearings.
        rod(batch, at + V(-0.52, 0.56, 0.12), at + V(0.52, 0.56, 0.12), 0.02, (BARE, 0.5), 10);
        for x in [-0.48, 0., 0.48] {
            block(batch, at + V(x, 0.36, 0.13), [X * 0.02, Y * 0.22, Z * 0.035], (0x4a463e, 0.9));
        }
        for x in [-0.4, 0., 0.4] {
            bolts(batch, at + V(x, 0.16, 0.18), at + V(x + 0.01, 0.16, 0.18), 1., Y, 0.014, NUT);
        }
    });
    for s in [-1., 1.] {
        let x = c.0 + s * 1.36;
        let y = at.1 - 0.02;
        lagged(b, &[V(c.0 + s * 0.6, y, at.2), V(x, y, at.2), V(x, SHAFT + 0.02, at.2)], 0.15, 0.24, Paint(PLATE, 0x6f6b60, 0.75));
        lagged(b, &[V(x, SHAFT - 0.62, at.2), V(x, BED, at.2)], 0.15, 0.2, Paint(PLATE, 0x6f6b60, 0.75));
        cluster(b, V(x - 0.5, BED, at.2 - 0.5), V(x + 0.5, SHAFT + 0.4, at.2 + 0.5), PLATE, |batch| {
            valve(batch, V(x, SHAFT - 0.3, at.2), Y, X * s, 0.13, (0x4c4a42, 0.95), OXIDE);
        });
        cluster(b, V(c.0 + s * 0.62 - 0.1, y - 0.25, at.2 - 0.25), V(c.0 + s * 0.62 + 0.1, y + 0.25, at.2 + 0.25), PLATE, |batch| {
            flange(batch, V(c.0 + s * 0.62, y, at.2), X, 0.15, (0x55503f, 0.9));
        });
    }
}

/// The wide hood behind it, and the pipe that carries the steam over from the first casing.
fn hood(b: &mut Builder, c: V, shaft: &Axle) {
    shaft.shell(b, &[(-0.87, 0.), (-0.87, HOOD - 0.03), (-0.84, HOOD), (1.19, HOOD), (1.22, HOOD - 0.03), (1.22, 0.)], (0., 180.), 60, CASING);
    shaft.shadow(b, (-0.84, 1.19), HOOD, true, CASING);
    b.slab(V(c.0 - HOOD, BED, c.2 - 0.87), V(c.0 + HOOD, SHAFT, c.2 + 1.22), CASING);
    joint(b, c, &HOOD_JOINT, true, true);
    joint(b, c, &HOOD_JOINT, false, false);
    // Ribs that keep the air from crushing it.
    for z in [-0.42, 0.17, 0.76] {
        shaft.shell(b, &[(z - 0.02, HOOD - 0.01), (z - 0.02, HOOD + 0.07), (z + 0.02, HOOD + 0.07), (z + 0.02, HOOD - 0.01)], (3., 177.), 60, CASING);
        for s in [-1., 1.] {
            rib(b, V(c.0 + s * (HOOD + 0.03), BED + 0.06, c.2 + z), SHAFT - 0.09, CASING);
        }
    }
    for (z, n) in [(-0.87, -1.), (1.22, 1.)] {
        let front = c.2 + z + n * 0.03;
        cluster(b, V(c.0 - 1., BED, front - 0.05), V(c.0 + 1., SHAFT + 1.2, front + 0.05), PLATE, |batch| {
            for x in [-0.86_f32, -0.5, 0.5, 0.86] {
                let top = (HOOD * HOOD - x * x).sqrt() - 0.05;
                crate_of(batch, V(c.0 + x - 0.012, SHAFT + 0.09, front - 0.035), V(c.0 + x + 0.012, SHAFT + top, front + 0.035), (CASING.1, 0.85));
                crate_of(batch, V(c.0 + x - 0.012, BED + 0.06, front - 0.035), V(c.0 + x + 0.012, SHAFT - 0.09, front + 0.035), (CASING.1, 0.85));
            }
            // The joint runs around the corner.
            for (a, z) in [(0.004, 0.09), (-0.09, -0.004)] {
                crate_of(batch, V(c.0 - 1.4, SHAFT + a, front - 0.08), V(c.0 + 1.4, SHAFT + z, front + 0.08), (0x585342, 0.8));
            }
        });
        trifles(b, V(c.0 - 1.2, SHAFT, front - 0.05), V(c.0 + 1.2, SHAFT + 0.1, front + 0.05), PLATE, |batch| {
            for s in [-1., 1.] {
                bolts(batch, V(c.0 + s * 0.6, SHAFT + 0.09, front + n * 0.03), V(c.0 + s * 1.24, SHAFT + 0.09, front + n * 0.03), 0.15, Y, 0.028, NUT);
            }
        });
    }
    // Covers that fly off before the hood bursts, and two hatches at the foot.
    for deg in [52., 128.] {
        let out = shaft.out(deg);
        let p = shaft.at(0.46, HOOD - 0.02, deg);
        let fat = V(0.36, 0.36, 0.36);
        cluster(b, p - fat, p + fat, PLATE, |batch| {
            rod(batch, p, p + out * 0.075, 0.25, (0x544f44, 0.9), 30);
            rod(batch, p + out * 0.07, p + out * 0.095, 0.21, (0x6b2a1c, 1.), 30);
            bolt_circle(batch, p + out * 0.075, out, 0.23, 14, 0.014, NUT);
            for q in [-0.07, 0.07] {
                let q = p + out * 0.1 + Z * q;
                bar(batch, q - cross(out, Z) * 0.1, q + cross(out, Z) * 0.1, Z, (0.016, 0.03), (BARE, 0.8));
            }
        });
    }
    for s in [-1., 1.] {
        let p = V(c.0 + s * HOOD, SHAFT - 0.46, c.2 + 0.47);
        cluster(b, p - V(0.06, 0.24, 0.24), p + V(0.06, 0.24, 0.24), PLATE, |batch| {
            rod(batch, p, p + X * (s * 0.03), 0.23, (0x4e4a40, 0.95), 28);
            bolt_circle(batch, p + X * (s * 0.03), X * s, 0.2, 12, 0.014, NUT);
            bar(batch, p + V(s * 0.055, 0., -0.09), p + V(s * 0.055, 0., 0.09), Y, (0.018, 0.018), (BARE, 0.7));
        });
    }
    // Over the top.
    let (z0, z1, y) = (c.2 - 1.5, c.2 - 0.42, SHAFT + 1.66);
    lagged(b, &[V(c.0, SHAFT + 0.6, z0), V(c.0, y, z0), V(c.0, y, z1), V(c.0, SHAFT + 1.28, z1)], 0.21, 0.4, Paint(PLATE, 0x716d62, 0.7));
    cluster(b, V(c.0 - 0.4, SHAFT + 0.7, z0 - 0.4), V(c.0 + 0.4, SHAFT + 1., z0 + 0.4), PLATE, |batch| {
        flange(batch, V(c.0, SHAFT + 0.86, z0), Y, 0.2, (0x55503f, 0.9));
        rod(batch, V(c.0, SHAFT + 0.62, z0), V(c.0, SHAFT + 0.8, z0), 0.25, (CASING.1, 0.9), 28);
    });
    cluster(b, V(c.0 - 0.4, SHAFT + 1.2, z1 - 0.4), V(c.0 + 0.4, SHAFT + 1.5, z1 + 0.4), PLATE, |batch| {
        flange(batch, V(c.0, SHAFT + 1.38, z1), Y, 0.2, (0x55503f, 0.9));
    });
}

/// One upright rib on the wall of a hood.
fn rib(b: &mut Builder, p: V, top: f32, paint: Paint) {
    cluster(b, p - V(0.035, 0., 0.02), V(p.0 + 0.035, top, p.2 + 0.02), paint.0, |batch| {
        crate_of(batch, p - V(0.035, 0., 0.018), V(p.0 + 0.035, top, p.2 + 0.018), (paint.1, paint.2));
    });
}

/// The front standard: governor, oil pump, and the dial that counts the turns.
fn standard(b: &mut Builder, c: V) {
    let at = V(c.0, BED + 0.06, c.2 - 3.78);
    let mut k = Bench::new(b, at, 180.);
    k.board(V(0., 0.44, 0.), V(0.86, 0.88, 0.36), 0.03, CASING);
    k.board(V(0., 0.02, 0.), V(0.98, 0.05, 0.42), 0.01, CASING);
    k.board(V(0., 1., 0.), V(0.7, 0.26, 0.34), 0.09, CASING);
    k.b.fine = true;
    // An inspection door with two knobs.
    k.board(V(0.16, 0.42, 0.185), V(0.36, 0.42, 0.012), 0.004, plain(0x4c483a, 0.8));
    k.b.fine = false;
    trifles(b, at + V(-0.6, 0., -0.5), at + V(0.6, 1.3, 0.2), PLATE, |batch| {
        for (x, y) in [(-0.36, 0.86), (0.36, 0.86), (-0.36, 0.06), (0.36, 0.06)] {
            bolt(batch, at + V(x, y, -0.18), Z * -1., 0.018, NUT);
        }
        // The speeder gear on its side: a small wheel with a pointer.
        rod(batch, at + V(-0.42, 0.72, -0.05), at + V(-0.56, 0.72, -0.05), 0.05, (0x4c4a42, 0.9), 14);
        handwheel(batch, at + V(-0.6, 0.72, -0.05), X * -1., 0.12, (OXIDE, 0.9));
        // Oil pump at the foot with its two pipes.
        rod(batch, at + V(0.26, 0.2, -0.18), at + V(0.26, 0.2, -0.36), 0.085, (0x4c4a42, 0.9), 16);
        bolt_circle(batch, at + V(0.26, 0.2, -0.36), Z * -1., 0.06, 6, 0.01, NUT);
    });
    gauge(b, at + V(-0.17, 0.98, -0.2), Z * -1., 0.105, 0.71);
    gauge(b, at + V(0.13, 1.02, -0.2), Z * -1., 0.06, 0.5);
    for (x, h) in [(0.22, 0.2), (0.3, 0.2)] {
        let was = std::mem::replace(&mut b.fine, true);
        pipe(b, &[at + V(x, h, -0.34), at + V(x, h, -0.42), at + V(x, 0.03, -0.42), at + V(x + 0.5, 0.03, -0.42), at + V(x + 0.5 + (x - 0.22), 0.03, 0.6)], 0.016, 0.05, metal(0x6a4c30, 0.6));
        b.fine = was;
    }
}

/// The bearing between the hood and the generator, and the guard over the coupling.
fn bearing(b: &mut Builder, c: V, shaft: &Axle, guarded: bool) {
    let at = V(c.0, BED + 0.06, c.2 + 1.42);
    let mut k = Bench::new(b, at, 0.);
    k.board(V(0., 0.42, 0.), V(0.82, 0.84, 0.3), 0.02, CASING);
    cluster(b, V(c.0 - 0.45, SHAFT - 0.1, c.2 + 1.2), V(c.0 + 0.45, SHAFT + 0.45, c.2 + 1.85), PLATE, |batch| {
        // Its cap: a drum with an ear on either side.
        shaft.lathe(batch, &[(1.26, 0.1), (1.26, 0.33), (1.29, 0.36), (1.55, 0.36), (1.58, 0.33), (1.58, 0.1)], (0., 180.), 36, (CASING.1, 0.85));
        for s in [-1., 1.] {
            crate_of(batch, V(c.0 + s * 0.36 - 0.07, SHAFT, c.2 + 1.27), V(c.0 + s * 0.36 + 0.07, SHAFT + 0.07, c.2 + 1.57), (0x55503f, 0.85));
            for z in [1.34, 1.5] {
                bolt(batch, V(c.0 + s * 0.38, SHAFT + 0.07, c.2 + z), Y, 0.026, NUT);
            }
        }
        rod(batch, V(c.0, SHAFT + 0.35, c.2 + 1.42), V(c.0, SHAFT + 0.43, c.2 + 1.42), 0.04, (BRASS, 0.6), 12);
        shaft.lathe(batch, &[(1.55, 0.), (1.55, 0.12), (1.95, 0.12), (1.95, 0.)], (0., 360.), 20, (BARE, 0.4));
        if guarded {
            // Sheet metal with slots, so that one sees whether the coupling turns.
            shaft.lathe(batch, &[(1.6, 0.2), (1.6, 0.3), (1.88, 0.3), (1.88, 0.2)], (-35., 215.), 36, (YELLOW, 1.05));
            for z in [1.67, 1.74, 1.81] {
                shaft.lathe(batch, &[(z - 0.012, 0.302), (z + 0.012, 0.302)], (20., 160.), 36, (SOOT, 1.2));
            }
        } else {
            // The coupling lies open: a disc with holes where the bolts were.
            shaft.lathe(batch, &[(1.6, 0.12), (1.6, 0.27), (1.68, 0.27), (1.68, 0.12)], (0., 360.), 30, (0x6b5b44, 0.7));
            for i in 0..8 {
                disc(batch, shaft.at(1.683, 0.2, i as f32 * 45.), Z, 0.022, (SOOT, 1.2), 10);
            }
        }
    });
}

/// Radius of the drum of a generator.
const R: f32 = 0.92;
/// The drum itself, full of copper, on its two long feet.
fn stator(b: &mut Builder, c: V, shaft: &Axle, coat: Paint) {
    shaft.shell(b, &[(1.9, 0.), (1.9, 0.5), (1.93, 0.72), (2.0, 0.84), (2.08, 0.88), (2.08, R), (3.2, R), (3.2, 0.88), (3.28, 0.84), (3.35, 0.72), (3.38, 0.5), (3.38, 0.)], (0., 360.), 52, coat);
    shaft.shadow(b, (1.95, 3.33), 0.84, false, coat);
    for z in [2.34, 2.64, 2.94] {
        shaft.shell(b, &[(z - 0.03, R - 0.01), (z - 0.03, R + 0.025), (z + 0.03, R + 0.025), (z + 0.03, R - 0.01)], (0., 360.), 52, coat);
    }
    for s in [-1., 1.] {
        // It stands on two long feet.
        let x = c.0 + s * 0.86;
        b.slab(V(x - 0.2, BED + 0.06, c.2 + 2.1), V(x + 0.2, BED + 0.14, c.2 + 3.18), coat);
        cluster(b, V(x - 0.16, BED + 0.14, c.2 + 2.1), V(x + 0.16, SHAFT - 0.3, c.2 + 3.2), coat.0, |batch| {
            for i in 0..4 {
                let z = c.2 + 2.2 + 0.29 * i as f32;
                crate_of(batch, V(x - 0.14, BED + 0.14, z), V(x + 0.12, SHAFT - 0.3, z + 0.022), (coat.1, coat.2));
            }
        });
        trifles(b, V(x - 0.2, BED, c.2 + 2.1), V(x + 0.2, BED + 0.2, c.2 + 3.2), PLATE, |batch| {
            bolts(batch, V(x + s * 0.12, BED + 0.14, c.2 + 2.32), V(x + s * 0.12, BED + 0.14, c.2 + 3.06), 0.3, Y, 0.028, NUT);
        });
        // Bolts and air slots of the end shields.
        let (z, n) = if s < 0. { (1.925, -1.) } else { (3.355, 1.) };
        let fat = V(0.9, 0.9, 0.1);
        let p = V(c.0, SHAFT, c.2 + z);
        trifles(b, p - fat, p + fat, PLATE, |batch| {
            bolt_circle(batch, p, Z * n, 0.77, 20, 0.018, NUT);
            for i in 0..10 {
                let deg = 36. * i as f32 + 9.;
                let (out, along) = (shaft.out(deg), shaft.out(deg + 90.));
                let q = p + out * 0.34 + Z * (n * 0.028);
                block(batch, q, [along * 0.022, out * 0.1, Z * 0.004], (SOOT, 1.3));
            }
        });
    }
}
/// The generator: painted green, and warm to the touch.
fn generator(b: &mut Builder, c: V, shaft: &Axle) {
    let coat = plain(GREEN, 0.75);
    stator(b, c, shaft, coat);
    // The cooler on top, with slats, and the box where the current leaves.
    let mut k = Bench::new(b, V(c.0, SHAFT + R - 0.1, c.2 + 2.64), 90.);
    k.board(V(0., 0.17, 0.), V(0.86, 0.34, 1.02), 0.02, coat);
    k.board(V(0., 0.345, 0.), V(0.92, 0.03, 1.08), 0.008, coat);
    k.b.fine = true;
    for i in 0..6 {
        for s in [-1., 1.] {
            let mut slat = k.part(V(0., 0.1 + 0.035 * i as f32, s * 0.512), 0., s * 30.);
            slat.board(O, V(0.72, 0.004, 0.03), 0.001, Paint(PLATE, 0x2c352d, 1.));
        }
    }
    k.b.fine = false;
    let mut k = Bench::new(b, V(c.0 + 1.0, SHAFT - 0.1, c.2 + 2.64), 90.);
    k.board(O, V(0.62, 0.46, 0.22), 0.015, coat);
    k.b.fine = true;
    k.board(V(0., 0., 0.115), V(0.54, 0.38, 0.012), 0.004, plain(0x3f483e, 0.8));
    for (u, h) in [(-0.24, 0.16), (0.24, 0.16), (-0.24, -0.16), (0.24, -0.16)] {
        k.drum(V(u, h, 0.12), V(u, h, 0.132), (0.013, 0.011), metal(BARE, 0.7), 6);
    }
    k.b.fine = false;
    for i in 0..3 {
        let z = c.2 + 2.46 + 0.18 * i as f32;
        pipe(b, &[V(c.0 + 1.0, SHAFT - 0.3, z), V(c.0 + 1.0, BED + 0.05, z)], 0.036, 0.1, plain(0x1b1a19, 0.6));
    }
    // Exciter, with the slip rings under a hood of sheet metal.
    cluster(b, V(c.0 - 0.45, SHAFT - 0.45, c.2 + 3.4), V(c.0 + 0.45, SHAFT + 0.45, c.2 + 4.), PLATE, |batch| {
        shaft.lathe(batch, &[(3.38, 0.2), (3.46, 0.2), (3.46, 0.34), (3.49, 0.37), (3.88, 0.37), (3.93, 0.32), (3.95, 0.2), (3.95, 0.)], (0., 360.), 34, (0x3a3f3c, 0.9));
        for i in 0..5 {
            shaft.lathe(batch, &[(3.55 + 0.06 * i as f32, 0.372), (3.575 + 0.06 * i as f32, 0.372)], (28., 152.), 34, (0x14120f, 1.2));
        }
        crate_of(batch, V(c.0 - 0.3, BED + 0.06, c.2 + 3.5), V(c.0 + 0.3, SHAFT - 0.26, c.2 + 3.9), (0x3a3f3c, 1.));
        bolt_circle(batch, V(c.0, SHAFT, c.2 + 3.945), Z, 0.26, 8, 0.012, NUT);
    });
    shaft.shadow(b, (3.5, 3.9), 0.36, false, coat);
}

/// Oil, drains, measuring lines: what is thinner than an arm and runs along everything.
fn small_pipes(b: &mut Builder, c: V) {
    let was = std::mem::replace(&mut b.fine, true);
    let at = |x: f32, y: f32, z: f32| V(c.0 + x, y, c.2 + z);
    let copper = metal(0x6d4a2c, 0.55);
    let steel = metal(0x5a554b, 0.7);
    for (x, y, r, paint) in [(1.06, BED + 0.1, 0.022, steel), (1.12, BED + 0.1, 0.016, copper), (-1.06, BED + 0.1, 0.028, steel), (-1.13, BED + 0.1, 0.016, copper)] {
        pipe(b, &[at(x, y, -3.6), at(x, y, 3.3)], r, 0.05, paint);
    }
    // Feeds of the bearing.
    pipe(b, &[at(1.06, BED + 0.1, 1.5), at(0.62, BED + 0.1, 1.5), at(0.62, SHAFT + 0.2, 1.5), at(0.36, SHAFT + 0.2, 1.5)], 0.016, 0.06, copper);
    pipe(b, &[at(-1.06, BED + 0.1, 1.36), at(-0.6, BED + 0.1, 1.36), at(-0.6, SHAFT - 0.3, 1.36), at(-0.4, SHAFT - 0.3, 1.36)], 0.022, 0.06, steel);
    // Drains below the casing, and thermometers that nobody reads.
    for (x, z) in [(0.55_f32, -2.95), (0.66, -2.2), (0.6, -1.6), (-0.6, -2.0), (-0.55, -3.1)] {
        let s = x.signum();
        pipe(b, &[at(x, SHAFT - 0.52, z), at(x + s * 0.2, SHAFT - 0.6, z), at(x + s * 0.2, BED + 0.1, z), at(s * 1.06, BED + 0.1, z)], 0.013, 0.07, steel);
    }
    for (z, deg) in [(-3.1, 62.), (-1.95, 58.), (-1.95, 122.)] {
        let ax = Axle::new(V(c.0, SHAFT, c.2), Z);
        let r = if z < -2.5 { 0.61 } else { 0.81 };
        let (p, out) = (ax.at(z, r, deg), ax.out(deg));
        cluster(b, p - V(0.1, 0.1, 0.1), p + V(0.2, 0.3, 0.1), PLATE, |batch| {
            rod(batch, p, p + out * 0.16, 0.011, (BRASS, 0.5), 8);
            bolt(batch, p, out, 0.02, (BRASS, 0.6));
        });
        gauge(b, p + out * 0.19 + X * (0.02 * deg.to_radians().cos().signum()), X * deg.to_radians().cos().signum(), 0.045, 0.55);
    }
    // Eyes to lift the upper half by.
    for (x, z) in [(0.42, -3.1), (-0.42, -3.1), (0.5, -1.86), (-0.5, -1.86)] {
        let r: f32 = if z < -2.5 { 0.61 } else { 0.81 };
        let y = SHAFT + (r * r - x * x).sqrt();
        cluster(b, at(x, y, z) - V(0.07, 0.02, 0.07), at(x, y, z) + V(0.07, 0.14, 0.07), PLATE, |batch| {
            rod(batch, at(x, y - 0.03, z), at(x, y + 0.03, z), 0.035, NUT, 10);
            ring(batch, at(x, y + 0.075, z), (X, Y), 0.042, 0.013, NUT, (14, 6));
        });
    }
    b.fine = was;
}

/// A thick pipe up into the ceiling, with a collar where it goes through.
fn exhaust(b: &mut Builder, at: V, foot: f32) {
    let top = -0.1;
    lagged(b, &[V(at.0, foot + 0.35, at.2), V(at.0, top, at.2)], 0.3, 0.2, Paint(PLATE, 0x5e594e, 0.85));
    cluster(b, V(at.0 - 0.5, foot, at.2 - 0.5), V(at.0 + 0.5, foot + 0.4, at.2 + 0.5), PLATE, |batch| {
        rod(batch, V(at.0, foot - 0.06, at.2), V(at.0, foot + 0.06, at.2), 0.3, (CASING.1, 0.9), 30);
        flange(batch, V(at.0, foot + 0.1, at.2), Y, 0.28, (0x55503f, 0.9));
        // Bellows: the pipe grows when it is hot.
        for i in 0..5 {
            rod(batch, V(at.0, foot + 0.15 + 0.045 * i as f32, at.2), V(at.0, foot + 0.18 + 0.045 * i as f32, at.2), 0.33, (0x6a655a, 0.6), 30);
        }
    });
    cluster(b, V(at.0 - 0.5, top - 0.1, at.2 - 0.5), V(at.0 + 0.5, top, at.2 + 0.5), PLATE, |batch| {
        rod(batch, V(at.0, top - 0.03, at.2), V(at.0, top, at.2), 0.46, (0x47423a, 1.), 30);
        bolt_circle(batch, V(at.0, top - 0.03, at.2), Y * -1., 0.41, 10, 0.016, NUT);
    });
}

/// One row of blades on the rotor: where, the radius of the disc and of the tips, how many.
fn blades(batch: &mut Batch, shaft: &Axle, z: f32, (root, tip): (f32, f32), count: usize, chord: f32, c: Tone) {
    batch.color(c.0, c.1);
    // The lower half is hidden in the casing.
    for i in 0..count / 2 + 2 {
        let deg = -6. + i as f32 * 360. / count as f32;
        let (out, round) = (shaft.out(deg), shaft.out(deg + 90.));
        let rows = if tip - root > 0.3 { 3 } else { 1 };
        // Long blades are twisted, because their tips are so much faster.
        let edge = |k: usize| {
            let t = k as f32 / rows as f32;
            let turn = (28. + if rows > 1 { 42. * t } else { 8. }) * std::f32::consts::PI / 180.;
            let way = shaft.dir * turn.cos() + round * turn.sin();
            let p = shaft.p + shaft.dir * z + out * (root + (tip - root) * t);
            (p, way * (chord * 0.5 * (1.1 - 0.42 * t)), cross(way, out))
        };
        for k in 0..rows {
            let ((p, w, n), (q, x, m)) = (edge(k), edge(k + 1));
            for s in [-1., 1.] {
                for (at, n) in [(p - w, n), (p + w, n), (q + x, m), (q - x, m)] {
                    emit(batch, at + n * (s * 0.0022), n * s);
                }
            }
        }
    }
}

/// Unit 2: the lower halves, and the rotor lying in them with all its blades.
fn opened(b: &mut Builder, c: V) {
    let shaft = Axle::new(V(c.0, SHAFT, c.2), Z);
    let coat = plain(0x4f4636, 0.8);
    shaft.shell(b, &HIGH, (180., 360.), 44, coat);
    b.slab(V(c.0 - HOOD, BED, c.2 - 0.87), V(c.0 + HOOD, SHAFT - 0.36, c.2 + 1.22), coat);
    joint(b, c, &HIGH_JOINT, false, false);
    joint(b, c, &HOOD_JOINT, false, false);
    // What is left of the walls around the open hood.
    for s in [-1., 1.] {
        let x = c.0 + s * (HOOD - 0.06);
        b.slab(V(x - 0.06, SHAFT - 0.36, c.2 - 0.87), V(x + 0.06, SHAFT - 0.05, c.2 + 1.22), coat);
        let z = c.2 + if s < 0. { -0.87 } else { 1.22 };
        for q in [-1., 1.] {
            b.slab(V(c.0 + q * 0.85 - 0.45, SHAFT - 0.36, z - 0.03), V(c.0 + q * 0.85 + 0.45, SHAFT - 0.004, z + 0.03), coat);
        }
        for z in [-0.42, 0.17, 0.76] {
            rib(b, V(c.0 + s * (HOOD + 0.03), BED + 0.06, c.2 + z), SHAFT - 0.09, coat);
        }
        // Studs, tall as a hand. The nuts are in a tin somewhere.
        let outline = [HIGH_JOINT[0], HIGH_JOINT[1], HIGH_JOINT[2], HIGH_JOINT[3], HOOD_JOINT[0]];
        cluster(b, V(c.0 + s * 1.1 - 0.4, SHAFT, c.2 - 3.5), V(c.0 + s * 1.1 + 0.4, SHAFT + 0.25, c.2 + 1.3), PLATE, |batch| {
            for (i, &(z0, z1, r)) in outline.iter().enumerate() {
                let n = ((z1 - z0) / 0.19) as i32;
                for k in 0..n {
                    let luck = chance((i as i32 * 40 + k + (s * 200.) as i32 + c.0 as i32) as u32);
                    let p = V(c.0 + s * (r + 0.09), SHAFT - 0.004, c.2 + z0 + 0.1 + 0.19 * k as f32);
                    if luck < 0.12 {
                        disc(batch, p + Y * 0.001, Y, 0.02, (0x100e0c, 1.3), 8);
                        continue;
                    }
                    rod(batch, p, p + Y * 0.19, 0.016, (0x6a5136, 0.75), 7);
                    if luck > 0.86 {
                        bolt(batch, p, Y, 0.03, (0x5f4830, 0.9));
                    }
                }
            }
        });
    }
    // The rotor. Short blades in the thick steam, long ones where it has spread out.
    let bright = (0x8b867a, 0.42);
    let dirty = (0x6e5f4a, 0.6);
    let (low, high) = (V(c.0 - 0.7, SHAFT - 0.2, c.2 - 3.6), V(c.0 + 0.7, SHAFT + 0.7, c.2 - 1.));
    cluster(b, low, high, PLATE, |batch| {
        shaft.lathe(batch, &[(-3.62, 0.), (-3.62, 0.1), (-3.42, 0.1), (-3.42, 0.15), (-3.3, 0.15), (-3.3, 0.2), (-1.2, 0.24), (-1.2, 0.15), (-0.8, 0.15)], (-10., 190.), 30, (0x7d776b, 0.45));
        for i in 0..10 {
            let z = -3.18 + 0.2 * i as f32;
            let root = 0.27 + 0.014 * i as f32;
            shaft.lathe(batch, &[(z - 0.035, 0.2), (z - 0.035, root), (z + 0.035, root), (z + 0.035, 0.2)], (-6., 186.), 40, dirty);
        }
    });
    trifles(b, low, high, PLATE, |batch| {
        for i in 0..10 {
            let z = -3.18 + 0.2 * i as f32;
            let (root, tip) = (0.27 + 0.014 * i as f32, 0.37 + 0.03 * i as f32);
            blades(batch, &shaft, z, (root, tip), 64, 0.055, bright);
            // A band around the tips.
            shaft.lathe(batch, &[(z - 0.034, tip - 0.004), (z - 0.034, tip + 0.004), (z + 0.034, tip + 0.004), (z + 0.034, tip - 0.004)], (-6., 186.), 48, (0x7a7263, 0.55));
        }
    });
    let (low, high) = (V(c.0 - 1.1, SHAFT - 0.2, c.2 - 0.85), V(c.0 + 1.1, SHAFT + 1.1, c.2 + 1.2));
    cluster(b, low, high, PLATE, |batch| {
        shaft.lathe(batch, &[(-0.8, 0.15), (-0.72, 0.2), (-0.72, 0.34), (1.08, 0.34), (1.08, 0.2), (1.2, 0.15), (1.3, 0.15)], (-10., 190.), 36, (0x7d776b, 0.45));
        for side in [-1., 1.] {
            for (at, root) in ROWS.map(|r| (r.0, r.1)) {
                let z = 0.18 + side * at;
                shaft.lathe(batch, &[(z - 0.045, 0.3), (z - 0.05, root), (z + 0.05, root), (z + 0.045, 0.3)], (-6., 186.), 44, dirty);
            }
        }
    });
    for side in [-1., 1.] {
        cluster(b, low, high, PLATE, |batch| {
            for (i, (at, root, tip, count, chord)) in ROWS.into_iter().enumerate() {
                let z = 0.18 + side * at;
                blades(batch, &shaft, z, (root, tip), count, chord, bright);
                if i > 2 {
                    // Wire that keeps the long ones from singing.
                    let r = root + (tip - root) * 0.62;
                    let line: Vec<V> = (0..=30).map(|k| shaft.at(z, r, -4. + 188. * k as f32 / 30.)).collect();
                    tube_along(batch, &line, 0.006, (0x5e5647, 0.8), 5, false);
                } else {
                    shaft.lathe(batch, &[(z - 0.03, tip - 0.004), (z - 0.03, tip + 0.004), (z + 0.03, tip + 0.004), (z + 0.03, tip - 0.004)], (-6., 186.), 48, (0x7a7263, 0.55));
                }
            }
        });
    }
    shaft.shadow(b, (-0.7, 1.05), 0.8, true, dull(0x3a352c));
    bearing(b, c, &shaft, false);
    // The front standard is open too: only its lower part is there.
    let mut k = Bench::new(b, V(c.0, BED + 0.06, c.2 - 3.78), 180.);
    k.board(V(0., 0.38, 0.), V(0.86, 0.76, 0.36), 0.03, coat);
    covered_generator(b, c, &shaft);
    exhaust_stump(b, V(c.0, -1.9, c.2 + 0.3));
}
/// Rows of the low pressure part, the same on both sides: distance from its middle, radius of
/// the disc, radius of the tips, how many blades, how wide.
const ROWS: [(f32, f32, f32, usize, f32); 5] =
    [(0.13, 0.42, 0.6, 72, 0.06), (0.29, 0.43, 0.67, 68, 0.065), (0.46, 0.44, 0.76, 60, 0.075), (0.64, 0.45, 0.88, 52, 0.09), (0.83, 0.46, 1.0, 44, 0.11)];

/// Tarpaulin over the generator of unit 2, pulled over the cooler on its back and tied down with
/// rope. Somebody wanted to have a look at it, and has thrown back one corner.
fn covered_generator(b: &mut Builder, c: V, shaft: &Axle) {
    stator(b, c, shaft, plain(0x36413a, 0.85));
    let canvas = Paint(CARPET, 0x3b3d2f, 4.);
    let (z0, z1) = (c.2 + 1.84, c.2 + 3.47);
    // Its outline, seen from the front: from the left foot over the machine to the right one.
    let foot = BED - SHAFT + 0.1;
    let half = [V(1.07, foot, 0.), V(1.0, -0.25, 0.), V(0.98, 0.25, 0.), V(0.57, 1.1, 0.), V(0.47, 1.18, 0.)];
    let mut path: Vec<V> = half.iter().map(|p| V(-p.0, p.1, 0.)).collect();
    path.push(V(0., 1.15, 0.));
    path.extend(half.iter().rev());
    let line = curve(&path, 0.2);
    let mut way = vec![0.];
    for w in line.windows(2) {
        way.push(way[way.len() - 1] + (w[1] - w[0]).len());
    }
    let outline = |t: f32| {
        let s = t * way[way.len() - 1];
        let k = way.partition_point(|w| *w < s).clamp(1, line.len() - 1);
        line[k - 1].mix(line[k], (s - way[k - 1]) / (way[k] - way[k - 1]))
    };
    let top = |x: f32| {
        let k = line.partition_point(|p| p.0 < x).clamp(1, line.len() - 1);
        let (a, z) = (line[k - 1], line[k]);
        a.1 + (z.1 - a.1) * ((x - a.0) / (z.0 - a.0).max(1e-3)).clamp(0., 1.)
    };
    const ROPES: [f32; 2] = [0.25, 0.74];
    drape(b, (54, 26), 9, canvas, false, |t, w| {
        // From the front to the back, so that its outside is the side that takes the light.
        let (p, w) = (outline(t), 1. - w);
        let z = z0 + (z1 - z0) * w;
        // Tight over the edges of the cooler, loose below, and pinched where the ropes are.
        let low = ((0.95 - p.1) / 1.75).clamp(0., 1.);
        let tied = ROPES.iter().map(|r| (-((w - r) * 12.).powi(2)).exp()).fold(0., f32::max);
        let wave = 0.06 * low * folds(z * 10., low * 2.5, 4. + p.0.signum()) + 0.02 * folds(z * 4. + p.0 * 5., p.1 * 5., 7.);
        let out = V(p.0, 0.5 * p.1.max(0.), 0.).unit();
        let hem = 0.09 * ((low - 0.8) / 0.2).max(0.) * (1. - tied) * (1. + folds(z * 6., 0., 9.));
        V(c.0 + p.0, SHAFT + p.1 + hem, z) + out * ((wave + 0.045 * low) * (1. - tied) - 0.012 * tied)
    });
    // The end that hangs down in front, in pleats, and further out the more cloth there is.
    let hem = |x: f32| {
        let t = ((x + 0.05) / 0.95).clamp(0., 1.);
        foot - 0.03 + 0.035 * folds(x * 6., 1., 5.) + t * t * (3. - 2. * t) * 0.98
    };
    let front = |x: f32, y: f32| {
        let fall = (top(x) - y).max(0.);
        let hang = (fall / 0.3).min(1.);
        let side = (x.abs() - 0.45).max(0.) / 0.55;
        let pleat = (x * 15. + 1.5 * folds(x * 2., y, 3.)).sin().abs().powf(0.7) - 0.6;
        z1 + 0.1 * (hang * 1.5708).sin() + hang * (0.035 + 0.05 * side) * pleat + 0.03 * fall * folds(x * 3., y * 2., 12.)
    };
    drape(b, (60, 18), 4, canvas, true, |t, w| {
        let x = 2.04 * (t - 0.5);
        let high = top(x);
        let y = high + (hem(x).min(high - 0.12) - high) * w;
        V(c.0 + x, SHAFT + y, front(x, y))
    });
    // The corner itself, folded up over the rest and held by a cord.
    let (a, z) = (V(-0.05, hem(-0.05), 0.), V(1.0, hem(1.0), 0.));
    let tip = V(0.06, foot + 1.04, 0.);
    cloth(b, (16, 12), Paint(CARPET, 0x47473a, 4.), true, |t, w| {
        let p = a + (z - a) * t + (tip - a) * (w * (1. - t));
        let roll = ((w * 5.).min(1.) * 1.5708).sin();
        V(c.0 + p.0, SHAFT + p.1 - 0.02 * (1. - roll), front(p.0, p.1).max(z1 + 0.07) + 0.012 + 0.05 * roll + 0.018 * folds(p.0 * 7., p.1 * 7., 2.))
    });
    let cord = (0x57503c, 4.);
    cluster(b, V(c.0 - 1.3, BED, z0), V(c.0 + 1.3, SHAFT + 1.25, z1 + 0.5), CARPET, |batch| {
        let knot = V(c.0 + tip.0, SHAFT + tip.1 - 0.03, front(tip.0, tip.1) + 0.09);
        tube_along(batch, &curve(&[knot, V(c.0 + 0.02, SHAFT + 1.0, z1 + 0.17), V(c.0, SHAFT + 1.2, z1 - 0.02), V(c.0 + 0.03, SHAFT + 1.17, z0 + (z1 - z0) * ROPES[1])], 0.05), 0.006, cord, 5, false);
        for w in ROPES {
            let z = z0 + (z1 - z0) * w;
            let mut line = vec![V(c.0 - 1.24, BED + 0.02, z)];
            line.extend((0..=36).map(|i| {
                let p = outline(i as f32 / 36.);
                V(c.0 + p.0 * 1.004, SHAFT + p.1 + 0.004, z + 0.02 * folds(i as f32 * 0.4, 0., 2. + w))
            }));
            line.push(V(c.0 + 1.24, BED + 0.02, z));
            tube_along(batch, &line, 0.0095, cord, 6, false);
        }
        // Eyelets along the hem, each with an end of cord to the bed.
        for x in [-0.88, -0.5, -0.16] {
            let p = V(c.0 + x, SHAFT + hem(x) + 0.06, front(x, hem(x)) + 0.012);
            tube_along(batch, &curve(&[p, V(p.0 + 0.03, BED + 0.05, p.2 + 0.1), V(p.0 + 0.05, BED + 0.015, z1 + 0.34)], 0.05), 0.005, cord, 5, false);
        }
    });
    trifles(b, V(c.0 - 1.3, BED, z0), V(c.0 + 1.3, SHAFT + 0.3, z1 + 0.5), PLATE, |batch| {
        for x in [-0.88, -0.5, -0.16] {
            ring(batch, V(c.0 + x, SHAFT + hem(x) + 0.06, front(x, hem(x)) + 0.01), (X, Y), 0.016, 0.004, (0x7a6a40, 0.7), (12, 5));
        }
        for w in ROPES {
            for s in [-1., 1.] {
                ring(batch, V(c.0 + s * 1.24, BED + 0.03, z0 + (z1 - z0) * w), (X, Y), 0.026, 0.006, (0x3c3831, 1.), (12, 5));
            }
        }
    });
    // What the cloth keeps in the dark.
    let dark = |low: V, high: V| bake::Solid::new(low, high, canvas);
    b.solids_for_light.push(dark(V(c.0 - 0.46, SHAFT + 0.9, z0 + 0.1), V(c.0 + 0.46, SHAFT + 1.08, z1 - 0.05)));
    b.solids_for_light.push(dark(V(c.0 - 0.94, BED + 0.12, z1 - 0.01), V(c.0 + 0.05, SHAFT + 0.4, z1 + 0.02)));
    b.solids_for_light.push(dark(V(c.0 - 0.6, SHAFT + 0.4, z1 - 0.01), V(c.0 + 0.6, SHAFT + 1.0, z1 + 0.02)));
}
/// The exhaust of unit 2 ends in the air, with a plate over the hole.
fn exhaust_stump(b: &mut Builder, at: V) {
    lagged(b, &[at + Y * 0.12, V(at.0, -0.1, at.2)], 0.3, 0.2, Paint(PLATE, 0x57493a, 0.95));
    cluster(b, at - V(0.5, 0.1, 0.5), at + V(0.5, 0.2, 0.5), PLATE, |batch| {
        flange(batch, at + Y * 0.06, Y, 0.28, (0x574a3a, 1.));
        rod(batch, at - Y * 0.02, at, 0.4, (0x5a3b26, 1.1), 28);
    });
}

/// The upper half of the hood on its timbers. There is room for one person below it.
fn lid(b: &mut Builder) {
    let foot = LID;
    let ax = Axle::new(foot, Z);
    let coat = Paint(PLATE, 0x5b5242, 0.95);
    let half = (0., 180.);
    ax.shell(b, &[(-1.05, 1.2), (-1.05, HOOD), (1.05, HOOD), (1.05, 1.2)], half, 60, coat);
    ax.shell(b, &[(1.05, 1.2), (-1.05, 1.2)], half, 60, Paint(PLATE, 0x4a3526, 1.1));
    for z in [-0.6, 0., 0.6] {
        ax.shell(b, &[(z - 0.02, HOOD - 0.01), (z - 0.02, HOOD + 0.07), (z + 0.02, HOOD + 0.07), (z + 0.02, HOOD - 0.01)], (4., 176.), 60, coat);
        // Grooves for the guide wheels on its inside.
        ax.shell(b, &[(z + 0.33, 1.21), (z + 0.33, 1.14), (z + 0.27, 1.14), (z + 0.27, 1.21)], half, 44, Paint(PLATE, 0x543d2b, 1.));
    }
    for i in 0..18 {
        // Its shadow, in blocks along the curve.
        let deg = 5. + 10. * i as f32;
        let p = ax.at(0., 1.25, deg);
        let (s, k) = deg.to_radians().sin_cos();
        let h = V(0.03 + 0.09 * s, 0.03 + 0.09 * k.abs(), 1.03);
        b.solids_for_light.push(bake::Solid::new(p - h, p + h, coat));
    }
    for s in [-1., 1.] {
        let x = foot.0 + s * 1.33;
        cluster(b, V(x - 0.16, foot.1, foot.2 - 1.05), V(x + 0.16, foot.1 + 0.09, foot.2 + 1.05), PLATE, |batch| {
            crate_of(batch, V(x - 0.15, foot.1, foot.2 - 1.05), V(x + 0.15, foot.1 + 0.085, foot.2 + 1.05), (0x5f5644, 0.8));
        });
        trifles(b, V(x - 0.16, foot.1, foot.2 - 1.05), V(x + 0.16, foot.1 + 0.09, foot.2 + 1.05), PLATE, |batch| {
            for i in 0..11 {
                let p = V(x + s * 0.08, foot.1 + 0.0865, foot.2 - 0.95 + 0.19 * i as f32);
                disc(batch, p, Y, 0.024, (0x0d0b09, 1.3), 10);
            }
        });
        // Railway sleepers, two high, crosswise.
        for z in [-0.78, 0.78] {
            let mut k = Bench::new(b, V(foot.0 + s * 1.32, FLOOR, foot.2 + z), 3. * s + 2. * z);
            k.board(V(0., 0.075, -0.11), V(0.62, 0.15, 0.19), 0.012, Paint(WOOD, 0x3a2c20, 1.2));
            k.board(V(0., 0.075, 0.12), V(0.6, 0.15, 0.2), 0.012, Paint(WOOD, 0x43342a, 1.2));
            let mut k = Bench::new(b, V(foot.0 + s * 1.31, FLOOR + 0.15, foot.2 + z), 88.);
            k.board(V(0., 0.074, -0.12), V(0.58, 0.148, 0.2), 0.012, Paint(WOOD, 0x3e3024, 1.2));
            k.board(V(0., 0.074, 0.13), V(0.6, 0.148, 0.19), 0.012, Paint(WOOD, 0x352920, 1.2));
        }
        // Lugs with shackles.
        for z in [-0.72, 0.72] {
            let deg = 90. - s * 38.;
            let (p, out) = (ax.at(z, HOOD, deg), ax.out(deg));
            cluster(b, p - V(0.16, 0.05, 0.1), p + V(0.16, 0.26, 0.1), PLATE, |batch| {
                block(batch, p + out * 0.05, [ax.out(deg + 90.) * 0.09, out * 0.09, Z * 0.014], (0x5f5644, 0.9));
                ring(batch, p + out * 0.15, (out, Z), 0.045, 0.012, (0x6b5f3c, 0.8), (14, 6));
            });
        }
    }
}

/// The chain hoist below the girder, and the four chains that still hold the lid.
fn hoist(b: &mut Builder) {
    let (x, z) = (LID.0, LID.2);
    let under = FLOOR + level::DECK - 0.34;
    let at = |u: f32, y: f32, v: f32| V(x + u, y, z + v);
    let yellow = (0x8a6d1c, 0.95);
    // Two plates with wheels that grip the lower edge of the girder.
    cluster(b, at(-0.3, under - 0.2, -0.3), at(0.3, under + 0.16, 0.3), PLATE, |batch| {
        for s in [-1., 1.] {
            block(batch, at(s * 0.225, under - 0.01, 0.), [X * 0.012, Y * 0.13, Z * 0.2], (0x57503f, 0.95));
            for w in [-0.12, 0.12] {
                rod(batch, at(s * 0.14, under + 0.075, w), at(s * 0.21, under + 0.075, w), 0.05, (0x4a463e, 0.7), 16);
                bolt(batch, at(s * 0.237, under + 0.075, w), X * s, 0.024, NUT);
            }
        }
        for w in [-0.14, 0.14] {
            rod(batch, at(-0.24, under - 0.1, w), at(0.24, under - 0.1, w), 0.016, (BARE, 0.8), 8);
        }
    });
    // Drum, motor and the bag for the loose chain.
    let mut k = Bench::new(b, at(0., under - 0.36, 0.), 90.);
    k.board(V(0.02, 0.06, 0.), V(0.3, 0.26, 0.24), 0.04, Paint(PLATE, yellow.0, yellow.1));
    k.drum(V(0.17, 0.06, 0.), V(0.42, 0.06, 0.), (0.1, 0.095), Paint(PLATE, 0x3c3f3d, 0.9), 20);
    k.drum(V(-0.13, 0.06, 0.), V(-0.3, 0.06, 0.), (0.085, 0.08), Paint(PLATE, 0x3c3f3d, 0.9), 20);
    k.drum(V(-0.1, -0.36, 0.14), V(-0.1, -0.07, 0.14), (0.075, 0.1), plain(0x2f3a33, 1.2), 14);
    let hook = at(0., under - 0.56, 0.);
    chain(b, at(-0.03, under - 0.42, 0.), hook + Y * 0.06, 0.05, 0x5d574b);
    cluster(b, hook - V(0.1, 0.16, 0.1), hook + V(0.1, 0.1, 0.1), PLATE, |batch| {
        rod(batch, hook + Y * 0.06, hook - Y * 0.02, 0.045, yellow, 14);
        let line: Vec<V> = (0..=12)
            .map(|i| {
                let a = (100. - 270. * i as f32 / 12.) * std::f32::consts::PI / 180.;
                hook + V(a.cos() * 0.05, a.sin() * 0.05 - 0.075, 0.)
            })
            .collect();
        tube_along(batch, &line, 0.014, (0x5a4a3a, 0.8), 8, false);
    });
    let ax = Axle::new(LID, Z);
    for s in [-1., 1.] {
        for w in [-0.72, 0.72] {
            chain(b, hook - Y * 0.11, ax.at(w, HOOD + 0.19, 90. - s * 38.), 0.07, 0x574c3e);
        }
    }
    // The hanging switch, on a cable that is much too long.
    let was = std::mem::replace(&mut b.fine, true);
    pipe(b, &[at(0.02, under - 0.3, 0.42), at(0.7, under - 0.42, 0.5), at(1.78, under - 0.7, 0.62), at(1.84, under - 1.38, 0.64)], 0.009, 0.5, plain(0x191817, 0.8));
    let mut k = Bench::new(b, at(1.84, under - 1.62, 0.64), 74.);
    k.board(V(0., 0.12, 0.), V(0.07, 0.24, 0.055), 0.012, plain(0x8a6a12, 0.9));
    for (h, c) in [(0.2, 0x6e1f16), (0.15, 0x24262a), (0.11, 0x24262a), (0.06, 0x24262a)] {
        k.drum(V(0., h, 0.026), V(0., h, 0.036), (0.013, 0.012), plain(c, 0.7), 12);
    }
    b.fine = was;
}

/// The tank of the lubricating oil on its tray, with pumps, a cooler and two filters.
fn oil_skid(b: &mut Builder) {
    let (low, high) = (V(-14.3, FLOOR, -49.), V(-12.5, FLOOR, -46.2));
    let mid = (low + high) * 0.5;
    // A tray that catches what drips, and it has caught a lot.
    b.slab(low, V(high.0, FLOOR + 0.05, high.2), Paint(PLATE, 0x3a352c, 0.9));
    cluster(b, low, high + Y * 0.14, PLATE, |batch| {
        let c = (0x4d4636, 1.);
        for x in [low.0 + 0.015, high.0 - 0.015] {
            crate_of(batch, V(x - 0.015, FLOOR, low.2), V(x + 0.015, FLOOR + 0.13, high.2), c);
        }
        for z in [low.2 + 0.015, high.2 - 0.015] {
            crate_of(batch, V(low.0, FLOOR, z - 0.015), V(high.0, FLOOR + 0.13, z + 0.015), c);
        }
    });
    b.slab(V(low.0 + 0.04, FLOOR + 0.05, low.2 + 0.04), V(high.0 - 0.04, FLOOR + 0.062, high.2 - 0.04), Paint(PLATE, 0x120e0a, 0.25));
    let tank = plain(0x474c43, 0.75);
    let mut k = Bench::new(b, V(mid.0 - 0.2, FLOOR + 0.05, mid.2), 90.);
    k.board(V(0., 0.5, 0.), V(2.2, 0.78, 1.), 0.03, tank);
    k.board(V(0., 0.905, 0.), V(2.26, 0.03, 1.06), 0.008, tank);
    for (u, v) in [(-0.95, 0.38), (0.95, 0.38), (-0.95, -0.38), (0.95, -0.38)] {
        k.board(V(u, 0.055, v), V(0.12, 0.11, 0.12), 0.006, tank);
    }
    k.b.fine = true;
    // Hatch, level glass, tap, name plate.
    k.board(V(-0.52, 0.5, 0.505), V(0.44, 0.44, 0.02), 0.006, plain(0x4f544a, 0.8));
    for i in 0..12 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 12.).sin_cos();
        let q = |v: f32| (v * 1.6_f32).clamp(-1., 1.) * 0.19;
        k.drum(V(-0.52 + q(c), 0.5 + q(s), 0.51), V(-0.52 + q(c), 0.5 + q(s), 0.527), (0.014, 0.012), metal(NUT.0, 0.9), 6);
    }
    k.board(V(0.2, 0.55, 0.51), V(0.07, 0.52, 0.02), 0.005, Paint(PLATE, 0x2d2b27, 1.));
    k.board(V(0.2, 0.55, 0.521), V(0.03, 0.46, 0.006), 0.002, plain(0x2a2a26, 0.3));
    k.board(V(0.2, 0.46, 0.523), V(0.026, 0.28, 0.006), 0.002, plain(0x7a4f12, 0.25));
    k.board(V(0.78, 0.66, 0.506), V(0.3, 0.16, 0.006), 0.002, plain(0x8a8674, 0.6));
    k.b.fine = false;
    // Two pumps hang into the oil, their motors stand on the lid.
    for (i, u) in [-0.72, -0.2].into_iter().enumerate() {
        let c = Paint(PLATE, [0x39443f, 0x5a3a24][i], 0.95);
        k.drum(V(u, 0.92, -0.1), V(u, 0.96, -0.1), (0.17, 0.17), metal(0x4c463a, 0.9), 22);
        k.drum(V(u, 0.96, -0.1), V(u, 1.06, -0.1), (0.1, 0.12), c, 18);
        k.drum(V(u, 1.06, -0.1), V(u, 1.38, -0.1), (0.145, 0.145), c, 24);
        k.drum(V(u, 1.38, -0.1), V(u, 1.44, -0.1), (0.15, 0.12), c, 24);
        k.b.fine = true;
        for i in 0..18 {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 18.).sin_cos();
            k.board(V(u + c * 0.152, 1.22, -0.1 + s * 0.152), V(0.012, 0.28, 0.012), 0.002, Paint(PLATE, 0x333a36, 1.));
        }
        k.b.fine = false;
    }
    // Filters: a pair, so that one can be cleaned.
    for u in [0.42, 0.78] {
        k.lathe(V(u, 0.92, 0.18), &[(0.06, 0.), (0.06, 0.06), (0.12, 0.07), (0.125, 0.4), (0.15, 0.41), (0.15, 0.45), (0.1, 0.47), (0.03, 0.5), (0., 0.5)], Paint(PLATE, 0x5c574b, 0.8), 22);
    }
    // The end that one sees first: a manhole, the glass that shows how much oil is left, a tap over
    // a tin, and a rag that has been wiped on everything.
    let mut e = Bench::new(k.b, V(mid.0 - 0.2, FLOOR + 0.05, mid.2 + 1.1), 0.);
    e.drum(V(-0.14, 0.44, 0.), V(-0.14, 0.44, 0.024), (0.215, 0.215), plain(0x434840, 0.7), 34);
    e.drum(V(-0.14, 0.44, 0.024), V(-0.14, 0.44, 0.032), (0.15, 0.147), plain(0x4d5249, 0.65), 34);
    e.b.fine = true;
    for i in 0..14 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 14.).sin_cos();
        let q = V(-0.14 + 0.182 * c, 0.44 + 0.182 * s, 0.024);
        e.drum(q, q + Z * 0.013, (0.013, 0.012), metal(NUT.0, 0.9), 6);
    }
    e.rod(V(-0.2, 0.44, 0.03), V(-0.2, 0.44, 0.06), 0.006, metal(BARE, 0.6));
    e.rod(V(-0.08, 0.44, 0.03), V(-0.08, 0.44, 0.06), 0.006, metal(BARE, 0.6));
    e.rod(V(-0.206, 0.44, 0.06), V(-0.074, 0.44, 0.06), 0.007, metal(BARE, 0.6));
    for h in [0.24, 0.76] {
        e.drum(V(-0.42, h, 0.), V(-0.42, h, 0.05), (0.016, 0.016), metal(BRASS, 0.5), 10);
        e.board(V(-0.42, h, 0.05), V(0.034, 0.05, 0.034), 0.004, metal(BRASS, 0.5));
    }
    e.drum(V(-0.42, 0.25, 0.05), V(-0.42, 0.46, 0.05), (0.009, 0.009), plain(0x6a4210, 0.2), 10);
    e.drum(V(-0.42, 0.46, 0.05), V(-0.42, 0.75, 0.05), (0.009, 0.009), plain(0x30322e, 0.2), 10);
    e.drum(V(0.38, 0.2, 0.), V(0.38, 0.2, 0.09), (0.02, 0.02), metal(BRASS, 0.55), 12);
    e.drum(V(0.38, 0.2, 0.08), V(0.38, 0.13, 0.1), (0.014, 0.012), metal(BRASS, 0.55), 10);
    e.board(V(0.38, 0.245, 0.06), V(0.075, 0.012, 0.014), 0.004, metal(OXIDE, 0.8));
    e.b.fine = false;
    // Oil that ran down from the tap, the glass and the lid, year after year.
    relief(k.b, (V(mid.0 - 0.7, FLOOR + 0.16, mid.2 + 1.1), X, Y * 0.78), Z, PLASTER, |batch| {
        for (i, (x, top, long, wide)) in [(-0.42, 0.22, 0.2, 0.035), (0.38, 0.18, 0.16, 0.05), (0.27, 0.78, 0.34, 0.02), (0.31, 0.78, 0.55, 0.013), (0.02, 0.78, 0.2, 0.016), (-0.3, 0.78, 0.13, 0.012), (0.45, 0.78, 0.62, 0.02), (-0.06, 0.25, 0.1, 0.018)].into_iter().enumerate() {
            for (k, (f, tint)) in [(1., 0x3a3c33), (0.55, 0x2a2a23)].into_iter().enumerate() {
                batch.color(tint, 3.5);
                batch.normal(0., 0., 1.);
                let (x, y, w) = (mid.0 - 0.2 + x, FLOOR + 0.16 + top, wide * f);
                let lift = V(0., 0., 0.0008 + 0.0004 * k as f32);
                // Narrow at the end, like everything that dries while it runs.
                let end = y - long * (0.8 + 0.2 * f) + 0.02 * (i % 3) as f32;
                for q in [V(x - w, end, mid.2 + 1.1), V(x + w * 0.4, end - 0.01, mid.2 + 1.1), V(x + w, y, mid.2 + 1.1), V(x - w * 0.9, y, mid.2 + 1.1)] {
                    emit(batch, q + lift, Z);
                }
            }
        }
    });
    let (hx, hy, hz) = (mid.0 + 0.12, FLOOR + 0.975, mid.2 + 1.13);
    cloth(k.b, (12, 8), plain(0x4b3f33, 1.1), true, |t, w| {
        // From the lid over its edge.
        let d = t * 0.46;
        let (z, y) = if d < 0.16 { (hz - 0.16 + d, hy) } else { (hz + 0.004, hy - (d - 0.16)) };
        V(hx + 0.27 * (w - 0.5) * (1. - 0.25 * t) + 0.02 * folds(t * 4., w * 3., 6.), y + 0.012 + 0.01 * folds(t * 6., w * 9., 2.), z + 0.012 + 0.014 * folds(t * 3., w * 12., 4.) * (d * 6.).min(1.))
    });
    // The cooler, long as a man, along the back.
    k.drum(V(-1., 1.18, -0.42), V(1., 1.18, -0.42), (0.17, 0.17), tank, 26);
    let s = Stand::new(V(mid.0 - 0.2, FLOOR + 0.05, mid.2), 90.);
    let (p, q) = (s.at(-1.1, 0.9, -0.6), s.at(1.1, 1.4, 0.2));
    cluster(b, V(p.0.min(q.0), p.1, p.2.min(q.2)), V(p.0.max(q.0), q.1, p.2.max(q.2)), PLATE, |batch| {
        for u in [-0.86, 0.86] {
            flange(batch, s.at(u, 1.18, -0.42), s.way(1., 0., 0.), 0.16, (0x4a463a, 0.9));
        }
        for u in [-0.55, 0.55] {
            block(batch, s.at(u, 1.0, -0.42), [s.way(0.03, 0., 0.), Y * 0.09, s.way(0., 0., 0.13)], (0x4a463a, 1.));
        }
        for (u, tall) in [(0.42, 0.52), (0.78, 0.52)] {
            handwheel(batch, s.at(u, 0.9 + tall, 0.18), Y, 0.06, (OXIDE, 0.9));
        }
        for u in [-0.72, -0.2] {
            bolt_circle(batch, s.at(u, 0.96, -0.1), Y, 0.14, 8, 0.012, NUT);
        }
    });
    // Up, over the heads, and across to the turbine.
    let oil = [(0.42, 0.045, 0x5e574a), (0.62, 0.032, 0x6a4a2e)];
    for (i, (u, r, tint)) in oil.into_iter().enumerate() {
        let from = s.at(u, 1.0, -0.12);
        let (y, z) = (FLOOR + 2.42 + 0.12 * i as f32, UNITS[0].2 - 3.45 + 0.12 * i as f32);
        pipe(b, &[from, V(from.0, y, from.2), V(from.0, y, z), V(-10.3, y, z), V(-10.3, SHAFT - 0.1, z), V(-9.45, SHAFT - 0.1, z)], r, 0.14, metal(tint, 0.7));
    }
    gauge(b, s.at(0.6, 1.62, 0.02), s.way(0., 0., 1.), 0.06, 0.44);
    // Hangers for them.
    for x in [-12.6, -11.4] {
        let z = UNITS[0].2 - 3.4;
        trifles(b, V(x - 0.02, FLOOR + 2.3, z - 0.15), V(x + 0.02, -0.1, z + 0.2), PLATE, |batch| {
            for q in [-0.13, 0.16] {
                rod(batch, V(x, FLOOR + 2.34, z + q), V(x, -0.1, z + q), 0.006, (IRON, 1.), 5);
            }
            bar(batch, V(x, FLOOR + 2.35, z - 0.15), V(x, FLOOR + 2.35, z + 0.18), X, (0.04, 0.03), (IRON, 1.));
        });
    }
}

/// The desk of unit 1: dials, switches, lamps, and a book in which every hour looks the same.
fn instrument_desk(b: &mut Builder) {
    let foot = V(-5.75, FLOOR, -44.);
    let coat = plain(0x414a44, 0.7);
    let mut k = Bench::new(b, foot, 90.);
    k.board(V(0., 0.05, 0.), V(1.36, 0.1, 0.5), 0.004, Paint(PLATE, SOOT, 1.));
    k.board(V(0., 0.42, -0.01), V(1.4, 0.66, 0.54), 0.012, coat);
    k.b.fine = true;
    for i in 0..3 {
        let u = -0.46 + 0.46 * i as f32;
        k.board(V(u, 0.42, 0.265), V(0.44, 0.6, 0.014), 0.004, coat);
        k.board(V(u + 0.17, 0.46, 0.278), V(0.016, 0.1, 0.014), 0.004, metal(BARE, 0.6));
        for h in [0.2, 0.225, 0.25] {
            k.board(V(u, h, 0.2735), V(0.2, 0.009, 0.002), 0.001, Paint(PLATE, 0x15130f, 1.2));
        }
    }
    k.b.fine = false;
    // The slanted top, and the panel behind it.
    {
        let mut top = k.part(V(0., 0.8, 0.02), 0., 14.);
        top.board(O, V(1.4, 0.05, 0.56), 0.012, coat);
        top.b.fine = true;
        for i in 0..9 {
            let u = -0.6 + 0.15 * i as f32;
            // Toggles with a plate each, and lamps above them.
            top.board(V(u, 0.027, 0.13), V(0.07, 0.004, 0.09), 0.002, plain(0x8d8876, 0.8));
            top.drum(V(u, 0.026, 0.13), V(u, 0.07, 0.13 + if i % 3 == 0 { 0.02 } else { -0.02 }), (0.008, 0.006), metal(BARE, 0.4), 8);
            top.drum(V(u, 0.024, 0.0), V(u, 0.04, 0.0), (0.02, 0.018), metal(0x2a2824, 0.7), 14);
            let lit = [0x59d07a, 0xffb347, 0x59d07a, 0x59d07a, 0xff4a30, 0x59d07a, 0xffb347, 0x59d07a, 0x59d07a][i];
            let on = i != 2 && i != 6;
            top.drum(V(u, 0.036, 0.0), V(u, 0.048, 0.0), (0.014, 0.009), if on { Paint(GLOW, lit, 1.) } else { plain(0x3a2a18, 0.4) }, 12);
        }
        // A rotary switch at the end.
        top.drum(V(0.6, 0.026, -0.13), V(0.6, 0.05, -0.13), (0.035, 0.03), plain(0x171614, 0.5), 18);
        top.board(V(0.6, 0.056, -0.13), V(0.014, 0.014, 0.06), 0.004, plain(0x171614, 0.5));
        top.b.fine = false;
    }
    {
        let mut back = k.part(V(0., 0.84, -0.2), 0., 10.);
        back.board(V(0., 0.2, -0.05), V(1.4, 0.44, 0.09), 0.014, coat);
    }
    let s = Stand::new(foot, 90.);
    let lean = (s.way(0., 0., 1.) * 0.985 + Y * 0.17).unit();
    for (i, (u, r, t)) in [(-0.52, 0.09, 0.62), (-0.28, 0.09, 0.58), (-0.04, 0.09, 0.3), (0.2, 0.09, 0.71)].into_iter().enumerate() {
        gauge(b, s.at(u, 1.06 + 0.004 * i as f32, -0.185), lean, r, t);
    }
    // A strip of paper that has been creeping out of the recorder for years.
    let mut k = Bench::new(b, s.at(0.5, 1.05, -0.2), 90.);
    k.b.fine = true;
    k.board(O, V(0.24, 0.2, 0.06), 0.008, plain(0x24262a, 0.6));
    k.board(V(0., 0.01, 0.031), V(0.19, 0.13, 0.004), 0.002, plain(0x9c9782, 1.));
    k.b.fine = false;
}

// ---------------------------------------------------------------------------
// The hall around them
// ---------------------------------------------------------------------------

/// Oil paint up to the height of a shoulder, and the columns that carry the girders.
fn walls(b: &mut Builder) {
    let (x0, x1, z0, z1) = (-17.8, 11.8, -55.8, -36.2);
    let top = FLOOR + 1.62;
    let mut coat = |low: V, high: V| {
        b.slab(low, high, Paint(CONCRETE, 0x3a4138, 0.62));
        // A dark line where the paint ends. Whoever drew it had a steady hand and no ladder.
        let (a, z) = (V(low.0, top, low.2), V(high.0, top + 0.035, high.2));
        b.slab(a, z, Paint(CONCRETE, 0x1d201c, 0.8));
    };
    const D: f32 = 0.004;
    for (a, z) in [(z0, -43.05), (-40.95, z1)] {
        coat(V(x0, FLOOR, a), V(x0 + D, top, z));
    }
    for (a, z) in [(z0, -55.05), (-52.95, -51.5), (-46.9, z1)] {
        coat(V(x1 - D, FLOOR, a), V(x1, top, z));
    }
    for (a, z) in [(x0, -16.05), (-13.95, x1)] {
        coat(V(a, FLOOR, z0), V(z, top, z0 + D));
    }
    coat(V(x0, FLOOR, z1 - D), V(x1, top, z1));
    let paint = Paint(PLATE, 0x4a4438, 0.95);
    for x in [-5., 4.6] {
        for (z, n) in [(-36.35, -1.), (-55.65, 1.)] {
            let foot = V(x, FLOOR, z);
            let up = FLOOR + level::DECK - 0.34;
            profile(b, foot, V(x, up, z), Z, (0.24, 0.26), paint);
            cluster(b, foot - V(0.2, 0., 0.2), foot + V(0.2, 0.1, 0.2), PLATE, |batch| {
                crate_of(batch, foot - V(0.18, 0., 0.15), foot + V(0.18, 0.025, 0.15), (0x453f34, 1.));
                for (u, v) in [(-0.15, 0.1), (0.15, 0.1), (-0.15, -0.1), (0.15, -0.1)] {
                    bolt(batch, foot + V(u, 0.025, v), Y, 0.02, NUT);
                }
            });
            // Plate and stiffeners where the girder lies on it.
            cluster(b, V(x - 0.2, up - 0.3, z - 0.2), V(x + 0.2, up, z + 0.2), PLATE, |batch| {
                crate_of(batch, V(x - 0.2, up - 0.02, z - 0.15), V(x + 0.2, up, z + 0.15), (0x453f34, 1.));
                bar(batch, V(x, up - 0.3, z + n * 0.13), V(x, up - 0.02, z + n * 0.13), X, (0.2, 0.012), (0x453f34, 1.));
            });
        }
    }
}

/// What feet, wheels and leaking machines have done to thirty metres of concrete.
fn floor(b: &mut Builder) {
    let y = FLOOR;
    let joint = 0x14120f;
    // The slab was poured in fields, with a joint of tar between them.
    for x in [-12.1, 1.2, 7.4] {
        for (a, z) in [(-55.7, -52.7), (-52.7, -41.), (-41., -39.8), (-39.4, -36.3)] {
            if x == 7.4 && a < -46. && z > -46. {
                floor_line(b, V(x, y, a), V(x, y, -51.5), 0.022, 0.02, joint);
            } else if !(x == 7.4 && a > -46. && a < -39.5) {
                floor_line(b, V(x, y, a), V(x, y, z), 0.022, 0.02, joint);
            }
        }
    }
    for z in [-52.7, -40.4] {
        for (a, x) in [(-17.7, -12.1), (-12.1, -6.9), (-6.4, 1.2), (1.2, 5.9)] {
            floor_line(b, V(a, y, z), V(x, y, z), 0.022, 0.02, joint);
        }
    }
    // Around the machines somebody once painted it brown, so that nobody sees the rust and the oil.
    let at = |x: f32, z: f32| V(x, 0., z);
    let brown = Paint(CONCRETE, 0x46362b, 0.5);
    worn(b, [-12.04, -6.86, -52.62, -43.3], y, 0.33, &[(at(-11.5, -52.6), at(-11.5, -43.), 0.5), (at(-12.1, -52.), at(-6.4, -52.), 0.62), (at(-11.3, -43.4), at(-7.2, -42.9), 0.5)], 3., brown);
    worn(b, [-6.44, 2.86, -52.62, -43.3], y, 0.31, &[
        (at(-4.1, -52.6), at(-4., -43.), 0.95), (at(-6.4, -52.05), at(2.9, -52.), 0.66), (at(2.35, -52.), at(2.3, -43.), 0.42), (at(-5., -43.9), at(-3.6, -44.2), 0.6),
    ], 8., brown);
    let green = Paint(CONCRETE, 0x37413a, 0.5);
    worn(b, [5.3, 11.76, -46.94, -44.2], y, 0.24, &[(at(5., -46.1), at(11.6, -45.9), 0.62), (at(5.5, -47.), at(5.5, -44.), 0.4)], 5., green);
    // The way through, once marked in yellow.
    let yellow = 0x8d7424;
    floor_line(b, V(-17.6, y, -43.2), V(-11.3, y, -43.2), 0.09, 0.3, yellow);
    floor_line(b, V(-17.6, y, -40.85), V(5.6, y, -40.85), 0.09, 0.34, yellow);
    floor_line(b, V(-6.2, y, -43.), V(-2.1, y, -42.98), 0.09, 0.42, yellow);
    floor_line(b, V(-14.2, y, -52.95), V(11.6, y, -52.95), 0.09, 0.4, yellow);
    floor_line(b, V(-13.6, y, -54.75), V(11.6, y, -54.75), 0.09, 0.36, yellow);
    // Keep clear: the main switch, the desk, the place below the hoist.
    for i in 0..9 {
        let x = 2.62 + 0.24 * i as f32;
        let (a, z) = (V(x, y, -36.95), V(x + 0.42, y, -37.85));
        floor_line(b, a, z, 0.11, 0.36, if i % 2 == 0 { yellow } else { 0x191714 });
    }
    let white = 0x79766a;
    let (x0, x1, z0, z1) = (2.95, 6.75, -50.1, -46.1);
    for (a, z) in [((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1)), ((x0, z1), (x0, z0))] {
        floor_line(b, V(a.0, y, a.1), V(z.0, y, z.1), 0.08, 0.38, white);
    }
    // Oil below everything that turns. Dark, and slippery to look at.
    for (i, (x, z, rx, rz, wet)) in [
        (-11.35, -47.6, 0.42, 0.9, true), (-10.95, -44.2, 0.3, 0.6, false), (-6.95, -49.3, 0.24, 0.5, true), (-12.2, -45.8, 0.55, 0.4, true),
        (-14.7, -47.2, 0.26, 0.7, false), (-9.6, -51.6, 0.7, 0.34, true), (-0.6, -51.7, 0.8, 0.4, false), (2.15, -47.2, 0.26, 0.9, false),
        (-2.3, -46.2, 0.3, 0.6, false), (-7.9, -54.6, 0.6, 0.25, true), (-4.6, -54.55, 0.5, 0.25, false), (3.1, -42.2, 0.9, 0.5, false),
        (-9.3, -37.6, 0.5, 0.35, false), (-12.3, -37.7, 0.9, 0.4, false), (7.6, -45.7, 0.8, 0.3, true), (-16.6, -52.9, 0.5, 0.4, true),
        (-7.0, -42.3, 0.6, 0.45, false), (2.6, -48.7, 0.5, 0.6, false), (-2.9, -51.4, 0.7, 0.4, false), (-14.6, -45.0, 0.5, 0.36, false),
    ]
    .into_iter()
    .enumerate()
    {
        // Some of it is fresh, the rest the stone has drunk.
        oil(b, V(x, y, z), (rx, rz), 31 + i as i32, wet);
    }
    // Water from the pipes above, on its way to the gutters.
    for (i, (x, z, rx, rz)) in [
        (-7.4, -39.0, 1.1, 0.5), (-15.3, -39.3, 0.8, 0.5), (4.4, -39.9, 0.9, 0.34), (-3.6, -44.9, 0.5, 0.9), (0.6, -53.7, 1.3, 0.42), (-15.4, -50.2, 0.36, 0.8),
        (6.9, -53.4, 0.7, 0.4), (5.3, -44.6, 0.5, 0.7), (-10.4, -40.2, 0.6, 0.24),
    ]
    .into_iter()
    .enumerate()
    {
        spill(b, Kind::Concrete, V(x, y, z), (rx, rz), 131 + i as i32, 0x4b4840, 1.);
    }
    covers(b);
}

/// The gutters with their gratings, and the plates over the cables. One plate has been left open.
fn covers(b: &mut Builder) {
    let y = FLOOR;
    let [g, h] = plan::GUTTERS;
    grating(b, g, y, true, 0x4a4438);
    grating(b, h, y, false, 0x4a4438);
    let [x0, x1, z0, z1] = TRENCH;
    let n = 11;
    for i in 0..n {
        let r = chance(700 + i as u32 * 3);
        let a = x0 + (x1 - x0) * i as f32 / n as f32;
        let z = x0 + (x1 - x0) * (i + 1) as f32 / n as f32;
        let mid = (a + z) * 0.5;
        if mid > plan::OPEN[0] && mid < plan::OPEN[1] {
            continue;
        }
        b.slab(V(a + 0.004, y - 0.012, z0 + 0.004), V(z - 0.004, y + 0.002 + 0.006 * r, z1 - 0.004), Paint(TREAD, 0x4b473d, 0.75 + 0.3 * r));
        trifles(b, V(a, y, z0), V(z, y + 0.012, z1), PLATE, |batch| {
            // Holes for the hook that lifts it.
            for x in [a + 0.1, z - 0.1] {
                disc(batch, V(x, y + 0.0035 + 0.006 * r, (z0 + z1) * 0.5), Y, 0.016, (0x0b0a08, 1.3), 8);
            }
        });
    }
    // The missing one lies next to its hole, and the cables below are for all to see.
    let mut k = Bench::new(b, V(-1.75, y, -38.0), 9.);
    k.board(V(0., 0.006, 0.), V(0.9, 0.008, 0.49), 0.002, Paint(TREAD, 0x4b473d, 0.85));
    for (i, (z, r, tint)) in [(-37.36, 0.034, 0x171615), (-37.28, 0.026, 0x3a1d14), (-37.2, 0.034, 0x141414), (-37.12, 0.022, 0x26302a), (-37.05, 0.03, 0x171615)].into_iter().enumerate() {
        let w = i as f32;
        let line: Vec<V> = (0..=8).map(|k| V(-1.75 + 0.2 * k as f32, y - 0.3 + r + 0.012 * folds(k as f32, w, 4.), z + 0.02 * folds(k as f32 * 0.8, w * 2., 7.))).collect();
        cluster(b, V(-1.7, y - 0.32, z - 0.05), V(-0.1, y - 0.2, z + 0.05), PLASTER, |batch| tube_along(batch, &line, r, (tint, 3.7), 9, false));
    }
}

/// Rails for the wagon, sunk into the floor from the door of the corridor to the hoist.
pub fn rails(b: &mut Builder, from: f32, to: f32) {
    let n = ((to - from) / 3.5).ceil() as i32;
    for side in [-0.31, 0.31] {
        let z = -42. + side;
        for i in 0..n {
            let a = from + (to - from) * i as f32 / n as f32;
            let e = from + (to - from) * (i + 1) as f32 / n as f32;
            cluster(b, V(a, FLOOR, z - 0.07), V(e, FLOOR + 0.004, z + 0.07), PLATE, |batch| {
                let s = side.signum();
                let strip = |batch: &mut Batch, d0: f32, d1: f32, h: f32, c: Tone| {
                    let (p, q) = (z + s * d0, z + s * d1);
                    batch.color(c.0, c.1);
                    batch.normal(0., 1., 0.);
                    batch.quad(V(a, FLOOR + h, p.min(q)), X * (e - a), Z * (q - p).abs());
                };
                strip(batch, -0.05, 0.07, 0.0016, (0x2a251e, 1.));
                strip(batch, 0., 0.052, 0.0034, (0x837c6e, 0.32));
                strip(batch, -0.034, -0.002, 0.0028, (0x0d0b09, 1.3));
            });
        }
    }
}
/// A flat wagon with cast wheels, loaded with what was to be thrown away.
fn wagon(b: &mut Builder) {
    let c = V(3., FLOOR, -42.);
    let mut k = Bench::new(b, c, 0.);
    let iron = Paint(PLATE, 0x4b4033, 0.95);
    for v in [-0.52, 0.52] {
        k.board(V(0., 0.32, v), V(1.8, 0.16, 0.07), 0.008, iron);
    }
    for u in [-0.86, 0.86] {
        k.board(V(u, 0.32, 0.), V(0.07, 0.16, 1.04), 0.008, iron);
    }
    // Planks, one of them broken off.
    for i in 0..9 {
        let u = -0.8 + 0.2 * i as f32;
        let r = k.dice(i);
        let short = if i == 6 { 0.38 } else { 0. };
        k.board(V(u, 0.425, -short * 0.5), V(0.19, 0.045, 1.18 - short), 0.006, Paint(WOOD, [0x44372a, 0x3a3026, 0x4c3e2f][(r * 2.99) as usize], 1.2));
    }
    for u in [-0.5, 0.5] {
        k.drum(V(u, 0.15, -0.42), V(u, 0.15, 0.42), (0.025, 0.025), metal(IRON, 0.9), 10);
        for v in [-0.31, 0.31] {
            let s = if v > 0. { 1. } else { -1. };
            k.drum(V(u, 0.15, v - 0.035), V(u, 0.15, v + 0.035), (0.145, 0.145), metal(0x6a6154, 0.6), 24);
            k.drum(V(u, 0.15, v - s * 0.05), V(u, 0.15, v - s * 0.034), (0.17, 0.17), metal(0x4d4538, 0.8), 24);
            k.drum(V(u, 0.15, v + s * 0.035), V(u, 0.15, v + s * 0.06), (0.05, 0.04), metal(0x4d4538, 0.9), 12);
        }
    }
    // Drawbar.
    k.rod(V(-0.9, 0.3, 0.), V(-1.42, 0.06, 0.05), 0.018, metal(IRON, 0.9));
    let end = k.at(-1.46, 0.05, 0.05);
    cluster(b, end - V(0.08, 0.05, 0.08), end + V(0.08, 0.05, 0.08), PLATE, |batch| ring(batch, end, (X, Z), 0.05, 0.012, (IRON, 0.9), (14, 6)));
}

/// Along the north wall and below the ceiling: steam, water, air.
fn pipework(b: &mut Builder) {
    let z = -55.48;
    let coat = Paint(PLATE, 0x6d685c, 0.7);
    let canvas = plain(0x5f594a, 1.15);
    lagged(b, &[V(-13.4, -2.3, z), V(11.6, -2.3, z)], 0.2, 0.3, coat);
    lagged(b, &[V(-13.4, -1.76, z - 0.04), V(8.2, -1.76, z - 0.04), V(8.2, -0.1, z - 0.04)], 0.13, 0.25, canvas);
    pipe(b, &[V(-13.4, -2.72, z - 0.1), V(11.6, -2.72, z - 0.1)], 0.055, 0.2, metal(0x5a3b26, 1.));
    // Brackets on the wall.
    let mut x = -12.4;
    while x < 11.5 {
        cluster(b, V(x - 0.05, -2.9, -55.8), V(x + 0.05, -1.5, -55.2), PLATE, |batch| {
            let c = (0x453f35, 1.);
            crate_of(batch, V(x - 0.04, -2.95, -55.8), V(x + 0.04, -1.5, -55.785), c);
            for y in [-2.54, -1.92, -2.8] {
                crate_of(batch, V(x - 0.03, y - 0.03, -55.8), V(x + 0.03, y, -55.22), c);
            }
            bar(batch, V(x, -2.94, -55.78), V(x, -2.57, -55.26), X, (0.05, 0.012), c);
            // Straps over the pipes.
            ring(batch, V(x, -2.3, z), (Y, Z), 0.208, 0.007, c, (20, 5));
            ring(batch, V(x, -1.76, z - 0.04), (Y, Z), 0.138, 0.007, c, (18, 5));
        });
        x += 3.05;
    }
    // Two pumps, their pressure pipes, and a valve in each at eye level.
    for (x, tint) in [(-7.8, 0x3c4a50), (-4.7, 0x4c4334)] {
        let up = pump(b, V(x, FLOOR, -55.35), 0., 1.76, tint);
        pipe(b, &[up, V(up.0, -2.46, up.2)], 0.075, 0.1, metal(0x55503f, 0.85));
        cluster(b, V(up.0 - 0.4, up.1 + 0.2, up.2 - 0.3), V(up.0 + 0.4, up.1 + 1.2, up.2 + 0.6), PLATE, |batch| {
            valve(batch, V(up.0, FLOOR + 1.75, up.2), Y, Z, 0.075, (0x4c463a, 0.9), if x < -6. { OXIDE } else { 0x2c4a5a });
            flange(batch, V(up.0, FLOOR + 2.3, up.2), Y, 0.075, (0x4c463a, 0.9));
        });
        // Suction, along the wall and into the floor.
        let s = V(x - 0.88 + 0.12, FLOOR + 0.62, -55.35);
        pipe(b, &[s - X * 0.02, s - X * 0.34, V(s.0 - 0.34, FLOOR, s.2)], 0.095, 0.16, metal(0x4f4a3e, 0.9));
    }
    // From the header over the way to the turbine, and over whoever crawls along the duct.
    lagged(b, &[V(-10.36, -1.76, z - 0.04), V(-10.36, -1.76, UNITS[0].2 - 2.4), V(-10.36, SHAFT + 1.1, UNITS[0].2 - 2.4)], 0.13, 0.3, coat);
    // Below the ceiling, where only the light from the floor reaches: long runs on threaded rods.
    for (z, r, y, paint) in [(-51.9, 0.16, -0.72, canvas), (-52.32, 0.09, -0.66, metal(0x4d4236, 1.)), (-44.6, 0.2, -0.75, coat), (-44.1, 0.07, -0.64, metal(0x5a3b26, 1.)), (-43.9, 0.07, -0.64, metal(0x4a463c, 1.))] {
        // The northern ones end at the shaft in the corner, which has people in it.
        let from = if z > -50. { -16.27 } else { -17.7 };
        pipe(b, &[V(from, y, z), V(11.7, y, z)], r, 0.1, paint);
    }
    let mut x = -16.1;
    while x < 11.5 {
        for (z0, z1, y) in [(-52.45, -51.68, -0.9), (-44.84, -43.78, -0.97)] {
            cluster(b, V(x - 0.02, y - 0.04, z0), V(x + 0.02, -0.1, z1), PLATE, |batch| {
                let c = (0x3c372e, 1.);
                bar(batch, V(x, y - 0.02, z0), V(x, y - 0.02, z1), X, (0.05, 0.04), c);
                for z in [z0 + 0.03, z1 - 0.03] {
                    rod(batch, V(x, y - 0.05, z), V(x, -0.1, z), 0.008, c, 5);
                }
            });
        }
        x += 3.6;
    }
}

/// Two lamps that hang in something nobody else has (`seat` in look_under.rs).
fn small_lamps(b: &mut Builder) {
    // A bent arm at one end of the desk of unit 1, below the eyes of whoever works there.
    let s = Stand::new(V(-5.75, FLOOR, -44.), 90.);
    let to = plan::DESK_LAMP + Y * 0.04;
    let from = to + Y * 0.1;
    let line = curve(&[s.at(-0.5, 1.18, -0.23), s.at(-0.5, 1.6, -0.23), s.at(-0.5, 1.7, -0.13), from + Y * 0.08, from], 0.09);
    let (low, high) = around(s.at(-0.5, 1.18, -0.23), s.at(-0.5, 1.72, 0.02), 0.12);
    trifles(b, low, high, PLATE, |batch| {
        tube_along(batch, &line, 0.008, (0x55513f, 0.7), 8, false);
        rod(batch, s.at(-0.5, 1.18, -0.23), s.at(-0.5, 1.215, -0.23), 0.03, (0x2c2a24, 0.8), 14);
        cone(batch, from, to, (0.03, 0.085), (0x3a4a3c, 0.8), 18);
    });
    trifles(b, low, high, GLOW, |batch| disc(batch, to - Y * 0.001, Y * -1., 0.07, (0xffd9a0, 1.), 16));
    // The two glasses of the work lamp on its tripod, behind their cages: white around the bulb,
    // and duller further out, where only the tin behind it shines.
    let turn = -131f32.to_radians();
    let out = V(turn.sin(), 0., turn.cos());
    let side = cross(Y, out);
    for u in [-0.2525, 0.145] {
        let mid = V(2.55, FLOOR + 1.568, -45.3) + side * u + out * 0.046;
        // They shine forwards. Behind each of them it stays dark.
        let (back, half) = (mid - out * 0.09, V(0.125, 0.085, 0.13));
        b.solids_for_light.push(bake::Solid::new(back - half, back + half, plain(0x161616, 0.8)));
        const N: [i32; 2] = [8, 6];
        trifles(b, mid - V(0.12, 0.08, 0.12), mid + V(0.12, 0.08, 0.12), GLOW, |batch| {
            for k in 0..N[0] * N[1] {
                for (i, j) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    let (s, t) = ((k % N[0] + i) as f32 * 2. / N[0] as f32 - 1., (k / N[0] + j) as f32 * 2. / N[1] as f32 - 1.);
                    let hot = (-(s / 0.62).powi(4) - (t / 0.34).powi(2)).exp();
                    batch.color(mixed(0x9a6a34, 0xfff3dc, hot), 1.);
                    emit(batch, mid + side * (s * 0.1) + Y * (t * 0.064), out);
                }
            }
        });
    }
}

/// Steel cabinets on both sides of the main switch, and the cables that feed them.
fn switchgear(b: &mut Builder) {
    let z = -36.51;
    let kinds = [0, 1, 1, 2, 3, 0, 1, 2, 1, 0];
    for (i, kind) in kinds.into_iter().enumerate() {
        cubicle(b, V(-3.4 + 0.59 * (i as f32 + 0.5), FLOOR, z), 0.59, kind, i as i32);
    }
    for (i, kind) in [1, 0, 2].into_iter().enumerate() {
        cubicle(b, V(4.9 + 0.6 * (i as f32 + 0.5), FLOOR, z), 0.6, kind, 20 + i as i32);
    }
    // A cable ladder above them, and a bundle down into every second one.
    let y = FLOOR + 2.72;
    let (x0, x1) = (-4.7, 11.7);
    for part in 0..4 {
        let (a, e) = (x0 + (x1 - x0) * part as f32 / 4., x0 + (x1 - x0) * (part + 1) as f32 / 4.);
        cluster(b, V(a, y - 0.05, -36.68), V(e, y + 0.05, -36.28), PLATE, |batch| {
            for z in [-36.68, -36.28] {
                crate_of(batch, V(a, y - 0.05, z - 0.01), V(e, y + 0.05, z + 0.01), (0x5b574c, 0.9));
            }
            let n = ((e - a) / 0.3) as i32;
            for i in 0..n {
                let x = a + (e - a) * (i as f32 + 0.5) / n as f32;
                crate_of(batch, V(x - 0.02, y - 0.045, -36.68), V(x + 0.02, y - 0.03, -36.28), (0x5b574c, 0.9));
            }
        });
        cluster(b, V(a, y - 0.03, -36.68), V(e, y + 0.06, -36.28), PLASTER, |batch| {
            for (k, (r, tint)) in [(0.026, 0x171615), (0.03, 0x1b1a19), (0.022, 0x35201a), (0.028, 0x141414), (0.02, 0x2b3230), (0.026, 0x191816)].into_iter().enumerate() {
                let line: Vec<V> = (0..=6)
                    .map(|i| {
                        let x = a + (e - a) * i as f32 / 6.;
                        V(x, y - 0.03 + r, -36.64 + 0.062 * k as f32 + 0.014 * folds(x * 1.3, k as f32 * 2., 1.))
                    })
                    .collect();
                tube_along(batch, &line, r, (tint, 3.7), 7, false);
            }
        });
    }
    let was = std::mem::replace(&mut b.fine, true);
    for (i, x) in [-3.1, -1.95, -0.75, 0.4, 1.6, 2.15, 5.2, 6.4].into_iter().enumerate() {
        for k in 0..3 {
            let u = x + 0.05 * (k as f32 - 1.);
            let r = 0.018 + 0.004 * ((i + k) % 2) as f32;
            pipe(b, &[V(u, y + 0.01, -36.42), V(u, y - 0.06, -36.36), V(u + 0.03, FLOOR + 2.12, -36.42)], r, 0.12, plain([0x171615, 0x1b1a19, 0x35201a][k], 0.7));
        }
    }
    b.fine = was;
}

/// Around the main switch, whose box and lever are drawn by hall.rs because they move: the frame
/// that carries it, the cables that end in it, and what the law wants to hang beside it.
fn main_switch(b: &mut Builder) {
    let at = V(3.6, FLOOR, -36.2);
    let iron = (0x3c3a33, 1.);
    let (low, high) = (V(at.0 - 0.75, FLOOR, -36.5), V(at.0 + 0.75, FLOOR + 2.72, -36.2));
    cluster(b, low, high, PLATE, |batch| {
        for s in [-1., 1.] {
            let x = at.0 + s * 0.64;
            crate_of(batch, V(x - 0.035, FLOOR, -36.32), V(x + 0.035, FLOOR + 2.7, -36.24), iron);
            crate_of(batch, V(x - 0.09, FLOOR, -36.42), V(x + 0.09, FLOOR + 0.014, -36.22), iron);
            bolt(batch, V(x, FLOOR + 0.014, -36.38), Z * -0.2 + Y, 0.014, NUT);
            for h in [0.62, 1.3, 1.98] {
                bolt(batch, V(x, FLOOR + h, -36.32), Z * -1., 0.013, NUT);
            }
        }
        for h in [0.5, 1.93, 2.4] {
            crate_of(batch, V(at.0 - 0.64, FLOOR + h, -36.3), V(at.0 + 0.64, FLOOR + h + 0.05, -36.25), iron);
        }
        // The box in which the cables meet, with a row of glands, and the lock below the lever.
        crate_of(batch, V(at.0 - 0.42, FLOOR + 1.86, -36.36), V(at.0 + 0.22, FLOOR + 2.0, -36.22), (0x47463f, 0.9));
        crate_of(batch, V(at.0 - 0.2, FLOOR + 0.2, -36.36), V(at.0 + 0.24, FLOOR + 0.5, -36.23), (0x4a4a44, 0.85));
        crate_of(batch, V(at.0 - 0.17, FLOOR + 0.23, -36.372), V(at.0 + 0.21, FLOOR + 0.47, -36.36), (0x55554d, 0.8));
        rod(batch, V(at.0 + 0.14, FLOOR + 0.35, -36.37), V(at.0 + 0.14, FLOOR + 0.35, -36.392), 0.016, (0x7a7668, 0.5), 12);
        for i in 0..5 {
            let x = at.0 - 0.34 + 0.12 * i as f32;
            rod(batch, V(x, FLOOR + 1.98, -36.29), V(x, FLOOR + 2.05, -36.29), 0.034, (0x23211d, 0.9), 10);
        }
    });
    let was = std::mem::replace(&mut b.fine, true);
    let y = FLOOR + 2.72;
    for i in 0..5 {
        let (x, r) = (at.0 - 0.34 + 0.12 * i as f32, [0.027, 0.024, 0.027, 0.02, 0.024][i]);
        pipe(b, &[V(x + 0.05, y + 0.01, -36.46), V(x + 0.03, y - 0.1, -36.38), V(x, FLOOR + 2.04, -36.29)], r, 0.16, plain([0x171615, 0x1b1a19, 0x35201a, 0x171615, 0x1b1a19][i], 0.7));
    }
    for x in [-0.08, 0.04, 0.14] {
        pipe(b, &[V(at.0 + x, FLOOR + 0.22, -36.29), V(at.0 + x, FLOOR + 0.05, -36.29), V(at.0 + x * 1.4, FLOOR - 0.02, -36.6)], 0.017, 0.05, plain(0x171615, 0.7));
    }
    // The hook with which one pulls a colleague off a live cable: a pole that does not conduct.
    let (x, z) = (4.6, -36.545);
    cluster(b, V(x - 0.14, FLOOR + 0.4, z - 0.05), V(x + 0.14, FLOOR + 2.3, z + 0.05), PLASTER, |batch| {
        rod(batch, V(x, FLOOR + 0.52, z), V(x, FLOOR + 1.96, z), 0.0155, (0x8a6a1c, 3.6), 10);
        rod(batch, V(x, FLOOR + 0.5, z), V(x, FLOOR + 0.78, z), 0.02, (0x1a1917, 3.8), 10);
        rod(batch, V(x, FLOOR + 0.8, z), V(x, FLOOR + 0.812, z), 0.036, (0x1a1917, 3.8), 14);
        let hook = curve(&[V(x, FLOOR + 1.95, z), V(x, FLOOR + 2.1, z), V(x + 0.12, FLOOR + 2.24, z), V(x + 0.13, FLOOR + 2.02, z), V(x + 0.07, FLOOR + 1.95, z)], 0.09);
        tube_along(batch, &hook, 0.011, (0x8a6a1c, 3.6), 8, false);
    });
    cluster(b, V(x - 0.06, FLOOR + 0.6, z - 0.03), V(x + 0.06, FLOOR + 1.9, z + 0.05), PLATE, |batch| {
        for h in [1.02, 1.78] {
            crate_of(batch, V(x - 0.045, FLOOR + h, z + 0.012), V(x + 0.045, FLOOR + h + 0.03, z + 0.042), iron);
            ring(batch, V(x, FLOOR + h + 0.015, z), (X, Z), 0.021, 0.004, (BARE, 0.8), (12, 5));
        }
    });
    b.fine = was;
    // And a mat of rubber to stand on. One corner has begun to roll up.
    let (mid, way, side) = (V(3.52, FLOOR, -37.42), V(0.998, 0., 0.06), V(-0.06, 0., 0.998));
    cloth(b, (22, 10), Paint(RIBBED, 0x171716, 0.75), false, |t, w| {
        let (u, v) = ((t - 0.5) * 1.75, (0.5 - w) * 0.8);
        let curl = ((t - 0.86) / 0.14).max(0.) * ((0.35 - w) / 0.35).max(0.);
        mid + way * (u - 0.05 * curl) + side * v + Y * (0.011 + 0.07 * curl * curl)
    });
}

/// The walkway along the west wall: gratings on cross beams, held by the wall and by struts.
/// Whoever stands below sees the lamps through its bars, and whoever lies on it sees the guards.
fn catwalk(b: &mut Builder) {
    let (_, low, high) = plan::CATWALK[0];
    let (x0, x1, y) = (low.0, high.0, high.1);
    let steel = metal(0x46382a, 1.);
    let c = (steel.1, steel.2);
    const FIELDS: i32 = 8;
    let z = |i: i32| low.2 + (high.2 - low.2) * i as f32 / FIELDS as f32;
    // The bars let some light through, so the shadow has gaps.
    for i in 0..FIELDS {
        b.solids_for_light.push(bake::Solid::new(V(x0, y - 0.075, z(i) + 0.22), V(x1, y - 0.055, z(i + 1) - 0.22), steel));
    }
    let was = std::mem::replace(&mut b.fine, false);
    profile(b, V(x1 - 0.04, y - 0.12, low.2), V(x1 - 0.04, y - 0.12, high.2), Y, (0.08, 0.2), steel);
    b.solids_for_light.pop();
    cluster(b, V(x0, y - 0.12, low.2), V(x0 + 0.08, y - 0.03, high.2), PLATE, |batch| {
        bar(batch, V(x0 + 0.006, y - 0.08, low.2), V(x0 + 0.006, y - 0.08, high.2), Y, (0.08, 0.012), c);
        bar(batch, V(x0 + 0.04, y - 0.046, low.2), V(x0 + 0.04, y - 0.046, high.2), X, (0.08, 0.012), c);
    });
    for i in 0..=FIELDS {
        let at = z(i).clamp(low.2 + 0.04, high.2 - 0.04);
        profile(b, V(x0, y - 0.105, at), V(x1 - 0.05, y - 0.105, at), Y, (0.07, 0.12), steel);
        b.solids_for_light.pop();
        if i % 2 == 1 {
            // A strut of angle steel, and the plate that holds it to the wall.
            let (foot, head) = (V(x0 + 0.03, y - 0.92, at), V(x0 + 1.42, y - 0.17, at));
            cluster(b, V(x0, y - 1.1, at - 0.09), V(x0 + 1.5, y - 0.15, at + 0.09), PLATE, |batch| {
                bar(batch, foot, head, Z, (0.06, 0.008), c);
                bar(batch, foot + V(0., 0.02, 0.026), head + V(0., 0.02, 0.026), Y, (0.055, 0.008), c);
                crate_of(batch, V(x0, y - 1.06, at - 0.08), V(x0 + 0.014, y - 0.8, at + 0.08), c);
                for (h, s) in [(-1.02, -1.), (-1.02, 1.), (-0.84, -1.), (-0.84, 1.)] {
                    bolt(batch, V(x0 + 0.014, y + h, at + s * 0.055), X, 0.013, NUT);
                }
                crate_of(batch, V(x0 + 1.3, y - 0.24, at - 0.006), V(x0 + 1.5, y - 0.11, at + 0.006), c);
            });
        }
    }
    for i in 0..FIELDS {
        // One panel has been changed and is still bright, another is a plate with a pattern.
        if i == 3 {
            b.slab(V(x0 + 0.05, y - 0.012, z(i) + 0.006), V(x1 - 0.03, y, z(i + 1) - 0.006), Paint(TREAD, 0x34332f, 0.95));
        } else {
            grating(b, [x0 + 0.05, x1 - 0.03, z(i) + 0.006, z(i + 1) - 0.006], y, false, if i == 5 { 0x5f5c52 } else { 0x453d31 });
        }
    }
    railing(b, &[V(x1 - 0.03, y, high.2 - 0.03), V(x1 - 0.03, y, low.2 + 0.05)], 1.1, steel);
    // Cables have been pulled along below it, from strap to strap.
    b.fine = true;
    for i in 0..FIELDS {
        let (a, e) = (z(i), z(i + 1));
        cables(b, V(x1 - 0.2, y - 0.19, a), V(x1 - 0.2, y - 0.19, e), 0.02 + 0.03 * (i % 3) as f32, 3, 0.012, 0x171615);
    }
    b.fine = was;
    // Two pipes along the wall, at the height where one wants to hold on.
    for (h, r, paint) in [(1.42, 0.05, metal(0x59402c, 1.)), (1.24, 0.035, metal(0x4a463c, 1.))] {
        pipe(b, &[V(x0 + 0.1, y + h, low.2 + 0.05), V(x0 + 0.1, y + h, high.2 - 0.3), V(x0 + 0.1, FLOOR + 1.9 - h, high.2 - 0.3 - 0.0001), V(x0 + 0.0, FLOOR + 1.9 - h, high.2 - 0.3)], r, 0.12, paint);
    }
    for i in 0..=FIELDS {
        let at = (z(i) + 0.4).min(high.2 - 0.5);
        cluster(b, V(x0, y + 1.1, at - 0.03), V(x0 + 0.2, y + 1.5, at + 0.03), PLATE, |batch| {
            crate_of(batch, V(x0, y + 1.14, at - 0.022), V(x0 + 0.012, y + 1.52, at + 0.022), c);
            for (h, r) in [(1.42, 0.054), (1.24, 0.039)] {
                ring(batch, V(x0 + 0.1, y + h, at), (X, Y), r, 0.006, c, (16, 5));
                crate_of(batch, V(x0, y + h - 0.005, at - 0.015), V(x0 + 0.05, y + h + 0.005, at + 0.015), c);
            }
        });
    }
    // A bed of cardboard, a jacket for a pillow, and another one over the rail to dry.
    for (k, (mid, turn, size, tint)) in [(V(-17.12, y, -54.1), 88., V(0.86, 0., 1.5), 0x594a35), (V(-17.0, y + 0.007, -53.35), 97., V(0.7, 0., 0.62), 0x4d402e)].into_iter().enumerate() {
        let s = Stand::new(mid, turn);
        cloth(b, (10, 10), dull(tint), false, |t, w| {
            let (u, v) = ((t - 0.5) * size.2, (w - 0.5) * size.0);
            s.at(u, 0.006 + 0.012 * (folds(u * 3., v * 4., 3. + k as f32) + 0.6).max(0.) + 0.03 * ((t - 0.9) / 0.1).max(0.), -v)
        });
    }
    let (rail, top) = (x1 - 0.03, y + 1.1 + 0.02);
    cloth(b, (16, 12), plain(0x353a35, 1.1), true, |t, w| {
        // Over the rail from the inside to the outside, the longer half in front.
        let d = (t - 0.4) * 1.15;
        let drop = (d.abs() - 0.03).max(0.);
        let wide = 0.56 * (1. - 0.22 * drop) + 0.05 * (drop * 6.).sin();
        let fold = 0.018 * folds(w * 7., drop * 3., 5.) * (drop * 5.).min(1.);
        V(rail + d.signum() * (0.03 * (d.abs() / 0.03).min(1.) + 0.012 * drop) + fold, top + 0.012 - drop, -49.0 + (w - 0.5) * wide)
    });
}

/// One cabinet: 0 has dials and lamps on its door, 1 is a stack of drawers with a breaker in
/// each, 2 is a plain door with slots, 3 stands open.
fn cubicle(b: &mut Builder, foot: V, wide: f32, kind: i32, seed: i32) {
    let luck = |i: i32| chance((seed * 41 + i * 5 + 11) as u32);
    // Some doors come from other cabinets.
    let tint = if luck(0) < 0.18 { 0x3e4a50 } else if luck(0) < 0.3 { 0x54503f } else { 0x434a42 };
    let coat = plain(tint, 0.72);
    let mut k = Bench::new(b, foot, 180.);
    let w = wide - 0.008;
    k.board(V(0., 0.05, -0.01), V(w - 0.02, 0.1, 0.54), 0.004, Paint(PLATE, 0x1b1a17, 1.));
    if kind == 3 {
        // Only walls, a back and a top.
        for u in [-w * 0.5 + 0.012, w * 0.5 - 0.012] {
            k.board(V(u, 1.1, -0.01), V(0.024, 2.0, 0.58), 0.004, coat);
        }
        k.board(V(0., 1.1, -0.28), V(w, 2., 0.02), 0.004, plain(0x6a675a, 0.9));
        k.board(V(0., 2.09, -0.01), V(w, 0.03, 0.58), 0.004, coat);
        inside(&mut k, w);
        let mut door = k.part(V(w * 0.5, 0., 0.28), 102., 0.);
        door.board(V(-w * 0.5, 1.09, 0.01), V(w - 0.03, 1.9, 0.02), 0.005, coat);
        return;
    }
    k.board(V(0., 1.1, -0.02), V(w, 2., 0.58), 0.008, coat);
    k.b.fine = true;
    let face = 0.272;
    let iron = metal(BARE, 0.6);
    match kind {
        1 => {
            for i in 0..4 {
                let h = 0.33 + 0.46 * i as f32;
                k.board(V(0., h, face + 0.008), V(w - 0.04, 0.44, 0.02), 0.005, plain(tint, 0.68 + 0.12 * luck(i)));
                // Window, lever, lamp, label.
                k.board(V(-0.11, h + 0.08, face + 0.019), V(0.2, 0.15, 0.006), 0.003, plain(0x121514, 0.2));
                let mut lever = k.part(V(0.14, h + 0.02, face + 0.02), 0., 0.);
                lever.drum(O, V(0., 0., 0.02), (0.045, 0.04), plain(0x8a6d14, 0.8), 16);
                let on = luck(i + 9) < 0.72;
                let (u, v) = if on { (0.016, 0.09) } else { (0.09, 0.016) };
                lever.board(V(0., 0., 0.034), V(u, v, 0.022), 0.005, plain(if on { 0x6e1f16 } else { 0x1b1a18 }, 0.6));
                k.drum(V(0.2, h + 0.15, face + 0.016), V(0.2, h + 0.15, face + 0.028), (0.013, 0.01), if on { Paint(GLOW, 0xff5a34, 1.) } else { Paint(GLOW, 0x56c878, 1.) }, 10);
                k.board(V(0.02, h - 0.13, face + 0.019), V(0.24, 0.04, 0.003), 0.001, plain(0x8a8672, 0.8));
                k.board(V(-0.02, h - 0.075, face + 0.03), V(0.3, 0.016, 0.022), 0.006, iron);
            }
        }
        0 => {
            k.board(V(0., 1.1, face + 0.006), V(w - 0.05, 1.9, 0.018), 0.006, coat);
            for (u, h) in [(-0.12, 1.72), (0.12, 1.72)] {
                k.board(V(u, h, face + 0.02), V(0.16, 0.16, 0.03), 0.006, plain(0x1c1c1a, 0.6));
                k.board(V(u, h + 0.008, face + 0.036), V(0.13, 0.12, 0.003), 0.001, plain(0x827b62, 0.7));
                let a = -0.7 + 1.4 * luck(3 + (u > 0.) as i32);
                let (s, c) = f32::sin_cos(a);
                k.rod(V(u, h - 0.045, face + 0.039), V(u + 0.085 * s, h - 0.045 + 0.085 * c, face + 0.039), 0.0018, plain(0x14130f, 0.8));
            }
            for i in 0..4 {
                let u = -0.165 + 0.11 * i as f32;
                let lit = [0x56c878, 0xff5a34, 0xffb347, 0x56c878][(luck(20 + i) * 3.99) as usize];
                k.drum(V(u, 1.5, face + 0.014), V(u, 1.5, face + 0.026), (0.021, 0.019), metal(0x2a2824, 0.6), 14);
                k.drum(V(u, 1.5, face + 0.024), V(u, 1.5, face + 0.036), (0.014, 0.008), if luck(30 + i) < 0.6 { Paint(GLOW, lit, 1.) } else { plain(0x33271a, 0.4) }, 12);
                k.drum(V(u, 1.38, face + 0.014), V(u, 1.38, face + 0.03), (0.02, 0.017), plain(0x171614, 0.5), 14);
                k.board(V(u, 1.38, face + 0.037), V(0.009, 0.034, 0.014), 0.003, plain(0x171614, 0.5));
                k.board(V(u, 1.44, face + 0.0165), V(0.07, 0.018, 0.002), 0.001, plain(0x8a8672, 0.8));
            }
            slots(&mut k, 0.62, face + 0.016);
            k.board(V(0.2, 1.05, face + 0.03), V(0.022, 0.14, 0.03), 0.008, iron);
        }
        _ => {
            k.board(V(0., 1.1, face + 0.006), V(w - 0.05, 1.9, 0.018), 0.006, coat);
            slots(&mut k, 0.45, face + 0.016);
            slots(&mut k, 1.72, face + 0.016);
            // A yellow triangle that means it.
            let p = k.at(0., 1.3, face + 0.0175);
            let (right, out) = (k.way(1., 0., 0.), k.way(0., 0., 1.));
            cluster(k.b, p - V(0.12, 0.1, 0.02), p + V(0.12, 0.12, 0.02), PLASTER, |batch| {
                for (r, c, d) in [(0.115, 0x15130f, 0.), (0.09, 0x8f7419, 0.0008)] {
                    batch.color(c, 3.8);
                    let q = p + out * d;
                    for q in [q + Y * r, q - Y * (r * 0.5) - right * (r * 0.87), q - Y * (r * 0.5), q - Y * (r * 0.5) + right * (r * 0.87)] {
                        emit(batch, q, out);
                    }
                }
                // The bolt in it.
                for (a, z) in [((0.012, 0.045), (-0.014, 0.004)), ((-0.014, 0.004), (0.012, 0.008)), ((0.012, 0.008), (-0.008, -0.032))] {
                    let at = |(u, h): (f32, f32)| p + right * u + Y * h + out * 0.0016;
                    bar(batch, at(a), at(z), cross(out, (at(z) - at(a)).unit()), (0.011, 0.0004), (0x15130f, 3.8));
                }
            });
            k.board(V(0.21, 1.05, face + 0.03), V(0.022, 0.16, 0.03), 0.008, iron);
        }
    }
    // One stripe through all of them, so that nobody has to think about which way it flows.
    k.board(V(0., 2.02, face + 0.017), V(w, 0.03, 0.002), 0.001, plain(0x6b2318, 0.8));
    k.b.fine = false;
}
/// A field of slots in sheet metal, to let the heat out.
fn slots(k: &mut Bench, h: f32, v: f32) {
    let (p, right, out) = (k.at(0., h, v), k.way(1., 0., 0.), k.way(0., 0., 1.));
    cluster(k.b, p - V(0.18, 0.12, 0.02), p + V(0.18, 0.12, 0.02), PLATE, |batch| {
        for i in 0..7 {
            let q = p + Y * (-0.105 + 0.035 * i as f32);
            block(batch, q, [right * 0.16, Y * 0.005, out * 0.001], (0x0d0c0a, 1.3));
            block(batch, q + Y * 0.0085 + out * 0.004, [right * 0.165, Y * 0.003 + out * 0.004, out * 0.002 - Y * 0.001], (0x4a5148, 0.8));
        }
    });
}
/// What a cabinet looks like inside: rows of relays, and far too many wires.
fn inside(k: &mut Bench, w: f32) {
    k.b.fine = true;
    for (row, h) in [1.85_f32, 1.52, 1.2, 0.86, 0.5].into_iter().enumerate() {
        k.board(V(0., h, -0.255), V(w - 0.1, 0.035, 0.02), 0.002, metal(0x7d7a70, 0.6));
        let n = [7, 5, 6, 8, 4][row];
        for i in 0..n {
            let u = (-0.5 + (i as f32 + 0.5) / n as f32) * (w - 0.14);
            let r = k.dice(row as i32 * 10 + i);
            if r < 0.14 {
                continue;
            }
            let tall = 0.09 + 0.07 * k.dice(row as i32);
            k.board(V(u, h, -0.2), V((w - 0.14) / n as f32 - 0.012, tall, 0.09), 0.004, plain([0x1a1a19, 0x24272a, 0x6e6a5c][(r * 2.99) as usize], 0.6));
        }
    }
    let s = [k.at(-0.2, 0.3, -0.15), k.at(0.2, 1.95, -0.1)];
    let (low, high) = (V(s[0].0.min(s[1].0), s[0].1, s[0].2.min(s[1].2)), V(s[0].0.max(s[1].0), s[1].1, s[0].2.max(s[1].2)));
    let lines: Vec<(Vec<V>, u32)> = (0..16)
        .map(|i| {
            let r = |j: i32| k.dice(300 + i * 7 + j);
            let (u, h) = (-0.2 + 0.4 * r(0), 1.75 - 0.32 * (i % 4) as f32);
            let u2 = -0.2 + 0.4 * r(1);
            let deep = -0.14 + 0.06 * r(2);
            let line = vec![k.at(u, h, -0.17), k.at(u, h - 0.05, deep), k.at((u + u2) * 0.5, h - 0.17 - 0.1 * r(3), deep + 0.03), k.at(u2, h - 0.26, deep), k.at(u2, h - 0.3, -0.17)];
            (curve(&line, 0.05), [0x5a1c14, 0x16202e, 0x141414, 0x6a5a1c, 0x2b3a24][(r(4) * 4.99) as usize])
        })
        .collect();
    cluster(k.b, low, high, PLASTER, |batch| {
        for (line, tint) in &lines {
            tube_along(batch, line, 0.0045, (*tint, 3.7), 5, false);
        }
    });
    k.b.fine = false;
}

/// The bench below the tools. Behind every tool somebody has painted its shape, so that one
/// sees which ones are missing.
fn workbench(b: &mut Builder) {
    let c = V(-12.3, FLOOR, -36.575);
    let mut k = Bench::new(b, c, 180.);
    for (i, v) in [-0.25, 0., 0.25].into_iter().enumerate() {
        k.board(V(0.004 * i as f32, 0.885, v), V(3.2, 0.07, 0.245), 0.012, Paint(WOOD, [0x3c2f22, 0x423426, 0x382c21][i], 0.95));
    }
    let iron = Paint(PLATE, 0x424a41, 0.95);
    for u in [-1.5, -0.45, 1.5] {
        for v in [-0.3, 0.3] {
            k.board(V(u, 0.425, v), V(0.06, 0.85, 0.06), 0.006, iron);
        }
        k.board(V(u, 0.82, 0.), V(0.05, 0.05, 0.6), 0.004, iron);
        k.board(V(u, 0.2, 0.), V(0.05, 0.05, 0.6), 0.004, iron);
    }
    k.board(V(-0.98, 0.235, 0.), V(1.0, 0.02, 0.6), 0.004, iron);
    k.board(V(0.52, 0.235, 0.), V(1.9, 0.02, 0.6), 0.004, iron);
    // A block of drawers. The third does not shut any more.
    k.board(V(-0.98, 0.55, -0.02), V(0.98, 0.58, 0.58), 0.008, iron);
    for i in 0..4 {
        let out = if i == 2 { 0.09 } else { 0. };
        let h = 0.33 + 0.145 * i as f32;
        k.board(V(-0.98, h, 0.275 + out), V(0.94, 0.135, 0.02), 0.005, plain(0x3f473e, 0.8));
        k.board(V(-0.98, h + 0.02, 0.295 + out), V(0.3, 0.016, 0.022), 0.006, metal(BARE, 0.6));
    }
    // Boxes and tins on the shelf below.
    for (i, (u, w, h, d, tint)) in [(0.02, 0.34, 0.22, 0.4, 0x4a3a28), (0.45, 0.28, 0.3, 0.3, 0x3a4248), (0.8, 0.3, 0.16, 0.36, 0x57492f), (1.18, 0.36, 0.26, 0.42, 0x443126)].into_iter().enumerate() {
        let mut box_of = k.part(V(u, 0.245, 0.03), -6. + 5. * i as f32, 0.);
        box_of.board(V(0., h * 0.5, 0.), V(w, h, d), 0.008, plain(tint, 1.05));
    }
    // The board on the wall, with outlines.
    let back = -0.369;
    k.board(V(0.02, 1.72, back - 0.003), V(3.0, 1.12, 0.006), 0.002, plain(0x39443a, 0.95));
    for u in [-1.49, 1.53] {
        k.board(V(u, 1.72, back - 0.01), V(0.04, 1.16, 0.045), 0.004, Paint(WOOD, 0x3a2d21, 1.));
    }
    k.b.fine = true;
    let shape = plain(0x1b211c, 1.05);
    // (along the wall, height, wide, tall): what belongs here.
    for (x, h, w, t) in [
        (-13.5, 1.75, 0.1, 0.42), (-13.25, 1.82, 0.09, 0.27), (-13.0, 1.78, 0.12, 0.32), (-12.5, 1.98, 0.52, 0.13), (-12.45, 1.7, 0.64, 0.17), (-11.95, 1.72, 0.17, 0.82), (-11.65, 1.8, 0.1, 0.58),
        (-11.3, 1.7, 0.2, 1.0), (-12.85, 2.12, 0.16, 0.1), (-13.1, 1.4, 0.3, 0.06), (-12.6, 1.42, 0.34, 0.07), (-12.2, 1.45, 0.06, 0.26), (-11.0, 1.8, 0.08, 0.6),
    ] {
        k.board(V(c.0 - x, h, back + 0.0005), V(w, t, 0.002), 0.001, shape);
        // Two nails that hold it.
        for s in [-0.3, 0.3] {
            k.rod(V(c.0 - x + s * w * 0.6, h + t * 0.36, back), V(c.0 - x + s * w * 0.6, h + t * 0.36 + 0.01, back + 0.045), 0.0025, metal(BARE, 0.6));
        }
    }
    k.b.fine = false;
}

/// The foreman's cabin: posts, sills, a corrugated roof, a door that stands open, and inside
/// it everything he did not have to walk for.
fn cabin(b: &mut Builder) {
    let (low, high) = CABIN;
    let (x0, x1, z0, z1) = (low.0 + 0.04, high.0, low.2 + 0.04, high.2 - 0.04);
    let coat = (0x3c4640, 0.85);
    let (sill, head, top) = (FLOOR + 1., FLOOR + 2.12, high.1 - 0.08);
    // Posts and rails of square tube, a little thicker than the walls.
    let post = |b: &mut Builder, x: f32, z: f32, w: f32| {
        cluster(b, V(x - w, FLOOR, z - w), V(x + w, top, z + w), PLATE, |batch| crate_of(batch, V(x - w, FLOOR, z - w), V(x + w, top, z + w), coat));
    };
    for (x, z) in [(x0, z0), (x0, z1), (x0, -48.27), (x0, -48.63), (x0, -51.27), (x1 - 0.06, z0), (x1 - 0.06, z1)] {
        post(b, x, z, 0.055);
    }
    let rail = |b: &mut Builder, a: V, z: V, deep: f32| {
        let side = if (a.0 - z.0).abs() > (a.2 - z.2).abs() { Z } else { X };
        let half = side * deep + Y * 0.028;
        cluster(b, a - half, z + half, PLATE, |batch| crate_of(batch, a - half, z + half, coat));
    };
    for y in [sill - 0.03, head + 0.03] {
        rail(b, V(x0, y, -51.4), V(x0, y, -48.6), 0.065);
        rail(b, V(x0 + 0.04, y, z0), V(x1, y, z0), 0.065);
        rail(b, V(x0 + 0.04, y, z1), V(x1, y, z1), 0.065);
    }
    rail(b, V(x0, FLOOR + 2.13, -48.3), V(x0, FLOOR + 2.13, -47.), 0.065);
    // Bars between the panes.
    for z in [-50.82, -49.95, -49.08] {
        cluster(b, V(x0 - 0.05, sill, z - 0.018), V(x0 + 0.05, head, z + 0.018), PLATE, |batch| crate_of(batch, V(x0 - 0.05, sill, z - 0.018), V(x0 + 0.05, head, z + 0.018), coat));
    }
    for x in [9.3, 10., 10.7] {
        for z in [z0, z1] {
            cluster(b, V(x - 0.018, sill, z - 0.05), V(x + 0.018, head, z + 0.05), PLATE, |batch| crate_of(batch, V(x - 0.018, sill, z - 0.05), V(x + 0.018, head, z + 0.05), coat));
        }
    }
    // Sheet metal below the windows, pressed into ribs and dented by carts.
    let ribs = |b: &mut Builder, a: V, z: V, out: V| {
        let n = ((z - a).len() / 0.19) as i32;
        let along = (z - a).unit();
        cluster(b, a, z + Y * 0.9, PLATE, |batch| {
            for i in 0..n {
                let p = a + along * (0.1 + 0.19 * i as f32) + Y * 0.47;
                block(batch, p + out * 0.006, [along * 0.05, Y * 0.4, out * 0.008], (0x39433d, 0.9));
            }
            block(batch, a.mix(z, 0.5) + Y * 0.05 + out * 0.006, [(z - a) * 0.5, Y * 0.05, out * 0.01], (0x1d1f1c, 1.));
        });
    };
    ribs(b, V(x0 - 0.04, FLOOR, -51.35), V(x0 - 0.04, FLOOR, -48.65), X * -1.);
    ribs(b, V(x0, FLOOR, z0 - 0.04), V(x1, FLOOR, z0 - 0.04), Z * -1.);
    ribs(b, V(x0, FLOOR, z1 + 0.04), V(x1, FLOOR, z1 + 0.04), Z);
    // The roof: corrugated sheet with a gutter around it.
    b.slab(V(low.0 - 0.06, high.1 - 0.07, low.2 - 0.06), V(high.0, high.1 - 0.012, high.2 + 0.06), Paint(PLATE, 0x2f332f, 1.));
    let n = 24;
    let (rz0, rz1) = (low.2 - 0.12, high.2 + 0.12);
    cluster(b, V(low.0 - 0.12, high.1 - 0.02, rz0), V(high.0, high.1 + 0.012, rz1), PLATE, |batch| {
        for i in 0..n {
            let z = rz0 + (rz1 - rz0) * (i as f32 + 0.5) / n as f32;
            rod(batch, V(low.0 - 0.12, high.1 - 0.012, z), V(high.0, high.1 - 0.012, z), 0.034, (0x5a4a3c, 1.), 8);
        }
    });
    for (a, z) in [(V(low.0 - 0.1, high.1 - 0.05, rz0), V(low.0 - 0.1, high.1 - 0.05, rz1)), (V(low.0 - 0.1, high.1 - 0.05, rz0), V(high.0, high.1 - 0.05, rz0)), (V(low.0 - 0.1, high.1 - 0.05, rz1), V(high.0, high.1 - 0.05, rz1))] {
        rail(b, a, z, 0.02);
    }
    // The door leaf, folded back against the inside of the wall.
    let mut k = Bench::new(b, V(x0 + 0.06, FLOOR, -47.16), 0.);
    k.board(V(0.46, 1.04, 0.), V(0.92, 2.06, 0.04), 0.008, plain(0x3d4741, 0.8));
    k.board(V(0.84, 1.05, -0.035), V(0.03, 0.14, 0.04), 0.01, metal(BARE, 0.5));
    comforts(b);
    // Shelf with binders, hooks with keys.
    let mut k = Bench::new(b, V(x1, FLOOR, -50.3), -90.);
    k.board(V(0., 1.45, 0.14), V(1.3, 0.03, 0.28), 0.006, Paint(WOOD, 0x3f3226, 1.));
    k.b.fine = true;
    for i in 0..11 {
        let r = k.dice(i);
        let tint = [0x2b2f38, 0x4a2a20, 0x3a4234, 0x57513e, 0x1c1d1f][(r * 4.99) as usize];
        let lean = if i == 7 { 14. } else { 0. };
        let mut one = k.part(V(-0.56 + 0.085 * i as f32, 1.466, 0.13), 0., 0.);
        if lean > 0. {
            continue;
        }
        one.board(V(0., 0.15, 0.), V(0.07, 0.3, 0.22), 0.004, plain(tint, 0.9));
        one.board(V(0., 0.17, 0.1115), V(0.045, 0.09, 0.002), 0.001, plain(0x8d8872, 1.));
    }
    k.board(V(0.05, 1.05, 0.012), V(0.5, 0.36, 0.02), 0.004, Paint(WOOD, 0x4a3b2b, 1.));
    for i in 0..12 {
        let (u, h) = (-0.15 + 0.08 * (i % 6) as f32, 1.15 - 0.15 * (i / 6) as f32);
        k.rod(V(u, h, 0.02), V(u, h + 0.004, 0.045), 0.002, metal(BARE, 0.5));
        if k.dice(60 + i) < 0.7 {
            k.board(V(u, h - 0.045, 0.036), V(0.022, 0.07, 0.003), 0.001, metal([0x7a6231, 0x85827a][(i % 2) as usize], 0.4));
        }
    }
    k.b.fine = false;
}

/// What makes a cabin of steel into the place where somebody spends his nights.
fn comforts(b: &mut Builder) {
    // Linoleum, worn down to the concrete between the door, the desk and the kettle.
    let at = |x: f32, z: f32| V(x, 0., z);
    let lino = Paint(PLASTER, 0x2c3731, 0.4);
    worn(b, [8.38, 11.78, -51.34, -47.08], FLOOR, 0.34, &[(at(8.3, -47.8), at(9.9, -48.9), 0.55), (at(9.9, -48.9), at(9.95, -50.2), 0.6), (at(9.9, -48.9), at(11.1, -48.3), 0.4)], 21., lino);
    floor_line(b, V(10.08, FLOOR, -51.3), V(10.08, FLOOR, -47.1), 0.012, 0.12, 0x15130f);
    // A radiator below the window. It is the only warm thing in here, and it ticks.
    let iron = (0x5c5a4e, 0.75);
    let (x0, z) = (9.72, -51.22);
    let n = 11;
    b.solids_for_light.push(bake::Solid::new(V(x0, FLOOR + 0.12, z - 0.05), V(x0 + 0.075 * n as f32, FLOOR + 0.68, z + 0.05), plain(iron.0, iron.1)));
    cluster(b, V(x0 - 0.05, FLOOR, z - 0.09), V(x0 + 0.075 * n as f32 + 0.05, FLOOR + 0.72, z + 0.09), PLASTER, |batch| {
        let c = (iron.0, 3. + iron.1);
        for i in 0..n {
            let x = x0 + 0.075 * (i as f32 + 0.5);
            for d in [-0.052, 0.052] {
                rod(batch, V(x, FLOOR + 0.13, z + d), V(x, FLOOR + 0.68, z + d), 0.024, c, 9);
            }
            for h in [0.155, 0.655] {
                rod(batch, V(x, FLOOR + h, z - 0.06), V(x, FLOOR + h, z + 0.06), 0.027, c, 9);
            }
            if i % 5 == 0 {
                rod(batch, V(x, FLOOR, z), V(x, FLOOR + 0.14, z), 0.018, c, 7);
            }
        }
        for h in [0.17, 0.64] {
            rod(batch, V(x0 - 0.02, FLOOR + h, z), V(x0 + 0.075 * n as f32 + 0.02, FLOOR + h, z), 0.017, c, 8);
        }
    });
    let copper = metal(0x6a4a30, 0.7);
    pipe(b, &[V(x0 + 0.84, FLOOR + 0.64, z), V(x0 + 1.06, FLOOR + 0.64, z), V(x0 + 1.06, FLOOR, z)], 0.0125, 0.05, copper);
    pipe(b, &[V(x0 + 0.84, FLOOR + 0.17, z), V(x0 + 0.98, FLOOR + 0.17, z), V(x0 + 0.98, FLOOR, z)], 0.0125, 0.05, copper);
    // A tea towel dries on it.
    cloth(b, (12, 5), plain(0x5e5747, 1.1), true, |t, w| {
        let d = (t - 0.45) * 0.62;
        let drop = (d.abs() - 0.08).max(0.);
        V(x0 + 0.3 + 0.34 * w + 0.01 * folds(t * 6., w * 3., 2.), FLOOR + 0.697 - drop + 0.006 * folds(t * 8., w * 5., 4.), z + d.signum() * d.abs().min(0.08) * 1.12)
    });
    // Two coats on nails, and a calendar on which somebody counts his nights.
    let wall = 11.8;
    cluster(b, V(wall - 0.1, FLOOR + 1.7, -47.62), V(wall, FLOOR + 1.82, -47.1), PLATE, |batch| {
        crate_of(batch, V(wall - 0.018, FLOOR + 1.72, -47.6), V(wall, FLOOR + 1.8, -47.12), (0x3b3026, 1.));
        for z in [-47.5, -47.24] {
            tube_along(batch, &curve(&[V(wall - 0.01, FLOOR + 1.75, z), V(wall - 0.07, FLOOR + 1.735, z), V(wall - 0.08, FLOOR + 1.78, z)], 0.02), 0.004, (BARE, 0.6), 6, false);
        }
    });
    super::works::coat_on_hook(b, V(wall - 0.055, FLOOR + 1.75, -47.5), Z, X * -1., 0.98, 0x33372f, 3.);
    super::works::coat_on_hook(b, V(wall - 0.055, FLOOR + 1.75, -47.24), Z, X * -1., 0.86, 0x4a4438, 8.);
    let (z0, y0) = (-49.06, FLOOR + 1.36);
    relief(b, (V(wall - 0.004, y0, z0), Z * 0.3, Y * 0.44), X * -1., PLASTER, |batch| {
        let on = |u: f32, h: f32, lift: f32| V(wall - 0.004 - lift, y0 + h, z0 + u);
        let mut sheet = |u0: f32, u1: f32, h0: f32, h1: f32, lift: f32, tint: u32| {
            batch.color(tint, 4.);
            for (u, h) in [(u0, h0), (u1, h0), (u1, h1), (u0, h1)] {
                emit(batch, on(u, h, lift), X * -1.);
            }
        };
        sheet(0., 0.3, 0., 0.44, 0., 0x7d7663);
        // A picture of a coast that nobody here has seen, in bands.
        for (h0, h1, tint) in [(0.24, 0.28, 0x4a4632), (0.28, 0.325, 0x24393f), (0.325, 0.36, 0x41575a), (0.36, 0.43, 0x7d6a50)] {
            sheet(0.012, 0.288, h0, h1, 0.0012, tint);
        }
        for day in 0..31 {
            let (i, j) = ((day + 2) % 7, (day + 2) / 7);
            let (u, h) = (0.262 - 0.0385 * i as f32, 0.2 - 0.038 * j as f32);
            sheet(u, u + 0.03, h - 0.03, h, 0.0012, 0x8d8673);
            sheet(u + 0.02, u + 0.026, h - 0.012, h - 0.004, 0.002, 0x2a2822);
            if day < 23 {
                // Crossed out, with a pencil that gets shorter.
                sheet(u + 0.003, u + 0.027, h - 0.0175, h - 0.0145, 0.0024, 0x5b2019);
            }
        }
    });
}

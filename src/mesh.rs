//! Shapes for the older, simple people and their gear, and tools the newer code still uses:
//! [`tube`], [`oval`], [`milled`] for a block with bevelled edges, [`cross`] and [`emit`].
//!
//! Without the asset files (or with --procedural) everybody is drawn from these parts.
use super::*;
use std::f32::consts::TAU;
pub(super) fn cross(a: V, b: V) -> V {
    V(
        a.1 * b.2 - a.2 * b.1,
        a.2 * b.0 - a.0 * b.2,
        a.0 * b.1 - a.1 * b.0,
    )
}
pub(super) fn emit(batch: &mut Batch, p: V, n: V) {
    batch.normal(n.0, n.1, n.2);
    batch.vertex(p)
}
/// Tapered segments with bevel rings at each end, in metres.
pub(super) fn tube(batch: &mut Batch, a: V, b: V, r: f32, end: f32, c: u32, count: usize) {
    // Up close a drum of twelve sides is a polygon. So there are at least as many as it takes to
    // stay within half a millimetre of a circle. Four are meant that way: a bar or a square plate.
    let count = if count > 4 { count.max(((r.max(end).sqrt() * 90.) as usize).min(40)) } else { count };
    prism(batch, a, b, r, end, c, count)
}
/// The same with exactly as many sides as asked for, and in any measure: the launcher is made
/// in millimetres. Caps share the ring positions.
pub(super) fn prism(batch: &mut Batch, a: V, b: V, r: f32, end: f32, c: u32, count: usize) {
    let d = (b - a).unit();
    let u = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
    let v = cross(d, u);
    let h = (b - a).len();
    let l = (h * 0.2).min(r.min(end) * 0.24);
    let profile = [
        (0., 0., -1.),
        (0., r - l, -1.),
        (l, r, 0.),
        (h - l, end, 0.),
        (h, end - l, 1.),
        (h, 0., 1.),
    ];
    batch.color(c, 1.);
    let radial = |i: usize| {
        let t = TAU * i as f32 / count as f32;
        u * t.cos() + v * t.sin()
    };
    for i in 0..count {
        let x = radial(i);
        let y = radial(i + 1);
        for pair in profile.windows(2) {
            let (s, r0, _) = pair[0];
            let (t, r1, _) = pair[1];
            for (n, z, w) in [(x, s, r0), (y, s, r0), (y, t, r1), (x, t, r1)] {
                emit(
                    batch,
                    a + d * z + n * w,
                    (n * (t - s) + d * (r0 - r1)).unit(),
                )
            }
        }
    }
}
pub(super) fn oval(batch: &mut Batch, p: V, r: V, c: u32) {
    batch.color(c, 1.);
    // Every angle is needed eight times and more, so they are worked out once.
    let round: [(f32, f32); 26] = std::array::from_fn(|k| ((k as i32 - 5) as f32 * TAU / 20.).sin_cos());
    for i in 0..20 {
        for j in -5..5 {
            for (a, b) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                let (s, t) = round[(a + 5) as usize];
                let (y, h) = round[(b + 5) as usize];
                let v = V(s * h, y, t * h);
                emit(
                    batch,
                    p + V(v.0 * r.0, v.1 * r.1, v.2 * r.2),
                    V(v.0 / r.0, v.1 / r.1, v.2 / r.2).unit(),
                );
            }
        }
    }
}
const SUIT: u32 = 0x192133;
pub(super) const ARMOR: u32 = 0x546377;
pub(super) const EDGE: u32 = 0x91a2ac;
// Horizontal elliptical sections in millimetres, from the soles upward.
// Each row sets height, half-width, rear and front Z, and finish up to the next row.
pub(super) type Section = (i32, i32, i32, i32, u32);
const GLASS: u32 = 0x08172c;
pub(super) const HELMET: &[Section] = &[
    (1495, 0, 0, 0, INK),
    (1496, 68, -58, 112, INK),
    (1510, 80, -86, 144, GRAPHITE),
    (1568, 111, -116, 168, STEEL),
    (1597, 120, -131, 152, INK),
    (1604, 121, -133, 155, GLASS),
    (1637, 128, -142, 172, GLASS),
    (1669, 129, -144, 169, INK),
    (1675, 135, -148, 179, ARMOR),
    (1682, 135, -148, 178, STEEL),
    (1694, 132, -146, 168, GRAPHITE),
    (1698, 129, -145, 159, STEEL),
    (1738, 115, -128, 126, STEEL),
    (1764, 88, -105, 89, STEEL),
    (1781, 54, -74, 51, STEEL),
    (1788, 20, -36, 15, STEEL),
    (1789, 0, -10, -10, STEEL),
];
const CARRIER: &[Section] = &[
    (896, 160, -122, 130, SUIT),
    (985, 161, -128, 132, SUIT),
    (1090, 174, -137, 142, SUIT),
    (1180, 196, -151, 157, GRAPHITE),
    (1320, 228, -158, 166, STEEL),
    (1390, 229, -142, 142, STEEL),
    (1436, 179, -121, 102, SUIT),
    (1469, 95, -90, 73, SUIT),
];
pub(super) const PAULDRON: [Section; 11] = [
    (-94, 0, 0, 0, INK),
    (-88, 92, -99, 99, GRAPHITE),
    (-77, 99, -111, 111, INK),
    (-60, 99, -115, 115, STEEL),
    (-48, 111, -131, 131, GRAPHITE),
    (-41, 112, -131, 131, ARMOR),
    (22, 110, -129, 129, STEEL),
    (34, 107, -126, 126, ARMOR),
    (70, 89, -107, 107, STEEL),
    (88, 62, -76, 76, STEEL),
    (96, 0, 0, 0, STEEL),
];
fn section_point((y, w, back, front, _): Section, angle: f32) -> (V, V) {
    let (s, c) = angle.sin_cos();
    let depth = (front - back) as f32 * 0.5;
    let x = w as f32;
    (
        V(x * s, y as f32, back as f32 + depth * (1. + c)) * 0.001,
        V(x * c, 0., -depth * s),
    )
}
const SIDES: usize = 32;
fn section_edge(pair: &[Section], i: usize) -> (V, V, V) {
    let angle = TAU * (i % SIDES) as f32 / SIDES as f32;
    let (a, t) = section_point(pair[0], angle);
    let (b, u) = section_point(pair[1], angle);
    (a, b, cross(t + u, b - a).unit())
}
pub(super) fn shell(batch: &mut Batch, rows: &[Section], origin: V) {
    for pair in rows.windows(2) {
        let finish = pair[0].4;
        batch.color(finish, 1.);
        // Smooth around the circumference, keep hard creases between plates.
        let mut left = section_edge(pair, 0);
        for i in 1..=SIDES {
            let right = section_edge(pair, i);
            emit(batch, origin + left.0, left.2);
            emit(batch, origin + right.0, right.2);
            emit(batch, origin + right.1, right.2);
            emit(batch, origin + left.1, left.2);
            left = right;
        }
    }
}
// `origin` moves the emitter with a helmet that is fitted to another body.
pub(super) fn visor(batch: &mut Batch, accent: u32, origin: V) {
    // Segmented optical emitter follows the curved face of the visor.

    batch.color(accent, 1.);
    for i in -6i32..6 {
        let a = TAU * i as f32 / SIDES as f32;
        let b = TAU * (i + 1) as f32 / SIDES as f32;
        let gap = if i == -4 || i == 3 { 0.055 } else { 0. };
        for (angle, h) in [(a + gap, -1.), (b - gap, -1.), (b - gap, 1.), (a + gap, 1.)] {
            let (p, _) = section_point((1637, 131, -145, 175, 0), angle);
            emit(
                batch,
                origin + p + Y * (0.004 * h + 0.012 * angle.abs()),
                V(angle.sin(), 0., angle.cos()),
            );
        }
    }
}
pub(super) fn torso(batch: &mut Batch, c: u32) {
    // Web belt, segmented back plate and neck seal.
    tube(batch, Y * 0.91, Y * 1.00, 0.205, 0.196, GRAPHITE, 16);
    milled(
        batch,
        V(0., 0.954, 0.191),
        V(0.105, 0.072, 0.041),
        0.01,
        ARMOR,
    );
    milled(
        batch,
        V(0., 1.265, -0.16),
        V(0.304, 0.339, 0.094),
        0.041,
        GRAPHITE,
    );
    for i in 0..4 {
        milled(
            batch,
            V(0., 1.158 + i as f32 * 0.069, -0.21),
            V(0.26, 0.059, 0.038),
            0.012,
            STEEL,
        );
    }
    oval(batch, Y * 0.89, V(0.196, 0.15, 0.14), SUIT);
    shell(batch, CARRIER, O);
    for i in 0..4 {
        let q = V(0., 1.026 + i as f32 * 0.046, 0.142);
        milled(batch, q, V(0.263, 0.052, 0.074), 0.022, GRAPHITE);
        milled(batch, q + Z * 0.036, V(0.152, 0.034, 0.012), 0.005, STEEL);
    }
    milled(
        batch,
        V(0., 0.956, 0.213),
        V(0.073, 0.045, 0.009),
        0.004,
        INK,
    );
    for i in -1..=1 {
        milled(
            batch,
            V(i as f32 * 0.017, 0.956, 0.22),
            V(0.008, 0.026, 0.006),
            0.002,
            EDGE,
        );
    }
    tube(batch, Y * 1.41, Y * 1.56, 0.143, 0.103, INK, 24);
    tube(batch, Y * 1.463, Y * 1.469, 0.138, 0.136, c, 24);
    // Overlapping ceramic carrier and inset equipment panel.
    milled(
        batch,
        V(0., 1.295, 0.166),
        V(0.327, 0.203, 0.068),
        0.03,
        STEEL,
    );
    milled(
        batch,
        V(0., 1.31, 0.203),
        V(0.22, 0.086, 0.014),
        0.006,
        GRAPHITE,
    );
    sign(batch, V(-0.092, 1.331, 0.211), "VNS 09", 0.0053, 0xbcc3bd);
    milled(
        batch,
        V(0., 1.381, 0.175),
        V(0.112, 0.028, 0.033),
        0.006,
        INK,
    );
    milled(batch, V(0., 1.381, 0.192), V(0.065, 0.004, 0.003), 0.001, c);
    for i in 0..4 {
        milled(
            batch,
            V(0., 1.118 + i as f32 * 0.036, 0.195),
            V(0.094, 0.026, 0.021),
            0.006,
            GRAPHITE,
        );
    }
    shell(batch, HELMET, O);
    visor(batch, c, O);
    // Recessed forehead camera and respirator grille.
    milled(
        batch,
        V(0., 1.718, 0.141),
        V(0.067, 0.048, 0.044),
        0.009,
        GRAPHITE,
    );
    let optic = V(0., 1.718, 0.163);
    tube(batch, optic, optic + Z * 0.008, 0.017, 0.014, EDGE, 12);
    tube(
        batch,
        optic + Z * 0.008,
        optic + Z * 0.01,
        0.012,
        0.012,
        GLASS,
        12,
    );
    milled(
        batch,
        V(0., 1.559, 0.157),
        V(0.116, 0.087, 0.054),
        0.019,
        GRAPHITE,
    );
    milled(
        batch,
        V(0., 1.559, 0.184),
        V(0.081, 0.054, 0.005),
        0.002,
        INK,
    );
    for i in 0..5 {
        milled(
            batch,
            V(0., 1.539 + i as f32 * 0.01, 0.188),
            V(0.068, 0.004, 0.006),
            0.001,
            ARMOR,
        );
    }
    milled(
        batch,
        V(0., 1.641, -0.148),
        V(0.154, 0.049, 0.037),
        0.011,
        GRAPHITE,
    );
    milled(
        batch,
        V(0., 1.641, -0.167),
        V(0.092, 0.008, 0.004),
        0.002,
        c,
    );
    tube(
        batch,
        Y * 1.04 - Z * 0.18,
        Y * 1.43 - Z * 0.18,
        0.074,
        0.095,
        INK,
        12,
    );
    tube(
        batch,
        Y * 1.12 - Z * 0.262,
        Y * 1.39 - Z * 0.275,
        0.014,
        0.014,
        c,
        8,
    );
    for s in [-1., 1.] {
        let side = X * s;
        socket(batch, V(s * 0.074, 1.685, 0.149), Z, 0.009);
        milled(
            batch,
            V(s * 0.15, 1.342, 0.183),
            V(0.043, 0.117, 0.043),
            0.01,
            SUIT,
        );
        for y in [1.307, 1.351] {
            milled(
                batch,
                V(s * 0.15, y, 0.206),
                V(0.054, 0.018, 0.007),
                0.003,
                ARMOR,
            );
        }
        let filter = V(s * 0.077, 1.562, 0.096);
        tube(batch, filter, filter + Z * 0.05, 0.042, 0.036, STEEL, 12);
        tube(
            batch,
            filter + Z * 0.05,
            filter + Z * 0.052,
            0.027,
            0.026,
            INK,
            12,
        );
        for j in -2i32..=2 {
            let width = 0.044 - 0.004 * (j * j) as f32;
            milled(
                batch,
                filter + V(0., j as f32 * 0.009, 0.053),
                V(width, 0.003, 0.004),
                0.001,
                ARMOR,
            );
        }
        milled(
            batch,
            V(s * 0.108, 1.204, 0.174),
            V(0.094, 0.159, 0.057),
            0.014,
            GRAPHITE,
        );
        milled(
            batch,
            V(s * 0.108, 1.242, 0.207),
            V(0.098, 0.061, 0.023),
            0.009,
            STEEL,
        );
        socket(batch, V(s * 0.108, 1.234, 0.219), Z, 0.009);
        for i in 0..3 {
            let y = 1.154 + i as f32 * 0.019;
            milled(
                batch,
                V(s * 0.108, y, 0.204),
                V(0.078, 0.011, 0.006),
                0.002,
                STEEL,
            );
        }
        for z in [-0.065, 0.065] {
            let q = V(s * 0.181, 0.947, z);
            milled(batch, q, V(0.082, 0.144, 0.104), 0.014, SUIT);
            milled(
                batch,
                q + side * 0.041 + Y * 0.036,
                V(0.02, 0.051, 0.102),
                0.007,
                STEEL,
            );
        }
        let shoulder = V(s * 0.257, 1.375, 0.);
        let plate = shoulder + side * 0.016;
        let mut guard = PAULDRON;
        guard[2].4 = c;
        shell(batch, &guard, plate);
        milled(
            batch,
            plate + Z * 0.13,
            V(0.092, 0.042, 0.014),
            0.006,
            GRAPHITE,
        );
        for j in [-1., 1.] {
            socket(batch, plate + V(j * 0.033, 0., 0.137), Z, 0.007);
        }
        milled(batch, plate + Z * 0.138, V(0.034, 0.006, 0.004), 0.001, c);
        milled(
            batch,
            shoulder + side * 0.128,
            V(0.008, 0.044, 0.109),
            0.003,
            GRAPHITE,
        );
        for j in [-1., 0., 1.] {
            milled(
                batch,
                shoulder + side * 0.133 + Z * (j * 0.028),
                V(0.004, 0.022, 0.015),
                0.001,
                c,
            );
        }
        tube(
            batch,
            Y * 1.62 + X * s * 0.121,
            Y * 1.62 + X * s * 0.166,
            0.062,
            0.052,
            INK,
            20,
        );
        tube(
            batch,
            Y * 1.62 + X * s * 0.164,
            Y * 1.62 + X * s * 0.169,
            0.027,
            0.026,
            c,
            16,
        );
        tube(
            batch,
            V(s * 0.202, 1.41, -0.117),
            V(s * 0.076, 1.28, -0.188),
            0.032,
            0.028,
            ARMOR,
            12,
        );
        tube(
            batch,
            V(s * 0.21, 1.425, 0.1),
            V(s * 0.027, 1.336, 0.171),
            0.041,
            0.03,
            ARMOR,
            12,
        );
    }
}
// The moving arms have no faction-specific materials. Share one pose set.
pub(super) fn arms(batch: &mut Batch, walk: f32) {
    for s in [-1., 1.] {
        let shoulder = V(s * 0.257, 1.375, 0.);
        let elbow = V(s * 0.334, 1.111, -s * walk * 0.62);
        let hand = V(s * 0.255, 1.003, 0.235 - s * walk * 0.55);
        tube(batch, shoulder, elbow, 0.091, 0.065, SUIT, 14);
        oval(batch, elbow, V(0.077, 0.076, 0.078), INK);
        tube(batch, elbow, hand, 0.091, 0.054, STEEL, 16);
        oval(batch, hand, V(0.061, 0.067, 0.069), SUIT);
        let cuff = hand + (elbow - hand) * 0.21;
        tube(
            batch,
            cuff,
            cuff + (elbow - hand) * 0.22,
            0.074,
            0.076,
            GRAPHITE,
            12,
        );
        for j in 0..4 {
            let joint = hand + V(s * 0.013, 0.025 - j as f32 * 0.022, 0.052);
            milled(batch, joint, V(0.067, 0.02, 0.037), 0.008, STEEL);
        }
        milled(
            batch,
            hand + V(0., 0.066, 0.078),
            V(0.083, 0.071, 0.219),
            0.014,
            STEEL,
        );
        milled(
            batch,
            hand + V(0., 0.104, 0.112),
            V(0.047, 0.013, 0.082),
            0.005,
            GRAPHITE,
        );
        tube(
            batch,
            hand + Y * 0.06,
            hand + Y * 0.06 + Z * 0.22,
            0.048,
            0.027,
            INK,
            12,
        );
    }
}
// A solid milled blank. Face, chamfer and corner normals stay distinct.
pub(super) fn milled(batch: &mut Batch, p: V, size: V, bevel: f32, c: u32) {
    let h = size * 0.5;
    let r = bevel.min(h.0.min(h.1).min(h.2) * 0.95);
    let inner = h - V(r, r, r);
    batch.color(c, 1.);
    for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        let du = u * inner.dot(u);
        let dv = v * inner.dot(v);
        for a in [-1., 1.] {
            let f = n * a;
            let center = p + f * h.dot(n);
            batch.normal(f.0, f.1, f.2);
            batch.quad(center - du - dv, du * 2., dv * 2.);
            for b in [-1., 1.] {
                let g = u * b;
                let normal = (f + g).unit();
                batch.normal(normal.0, normal.1, normal.2);
                batch.quad(center + du * b - dv, (g - f) * r, dv * 2.);
            }
        }
    }
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            for d in [-1., 1.] {
                let q = p + V(a * inner.0, b * inner.1, d * inner.2);
                let normal = V(a, b, d).unit();
                for offset in [X * a, Y * b, Z * d, Z * d] {
                    emit(batch, q + offset * r, normal)
                }
            }
        }
    }
}
pub(super) fn socket(batch: &mut Batch, p: V, axis: V, r: f32) {
    tube(batch, p, p + axis * r * 0.32, r, r * 0.91, EDGE, 12);
    tube(
        batch,
        p + axis * r * 0.32,
        p + axis * r * 0.36,
        r * 0.51,
        r * 0.51,
        INK,
        6,
    );
}
const COPPER: u32 = 0xaf6138;
pub(super) const GRAPHITE: u32 = 0x262b35;

pub(super) fn blade(batch: &mut Batch) {
    tube(batch, O, Y * 0.165, 0.04, 0.037, INK, 24);
    for i in 0..9 {
        let p = Y * (0.016 * i as f32);
        tube(batch, p, p + Y * 0.01, 0.041, 0.04, STEEL, 20)
    }
    milled(batch, Y * 0.156, V(0.165, 0.043, 0.072), 0.012, GRAPHITE);
    milled(batch, Y * 0.179, V(0.112, 0.027, 0.067), 0.008, STEEL);
    milled(batch, Y * 0.192, V(0.092, 0.012, 0.042), 0.004, INK);
    for side in [-1., 1.] {
        let q = V(side * 0.063, 0.158, 0.);
        milled(batch, q, V(0.04, 0.052, 0.077), 0.009, ARMOR);
        socket(batch, q + Z * 0.039, Z, 0.009);
        for j in 0..3 {
            milled(
                batch,
                q + V(0., 0.026, j as f32 * 0.013 - 0.013),
                V(0.023, 0.003, 0.006),
                0.001,
                INK,
            );
        }
    }
    milled(
        batch,
        V(0., 0.177, 0.034),
        V(0.068, 0.004, 0.002),
        0.0008,
        ICE,
    );
    for i in 0..6 {
        milled(
            batch,
            V(0., 0.136 + i as f32 * 0.006, 0.036),
            V(0.073, 0.003, 0.004),
            0.001,
            COPPER,
        );
    }
    // Continuous swept diamond cross-section with asymmetric cutting bevel.
    let point = |t: f32, x: f32, z: f32| {
        let k = 1. - t.powi(8);
        V(0.083 * t * t + x * k, 0.19 + 0.76 * t, z * k)
    };
    for i in 0..56 {
        let a = i as f32 / 56.;
        let b = (i + 1) as f32 / 56.;
        for s in [-1., 1.] {
            for (x, z, u, w, c) in [
                (-0.041, 0., -0.037, 0.002, ICE),
                (-0.037, 0.002, -0.012, 0.011, 0xbacbd5),
                (-0.012, 0.011, -0.007, 0.012, EDGE),
                (-0.007, 0.012, -0.004, 0.009, GRAPHITE),
                (
                    -0.004,
                    0.009,
                    0.005,
                    0.009,
                    if i % 7 == 0 && i < 14 { COPPER } else { STEEL },
                ),
                (0.005, 0.009, 0.009, 0.013, ARMOR),
                (0.009, 0.013, 0.014, 0.011, INK),
                (0.014, 0.011, 0.026, 0.01, EDGE),
                (0.026, 0.01, 0.033, 0., STEEL),
            ] {
                batch.color(c, 1.);
                let n = V(z - w, (w - z) * a * 0.22, s * (u - x)).unit();
                for v in [
                    point(a, x, z * s),
                    point(a, u, w * s),
                    point(b, u, w * s),
                    point(b, x, z * s),
                ] {
                    emit(batch, v, n)
                }
            }
        }
    }
    blade_hand(batch);
}

pub(super) const WRIST: V = V(0.093, -0.098, 0.176);
pub(super) fn bracer(batch: &mut Batch) {
    let axis = V(0.32, -0.37, 0.37).unit();
    oval(batch, O, V(0.078, 0.078, 0.078), SUIT);
    tube(batch, O, axis * 0.62, 0.077, 0.116, SUIT, 24);
    for i in 0..5 {
        let d = 0.015 + i as f32 * 0.058;
        let r = 0.083 + i as f32 * 0.004;
        tube(
            batch,
            axis * d,
            axis * (d + 0.05),
            r,
            r + 0.005,
            GRAPHITE,
            24,
        );
        tube(
            batch,
            axis * (d + 0.01),
            axis * (d + 0.016),
            r + 0.002,
            r + 0.003,
            if i == 0 { ICE } else { STEEL },
            24,
        );
    }
}

// The grip runs along +Y. Fingers hook from the palm around its left
// side, with the thumb opposing the index finger on the camera side.
fn blade_hand(batch: &mut Batch) {
    oval(batch, V(0.045, 0.065, 0.023), V(0.041, 0.078, 0.063), SUIT);
    tube(batch, V(0.052, 0.044, 0.046), WRIST, 0.054, 0.077, SUIT, 24);
    tube(
        batch,
        V(0.070, -0.018, 0.103),
        V(0.079, -0.049, 0.132),
        0.071,
        0.075,
        GRAPHITE,
        24,
    );
    for (y, r, reach) in [
        (0.116, 0.017, 0.023),
        (0.083, 0.018, 0.028),
        (0.05, 0.016, 0.016),
        (0.021, 0.014, 0.001),
    ] {
        let knuckle = V(-0.032, y, 0.047);
        let bend = V(-0.056, y, -0.003);
        let tip = V(-0.036, y + 0.004, -0.043);
        tube(batch, V(reach, y, 0.055), knuckle, r * 1.12, r, SUIT, 16);
        oval(batch, knuckle, V(r, r, r), SUIT);
        tube(batch, knuckle, bend, r, r * 0.94, SUIT, 16);
        oval(batch, bend, V(r, r, r), SUIT);
        tube(batch, bend, tip, r, r * 0.83, SUIT, 16);
        tube(
            batch,
            tip,
            V(0., y + 0.004, -0.053),
            r * 0.86,
            r * 0.76,
            SUIT,
            16,
        );
        let pad = knuckle + V(-0.006, 0., 0.012);
        milled(batch, pad, V(0.025, r * 1.5, 0.012), 0.005, GRAPHITE);
        for j in [-1., 1.] {
            milled(
                batch,
                pad + V(j * 0.004, 0., 0.006),
                V(0.002, r, 0.002),
                0.0008,
                STEEL,
            );
        }
    }
    let base = V(0.049, 0.055, 0.065);
    let joint = V(0.019, 0.101, 0.086);
    let tip = V(-0.016, 0.118, 0.084);
    tube(batch, base, joint, 0.029, 0.022, SUIT, 18);
    oval(batch, joint, V(0.022, 0.022, 0.022), SUIT);
    tube(batch, joint, tip, 0.022, 0.018, SUIT, 18);
    oval(batch, tip, V(0.018, 0.018, 0.018), SUIT);
    milled(
        batch,
        joint + Z * 0.019,
        V(0.028, 0.023, 0.009),
        0.004,
        GRAPHITE,
    );
}
pub(super) fn launcher(batch: &mut Batch, c: u32) {
    // Segmented wrist cuff with a flexible liner and two load-bearing bands.
    tube(batch, Z * 0.38, Z * (-0.26), 0.122, 0.081, SUIT, 32);
    for (z, r) in [
        (0.24, 0.126),
        (0.112, 0.12),
        (-0.105, 0.104),
        (-0.22, 0.094),
    ] {
        tube(batch, Z * z, Z * (z - 0.046), r, r - 0.003, GRAPHITE, 20);
        tube(
            batch,
            Z * (z - 0.006),
            Z * (z - 0.012),
            r + 0.002,
            r + 0.002,
            STEEL,
            20,
        );
    }
    milled(
        batch,
        V(0., 0.076, -0.035),
        V(0.198, 0.071, 0.43),
        0.023,
        INK,
    );
    for s in [-1., 1.] {
        let side = X * s;
        let rail = side * 0.065 + Y * 0.107;
        // Exposed windings between the front yoke and rear shroud.
        tube(
            batch,
            rail + Z * 0.176,
            rail - Z * 0.323,
            0.031,
            0.025,
            INK,
            16,
        );
        for i in 0..12 {
            let q = rail - Z * (0.056 + i as f32 * 0.009);
            tube(batch, q, q - Z * 0.007, 0.031, 0.031, COPPER, 16);
        }
        for (z, len) in [(-0.238, 0.144), (0.064, 0.218)] {
            let p = rail + Z * z;
            milled(batch, p, V(0.069, 0.071, len), 0.012, STEEL);
            milled(
                batch,
                p + Y * 0.035,
                V(0.038, 0.006, len - 0.014),
                0.002,
                INK,
            );
            milled(batch, p + Y * 0.038, V(0.007, 0.003, len - 0.023), 0.001, c);
            for a in [-1., 1.] {
                socket(
                    batch,
                    p + side * 0.034 + Z * (a * (len * 0.5 - 0.021)),
                    side,
                    0.007,
                );
            }
        }
        let plate = side * 0.105 + V(0., 0.026, 0.009);
        milled(batch, plate, V(0.034, 0.116, 0.216), 0.013, ARMOR);
        for i in 0..7 {
            let slot = plate + side * 0.017 + Z * (i as f32 * 0.021 - 0.073);
            milled(batch, slot, V(0.003, 0.059, 0.012), 0.001, INK);
            milled(
                batch,
                slot + side * 0.002 + Z * 0.005,
                V(0.004, 0.052, 0.003),
                0.001,
                STEEL,
            );
        }
        tube(
            batch,
            rail - Z * 0.305,
            rail - Z * 0.337,
            0.032,
            0.029,
            GRAPHITE,
            16,
        );
        tube(
            batch,
            rail - Z * 0.314,
            rail - Z * 0.319,
            0.033,
            0.033,
            EDGE,
            16,
        );
    }
    milled(
        batch,
        V(0., 0.117, -0.125),
        V(0.049, 0.04, 0.404),
        0.009,
        GRAPHITE,
    );
    for s in [-1., 1.] {
        let p = X * (s * 0.014) + Y * 0.137;
        tube(batch, p + Z * 0.034, p - Z * 0.313, 0.004, 0.004, EDGE, 8);
    }
    let receiver = V(0., 0.131, 0.085);
    milled(batch, receiver, V(0.079, 0.048, 0.192), 0.009, ARMOR);
    milled(
        batch,
        receiver + Y * 0.024,
        V(0.059, 0.005, 0.133),
        0.002,
        INK,
    );
    for i in 0..6 {
        let q = receiver + Y * 0.027 + Z * (i as f32 * 0.016 - 0.031);
        milled(
            batch,
            q,
            V(0.036, 0.002, 0.006),
            0.0008,
            if i < 4 { c } else { STEEL },
        );
    }
    for s in [-1., 1.] {
        for j in [-1., 1.] {
            socket(batch, receiver + V(s * 0.024, 0.024, j * 0.078), Y, 0.005);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn armor_sections_close_with_outward_unit_normals() {
        for rows in [HELMET, CARRIER, &PAULDRON] {
            for pair in rows.windows(2) {
                assert!(pair[0].0 < pair[1].0);
                assert_eq!(section_edge(pair, 0), section_edge(pair, SIDES));
                for i in 0..SIDES {
                    let (_, _, n) = section_edge(pair, i);
                    assert!((n.len() - 1.).abs() < 1e-5);
                    let (s, c) = (TAU * i as f32 / SIDES as f32).sin_cos();
                    assert!(n.dot(V(s, 0., c)) > 0.);
                }
            }
        }
    }
}

// Local bone meshes extend down the negative Y axis from each joint.
pub(super) fn thigh(batch: &mut Batch, side: f32) {
    let end = Y * (-gait::BONE);
    tube(batch, O, end, 0.108, 0.078, SUIT, 16);
    tube(
        batch,
        Y * (-0.095),
        end + Y * 0.085,
        0.111,
        0.096,
        STEEL,
        16,
    );
    for fraction in [0.32, 0.64] {
        let q = end * fraction;
        tube(batch, q, q - Y * 0.033, 0.115, 0.112, GRAPHITE, 14);
    }
    milled(
        batch,
        end * 0.5 + X * (side * 0.084),
        V(0.076, 0.175, 0.127),
        0.018,
        GRAPHITE,
    );
}
pub(super) fn shin(batch: &mut Batch) {
    let ankle = Y * (-gait::BONE);
    oval(batch, O, V(0.086, 0.09, 0.088), INK);
    milled(batch, Z * 0.076, V(0.141, 0.164, 0.082), 0.036, ARMOR);
    milled(batch, Z * 0.117, V(0.084, 0.082, 0.016), 0.007, STEEL);
    tube(batch, Y * (-0.046), ankle, 0.091, 0.062, STEEL, 16);
    tube(batch, ankle + Y * 0.095, ankle, 0.081, 0.077, SUIT, 12);
}
pub(super) fn boot(batch: &mut Batch) {
    milled(
        batch,
        V(0., -0.101, 0.04),
        V(0.168, 0.042, 0.31),
        0.019,
        GRAPHITE,
    );
    oval(batch, V(0., -0.044, 0.036), V(0.087, 0.079, 0.159), INK);
    for j in 0..3 {
        milled(
            batch,
            V(0., 0.014 - j as f32 * 0.015, 0.095 + j as f32 * 0.023),
            V(0.108, 0.011, 0.021),
            0.005,
            SUIT,
        );
    }
}

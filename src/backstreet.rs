//! What people in the streets have put up themselves: market stalls of poles and tin, cloth that
//! hangs in folds, lamps on a wire, the greasy hood above a stove.
//!
//! Nobody planned any of it, so nothing here is quite straight: planks have three shades, a lamp
//! hangs a little lower on one side, the cloth is longer where it got wet. Everything that shines
//! has a housing, and a cable that goes somewhere. The goods on top are photographed models
//! (clutter.rs, made by tools/goods.py).
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin::*, Builder, Paint};
use mesh::{cross, emit};
use std::f32::consts::PI;

const STEEL: Paint = metal(0x565b5c, 0.9);
const RUST: Paint = metal(0x5a4030, 1.1);
const BLACK: Paint = plain(0x101113, 0.8);

fn rand(i: i32) -> f32 {
    chance(i as u32)
}
fn pick<T: Copy>(list: &[T], i: i32) -> T {
    list[(rand(i) * 0.999 * list.len() as f32) as usize]
}

/// Something thin that is not flat: cloth, a tarpaulin, a sheet of tin. `at` gives its points in
/// the measures of the bench, for s and t from 0 to 1, and `tint` the colour in the middle of
/// each piece. One can see it from both sides.
pub(super) fn skin(t: &mut Bench, count: (usize, usize), kind: f32, gloss: f32, at: &dyn Fn(f32, f32) -> V, tint: &dyn Fn(f32, f32) -> u32) {
    cover(t, count, kind, gloss, at, tint, &[FRONT, BACK]);
}
/// One side of a thin sheet: which way its normals go, and the order of the four corners.
type Side = (f32, [usize; 4]);
const FRONT: Side = (1., [0, 1, 2, 3]);
const BACK: Side = (-1., [3, 2, 1, 0]);
/// The same with only those `sides` that somebody can see.
fn cover(t: &mut Bench, (n, m): (usize, usize), kind: f32, gloss: f32, at: &dyn Fn(f32, f32) -> V, tint: &dyn Fn(f32, f32) -> u32, sides: &[Side]) {
    let world = |s: f32, k: f32| {
        let q = at(s, k);
        t.at(q.0, q.1, q.2)
    };
    let mut points = Vec::with_capacity((n + 1) * (m + 1));
    let (mut low, mut high) = (V(1e9, 1e9, 1e9), V(-1e9, -1e9, -1e9));
    for j in 0..=m {
        for i in 0..=n {
            let (s, k) = (i as f32 / n as f32, j as f32 / m as f32);
            const E: f32 = 0.002;
            let p = world(s, k);
            let normal = cross(world(s + E, k) - world(s - E, k), world(s, k + E) - world(s, k - E)).unit();
            low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
            high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
            points.push((p, normal));
        }
    }
    t.b.round((low + high) * 0.5, high - low, kind, |batch| {
        for j in 0..m {
            for i in 0..n {
                batch.color(tint((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / m as f32), gloss);
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| points[j * (n + 1) + i]);
                for &(side, order) in sides {
                    for k in order {
                        let (p, normal) = c[k];
                        emit(batch, p + normal * (0.0012 * side), normal * side);
                    }
                }
            }
        }
    });
}

/// Cloth along an edge, in waves and with a hem that is cut into tongues: the front of an awning.
fn fringe(t: &mut Bench, (from, to): (V, V), drop: f32, colors: [u32; 2], seed: i32) {
    let way = to - from;
    let long = way.len();
    let out = V(-way.2, 0., way.0) * (1. / long);
    let stripes = (long / 0.27).round().max(1.);
    let (a, b) = (rand(seed) * 6., rand(seed + 1) * 6.);
    let at = |s: f32, k: f32| {
        let x = s * long;
        // Every tongue ends in an arc.
        let arc = (s * stripes * PI).sin().abs().max(0.).powf(0.6);
        let wave = (0.012 * (x * 7. + a).sin() + 0.007 * (x * 19. + b).sin()) * k;
        from + way * s + out * wave - Y * (k * drop * (0.80 + 0.20 * arc) + 0.012 * (x * 1.9 + b).sin() * k)
    };
    let tint = |s: f32, k: f32| {
        let c = colors[(s * stripes) as usize % 2];
        // The hem is always wet.
        if k > 0.5 { darker(c, 0.72) } else { c }
    };
    skin(t, ((stripes * 6.) as usize, 2), CARPET, 4., &at, &tint);
}

pub(super) fn darker(c: u32, k: f32) -> u32 {
    let f = |shift: u32| (((c >> shift & 255) as f32 * k) as u32).min(255) << shift;
    f(16) | f(8) | f(0)
}

/// Sheets of corrugated iron side by side, each from another roof. From `a` to `b` along the
/// front, `deep` metres, rising by `rise` towards the back.
fn tin(t: &mut Bench, (a, b): (f32, f32), high: f32, (front, back): (f32, f32), rise: f32, seed: i32) {
    let n = ((b - a) / 0.72).round().max(1.) as i32;
    for i in 0..n {
        let wide = (b - a) / n as f32;
        let (x0, x1) = (a + wide * i as f32 - 0.02, a + wide * (i + 1) as f32 + 0.02);
        let r = |k: i32| rand(seed * 7 + i * 13 + k);
        let (more, less) = (0.05 * r(0), 0.05 * r(1));
        let lift = 0.002 * (i % 2) as f32;
        let waves = ((x1 - x0) / 0.076).round();
        let at = |s: f32, k: f32| {
            let y = high - 0.013 + lift + 0.011 * (s * waves * 2. * PI).sin() + rise * k;
            V(x0 + (x1 - x0) * s, y, (front + more) + (back - less - front - more) * k)
        };
        let c = pick(&[0x4d4a45, 0x3f4748, 0x5a4334, 0x46413b, 0x4c3a30], seed + i * 3);
        skin(t, (waves as usize * 4, 1), PLATE, 1.15, &at, &|_, _| c);
    }
}

/// A fluorescent lamp as every hardware shop has it: a sheet metal trough, a tube, two wires. Its
/// cable goes to `plug`.
pub(super) fn batten(t: &mut Bench, mid: V, long: f32, turn: f32, up: f32, color: u32, plug: Option<V>) {
    let white = metal(0x8f918a, 0.9);
    let was = std::mem::replace(&mut t.b.fine, true);
    let mut w = t.part(mid, turn, 0.);
    w.board(V(0., 0.034, 0.), V(long, 0.036, 0.052), 0.004, white);
    // Two wings throw the light down.
    for s in [-1., 1.] {
        w.sheet(V(-long * 0.5, 0.030, s * 0.022), V(long, 0., 0.), V(0., -0.034, s * 0.058), white);
    }
    for s in [-1., 1.] {
        w.board(V(s * (long * 0.5 - 0.016), 0., 0.), V(0.026, 0.050, 0.034), 0.003, plain(0x77776f, 0.8));
        w.rod(V(s * long * 0.36, 0.05, 0.), V(s * long * 0.36, up, 0.), 0.0022, STEEL);
    }
    let r = 0.0130;
    if color != 0 {
        // The tube itself is seen from the other end of the street.
        w.b.fine = false;
        w.rod(V(-long * 0.5 + 0.03, 0., 0.), V(long * 0.5 - 0.03, 0., 0.), r, Paint(GLOW, color, 1.));
        w.b.fine = true;
    } else {
        // Dead: grey glass, black at both ends.
        w.rod(V(-long * 0.5 + 0.03, 0., 0.), V(long * 0.5 - 0.03, 0., 0.), r, plain(0x6e706c, 0.3));
        for s in [-1., 1.] {
            w.rod(V(s * (long * 0.5 - 0.10), 0., 0.), V(s * (long * 0.5 - 0.03), 0., 0.), r * 1.02, plain(0x121212, 0.4));
        }
    }
    if let Some(plug) = plug {
        t.cable(mid + V(long * 0.45, 0.05, 0.), plug, 0.05, 0.0045, BLACK);
    }
    t.b.fine = was;
}

/// A coil of cable on a hook.
fn coil(t: &mut Bench, hook: V, r: f32, tint: u32, seed: i32) {
    for i in 0..5 {
        let k = |n: i32| rand(seed + i * 5 + n) - 0.5;
        let mid = hook - Y * (r * (1.02 + 0.1 * k(0))) + V(k(1) * 0.02, 0., (i as f32 - 2.) * 0.008);
        t.ring(mid, (X, (Y + Z * (k(2) * 0.2)).unit()), r * (1. + 0.12 * k(3)), 0.0052, plain(tint, 0.7));
    }
    t.rod(hook, hook + Y * 0.10, 0.0025, STEEL);
}

/// One plank with an edge that has been bumped into for years.
fn plank(t: &mut Bench, mid: V, size: V, tint: u32, seed: i32) {
    let k = |n: i32| rand(seed * 3 + n) - 0.5;
    let shade = darker(tint, 0.82 + 0.36 * (k(0) + 0.5));
    t.part(mid, k(1) * 0.5, k(2) * 0.8).board(O, size, 0.004, Paint(WOOD, shade, 1.));
}

/// A market stall: a counter of planks, four poles, a roof of tin with a cloth around it, two
/// lamps with a housing. `walk` is where the customers come from, `roof` the box one can stand on.
pub(super) fn stall(b: &mut Builder, (low, high): (V, V), walk: V, roof: Option<&Block>, trade: &str) {
    let mid = (low + high) * 0.5;
    let size = high - low;
    let seed = (low.2 * 3.) as i32;
    let neon = [0xffc27a, 0xff4f8e, 0x63e8ff][(rand(seed) * 2.99) as usize];
    let turn = walk.0.atan2(walk.2).to_degrees();
    // Half its length, half its depth, its height.
    let along = V(walk.2.abs(), 0., walk.0.abs());
    let (l, d, h) = (size.dot(along) * 0.5, size.dot(walk.abs()) * 0.5, size.1);
    let t = &mut Bench::new(b, V(mid.0, low.1, mid.2), turn);
    let (cloth, wood): ([u32; 2], u32) = match trade {
        "STALL PARTS" => ([0x2c4456, 0x787668], 0x4a3a2c),
        "STALL REPAIR" => ([0x6a2a20, 0x74705f], 0x4f3d2d),
        "STALL TEA" => ([0x2f4a34, 0x7a7458], 0x55412e),
        "STALL LUCK" => ([0x6e2420, 0x6a2420], 0x4a3226),
        "STALL MEMORY" => ([0x3a3350, 0x5c5a62], 0x41342c),
        "STALL BOOKS" => ([0x5c4a2c, 0x6f6a56], 0x54402c),
        _ => ([0x5a2f22, 0x6c6552], 0x4a392b),
    };
    // --- The counter ---
    t.board(V(0., h * 0.5, 0.), V(l * 2. - 0.10, h - 0.14, d * 2. - 0.12), 0.002, plain(0x15120f, 1.2));
    for (u, v) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.), (0., 1.)] {
        t.board(V(u * (l - 0.03), h * 0.5 - 0.02, v * (d - 0.03)), V(0.058, h - 0.05, 0.058), 0.004, Paint(WOOD, darker(wood, 0.7), 1.));
    }
    // Planks across the front and the sides, none of them bought for this.
    let rows = 6;
    let tall = (h - 0.16) / rows as f32;
    for row in 0..rows {
        let y = 0.07 + tall * (row as f32 + 0.5);
        let joint = (rand(seed + row * 17) - 0.5) * l * 1.2;
        for (k, (a, z)) in [(-l, joint), (joint, l)].into_iter().enumerate() {
            let i = seed + row * 29 + k as i32 * 11;
            plank(t, V((a + z) * 0.5, y, d + 0.004 * (rand(i) - 0.5)), V(z - a - 0.004, tall - 0.005, 0.018), wood, i);
        }
        for s in [-1., 1.] {
            let i = seed + row * 41 + (s as i32) * 7;
            t.part(V(s * l, y, 0.), 90., 0.).board(O, V(d * 2. - 0.01, tall - 0.005, 0.018), 0., Paint(WOOD, darker(wood, 0.75 + 0.4 * rand(i)), 1.));
        }
    }
    // The top: five long planks, a strip of metal where the hands go.
    let wide = (d * 2. + 0.08) / 5.;
    for k in 0..5 {
        let v = -d - 0.04 + wide * (k as f32 + 0.5);
        t.board(V((rand(seed + k) - 0.5) * 0.03, h - 0.020, v), V(l * 2. + 0.07, 0.034, wide - 0.004), 0.005, Paint(WOOD, darker(wood, 0.95 + 0.3 * rand(seed + k * 5)), 0.85));
    }
    t.board(V(0., h - 0.018, d + 0.044), V(l * 2. + 0.08, 0.040, 0.004), 0.001, metal(0x74766f, 0.8));
    // An oilcloth over it, longer in front than it should be.
    // Where there is no roof, the front carries the sign.
    let (from, to, hang) = (-l * 0.80, l * 0.84, if roof.is_some() { 0.30 + 0.1 * rand(seed + 3) } else { 0.09 });
    let (p, q) = (rand(seed + 5) * 6., rand(seed + 6) * 6.);
    let cloth_at = |s: f32, k: f32| {
        let u = from + (to - from) * s;
        // On the counter it lies flat, all the folds are in front.
        let flat = 0.25;
        if k < flat {
            V(u, h + 0.0015, -d * 0.25 + (d * 1.25 + 0.05) * (k / flat))
        } else {
            let k = (k - flat) / (1. - flat);
            let fold = 0.018 * (u * 9. + p).sin() + 0.010 * (u * 23. + q).sin();
            V(u, h - 0.004 - hang * k * (1. + 0.06 * (u * 2.3 + q).sin()), d + 0.056 + 0.012 * (k * PI).sin() + fold * k)
        }
    };
    let c = darker(cloth[0], 0.8);
    cover(t, (40, 8), CARPET, 3.9, &cloth_at, &|s, k| if k > 0.88 || (s * 40.) as i32 % 20 == 0 { darker(c, 0.7) } else { c }, &[BACK]);

    // --- Poles and what they carry ---
    let top = roof.map_or(2.46, |r| r.p.1 + r.h.1 - low.1);
    let (ru, rv) = roof.map_or((l + 0.12, d + 0.10), |r| (r.h.dot(along), r.h.dot(walk.abs())));
    let (pu, pv) = (l + 0.055, d - 0.10);
    for (k, (s, v)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].into_iter().enumerate() {
        let paint = metal(pick(&[0x5c6064, 0x6a5a40, 0x50554f, 0x5e4a3c], seed + k as i32), 1.05);
        t.board(V(s * pu, (top - 0.10) * 0.5, v * pv), V(0.040, top - 0.10, 0.040), 0.004, paint);
        t.board(V(s * pu, 0.006, v * pv), V(0.13, 0.012, 0.13), 0.002, RUST);
        // Braces keep the wind from folding it up.
        t.rod(V(s * pu, top - 0.55, v * pv), V(s * (pu - 0.42), top - 0.13, v * pv), 0.011, STEEL);
        // Tape and what is left of old offers.
        t.b.fine = true;
        for n in 0..3 {
            let i = seed + k as i32 * 19 + n * 7;
            if rand(i) < 0.6 {
                t.board(V(s * pu, 0.5 + 1.3 * rand(i + 1), v * pv), V(0.0425, 0.05 + 0.10 * rand(i + 2), 0.0425), 0., plain(pick(&[0x8a8470, 0x3a4a58, 0x7a6a30, 0x6a2a22, 0x97927f], i), 1.));
            }
        }
        t.b.fine = false;
    }
    for v in [-1., 1.] {
        t.board(V(0., top - 0.115, v * pv), V(ru * 2. - 0.06, 0.038, 0.038), 0., STEEL);
    }
    for s in [-1., -0.34, 0.34, 1.] {
        t.board(V(s * pu, top - 0.078, 0.), V(0.034, 0.034, rv * 2. - 0.08), 0., STEEL);
    }
    if roof.is_some() {
        // The sheets overlap in the middle of the roof as well.
        tin(t, (-ru, ru), top - 0.034, (-rv, 0.06), 0.034, seed);
        tin(t, (-ru, ru), top - 0.001, (0.02, rv), -0.034, seed + 90);
        // Whatever is heavy keeps them down.
        t.b.fine = true;
        for i in 0..5 {
            let r = |n: i32| rand(seed + 200 + i * 9 + n);
            let at = V((r(0) - 0.5) * ru * 1.7, top + 0.045, (if i % 2 == 0 { -0.55 } else { 0.62 }) * rv + (r(1) - 0.5) * 0.3);
            t.part(at, r(2) * 90., 0.).board(O, V(0.21, 0.065, 0.10), 0.004, Paint(BRICK, 0x5a4a42, 1.));
        }
        t.b.fine = false;
    }
    let y = top - 0.085;
    let (a, z) = (ru - 0.005, rv + 0.004);
    fringe(t, (V(-a, y, z), V(a, y, z)), 0.23, cloth, seed);
    for s in [-1., 1.] {
        fringe(t, (V(s * a, y, z * s), V(s * a, y, -z * s)), 0.21, cloth, seed + 31 + s as i32);
    }
    // --- Light: two troughs, one of them put up on a bad day, and a strip of sockets ---
    let strip = V(pu - 0.03, 1.32, -pv + 0.045);
    batten(t, V(-0.42 * l, top - 0.27, pv * 0.55), 1.22, 1.5, 0.16, neon, Some(V(pu - 0.05, top - 0.16, -pv)));
    batten(t, V(0.46 * l, top - 0.29, -pv * 0.42), 1.22, -4., 0.18, neon, Some(V(pu - 0.05, top - 0.16, -pv)));
    // Whatever is small from here on is only there for those who are near.
    t.b.fine = true;
    t.cable(V(pu - 0.03, top - 0.16, -pv + 0.02), strip + Y * 0.12, 0.0, 0.0045, BLACK);
    t.board(strip, V(0.045, 0.24, 0.036), 0.004, plain(0x8a8a82, 0.9));
    for k in 0..4 {
        t.board(strip + V(0., -0.08 + 0.055 * k as f32, 0.020), V(0.030, 0.034, 0.012), 0.003, if k == 2 { BLACK } else { plain(0x5f5f59, 0.9) });
    }
    t.cable(strip - Y * 0.12, V(pu + 0.02, 0.02, -pv - 0.25), 0.03, 0.006, BLACK);
    dress(t, trade, (l, d, h, top), pv, seed);
    memories(t, trade, (l, d, h), neon, seed);
    t.b.fine = false;
}

/// Is this box of the level the roof of a stall in the market?
pub(super) fn roof(s: &Block) -> bool {
    s.kind == Kind::Steel && s.h.1 < 0.06 && (20. ..31.).contains(&s.p.0) && s.p.2.abs() < 17. && s.p.1 < 3.
}

/// What hangs from the front pole, by what is sold here. In the middle one has to see the goods.
fn dress(t: &mut Bench, trade: &str, (l, _, _, top): (f32, f32, f32, f32), pv: f32, seed: i32) {
    let y = top - 0.15;
    let r = |i: i32| rand(seed + 300 + i);
    match trade {
        "STALL PARTS" => {
            for (i, u) in [-1.42, -1.20, -1.02, 1.08, 1.30, 1.47].into_iter().enumerate() {
                coil(t, V(u, y - 0.09 - 0.10 * r(i as i32), pv), 0.09 + 0.03 * r(i as i32 + 9), pick(&[0x16181a, 0x4a4a46, 0x5a2a1c, 0x23343f], seed + i as i32), seed + i as i32 * 40);
            }
        }
        "STALL REPAIR" => {
            for (i, u) in [-1.40, -1.10, 1.15, 1.42].into_iter().enumerate() {
                let (i, at) = (i as i32, V(u, y - 0.22 - 0.05 * r(i as i32), pv));
                // Belts for machines, thin and black.
                for k in 0..3 {
                    let tall = 0.14 + 0.04 * r(i * 5 + k);
                    t.ring(at - Y * (tall - 0.1) + X * (0.02 * k as f32), (X * 0.45, Y), tall, 0.006, BLACK);
                }
                t.rod(at + Y * 0.06, at + Y * 0.22, 0.003, STEEL);
            }
        }
        "STALL TEA" => {
            for (i, u) in [-1.45, -1.27, -1.07, 1.12, 1.33, 1.48].into_iter().enumerate() {
                let i = i as i32;
                let (at, tint) = (V(u, y - 0.04, pv), pick(&[0x3a4226, 0x4c4526, 0x55371f, 0x2f3a24], seed + i * 3));
                // Bunches of leaves, heads down.
                t.rod(at, at + Y * 0.08, 0.002, plain(0x8a7a54, 1.));
                t.drum(at, at - Y * 0.10, (0.012, 0.022), plain(darker(tint, 1.3), 1.2), 9);
                for k in 0..5 {
                    let a = k as f32 * 1.256 + r(i);
                    let end = at + V(a.cos() * 0.055, -0.24 - 0.08 * r(i * 7 + k), a.sin() * 0.055);
                    t.drum(at - Y * 0.09, end, (0.018, 0.007 + 0.02 * r(i + k)), plain(darker(tint, 0.7 + 0.6 * r(i * 3 + k)), 1.3), 6);
                }
            }
        }
        "STALL BOOKS" => {
            // Magazines on a string, held by pegs.
            t.cable(V(-l - 0.02, y - 0.05, pv), V(l + 0.02, y - 0.05, pv), 0.05, 0.002, plain(0x8a7a54, 1.));
            for i in 0..11 {
                let u = -1.46 + 0.29 * i as f32 + 0.05 * (r(i) - 0.5);
                if (3..8).contains(&i) {
                    continue;
                }
                let at = V(u, y - 0.075 - 0.02 * (1. - (u / l).powi(2)), pv + 0.004);
                let tint = pick(&[0x7a2a22, 0x2a4458, 0x8a7a4c, 0x3c3a36, 0x6a6a60, 0x5a2a44], seed + i * 11);
                let mut w = t.part(at, 6. * (r(i + 20) - 0.5), 4. * (r(i + 40) - 0.5));
                w.board(V(0., -0.140, 0.), V(0.205, 0.275, 0.004), 0., plain(tint, 0.55));
                w.board(V(0., -0.055, 0.0026), V(0.170, 0.050, 0.001), 0., plain(0xa8a08a, 0.6));
                w.board(V(0.01, -0.170, 0.0026), V(0.150, 0.130, 0.001), 0., plain(darker(tint, 0.55), 0.5));
                for s in [-0.07, 0.07] {
                    w.board(V(s, 0.006, 0.), V(0.009, 0.045, 0.012), 0.001, plain(0x7a5a38, 1.));
                }
            }
        }
        "STALL LUCK" => {
            // Small wooden plates with a wish on each, and bells.
            for rail in 0..2 {
                let h = y - 0.10 - 0.26 * rail as f32;
                for s in [-1., 1.] {
                    let (a, z) = (s * l * 0.98, s * l * 0.58);
                    t.rod(V(a, h, pv), V(z, h, pv), 0.006, Paint(WOOD, 0x4a3424, 1.));
                    if rail == 0 {
                        for u in [a * 0.99, z * 1.02] {
                            t.rod(V(u, h - 0.28, pv), V(u, y + 0.04, pv), 0.003, plain(0x7a1c14, 1.));
                        }
                    }
                    for k in 0..6 {
                        let i = rail * 40 + (s as i32 + 1) * 10 + k;
                        let at = V(a + (z - a) * (k as f32 + 0.5) / 6., h - 0.055 - 0.03 * r(i), pv + 0.006 * (k % 2) as f32);
                        t.rod(at + Y * 0.03, V(at.0, h, pv), 0.0016, plain(0x8a1c14, 1.));
                        let mut w = t.part(at, 30. * (r(i + 5) - 0.5), 0.);
                        if r(i + 9) < 0.72 {
                            w.board(V(0., -0.035, 0.), V(0.085, 0.060, 0.007), 0.001, Paint(WOOD, pick(&[0x7a5c3a, 0x6a4c30, 0x85683f], i), 1.));
                            w.board(V(0., -0.035, 0.0042), V(0.050, 0.035, 0.001), 0., plain(0x3a1610, 1.));
                        } else {
                            w.lathe(V(0., -0.06, 0.), &[(0.020, 0.), (0.021, 0.006), (0.015, 0.030), (0.006, 0.044), (0., 0.046)], metal(0x8a6a30, 0.5), 10);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Every stall has a tray of memories at the end of its counter: thin vials, most of them somebody's.
/// The one that sells nothing else has a rack of them behind glass as well.
fn memories(t: &mut Bench, trade: &str, (l, d, h): (f32, f32, f32), neon: u32, seed: i32) {
    let dark = metal(0x22272c, 0.8);
    let own = trade == "STALL MEMORY";
    let trays: &[(f32, f32, f32)] = if own { &[(0., 0.18, 3.), (0.62, 0.20, -4.), (-0.62, -0.30, 2.)] } else { &[(0.80, -0.62, 6.)] };
    for (n, &(u, v, turn)) in trays.iter().enumerate() {
        // On a short counter it sits in a corner.
        let at = if own { V(u, h, v) } else { V((l - 0.33).max(0.) * u.signum(), h, (d - 0.26) * v) };
        let mut w = t.part(at, turn, 0.);
        let (wide, deep) = (0.44, 0.34);
        w.board(V(0., 0.008, 0.), V(wide, 0.016, deep), 0.003, dark);
        for s in [-1., 1.] {
            w.board(V(s * (wide * 0.5 - 0.006), 0.026, 0.), V(0.012, 0.052, deep), 0.003, dark);
            w.board(V(0., 0.026, s * (deep * 0.5 - 0.006)), V(wide, 0.052, 0.012), 0.003, dark);
        }
        w.board(V(0., 0.028, 0.), V(wide - 0.03, 0.024, deep - 0.03), 0.002, plain(0x18181a, 1.4));
        for i in 0..20 {
            // A few have been sold.
            let r = |k: i32| rand(seed * 17 + n as i32 * 71 + i * 3 + k);
            if r(0) < 0.2 {
                continue;
            }
            let p = V(-0.166 + (i % 5) as f32 * 0.083, 0.036, -0.112 + (i / 5) as f32 * 0.075);
            let (kind, tint) = if r(1) < 0.45 { (PLATE, 0x59636c) } else { (GLOW, darker([neon, 0xd9a8ff, neon][i as usize % 3], 0.75)) };
            w.rod(p, p + Y * 0.058, 0.0068, Paint(kind, tint, 1.));
            w.rod(p + Y * 0.058, p + Y * 0.074, 0.0082, metal(0x8b949d, 0.5));
        }
    }
}

/// The hood above the stove of the noodle bar, and the duct that takes the steam out.
pub(super) fn hood(b: &mut Builder) {
    // Its middle on the back wall, looking north into the shop.
    let t = &mut Bench::new(b, V(10.41, 0., 16.75), 180.);
    let grease = metal(0x59544a, 0.75);
    let (wide, deep, low, lip) = (1.66, 0.74, 2.06, 0.13);
    for s in [-1., 1.] {
        t.board(V(s * wide * 0.5, low + lip * 0.5, deep * 0.5), V(0.012, lip, deep), 0.002, grease);
    }
    t.board(V(0., low + lip * 0.5, deep), V(wide, lip, 0.012), 0.002, grease);
    // Sheet metal that narrows towards the duct.
    let (r, top) = (0.17, 2.62);
    let ring = |k: usize| [(-wide * 0.5, 0.004), (wide * 0.5, 0.004), (wide * 0.5, deep), (-wide * 0.5, deep)][k % 4];
    let neck = |k: usize| [(-r, 0.004), (r, 0.004), (r, 0.004 + 2. * r), (-r, 0.004 + 2. * r)][k % 4];
    for k in 1..4 {
        let at = |s: f32, up: f32| {
            let (a, z, c, e) = (ring(k), ring(k + 1), neck(k), neck(k + 1));
            let mix = |p: f32, q: f32, t: f32| p + (q - p) * t;
            V(mix(mix(a.0, z.0, s), mix(c.0, e.0, s), up), low + lip + (top - low - lip) * up, mix(mix(a.1, z.1, s), mix(c.1, e.1, s), up))
        };
        skin(t, (4, 3), PLATE, 0.8, &at, &|s, up| darker(0x59544a, 0.85 + 0.2 * (1. - up) + 0.05 * (s * 9.).sin()));
    }
    // Filters below it, black with fat, and the gutter that collects it.
    for k in 0..3 {
        t.part(V(-0.52 + 0.52 * k as f32, low + 0.055, deep * 0.5), 0., 14.).board(O, V(0.50, 0.018, deep - 0.08), 0.002, metal(0x2c2824, 1.1));
    }
    t.rod(V(-wide * 0.5, low, deep), V(wide * 0.5, low, deep), 0.010, grease);
    // The duct, in sections with collars, up to the ceiling.
    let mut y = top;
    while y < 3.68 {
        let end = (y + 0.42).min(3.70);
        t.board(V(0., (y + end) * 0.5, 0.004 + r), V(2. * r, end - y - 0.006, 2. * r), 0.004, metal(0x565048, 0.95));
        t.board(V(0., end - 0.012, 0.004 + r), V(2. * r + 0.03, 0.022, 2. * r + 0.02), 0.003, grease);
        y = end;
    }
    // A label from the last inspection.
    t.board(V(-0.48, low + lip * 0.5, deep + 0.007), V(0.11, 0.07, 0.002), 0.0006, plain(0x9a9480, 1.));
}

/// Fruit is not laid on the wet ground: planks on hollow blocks.
pub(super) fn boards(b: &mut Builder, low: V, high: V) {
    let mid = (low + high) * 0.5;
    let t = &mut Bench::new(b, V(mid.0, low.1, mid.2), 90.);
    let (l, d, h) = ((high.2 - low.2) * 0.5, (high.0 - low.0) * 0.5, high.1 - low.1);
    for (k, (u, v)) in [(-0.82, -0.5), (0., -0.5), (0.80, -0.5), (-0.80, 0.55), (0.02, 0.55), (0.84, 0.55)].into_iter().enumerate() {
        let k = k as i32;
        let mut w = t.part(V(u * l, 0., v * d), rand(k * 7) * 12. - 6., 0.);
        let tall = (h - 0.04) * 0.5;
        for level in 0..2 {
            let (y, stone) = (tall * (level as f32 + 0.5), Paint(CONCRETE, pick(&[0x5f605c, 0x54534e, 0x686660], k + level * 5), 0.9));
            for s in [-1., 1.] {
                w.board(V(0., y, s * 0.080), V(0.39, tall - 0.004, 0.030), 0.004, stone);
            }
            for s in [-1., 0., 1.] {
                w.board(V(s * 0.178, y, 0.), V(0.032, tall - 0.004, 0.135), 0.003, stone);
            }
        }
    }
    for k in 0..4 {
        let wide = d * 2. / 4.;
        t.part(V(0.02 * (rand(k) - 0.5), h - 0.02, -d + wide * (k as f32 + 0.5)), 0.6 * (rand(k + 9) - 0.5), 0.)
            .board(O, V(l * 2., 0.036, wide - 0.012), 0.005, Paint(WOOD, darker(0x4c3c2c, 0.8 + 0.5 * rand(k + 5)), 1.));
    }
}

/// A wall of small drawers without fronts: screws, sockets, springs, sorted once. `low` and
/// `high` are the corners of the whole thing, and one looks at it from the east.
pub(super) fn bins(b: &mut Builder, low: V, high: V) {
    let t = &mut Bench::new(b, V(low.0, low.1, (low.2 + high.2) * 0.5), 90.);
    let (long, deep, tall) = (high.2 - low.2, high.0 - low.0, high.1 - low.1);
    let (columns, rows) = (9, 13);
    let (dx, dy) = (long / columns as f32, tall / rows as f32);
    let back = plain(0x1a1916, 1.3);
    t.board(V(0., tall * 0.5, 0.006), V(long, tall, 0.012), 0.002, back);
    for s in [-1., 1.] {
        t.board(V(s * (long * 0.5 - 0.011), tall * 0.5, deep * 0.5), V(0.022, tall, deep), 0.003, Paint(WOOD, 0x4a3a2a, 1.));
    }
    for row in 0..=rows {
        t.board(V(0., (dy * row as f32).clamp(0.009, tall - 0.009), deep * 0.5), V(long - 0.044, 0.018, deep), 0.002, Paint(WOOD, darker(0x54422f, 0.8 + 0.35 * rand(row * 3)), 1.));
    }
    for row in 0..rows {
        for i in 0..columns {
            let r = |k: i32| rand(row * 131 + i * 17 + k);
            // One is always on the bench.
            if r(0) < 0.07 {
                continue;
            }
            let color = darker(pick(&[0x2c4458, 0x2c4458, 0x5c5c56, 0x6a2c22, 0x3d4c36, 0x6a5a34], row * 7 + i / 3), 0.65 + 0.5 * r(1));
            let mid = V((i as f32 + 0.5) * dx - long * 0.5, dy * row as f32 + 0.012, deep - 0.012 - 0.03 * r(2) * r(3));
            let mut w = t.part(mid, (r(4) - 0.5) * 5., 0.);
            let (wide, lip) = (dx - 0.014, dy * 0.42);
            // Front, two sides that rise towards the back, and what is in it.
            w.board(V(0., lip * 0.5, 0.), V(wide, lip, 0.004), 0.0015, plain(color, 0.7));
            for s in [-1., 1.] {
                w.board(V(s * wide * 0.5, lip * 0.62, -0.075), V(0.003, lip * 1.24, 0.15), 0.001, plain(darker(color, 0.8), 0.8));
            }
            let content = pick(&[0x6d6a62, 0x8a7a4a, 0x3a3836, 0x5a3a28, 0x77746c, 0x2a2e32], row * 31 + i);
            w.board(V(0., lip * (0.45 + 0.4 * r(5)), -0.075), V(wide - 0.008, lip * 0.5, 0.14), 0.012, metal(content, 0.7));
            for k in 0..4 {
                let at = V((r(k + 6) - 0.5) * wide * 0.7, lip * (0.72 + 0.4 * r(5)), -0.02 - 0.09 * r(k + 11));
                w.part(at, 180. * r(k + 16), 40. * r(k + 21)).board(O, V(0.030, 0.011, 0.011), 0.002, metal(darker(content, 0.7 + 0.7 * r(k + 26)), 0.6));
            }
            // A label, written by hand and by three different people.
            if r(29) < 0.7 {
                let (long, tilt) = (wide * (0.26 + 0.20 * r(31)), (r(32) - 0.5) * wide * 0.3);
                w.board(V(tilt, lip * 0.52, 0.0025), V(long, lip * 0.34, 0.001), 0.0003, plain(darker(0x8f8a76, 0.6 + 0.4 * r(33)), 0.7));
                w.board(V(tilt, lip * 0.54, 0.0033), V(long * 0.7, 0.0025, 0.0006), 0.0002, plain(0x1c1c22, 0.9));
            }
        }
    }
}

/// The rest of the repair shop in the arcade: its tube, belts and hoses on hooks, and a string
/// of plugs across the entrance, so that nobody forgets what is done here.
pub(super) fn repairs(b: &mut Builder) {
    let t = &mut Bench::new(b, V(16.8, 0., 1.5), 0.);
    batten(t, V(0.02, 2.40, -0.10), 1.22, 90., 0.14, 0xffe0b0, Some(V(0.86, 2.50, -0.95)));
    // Hooks below the lintel, seen against the light.
    t.rod(V(-0.88, 2.33, 1.36), V(0.88, 2.33, 1.36), 0.009, STEEL);
    for i in 0..9 {
        let r = |k: i32| rand(900 + i * 7 + k);
        let u = -0.76 + 0.19 * i as f32 + 0.05 * (r(0) - 0.5);
        if (2..6).contains(&i) {
            // Only short things where people have to duck.
            let long = 0.05 + 0.05 * r(1);
            t.rod(V(u, 2.33, 1.36), V(u, 2.33 - long, 1.36), 0.003, BLACK);
            t.board(V(u, 2.33 - long - 0.018, 1.36), V(0.026, 0.040, 0.022), 0.004, plain(pick(&[0x8a867a, 0x1a1a1c, 0x5a2a20], i), 0.8));
        } else {
            coil(t, V(u, 2.22, 1.36), 0.08 + 0.05 * r(2), pick(&[0x17191b, 0x4a4a46, 0x5a2a1c, 0x24343c], i * 3), 700 + i * 40);
        }
    }
}

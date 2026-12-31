//! The roof of the tower: machines, masts, felt and puddles.
//!
//! Nobody designs a roof. It fills up over the years: a box that blows air into the house, a
//! second one because the first was too weak, a tank, a mast, and pipes from everything to
//! everything on small blocks of rubber. What is flat is covered with felt, laid in sheets a
//! metre wide. Paving slabs show where the mechanics are allowed to walk.
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin::*, structure, Paint};
use joinery::*;
use level::plans::penthouse::{BEACONS, HOODS_OUTSIDE, PALLET, POSTS, REEL, SHELTER};
use std::f32::consts::{PI, TAU};

#[path = "look_rooftop.rs"]
mod rooftop;

const Y5: f32 = 25.;
/// The roof of the house and that of the stairs.
const UP: f32 = 30.;
const HEAD: f32 = 28.5;

const FELT: Paint = Paint(CONCRETE, 0x232529, 0.56);
const ZINC: Paint = metal(0x4c5054, 0.52);
const SHEET: Paint = metal(0x4c5154, 0.58);
const IRON: Paint = metal(0x1d1f22, 0.85);
const RUBBER: Paint = plain(0x101112, 0.9);
const RUST: Paint = metal(0x4a2c1a, 0.95);

/// The lamps on the poles, above the doors and on the corners are built here.
pub fn houses(lamp: &level::Lamp) -> bool {
    let p = lamp.p;
    lamp.circuit == Circuit::Penthouse && p.1 > Y5 && !(p.0.abs() < 11. && p.2 > -64. && p.2 < -42.) && !(p.0 < -12. && p.2 < -62.)
}

fn is(s: &Block, (low, high): (V, V)) -> bool {
    (s.p - (low + high) * 0.5).len() < 0.02
}

pub fn draws(b: &mut Builder, _l: &Level, s: &Block) -> bool {
    let (low, high) = (s.p - s.h, s.p + s.h);
    if !(-18.2..18.2).contains(&s.p.0) || !(-70.2..-33.).contains(&s.p.2) || low.1 < Y5 - 0.05 {
        return false;
    }
    match s.kind {
        Kind::Machine if s.p.0.abs() < 5. => chiller(b, s),
        Kind::Machine if s.h.1 > 1.1 => tank(b, s),
        Kind::Machine => air_handler(b, s),
        Kind::Fitting if is(s, PALLET) => pallet(b),
        Kind::Fitting if is(s, REEL) => reel(b),
        Kind::Fitting if is(s, SHELTER) => shelter_for_smokers(b),
        Kind::Fitting if rooftop::owns(s) => {}
        Kind::Fitting if s.h.0 < 0.07 => {} // the poles, below
        Kind::Fitting => {
            if let Some((p, wide, tall)) = HOODS_OUTSIDE.into_iter().find(|(p, ..)| (*p - s.p).flat().len() < 0.1) {
                hood(b, p, wide, tall);
            } else if s.p.0.abs() > 11. && s.h.0.max(s.h.2) < 1.5 {
                duct(b, s);
            } else {
                return false;
            }
        }
        // The walls of the stairs keep their concrete. Only the lid gets felt.
        Kind::Concrete if (high.1 - HEAD).abs() < 0.02 && s.h.1 < 0.2 => {
            b.sides(low, high, &|n, shade, at| if n.1 > 0.5 { Paint(CONCRETE, 0x17181a, 1.) } else { structure(s.kind, n, at, shade) });
        }
        _ => return false,
    }
    true
}

pub fn build(b: &mut Builder, _l: &Level) {
    felt(b);
    edges(b);
    for (p, beside) in POSTS {
        pole(b, p, beside);
    }
    for (i, p) in BEACONS.into_iter().enumerate() {
        beacon(b, p, i == 0 || i == 2);
    }
    skylight(b);
    rooftop::build(b);
    runs(b);
    stair_head(b);
    // Masts and dishes, where they have a free view of the city.
    mast(b, V(8.4, UP, -60.6), 6.6, &[V(10.9, UP, -63.8), V(10.9, UP, -56.8), V(3.6, UP, -61.4)], 1);
    mast(b, V(-15.6, HEAD, -67.4), 4.8, &[V(-12.2, HEAD, -69.7), V(-12.3, HEAD, -64.4), V(-17.8, HEAD, -64.2)], 2);
    dish(b, V(-9.7, UP, -43.3), 0.95, -150., 32.);
    dish(b, V(-7.5, UP, -43.0), 0.60, -128., 40.);
    dish(b, V(9.9, UP, -43.4), 0.75, 118., 36.);
    dish(b, V(-13.2, HEAD, -63.0), 0.45, 30., 38.);
}

// --- What lies and what stands at the edge ---

/// Roofing felt in sheets, and paths of paving slabs on top of it.
fn felt(b: &mut Builder) {
    for (i, area) in [
        [-17.7, 17.7, -41.86, -33.7], [-17.7, -11.16, -61.9, -41.86], [11.16, 17.7, -64.16, -41.86], [-11.9, 17.7, -69.7, -64.16],
        [-11.9, -11.16, -64.16, -61.9],
    ].into_iter().enumerate() {
        sheets(b, area, Y5, i as i32);
    }
    for (i, area) in [[-11.2, 11.2, -64.2, -46.], [-11.2, 11.2, -43., -41.8], [-11.2, -2., -46., -43.], [2., 11.2, -46., -43.]].into_iter().enumerate() {
        sheets(b, area, UP + 0.003, i as i32 + 7);
    }
    sheets(b, [-18.1, -11.9, -70.1, -61.9], HEAD + 0.003, 12);
    let stone = Paint(CONCRETE, 0x4c4e50, 0.86);
    for area in [
        [-15.5, -14.5, -61.9, -60.4], [-15.5, -11.4, -60.4, -59.4], [-12.4, -11.4, -59.4, -40.9], [-12.4, 12.4, -40.9, -39.9], [-0.5, 0.5, -41.86, -40.9],
        [11.4, 12.4, -56.5, -40.9], [-9.9, -7.0, -65.5, -64.3],
    ] {
        b.slab(V(area[0] + 0.01, Y5 - 0.01, area[2] + 0.01), V(area[1] - 0.01, Y5 + 0.018, area[3] - 0.01), Paint(CONCRETE, 0x0b0c0d, 1.));
        slabs(b, area, Y5 + 0.022, (0.5, 0.5), 0.018, stone);
    }
}

/// One field of felt. The sheets overlap, and black tar has come out of every seam when it was
/// welded. Where water got in, somebody has welded a patch on top. And a patch on the patch.
fn sheets(b: &mut Builder, area: Area, y: f32, sort: i32) {
    let [w, e, n, s] = area;
    slabs(b, area, y, (7.4, 1.02), 0.006, Paint(FELT.0, toned(FELT.1, 1.12), FELT.2));
    let tar = Paint(CONCRETE, 0x08090a, 0.34);
    let (rows, long) = (((s - n) / 1.02).round().max(1.), e - w);
    let deep = (s - n) / rows;
    let r = |i: i32| dice(sort * 131 + i);
    for i in 1..rows as i32 {
        // In pieces, a little wider here and narrower there.
        let mut x = w + 0.02;
        let mut k = 0;
        while x < e - 0.1 {
            let to = (x + 0.7 + 1.5 * r(i * 41 + k)).min(e - 0.02);
            let half = 0.012 + 0.020 * r(i * 43 + k);
            let z = n + deep * i as f32 + 0.006 * (r(i * 47 + k) - 0.5);
            leaf(b, V(x, y + 0.0045, z + half), X * (to - x), Z * (-2. * half), 0.0015, tar);
            x = to;
            k += 1;
        }
    }
    for i in 0..(long * (s - n) / 26.) as i32 {
        let (wide, tall) = (0.35 + 0.9 * r(i * 7 + 400), 0.3 + 0.6 * r(i * 7 + 401));
        let (x, z) = (w + 0.5 + (long - 1.6 - wide).max(0.) * r(i * 7 + 402), n + 0.3 + (s - n - 0.7 - tall).max(0.) * r(i * 7 + 403));
        if x + wide > e - 0.2 || z + tall > s - 0.1 {
            continue;
        }
        leaf(b, V(x - 0.03, y + 0.003, z + tall + 0.03), X * (wide + 0.06), Z * (-tall - 0.06), 0.003, tar);
        leaf(b, V(x, y + 0.004, z + tall), X * wide, Z * -tall, 0.006, Paint(CONCRETE, toned(FELT.1, 0.7 + 0.9 * r(i * 7 + 404)), 0.8));
    }
}

/// The parapet gets a cap of metal, and the felt is turned up behind it. Around the house the
/// same, below its walls.
fn edges(b: &mut Builder) {
    let top = Y5 + 0.9;
    // From corner to corner: where it starts, the way it runs, how long, and the way inwards.
    for (from, along, long, into) in [
        (V(-18., 0., -33.85), X, 36., Z * -1.), (V(-18., 0., -69.85), X, 36., Z), (V(-17.85, 0., -70.), Z, 36., X), (V(17.85, 0., -70.), Z, 36., X * -1.),
    ] {
        let n = 14;
        let each = long / n as f32;
        for i in 0..n {
            let mid = from + along * (each * (i as f32 + 0.5));
            // Where the stairs stand there is a wall and no parapet.
            if mid.0 < -11.9 && mid.2 < -61.9 {
                continue;
            }
            let half = along * (each * 0.5 - 0.002) + into.abs() * 0.185;
            let tone = toned(ZINC.1, 0.86 + 0.24 * dice(i * 3 + long as i32 + from.2 as i32));
            b.slab(V(mid.0, top - 0.055, mid.2) - half, V(mid.0, top + 0.018, mid.2) + half, metal(tone, 0.5));
            // Standing seams.
            let seam = along * 0.007 + into.abs() * 0.190;
            let at = from + along * (each * i as f32);
            b.slab(V(at.0, top - 0.05, at.2) - seam, V(at.0, top + 0.034, at.2) + seam, metal(tone, 0.6));
            // The felt behind it, held by a strip.
            let inner = V(mid.0, Y5, mid.2) + into * 0.15;
            let right = mesh::cross(Y, into);
            leaf(b, inner - right * (each * 0.5), right * each, Y * 0.34, 0.022, Paint(CONCRETE, toned(FELT.1, 0.8 + 0.3 * dice(i + 40)), 0.8));
            leaf(b, inner - right * (each * 0.5) + Y * 0.33, right * each, Y * 0.045, 0.030, metal(0x33373a, 0.6));
        }
        // The wire of the lightning conductor, on small feet.
        b.fine = true;
        let y = top + 0.085;
        let run = |t: f32| from + along * t + into * 0.05 + Y * y;
        let whole = if from.2 < -69. && along == X { (6.1, long) } else if along == Z && from.0 < 0. { (8.2, long) } else { (0., long) };
        thread(b, run(whole.0 + 0.1), run(whole.1 - 0.1), 0.0045, Paint(PLATE, 0x6a6c6c, 1.));
        let mut t = whole.0 + 0.5;
        while t < whole.1 - 0.3 {
            thread(b, run(t) - Y * 0.075, run(t) + Y * 0.006, 0.008, Paint(PLATE, 0x3a3c3e, 1.));
            t += 1.1;
        }
        b.fine = false;
    }
    // Drains: a dark hole with a basket over it.
    for (x, z) in [(-17.2, -39.6), (17.2, -43.0), (-17.2, -58.8), (17.2, -66.4), (3.6, -34.2), (-6.4, -69.2)] {
        let mut k = Bench::new(b, V(x, Y5 + 0.002, z), 0.);
        k.lathe(V(0., 0., 0.), &[(0.16, 0.), (0.15, 0.006), (0.10, 0.006)], IRON, 20);
        k.lathe(V(0., 0., 0.), &[(0.10, 0.0065), (0.001, 0.0066)], plain(0x030303, 1.), 16);
        for i in 0..7 {
            let a = i as f32 * TAU / 7.;
            k.wire(V(a.cos() * 0.095, 0., a.sin() * 0.095), V(a.cos() * 0.03, 0.09, a.sin() * 0.03), 0.004, IRON);
        }
        k.eyelet(V(0., 0.05, 0.), (X, Z), 0.066, 0.004, IRON);
        // Leaves and dirt that the water brought.
        for i in 0..9 {
            let a = i as f32 * 2.4;
            let r = 0.13 + 0.10 * k.dice(i);
            let mut p = k.part(V(a.cos() * r, 0.004, a.sin() * r), 360. * k_dice(i, x), 0.);
            p.slip(V(0., 0., 0.), V(0.05, 0.003, 0.03), plain(0x15110c, 0.5));
        }
    }
    // Around the house: felt, and a strip of metal below the sheets of the wall. Gutters above.
    let (w, e, n, s) = (-11.15, 11.15, -64.15, -41.85);
    for (from, right, long, door) in [
        (V(w, Y5, s), X, e - w, Some(11.15f32)), (V(e, Y5, n), X * -1., e - w, None), (V(w, Y5, n), Z, s - n, None), (V(e, Y5, s), Z * -1., s - n, Some(14.15)),
    ] {
        // Not across the doors.
        let parts = match door {
            Some(d) => vec![(0., d - 0.84), (d + 0.84, long)],
            None => vec![(0., long)],
        };
        for (a, c) in parts {
            leaf(b, from + right * a, right * (c - a), Y * 0.11, 0.05, Paint(CONCRETE, 0x1d1f22, 0.8));
            leaf(b, from + right * a + Y * 0.11, right * (c - a), Y * 0.035, 0.056, metal(0x3a3e41, 0.55));
        }
        leaf(b, from + Y * (UP - Y5 - 0.42), right * long, Y * 0.44, 0.045, metal(0x26292d, 0.55));
        leaf(b, from + Y * (UP - Y5 + 0.0), right * long, Y * 0.05, 0.075, ZINC);
    }
    // Rain runs down at the corners.
    for (x, z) in [(-10.6, -41.76), (10.6, -41.76), (-11.24, -63.4), (11.24, -57.4)] {
        let mut k = Bench::new(b, V(x, Y5, z), 0.);
        k.rod(V(0., 0.16, 0.), V(0., 4.6, 0.), 0.045, SHEET);
        k.cord(V(0., 0.17, 0.), V(if x.abs() > 11. { x.signum() * 0.16 } else { 0. }, 0.05, if x.abs() > 11. { 0. } else { 0.16 }), 0.0, 0.045, SHEET);
        for h in [0.7, 2.3, 3.9] {
            k.lathe(V(0., h, 0.), &[(0.050, 0.), (0.052, 0.004), (0.052, 0.036), (0.050, 0.04)], IRON, 14);
        }
        k.board(V(0., 4.62, 0.), V(0.20, 0.16, 0.16), 0.01, SHEET);
    }
}
fn k_dice(i: i32, x: f32) -> f32 {
    dice(i * 7 + (x * 10.) as i32 + 900)
}

/// A pole with a bent arm and a jar of light under a hat, in a cage.
fn pole(b: &mut Builder, p: V, beside: V) {
    let foot = V(p.0 + beside.0, Y5, p.2 + beside.2);
    let mut k = Bench::new(b, foot, 0.);
    k.slip(V(0., 0.010, 0.), V(0.30, 0.020, 0.30), IRON);
    for (u, v) in [(-0.11, -0.11), (0.11, -0.11), (-0.11, 0.11), (0.11, 0.11)] {
        k.wire(V(u, 0.02, v), V(u, 0.045, v), 0.012, RUST);
    }
    k.rod(V(0., 0., 0.), V(0., 2.72, 0.), 0.042, SHEET);
    k.lathe(V(0., 0., 0.), &[(0.075, 0.02), (0.070, 0.10), (0.044, 0.14)], SHEET, 16);
    // A flap for the electrician, tied shut with wire.
    k.slip(V(0., 0.75, 0.040), V(0.055, 0.22, 0.012), IRON);
    let up = p.1 - Y5;
    let to = beside * -1.;
    let mut last = V(0., 2.70, 0.);
    for i in 1..=6 {
        let a = i as f32 / 6. * PI * 0.5;
        let next = V(to.0 * (1. - a.cos()), 2.70 + 0.22 * a.sin(), to.2 * (1. - a.cos()));
        k.rod(last, next, 0.026, SHEET);
        last = next;
    }
    let c = V(to.0, up, to.2);
    k.rod(last, c + Y * 0.16, 0.026, SHEET);
    k.lathe(c, &[(0.045, 0.17), (0.055, 0.12), (0.20, 0.075), (0.205, 0.062)], SHEET, 24);
    k.lathe(c, &[(0.20, 0.060), (0.05, 0.085)], metal(0x8a8c8a, 0.5), 24);
    // The jar, and the lamp inside it that is almost as wide.
    k.lathe(c, &[(0.001, -0.115), (0.040, -0.105), (0.060, -0.07), (0.066, 0.02), (0.060, 0.07)], Paint(GLOW, 0xbfe0ff, 1.), 18);
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        let at = |r: f32, h: f32| c + V(a.cos() * r, h, a.sin() * r);
        k.wire(at(0.078, 0.07), at(0.080, -0.06), 0.004, IRON);
        k.wire(at(0.080, -0.06), at(0.030, -0.125), 0.004, IRON);
    }
    for (r, h) in [(0.080, 0.0), (0.080, -0.06), (0.030, -0.125)] {
        k.eyelet(c + Y * h, (X, Z), r, 0.004, IRON);
    }
}

/// A red lamp behind thick glass. Those on the corners stand on the parapet.
fn beacon(b: &mut Builder, p: V, shines: bool) {
    let foot = V(p.0, Y5 + 0.918, p.2);
    let mut k = Bench::new(b, foot, 0.);
    let h = p.1 - foot.1;
    k.slip(V(0., 0.008, 0.), V(0.16, 0.016, 0.16), IRON);
    k.wire(V(0., 0., 0.), V(0., h - 0.08, 0.), 0.018, IRON);
    k.lathe(V(0., h, 0.), &[(0.030, -0.09), (0.062, -0.075), (0.062, -0.05), (0.052, -0.045)], IRON, 16);
    let glow = if shines { 0xff2a14 } else { 0x5a0c06 };
    k.lathe(V(0., h, 0.), &[(0.050, -0.045), (0.054, -0.01), (0.050, 0.03), (0.030, 0.058), (0.001, 0.066)], Paint(GLOW, glow, 1.), 16);
    for i in 0..3 {
        let a = i as f32 * PI / 3.;
        let (x, z) = (a.cos() * 0.060, a.sin() * 0.060);
        k.wire(V(x, h - 0.05, z), V(x * 0.9, h + 0.03, z * 0.9), 0.0035, IRON);
        k.wire(V(-x, h - 0.05, -z), V(-x * 0.9, h + 0.03, -z * 0.9), 0.0035, IRON);
        k.wire(V(x * 0.9, h + 0.03, z * 0.9), V(-x * 0.9, h + 0.078, -z * 0.9), 0.0035, IRON);
    }
    k.cord(V(0.02, 0.02, 0.), V(0.02 - p.0.signum() * 0.35, -0.62, 0.02), 0.04, 0.006, RUBBER);
}

// --- Machines ---

/// Four corners with sheet metal between them, seen from both sides. A small gap between the two
/// sides keeps them from fighting over the same pixels.
fn plate(k: &mut Bench, corners: [V; 4], paint: Paint) {
    let p = corners.map(|v| k.at(v.0, v.1, v.2));
    // From the diagonals, because two of the corners may be the same.
    let n = mesh::cross(p[2] - p[0], p[3] - p[1]).unit();
    let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
    let size = p.into_iter().map(|q| (q - mid).abs() * 2.).fold(V(0.01, 0.01, 0.01), |a, q| V(a.0.max(q.0), a.1.max(q.1), a.2.max(q.2)));
    k.b.round(mid, size, paint.0, |batch| {
        batch.color(paint.1, paint.2);
        p.into_iter().for_each(|q| mesh::emit(batch, q + n * 0.0008, n));
        p.into_iter().rev().for_each(|q| mesh::emit(batch, q - n * 0.0008, n * -1.));
    });
}

/// Rust that ran down from a screw: wide at the top, gone at the bottom.
fn weep(k: &mut Bench, at: V, wide: f32, long: f32) {
    if long > 0.02 {
        for (w, l, tint) in [(1.0, 1.0, 0x494841), (0.5, 0.7, 0x4b3b2c)] {
            let z = at.2 + if w < 1. { 0.0009 } else { 0. };
            let end = V(at.0 + wide * 0.12, at.1 - long * l, z);
            plate(k, [V(at.0 - wide * w * 0.5, at.1, z), end, end, V(at.0 + wide * w * 0.5, at.1, z)], plain(tint, 1.));
        }
    }
}

/// Where a machine breathes in: blades against birds, and a hood against the rain.
fn mouth(k: &mut Bench, at: V, (w, h): (f32, f32), skin: Paint) {
    let mut m = k.part(at, 0., 0.);
    m.slip(V(0., 0., 0.002), V(w, h, 0.004), plain(0x050506, 1.));
    for t in [-1., 1.] {
        m.slip(V(t * (w * 0.5 + 0.014), 0., 0.014), V(0.040, h + 0.068, 0.028), IRON);
        m.slip(V(0., t * (h * 0.5 + 0.014), 0.014), V(w + 0.068, 0.040, 0.028), IRON);
    }
    // Blades that let air in and water not. Behind them it is dark.
    let count = (h / 0.062) as i32;
    for i in 0..count {
        let y = h * ((i as f32 + 0.5) / count as f32 - 0.5);
        let mut blade = m.part(V(0., y, 0.016), 0., -38.);
        blade.slip(V(0., 0., 0.), V(w - 0.004, 0.003, 0.052), plain(toned(skin.1, 0.55 + 0.2 * dice(i)), 0.7));
    }
    let (deep, drop, top) = (0.27_f32, 0.19_f32, h * 0.5 + 0.11);
    let lid = deep.hypot(drop);
    let mut roof = m.part(V(0., top, 0.), 0., -(drop / deep).atan().to_degrees());
    roof.slip(V(0., 0., lid * 0.5), V(w + 0.15, 0.005, lid), skin);
    roof.slip(V(0., -0.014, lid), V(w + 0.15, 0.032, 0.005), skin);
    for t in [-1., 1.] {
        let u = t * (w * 0.5 + 0.072);
        let foot = V(u, h * 0.5 - 0.20, 0.);
        plate(&mut m, [V(u, top, 0.), V(u, top - drop, deep), V(u, top - drop - 0.03, deep), foot], skin);
        weep(&mut m, V(t * w * 0.42, top - 0.004, 0.001), 0.02, 0.05);
    }
}

/// A box that takes in air, dries it, warms it and blows it into the house. Doors on one side,
/// slats on the other, and on top the fan that never stops.
fn air_handler(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let thin = V(0.045, 0., 0.045); // or the light would look for small things on its sides in the dark inside
    b.solids_for_light.push(bake::Solid::new(low + thin, high - thin, SHEET));
    // The doors look at the house.
    let mut k = Bench::new(b, V(s.p.0, low.1, s.p.2), if s.p.0 < 0. { 90. } else { -90. });
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let paint = if s.p.0 < 0. { 0x6c706a } else { 0x64696d };
    // Painted sheet: smooth, without the joints that a wall of plates has.
    let skin = |i: i32| plain(toned(paint, 0.60 + 0.34 * dice(i + long as i32 * 31)), 0.55);
    // It stands on two girders, and those on pads of rubber.
    for t in [-1., 1.] {
        k.slip(V(0., 0.10, t * (deep * 0.5 - 0.22)), V(long - 0.04, 0.10, 0.08), IRON);
        for i in 0..4 {
            k.slip(V((i as f32 / 3. - 0.5) * (long - 0.5), 0.025, t * (deep * 0.5 - 0.22)), V(0.22, 0.05, 0.16), RUBBER);
        }
    }
    let (from, to) = (0.15, tall - 0.03);
    k.board(V(0., (from + to) * 0.5, 0.), V(long - 0.06, to - from, deep - 0.06), 0.01, skin(0));
    k.board(V(0., to + 0.012, 0.), V(long, 0.036, deep), 0.008, skin(1));
    let n = (long / 1.0).round() as i32;
    let each = (long - 0.06) / n as f32;
    let mid = (from + to) * 0.5;
    for side in [1., -1.] {
        let v = side * (deep * 0.5 - 0.03);
        for i in 0..=n {
            // Posts between the sections.
            let u = (i as f32 / n as f32 - 0.5) * (long - 0.06);
            k.slip(V(u, mid, v + side * 0.006), V(0.055, to - from, 0.03), metal(0x2f3234, 0.6));
        }
        for h in [from + 0.03, to - 0.03] {
            k.slip(V(0., h, v + side * 0.006), V(long - 0.06, 0.055, 0.03), metal(0x2f3234, 0.6));
        }
        for i in 0..n {
            let u = ((i as f32 + 0.5) / n as f32 - 0.5) * (long - 0.06);
            let (w, h) = (each - 0.075, to - from - 0.13);
            // Slats on the side of the weather and in one field of the front.
            if side < 0. || i == n - 1 {
                k.slip(V(u, mid, v - side * 0.004), V(w, h, 0.02), plain(0x060607, 1.));
                let count = (h / 0.085) as i32;
                for j in 0..count {
                    let y = mid - h * 0.5 + (j as f32 + 0.5) * h / count as f32;
                    let mut p = k.part(V(u, y, v + side * 0.012), 0., side * -34.);
                    p.slip(V(0., 0., 0.), V(w - 0.01, 0.006, 0.088), skin(j + i * 7));
                }
                continue;
            }
            k.board(V(u, mid, v + side * 0.010), V(w, h, 0.03), 0.008, skin(i + 3));
            // Hinges on the left, two handles on the right that are turned to open it.
            for q in [-0.32, 0.32] {
                k.wire(V(u - w * 0.5 - 0.004, mid + h * q - 0.045, v + side * 0.030), V(u - w * 0.5 - 0.004, mid + h * q + 0.045, v + side * 0.030), 0.011, IRON);
                k.stud(V(u + w * 0.5 - 0.055, mid + h * q, v + side * 0.022), V(u + w * 0.5 - 0.055, mid + h * q, v + side * 0.040), (0.022, 0.018), IRON, 12);
                k.slip(V(u + w * 0.5 - 0.055, mid + h * q - 0.035, v + side * 0.046), V(0.022, 0.11, 0.014), plain(0x121212, 0.6));
            }
            if i == 1 {
                // A round window, so that one can see whether the fan still turns.
                k.eyelet(V(u, mid + 0.18, v + side * 0.028), (X, Y), 0.115, 0.012, IRON);
                k.drum(V(u, mid + 0.18, v + side * 0.020), V(u, mid + 0.18, v + side * 0.029), (0.11, 0.11), plain(0x07090a, 0.05), 20);
            }
        }
    }
    // The ends: two sheets with screws all around, a plate with numbers, a bent corner.
    for side in [1., -1.] {
        let mut e = k.part(V(side * (long * 0.5 - 0.03), 0., 0.), side * 90., 0.);
        for v in [-deep * 0.5 + 0.03, 0., deep * 0.5 - 0.03] {
            e.slip(V(v, mid, 0.006), V(0.055, to - from, 0.03), metal(0x2f3234, 0.6));
        }
        for h in [from + 0.03, to - 0.03] {
            e.slip(V(0., h, 0.006), V(deep - 0.06, 0.055, 0.03), metal(0x2f3234, 0.6));
        }
        // One half breathes in, the other is a door for whoever changes the filters.
        let (w, h) = (deep * 0.5 - 0.10, to - from - 0.13);
        let half = |i: i32| (i as f32 - 0.5) * (deep * 0.5 - 0.02);
        for i in [0, 1] {
            e.board(V(half(i), mid, 0.008), V(w, h, 0.024), 0.006, skin(i + 21 + side as i32 * 3));
        }
        mouth(&mut e, V(half(1), mid + h * 0.12, 0.021), (w - 0.26, h * 0.46), skin(27));
        let (u, wide, high) = (half(0), w - 0.34, h - 0.22);
        e.board(V(u, mid, 0.034), V(wide, high, 0.030), 0.010, skin(24));
        for t in [-1., 1.] {
            let y = mid + t * high * 0.34;
            e.wire(V(u - wide * 0.5 - 0.004, y - 0.05, 0.044), V(u - wide * 0.5 - 0.004, y + 0.05, 0.044), 0.012, IRON);
            // Two latches that are turned a quarter. The lower one was not closed all the way.
            let mut latch = e.part(V(u + wide * 0.5 - 0.06, y, 0.049), 0., 0.);
            latch.stud(V(0., 0., 0.), V(0., 0., 0.018), (0.024, 0.020), IRON, 12);
            let lean = if t < 0. { 0.045 } else { 0. };
            latch.wire(V(-lean * 0.4, 0.03, 0.024), V(lean, -0.085, 0.030), 0.009, plain(0x121212, 0.6));
            latch.slip(V(0.058, 0., -0.004), V(0.03, 0.06, 0.012), IRON);
        }
        // How much the filters hold back: a clock with two thin hoses.
        e.drum(V(u - 0.10, mid + high * 0.30, 0.048), V(u - 0.10, mid + high * 0.30, 0.074), (0.052, 0.050), plain(0x141516, 0.5), 20);
        e.drum(V(u - 0.10, mid + high * 0.30, 0.074), V(u - 0.10, mid + high * 0.30, 0.0755), (0.042, 0.042), plain(0x9a978c, 0.4), 20);
        e.wire(V(u - 0.10, mid + high * 0.30 - 0.004, 0.0765), V(u - 0.075, mid + high * 0.30 + 0.026, 0.0765), 0.0014, plain(0x5a120c, 0.5));
        for t in [-1., 1.] {
            e.cord(V(u - 0.10 + t * 0.02, mid + high * 0.30 - 0.05, 0.062), V(u - 0.10 + t * 0.10, mid + high * 0.02, 0.050), 0.03, 0.0035, plain(0x2c3a3e, 0.4));
        }
        // A plate with numbers, and a sticker that nobody has read since.
        e.slip(V(u + 0.16, mid + high * 0.31, 0.0505), V(0.17, 0.11, 0.003), metal(0x8a8a84, 0.45));
        for i in 0..5 {
            e.slip(V(u + 0.14 + 0.01 * (i % 2) as f32, mid + high * 0.31 + 0.036 - 0.018 * i as f32, 0.0525), V(0.10 + 0.03 * dice(i + 70), 0.005, 0.0006), plain(0x1a1a18, 0.7));
        }
        for (d, tint) in [(0.0, 0x0c0c0a), (0.009, 0x7a5f12)] {
            let y = mid + high * 0.08;
            plate(&mut e, [V(u + 0.07 + d, y + d * 0.6, 0.0500 + d * 0.06), V(u + 0.21 - d, y + d * 0.6, 0.0500 + d * 0.06), V(u + 0.14, y + 0.121 - d * 1.1, 0.0500 + d * 0.06), V(u + 0.14, y + 0.121 - d * 1.1, 0.0500 + d * 0.06)], plain(tint, 0.8));
        }
        e.slip(V(u + 0.14, mid + high * 0.08 + 0.052, 0.0520), V(0.010, 0.040, 0.0004), plain(0x0c0c0a, 0.8));
        e.slip(V(u + 0.14, mid + high * 0.08 + 0.022, 0.0520), V(0.010, 0.010, 0.0004), plain(0x0c0c0a, 0.8));
        // Screws, and what the rain has washed out of them.
        for i in [0, 1] {
            for q in 0..5 {
                for t in [-1., 1.] {
                    let (x, y) = (half(i) + t * (w * 0.5 - 0.035), mid + (q as f32 / 4. - 0.5) * (h - 0.08));
                    e.stud(V(x, y, 0.018), V(x, y, 0.026), (0.010, 0.008), IRON, 6);
                    let r = |j: i32| dice(i * 100 + q * 10 + j + t as i32 * 3 + side as i32 * 500);
                    if r(1) > 0.25 {
                        weep(&mut e, V(x, y - 0.006, 0.0212), 0.008 + 0.009 * r(2), (0.07 + 0.40 * r(3) * r(3)).min(y - from - 0.06));
                    }
                }
            }
        }
        // Eyes for the crane that once lifted it up here.
        for v in [-1., 1.] {
            e.slip(V(v * (deep * 0.5 - 0.10), to + 0.055, -0.02), V(0.09, 0.09, 0.012), IRON);
            e.eyelet(V(v * (deep * 0.5 - 0.10), to + 0.10, -0.02), (X, Y), 0.026, 0.008, IRON);
        }
    }
    // The control box, with one small light and a cable that comes from the ground.
    let u = -long * 0.5 + 0.03 + each * 0.5;
    let v = deep * 0.5 + 0.055;
    k.board(V(u, 1.16, v), V(0.36, 0.48, 0.14), 0.008, metal(0x5a5e5c, 0.6));
    k.slip(V(u, 1.16, v + 0.072), V(0.33, 0.45, 0.006), metal(0x6a6e70, 0.55));
    k.stud(V(u + 0.12, 1.16, v + 0.07), V(u + 0.12, 1.16, v + 0.088), (0.014, 0.014), IRON, 12);
    k.slip(V(u - 0.10, 1.32, v + 0.0765), V(0.010, 0.010, 0.003), Paint(GLOW, 0x3aa860, 1.));
    k.slip(V(u - 0.07, 1.32, v + 0.0765), V(0.010, 0.010, 0.003), plain(0x3a0c08, 0.3));
    k.slip(V(u, 1.02, v + 0.0762), V(0.09, 0.08, 0.001), plain(0x8a6a14, 0.8));
    k.slip(V(u, 1.02, v + 0.0770), V(0.012, 0.045, 0.001), plain(0x0c0c0a, 0.8));
    for (i, q) in [-0.09, -0.03, 0.05].into_iter().enumerate() {
        k.rod(V(u + q, 0.0, v - 0.01), V(u + q, 0.93, v - 0.01), 0.013 - 0.002 * i as f32, metal(0x56595a, 0.6));
    }
    // The fan on top: a collar, blades in the dark, and a guard that has been stepped on.
    let r = 0.52;
    let c = V(long * 0.5 - 0.80, tall, -0.55);
    fan(&mut k, c, r);
    if long > 4.5 {
        fan(&mut k, c - X * 1.25, r);
    }
    // Pipes for warm and cold water, wrapped in silver, through the roof beside it.
    for (i, v) in [-0.35, -0.12].into_iter().enumerate() {
        let u = -long * 0.5 - 0.16;
        let h = 0.62 + 0.26 * i as f32;
        k.rod(V(u, 0., v), V(u, h, v), 0.062, metal(0x6a6c6a, 0.45));
        k.cord(V(u, h - 0.004, v), V(-long * 0.5 + 0.03, h + 0.05, v), -0.03, 0.062, metal(0x6a6c6a, 0.45));
        k.lathe(V(u, 0., v), &[(0.13, 0.), (0.13, 0.03), (0.07, 0.10), (0.064, 0.14)], Paint(CONCRETE, 0x1b1c1e, 0.7), 16);
        for q in [0.22, 0.44] {
            k.lathe(V(u, q, v), &[(0.063, 0.), (0.065, 0.003), (0.065, 0.018), (0.063, 0.021)], IRON, 14);
        }
        k.eyelet(V(u, h - 0.02, v + 0.10), (X, Y), 0.05, 0.007, metal([0x5a1a14, 0x1c3450][i], 0.7));
        k.wire(V(u, h - 0.02, v + 0.05), V(u, h - 0.02, v + 0.10), 0.008, IRON);
    }
}

/// A fan that blows upwards: `mid` is the middle of its opening.
fn fan(k: &mut Bench, mid: V, r: f32) {
    k.lathe(mid, &[(r + 0.05, 0.), (r + 0.05, 0.10), (r + 0.02, 0.17), (r, 0.17), (r - 0.01, 0.04)], SHEET, 32);
    k.lathe(mid, &[(r - 0.01, 0.025), (0.001, 0.026)], plain(0x050505, 1.), 24);
    k.lathe(mid, &[(0.09, 0.03), (0.09, 0.11), (0.06, 0.125), (0.001, 0.128)], IRON, 16);
    for i in 0..5 {
        let a = i as f32 * TAU / 5. + 0.3;
        let mut p = k.part(mid + Y * 0.075, a.to_degrees(), 0.);
        for j in 0..4 {
            // Every blade is twisted: steep at the hub, flat at the tip.
            let q = 0.13 + j as f32 * 0.098;
            let mut t = p.part(V(0., 0., q), 0., 0.);
            let tilt = 0.036 - 0.006 * j as f32;
            t.sheet(V(-0.075, -tilt, -0.05), V(0.15, tilt * 2., 0.), V(0., 0., 0.10), metal(0x24272a, 0.6));
        }
    }
    for i in 0..5 {
        k.eyelet(mid + Y * 0.178, (X, Z), r * (0.2 + 0.2 * i as f32), 0.0035, metal(0x5c5f60, 0.5));
    }
    for i in 0..4 {
        let a = i as f32 * PI / 4.;
        let d = V(a.cos(), 0., a.sin()) * r;
        k.wire(mid - d + Y * 0.182, mid + d + Y * 0.182, 0.0045, metal(0x5c5f60, 0.5));
    }
}

/// The square duct from the top of an air handler into the wall of the house, in sections with
/// flanges, sealed with too much tar.
fn duct(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.slab(low, high, metal(0x474b4d, 0.55));
    let long = s.h.0 > 1.;
    let (along, across) = if long { (X, V(0., 1., 1.)) } else { (Y, V(1., 0., 1.)) };
    let n = if long { 3 } else { 1 };
    let size = high - low;
    for i in 0..=n {
        let p = low + along * (size.dot(along) * i as f32 / n as f32);
        let a = p - along * 0.012 - across * 0.028;
        let c = p + along * 0.012 + across * 0.028 + V(size.0 * across.0, size.1 * across.1, size.2 * across.2);
        b.slab(a, c, metal(0x35393b, 0.6));
    }
    if long {
        // Two diagonal folds in every sheet keep it from booming.
        for i in 0..n {
            let x = |t: f32| low.0 + size.0 * (i as f32 + t) / n as f32;
            for z in [low.2 - 0.002, high.2 + 0.002] {
                for (y0, y1) in [(low.1, high.1), (high.1, low.1)] {
                    thread(b, V(x(0.04), y0 + (y1 - y0) * 0.06, z), V(x(0.96), y0 + (y1 - y0) * 0.94, z), 0.005, Paint(PLATE, 0x54585a, 1.));
                }
            }
        }
        // The collar at the wall.
        let x = if low.0 < 0. { high.0 } else { low.0 };
        b.slab(V(x - 0.05, low.1 - 0.09, low.2 - 0.09), V(x + 0.05, high.1 + 0.09, high.2 + 0.09), Paint(CONCRETE, 0x131415, 0.6));
        // A strut from below, at the free end.
        let x = low.0 + size.0 * 0.5;
        for z in [low.2 + 0.06, high.2 - 0.06] {
            let wall = if low.0 < 0. { -11.17 } else { 11.17 };
            thread(b, V(x, low.1 - 0.02, z), V(wall, low.1 - 0.85, z), 0.016, Paint(PLATE, 0x2a2d2f, 1.));
        }
    }
}

/// A hood over a shaft: a kerb, a neck, and a hat of spun metal.
fn hood(b: &mut Builder, foot: V, wide: f32, tall: f32) {
    let r = wide * 0.5;
    b.solids_for_light.push(bake::Solid::new(foot - V(r, 0., r) * 0.8, foot + V(r * 0.8, tall, r * 0.8), SHEET));
    let mut k = Bench::new(b, foot, 3.);
    k.board(V(0., 0.15, 0.), V(wide * 0.92, 0.30, wide * 0.92), 0.01, Paint(CONCRETE, 0x1e2023, 0.8));
    k.board(V(0., 0.315, 0.), V(wide, 0.05, wide), 0.006, ZINC);
    k.lathe(V(0., 0., 0.), &[(r * 0.62, 0.33), (r * 0.60, 0.36), (r * 0.60, tall * 0.70)], SHEET, 24);
    // Slats all around the neck, dark between them.
    for i in 0..4 {
        let h = tall * 0.52 + 0.05 * i as f32;
        k.lathe(V(0., h, 0.), &[(r * 0.61, 0.0), (r * 0.74, -0.018), (r * 0.74, -0.012), (r * 0.61, 0.010)], SHEET, 24);
    }
    k.lathe(V(0., 0., 0.), &[(r * 0.90, tall * 0.70), (r * 1.0, tall * 0.70 + 0.015), (r * 0.98, tall * 0.80), (r * 0.72, tall * 0.92), (r * 0.36, tall * 0.985), (0.001, tall)], ZINC, 28);
    k.lathe(V(0., 0., 0.), &[(r * 0.60, tall * 0.71), (r * 0.90, tall * 0.70)], plain(0x060606, 1.), 24);
    for i in 0..4 {
        let a = i as f32 * PI * 0.5 + 0.78;
        k.wire(V(a.cos() * r * 0.52, 0.33, a.sin() * r * 0.52) * 1.15, V(a.cos() * r * 0.84, tall * 0.71, a.sin() * r * 0.84), 0.007, IRON);
    }
    // Soot below, where the wind presses it down.
    k.lathe(V(0.03, 0.0035, 0.05), &[(r * 1.75, 0.), (0.001, 0.0002)], Paint(CONCRETE, 0x141416, 0.5), 22);
}

/// Water for the sprinklers of eight storeys: a tank of pressed panels on girders, every seam
/// with its row of bolts, and every row with its trace of rust.
fn tank(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let base = low.1 + 0.38;
    b.solids_for_light.push(bake::Solid::new(V(low.0, base, low.2), high, SHEET));
    let mut k = Bench::new(b, V(s.p.0, low.1, s.p.2), 0.);
    let half = s.h.0;
    for i in 0..4 {
        let u = (i as f32 / 3. - 0.5) * (half * 2. - 0.2);
        for (h, w) in [(0.355, 0.13), (0.205, 0.13)] {
            k.slip(V(u, h, 0.), V(w, 0.014, half * 2.), IRON);
        }
        k.slip(V(u, 0.28, 0.), V(0.012, 0.15, half * 2.), IRON);
        for v in [-half + 0.25, 0., half - 0.25] {
            k.board(V(u, 0.10, v), V(0.28, 0.20, 0.28), 0.01, Paint(CONCRETE, 0x34363a, 1.));
        }
    }
    k.slip(V(0., 0.37, 0.), V(half * 2., 0.02, half * 2.), IRON);
    let up = high.1 - base;
    let wall = V(half * 2., up, half * 2.);
    b.slab(V(low.0 + 0.05, base, low.2 + 0.05), high - V(0.05, 0.04, 0.05), metal(0x3a3d3a, 0.7));
    for out in [X, X * -1., Z, Z * -1.] {
        let right = mesh::cross(Y, out);
        let corner = V(s.p.0, base, s.p.2) + out * (half - 0.05) - right * half;
        let (nx, ny) = (3, 2);
        let (w, h) = (wall.0 / nx as f32, up / ny as f32);
        for i in 0..nx {
            for j in 0..ny {
                let r = dice(seed(corner) + i * 5 + j * 11);
                let p = corner + right * (w * i as f32) + Y * (h * j as f32);
                let paint = metal(toned(0x474b46, 0.82 + 0.34 * r), 0.66);
                leaf(b, p + right * 0.035 + Y * 0.035, right * (w - 0.07), Y * (h - 0.07), 0.018, paint);
                // Every panel is pressed into a flat pyramid.
                let mid = p + right * (w * 0.5) + Y * (h * 0.5) + out * 0.052;
                b.round(mid, right.abs() * w + Y * h + out.abs() * 0.05, PLATE, |batch| {
                    batch.color(paint.1, paint.2);
                    let at = |u: f32, v: f32| p + right * (w * u) + Y * (h * v) + out * 0.018;
                    let ring = [at(0.12, 0.12), at(0.88, 0.12), at(0.88, 0.88), at(0.12, 0.88)];
                    for q in 0..4 {
                        let (a, c) = (ring[q], ring[(q + 1) % 4]);
                        let n = mesh::cross(c - a, mid - a).unit();
                        batch.normal(n.0, n.1, n.2);
                        for v in [a, c, mid, mid] {
                            batch.vertex(v);
                        }
                    }
                });
            }
        }
        // Flanges with bolts, and the rust that runs from them.
        for i in 0..=nx {
            let p = corner + right * (w * i as f32);
            b.slab(p - right.abs() * 0.006 - out.abs() * 0.045, p + Y * up + right.abs() * 0.006 + out.abs() * 0.045, metal(0x35383a, 0.8));
        }
        for j in 0..=ny {
            let p = corner + Y * (h * j as f32);
            let (a, c) = (p - out * 0.02, p + right * wall.0 + out * 0.045);
            let (l, u) = (V(a.0.min(c.0), a.1 - 0.006, a.2.min(c.2)), V(a.0.max(c.0), a.1 + 0.006, a.2.max(c.2)));
            b.slab(l, u, metal(0x35383a, 0.8));
        }
        b.fine = true;
        for i in 0..=nx {
            for q in 0..9 {
                let p = corner + right * (w * i as f32) + Y * (up * (q as f32 + 0.5) / 9.) + out * 0.030;
                thread(b, p - right * 0.017, p + right * 0.017, 0.009, Paint(PLATE, if dice(i * 13 + q) > 0.5 { 0x5a3a24 } else { 0x4a4d4c }, 1.));
            }
        }
        for j in 0..=ny {
            for q in 0..15 {
                let p = corner + right * (wall.0 * (q as f32 + 0.5) / 15.) + Y * (h * j as f32) + out * 0.030;
                thread(b, p - Y * 0.017, p + Y * 0.017, 0.009, Paint(PLATE, if dice(j * 17 + q) > 0.5 { 0x5a3a24 } else { 0x4a4d4c }, 1.));
            }
        }
        b.fine = false;
    }
    let mut k = Bench::new(b, V(s.p.0, high.1 - 0.04, s.p.2), 0.);
    k.board(V(0., 0.02, 0.), V(half * 2. + 0.05, 0.04, half * 2. + 0.05), 0.006, metal(0x33373a, 0.6));
    k.board(V(0.8, 0.075, 0.7), V(0.66, 0.07, 0.66), 0.012, SHEET);
    k.slip(V(0.8, 0.120, 1.0), V(0.12, 0.02, 0.05), IRON);
    k.cord(V(-0.8, 0.02, -0.8), V(-0.8, 0.02, -0.5), -0.28, 0.035, SHEET);
    // The glass that shows how full it is, the pipe out, and its red wheel.
    let mut k = Bench::new(b, V(low.0, low.1, s.p.2), -90.);
    k.wire(V(-0.95, 0.55, 0.075), V(-0.95, 2.2, 0.075), 0.011, plain(0x3a4444, 0.08));
    k.wire(V(-0.95, 0.55, 0.0755), V(-0.95, 1.28, 0.0755), 0.0118, plain(0x101c20, 0.08));
    for h in [0.52, 2.2] {
        k.wire(V(-0.95, h, 0.0), V(-0.95, h, 0.085), 0.017, BRASS);
    }
    for i in 0..12 {
        k.slip(V(-0.915, 0.62 + 0.13 * i as f32, 0.068), V(if i % 3 == 0 { 0.05 } else { 0.03 }, 0.006, 0.002), plain(0x8a887c, 0.8));
    }
    k.rod(V(0.7, 0.56, 0.02), V(0.7, 0.56, 0.24), 0.055, SHEET);
    k.lathe(V(0.7, 0.44, 0.24), &[(0.075, 0.), (0.085, 0.02), (0.085, 0.20), (0.06, 0.24), (0.018, 0.27), (0.018, 0.40)], metal(0x3a2a22, 0.8), 16);
    k.eyelet(V(0.7, 0.84, 0.24), (X, Z), 0.10, 0.011, metal(0x6a1a12, 0.65));
    for a in [0f32, 2.1, 4.2] {
        k.wire(V(0.7, 0.84, 0.24), V(0.7 + a.cos() * 0.10, 0.84, 0.24 + a.sin() * 0.10), 0.008, metal(0x6a1a12, 0.65));
    }
    k.rod(V(0.7, 0.0, 0.24), V(0.7, 0.46, 0.24), 0.055, SHEET);
    k.lathe(V(0.7, 0., 0.24), &[(0.12, 0.), (0.12, 0.025), (0.06, 0.06)], RUST, 14);
}

/// Four big fans in a row over a coil. It carries the warmth of the archive out into the rain.
fn chiller(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.solids_for_light.push(bake::Solid::new(low + Y * 0.5, high, SHEET));
    // The controls look at the house.
    let mut k = Bench::new(b, V(s.p.0, low.1, s.p.2), 0.);
    let (long, deep, tall) = (s.h.0 * 2., s.h.2 * 2., s.h.1 * 2.);
    for t in [-1., 1.] {
        k.slip(V(0., 0.11, t * (deep * 0.5 - 0.07)), V(long, 0.16, 0.08), IRON);
        for i in 0..5 {
            k.slip(V((i as f32 / 4. - 0.5) * (long - 0.4), 0.015, t * (deep * 0.5 - 0.07)), V(0.20, 0.03, 0.16), RUBBER);
        }
    }
    let n = 4;
    let each = long / n as f32;
    for i in 0..=n {
        for t in [-1., 1.] {
            k.slip(V((i as f32 / n as f32 - 0.5) * (long - 0.06), tall * 0.5 + 0.06, t * (deep * 0.5 - 0.03)), V(0.06, tall - 0.18, 0.06), SHEET);
        }
    }
    // Below, the compressors and their pipes in the dark.
    k.slip(V(0., 0.21, 0.), V(long - 0.1, 0.03, deep - 0.1), IRON);
    for u in [-1.9, 0.2] {
        k.drum(V(u - 0.55, 0.45, 0.35), V(u + 0.55, 0.45, 0.35), (0.19, 0.19), metal(0x2b2e30, 0.6), 22);
        for q in [-0.4, 0.4] {
            k.drum(V(u + q - 0.02, 0.45, 0.35), V(u + q + 0.02, 0.45, 0.35), (0.205, 0.205), IRON, 22);
        }
        k.cord(V(u + 0.3, 0.63, 0.35), V(u + 1.0, 0.72, 0.6), -0.05, 0.022, metal(0x6e4526, 0.6));
        k.cord(V(u - 0.3, 0.63, 0.35), V(u - 0.8, 0.70, 0.7), -0.06, 0.028, plain(0x121314, 0.9));
    }
    // The coil: thousands of fins, seen as fine lines, bent where somebody leaned a ladder.
    for t in [-1., 1.] {
        k.slip(V(0., 1.10, t * (deep * 0.5 - 0.07)), V(long - 0.10, 0.80, 0.04), Paint(RIBBED, 0x2a2d30, 0.8));
        for h in [0.71, 1.49] {
            k.slip(V(0., h, t * (deep * 0.5 - 0.035)), V(long - 0.02, 0.05, 0.05), SHEET);
        }
        for i in 0..n * 9 {
            let u = ((i as f32 + 0.5) / (n * 9) as f32 - 0.5) * (long - 0.14);
            k.wire(V(u, 0.72, t * (deep * 0.5 - 0.040)), V(u, 1.48, t * (deep * 0.5 - 0.040)), 0.0035, metal(0x74787a, 0.55));
        }
    }
    for t in [-1., 1.] {
        k.board(V(t * (long * 0.5 - 0.02), 1.06, 0.), V(0.03, 0.92, deep - 0.10), 0.006, metal(0x64686a, 0.6));
    }
    k.board(V(0., tall - 0.02, 0.), V(long, 0.05, deep), 0.008, metal(0x5c6164, 0.6));
    for i in 0..n {
        fan(&mut k, V((i as f32 + 0.5) * each - long * 0.5, tall, 0.), 0.58);
    }
    // The controls, a label, a small green eye.
    k.board(V(2.35, 0.95, deep * 0.5 + 0.02), V(0.62, 0.78, 0.12), 0.008, metal(0x5a5e60, 0.6));
    k.slip(V(2.35, 0.95, deep * 0.5 + 0.082), V(0.58, 0.74, 0.006), metal(0x6e7476, 0.55));
    k.slip(V(2.26, 1.20, deep * 0.5 + 0.0855), V(0.16, 0.07, 0.003), plain(0x07090a, 0.1));
    for i in 0..5 {
        k.slip(V(2.205 + 0.026 * i as f32, 1.20, deep * 0.5 + 0.0873), V(0.012, 0.026, 0.0006), Paint(GLOW, 0x1f5a34, 1.));
    }
    k.slip(V(2.50, 1.20, deep * 0.5 + 0.0855), V(0.012, 0.012, 0.003), Paint(GLOW, 0x3aa860, 1.));
    k.stud(V(2.56, 0.95, deep * 0.5 + 0.082), V(2.56, 0.95, deep * 0.5 + 0.10), (0.016, 0.016), IRON, 12);
    // Two silver pipes go up and across to the house, above everybody's head.
    for (i, u) in [-2.55, -2.28].into_iter().enumerate() {
        let (up, wall) = (2.62 + 0.24 * i as f32, -64.17 - s.p.2);
        let silver = metal(0x686a68, 0.45);
        k.rod(V(u, 0.9, deep * 0.5 - 0.20), V(u, up, deep * 0.5 - 0.20), 0.07, silver);
        k.rod(V(u, up, deep * 0.5 - 0.27), V(u, up, wall), 0.07, silver);
        k.lathe(V(u, up - 0.075, deep * 0.5 - 0.20), &[(0.072, 0.), (0.082, 0.02), (0.082, 0.13), (0.072, 0.15)], silver, 16);
        let mut h = 1.75;
        while h < up - 0.2 {
            k.lathe(V(u, h, deep * 0.5 - 0.20), &[(0.071, 0.), (0.074, 0.004), (0.074, 0.022), (0.071, 0.026)], IRON, 14);
            h += 0.45;
        }
        for q in 1..5 {
            let v = deep * 0.5 - 0.20 + (wall - deep * 0.5 + 0.20) * q as f32 / 5.;
            k.drum(V(u, up, v - 0.012), V(u, up, v + 0.012), (0.074, 0.074), IRON, 14);
        }
    }
    k.slip(V(-2.415, 2.52, 1.75), V(0.62, 0.035, 0.06), IRON);
    k.wire(V(-2.70, 2.52, 1.75), V(-2.70, 2.0, wall_gap(s)), 0.012, IRON);
}
/// From the middle of the chiller to the wall of the house.
fn wall_gap(s: &Block) -> f32 {
    -64.17 - s.p.2
}

// --- What runs from here to there ---

/// Conduits on blocks, a tray of cables along the wall, pipes beside the parapet.
fn runs(b: &mut Builder) {
    b.fine = true;
    // Three conduits along the west side, from the stairs to the air handler.
    let mut n = 0;
    for (i, x) in [-17.46, -17.40, -17.33].into_iter().enumerate() {
        let r = [0.018, 0.014, 0.022][i];
        let y = Y5 + 0.105 + r;
        thread(b, V(x, y, -61.8), V(x, y, -46.9 + 0.1 * i as f32), r, Paint(PLATE, [0x54575a, 0x3a3d40, 0x4a4d4e][i], 1.));
        let z = -46.9 + 0.1 * i as f32;
        thread(b, V(x, y, z), V(-15.9, y, z), r, Paint(PLATE, [0x54575a, 0x3a3d40, 0x4a4d4e][i], 1.));
    }
    let mut z = -61.2;
    while z < -47. {
        n += 1;
        let t = (dice(n * 3) - 0.5) * 0.06;
        b.brick(V(-17.40 + t, Y5 + 0.05, z), V(0.30, 0.10, 0.13), RUBBER);
        b.brick(V(-17.40, Y5 + 0.146, z), V(0.24, 0.006, 0.03), ZINC);
        z += 1.45;
    }
    // Two wrapped pipes along the east side, from the tank to the other one.
    for (i, x) in [17.32, 17.52].into_iter().enumerate() {
        let y = Y5 + 0.20;
        let silver = 0x5e605f;
        b.rod(V(x, y, -58.4), V(x, y, -48.6), 0.072, PLATE, silver);
        for (z, way) in [(-58.4, -1.), (-48.6, 1.)] {
            b.rod(V(x, y + 0.01, z), V(x, Y5, z + way * 0.05), 0.072, PLATE, silver);
            let mut k = Bench::new(b, V(x, Y5, z + way * 0.05), 0.);
            k.lathe(V(0., 0., 0.), &[(0.15, 0.), (0.14, 0.03), (0.08, 0.06)], Paint(CONCRETE, 0x17181a, 0.7), 14);
        }
        for j in 0..10 {
            let z = -58. + j as f32 * 1.02 + 0.2 * i as f32;
            b.rod(V(x, y, z - 0.010), V(x, y, z + 0.010), 0.076, PLATE, 0x33373a);
        }
    }
    for j in 0..5 {
        let z = -57.6 + j as f32 * 2.1;
        b.brick(V(17.42, Y5 + 0.045, z), V(0.46, 0.09, 0.14), RUBBER);
        b.brick(V(17.42, Y5 + 0.110, z), V(0.42, 0.04, 0.04), ZINC);
    }
    // The tray along the west wall of the house, above the windows, and the one in the east.
    for (x, way, z0, z1, y) in [(-11.17, -1., -63.8, -42.2, 29.12), (11.17, 1., -63.6, -57.3, 28.2)] {
        let side = |d: f32, h: f32, z: f32| V(x + way * d, y + h, z);
        for d in [0.06, 0.30] {
            b.slab(side(d, 0., z0) - X * 0.002, side(d, 0.05, z1) + X * 0.002, ZINC);
        }
        let count = ((z1 - z0) / 0.32) as i32;
        for i in 0..=count {
            let z = z0 + (z1 - z0) * i as f32 / count as f32;
            thread(b, side(0.06, 0.008, z), side(0.30, 0.008, z), 0.006, Paint(PLATE, 0x4c5054, 1.));
            if i % 5 == 0 {
                thread(b, side(0., -0.16, z), side(0.29, -0.004, z), 0.010, Paint(PLATE, 0x2a2d2f, 1.));
                thread(b, side(0., 0., z), side(0.30, -0.002, z), 0.010, Paint(PLATE, 0x2a2d2f, 1.));
            }
        }
        for i in 0..6 {
            let r = 0.010 + 0.009 * dice(i + 210);
            let d = 0.09 + 0.035 * i as f32;
            let mut from = side(d, 0.014 + r, z0);
            for j in 1..=12 {
                let to = side(d + (dice(i * 17 + j) - 0.5) * 0.03, 0.014 + r, z0 + (z1 - z0) * j as f32 / 12.);
                thread(b, from, to, r, Paint(PLASTER, [0x14161a, 0x181512, 0x101214, 0x2a1512, 0x15181a, 0x1c1c1c][i as usize], 1.));
                from = to;
            }
        }
    }
    b.fine = false;
    // From the tray down to the breaker.
    let mut k = Bench::new(b, V(11.17, Y5, -60.6), 90.);
    for (i, u) in [-0.10, -0.04, 0.03, 0.09].into_iter().enumerate() {
        k.rod(V(u, 1.6, 0.035), V(u, 3.2, 0.035), 0.012 + 0.003 * (i % 2) as f32, metal(0x4a4d4e, 0.6));
    }
    for h in [1.9, 2.6, 3.1] {
        k.slip(V(0., h, 0.05), V(0.30, 0.03, 0.010), IRON);
    }
}

/// Four posts of a lattice, arms with whips and flat boxes, a red light on top, and three wires
/// that keep it standing.
fn mast(b: &mut Builder, foot: V, tall: f32, anchors: &[V], sort: i32) {
    let mut k = Bench::new(b, foot, 20. * sort as f32);
    let steel = metal(0x3c4043, 0.7);
    k.board(V(0., 0.04, 0.), V(0.62, 0.08, 0.62), 0.008, Paint(CONCRETE, 0x3a3c40, 1.));
    let leg = |i: usize, h: f32| {
        let a = i as f32 * TAU / 3.;
        let r = 0.16 - 0.05 * h / tall;
        V(a.cos() * r, h, a.sin() * r)
    };
    for i in 0..3 {
        k.wire(leg(i, 0.08), leg(i, tall), 0.014, steel);
    }
    let steps = (tall / 0.30) as i32;
    for j in 0..steps {
        let (h0, h1) = (0.08 + (tall - 0.1) * j as f32 / steps as f32, 0.08 + (tall - 0.1) * (j + 1) as f32 / steps as f32);
        for i in 0..3 {
            k.wire(leg(i, h0), leg((i + 1) % 3, h1), 0.006, steel);
            if j % 2 == 0 {
                k.wire(leg(i, h0), leg((i + 1) % 3, h0), 0.006, steel);
            }
        }
    }
    // The wires, each with a turnbuckle and a clamp above its ring.
    for a in anchors {
        let d = *a - foot;
        let up = V(0., tall * 0.72, 0.);
        let mut w = Bench::new(b, foot, 0.);
        w.wire(up, d + Y * 0.10, 0.0042, metal(0x6a6d6e, 0.6));
        let on = |t: f32| up + (d + Y * 0.10 - up) * t;
        w.wire(on(0.93), on(0.965), 0.012, steel);
        w.slip(d + Y * 0.02, V(0.16, 0.04, 0.16), IRON);
        w.eyelet(d + Y * 0.07, (X, Y), 0.035, 0.007, steel);
    }
    let mut k = Bench::new(b, foot, 20. * sort as f32);
    // Arms: two flat boxes that listen, and whips of different lengths.
    for (i, (h, a)) in [(0.66, 20f32), (0.66, 200.), (0.84, 110.), (0.84, 290.)].into_iter().enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let (from, to) = (V(0., tall * h, 0.), V(c * 0.62, tall * h, s * 0.62));
        k.wire(from, to, 0.014, steel);
        k.wire(from - Y * 0.35, to * 1. - V(c * 0.2, 0.02, s * 0.2), 0.009, steel);
        if i < 2 {
            let mut p = k.part(to, 90. - a, 4.);
            p.wire(V(0., -0.40, -0.05), V(0., 0.42, -0.05), 0.018, steel);
            p.board(V(0., 0., 0.02), V(0.20, 1.05, 0.09), 0.02, plain(0x5e605e, 0.7));
            p.cord(V(0.04, -0.52, 0.02), V(0.02, -0.62, -0.35), 0.10, 0.007, RUBBER);
        } else {
            let whip = 0.9 + 0.5 * k.dice(i as i32 + sort);
            k.wire(to - Y * 0.10, to + Y * 0.16, 0.016, plain(0x2a2c2e, 0.7));
            k.wire(to + Y * 0.16, to + Y * whip, 0.0055, plain(0x6a6b68, 0.6));
        }
    }
    // An old aerial for a television nobody has any more.
    if sort == 2 {
        let h = tall * 0.46;
        k.wire(V(0., h, 0.), V(1.15, h, 0.), 0.010, metal(0x6a6d6e, 0.6));
        for i in 0..9 {
            let u = 0.20 + 0.11 * i as f32;
            let w = 0.44 - 0.026 * i as f32;
            let bend = if i == 6 { 0.09 } else { 0. };
            k.wire(V(u, h, -w), V(u + bend, h, w), 0.0045, metal(0x6a6d6e, 0.6));
        }
    }
    k.cord(V(0.12, tall * 0.8, 0.02), V(0.14, 0.12, 0.05), 0.0, 0.012, RUBBER);
    k.cord(V(-0.05, tall * 0.62, 0.12), V(-0.03, 0.12, 0.16), 0.0, 0.009, RUBBER);
    k.cord(V(0.14, 0.12, 0.05), V(0.75, 0.02, 0.5), 0.03, 0.012, RUBBER);
    // The red light that belongs on everything this high.
    k.lathe(V(0., tall, 0.), &[(0.13, 0.), (0.13, 0.02), (0.05, 0.03), (0.05, 0.06)], IRON, 16);
    k.lathe(V(0., tall, 0.), &[(0.045, 0.06), (0.052, 0.10), (0.046, 0.15), (0.001, 0.175)], Paint(GLOW, 0xff2a14, 1.), 14);
}

/// A dish on a short leg: `turn` is the direction it looks in, `up` how far it looks up.
fn dish(b: &mut Builder, foot: V, r: f32, turn: f32, up: f32) {
    let mut k = Bench::new(b, foot, turn);
    let h = r * 0.95 + 0.1;
    // Held down by paving slabs, because nobody wanted to drill into the roof.
    for (u, v) in [(-0.34, 0.), (0.34, 0.), (0., -0.40)] {
        k.board(V(u, 0.075, v), V(0.40, 0.05, 0.40), 0.006, Paint(CONCRETE, 0x3a3c3f, 1.));
    }
    k.wire(V(-0.52, 0.035, 0.), V(0.52, 0.035, 0.), 0.018, IRON);
    k.wire(V(0., 0.035, 0.12), V(0., 0.035, -0.58), 0.018, IRON);
    k.rod(V(0., 0.03, 0.), V(0., h, 0.), 0.030, ZINC);
    k.wire(V(0., h * 0.65, -0.02), V(0., 0.04, -0.45), 0.012, ZINC);
    // Leaning forward by 90 degrees minus `up`.
    let mut p = k.part(V(0., h, 0.06), 0., up - 90.);
    let shell = plain(0x5a5c5a, 0.66);
    let bowl = |t: f32| (r * t, 0.24 * r * t * t);
    let inside: Vec<(f32, f32)> = [1.0f32, 0.8, 0.6, 0.4, 0.2, 0.002].iter().map(|t| bowl(*t)).collect();
    let outside: Vec<(f32, f32)> = [0.002f32, 0.2, 0.4, 0.6, 0.8, 1.0].iter().map(|t| (bowl(*t).0, bowl(*t).1 - 0.012)).collect();
    p.lathe(V(0., 0., 0.), &inside, shell, 32);
    p.lathe(V(0., 0., 0.), &outside, plain(0x3c3e3e, 0.8), 32);
    p.lathe(V(0., 0., 0.), &[(r - 0.004, 0.24 * r - 0.012), (r + 0.010, 0.24 * r - 0.004), (r + 0.004, 0.24 * r + 0.006), (r - 0.004, 0.24 * r + 0.002)], shell, 32);
    let tip = V(0., r * 0.92, 0.);
    for i in 0..3 {
        let a = i as f32 * TAU / 3. + 0.5;
        p.wire(V(a.cos() * r * 0.97, 0.24 * r, a.sin() * r * 0.97), tip, 0.007, ZINC);
    }
    p.lathe(tip, &[(0.030, -0.10), (0.036, -0.07), (0.036, 0.03), (0.020, 0.05), (0.001, 0.05)], plain(0x2a2c2e, 0.6), 14);
    p.lathe(V(0., 0., 0.), &[(0.07, -0.10), (0.09, -0.02), (0.05, 0.0)], IRON, 14);
    k.cord(V(0., h + 0.05, 0.05), V(0.10, 0.05, -0.20), 0.05, 0.007, RUBBER);
}

/// A kerb and a frame of steel around the glass above the living room.
fn skylight(b: &mut Builder) {
    let mut k = Bench::new(b, V(0., UP, -44.5), 0.);
    let (w, d) = (4., 3.);
    for t in [-1., 1.] {
        k.board(V(0., 0.10, t * (d * 0.5 + 0.09)), V(w + 0.36, 0.26, 0.18), 0.012, SHEET);
        k.board(V(t * (w * 0.5 + 0.09), 0.10, 0.), V(0.18, 0.26, d), 0.012, SHEET);
        k.slip(V(0., 0.236, t * (d * 0.5 + 0.09)), V(w + 0.40, 0.02, 0.22), ZINC);
        k.slip(V(t * (w * 0.5 + 0.09), 0.236, 0.), V(0.22, 0.02, d), ZINC);
        // What the panes lie on.
        k.slip(V(0., -0.03, t * (d * 0.5 - 0.025)), V(w, 0.05, 0.05), IRON);
        k.slip(V(t * (w * 0.5 - 0.025), -0.03, 0.), V(0.05, 0.05, d), IRON);
        // Bars, far enough apart for somebody in a hurry.
        k.slip(V(t * 0.72, -0.028, 0.), V(0.035, 0.05, d), IRON);
    }
    for i in 0..8 {
        for t in [-1., 1.] {
            k.lathe(V((i as f32 - 3.5) * 0.52, 0.246, t * (d * 0.5 + 0.09)), &[(0.012, 0.), (0.010, 0.006), (0.001, 0.008)], IRON, 8);
        }
    }
}

/// Above the door to the stairs: a small roof, a lamp, and everything that was ever screwed on.
fn stair_head(b: &mut Builder) {
    // A cap of metal on the walls.
    for (low, high) in [
        (V(-18.16, HEAD - 0.06, -61.98), V(-11.84, HEAD + 0.03, -61.84)), (V(-18.16, HEAD - 0.06, -70.16), V(-11.84, HEAD + 0.03, -70.02)),
        (V(-18.16, HEAD - 0.06, -70.16), V(-18.02, HEAD + 0.03, -61.84)), (V(-11.98, HEAD - 0.06, -70.16), V(-11.84, HEAD + 0.03, -61.84)),
    ] {
        b.slab(low, high, ZINC);
    }
    let mut k = Bench::new(b, V(-15., Y5, -61.9), 0.);
    k.board(V(0., 2.98, 0.42), V(2.2, 0.05, 0.86), 0.008, SHEET);
    k.slip(V(0., 2.94, 0.84), V(2.2, 0.09, 0.02), ZINC);
    for t in [-1., 1.] {
        k.wire(V(t * 0.95, 2.95, 0.74), V(t * 0.95, 2.36, 0.02), 0.014, IRON);
    }
    // The lamp under it.
    k.lathe(V(0., 0., 0.28), &[(0.10, 2.955), (0.10, 2.90), (0.088, 2.885)], IRON, 18);
    k.lathe(V(0., 0., 0.28), &[(0.001, 2.80), (0.05, 2.812), (0.078, 2.845), (0.085, 2.888)], Paint(GLOW, 0xd8e4e8, 1.), 18);
    // A keypad that nobody uses, conduits, and a sign that has lost its letters.
    k.board(V(1.12, 1.42, 0.02), V(0.13, 0.19, 0.04), 0.006, metal(0x3a3d3f, 0.6));
    for i in 0..12 {
        k.slip(V(1.085 + 0.035 * (i % 3) as f32, 1.375 + 0.032 * (i / 3) as f32, 0.042), V(0.022, 0.020, 0.005), plain(0x1a1c1e, 0.6));
    }
    k.wire(V(1.12, 1.51, 0.02), V(1.12, 3.4, 0.02), 0.011, metal(0x4a4d4e, 0.6));
    k.slip(V(-1.62, 1.62, 0.006), V(0.42, 0.30, 0.008), plain(0x6a5c2a, 0.8));
    k.slip(V(-1.62, 1.69, 0.011), V(0.34, 0.035, 0.002), plain(0x15140f, 0.9));
    for i in 0..3 {
        k.slip(V(-1.64 + 0.02 * i as f32, 1.61 - 0.035 * i as f32, 0.011), V(0.28 - 0.05 * i as f32, 0.010, 0.002), plain(0x15140f, 0.9));
    }
    for (u, h) in [(-1.43, 1.74), (-1.07, 1.74), (-1.43, 1.50), (-1.07, 1.50)] {
        k.stud(V(u, h, 0.008), V(u, h, 0.014), (0.008, 0.008), IRON, 8);
    }
    // Two pipes for bad air, each with a bent neck.
    let mut k = Bench::new(b, V(-16.9, HEAD, -65.2), 0.);
    for (u, h, r) in [(0., 0.75, 0.055), (0.34, 0.5, 0.045)] {
        k.rod(V(u, 0., 0.), V(u, h, 0.), r, SHEET);
        k.cord(V(u, h - 0.01, 0.), V(u, h - 0.05, 0.24), -0.10, r, SHEET);
        k.lathe(V(u, 0., 0.), &[(r * 2.6, 0.), (r * 2.4, 0.03), (r * 1.05, 0.07)], Paint(CONCRETE, 0x17181a, 0.7), 14);
    }
}

/// Behind the house, out of the wind: a sheet of tin on two brackets, a lamp in a cage.
fn shelter_for_smokers(b: &mut Builder) {
    let (low, high) = SHELTER;
    b.solids_for_light.push(bake::Solid::new(low, high, SHEET));
    let mut k = Bench::new(b, V((low.0 + high.0) * 0.5, Y5, high.2 - 0.02), 180.);
    let (wide, deep, top) = (high.0 - low.0, high.2 - low.2, high.1 - Y5);
    // Corrugated tin: every other wave is a strip of its own.
    let n = 33;
    for i in 0..n {
        let u = ((i as f32 + 0.5) / n as f32 - 0.5) * wide;
        let h = if i % 2 == 0 { top - 0.012 } else { top - 0.036 };
        let tone = if (11..19).contains(&i) { 0x4a3a2c } else { 0x43474a };
        k.slip(V(u, h, deep * 0.5), V(wide / n as f32 + 0.004, 0.012, deep), metal(toned(tone, 0.9 + 0.2 * k.dice(i)), 0.72));
    }
    for t in [-1., 0., 1.] {
        let u = t * (wide * 0.5 - 0.16);
        k.slip(V(u, top - 0.075, deep * 0.5), V(0.045, 0.05, deep - 0.05), IRON);
        k.wire(V(u, top - 0.10, deep * 0.72), V(u, top - 0.85, 0.03), 0.016, IRON);
        k.slip(V(u, top - 0.50, 0.022), V(0.06, 0.90, 0.012), IRON);
    }
    k.slip(V(0., top - 0.075, deep - 0.05), V(wide - 0.06, 0.05, 0.045), IRON);
    // The lamp on the wall. Moths would be nice.
    let (u, h) = ((low.0 + high.0) * 0.5 + 8.5, 2.12);
    k.board(V(u, h + 0.02, 0.03), V(0.15, 0.22, 0.05), 0.012, IRON);
    k.cushion(V(u, h + 0.01, 0.095), V(0.11, 0.17, 0.09), Paint(GLOW, 0xffa850, 1.));
    for q in [-0.055, 0.0, 0.055] {
        k.cord(V(u + q, h + 0.115, 0.05), V(u + q, h - 0.10, 0.05), 0.0, 0.004, IRON);
        k.wire(V(u + q, h + 0.10, 0.145), V(u + q, h - 0.085, 0.145), 0.004, IRON);
        for t in [0.10, -0.085] {
            k.wire(V(u + q, h + t, 0.05), V(u + q, h + t, 0.145), 0.004, IRON);
        }
    }
    k.wire(V(u, h + 0.13, 0.03), V(u, top - 0.05, 0.03), 0.010, metal(0x4a4d4e, 0.6));
    // Ends of cigarettes, mostly beside the tub, and burn marks on the wall.
    b.fine = true;
    for i in 0..58 {
        let r = |j: i32| dice(i * 9 + j + 4000);
        let near = V(-7.45, 0., -64.95);
        let far = V(-9.0 + 1.6 * r(4), 0., -65.1 + 0.5 * r(5));
        let at = if r(6) > 0.45 { near + V((r(0) - 0.5) * 0.9, 0., (r(1) - 0.7) * 0.6) } else { far };
        let a = r(2) * TAU;
        let d = V(a.cos(), 0., a.sin()) * 0.011;
        let p = V(at.0, Y5 + 0.027, at.2);
        thread(b, p - d, p + d * 0.2, 0.0042, Paint(PLASTER, 0x6a5030, 1.));
        thread(b, p + d * 0.2, p + d * (0.6 + r(3)), 0.0040, Paint(PLASTER, 0x8a867c, 1.));
    }
    b.fine = false;
}

/// Felt that has been waiting on its pallet since spring, wrapped in plastic.
fn pallet(b: &mut Builder) {
    let (low, high) = PALLET;
    // Smaller than the canvas, or its folds would lie in their own shadow.
    b.solids_for_light.push(bake::Solid::new(low + V(0.13, 0.14, 0.13), high - V(0.13, 0.12, 0.13), RUBBER));
    let mid = (low + high) * 0.5;
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 4.);
    let pine = |i: i32| Paint(WOOD, toned(0x4e4030, 0.8 + 0.4 * dice(i + 330)), 1.);
    for i in 0..3 {
        k.slip(V(0., 0.012, (i as f32 - 1.) * 0.34), V(1.2, 0.022, 0.10), pine(i));
        for u in [-0.52, 0., 0.52] {
            k.slip(V(u, 0.063, (i as f32 - 1.) * 0.34), V(0.14, 0.08, 0.10), pine(i + 5));
        }
    }
    for i in 0..7 {
        k.slip(V((i as f32 - 3.) * 0.181, 0.115, 0.), V(0.10, 0.022, 0.80), pine(i + 9));
    }
    for i in 0..5 {
        for j in 0..3 {
            // One roll is missing, and its neighbour has moved into the gap.
            if (i, j) == (4, 2) {
                continue;
            }
            let (u, v) = ((i as f32 - 2.) * 0.225 + if (i, j) == (3, 2) { 0.05 } else { 0. }, (j as f32 - 1.) * 0.235);
            let h = 0.98 + 0.03 * k.dice(i * 3 + j);
            k.lathe(V(u, 0.126, v), &[(0.108, 0.), (0.110, 0.01), (0.110, h - 0.01), (0.106, h), (0.052, h), (0.048, h - 0.06), (0.001, h - 0.06)], Paint(CONCRETE, toned(0x1d1f22, 0.8 + 0.5 * k.dice(i + j * 7)), 0.8), 16);
            k.lathe(V(u, 0.126, v), &[(0.1105, 0.42), (0.1105, 0.62)], plain([0x6a665a, 0x5a2a1c, 0x6a665a][j as usize], 0.8), 16);
        }
    }
    // Under a canvas that the wind has pulled up on one side.
    let green = plain(0x272e28, 0.42);
    tarpaulin(b, V(mid.0, low.1, mid.2), (0.615, 0.41), (1.155, 0.42), green, 3);
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 4.);
    for t in [-1., 1.] {
        k.cord(V(-0.68, 0.72, t * 0.44), V(0.68, 0.74, t * 0.44), 0.05, 0.007, plain(0x4a4436, 0.9));
        k.cord(V(t * 0.68, 0.73, -0.44), V(t * 0.68, 0.72, 0.44), 0.04, 0.007, plain(0x4a4436, 0.9));
    }
    k.cord(V(0.68, 0.74, 0.44), V(0.80, 0.02, 0.62), 0.04, 0.007, plain(0x4a4436, 0.9));
}

/// Two rounds of planks and the rest of a cable as thick as an arm. The mechanics used it as a
/// table, until somebody else needed the chairs.
fn reel(b: &mut Builder) {
    let (low, high) = REEL;
    let mid = (low + high) * 0.5;
    let r = (high.0 - low.0) * 0.5;
    b.solids_for_light.push(bake::Solid::new(low + V(0.18, 0.05, 0.18), high - V(0.18, 0.05, 0.18), RUBBER));
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 23.);
    let tall = high.1 - low.1;
    let pine = |i: i32| Paint(WOOD, toned(0x5a4b38, 0.72 + 0.5 * dice(i + 510)), 1.);
    for (h, flip) in [(0.022, false), (tall - 0.022, true)] {
        // Planks beside each other, each as long as the circle is wide there.
        let n = 7;
        for i in 0..n {
            let v = ((i as f32 + 0.5) / n as f32 - 0.5) * r * 2.;
            let half = (r * r - (v.abs() + 0.02).powi(2)).max(0.02).sqrt();
            let mut p = k.part(V(0., h, 0.), if flip { 90. } else { 0. }, 0.);
            p.slip(V(0., 0., v), V(half * 2., 0.022, 2. * r / n as f32 - 0.006), pine(i + flip as i32 * 9));
        }
        k.lathe(V(0., h, 0.), &[(r - 0.012, -0.020), (r, -0.018), (r, 0.018), (r - 0.012, 0.020)], pine(3), 40);
        k.lathe(V(0., h, 0.), &[(0.10, 0.012), (0.10, 0.020), (0.045, 0.021), (0.045, 0.0)], IRON, 18);
        for i in 0..6 {
            let a = i as f32 * TAU / 6.;
            k.lathe(V(a.cos() * 0.26, h, a.sin() * 0.26), &[(0.022, 0.010), (0.022, 0.020), (0.001, 0.023)], RUST, 6);
        }
    }
    // The cable, turn above turn, not quite full.
    let mut wound = vec![(0.24, 0.045)];
    for i in 0..13 {
        let h = 0.045 + (tall - 0.09) * (i as f32 + 0.5) / 13.;
        let out = 0.40 - if i > 8 { 0.055 } else { 0. };
        wound.extend([(out - 0.012, h - 0.024), (out + 0.012, h - 0.010), (out + 0.012, h + 0.010), (out - 0.012, h + 0.024)]);
    }
    wound.push((0.24, tall - 0.045));
    k.lathe(V(0., 0., 0.), &wound, plain(0x111214, 0.5), 36);
    let black = plain(0x111214, 0.5);
    let way = [V(0.29, 0.30, 0.31), V(0.38, 0.17, 0.40), V(0.47, 0.075, 0.45), V(0.58, 0.032, 0.46), V(0.71, 0.026, 0.42), V(0.83, 0.026, 0.32), V(0.93, 0.026, 0.18), V(1.05, 0.026, 0.07)];
    for w in way.windows(2) {
        k.rod(w[0], w[1], 0.026, black);
    }
    // Cut with a saw: a bright end of copper.
    k.wire(way[7], way[7] + (way[7] - way[6]).unit() * 0.004, 0.017, metal(0x9a5a30, 0.45));
    // A mug full of rain, and the cards of a game that was given up.
    k.lathe(V(0.24, tall, -0.18), &[(0.034, 0.), (0.041, 0.006), (0.041, 0.092), (0.037, 0.094), (0.036, 0.080), (0.001, 0.080)], plain(0x5c5a50, 0.3), 18);
    for i in 0..9 {
        let (u, v) = (-0.10 + 0.22 * dice(i + 540), 0.02 + 0.26 * dice(i + 550));
        let mut p = k.part(V(u, tall + 0.0006 * i as f32, v), 360. * dice(i + 560), 0.);
        p.slip(V(0., 0.0015, 0.), V(0.058, 0.0006, 0.088), plain(if i % 3 == 0 { 0x3a1a18 } else { 0x7a776c }, 0.5));
    }
}

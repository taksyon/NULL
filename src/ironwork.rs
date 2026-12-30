//! Sheet metal in the streets: roller shutters, the casings of the blowers, switch cabinets,
//! lamp troughs, the gate above the underpass.
//!
//! What makes metal look like metal is that it is never flat. A sheet bulges between its screws,
//! a shutter has the dents of everybody who ever parked in front of it, and a highlight wanders
//! across both. Rust begins at edges and runs down with the rain, the street splashes up to the
//! knee. All of that is in the colours and the normals of the points here, so it costs no
//! texture, and no two sheets are alike.
use super::*;
use backstreet::{batten, darker};
use bake::{Patch, Shape};
use carpenter::{metal, plain, Bench};
use fittings::{shelter, skin::*, Builder, Paint};
use mesh::{cross, emit};
use std::f32::consts::{PI, TAU};

const STEEL: Paint = metal(0x5b6061, 0.9);
const RUST: Paint = metal(0x573b2a, 1.15);
const BLACK: Paint = plain(0x0c0d0f, 0.9);
const RUBBER: Paint = plain(0x141517, 0.8);

fn rand(i: i32) -> f32 {
    chance(i as u32)
}
/// Soft spots of any size, from 0 to 1.
pub(super) fn cloud(x: f32, y: f32, seed: i32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| rand((i as i32 + a).wrapping_mul(7919) ^ (j as i32 + b).wrapping_mul(104_729) ^ seed.wrapping_mul(31_337));
    let (low, high) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u, at(0, 1) + (at(1, 1) - at(0, 1)) * u);
    low + (high - low) * v
}
pub(super) fn blend(a: u32, b: u32, k: f32) -> u32 {
    let k = k.clamp(0., 1.);
    let f = |s: u32| {
        let (p, q) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((p + (q - p) * k) as u32) << s
    };
    f(16) | f(8) | f(0)
}
/// What years of rain make of painted metal. `u` runs along the sheet, `y` is the height above
/// the street, `edge` the distance to the nearest edge, `rust` how neglected it is (0 to 1).
pub(super) fn worn(tint: u32, (u, y): (f32, f32), edge: f32, rust: f32, seed: i32) -> u32 {
    // Runs are narrow across and long downwards.
    let runs = cloud(u * 19., y * 0.9, seed) * (0.45 + 0.75 * cloud(u * 4.3, y * 0.6, seed + 1));
    let spots = cloud(u * 8., y * 8., seed + 2);
    let splash = (1. - y / 0.55).clamp(0., 1.);
    let bare = (runs * 1.25 + spots * 0.55 + (1. - edge / 0.05).clamp(0., 1.) * 0.45 + splash * 0.35 + rust * 0.8 - 1.32) * 2.4;
    let dirt = 1. - 0.42 * splash - 0.30 * cloud(u * 2.6, y * 1.7, seed + 3) - 0.16 * runs;
    blend(darker(tint, dirt), blend(0x5a3822, 0x24160f, spots * 1.3 - 0.2), bare)
}

/// A curved sheet given point by point: `at` and `tint` for s and k from 0 to 1. Seen from the
/// front only, and lit like a flat wall, so it may be as large as one likes.
fn sheet(t: &mut Bench, count: (usize, usize), kind: f32, gloss: f32, at: &dyn Fn(f32, f32) -> V, tint: &dyn Fn(f32, f32) -> u32) {
    plate(t, count, kind, gloss, [at(0., 0.), at(1., 0.), at(0., 1.)], at, tint);
}
/// The same for a piece whose points do not run from corner to corner, such as a plate around a
/// hole. Its light is worked out for the flat piece with the corners `flat`.
fn plate(t: &mut Bench, (n, m): (usize, usize), kind: f32, gloss: f32, flat: [V; 3], at: &dyn Fn(f32, f32) -> V, tint: &dyn Fn(f32, f32) -> u32) {
    const E: f32 = 0.0015;
    let mut points = Vec::with_capacity((n + 1) * (m + 1));
    let (mut low, mut high) = (V(1e9, 1e9, 1e9), V(-1e9, -1e9, -1e9));
    for j in 0..=m {
        for i in 0..=n {
            let (s, k) = (i as f32 / n as f32, j as f32 / m as f32);
            let q = at(s, k);
            let slope = cross(at(s + E, k) - at(s - E, k), at(s, k + E) - at(s, k - E)).unit();
            let (p, normal) = (t.at(q.0, q.1, q.2), t.way(slope.0, slope.1, slope.2));
            low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
            high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
            points.push((p, normal, tint(s, k)));
        }
    }
    let mid = (low + high) * 0.5;
    let shade = shelter(mid);
    let [p, u, v] = flat.map(|q| t.at(q.0, q.1, q.2));
    let shape = Shape::Flat { p, u: u - p, v: v - p, n: t.way(0., 0., 1.), step: bake::spacing(shade) };
    let cell = t.b.cell(mid, low, high);
    cell.batch.tex(kind, shade, 0.);
    let first = cell.batch.count();
    for j in 0..m {
        for i in 0..n {
            for (i, j) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                let (p, normal, c) = points[j * (n + 1) + i];
                cell.batch.color(c, gloss);
                emit(&mut cell.batch, p, normal);
            }
        }
    }
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
}

/// A flat piece of painted sheet metal from corner to corner, `d` in front of the wall. It
/// swells a little between its edges, and its paint has seen better days.
pub(super) fn panel(t: &mut Bench, (a, z): ((f32, f32), (f32, f32)), d: f32, tint: u32, rust: f32, seed: i32) {
    let (wide, tall) = (z.0 - a.0, z.1 - a.1);
    // Rain runs down, so upwards the points can be twice as far apart.
    let count = |long: f32, step: f32| ((long / step).ceil() as usize).clamp(2, 28);
    let (p, q) = (rand(seed) * 6., rand(seed + 1) * 6.);
    let swell = 0.0035 + 0.004 * rand(seed + 2);
    let place = |s: f32, k: f32| (a.0 + wide * s, a.1 + tall * k);
    let at = |s: f32, k: f32| {
        let (u, y) = place(s, k);
        let hold = (s * PI).sin().max(0.) * (k * PI).sin().max(0.);
        V(u, y, d + hold * (swell + 0.0022 * (u * 7.3 + p).sin() * (y * 5.1 + q).sin()))
    };
    let color = |s: f32, k: f32| {
        let (u, y) = place(s, k);
        let edge = (s.min(1. - s) * wide).min(k.min(1. - k) * tall);
        worn(tint, (u, y), edge, rust, seed)
    };
    sheet(t, (count(wide, 0.075), count(tall, 0.15)), PLATE, 1., &at, &color);
}

/// Screws along the edges of a panel, no two of them turned the same way.
fn screws(t: &mut Bench, (a, z): ((f32, f32), (f32, f32)), d: f32, step: f32, seed: i32) {
    let was = std::mem::replace(&mut t.b.fine, true);
    let (nu, ny) = ((((z.0 - a.0) / step).round() as i32).max(1), (((z.1 - a.1) / step).round() as i32).max(1));
    let mut one = |u: f32, y: f32, i: i32| {
        // One in nine is missing.
        if rand(seed + i * 3) > 0.11 {
            let paint = metal(if rand(seed + i * 5) < 0.4 { 0x4a3020 } else { 0x6e6f6a }, 0.8);
            t.drum(V(u, y, d), V(u, y, d + 0.0045), (0.0078, 0.0062), paint, 7);
        }
    };
    for i in 0..=nu {
        let u = a.0 + (z.0 - a.0) * i as f32 / nu as f32;
        one(u, a.1, i);
        one(u, z.1, i + 40);
    }
    for i in 1..ny {
        let y = a.1 + (z.1 - a.1) * i as f32 / ny as f32;
        one(a.0, y, i + 80);
        one(z.0, y, i + 120);
    }
    t.b.fine = was;
}

/// Stickers of people who repair things, sell things, or were just here.
pub(super) fn stickers(t: &mut Bench, (a, z): ((f32, f32), (f32, f32)), d: f32, n: i32, seed: i32) {
    let was = std::mem::replace(&mut t.b.fine, true);
    for i in 0..n {
        let r = |k: i32| rand(seed * 5 + i * 17 + k);
        let (u, y) = (a.0 + (z.0 - a.0) * r(0), a.1 + (z.1 - a.1) * r(1));
        let (wide, tall) = (0.045 + 0.075 * r(2), 0.03 + 0.065 * r(3));
        let paper = [0x8d8a7e, 0x86733a, 0x6e2f24, 0x2f4a5a, 0x9a9688, 0x24282a, 0x3c5a48][(r(4) * 6.99) as usize];
        let paper = darker(paper, 0.55 + 0.4 * r(5));
        let mut w = t.part(V(u, y, d + 0.0007 * (i % 3) as f32), 0., 0.);
        let tilt = if r(6) < 0.3 { (r(7) - 0.5) * 0.5 } else { (r(7) - 0.5) * 0.08 };
        let (x, up) = (V(tilt.cos(), tilt.sin(), 0.), V(-tilt.sin(), tilt.cos(), 0.));
        let mut flat = |p: (f32, f32), q: (f32, f32), lift: f32, c: u32| {
            let corner = x * (p.0 * wide) + up * (p.1 * tall) + Z * lift;
            w.sheet(corner, x * ((q.0 - p.0) * wide), up * ((q.1 - p.1) * tall), plain(c, 0.55));
        };
        flat((-0.5, -0.5), (0.5, 0.5), 0.0010, paper);
        // Something is printed on it: a field of colour and two lines, too small to read.
        let ink = if r(8) < 0.5 { darker(paper, 0.35) } else { blend(paper, 0xb8b2a0, 0.6) };
        flat((-0.42, 0.10), (0.42 - 0.3 * r(9), 0.40), 0.0014, ink);
        flat((-0.42, -0.16), (0.36, -0.06), 0.0014, darker(paper, 0.45));
        flat((-0.42, -0.36), (0.12, -0.27), 0.0014, darker(paper, 0.45));
    }
    t.b.fine = was;
}

/// A padlock that hangs from `at`.
fn padlock(t: &mut Bench, at: V, tint: u32) {
    t.ring(at - Y * 0.012, (X, Y), 0.0135, 0.0032, metal(0x8a8d8c, 0.45));
    t.board(at - Y * 0.040, V(0.040, 0.036, 0.017), 0.004, metal(tint, 0.6));
}
/// A hose of sheet metal that goes from place to place, held by saddles.
fn conduit(t: &mut Bench, way: &[V], r: f32, tint: u32) {
    for (i, p) in way.windows(2).enumerate() {
        t.rod(p[0], p[1], r, metal(tint, 0.95));
        if i > 0 {
            // The bend, a little thicker.
            t.lathe(p[0] - Y * (r * 1.2), &[(0., 0.), (r * 0.9, r * 0.3), (r * 1.22, r * 1.2), (r * 0.9, r * 2.1), (0., r * 2.4)], metal(tint, 0.95), 9);
        }
        let long = (p[1] - p[0]).len();
        let upright = (p[1] - p[0]).1.abs() > long * 0.8;
        for k in 0..(long / 0.7) as i32 {
            let q = p[0].mix(p[1], (k as f32 + 0.5) / (long / 0.7).floor());
            let size = if upright { V(r * 5., 0.022, r * 2.4) } else { V(0.022, r * 5., r * 2.4) };
            t.board(V(q.0, q.1, q.2 - r * 0.2), size, 0.003, STEEL);
        }
    }
}

/// A cabinet of sheet metal with a door: hinges, a latch, a plate that says what is inside, and
/// whatever people have stuck on it. `mid` is the middle of its back on the wall.
pub(super) fn cabinet(t: &mut Bench, mid: V, (wide, tall, deep): (f32, f32, f32), tint: u32, seed: i32) {
    let (l, h) = (wide * 0.5, tall * 0.5);
    let paint = metal(darker(tint, 0.9), 1.);
    t.board(mid + Z * (deep * 0.5), V(wide, tall, deep), 0.006, paint);
    // The door overlaps its frame, and stands off by the thickness of a seal.
    let was = std::mem::replace(&mut t.b.fine, true);
    let front = mid.2 + deep;
    t.board(V(mid.0, mid.1, front + 0.004), V(wide - 0.03, tall - 0.03, 0.008), 0.001, RUBBER);
    t.board(V(mid.0, mid.1, front + 0.013), V(wide - 0.018, tall - 0.018, 0.012), 0.004, paint);
    let (a, z) = ((mid.0 - l + 0.016, mid.1 - h + 0.016), (mid.0 + l - 0.016, mid.1 + h - 0.016));
    panel(t, (a, z), front + 0.0194, tint, 0.15 + 0.35 * rand(seed), seed);
    // A lip on top keeps the rain out of the seal.
    t.part(V(mid.0, mid.1 + h + 0.004, mid.2 + deep * 0.5 + 0.018), 0., -9.).board(O, V(wide + 0.03, 0.008, deep + 0.06), 0., paint);
    let side = if rand(seed + 4) < 0.5 { -1. } else { 1. };
    for k in [-0.36, 0.36] {
        let at = V(mid.0 + side * (l - 0.004), mid.1 + tall * k, front + 0.016);
        t.rod(at - Y * 0.030, at + Y * 0.030, 0.0068, STEEL);
    }
    // The latch: a round plate and a wing.
    let lock = V(mid.0 - side * (l - 0.055), mid.1 + 0.02, front + 0.02);
    t.drum(lock, lock + Z * 0.006, (0.022, 0.021), metal(0x7d807c, 0.6), 14);
    t.part(lock + Z * 0.012, 0., 0.).board(O, V(0.012, 0.058, 0.012), 0.003, metal(0x2a2c2d, 0.7));
    // The plate: rows of type that nobody has read since the day it was riveted on.
    let at = V(mid.0 + side * wide * 0.10, mid.1 + h * 0.62, front + 0.0245);
    let (pw, ph) = ((wide * 0.34).min(0.16), (tall * 0.12).clamp(0.05, 0.09));
    t.board(at, V(pw, ph, 0.0015), 0.0005, metal(0x8c8f8a, 0.5));
    for row in 0..4 {
        let long = pw * (0.45 + 0.4 * rand(seed + row * 3 + 9));
        t.board(at + V(-pw * 0.44 + long * 0.5, ph * (0.32 - 0.21 * row as f32), 0.001), V(long, ph * 0.085, 0.0008), 0.0003, plain(0x1b1c1d, 1.));
    }
    // A yellow triangle, for those who cannot read either.
    let r = (wide * 0.13).clamp(0.03, 0.06);
    let c = V(mid.0 + side * wide * 0.12, mid.1 + h * 0.10, front + 0.0235);
    flash(t, c, r);
    t.b.fine = was;
    stickers(t, ((a.0 + 0.05, a.1 + 0.05), (z.0 - 0.05, mid.1 - h * 0.15)), front + 0.0225, 1 + (rand(seed + 6) * 3.) as i32, seed);
}

/// The sign for high voltage: a yellow triangle with a black edge and a bolt.
pub(super) fn flash(t: &mut Bench, c: V, r: f32) {
    let corner = |k: i32, r: f32, lift: f32| {
        let a = PI * 0.5 + k as f32 * TAU / 3.;
        c + V(a.cos() * r, a.sin() * r, lift)
    };
    let mut draw = |points: [V; 4], tint: u32| {
        let q = points.map(|p| t.at(p.0, p.1, p.2));
        let n = t.way(0., 0., 1.);
        let at = t.at(c.0, c.1, c.2);
        t.b.round(at, V(r, r, r) * 2., PLASTER, |batch| {
            batch.color(tint, 3.7);
            q.iter().for_each(|p| emit(batch, *p, n));
        });
    };
    draw([corner(0, r, 0.), corner(1, r, 0.), corner(2, r, 0.), corner(2, r, 0.)], 0x17171a);
    draw([corner(0, r * 0.76, 0.0006), corner(1, r * 0.76, 0.0006), corner(2, r * 0.76, 0.0006), corner(2, r * 0.76, 0.0006)], 0x8a701f);
    let p = |x: f32, y: f32| c + V(x * r, y * r, 0.0012);
    draw([p(0.06, 0.42), p(-0.17, -0.02), p(0.02, -0.02), p(0.10, 0.05)], 0x121214);
    draw([p(0.15, 0.10), p(-0.04, 0.10), p(-0.05, -0.30), p(-0.04, -0.30)], 0x121214);
}

/// Slats in a frame, tilted so that rain stays out, with black mesh behind them. From corner to
/// corner, `d` in front of the wall, `deep` metres thick.
pub(super) fn slats(t: &mut Bench, (a, z): ((f32, f32), (f32, f32)), d: f32, deep: f32, tint: u32, seed: i32) {
    let (wide, tall) = (z.0 - a.0, z.1 - a.1);
    let mid = V((a.0 + z.0) * 0.5, (a.1 + z.1) * 0.5, d);
    t.board(mid + Z * 0.003, V(wide, tall, 0.006), 0.001, plain(0x08090a, 1.4));
    let was = std::mem::replace(&mut t.b.fine, true);
    let rim = metal(darker(tint, 0.85), 1.);
    for s in [-1., 1.] {
        t.board(mid + V(s * (wide * 0.5 - 0.022), 0., deep * 0.5), V(0.044, tall, deep), 0.004, rim);
        t.board(mid + V(0., s * (tall * 0.5 - 0.022), deep * 0.5), V(wide, 0.044, deep), 0.004, rim);
    }
    let n = ((tall - 0.088) / 0.082).round().max(1.) as i32;
    let step = (tall - 0.088) / n as f32;
    for i in 0..n {
        let y = a.1 + 0.044 + step * (i as f32 + 0.5);
        // One has been bent by a boot, one is gone.
        let r = rand(seed + i * 11);
        if r < 0.05 {
            continue;
        }
        let bend = if r > 0.92 { 0.018 } else { 0.0015 };
        let (front, back) = (deep * 0.82, 0.010);
        let shade = 0.86 + 0.25 * rand(seed + i * 7);
        let at = |s: f32, k: f32| {
            let u = mid.0 + (wide - 0.088) * (s - 0.5);
            let dent = bend * (-(s - 0.35 - 0.3 * r).powi(2) * 40.).exp();
            // From the lip in front up to the back.
            V(u, y - step * 0.52 + step * 1.05 * k - dent, d + front + (back - front) * k)
        };
        let color = |s: f32, k: f32| worn(darker(tint, shade), (mid.0 + wide * s, y + k * 0.05), 0.02 + k, 0.35, seed + i);
        sheet(t, (((wide / 0.22).ceil() as usize).max(2), 1), PLATE, 1., &at, &color);
        t.board(V(mid.0, y - step * 0.52 - 0.006, d + front), V(wide - 0.088, 0.013, 0.003), 0., metal(darker(tint, shade * 0.95), 0.9));
    }
    t.b.fine = was;
}

/// A roller shutter: slats of curved iron, two rails, the box it rolls into, a bar with a lock at
/// the bottom. The foot of the bench is in the middle of the doorway. `open` is how far up
/// somebody has left it.
pub(super) fn shutter(t: &mut Bench, size: (f32, f32), open: f32, tint: u32, seed: i32) {
    rolled(t, size, open, tint, seed, open < 0.1);
}
fn rolled(t: &mut Bench, (wide, tall): (f32, f32), open: f32, tint: u32, seed: i32, letters: bool) {
    const PITCH: f32 = 0.079;
    let half = wide * 0.5;
    let rows = ((tall - open - 0.05) / PITCH).ceil() as i32;
    // Where somebody parked by ear, where somebody kicked, and where the wind pushes.
    let dents: [(f32, f32, f32, f32); 4] = std::array::from_fn(|i| {
        let r = |k: i32| rand(seed * 3 + i as i32 * 13 + k);
        ((r(0) - 0.5) * wide * 0.9, open + 0.25 + 0.9 * r(1), 0.10 + 0.26 * r(2), 0.010 + 0.020 * r(3))
    });
    let depth = |u: f32, y: f32| {
        let bow = 0.006 * (u / half * PI * 0.5).cos();
        dents.iter().map(|&(du, dy, r, deep)| -deep * (-((u - du).powi(2) + (y - dy).powi(2)) / (r * r)).exp()).sum::<f32>() + bow
    };
    // Somebody sprayed something on it, somebody else rolled grey over that.
    let (old, over) = ([0x5a5c58, 0x6a4038, 0x35505a, 0x6b6440][(rand(seed + 71) * 3.99) as usize], rand(seed + 72) < 0.6);
    let columns = ((wide / 0.18).round() as usize).max(6);
    // A narrow groove, then the bulge: its points, and how far the metal stands out there.
    const PROFILE: [(f32, f32); 4] = [(0., 0.), (0.13, 0.002), (0.52, 0.0125), (1., 0.)];
    const PIECES: usize = PROFILE.len() - 1;
    // Which slat, how far up on it, and the height above the street.
    let place = |k: f32| {
        let j = (k * rows as f32).clamp(0., rows as f32 - 0.0001);
        let (row, k) = (j.floor(), j.fract());
        let i = ((k * PIECES as f32) as usize).min(PIECES - 1);
        let f = k * PIECES as f32 - i as f32;
        let (p, q) = (PROFILE[i], PROFILE[i + 1]);
        (row as i32, p.1 + (q.1 - p.1) * f, open + 0.05 + PITCH * (row + p.0 + (q.0 - p.0) * f))
    };
    let at = |s: f32, k: f32| {
        let (u, (_, out, y)) = ((s - 0.5) * wide, place(k));
        V(u, y, 0.030 + out + depth(u, y))
    };
    let color = |s: f32, k: f32| {
        let (u, (row, out, y)) = ((s - 0.5) * wide, place(k));
        let mut c = darker(tint, 0.90 + 0.18 * rand(seed + row * 5));
        if over {
            c = blend(c, old, (cloud(u * 1.5 + 3., y * 1.4, seed + 73) - 0.52) * 9. * (1. - (y / 2.1).powi(6)).max(0.));
        }
        // Dirt sits in the grooves.
        let c = darker(c, if out > 0.003 { 1. } else { 0.55 });
        worn(c, (u, y), (half - u.abs()).min(0.2), 0.20 + 0.45 * (1. - (y - open) / 0.5).clamp(0., 1.), seed)
    };
    sheet(t, (columns, rows as usize * PIECES), PLATE, 0.95, &at, &color);
    // Rails, and the box above with whatever rust ran out of it.
    let (rail, hood) = (metal(0x3c4041, 1.), 0.34);
    for s in [-1., 1.] {
        t.board(V(s * (half + 0.028), (tall + 0.02) * 0.5, 0.043), V(0.066, tall + 0.02, 0.086), 0.004, rail);
        t.board(V(s * (half + 0.028), 0.12, 0.046), V(0.074, 0.24, 0.092), 0.004, RUST);
    }
    let up = tall + hood * 0.5;
    t.board(V(0., up, 0.125), V(wide + 0.16, hood, 0.25), 0.010, metal(0x34393b, 1.05));
    t.board(V(0., tall + 0.004, 0.254), V(wide + 0.16, 0.022, 0.010), 0., rail);
    let was = std::mem::replace(&mut t.b.fine, true);
    panel(t, ((-half - 0.066, tall + 0.014), (half + 0.066, tall + hood - 0.014)), 0.2510, 0x3c4143, 0.42, seed + 5);
    for i in 0..=(wide / 0.95) as i32 {
        let n = (wide / 0.95) as i32;
        let u = (i as f32 / n.max(1) as f32 - 0.5) * (wide + 0.10);
        t.board(V(u, up, 0.2525), V(0.030, hood - 0.03, 0.004), 0., metal(0x3a3f41, 0.95));
        for y in [tall + 0.045, tall + hood - 0.045] {
            t.drum(V(u, y, 0.254), V(u, y, 0.260), (0.008, 0.006), STEEL, 7);
        }
    }
    // The bar at the bottom: rubber below, two bolts that go into the rails, one lock.
    t.b.fine = was;
    t.board(V(0., open + 0.040, 0.040), V(wide - 0.008, 0.062, 0.040), 0.005, metal(0x4b4640, 1.1));
    t.board(V(0., open + 0.005, 0.040), V(wide - 0.014, 0.014, 0.026), 0., RUBBER);
    t.b.fine = true;
    panel(t, ((-half + 0.01, open + 0.014), (half - 0.01, open + 0.066)), 0.0605, 0x5a4a38, 0.7, seed + 9);
    for s in [-1., 1.] {
        let at = V(s * (half - 0.14), open + 0.045, 0.064);
        t.rod(at, at + X * (s * 0.12), 0.006, metal(0x85877f, 0.6));
        t.board(at + V(-s * 0.02, 0., 0.004), V(0.050, 0.034, 0.010), 0.002, metal(0x6a6c66, 0.8));
    }
    t.board(V(0., open + 0.045, 0.066), V(0.085, 0.050, 0.010), 0.003, metal(0x6f716b, 0.8));
    if rand(seed + 21) < 0.7 {
        padlock(t, V(0.012, open + 0.052, 0.078), 0x7a6230);
    }
    handle_across(t, V(-0.34, open + 0.045, 0.062), 0.13);
    // The slot for letters, polished by a hand that came every day.
    if letters {
        t.board(V(half * 0.42, 1.12, 0.050), V(0.30, 0.060, 0.012), 0.004, metal(0x55575a, 0.7));
        t.board(V(half * 0.42, 1.12, 0.0565), V(0.25, 0.024, 0.002), 0.0008, BLACK);
    }
    // The switch with the key, and its wire up to the motor.
    let side = if rand(seed + 22) < 0.5 { -1. } else { 1. };
    let at = V(side * (half + 0.15), 1.28, 0.);
    if rand(seed + 23) < 0.75 {
        t.board(at + Z * 0.022, V(0.078, 0.118, 0.044), 0.006, plain(0x5c5e58, 0.9));
        t.drum(at + V(0., 0.018, 0.044), at + V(0., 0.018, 0.049), (0.014, 0.013), metal(0x8d8f8c, 0.5), 12);
        t.drum(at + V(0., -0.026, 0.044), at + V(0., -0.026, 0.050), (0.011, 0.010), plain(0x5a1c16, 0.8), 10);
        t.rod(at + V(0., 0.059, 0.014), V(at.0, tall + 0.06, 0.014), 0.008, plain(0x24272a, 0.9));
    }
    t.b.fine = was;
    stickers(t, ((-half + 0.15, 1.15), (half - 0.15, 1.75)), 0.0480, (rand(seed + 24) * 6.) as i32, seed + 25);
}
/// The same handle lying down.
fn handle_across(t: &mut Bench, at: V, long: f32) {
    let (p, q) = (at - X * (long * 0.5), at + X * (long * 0.5));
    let paint = metal(0x7d7f7a, 0.6);
    for e in [p, q] {
        t.rod(e, e + Z * 0.032, 0.0055, paint);
    }
    t.rod(p + Z * 0.032, q + Z * 0.032, 0.0065, paint);
}

/// One of the two blowers in the street: what is cooked below comes out here. The fan looks
/// south, the sides are full of thin fins and cabinets, and one can climb onto the lid.
pub(super) fn blower(b: &mut Builder, low: V, high: V) {
    let usual = b.fine;
    const DEEP: f32 = 0.42;
    let mid = (low + high) * 0.5;
    let foot = V(mid.0, 0., mid.2);
    let seed = (mid.0 * 10.) as i32 + 40;
    let tint = if mid.0 < 0. { 0x4c5653 } else { 0x4d5358 };
    let top = high.1 - 0.10;
    // A dark core, so that nothing shines through the gaps.
    b.slab(V(low.0 + 0.05, 0.15, low.2 + 0.05), V(high.0 - 0.05, top, high.2 - DEEP), Paint(PLATE, 0x0c0d0e, 1.1));
    stacks::housing(b, V(mid.0, 1.24, high.2 - DEEP), X, Z, 0.82, DEEP - 0.01, true);
    {
        let t = &mut Bench::new(b, foot, 0.);
        // It stands on two beams with pockets for a fork lift, and those on pads of rubber.
        for s in [-1., 1.] {
            t.board(V(s * 0.80, 0.085, 0.), V(0.14, 0.13, 1.97), 0.006, RUST);
            for v in [-0.84, 0., 0.84] {
                t.board(V(s * 0.80, 0.010, v), V(0.22, 0.020, 0.22), 0.004, RUBBER);
            }
        }
        for v in [-0.92, -0.32, 0.36, 0.955] {
            t.board(V(0., 0.10, v), V(1.96, 0.10, 0.06), 0.005, RUST);
        }
        // The front: a sill, a lintel, and two cheeks beside the round duct.
        t.board(V(0., 0.215, 0.80), V(1.98, 0.13, 0.385), 0.008, metal(darker(tint, 0.85), 1.));
        t.board(V(0., 2.30, 0.80), V(1.98, 0.20, 0.385), 0.008, metal(darker(tint, 0.85), 1.));
        for s in [-1., 1.] {
            t.board(V(s * 0.985, 1.24, 0.80), V(0.020, 1.96, 0.385), 0.004, metal(darker(tint, 0.85), 1.));
        }
        // The lid, the first step on the way up: worn bright where the boots land.
        t.board(V(0., top + 0.05, 0.), V(2.07, 0.10, 2.07), 0.010, Paint(TREAD, 0x4c535b, 1.));
        t.b.fine = true;
        panel(t, ((-0.98, 2.215), (0.98, 2.385)), 0.9935, tint, 0.35, seed + 1);
        // Stripes, painted once and scraped off since.
        for i in 0..14 {
            let u = -0.92 + 1.84 * (i as f32 + 0.5) / 14.;
            let c = if i % 2 == 0 { 0x7d5f20 } else { 0x17181b };
            panel(t, ((u - 0.0657, 2.245), (u + 0.0657, 2.355)), 0.9965, c, 0.30, seed + 60 + i);
        }
        t.b.fine = usual;
        // Two grips, polished by gloves.
        for u in [-0.5, 0.5] {
            let at = V(u, top + 0.05, 1.035);
            for e in [-0.2, 0.2] {
                t.rod(at + X * e, at + V(e, 0., 0.075), 0.016, metal(0x9a7a3a, 0.75));
                t.board(at + V(e, 0., 0.003), V(0.07, 0.06, 0.006), 0.002, STEEL);
            }
            t.rod(at + V(-0.21, 0., 0.075), at + V(0.21, 0., 0.075), 0.019, metal(0xa3823f, 0.6));
        }
    }
    // --- The long sides: fins on the left or on the right, cabinets beside them ---
    for (k, turn) in [(0, 90.), (1, -90.)] {
        let t = &mut Bench::new(b, foot, turn);
        let v = 1.;
        // The rear of the machine is on the right of whoever looks at its eastern side.
        let back: f32 = if k == 0 { 1. } else { -1. };
        let seed = seed + 100 + k * 50;
        // The part around the fan has no openings.
        let (a, z) = ((-0.985 * back).min(-0.60 * back), (-0.985 * back).max(-0.60 * back));
        for (u, wide) in [(0.965 * back, 0.07), (-0.585 * back, 0.05), (0.30 * back, 0.05)] {
            t.board(V(u, 1.27, v - 0.035), V(wide, 2.20, 0.07), 0.007, metal(tint, 1.));
        }
        t.board(V(0., 0.21, v - 0.035), V(1.98, 0.09, 0.07), 0.007, metal(tint, 1.05));
        t.board(V(0., 2.345, v - 0.035), V(1.98, 0.09, 0.07), 0.007, metal(tint, 1.));
        // From far away there is only a plain wall between the posts.
        t.board(V((a + z) * 0.5, 1.28, v - 0.020), V(z - a, 2.04, 0.024), 0., metal(darker(tint, 0.8), 1.));
        let c = 0.625 * back;
        t.board(V(c, 1.28, v - 0.036), V(0.60, 2.04, 0.024), 0., metal(darker(tint, 0.7), 1.));
        let was = std::mem::replace(&mut t.b.fine, true);
        panel(t, ((a, 0.26), (z, 2.30)), v - 0.004, tint, 0.38, seed);
        screws(t, ((a + 0.03, 0.31), (z - 0.03, 2.25)), v - 0.002, 0.36, seed);
        // Fins of thin aluminium, folded like a fan, black behind.
        let (a, z) = ((-0.56 * back).min(0.275 * back), (-0.56 * back).max(0.275 * back));
        fins(t, ((a, 0.255), (z, 2.30)), v - 0.055, seed + 3);
        // The wire in front of them, and the frame that holds it.
        for i in 0..=17 {
            let y = 0.28 + 2.0 * i as f32 / 17.;
            t.rod(V(a, y, v - 0.012), V(z, y, v - 0.012), 0.0030, metal(0x5f5c54, 0.8));
        }
        for i in 0..=5 {
            let u = a + (z - a) * i as f32 / 5.;
            t.rod(V(u, 0.255, v - 0.016), V(u, 2.30, v - 0.016), 0.0042, metal(0x5f5c54, 0.8));
        }
        t.b.fine = was;
        // Below and above on the other side: the cabinet of whoever has the key, and vents.
        t.b.fine = true;
        panel(t, ((c - 0.30, 0.26), (c + 0.30, 2.30)), v - 0.022, darker(tint, 0.8), 0.3, seed + 7);
        t.b.fine = was;
        cabinet(t, V(c, 1.74, v - 0.022), (0.54, 0.86, 0.062), darker(tint, 1.12), seed + 8);
        slats(t, ((c - 0.26, 0.62), (c + 0.26, 1.16)), v - 0.022, 0.034, tint, seed + 9);
        let was = std::mem::replace(&mut t.b.fine, true);
        // Two hoses from the cabinet down into the street.
        for (i, (du, r)) in [(-0.13, 0.017), (-0.05, 0.012)].into_iter().enumerate() {
            let u = c + back * du;
            conduit(t, &[V(u, 1.32, v + 0.022), V(u, 0.03, v + 0.022 + 0.01 * i as f32)], r, [0x3a3e40, 0x54483a][i]);
        }
        // One lamp says that it runs. Nobody remembers what the other one was for.
        for (i, (du, c0)) in [(0.12, 0x2fae5a), (0.18, 0x2a1512)].into_iter().enumerate() {
            let at = V(c + back * du, 2.215, v - 0.020);
            t.drum(at, at + Z * 0.008, (0.011, 0.010), metal(0x808380, 0.6), 12);
            t.drum(at + Z * 0.008, at + Z * 0.014, (0.0065, 0.004), if i == 0 { Paint(GLOW, c0, 1.) } else { plain(c0, 0.5) }, 10);
        }
        t.b.fine = was;
        stickers(t, ((c - 0.25, 0.30), (c + 0.25, 0.56)), v - 0.018, 2, seed + 11);
    }
    // --- The back: it breathes in here ---
    let t = &mut Bench::new(b, foot, 180.);
    let v = 1.;
    for s in [-1., 1.] {
        t.board(V(s * 0.965, 1.27, v - 0.035), V(0.07, 2.20, 0.07), 0.007, metal(tint, 1.));
        t.board(V(0., 1.277 + s * 1.068, v - 0.035), V(1.98, 0.09, 0.07), 0.007, metal(tint, 1.));
    }
    t.board(V(0.06, 1.27, v - 0.035), V(0.05, 2.06, 0.07), 0.007, metal(tint, 1.));
    slats(t, ((-0.93, 0.86), (0.035, 2.30)), v - 0.055, 0.060, tint, seed + 21);
    slats(t, ((0.085, 0.86), (0.93, 2.30)), v - 0.055, 0.060, tint, seed + 22);
    t.board(V(0., 0.553, v - 0.028), V(1.86, 0.60, 0.026), 0., metal(darker(tint, 0.8), 1.));
    t.b.fine = true;
    panel(t, ((-0.93, 0.255), (0.035, 0.85)), v - 0.012, tint, 0.45, seed + 23);
    panel(t, ((0.085, 0.255), (0.93, 0.85)), v - 0.012, tint, 0.45, seed + 24);
    t.b.fine = usual;
    screws(t, ((-0.90, 0.29), (0.005, 0.82)), v - 0.010, 0.30, seed + 25);
    screws(t, ((0.115, 0.29), (0.90, 0.82)), v - 0.010, 0.30, seed + 26);
    // Two pipes in foam, taped by somebody in a hurry, go down below the street.
    for (i, (u, r)) in [(0.40, 0.050), (0.57, 0.038)].into_iter().enumerate() {
        let (y, out) = (0.58 - 0.06 * i as f32, v + 0.075);
        t.drum(V(u, y, v - 0.012), V(u, y, v + 0.004), (r * 1.7, r * 1.65), STEEL, 18);
        t.rod(V(u, y, v), V(u, y, out), r, RUBBER);
        t.lathe(V(u, y - r, out), &[(r * 0.7, 0.), (r * 1.05, r * 0.6), (r * 1.1, r * 1.1), (r * 0.8, r * 1.8), (0., r * 2.05)], RUBBER, 14);
        t.rod(V(u, y, out), V(u, 0., out), r, RUBBER);
        t.b.fine = true;
        for k in 0..3 {
            let y = 0.10 + 0.15 * k as f32 + 0.05 * rand(seed + k + i as i32 * 9);
            t.rod(V(u, y, out), V(u, y + 0.035, out), r * 1.04, plain([0x6d6f6c, 0x2a2c2e, 0x7a3424][(k as usize + i) % 3], 0.6));
        }
        t.drum(V(u, 0., out), V(u, 0.018, out), (r * 1.7, r * 1.5), RUST, 16);
        t.b.fine = usual;
    }
    stickers(t, ((-0.80, 0.36), (-0.1, 0.74)), v - 0.007, 3, seed + 27);
}

/// A steel door as every back yard has it. The foot of the bench is in the middle of its sill.
/// The leaf lies in a frame of bent sheet, has dents at the height of knees and shoulders, a
/// closer on top and a plate at the bottom where people kick it open.
pub(super) fn door(t: &mut Bench, (wide, tall): (f32, f32), tint: u32, seed: i32) {
    let half = wide * 0.5;
    let frame = metal(darker(tint, 0.62), 1.05);
    for s in [-1., 1.] {
        t.board(V(s * (half + 0.036), (tall + 0.07) * 0.5, 0.040), V(0.076, tall + 0.07, 0.080), 0.005, frame);
    }
    t.board(V(0., tall + 0.036, 0.040), V(wide + 0.148, 0.072, 0.080), 0.005, frame);
    t.board(V(0., 0.013, 0.050), V(wide + 0.10, 0.026, 0.110), 0.004, Paint(TREAD, 0x4d4d49, 0.9));
    t.board(V(0., tall * 0.5 + 0.013, 0.018), V(wide - 0.008, tall - 0.034, 0.036), 0.004, metal(darker(tint, 0.9), 1.));
    let was = std::mem::replace(&mut t.b.fine, true);
    panel(t, ((-half + 0.010, 0.034), (half - 0.010, tall - 0.010)), 0.0365, tint, 0.18 + 0.3 * rand(seed), seed);
    let side = if rand(seed + 1) < 0.5 { -1. } else { 1. };
    // Bare metal at the bottom, full of scratches, held by six screws.
    panel(t, ((-half + 0.045, 0.060), (half - 0.045, 0.265)), 0.0405, 0x6a6c68, 0.30, seed + 2);
    screws(t, ((-half + 0.06, 0.075), (half - 0.06, 0.250)), 0.0425, 0.40, seed + 3);
    for y in [0.24, tall * 0.5, tall - 0.24] {
        t.rod(V(-side * (half + 0.001), y - 0.045, 0.046), V(-side * (half + 0.001), y + 0.045, 0.046), 0.0085, STEEL);
    }
    // Lever, cylinder, and the bare spot around them.
    let u = side * (half - 0.075);
    t.board(V(u, 1.02, 0.041), V(0.042, 0.230, 0.007), 0.003, metal(0x777a75, 0.6));
    t.rod(V(u, 1.06, 0.044), V(u, 1.06, 0.092), 0.0085, metal(0x8d908b, 0.45));
    t.rod(V(u, 1.06, 0.090), V(u - side * 0.115, 1.056, 0.092), 0.0082, metal(0x8d908b, 0.45));
    t.drum(V(u, 0.965, 0.044), V(u, 0.965, 0.053), (0.0095, 0.009), metal(0x9a8a58, 0.5), 10);
    // The closer, with an arm that has been bent once.
    t.board(V(-side * 0.16, tall - 0.075, 0.062), V(0.230, 0.056, 0.046), 0.005, metal(0x50534f, 0.9));
    t.rod(V(-side * 0.09, tall - 0.040, 0.075), V(side * 0.10, tall - 0.012, 0.150), 0.0062, STEEL);
    t.rod(V(side * 0.10, tall - 0.012, 0.150), V(-side * 0.02, tall + 0.020, 0.080), 0.0062, STEEL);
    t.b.fine = was;
}

/// The heat exchanger behind a wire guard: aluminium folded back and forth, bent flat wherever
/// something hit it.
fn fins(t: &mut Bench, (a, z): ((f32, f32), (f32, f32)), d: f32, seed: i32) {
    let (wide, tall) = (z.0 - a.0, z.1 - a.1);
    let folds = (wide / 0.024).round() as i32;
    let step = wide / folds as f32;
    const M: usize = 9;
    let shade = shelter(t.at(0., 1., d));
    let (low, high) = (t.at(a.0, a.1, d - 0.02), t.at(z.0, z.1, d + 0.02));
    let (low, high) = (V(low.0.min(high.0), low.1, low.2.min(high.2)), V(low.0.max(high.0), high.1, low.2.max(high.2)));
    let corner = t.at(a.0, a.1, d);
    let shape = Shape::Flat { p: corner, u: t.way(wide, 0., 0.), v: t.way(0., tall, 0.), n: t.way(0., 0., 1.), step: bake::spacing(shade) };
    let mut quads = Vec::with_capacity(folds as usize * 2 * M);
    for i in 0..folds {
        for (from, to) in [(0., 0.5), (0.5, 1.)] {
            let (d0, d1) = if from < 0.1 { (-0.011, 0.007) } else { (0.007, -0.011) };
            let n = V(d0 - d1, 0., step * 0.5).unit();
            for j in 0..M {
                let q = |s: f32, dd: f32, j: usize| {
                    let (u, y) = (a.0 + step * (i as f32 + s), a.1 + tall * j as f32 / M as f32);
                    // Flattened patches: the folds lie down to one side.
                    let hit = ((cloud(u * 5., y * 4., seed) - 0.70) * 7.).clamp(0., 1.);
                    let c = worn(0x5d6163, (u, y), 0.2, 0.18, seed + 1);
                    // Lint and soot between them.
                    let c = darker(c, (0.55 + 0.45 * cloud(u * 3., y * 2., seed + 2)) * if dd < 0. { 0.45 } else { 1. });
                    (t.at(u + hit * 0.008, y, d + dd * (1. - 0.8 * hit)), c, hit)
                };
                quads.push(([q(from, d0, j), q(to, d1, j), q(to, d1, j + 1), q(from, d0, j + 1)], n));
            }
        }
    }
    let out = t.way(0., 0., 1.);
    let turned: Vec<_> = quads.iter().map(|(q, n)| (*q, t.way(n.0, n.1, n.2))).collect();
    let cell = t.b.cell((low + high) * 0.5, low, high);
    cell.batch.tex(PLATE, shade, 0.);
    let first = cell.batch.count();
    for (q, n) in turned {
        for (p, c, hit) in q {
            cell.batch.color(c, 0.8);
            emit(&mut cell.batch, p, n.mix(out, hit * 0.9).unit());
        }
    }
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
}

/// Pipes that go up the wall, and beside them the box with the fuses of half the house. The foot
/// of the bench is where the first pipe comes out of the ground.
pub(super) fn junction(t: &mut Bench, seed: i32) {
    let usual = t.b.fine;
    for k in 0..4 {
        let r = |i: i32| rand(seed * 7 + k * 5 + i);
        let u = -0.78 + 0.19 * k as f32;
        let thick = [0.055, 0.036, 0.048, 0.024][((k + seed) % 4) as usize];
        let tint = [0x4c3a2e, 0x3a4246, 0x3d463e, 0x5a4a38][(r(0) * 3.99) as usize];
        t.rod(V(u, 0.02, 0.09), V(u, 3.3, 0.09), thick, metal(tint, 1.05));
        t.b.fine = true;
        // A joint somewhere, a collar in the ground, and brackets that hold it to the wall.
        let y = 0.7 + 1.5 * r(1);
        t.drum(V(u, y, 0.09), V(u, y + 0.09, 0.09), (thick * 1.25, thick * 1.25), metal(darker(tint, 0.8), 1.), 14);
        t.drum(V(u, 0., 0.09), V(u, 0.05, 0.09), (thick * 1.7, thick * 1.3), RUST, 14);
        for y in [0.45, 1.75, 2.9] {
            t.board(V(u, y + 0.1 * r(3), 0.045 + thick * 0.5), V(thick * 2.6, 0.030, 0.09 + thick), 0.003, STEEL);
        }
        t.b.fine = usual;
    }
    cabinet(t, V(0.52, 1.62, 0.), (0.72, 0.98, 0.15), [0x4d5654, 0x54503f, 0x475058][(rand(seed) * 2.99) as usize], seed + 3);
    let was = std::mem::replace(&mut t.b.fine, true);
    conduit(t, &[V(0.30, 1.14, 0.05), V(0.30, 0.02, 0.05)], 0.017, 0x3a3e40);
    conduit(t, &[V(0.40, 1.14, 0.04), V(0.40, 0.62, 0.04), V(0.86, 0.62, 0.04), V(0.86, 0.02, 0.04)], 0.011, 0x4a4238);
    conduit(t, &[V(0.62, 2.13, 0.05), V(0.62, 3.3, 0.05)], 0.019, 0x33373a);
    t.b.fine = was;
}

/// Tubes below the edge of a gate, in troughs of sheet metal. The dead one was never replaced.
/// From `a` to `z` along the bench, at height `y`, `d` in front of the wall.
pub(super) fn tubes(t: &mut Bench, (a, z): (f32, f32), y: f32, d: f32, color: u32, dead: i32) {
    let n = ((z - a) / 1.27).floor().max(1.) as i32;
    let step = (z - a) / n as f32;
    for i in 0..n {
        let at = V(a + step * (i as f32 + 0.5), y, d);
        let turn = (rand(i * 7 + 3) - 0.5) * 1.6;
        batten(t, at, 1.22, turn, 0.05, if i == dead { 0 } else { color }, None);
        // The cable goes from one to the next.
        if i > 0 {
            t.cable(at + V(-0.62, 0.045, 0.01), at + V(-step + 0.62, 0.045, 0.01), 0.025, 0.0045, RUBBER);
        }
    }
}

/// Tape in two colours on whatever a lorry could hit. It begins at `from`, runs `along` and is as
/// wide as `across`; its pieces lean, and years of tyres and rain have been at it.
fn tape(t: &mut Bench, from: V, along: V, across: V, colors: [u32; 2], seed: i32) {
    let (long, wide) = (along.len(), across.len());
    let (along, lean) = (along.unit(), wide * 0.6);
    let n = ((long - lean) / (wide * 0.95)).round().max(2.) as usize;
    let step = (long - lean) / n as f32;
    // Two columns for each piece, a hair apart, so that the colours meet without mixing.
    let edge = |i: f32| (i * 0.5).floor() * step + if i.rem_euclid(2.) < 0.5 { 0.0004 } else { step - 0.0004 };
    let columns = 2 * n - 1;
    let at = |s: f32, k: f32| {
        let i = s * columns as f32;
        let (j, f) = (i.floor(), i - i.floor());
        from + along * (edge(j) + (edge(j + 1.) - edge(j)) * f + lean * k) + across * k
    };
    let color = |s: f32, k: f32| {
        let i = (s * columns as f32).round() as usize;
        let q = at(s, k);
        worn(colors[(i / 2) % 2], (q.0 * 1.7 + q.1 * 0.6, q.1), (k.min(1. - k) * wide).min(0.03), 0.34, seed)
    };
    sheet(t, (columns, 2), PLATE, 0.85, &at, &color);
}

/// A crossing that was closed years ago: a portal of concrete, a shutter nobody has the key for,
/// and a sign that still burns. The foot of the bench is in the middle of the way, its front
/// looks at whoever would like to get across.
pub(super) fn seal(t: &mut Bench, (wide, tall): (f32, f32), text: &str, seed: i32) {
    let usual = t.b.fine;
    const DOOR: f32 = 2.9;
    let (half, top, inner) = (wide * 0.5, tall + 0.5, wide * 0.5 - 0.30);
    rolled(t, (inner * 2., DOOR), 0., 0x444a50, seed, false);
    for s in [-1., 1.] {
        t.board(V(s * (half + 0.025), top * 0.5, -0.04), V(0.65, top, 0.52), 0.020, Paint(CONCRETE, 0x474c54, 1.));
        // A plinth that the street has turned black, and a cap that throws the rain off.
        t.board(V(s * (half + 0.025), 0.10, -0.04), V(0.70, 0.20, 0.57), 0.024, Paint(CONCRETE, 0x33363a, 1.1));
        t.board(V(s * (half + 0.025), top + 0.03, -0.04), V(0.72, 0.06, 0.60), 0.012, metal(0x30353a, 1.));
        // Angle iron up to where bumpers reach.
        t.board(V(s * (inner + 0.062), 0.80, 0.222), V(0.124, 1.20, 0.012), 0.003, metal(0x4a4438, 1.1));
        t.board(V(s * (inner - 0.004), 0.80, 0.160), V(0.012, 1.20, 0.130), 0.003, metal(0x4a4438, 1.1));
        let right = if s < 0. { -inner - 0.004 } else { inner + 0.120 };
        t.b.fine = true;
        tape(t, V(right, 0.215, 0.2288), Y * 1.17, X * -0.116, [0x8a6a22, 0x17181b], seed + 31 + s as i32);
        t.b.fine = usual;
    }
    // Sheets on a frame above the way. They never quite met.
    let n = 3;
    t.board(V(0., (DOOR + top) * 0.5, -0.025), V(inner * 2., top - DOOR, 0.55), 0.010, metal(0x2b3036, 1.05));
    t.b.fine = true;
    for i in 0..n {
        let (a, z) = (inner * (2. * i as f32 / n as f32 - 1.) + 0.007, inner * (2. * (i + 1) as f32 / n as f32 - 1.) - 0.007);
        panel(t, ((a, DOOR + 0.012), (z, top - 0.012)), 0.2512, 0x383e45, 0.40, seed + 11 + i);
        screws(t, ((a + 0.04, DOOR + 0.05), (z - 0.04, top - 0.05)), 0.2525, 0.42, seed + 21 + i);
    }
    t.b.fine = usual;
    t.board(V(0., top + 0.02, -0.01), V(inner * 2. + 0.02, 0.04, 0.62), 0.006, metal(0x30353a, 1.));
    // Two planks across the way, the lower one broken off.
    let long = inner * 2. + 0.42;
    t.board(V(0., 1.10, 0.2475), V(long, 0.19, 0.027), 0.004, plain(0x4a4640, 1.1));
    tape(t, V(-long * 0.5 + 0.004, 1.010, 0.2616), X * (long - 0.008), Y * 0.180, [0x86867c, 0x6e2418], seed + 41);
    let short = long * 0.58;
    t.board(V((short - long) * 0.5, 0.62, 0.2475), V(short, 0.19, 0.027), 0.004, plain(0x4a4640, 1.1));
    tape(t, V(-long * 0.5 + 0.004, 0.530, 0.2616), X * (short - 0.12), Y * 0.180, [0x86867c, 0x6e2418], seed + 43);
    let was = std::mem::replace(&mut t.b.fine, true);
    // Splinters where it broke.
    for i in 0..9 {
        let (y, out) = (0.535 + 0.021 * i as f32, 0.02 + 0.07 * rand(seed + i * 3));
        t.board(V(short - long * 0.5 + out * 0.5 - 0.004, y, 0.2475), V(out, 0.017, 0.018), 0.002, plain(0x6a5a44, 1.1));
    }
    for (u, y) in [(-1., 1.10), (1., 1.10), (-1., 0.62)] {
        for dy in [-0.05, 0.05] {
            let at = V(u * (long * 0.5 - 0.09), y + dy, 0.261);
            t.drum(at, at + Z * 0.010, (0.017, 0.015), STEEL, 6);
        }
    }
    t.b.fine = was;
    // The sign: black glass in a box, a lid against the rain, a hose that brings the current.
    t.board(V(0., 3.485, 0.310), V(3.40, 0.44, 0.110), 0.010, metal(0x1d2023, 1.));
    t.board(V(0., 3.485, 0.3665), V(3.33, 0.37, 0.004), 0.001, plain(0x08090a, 0.25));
    t.board(V(0., 3.722, 0.350), V(3.46, 0.012, 0.215), 0.003, metal(0x2b2f33, 1.));
    let (dot, right) = (3.2 / (text.len() as f32 * 6.), t.way(1., 0., 0.));
    let p = t.at(-1.6, 3.485 + dot * 3.5, 0.375);
    t.b.letters(p, right, text, dot, 0xc23a2a);
    let was = std::mem::replace(&mut t.b.fine, true);
    conduit(t, &[V(1.45, 3.70, 0.275), V(1.45, top + 0.03, 0.275)], 0.013, 0x33373a);
    // Lamps that say no, each behind a basket of wire.
    for s in [-1., 1.] {
        let at = V(s * (half - 0.45), 3.12, 0.252);
        t.drum(at, at + Z * 0.026, (0.074, 0.070), metal(0x3c4043, 1.), 16);
        t.drum(at + Z * 0.026, at + Z * 0.072, (0.050, 0.046), Paint(GLOW, 0xd0401c, 2.4), 14);
        t.drum(at + Z * 0.072, at + Z * 0.088, (0.046, 0.022), Paint(GLOW, 0xd0401c, 2.4), 14);
        for d in [0.040, 0.066] {
            t.ring(at + Z * d, (X, Y), 0.061, 0.0028, STEEL);
        }
        for k in 0..4 {
            let (y, x) = (k as f32 * PI * 0.5 + 0.4).sin_cos();
            let side = V(x, y, 0.) * 0.061;
            t.rod(at + side + Z * 0.02, at + side + Z * 0.070, 0.0028, STEEL);
            t.rod(at + side + Z * 0.070, at + Z * 0.100, 0.0028, STEEL);
        }
        conduit(t, &[at + V(0., 0.07, 0.010), at + V(0., 0.17, 0.010)], 0.009, 0x33373a);
    }
    // The reader for passes. It still says no, too.
    let at = V(half + 0.035, 1.50, 0.220);
    t.board(at + Z * 0.022, V(0.125, 0.235, 0.044), 0.008, plain(0x2a2d30, 0.8));
    t.board(at + V(0., 0.128, 0.034), V(0.150, 0.010, 0.080), 0.003, metal(0x3a3e41, 0.9));
    t.board(at + V(0., -0.040, 0.0455), V(0.088, 0.110, 0.002), 0.001, plain(0x0b0c0e, 0.3));
    t.board(at + V(0., 0.062, 0.0455), V(0.070, 0.006, 0.003), 0.001, BLACK);
    t.board(at + V(0.030, 0.088, 0.0455), V(0.013, 0.013, 0.004), 0.002, Paint(GLOW, 0xc23a2a, 1.6));
    conduit(t, &[at + V(0., 0.13, 0.014), V(at.0, top - 0.4, 0.234)], 0.012, 0x3a3e40);
    t.b.fine = was;
    stickers(t, ((-half - 0.22, 1.05), (-half + 0.02, 1.80)), 0.2205, 7, seed + 51);
    stickers(t, ((-inner + 0.30, 1.30), (inner - 0.5, 1.95)), 0.0480, 6, seed + 52);
}

/// A sliding gate on rollers: corrugated sheets on a frame of angle iron. One of them is newer
/// than the others, since a forklift did not stop in time. The foot of the bench is in the
/// middle below it, and `way` is the side it opens to (-1 or 1).
pub(super) fn sliding(t: &mut Bench, (wide, tall): (f32, f32), way: f32, tint: u32, seed: i32) {
    let usual = t.b.fine;
    const LOW: f32 = 0.055;
    let half = wide * 0.5;
    let n = (wide / 0.80).round().max(1.) as i32;
    let fresh = (rand(seed + 50) * n as f32) as i32;
    let dents: [(f32, f32, f32, f32); 5] = std::array::from_fn(|i| {
        let r = |k: i32| rand(seed * 3 + i as i32 * 13 + k);
        ((r(0) - 0.5) * wide * 0.9, 0.3 + 1.3 * r(1), 0.12 + 0.26 * r(2), 0.012 + 0.022 * r(3))
    });
    let depth = |u: f32, y: f32| dents.iter().map(|&(du, dy, r, deep)| -deep * (-((u - du).powi(2) + (y - dy).powi(2)) / (r * r)).exp()).sum::<f32>();
    for i in 0..n {
        let r = |k: i32| rand(seed * 11 + i * 7 + k);
        let (u0, u1) = (wide * i as f32 / n as f32 - half, (wide * (i + 1) as f32 / n as f32 - half + 0.03).min(half));
        // Cut by hand, so the lower edges do not line up.
        let (low, lift) = (LOW + 0.018 * r(0), 0.0025 * (i % 2) as f32);
        let waves = ((u1 - u0) / 0.076).round();
        let bulge = |s: f32| (s * waves * TAU).sin();
        let at = |s: f32, k: f32| {
            let (u, y) = (u0 + (u1 - u0) * s, low + (tall - low) * k);
            V(u, y, 0.064 + lift + 0.0095 * bulge(s) + depth(u, y))
        };
        let base = if i == fresh { 0x666b6c } else { darker(tint, 0.84 + 0.30 * r(1)) };
        let color = |s: f32, k: f32| {
            let q = at(s, k);
            let edge = (s.min(1. - s) * (u1 - u0) * 0.7).min(k.min(1. - k) * tall);
            let c = worn(base, (q.0, q.1), edge, if i == fresh { 0.10 } else { 0.38 }, seed + i);
            darker(c, 0.80 + 0.20 * bulge(s))
        };
        sheet(t, (waves as usize * 4, 9), PLATE, 0.95, &at, &color);
    }
    // The frame, its bolts, and two rods that keep it from sagging. They did not quite manage.
    let iron = metal(0x3e332a, 1.1);
    let bars = [
        ((-half, LOW), (half, LOW + 0.075)), ((-half, tall - 0.075), (half, tall)), ((-half, 1.50), (half, 1.56)),
        ((-half, LOW), (-half + 0.062, tall)), ((half - 0.062, LOW), (half, tall)),
    ];
    for (i, (a, z)) in bars.into_iter().enumerate() {
        let lift = if i > 2 { 0.0035 } else { 0. };
        t.board(V((a.0 + z.0) * 0.5, (a.1 + z.1) * 0.5, 0.092 + lift), V(z.0 - a.0, z.1 - a.1, 0.026), 0.003, iron);
        t.b.fine = true;
        panel(t, ((a.0 + 0.003, a.1 + 0.003), (z.0 - 0.003, z.1 - 0.003)), 0.1052 + lift, 0x4b463c, 0.62, seed + 61 + i as i32);
        t.b.fine = usual;
    }
    for (p, q) in [((-1., LOW + 0.09), (1., 1.48)), ((-1., tall - 0.10), (1., 1.58))] {
        t.rod(V(p.0 * (half - 0.07), p.1, 0.100), V(q.0 * (half - 0.07), q.1, 0.100), 0.010, RUST);
    }
    let was = std::mem::replace(&mut t.b.fine, true);
    for (i, y) in [LOW + 0.038, 1.53, tall - 0.038].into_iter().enumerate() {
        for k in 0..(wide / 0.228) as i32 {
            let u = -half + 0.12 + 0.228 * k as f32;
            if rand(seed + 70 + i as i32 * 31 + k) > 0.08 && u < half - 0.09 {
                let paint = metal(if rand(seed + k * 5 + i as i32) < 0.5 { 0x4a3020 } else { 0x6a6b66 }, 0.8);
                t.drum(V(u, y, 0.1052), V(u, y, 0.1115), (0.0105, 0.0085), paint, 6);
            }
        }
    }
    // Two wheels that run in the rail, in forks of flat iron.
    for s in [-1., 1.] {
        let u = s * (half - 0.35);
        for d in [0.088, 0.150] {
            t.board(V(u, tall + 0.030, d), V(0.060, 0.190, 0.007), 0.002, metal(0x453a30, 1.05));
        }
        t.drum(V(u, tall + 0.085, 0.094), V(u, tall + 0.085, 0.144), (0.048, 0.048), metal(0x53554f, 0.7), 18);
        t.drum(V(u, tall + 0.085, 0.080), V(u, tall + 0.085, 0.162), (0.0125, 0.0125), STEEL, 6);
    }
    // The grip, the hasp, and a chain nobody has locked for years.
    let u = way * (half - 0.16);
    for y in [0.96, 1.30] {
        t.rod(V(u, y, 0.080), V(u, y, 0.150), 0.0075, metal(0x74766f, 0.6));
    }
    t.rod(V(u, 0.96, 0.150), V(u, 1.30, 0.150), 0.0095, metal(0x8a8b84, 0.5));
    t.board(V(way * (half - 0.05), 1.18, 0.112), V(0.120, 0.044, 0.007), 0.002, metal(0x5a5c56, 0.85));
    let from = V(way * (half - 0.022), 1.175, 0.119);
    for k in 0..15 {
        let (at, turned) = (from - Y * (0.024 * k as f32) + X * (way * 0.0015 * k as f32), k % 2 == 0);
        t.ring(at, (if turned { X } else { Z }, Y), 0.0125, 0.0030, metal(0x5c5a52, 0.75));
    }
    t.b.fine = was;
    stickers(t, ((-half + 0.25, 1.70), (half - 0.25, 2.25)), 0.0790, 5, seed + 81);
}

/// The cooling unit that hangs outside, as half the city has it: a fan behind a wire guard, two
/// pipes in foam, a hose that drips on whoever passes. The foot of the bench is on the wall, in
/// the middle below it.
pub(super) fn cooler(t: &mut Bench, seed: i32) {
    const WIDE: f32 = 0.80;
    const TALL: f32 = 0.56;
    const BACK: f32 = 0.07;
    const FRONT: f32 = 0.34;
    let r = |k: i32| rand(seed * 13 + k);
    // White once. The sun has turned some of them yellow, the traffic all of them grey.
    let tint = [0x74756b, 0x6b6553, 0x5f6462, 0x7a7460][(r(0) * 3.99) as usize];
    let body = metal(darker(tint, 0.86), 0.95);
    let deep = FRONT - BACK;
    let (hole, eye) = (0.222, V(-0.115, TALL * 0.5, FRONT));
    // The box around the fan, and on the right the part with the pump.
    for (mid, size) in [
        (V(0., TALL - 0.011, BACK + deep * 0.5), V(WIDE, 0.022, deep)), (V(0., 0.011, BACK + deep * 0.5), V(WIDE, 0.022, deep)),
        (V(-WIDE * 0.5 + 0.009, TALL * 0.5, BACK + deep * 0.5), V(0.018, TALL - 0.03, deep)),
        (V(0.262, TALL * 0.5, BACK + deep * 0.5), V(0.272, TALL - 0.03, deep - 0.012)),
    ] {
        t.board(mid, size, 0.005, body);
    }
    let was = std::mem::replace(&mut t.b.fine, true);
    t.board(V(eye.0, TALL * 0.5, BACK + 0.012), V(0.51, TALL - 0.04, 0.024), 0.002, metal(0x1c1d1d, 1.1));
    // The plate around the fan runs from the edge of a circle to a square with soft corners.
    let (left, right) = (-WIDE * 0.5 + 0.004, 0.128);
    let (half, mid) = ((right - left) * 0.5, (left + right) * 0.5);
    let up = TALL * 0.5 - 0.004;
    let front = |s: f32, k: f32| {
        // Clockwise, so that its front is in front.
        let (y, x) = (-s * TAU).sin_cos();
        let far = (half / x.abs().max(1e-4)).min(up / y.abs().max(1e-4));
        let rim = V(eye.0 + x * hole, eye.1 + y * hole, 0.);
        let edge = V(mid + x * far, eye.1 + y * far, 0.);
        // It curls inwards at the hole.
        rim + (edge - rim) * k + Z * (FRONT + 0.001 - 0.020 * (1. - (k * 5.).min(1.)).powi(2))
    };
    let paint = |s: f32, k: f32| {
        let q = front(s, k);
        worn(tint, (q.0 * 1.4, q.1 + 0.4), (1. - k) * 0.2 + 0.01, 0.20 + 0.3 * r(1), seed)
    };
    plate(t, (48, 6), PLATE, 0.95, [V(left, 0.004, FRONT), V(right, 0.004, FRONT), V(left, TALL - 0.004, FRONT)], &front, &paint);
    panel(t, ((right + 0.004, 0.004), (WIDE * 0.5 - 0.004, TALL - 0.004)), FRONT - 0.003, darker(tint, 0.94), 0.25 + 0.3 * r(2), seed + 2);
    // The fan: three wide blades that stopped somewhere.
    let start = r(3) * TAU;
    for k in 0..3 {
        let a = start + k as f32 * TAU / 3.;
        let (y, x) = a.sin_cos();
        let (out, across) = (V(x, y, 0.), V(-y, x, 0.));
        for i in 0..5 {
            let (from, wide) = (0.035 + 0.034 * i as f32, 0.052 + 0.020 * i as f32);
            let lean = 0.10 * i as f32;
            let p = V(eye.0, eye.1, FRONT - 0.075) + out * from + across * (lean * 0.12 - wide * 0.5);
            t.sheet(p, out * 0.0345, across * wide + Z * (0.030 + 0.006 * i as f32), plain(0x3a3d3c, 0.8));
        }
    }
    t.drum(V(eye.0, eye.1, FRONT - 0.09), V(eye.0, eye.1, FRONT - 0.040), (0.040, 0.034), plain(0x2c2e2e, 0.8), 16);
    // The guard in front of it.
    let wire = metal(darker(tint, 0.62), 0.8);
    for i in 0..7 {
        t.ring(V(eye.0, eye.1, FRONT + 0.006), (X, Y), 0.052 + 0.0285 * i as f32, 0.0021, wire);
    }
    for k in 0..8 {
        let (y, x) = (k as f32 * PI * 0.25 + 0.2).sin_cos();
        t.rod(V(eye.0 + x * 0.045, eye.1 + y * 0.045, FRONT + 0.0085), V(eye.0 + x * 0.231, eye.1 + y * 0.231, FRONT + 0.0060), 0.0024, wire);
    }
    t.drum(V(eye.0, eye.1, FRONT + 0.003), V(eye.0, eye.1, FRONT + 0.012), (0.049, 0.045), body, 18);
    // The cover of the pump: a badge without a name, a grip pressed into the metal, screws.
    t.board(V(0.262, 0.47, FRONT - 0.001), V(0.085, 0.020, 0.004), 0.002, plain([0x3a5a78, 0x7a3a30, 0x4a4f50][(r(4) * 2.99) as usize], 0.5));
    t.board(V(0.262, 0.155, FRONT - 0.002), V(0.120, 0.034, 0.003), 0.001, metal(darker(tint, 0.35), 1.1));
    screws(t, ((right + 0.022, 0.026), (WIDE * 0.5 - 0.022, TALL - 0.026)), FRONT - 0.001, 0.26, seed + 5);
    if r(5) < 0.6 {
        stickers(t, ((0.20, 0.24), (0.33, 0.40)), FRONT + 0.001, 1, seed + 6);
    }
    // Two pipes in foam that the sun has eaten, taped, and gone into the wall.
    let side = WIDE * 0.5;
    for (i, (y, thick)) in [(0.10, 0.017), (0.155, 0.012)].into_iter().enumerate() {
        let (foam, out) = (plain([0x8a8676, 0x6f6d62][i], 1.1), 0.060 + 0.022 * i as f32);
        t.rod(V(side - 0.01, y, 0.23), V(side + out, y, 0.23), thick, foam);
        t.rod(V(side + out, y, 0.23), V(side + out, y + 0.02, 0.012), thick, foam);
        t.drum(V(side + out, y, 0.13), V(side + out, y, 0.165), (thick * 1.12, thick * 1.12), plain(0x2a2b2c, 0.6), 12);
    }
    t.drum(V(side + 0.07, 0.145, 0.), V(side + 0.07, 0.145, 0.014), (0.062, 0.058), plain(0x77766c, 0.9), 14);
    t.cable(V(side - 0.02, 0.21, 0.28), V(side + 0.11, 0.05, 0.012), 0.09, 0.005, RUBBER);
    // The hose for the water ends a hand below, wherever that may be.
    t.cable(V(0.05, 0.004, 0.20), V(0.11, -0.62, 0.030), 0.05, 0.0085, plain(0x7b7c74, 0.7));
    t.b.fine = was;
    // Two brackets of angle iron.
    for s in [-0.29, 0.29] {
        t.board(V(s, -0.012, 0.195), V(0.036, 0.024, 0.39), 0.003, RUST);
        t.board(V(s, -0.155, 0.011), V(0.036, 0.31, 0.022), 0.003, RUST);
        t.rod(V(s, -0.29, 0.022), V(s, -0.022, 0.330), 0.0095, RUST);
        t.board(V(s, 0.002, 0.30), V(0.050, 0.012, 0.040), 0.003, RUBBER);
    }
}

//! The grand piano in the penthouse: lacquer, an iron plate the colour of old gold, strings, a song on its stand.
//!
//! It stands open, the lid on its prop, as a piano waits for somebody who never comes. Everything
//! that moves while it is played is drawn anew in every picture ([`action`]): 88 keys that tip, the
//! hammers behind them, the dampers on the strings. The rest never changes. piano.rs has the
//! rules and the places of the keys, audio/piano.rs the sound.
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin::*, Paint};
use geometry::Batch;
use joinery::*;
use mesh::emit;
use piano::{beside, black, FOOT, HALF, HEIGHT, TUNE};

const LACQUER: Paint = plain(0x070708, 0.05);
const FELT: Paint = plain(0x8d8576, 1.6);
const IVORY: Paint = plain(0xc9bfa6, 0.22);
const EBONY: Paint = plain(0x0b0b0c, 0.20);
/// The cast iron plate, bronzed.
const PLATE_GOLD: Paint = metal(0x7d5f2c, 0.55);
const SPRUCE: Paint = plain(0x7a5730, 0.5);
const STEEL_WIRE: Paint = metal(0x8f9196, 0.35);
const COPPER_WIRE: Paint = metal(0x8a4e2a, 0.45);
const PAPER: Paint = plain(0xbdb294, 1.4);
const INK: Paint = plain(0x17130f, 1.2);

/// Half the width of the body, the lower edge of its rim, and the upper one.
const SIDE: f32 = 0.74;
const LOW: f32 = 0.655;
const RIM: f32 = 0.975;
/// Where the strings begin, how high they run, and where the hammers strike them.
const PINS: f32 = -0.47;
const STRINGS: f32 = 0.915;
const STRIKE: f32 = -0.525;
/// Front and back end of the white keys, and the front of the black ones.
const WHITE: (f32, f32) = (-0.022, -0.222);
const BLACK: f32 = -0.078;
/// How far the lid is open, in degrees.
const OPEN: f32 = 33.;

/// The long side is straight, the other one swings in, because low strings are long and high ones
/// short. Points (north, east) as whoever plays sees them, from the front to the tail.
fn outline(long: f32) -> Vec<(f32, f32)> {
    let scale = (long - 0.03) / 2.125;
    [
        (0.74f32, -0.24f32), (0.74, -0.60), (0.715, -0.76), (0.63, -0.90), (0.48, -1.01), (0.33, -1.14), (0.22, -1.32), (0.15, -1.52),
        (0.07, -1.74), (-0.04, -1.93), (-0.20, -2.06), (-0.40, -2.125), (-0.58, -2.10), (-0.69, -2.02), (-0.74, -1.90),
    ]
    .iter()
    .map(|q| (q.0, if q.1 < -0.3 { q.1 * scale } else { q.1 }))
    .collect()
}
/// The same curve pushed outwards, or inwards with a minus sign.
fn grown(line: &[(f32, f32)], by: f32) -> Vec<(f32, f32)> {
    normals(line).iter().zip(line).map(|(n, q)| (q.0 + n.0 * by, q.1 + n.1 * by)).collect()
}
fn normals(line: &[(f32, f32)]) -> Vec<(f32, f32)> {
    (0..line.len())
        .map(|i| {
            let (a, c) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
            let (u, v) = (a.1 - c.1, c.0 - a.0);
            let l = (u * u + v * v).sqrt().max(1e-6);
            (u / l, v / l)
        })
        .collect()
}
/// How far back a curve reaches at a distance from the middle.
fn depth(line: &[(f32, f32)], u: f32) -> f32 {
    line.windows(2)
        .filter(|w| (w[0].0 - u) * (w[1].0 - u) <= 0. && w[0].0 != w[1].0)
        .map(|w| w[0].1 + (w[1].1 - w[0].1) * (u - w[0].0) / (w[1].0 - w[0].0))
        .fold(-0.5, f32::min)
}

pub fn build(b: &mut Builder, s: &Block) {
    let long = s.h.0 * 2.;
    let mut k = Bench::new(b, FOOT, 90.);
    let line = outline(long);
    body(&mut k, &line, long);
    inside(&mut k, &line);
    lid(&mut k, &line, long);
    front(&mut k);
    legs(&mut k, long);
    stand(&mut k);
    lamp(&mut k);
    // The stool, drawn up as if somebody had only just left.
    let mut p = k.part(V(0.02, 0., 0.50), 3., 0.);
    p.cushion(V(0., 0.475, 0.), V(0.66, 0.09, 0.35), Paint(LEATHER, 0x17130f, 0.6));
    p.board(V(0., 0.42, 0.), V(0.64, 0.05, 0.33), 0.006, LACQUER);
    for (u, v) in [(-0.28, -0.13), (0.28, -0.13), (-0.28, 0.13), (0.28, 0.13)] {
        p.lathe(V(u, 0., v), &[(0.014, 0.), (0.022, 0.10), (0.024, 0.30), (0.030, 0.40)], LACQUER, 10);
    }
    for t in [-1., 1.] {
        p.stud(V(t * 0.325, 0.43, 0.), V(t * 0.355, 0.43, 0.), (0.022, 0.020), BRASS, 12);
    }
}

/// Draw something with corners given in measures of the piano.
fn shape(k: &mut Bench, mid: V, size: V, paint: Paint, draw: impl FnOnce(&mut Batch, &dyn Fn(f32, f32, f32) -> V, &dyn Fn(f32, f32, f32) -> V)) {
    let (at, right, front) = (k.at(mid.0, mid.1, mid.2), k.way(1., 0., 0.), k.way(0., 0., 1.));
    let foot = k.at(0., 0., 0.);
    let size = right.abs() * size.0 + front.abs() * size.2 + Y * size.1;
    k.b.round(at, size, paint.0, |batch| {
        batch.color(paint.1, paint.2);
        draw(batch, &|u, h, v| foot + right * u + Y * h + front * v, &|u, h, v| (right * u + Y * h + front * v).unit());
    });
}

/// The bent rim, outside and inside, its upper edge, and what only somebody sees who hides below.
fn body(k: &mut Bench, line: &[(f32, f32)], long: f32) {
    let out = normals(line);
    let inner = grown(line, -0.034);
    let (mid, size) = (V(0., 0.82, -long * 0.5), V(1.6, 0.4, long));
    let (first, last) = (line[0].1, line[line.len() - 1].1);
    shape(k, mid, size, LACQUER, |batch, at, way| {
        for i in 0..line.len() - 1 {
            for (j, h) in [(i, LOW), (i + 1, LOW), (i + 1, RIM), (i, RIM)] {
                emit(batch, at(line[j].0, h, line[j].1), way(out[j].0, 0., out[j].1));
            }
            for q in [line[i], line[i + 1], inner[i + 1], inner[i]] {
                emit(batch, at(q.0, RIM, q.1), Y);
            }
        }
        for (v, h) in [(last, LOW), (first, LOW), (first, RIM), (last, RIM)] {
            emit(batch, at(-SIDE, h, v), way(-1., 0., 0.));
        }
        for (u, v) in [(-SIDE, last), (-SIDE, first), (-SIDE + 0.034, first), (-SIDE + 0.034, last)] {
            emit(batch, at(u, RIM, v), Y);
        }
        batch.color(0x120d0a, 1.);
        for i in 0..line.len() - 1 {
            for (u, v) in [(-SIDE, line[i].1), line[i], line[i + 1], (-SIDE, line[i + 1].1)] {
                emit(batch, at(u, LOW, v), Y * -1.);
            }
        }
    });
    // Inside, the rim is veneered with warm, polished wood.
    shape(k, mid, size, plain(0x4a2612, 0.18), |batch, at, way| {
        for i in 0..line.len() - 1 {
            for (j, h) in [(i, 0.80), (i + 1, 0.80), (i + 1, RIM), (i, RIM)] {
                emit(batch, at(inner[j].0, h, inner[j].1), way(-out[j].0, 0., -out[j].1));
            }
        }
        for (v, h) in [(last, 0.80), (first, 0.80), (first, RIM), (last, RIM)] {
            emit(batch, at(-SIDE + 0.034, h, v), way(1., 0., 0.));
        }
    });
    // The soundboard, which does the singing.
    shape(k, V(0., 0.80, -long * 0.5), V(1.5, 0.02, long), SPRUCE, |batch, at, _| {
        for i in 0..inner.len() - 1 {
            for (u, v) in [(-SIDE + 0.03, inner[i].1), inner[i], inner[i + 1], (-SIDE + 0.03, inner[i + 1].1)] {
                emit(batch, at(u, 0.80, v), Y);
            }
        }
    });
}

/// Iron plate, tuning pins and strings.
fn inside(k: &mut Bench, line: &[(f32, f32)]) {
    let edge = grown(line, -0.040);
    let far = grown(line, -0.105);
    let long = -line.iter().map(|q| q.1).fold(0., f32::min);
    // The border of the plate, and its broad front with the pins.
    shape(k, V(0., 0.89, -long * 0.5), V(1.5, 0.04, long), PLATE_GOLD, |batch, at, way| {
        let h = 0.892;
        for i in 1..edge.len() - 1 {
            for q in [edge[i], edge[i + 1], far[i + 1], far[i]] {
                emit(batch, at(q.0, h, q.1), Y);
            }
            for (q, y) in [(far[i], h), (far[i + 1], h), (far[i + 1], h - 0.03), (far[i], h - 0.03)] {
                emit(batch, at(q.0, y, q.1), way(-1., 0., 0.4));
            }
        }
        let last = edge[edge.len() - 1].1;
        for (u, v) in [(-0.70, -0.44), (-0.645, -0.44), (-0.645, last), (-0.70, last)] {
            emit(batch, at(u, h, v), Y);
        }
    });
    let wide = 2. * SIDE - 0.075;
    k.board(V(0., 0.880, -0.362), V(wide, 0.03, 0.22), 0.004, PLATE_GOLD);
    k.board(V(0., 0.898, PINS + 0.010), V(wide - 0.06, 0.030, 0.020), 0.004, PLATE_GOLD);
    // Struts hold twenty tons of pull apart. The bass has its own corner.
    for (u, to) in [(-0.235f32, -0.13f32), (0.075, 0.075), (0.34, 0.34), (0.55, 0.55)] {
        let end = depth(&far, to) + 0.02;
        let (a, z) = (V(u, 0.925, PINS + 0.02), V(to, 0.925, end));
        let turn = ((z.0 - a.0) / (a.2 - z.2)).atan().to_degrees();
        let mid = (a + z) * 0.5;
        let mut p = k.part(V(mid.0, 0., mid.2), turn, 0.);
        p.board(V(0., 0.916, 0.), V(0.022, 0.036, (z - a).len()), 0.006, PLATE_GOLD);
    }
    k.b.fine = true;
    for key in 21..=108u8 {
        let u = beside(key) * 0.97;
        let bass = key < 47;
        let h = if bass { STRINGS + 0.020 } else { STRINGS };
        // Bass strings run across the others, towards the middle of the soundboard.
        let to = if bass { (u * 0.80 + 0.20).min(0.10) } else { u + 0.02 - 0.05 * (1. - (key as f32 - 47.) / 61.) };
        let end = (depth(&far, to) + 0.03).max(if bass { -1.95 } else { -1.75 });
        let end = end.min(PINS - 0.10);
        let (r, paint) = if bass { (0.0011 + 0.0011 * (47 - key) as f32 / 26., COPPER_WIRE) } else { (0.0007, STEEL_WIRE) };
        // One copper string for each of the lowest notes, then two, and three of steel.
        let count = if key < 31 { 1 } else if bass { 2 } else { 3 };
        for i in 0..count {
            let off = (i as f32 - (count - 1) as f32 * 0.5) * 0.0042;
            string(k, V(u + off, h, PINS), V(to + off, h, end), r, paint);
            let pin = -0.285 - 0.034 * i as f32 - if black(key) { 0.017 } else { 0. };
            string(k, V(u + off, STRINGS, PINS), V(u + off, 0.905, pin), 0.0007, STEEL_WIRE);
            k.stud(V(u + off, 0.89, pin), V(u + off, 0.932, pin + 0.004), (0.0031, 0.0031), STEEL_WIRE, 5);
        }
    }
    k.b.fine = false;
    k.board(V(0., 0.898, -0.285), V(wide - 0.05, 0.008, 0.012), 0.002, plain(0x4a1210, 1.6));
}

/// One string: a flat ribbon is enough, nobody can see that it is round.
fn string(k: &mut Bench, a: V, z: V, r: f32, paint: Paint) {
    let mid = (a + z) * 0.5;
    let size = V((a.0 - z.0).abs() + 0.02, 0.02, (a.2 - z.2).abs());
    shape(k, mid, size, paint, |batch, at, way| {
        for (p, side) in [(a, -1.), (a, 1.), (z, 1.), (z, -1.)] {
            emit(batch, at(p.0 + side * r, p.1, p.2), way(side * 0.7, 1., 0.));
        }
    });
}

/// The lid turns on the straight side and leans on its prop. Its front part is folded back on top.
fn lid(k: &mut Bench, line: &[(f32, f32)], long: f32) {
    let wider = grown(line, 0.014);
    let (sin, cos) = OPEN.to_radians().sin_cos();
    let hinge = -SIDE - 0.014;
    let up = |u: f32, thick: f32| {
        let s = u - hinge;
        (hinge + s * cos - thick * sin, RIM + 0.004 + s * sin + thick * cos)
    };
    // From where it is folded to the tail.
    let fold = -0.60 * (long - 0.03) / 2.125;
    let main: Vec<(f32, f32)> = wider.iter().copied().filter(|q| q.1 <= fold + 0.01).collect();
    let high = 1.5 * sin;
    let mid = V(-0.1, RIM + high * 0.5, -long * 0.5 - 0.2);
    let size = V(1.4, high, long);
    let slab = |k: &mut Bench, points: &[(f32, f32)], (low, top): (f32, f32)| {
        let out = normals(points);
        shape(k, mid, size, LACQUER, |batch, at, way| {
            let put = |batch: &mut Batch, (u, v): (f32, f32), thick: f32, n: V| {
                let (x, y) = up(u, thick);
                emit(batch, at(x, y, v), n);
            };
            for i in 0..points.len() - 1 {
                let (a, c) = (points[i], points[i + 1]);
                for (thick, n) in [(low, way(sin, -cos, 0.)), (top, way(-sin, cos, 0.))] {
                    for q in [(hinge, a.1), a, c, (hinge, c.1)] {
                        put(batch, q, thick, n);
                    }
                }
                for (j, thick) in [(i, low), (i + 1, low), (i + 1, top), (i, top)] {
                    put(batch, points[j], thick, way(out[j].0 * cos, out[j].0 * sin, out[j].1));
                }
            }
            // The front edge and the one at the tail.
            for (q, n) in [(points[0], 1.), (points[points.len() - 1], -1.)] {
                for (u, thick) in [(hinge, low), (q.0, low), (q.0, top), (hinge, top)] {
                    put(batch, (u, q.1), thick, way(0., 0., n));
                }
            }
        });
    };
    slab(k, &main, (0., 0.020));
    // The folded part is as deep as the opening in front of it.
    let deep = (-0.24 - fold).abs();
    let flap: Vec<(f32, f32)> = [(SIDE - 0.01, fold - 0.004), (SIDE - 0.02, fold - deep * 0.55), (0.60, fold - deep)].into();
    slab(k, &flap, (0.022, 0.040));
    for v in [-0.75, -1.25, -1.72] {
        k.wire(V(hinge + 0.004, RIM + 0.002, v), V(hinge + 0.004, RIM + 0.002, v - 0.09), 0.008, BRASS);
    }
    // The prop stands on the bent side and holds the lid where it is widest.
    let v = -0.93;
    let foot = V(depth_side(line, v) - 0.017, RIM, v);
    let (x, y) = up(0.52, 0.);
    k.rod(foot, V(x, y - 0.004, v - 0.02), 0.009, LACQUER);
    k.stud(foot - Y * 0.002, foot + Y * 0.014, (0.017, 0.013), BRASS, 12);
}
/// How far to the right the rim stands at a depth.
fn depth_side(line: &[(f32, f32)], v: f32) -> f32 {
    line.windows(2)
        .find(|w| w[0].1 >= v && w[1].1 <= v)
        .map_or(SIDE, |w| w[0].0 + (w[1].0 - w[0].0) * (v - w[0].1) / (w[1].1 - w[0].1).min(-1e-4))
}

/// Around the keys: two arms, the bed, and the fall behind them with the name of the maker.
fn front(k: &mut Bench) {
    for t in [-1., 1.] {
        k.board(V(t * (SIDE - 0.031), 0.765, -0.165), V(0.062, 0.25, 0.35), 0.014, LACQUER);
        k.board(V(t * (SIDE - 0.031), 0.930, -0.300), V(0.062, 0.088, 0.13), 0.012, LACQUER);
        // Cheek blocks at both ends of the keys.
        k.board(V(t * (HALF + 0.005 + 0.0015), 0.708, -0.125), V(0.006, 0.06, 0.21), 0.002, LACQUER);
    }
    k.board(V(0., 0.655, -0.17), V(SIDE * 2. - 0.01, 0.05, 0.36), 0.006, LACQUER);
    k.board(V(0., 0.684, -0.008), V(HALF * 2. + 0.01, 0.046, 0.020), 0.004, LACQUER);
    // Dark below the keys, so that no light shows between them.
    k.slip(V(0., 0.682, -0.12), V(HALF * 2., 0.003, 0.20), plain(0x050505, 1.6));
    k.board(V(0., 0.845, -0.238), V(HALF * 2. + 0.01, 0.22, 0.022), 0.006, LACQUER);
    k.board(V(0., 0.952, -0.262), V(HALF * 2. + 0.01, 0.020, 0.056), 0.006, LACQUER);
    k.slip(V(0., HEIGHT + 0.014, -0.2255), V(HALF * 2., 0.006, 0.005), plain(0x5a1512, 1.6));
    let brass = metal(0xe0b468, 0.45);
    letters(k, V(0., 0.866, -0.2262), "ORLOW", 0.0040, brass, V(1., 0., 0.), V(0., 1., 0.));
}

/// Inlaid letters with their middle at `mid`, seven times `size` high.
fn letters(k: &mut Bench, mid: V, text: &str, size: f32, paint: Paint, right: V, up: V) {
    let (wide, all) = signwriter::strokes(text, size, paint.1, 0., 1, 7);
    let left = mid - right * (wide * 0.5) - up * (3.5 * size);
    let n = k.way(0., 0., 1.);
    let (from, right, up) = (k.at(left.0, left.1, left.2), k.way(right.0, right.1, right.2), k.way(up.0, up.1, up.2));
    let was = std::mem::replace(&mut k.b.fine, true);
    let at = k.at(mid.0, mid.1, mid.2);
    k.b.round(at, right.abs() * wide + up.abs() * (8. * size) + n.abs() * 0.01, paint.0, |batch| {
        batch.color(paint.1, paint.2);
        for three in all {
            for i in [0, 1, 2, 2] {
                emit(batch, from + right * three[i].0.0 + up * three[i].0.1, n);
            }
        }
    });
    k.b.fine = was;
}

/// Three legs on brass wheels, and the lyre with the pedals.
fn legs(k: &mut Bench, long: f32) {
    let scale = (long - 0.03) / 2.125;
    for (u, v) in [(-0.60, -0.36), (0.60, -0.36), (-0.36, -1.72 * scale)] {
        k.lathe(V(u, 0.07, v), &[(0.034, 0.), (0.036, 0.03), (0.048, 0.40), (0.060, 0.54), (0.066, 0.585)], LACQUER, 8);
        k.lathe(V(u, 0., v), &[(0.018, 0.012), (0.030, 0.022), (0.030, 0.05), (0.020, 0.072)], BRASS, 12);
        k.rod(V(u - 0.012, 0.024, v + 0.02), V(u + 0.012, 0.024, v + 0.02), 0.024, BRASS);
    }
    for t in [-1., 1.] {
        k.wire(V(t * 0.07, 0.13, -0.42), V(t * 0.10, 0.655, -0.38), 0.014, LACQUER);
    }
    k.board(V(0., 0.105, -0.41), V(0.30, 0.07, 0.14), 0.01, LACQUER);
    for u in [-0.075, 0., 0.075] {
        k.board(V(u, 0.085, -0.30), V(0.032, 0.008, 0.13), 0.003, BRASS);
    }
}

/// A small brass lamp with an arm like a swan's neck.
fn lamp(k: &mut Bench) {
    let head = level::plans::penthouse::PIANO_LAMP - FOOT;
    let (u, h, v) = (-head.2, head.1, head.0);
    let foot = V(-0.62, 0.962, -0.264);
    k.lathe(foot, &[(0.036, 0.), (0.036, 0.008), (0.012, 0.016), (0.006, 0.022)], BRASS, 16);
    let line: Vec<V> = (0..=14)
        .map(|i| {
            let t = i as f32 / 14.;
            // Straight up, then over in a bow and down into the shade.
            let bow = ((t - 0.35) / 0.65).clamp(0., 1.);
            let turn = bow * bow * (3. - 2. * bow);
            V(foot.0 + (u - foot.0) * turn, foot.1 + 0.02 + (h + 0.075 - foot.1) * (t * 1.9).min(1.) - 0.022 * turn * turn, foot.2 + (v - foot.2) * turn)
        })
        .collect();
    k.tube(&line, 0.0042, 7, BRASS);
    // The shade: brass outside, white and bright inside.
    let at = V(u, h, v);
    k.lathe(at, &[(0.052, -0.006), (0.050, 0.004), (0.036, 0.036), (0.016, 0.054), (0.008, 0.066)], BRASS, 20);
    k.stud(at - Y * 0.004, at - Y * 0.0045, (0.046, 0.046), Paint(GLOW, 0xffc98c, 0.9), 16);
}

/// The music stand, and the one sheet on it: a short song, written by hand, with the names of its
/// notes below in pencil for somebody who was only learning.
fn stand(k: &mut Bench) {
    let mut p = k.part(V(0., 0.962, -0.330), 0., 14.);
    p.board(V(0., 0.115, -0.006), V(0.60, 0.225, 0.012), 0.004, LACQUER);
    p.board(V(0., 0.004, 0.016), V(0.60, 0.012, 0.040), 0.004, LACQUER);
    for (u, turn) in [(-0.108, 0.6), (0.108, 0.6)] {
        // One stands a little further back than the other.
        p.part(V(u, 0.010, 0.004), turn, 0.).board(V(0., 0.148, 0.), V(0.212, 0.296, 0.0012), 0., PAPER);
    }
    let mut p = p.part(V(0., 0.010, 0.0062), 0., 0.);
    let was = std::mem::replace(&mut p.b.fine, true);
    letters(&mut p, V(-0.108, 0.268, 0.), "FOR SUBJECT 0", 0.0019, INK, V(1., 0., 0.), V(0., 1., 0.));
    letters(&mut p, V(0.108, 0.268, 0.), "SLOWLY", 0.0014, INK, V(1., 0., 0.), V(0., 1., 0.));
    // The song goes on across both pages, larger than print.
    let gap = 0.0098;
    let staff = |p: &mut Bench, bottom: f32| {
        for i in 0..5 {
            for u in [-0.108, 0.108] {
                p.slip(V(u, bottom + gap * i as f32, 0.), V(0.192, 0.0009, 0.0003), INK);
            }
        }
        for u in [-0.204, -0.012, 0.012, 0.204] {
            p.slip(V(u, bottom + gap * 2., 0.), V(0.0009, gap * 4., 0.0003), INK);
        }
    };
    let base = 0.178;
    staff(&mut p, base);
    const PLACES: [f32; 9] = [-0.176, -0.136, -0.092, -0.046, 0.036, 0.074, 0.110, 0.146, 0.182];
    for (&key, u) in TUNE.iter().zip(PLACES) {
        // Lines and gaps, counted from the E on the lowest line. No black key in this song.
        let line = |k: u8| (21..k).filter(|k| !black(*k)).count() as f32;
        let h = base + (line(key) - line(64)) * gap * 0.5;
        oval(&mut p, V(u, h, 0.0002), 0.0068, 0.0043);
        let up = line(key) < line(71);
        let side = if up { 0.0061 } else { -0.0061 };
        p.slip(V(u + side, h + if up { 0.015 } else { -0.015 }, 0.), V(0.0010, 0.030, 0.0003), INK);
        let name = ["C", "", "D", "", "E", "F", "", "G", "", "A", "", "B"][key as usize % 12];
        letters(&mut p, V(u, base - 0.030, 0.), name, 0.0019, plain(0x3a3a40, 1.4), V(1., 0., 0.), V(0., 1., 0.));
    }
    // Below, somebody wrote the left hand and gave up.
    for (row, base) in [0.082, 0.022].into_iter().enumerate() {
        staff(&mut p, base);
        for i in 0..if row == 0 { 7 } else { 3 } {
            let u = [-0.180, -0.146, -0.100, -0.056, 0.040, 0.090, 0.140][i];
            let h = base + gap * 0.5 * (dice(i as i32 * 7 + row as i32 * 31 + 5) * 7.).floor();
            oval(&mut p, V(u, h, 0.0002), 0.0050, 0.0033);
            p.slip(V(u + 0.0045, h + 0.012, 0.), V(0.0008, 0.024, 0.0003), INK);
        }
    }
    p.b.fine = was;
}

/// The head of a note, leaning as a pen leaves it.
fn oval(k: &mut Bench, mid: V, a: f32, b: f32) {
    shape_flat(k, mid, a, |i| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
        let (x, y) = (c * a, s * b);
        (x * 0.94 - y * 0.34, y * 0.94 + x * 0.34)
    });
}
fn shape_flat(k: &mut Bench, mid: V, r: f32, point: impl Fn(i32) -> (f32, f32)) {
    let n = k.way(0., 0., 1.);
    let at = |i: i32| {
        let (x, y) = point(i);
        k.at(mid.0 + x, mid.1 + y, mid.2)
    };
    let points: Vec<V> = (0..12).map(at).collect();
    let c = k.at(mid.0, mid.1, mid.2);
    k.b.round(c, V(r, r, r) * 2., INK.0, |batch| {
        batch.color(INK.1, INK.2);
        for i in (0..12).step_by(2) {
            for p in [c, points[i], points[i + 1], points[(i + 2) % 12]] {
                emit(batch, p, n);
            }
        }
    });
}

/// Where the light on the keys is measured.
pub const LAP: V = V(FOOT.0 + 0.05, FOOT.1 + 0.95, FOOT.2);

/// What moves while somebody plays: the keys, and from close by the hammers and dampers too. Returns false
/// if the piano is too far away to see any of it.
pub fn action(batch: &mut Batch, g: &Game, eye: V) -> bool {
    let far = (eye - LAP).len();
    if far > 24. {
        return false;
    }
    let p = |u: f32, h: f32, v: f32| V(FOOT.0 + v, FOOT.1 + h, FOOT.2 - u);
    // The six sides of a block, except the two that cannot be seen. `drop` is how far its front has
    // gone down, while its back stays where it is.
    let block = |batch: &mut Batch, (u, wide, top): (f32, f32, f32), (front, back): (f32, f32), (high, low): (f32, f32), drop: f32| {
        let (a, c) = (wide * 0.5, top * 0.5);
        // The end that whoever plays looks at is rounded off a little.
        let lip = (high - low) * 0.12;
        let corners = [
            ([p(u - c, high - drop, front - lip), p(u + c, high - drop, front - lip), p(u + c, high, back), p(u - c, high, back)], Y),
            ([p(u - a, low - drop, front), p(u + a, low - drop, front), p(u + c, high - drop, front - lip), p(u - c, high - drop, front - lip)], X),
            ([p(u - a, low - drop, front), p(u - c, high - drop, front - lip), p(u - c, high, back), p(u - a, low, back)], Z),
            ([p(u + a, low - drop, front), p(u + c, high - drop, front - lip), p(u + c, high, back), p(u + a, low, back)], Z * -1.),
        ];
        for (four, n) in corners {
            for c in four {
                emit(batch, c, n);
            }
        }
    };
    let white = 2. * HALF / 52.;
    for key in 21..=108u8 {
        let down = g.piano.down.get(key as usize - 21).copied().unwrap_or(0.);
        let u = beside(key);
        if black(key) {
            batch.tex(EBONY.0, 1., 0.);
            batch.color(EBONY.1, EBONY.2);
            block(batch, (u, 0.0118, 0.0090), (BLACK, WHITE.1), (HEIGHT + 0.0115, HEIGHT - 0.012), down * 0.0085);
        } else {
            batch.tex(IVORY.0, 1., 0.);
            // Ivory: no two of them have aged alike, and the middle is where hands have been.
            let worn = 0.90 + 0.12 * dice(key as i32 + 800) - 0.05 * (-(u * 3.).powi(2)).exp();
            batch.color(toned(IVORY.1, worn), IVORY.2);
            block(batch, (u, white - 0.0009, white - 0.0014), WHITE, (HEIGHT, HEIGHT - 0.022), down * 0.0100);
        }
    }
    if far < 7. {
        for key in 21..=108u8 {
            let down = g.piano.down.get(key as usize - 21).copied().unwrap_or(0.);
            let u = beside(key) * 0.97;
            let bass = if key < 47 { 0.020 } else { 0. };
            // The hammer jumps when the key goes down and waits halfway until it comes up.
            let jump = down * 0.018 + (1. - (2. * down - 1.).abs()) * 0.024;
            batch.tex(FELT.0, 1., 0.);
            batch.color(FELT.1, FELT.2);
            block(batch, (u, 0.0095, 0.0060), (STRIKE + 0.014, STRIKE - 0.014), (0.868 + jump + bass, 0.835 + jump + bass), 0.);
            if key < 90 {
                let lifted = STRINGS + 0.0015 + bass + 0.007 * down.max(g.piano.pedal as u8 as f32);
                block(batch, (u, 0.0095, 0.0095), (STRIKE - 0.028, STRIKE - 0.078), (lifted + 0.008, lifted), 0.);
                batch.tex(EBONY.0, 1., 0.);
                batch.color(EBONY.1, 0.5);
                block(batch, (u, 0.0095, 0.0085), (STRIKE - 0.029, STRIKE - 0.077), (lifted + 0.030, lifted + 0.008), 0.);
            }
        }
    }
    true
}

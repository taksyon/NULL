//! Letters painted on walls, and the cheap displays of the streets.
//!
//! Painted letters come from a sign painter's alphabet of stems, bars, slopes and bows. Every
//! letter is a handful of strokes with a brush as wide as a sixth of its height. The points of a
//! stroke lie a little beside where they should, since a hand held the brush, and where the rain
//! has worked longest whole flakes are missing, so that the wall shows through.
//!
//! A display is a flat box with dots of light behind dark glass. From across the street they run
//! together into letters, from close by one sees each dot, and the grey ones between them.
use super::*;
use bake::{Patch, Shape};
use carpenter::{metal, plain, Bench};
use fittings::{shelter, skin::*};
use mesh::emit;
use std::f32::consts::PI;

/// Half the width of the brush. Letters are seven units high.
const H: f32 = 0.60;

#[derive(Clone, Copy)]
enum Stroke {
    /// Upright at x, from y to y.
    Stem(f32, f32, f32),
    /// Level at y, from x to x.
    Bar(f32, f32, f32),
    /// From one point to another, cut off level at both ends.
    Slope(f32, f32, f32, f32),
    /// Part of an ellipse: middle, the two radii, from one angle to another in degrees.
    Bow(f32, f32, f32, f32, f32, f32),
}
use Stroke::*;

/// The strokes of a letter and how wide it is.
fn letter(c: char) -> (f32, &'static [Stroke]) {
    match c {
        'A' => (5.0, &[Slope(0.65, 0., 2.32, 7.), Slope(4.35, 0., 2.68, 7.), Bar(2.0, 1.3, 3.7)]),
        'B' => (4.7, &[Stem(0.6, 0., 7.), Bar(6.4, 0.6, 2.4), Bar(3.65, 0.6, 2.5), Bar(0.6, 0.6, 2.5), Bow(2.4, 5.02, 1.45, 1.38, -90., 90.), Bow(2.5, 2.12, 1.6, 1.52, -90., 90.)]),
        'C' => (4.6, &[Bow(2.35, 4.6, 1.75, 1.8, 18., 180.), Stem(0.6, 2.4, 4.6), Bow(2.35, 2.4, 1.75, 1.8, 180., 342.)]),
        'D' => (4.8, &[Stem(0.6, 0., 7.), Bar(6.4, 0.6, 2.2), Bar(0.6, 0.6, 2.2), Bow(2.2, 4.4, 2.0, 2.0, 0., 90.), Stem(4.2, 2.6, 4.4), Bow(2.2, 2.6, 2.0, 2.0, -90., 0.)]),
        'E' => (4.1, &[Stem(0.6, 0., 7.), Bar(6.4, 0.6, 4.0), Bar(3.6, 0.6, 3.5), Bar(0.6, 0.6, 4.0)]),
        'F' => (4.0, &[Stem(0.6, 0., 7.), Bar(6.4, 0.6, 3.9), Bar(3.5, 0.6, 3.4)]),
        'G' => (4.8, &[Bow(2.4, 4.6, 1.8, 1.8, 18., 180.), Stem(0.6, 2.4, 4.6), Bow(2.4, 2.4, 1.8, 1.8, 180., 360.), Stem(4.2, 2.4, 3.6), Bar(3.1, 2.5, 4.2)]),
        'H' => (4.8, &[Stem(0.6, 0., 7.), Stem(4.2, 0., 7.), Bar(3.6, 0.6, 4.2)]),
        'I' => (1.2, &[Stem(0.6, 0., 7.)]),
        'J' => (4.0, &[Stem(3.4, 2.1, 7.), Bow(2.0, 2.1, 1.4, 1.5, 190., 360.)]),
        'K' => (4.8, &[Stem(0.6, 0., 7.), Slope(1.0, 2.7, 4.0, 7.), Slope(2.1, 3.9, 4.2, 0.)]),
        'L' => (3.9, &[Stem(0.6, 0., 7.), Bar(0.6, 0.6, 3.8)]),
        'M' => (5.9, &[Stem(0.6, 0., 7.), Stem(5.3, 0., 7.), Slope(0.75, 7., 2.85, 1.9), Slope(5.15, 7., 3.05, 1.9)]),
        'N' => (4.9, &[Stem(0.6, 0., 7.), Stem(4.3, 0., 7.), Slope(0.75, 7., 4.15, 0.)]),
        'O' => (4.9, &[Bow(2.45, 4.6, 1.85, 1.8, 0., 180.), Stem(0.6, 2.4, 4.6), Stem(4.3, 2.4, 4.6), Bow(2.45, 2.4, 1.85, 1.8, 180., 360.)]),
        'P' => (4.5, &[Stem(0.6, 0., 7.), Bar(6.4, 0.6, 2.2), Bar(3.0, 0.6, 2.2), Bow(2.2, 4.7, 1.7, 1.7, -90., 90.)]),
        'Q' => (4.9, &[Bow(2.45, 4.6, 1.85, 1.8, 0., 180.), Stem(0.6, 2.4, 4.6), Stem(4.3, 2.4, 4.6), Bow(2.45, 2.4, 1.85, 1.8, 180., 360.), Slope(2.6, 1.8, 4.2, -0.4)]),
        'R' => (4.7, &[Stem(0.6, 0., 7.), Bar(6.4, 0.6, 2.2), Bar(3.1, 0.6, 2.2), Bow(2.2, 4.75, 1.7, 1.65, -90., 90.), Slope(2.3, 3.2, 4.0, 0.)]),
        'S' => (4.5, &[Bow(2.25, 4.98, 1.62, 1.42, 25., 270.), Bow(2.25, 2.10, 1.68, 1.50, -155., 90.)]),
        'T' => (4.4, &[Bar(6.4, 0., 4.4), Stem(2.2, 0., 6.2)]),
        'U' => (4.8, &[Stem(0.6, 2.4, 7.), Stem(4.2, 2.4, 7.), Bow(2.4, 2.4, 1.8, 1.8, 180., 360.)]),
        'V' => (4.8, &[Slope(0.65, 7., 2.25, 0.), Slope(4.15, 7., 2.55, 0.)]),
        'W' => (6.9, &[Slope(0.65, 7., 1.9, 0.), Slope(3.35, 7., 2.1, 0.), Slope(3.55, 7., 4.8, 0.), Slope(6.25, 7., 5.0, 0.)]),
        'X' => (4.7, &[Slope(0.7, 0., 4.0, 7.), Slope(0.7, 7., 4.0, 0.)]),
        'Y' => (4.6, &[Slope(0.65, 7., 2.2, 2.9), Slope(3.95, 7., 2.4, 2.9), Stem(2.3, 0., 3.4)]),
        'Z' => (4.4, &[Bar(6.4, 0.3, 4.1), Bar(0.6, 0.3, 4.1), Slope(0.95, 0.8, 3.45, 6.2)]),
        '0' => (4.6, &[Bow(2.3, 4.6, 1.7, 1.8, 0., 180.), Stem(0.6, 2.4, 4.6), Stem(4.0, 2.4, 4.6), Bow(2.3, 2.4, 1.7, 1.8, 180., 360.)]),
        '1' => (2.7, &[Stem(1.9, 0., 7.), Slope(0.55, 5.1, 1.7, 6.9)]),
        '2' => (4.4, &[Bow(2.2, 4.75, 1.6, 1.65, -8., 165.), Slope(1.0, 0.8, 3.6, 4.4), Bar(0.6, 0.35, 4.1)]),
        '3' => (4.4, &[Bow(2.1, 5.0, 1.5, 1.4, -90., 152.), Bow(2.15, 2.12, 1.65, 1.52, -152., 90.)]),
        '4' => (4.8, &[Stem(3.4, 0., 7.), Slope(0.75, 2.2, 2.9, 7.), Bar(1.9, 0.35, 4.6)]),
        '5' => (4.4, &[Bar(6.4, 0.8, 3.9), Stem(1.1, 3.3, 7.), Bow(2.1, 2.3, 1.7, 1.7, -152., 128.)]),
        '6' => (4.6, &[Bow(2.3, 2.2, 1.7, 1.6, 0., 360.), Stem(0.6, 2.2, 4.6), Bow(2.3, 4.6, 1.7, 1.8, 28., 180.)]),
        '7' => (4.2, &[Bar(6.4, 0.3, 4.1), Slope(1.5, 0., 3.5, 6.2)]),
        '8' => (4.6, &[Bow(2.3, 5.05, 1.48, 1.35, 0., 360.), Bow(2.3, 2.12, 1.7, 1.52, 0., 360.)]),
        '9' => (4.6, &[Bow(2.3, 4.8, 1.7, 1.6, 0., 360.), Stem(4.0, 2.4, 4.8), Bow(2.3, 2.4, 1.7, 1.8, -152., 0.)]),
        '?' => (4.1, &[Bow(2.0, 5.1, 1.45, 1.3, -80., 165.), Stem(2.1, 1.9, 4.0), Stem(2.1, 0., 1.2)]),
        '.' => (1.2, &[Stem(0.6, 0., 1.2)]),
        ',' => (1.2, &[Stem(0.6, -0.9, 1.2)]),
        '-' => (2.8, &[Bar(3.3, 0.2, 2.6)]),
        '/' => (3.0, &[Slope(0.4, -0.4, 2.6, 7.4)]),
        // An arrow: this way up.
        '^' => (4.4, &[Stem(2.2, 0., 5.2), Slope(0.6, 3.6, 2.1, 6.9), Slope(3.8, 3.6, 2.3, 6.9)]),
        _ => (2.2, &[]),
    }
}
const GAP: f32 = 0.95;

/// The middle of a stroke at `t` from 0 to 1, and half of its width there.
fn along(s: Stroke, t: f32) -> (f32, f32, f32, f32) {
    match s {
        Stem(x, a, z) => (x, a + (z - a) * t, H, 0.),
        Bar(y, a, z) => (a + (z - a) * t, y, 0., H),
        Slope(x0, y0, x1, y1) => {
            let (dx, dy) = (x1 - x0, y1 - y0);
            (x0 + dx * t, y0 + dy * t, H * 0.96 * (dx * dx + dy * dy).sqrt() / dy.abs(), 0.)
        }
        Bow(x, y, rx, ry, a, z) => {
            let (sin, cos) = ((a + (z - a) * t) * PI / 180.).sin_cos();
            // The way out of the ellipse, so that the brush stays equally wide.
            let (nx, ny) = (cos * ry, sin * rx);
            let n = (nx * nx + ny * ny).sqrt();
            (x + rx * cos, y + ry * sin, nx / n * H, ny / n * H)
        }
    }
}
fn long(s: Stroke) -> f32 {
    match s {
        Stem(_, a, z) | Bar(_, a, z) => (z - a).abs(),
        Slope(x0, y0, x1, y1) => ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt(),
        Bow(_, _, rx, ry, a, z) => (z - a).abs() * PI / 180. * (rx + ry) * 0.5,
    }
}
fn chance(i: i32) -> f32 {
    ((i as f32 * 127.1).sin() * 43758.547).fract().abs()
}

/// A line of text as little triangles with their colours, `size` a seventh of its height. It
/// begins at the origin and stands on y = 0. Also says how long it is. `flakes` is how much of it
/// has come off, from 0 to 1, and `across` how many pieces lie side by side in a stroke.
pub(super) fn strokes(text: &str, size: f32, tint: u32, flakes: f32, across: usize, seed: i32) -> (f32, Vec<[(V, u32); 3]>) {
    let piece: f32 = if across > 1 { 0.58 } else { 1.1 };
    let mut all = Vec::new();
    let mut from = 0.;
    for (i, c) in text.chars().enumerate() {
        let (width, strokes) = letter(c);
        // Written by hand: no letter stands quite as high as the last one.
        let (dy, lean) = ((chance(seed + i as i32 * 3) - 0.5) * 0.16, (chance(seed + i as i32 * 5) - 0.5) * 0.03);
        for (j, &s) in strokes.iter().enumerate() {
            let n = match s {
                Bow(..) => (long(s) / piece.min(0.6)).ceil().max(3.) as usize,
                _ => (long(s) / piece).ceil().max(1.) as usize,
            };
            let place = |a: usize, k: usize| {
                let (x, y, hx, hy) = along(s, a as f32 / n as f32);
                let side = k as f32 / across as f32 * 2. - 1.;
                let at = |m: i32| chance(seed + (i * 977 + j * 131 + a * 7 + k) as i32 * 3 + m) - 0.5;
                // Points inside a stroke wander, so that a flake has no straight edge.
                let inside = if k > 0 && k < across { 0.30 } else { 0.035 };
                let (x, y) = (from + x + hx * side + at(0) * inside, y + hy * side + at(1) * inside + dy);
                (x + y * lean, y)
            };
            let dot = |(x, y): (f32, f32)| {
                let fade = ironwork::cloud(x * 0.9, y * 0.35, seed) * 0.5 + ironwork::cloud(x * 3.1, y * 0.8, seed + 1) * 0.3;
                (V(x * size, y * size, 0.), ironwork::blend(tint, 0x2a2622, fade * (0.35 + 0.5 * flakes)))
            };
            for a in 0..n {
                for k in 0..across {
                    let [p, q, r, s] = [(a, k), (a, k + 1), (a + 1, k + 1), (a + 1, k)].map(|(a, k)| place(a, k));
                    // Every quad falls into two triangles, and either may be gone.
                    for (h, mut three) in [[p, q, r], [p, r, s]].into_iter().enumerate() {
                        let (x, y) = ((three[0].0 + three[1].0 + three[2].0) / 3., (three[0].1 + three[1].1 + three[2].1) / 3.);
                        let age = ironwork::cloud(x * 0.55, y * 0.45, seed + 2) * 0.55 + ironwork::cloud(x * 1.9, y * 1.9, seed + 3) * 0.3
                            + chance(seed + (i * 311 + j * 53 + a * 11 + k * 5 + h) as i32) * 0.25;
                        if across == 1 || age < 1.12 - flakes * 0.75 {
                            // Counterclockwise for whoever stands in front of it.
                            let turn = (three[1].0 - three[0].0) * (three[2].1 - three[0].1) - (three[1].1 - three[0].1) * (three[2].0 - three[0].0);
                            if turn < 0. {
                                three.swap(1, 2);
                            }
                            all.push(three.map(dot));
                        }
                    }
                }
            }
        }
        from += width + GAP;
    }
    ((from - GAP) * size, all)
}

/// Paint `text`, its upper edge at `top` and its middle there too, seven times `size` high.
pub(super) fn write(t: &mut Bench, top: V, text: &str, size: f32, tint: u32, flakes: f32) {
    let seed = text.bytes().map(|b| b as i32).sum::<i32>() + (top.1 * 10.) as i32;
    // Big letters are worth a hundred small pieces each, a number on a door is not.
    let (wide, all) = strokes(text, size, tint, flakes, if size > 0.04 { 3 } else if size > 0.02 { 2 } else { 1 }, seed);
    let left = top - X * (wide * 0.5) - Y * (7. * size);
    let was = std::mem::replace(&mut t.b.fine, true);
    let (a, z) = (left - Y * (0.1 * size), left + V(wide, 7.1 * size, 0.));
    let (p, q) = (t.at(a.0, a.1, a.2), t.at(z.0, z.1, z.2));
    let out = t.way(0., 0., 1.);
    let around = out.abs() * 0.01;
    let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2)) - around;
    let high = V(p.0.max(q.0), p.1.max(q.1), p.2.max(q.2)) + around;
    let mid = (low + high) * 0.5;
    let shade = shelter(mid);
    let shape = Shape::Flat { p, u: t.way(z.0 - a.0, 0., 0.), v: t.way(0., z.1 - a.1, 0.), n: out, step: bake::spacing(shade) };
    // The bench only knows places, so turn them before the wall borrows the brush.
    let all: Vec<_> = all.into_iter().map(|three| three.map(|(p, c)| (t.at(left.0 + p.0, left.1 + p.1, left.2), c))).collect();
    let cell = t.b.cell(mid, low, high);
    cell.batch.tex(PLATE, shade, 0.);
    let first = cell.batch.count();
    for three in all {
        for i in [0, 1, 2, 2] {
            cell.batch.color(three[i].1, 1.);
            emit(&mut cell.batch, three[i].0, out);
        }
    }
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
    t.b.fine = was;
}

/// A display with its letters around the middle of their upper edge `top`, seven dots high.
pub(super) fn display(t: &mut Bench, top: V, text: &str, size: f32, color: u32) {
    let columns = text.len() * 6 - 1;
    let (wide, tall, rim) = ((columns + 4) as f32 * size, 11. * size, 0.006 + size * 0.7);
    let mid = V(top.0, top.1 - 3.5 * size, 0.);
    let front = top.2 - 0.003;
    t.board(mid + Z * (front - 0.028), V(wide + 2. * rim, tall + 2. * rim, 0.048), 0.004, metal(0x24282b, 1.05));
    t.board(mid + Z * (front - 0.002), V(wide, tall, 0.004), 0.001, plain(0x08090a, 0.28));
    // The dots that are off, and a lid that keeps the sun away from all of them.
    let was = std::mem::replace(&mut t.b.fine, true);
    t.board(V(mid.0, mid.1 + tall * 0.5 + rim, front + 0.012), V(wide + 2. * rim, 0.006, 0.055), 0.002, metal(0x2a2e31, 1.));
    let corner = top + V(-0.5 * columns as f32 * size, 0., 0.);
    let place = |i: i32, k: i32| corner + V((i as f32 + 0.5) * size, -(k as f32 + 0.5) * size, 0.);
    let bytes = text.as_bytes();
    let lit = |i: i32, k: i32| i >= 0 && i < columns as i32 && (0..7).contains(&k) && i % 6 < 5 && glyph(bytes[(i / 6) as usize])[(i % 6) as usize] & (1 << k) != 0;
    let seed = bytes.iter().map(|&b| b as i32).sum::<i32>();
    let dead = |i: i32, k: i32| chance(seed + i * 7 + k * 91) < 0.012;
    let out = t.way(0., 0., 1.);
    let ends = [t.at(corner.0 - 2. * size, top.1 - 9. * size, top.2), t.at(-corner.0 + 2. * top.0 + 2. * size, top.1 + 2. * size, top.2)];
    let low = V(ends[0].0.min(ends[1].0), ends[0].1, ends[0].2.min(ends[1].2)) - out.abs() * 0.01;
    let high = V(ends[0].0.max(ends[1].0), ends[1].1, ends[0].2.max(ends[1].2)) + out.abs() * 0.01;
    let centre = (low + high) * 0.5;
    let shade = shelter(centre + out * 0.2);
    let (right, up) = (t.way(1., 0., 0.), t.way(0., 1., 0.));
    let quads = |batch: &mut Batch, p: V, r: f32| {
        // Six corners, as two halves.
        let (h, w) = (up * (r * 0.866), right * (r * 0.5));
        for (a, z) in [(-1., 0.), (0., 1.)] {
            let half = |k: f32| if k == 0. { right * r } else { w };
            for q in [p + h * a - half(a), p + h * a + half(a), p + h * z + half(z), p + h * z - half(z)] {
                emit(batch, q, out);
            }
        }
    };
    let grey: Vec<V> = (-2..columns as i32 + 2).flat_map(|i| (-2..9).map(move |k| (i, k))).filter(|&(i, k)| !lit(i, k) || dead(i, k)).map(|(i, k)| place(i, k)).map(|q| t.at(q.0, q.1, q.2 - 0.0015)).collect();
    let bright: Vec<V> = (0..columns as i32).flat_map(|i| (0..7).map(move |k| (i, k))).filter(|&(i, k)| lit(i, k) && !dead(i, k)).map(|(i, k)| place(i, k)).map(|q| t.at(q.0, q.1, q.2)).collect();
    if size > 0.014 {
        let cell = t.b.cell(centre, low, high);
        cell.batch.tex(PLATE, shade, 0.);
        let first = cell.batch.count();
        cell.batch.color(0x24272a, 0.6);
        for p in grey {
            quads(&mut cell.batch, p, size * 0.36);
        }
        let shape = Shape::Flat { p: ends[0], u: ends[1] - ends[0] - Y * (ends[1].1 - ends[0].1), v: Y * (ends[1].1 - ends[0].1), n: out, step: bake::spacing(shade) };
        cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
    }
    t.b.fine = was;
    // Half of the area glows, so it has to glow twice as strongly.
    let cell = t.b.cell(centre, low, high);
    cell.batch.tex(GLOW, shade, 0.);
    cell.batch.color(color, 1.75);
    for p in bright {
        quads(&mut cell.batch, p, size * 0.46);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_on_a_wall_has_strokes_for_all_of_its_letters() {
        for c in ('A'..='Z').chain('0'..='9').chain("?.,-/^".chars()) {
            let (wide, strokes) = letter(c);
            assert!(!strokes.is_empty(), "{c} is missing");
            for &s in strokes {
                for k in 0..=8 {
                    let (x, y, hx, hy) = along(s, k as f32 / 8.);
                    for side in [-1., 1.] {
                        let (x, y) = (x + hx * side, y + hy * side);
                        assert!((-0.35..wide + 0.35).contains(&x) && (-1.2..7.6).contains(&y), "{c} leaves its place at {x} {y}");
                    }
                }
            }
        }
    }
}

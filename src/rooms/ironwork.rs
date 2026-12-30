//! A fitter's tools: bent pipes, flanges, bolts, valves, gauges, motors, gratings and castings.
//!
//! The carpenter (carpenter.rs) works with boards. Machines are made of other things, and what
//! makes them look real is always the same: a casting is in two halves with a flange between them
//! and thirty bolts through it, a pipe is bent and not folded, everything that turns has a guard,
//! everything that can be opened has a wheel, and everything stands on feet.
//!
//! Two rules keep this cheap. Small parts that sit close together are drawn in one go and share
//! one line of light ([`Builder::round`]). And whatever nobody can see from across the hall is
//! built with `fine`, so that it is only drawn from nearby.
#![allow(dead_code)]
use super::*;
use bake::{Patch, Shape, Solid};
use carpenter::{plain, Bench};
use fittings::{shelter, skin::*, takes_light, Builder, Paint};
use mesh::{cross, emit, tube};
use std::f32::consts::TAU;

/// Colour and dullness of one part. The material belongs to the whole group.
pub type Tone = (u32, f32);

/// The colours of the undercity. Paint that was put on over rust, again and again.
pub const IRON: u32 = 0x4a453d;
pub const RUST: u32 = 0x5a3722;
pub const SOOT: u32 = 0x24221f;
pub const BARE: u32 = 0x77736a;
pub const GREEN: u32 = 0x3d4a3e;
pub const YELLOW: u32 = 0x8f7019;
pub const OXIDE: u32 = 0x6e1f16;
pub const BRASS: u32 = 0x7a6231;

/// Where something stands and how it is turned, for parts that are drawn in one go.
/// `u` is to the right along its front, `h` up, `v` out of the front, like on the [`Bench`].
#[derive(Clone, Copy)]
pub struct Stand {
    o: V,
    u: V,
    v: V,
}
impl Stand {
    /// `turn` in degrees: 0 looks south, 90 east, 180 north.
    pub fn new(foot: V, turn: f32) -> Self {
        let (s, c) = turn.to_radians().sin_cos();
        Self { o: foot, u: V(c, 0., -s), v: V(s, 0., c) }
    }
    pub fn at(&self, u: f32, h: f32, v: f32) -> V {
        self.o + self.way(u, h, v)
    }
    pub fn way(&self, u: f32, h: f32, v: f32) -> V {
        self.u * u + Y * h + self.v * v
    }
}

/// The corners of a box around two points, `fat` metres wider on every side.
pub fn around(a: V, z: V, fat: f32) -> (V, V) {
    let f = V(fat, fat, fat);
    (V(a.0.min(z.0), a.1.min(z.1), a.2.min(z.2)) - f, V(a.0.max(z.0), a.1.max(z.1), a.2.max(z.2)) + f)
}

/// Small parts between two corners, in one material and lit as one.
pub fn cluster(b: &mut Builder, low: V, high: V, skin: f32, draw: impl FnOnce(&mut Batch)) {
    b.round((low + high) * 0.5, (high - low).abs(), skin, draw);
}
/// The same, but only drawn from nearby.
pub fn trifles(b: &mut Builder, low: V, high: V, skin: f32, draw: impl FnOnce(&mut Batch)) {
    let was = std::mem::replace(&mut b.fine, true);
    cluster(b, low, high, skin, draw);
    b.fine = was;
}

/// A box in any position: its middle and half of each of its three edges.
pub fn block(batch: &mut Batch, mid: V, half: [V; 3], c: Tone) {
    batch.color(c.0, c.1);
    for k in 0..3 {
        let (n, u, v) = (half[k], half[(k + 1) % 3], half[(k + 2) % 3]);
        let way = n.unit();
        for s in [-1., 1.] {
            batch.normal(way.0 * s, way.1 * s, way.2 * s);
            batch.quad(mid + n * s - u - v, u * 2., v * 2.);
        }
    }
}
/// An upright box from its two corners.
pub fn crate_of(batch: &mut Batch, low: V, high: V, c: Tone) {
    let h = (high - low) * 0.5;
    block(batch, (low + high) * 0.5, [X * h.0, Y * h.1, Z * h.2], c);
}
/// A straight bar from `a` to `b`, `w` wide in the direction of `side` and `h` thick.
pub fn bar(batch: &mut Batch, a: V, b: V, side: V, (w, h): (f32, f32), c: Tone) {
    let d = b - a;
    let way = d.unit();
    let side = (side - way * side.dot(way)).unit();
    block(batch, (a + b) * 0.5, [side * (w * 0.5), cross(way, side) * (h * 0.5), d * 0.5], c);
}
/// A round rod or a drum with bevelled ends.
pub fn rod(batch: &mut Batch, a: V, b: V, r: f32, c: Tone, sides: usize) {
    let first = batch.count();
    tube(batch, a, b, r, r, c.0, sides);
    batch.gloss(first, c.1);
}
/// A cone with bevelled ends.
pub fn cone(batch: &mut Batch, a: V, b: V, (r, end): (f32, f32), c: Tone, sides: usize) {
    let first = batch.count();
    tube(batch, a, b, r, end, c.0, sides);
    batch.gloss(first, c.1);
}
/// Two directions at right angles to `n`.
fn across(n: V) -> (V, V) {
    let u = cross(n, if n.1.abs() < 0.9 { Y } else { X }).unit();
    (u, cross(n, u))
}
/// The head of a bolt or a nut on a surface at `p`, sticking out along `n`.
pub fn bolt(batch: &mut Batch, p: V, n: V, r: f32, c: Tone) {
    let (u, v) = across(n);
    let rim: [V; 6] = std::array::from_fn(|i| {
        let a = i as f32 * TAU / 6. + p.0 * 9. + p.2 * 7.;
        p + (u * a.cos() + v * a.sin()) * r
    });
    let up = n * (r * 1.1);
    batch.color(c.0, c.1);
    for i in 0..6 {
        let (a, z) = (rim[i], rim[(i + 1) % 6]);
        let out = ((a + z) * 0.5 - p).unit();
        batch.normal(out.0, out.1, out.2);
        batch.quad(a, z - a, up);
    }
    for k in [[0, 1, 2, 3], [3, 4, 5, 0]] {
        k.into_iter().for_each(|i| emit(batch, rim[i] + up, n));
    }
}
/// Bolts in a row from `a` to `b`, about `gap` apart.
pub fn bolts(batch: &mut Batch, a: V, b: V, gap: f32, n: V, r: f32, c: Tone) {
    let count = ((b - a).len() / gap).round().max(1.) as i32;
    for i in 0..=count {
        bolt(batch, a.mix(b, i as f32 / count as f32), n, r, c);
    }
}
/// Bolts in a circle around `p`.
pub fn bolt_circle(batch: &mut Batch, p: V, n: V, r: f32, count: usize, size: f32, c: Tone) {
    let (u, v) = across(n);
    for i in 0..count {
        let a = (i as f32 + 0.5) * TAU / count as f32;
        bolt(batch, p + (u * a.cos() + v * a.sin()) * r, n, size, c);
    }
}
/// A flat disc at `p` that looks towards `n`.
pub fn disc(batch: &mut Batch, p: V, n: V, r: f32, c: Tone, sides: usize) {
    let (u, v) = across(n);
    batch.color(c.0, c.1);
    let at = |i: usize| {
        let a = (i % sides) as f32 * TAU / sides as f32;
        p + (u * a.cos() + v * a.sin()) * r
    };
    for i in (0..sides).step_by(2) {
        [p, at(i), at(i + 1), at(i + 2)].into_iter().for_each(|q| emit(batch, q, n));
    }
}
/// A ring around `mid` in the plane of `x` and `y`: rims, handles, eyes.
pub fn ring(batch: &mut Batch, mid: V, (x, y): (V, V), r: f32, thick: f32, c: Tone, (count, sides): (usize, usize)) {
    let line: Vec<V> = (0..=count)
        .map(|i| {
            let a = (i % count) as f32 * TAU / count as f32;
            mid + x * (a.cos() * r) + y * (a.sin() * r)
        })
        .collect();
    tube_along(batch, &line, thick, c, sides, false);
}

/// The points of a line whose corners are bent with the radius `bend`.
pub fn curve(path: &[V], bend: f32) -> Vec<V> {
    const STEPS: usize = 6;
    let mut out = vec![path[0]];
    for w in path.windows(3) {
        let (a, p, z) = (w[0], w[1], w[2]);
        let (d, e) = ((p - a).unit(), (z - p).unit());
        if d.dot(e) > 0.9999 {
            out.push(p);
            continue;
        }
        // How far before the corner the bend begins.
        let turn = d.dot(e).clamp(-0.99, 1.).acos();
        let reach = (bend * (turn * 0.5).tan()).min((p - a).len() * 0.49).min((z - p).len() * 0.49);
        let (from, to) = (p - d * reach, p + e * reach);
        for i in 0..=STEPS {
            let t = i as f32 / STEPS as f32;
            out.push(from.mix(p, t).mix(p.mix(to, t), t));
        }
    }
    out.push(path[path.len() - 1]);
    out.dedup_by(|a, b| (*a - *b).len() < 1e-4);
    out
}
/// A round section drawn along a line of points. With `gores` every piece is flat along its
/// length, like an elbow that somebody has made from strips of sheet metal.
pub fn tube_along(batch: &mut Batch, line: &[V], r: f32, c: Tone, sides: usize, gores: bool) {
    if line.len() < 2 {
        return;
    }
    let ways: Vec<V> = line.windows(2).map(|w| (w[1] - w[0]).unit()).collect();
    let (mut u, _) = across(ways[0]);
    // One ring per point: its middle, and the two directions that span it.
    let rings: Vec<(V, V, V)> = line
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let (a, z) = (ways[i.saturating_sub(1)], ways[i.min(ways.len() - 1)]);
            let way = if (a + z).len() > 1e-3 { (a + z).unit() } else { z };
            u = (u - way * u.dot(way)).unit();
            (p, u, cross(way, u))
        })
        .collect();
    let round: Vec<(f32, f32)> = (0..=sides).map(|k| ((k % sides) as f32 * TAU / sides as f32).sin_cos()).collect();
    batch.color(c.0, c.1);
    for (i, w) in rings.windows(2).enumerate() {
        for k in 0..sides {
            for (q, k) in [(w[0], k), (w[0], k + 1), (w[1], k + 1), (w[1], k)] {
                let (s, t) = round[k];
                let out = q.1 * t + q.2 * s;
                let n = if gores { (out - ways[i] * out.dot(ways[i])).unit() } else { out };
                emit(batch, q.0 + out * r, n);
            }
        }
    }
    // Closed at both ends.
    for (q, way) in [(rings[0], ways[0] * -1.), (rings[rings.len() - 1], ways[ways.len() - 1])] {
        for k in (0..sides).step_by(2) {
            let at = |k: usize| {
                let (s, t) = round[k.min(sides)];
                q.0 + (q.1 * t + q.2 * s) * r
            };
            [q.0, at(k), at(k + 1), at(k + 2)].into_iter().for_each(|p| emit(batch, p, way));
        }
    }
}

/// A pipe through the room. Every straight leg gets the light of its own place.
pub fn pipe(b: &mut Builder, path: &[V], r: f32, bend: f32, paint: Paint) {
    legs(b, path, r, bend, paint, false);
}
/// A pipe in insulation with a coat of sheet metal: seams all along, elbows made of strips.
pub fn lagged(b: &mut Builder, path: &[V], r: f32, bend: f32, paint: Paint) {
    legs(b, path, r, bend, paint, true);
}
fn legs(b: &mut Builder, path: &[V], r: f32, bend: f32, paint: Paint, coat: bool) {
    let sides = if r < 0.02 { 7 } else if r < 0.05 { 10 } else if r < 0.12 { 16 } else { 24 };
    let line = curve(path, bend);
    // Cut in the middle of every bend, and long legs in pieces.
    let near = |p: V| (0..line.len()).min_by(|&i, &j| (line[i] - p).len().total_cmp(&(line[j] - p).len())).unwrap();
    let mut cuts = vec![0];
    cuts.extend(path[1..path.len() - 1].iter().map(|&p| near(p)));
    cuts.push(line.len() - 1);
    cuts.dedup();
    let c = (paint.1, paint.2);
    for w in cuts.windows(2) {
        let mut leg = line[w[0]..=w[1]].to_vec();
        // The longest straight piece of this leg is the only one that can be too long.
        if let Some(i) = (1..leg.len()).max_by(|&i, &j| (leg[i] - leg[i - 1]).len().total_cmp(&(leg[j] - leg[j - 1]).len())) {
            let (a, z) = (leg[i - 1], leg[i]);
            let more = ((z - a).len() / 4.).ceil() as i32;
            for k in (1..more).rev() {
                leg.insert(i, a.mix(z, k as f32 / more as f32));
            }
        }
        let mut from = 0;
        while from + 1 < leg.len() {
            let mut to = from + 1;
            while to + 1 < leg.len() && (leg[to + 1] - leg[from]).len() < 4.4 {
                to += 1;
            }
            let piece = &leg[from..=to];
            let (mut low, mut high) = (piece[0], piece[0]);
            for p in piece {
                low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
                high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
            }
            let fat = V(r, r, r);
            cluster(b, low - fat, high + fat, paint.0, |batch| {
                tube_along(batch, piece, r, c, sides, coat);
                if !coat {
                    return;
                }
                // Laps and screws of the coat.
                for s in piece.windows(2) {
                    let (long, way) = ((s[1] - s[0]).len(), (s[1] - s[0]).unit());
                    let n = (long / 0.95).floor() as i32;
                    let lap = |p: V| [p - way * 0.018, p + way * 0.018];
                    if n > 0 {
                        for i in 0..=n {
                            tube_along(batch, &lap(s[0].mix(s[1], (i as f32 + 0.5) / (n + 1) as f32)), r + 0.006, (paint.1, paint.2 * 1.15), sides, false);
                        }
                    }
                }
            });
            if r > 0.1 {
                // What is thick enough also throws a shadow.
                for s in piece.windows(2) {
                    let d = (s[1] - s[0]).abs();
                    let axis = d.0.max(d.1).max(d.2);
                    if axis > d.len() * 0.98 {
                        let h = V(r, r, r) * 0.68;
                        let e = d * 0.5;
                        let thick = V(if d.0 == axis { e.0 } else { h.0 }, if d.1 == axis { e.1 } else { h.1 }, if d.2 == axis { e.2 } else { h.2 });
                        let mid = (s[0] + s[1]) * 0.5;
                        b.solids_for_light.push(Solid::new(mid - thick, mid + thick, paint));
                    }
                }
            }
            from = to;
        }
    }
}
/// Two pipes bolted together at `p`: a pair of discs with a joint between them.
pub fn flange(batch: &mut Batch, p: V, along: V, r: f32, c: Tone) {
    let (wide, thick) = (r * 1.42 + 0.03, 0.014 + r * 0.09);
    for s in [-1., 1.] {
        rod(batch, p + along * (s * 0.004), p + along * (s * (thick + 0.004)), wide, c, 22);
        let count = ((r * 46.) as usize + 4).clamp(4, 16) & !1;
        bolt_circle(batch, p + along * (s * (thick + 0.003)), along * s, (wide + r) * 0.5 + 0.004, count, (0.008 + r * 0.045).min(0.026), (0x4b4740, 1.));
    }
}
/// A wheel to open and close something. `out` is its axle.
pub fn handwheel(batch: &mut Batch, p: V, out: V, r: f32, c: Tone) {
    let (u, v) = across(out);
    let rim = 0.008 + r * 0.055;
    ring(batch, p, (u, v), r, rim, c, (22, 7));
    for i in 0..5 {
        let a = i as f32 * TAU / 5. + r * 9.;
        let d = u * a.cos() + v * a.sin();
        // The spokes are dished: the hub sits a little lower than the rim.
        bar(batch, p - out * (r * 0.16) + d * (r * 0.1), p + d * (r * 0.97), cross(out, d), (rim * 1.5, rim * 0.8), c);
    }
    rod(batch, p - out * (r * 0.26), p - out * (r * 0.02), r * 0.17 + 0.006, c, 10);
    bolt(batch, p - out * (r * 0.02), out, r * 0.07 + 0.005, (0x5b574f, 0.9));
}
/// A gate valve in a pipe that runs along `along` through `p`. The wheel looks towards `out`.
pub fn valve(batch: &mut Batch, p: V, along: V, out: V, r: f32, c: Tone, wheel: u32) {
    let side = cross(along, out);
    let q = r.max(0.03);
    rod(batch, p - along * (q * 1.5), p + along * (q * 1.5), q * 1.12, c, 20);
    cone(batch, p - out * (q * 1.25), p + out * (q * 1.5), (q * 1.2, q * 1.02), c, 20);
    for s in [-1., 1.] {
        flange(batch, p + along * (s * q * 1.62), along, r, c);
    }
    // Bonnet, yoke and stem.
    rod(batch, p + out * (q * 1.42), p + out * (q * 1.72), q * 1.42, c, 20);
    bolt_circle(batch, p + out * (q * 1.72), out, q * 1.22, 8, q * 0.1 + 0.003, (0x4b4740, 1.));
    rod(batch, p + out * (q * 1.7), p + out * (q * 2.3), q * 0.5, c, 12);
    for s in [-1., 1.] {
        bar(batch, p + out * (q * 1.7) + side * (s * q * 0.8), p + out * (q * 3.5) + side * (s * q * 0.42), along, (q * 0.34, q * 0.16), c);
    }
    rod(batch, p + out * (q * 3.4), p + out * (q * 3.72), q * 0.56, c, 12);
    rod(batch, p + out * (q * 2.2), p + out * (q * 4.9), q * 0.13 + 0.003, (BARE, 0.6), 8);
    handwheel(batch, p + out * (q * 4.), out, q * 1.9 + 0.02, (wheel, 0.9));
}
/// A gauge that looks towards `out`: a case, a pale dial with marks and a needle. `turn` is how
/// far the needle stands, 0 to 1.
pub fn gauge(b: &mut Builder, p: V, out: V, r: f32, turn: f32) {
    let fat = V(r, r, r) * 1.2;
    let right = cross(Y, out).unit();
    let up = cross(out, right);
    let was = std::mem::replace(&mut b.fine, true);
    cluster(b, p - fat, p + fat, PLATE, |batch| {
        rod(batch, p - out * 0.045, p + out * 0.004, r, (0x35322c, 0.7), 22);
        ring(batch, p + out * 0.006, (right, up), r * 0.95, r * 0.07, (BRASS, 0.5), (24, 6));
    });
    cluster(b, p - fat, p + fat, PLASTER, |batch| {
        disc(batch, p + out * 0.0062, out, r * 0.92, (0x7a7258, 3.4), 24);
        let angle = |t: f32| (225. - 270. * t).to_radians();
        let way = |t: f32| right * angle(t).cos() + up * angle(t).sin();
        for i in 0..=10 {
            let (d, long) = (way(i as f32 / 10.), if i % 5 == 0 { 0.26 } else { 0.15 });
            bar(batch, p + out * 0.0072 + d * (r * (0.84 - long)), p + out * 0.0072 + d * (r * 0.84), cross(out, d), (r * 0.035, 0.0006), (if i > 7 { 0x8c1b10 } else { 0x1b1a18 }, 4.));
        }
        let d = way(turn);
        bar(batch, p + out * 0.0095 - d * (r * 0.2), p + out * 0.0095 + d * (r * 0.72), cross(out, d), (r * 0.05, 0.001), (0x15130f, 4.));
        rod(batch, p + out * 0.007, p + out * 0.012, r * 0.08, (0x15130f, 3.6), 8);
    });
    b.fine = was;
}

/// An axle, and what is turned around it. Angles are in degrees: 0 is `side`, 90 is `up`.
#[derive(Clone, Copy)]
pub struct Axle {
    pub p: V,
    pub dir: V,
    side: V,
    up: V,
}
impl Axle {
    pub fn new(p: V, dir: V) -> Self {
        let side = if dir.1.abs() > 0.9 { X } else { cross(Y, dir).unit() };
        Self { p, dir, side, up: cross(dir, side) }
    }
    pub fn out(&self, deg: f32) -> V {
        let (s, c) = deg.to_radians().sin_cos();
        self.side * c + self.up * s
    }
    pub fn at(&self, along: f32, r: f32, deg: f32) -> V {
        self.p + self.dir * along + self.out(deg) * r
    }
    /// The direction a turned surface looks at point `i` of its line, seen from the piece
    /// between `i` and `i + 1` (`end` false) or `i - 1` and `i`. Shallow corners are smooth.
    fn slope(line: &[(f32, f32)], i: usize, end: bool) -> (f32, f32) {
        let piece = |k: usize| {
            let (ds, dr) = (line[k + 1].0 - line[k].0, line[k + 1].1 - line[k].1);
            let l = (ds * ds + dr * dr).sqrt().max(1e-6);
            (ds / l, -dr / l)
        };
        let me = if end { piece(i - 1) } else { piece(i) };
        let other = if end && i + 1 < line.len() {
            piece(i)
        } else if !end && i > 0 {
            piece(i - 1)
        } else {
            me
        };
        if me.0 * other.0 + me.1 * other.1 < 0.8 {
            return me;
        }
        let sum = (me.0 + other.0, me.1 + other.1);
        let l = (sum.0 * sum.0 + sum.1 * sum.1).sqrt().max(1e-6);
        (sum.0 / l, sum.1 / l)
    }
    fn strip(&self, batch: &mut Batch, line: &[(f32, f32)], (i, j): (usize, usize), (from, to): (f32, f32), steps: usize) {
        for k in i..j {
            let (n0, n1) = (Self::slope(line, k, false), Self::slope(line, k + 1, true));
            for t in 0..steps {
                let deg = |t: usize| from + (to - from) * t as f32 / steps as f32;
                for (q, n, d) in [(line[k], n0, deg(t)), (line[k], n0, deg(t + 1)), (line[k + 1], n1, deg(t + 1)), (line[k + 1], n1, deg(t))] {
                    emit(batch, self.at(q.0, q.1, d), self.out(d) * n.0 + self.dir * n.1);
                }
            }
        }
    }
    /// Something small from the lathe: a line of (metres along the axle, radius). Run the line
    /// backwards for the inside of a hollow thing.
    pub fn lathe(&self, batch: &mut Batch, line: &[(f32, f32)], (from, to): (f32, f32), sides: usize, c: Tone) {
        batch.color(c.0, c.1);
        let steps = ((to - from).abs() / 360. * sides as f32).round().max(1.) as usize;
        self.strip(batch, line, (0, line.len() - 1), (from, to), steps);
    }
    /// The same for castings and tanks as large as a person. They are lit in strips, so that
    /// their belly is dark while the lamps shine on their back.
    pub fn shell(&self, b: &mut Builder, line: &[(f32, f32)], (from, to): (f32, f32), sides: usize, paint: Paint) {
        // A wide face across the axle is lit by itself.
        let face = |k: usize| {
            let (ds, dr) = ((line[k + 1].0 - line[k].0).abs(), (line[k + 1].1 - line[k].1).abs());
            dr > 0.25 && dr > ds * 1.5
        };
        let mut i = 0;
        while i + 1 < line.len() {
            let flat = face(i);
            let mut j = i + 1;
            while !flat && j + 1 < line.len() && !face(j) && (line[j + 1].0 - line[i].0).abs() < 3.2 {
                j += 1;
            }
            let (s0, s1) = (line[i].0, line[j].0);
            let wide = line[i..=j].iter().map(|q| q.1).fold(0., f32::max);
            let thin = line[i..=j].iter().map(|q| q.1).fold(1e9, f32::min);
            let parts = if flat { 1 } else { ((to - from).abs() / 46.).ceil() as usize };
            for k in 0..parts {
                let turn = (to - from) / parts as f32;
                let (a, z) = (from + turn * k as f32, from + turn * (k + 1) as f32);
                let mid = (a + z) * 0.5;
                let (p, u, v, n) = if flat {
                    let n = self.dir * if line[j].1 < line[i].1 { 1. } else { -1. };
                    let c = self.p + self.dir * ((s0 + s1) * 0.5);
                    // Half a disc needs only half the square around it.
                    let low = if from >= 0. && to <= 180. { 0. } else { wide };
                    (c - self.side * wide - self.up * low, self.side * (2. * wide), self.up * (wide + low), n)
                } else {
                    let half = (turn.abs() * 0.5).to_radians();
                    let (n, r) = if s1 > s0 { (self.out(mid), wide) } else { (self.out(mid) * -1., thin * half.cos()) };
                    let t = self.out(mid + 90.);
                    (self.at(s0, r, mid) - t * (r * half.tan()), self.dir * (s1 - s0), t * (2. * r * half.tan()), n)
                };
                let middle = p + (u + v) * 0.5;
                let shade = shelter(middle + n * 0.1);
                let reach = V(wide, wide, wide) + self.dir.abs() * ((s1 - s0).abs() * 0.5);
                let centre = self.p + self.dir * ((s0 + s1) * 0.5);
                let cell = b.cell(centre, centre - reach, centre + reach);
                let first = cell.batch.count();
                cell.batch.tex(paint.0, shade, 0.);
                cell.batch.color(paint.1, paint.2);
                let steps = ((z - a).abs() / 360. * sides as f32).round().max(1.) as usize;
                self.strip(&mut cell.batch, line, (i, j), (a, z), steps);
                if takes_light(paint.0) {
                    let shape = Shape::Flat { p, u, v, n, step: bake::spacing(shade) };
                    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
                }
            }
            i = j;
        }
    }
    /// Let something round throw a shadow: a few boxes that fit inside it. `half` keeps only
    /// what is above the axle.
    pub fn shadow(&self, b: &mut Builder, (s0, s1): (f32, f32), r: f32, half: bool, paint: Paint) {
        for (w, h) in [(0.92, 0.3), (0.66, 0.66), (0.3, 0.92)] {
            let c = self.p + self.dir * ((s0 + s1) * 0.5);
            let reach = self.dir.abs() * ((s1 - s0).abs() * 0.5) + self.side.abs() * (w * r) + self.up.abs() * (h * r);
            let low = if half { V(c.0 - reach.0, c.1, c.2 - reach.2) } else { c - reach };
            b.solids_for_light.push(Solid::new(low, c + reach, paint));
        }
    }
}

/// A walkway of bars, seen from above: `area` is [x0, x1, z0, z1], `y` its top. The bars that
/// carry run along z, or along x with `turned`.
pub fn grating(b: &mut Builder, area: [f32; 4], y: f32, turned: bool, tint: u32) {
    let [x0, x1, z0, z1] = area;
    let was = std::mem::replace(&mut b.fine, true);
    let (nx, nz) = (((x1 - x0) / 2.).ceil() as i32, ((z1 - z0) / 2.).ceil() as i32);
    for i in 0..nx {
        for j in 0..nz {
            let cut = |a: f32, z: f32, k: i32, n: i32| a + (z - a) * k as f32 / n as f32;
            let low = V(cut(x0, x1, i, nx), y - 0.035, cut(z0, z1, j, nz));
            let high = V(cut(x0, x1, i + 1, nx), y, cut(z0, z1, j + 1, nz));
            cluster(b, low, high, PLATE, |batch| {
                let size = high - low;
                let (long, wide) = if turned { (X, Z) } else { (Z, X) };
                let (l, w) = (size.dot(long), size.dot(wide));
                batch.color(tint, 0.9);
                let n = (w / 0.041).round() as i32;
                for k in 0..n {
                    let p = low + wide * (w * (k as f32 + 0.5) / n as f32);
                    for s in [-1., 1.] {
                        batch.normal(wide.0 * s, 0., wide.2 * s);
                        batch.quad(p + wide * (s * 0.003), long * l, Y * 0.035);
                    }
                    batch.normal(0., 1., 0.);
                    batch.quad(p - wide * 0.003 + Y * 0.035, wide * 0.006, long * l);
                }
                let m = (l / 0.11).round() as i32;
                for k in 0..m {
                    let p = low + long * (l * (k as f32 + 0.5) / m as f32);
                    batch.quad(p - long * 0.004 + Y * 0.031, long * 0.008, wide * w);
                }
            });
        }
    }
    // A frame of flat steel around it, all in one.
    let low = V(x0, y - 0.045, z0);
    cluster(b, low, V(x1, y + 0.002, z1), PLATE, |batch| {
        let c = (tint, 0.9);
        for z in [z0 + 0.005, z1 - 0.005] {
            crate_of(batch, V(x0, y - 0.045, z - 0.005), V(x1, y + 0.002, z + 0.005), c);
        }
        for x in [x0 + 0.005, x1 - 0.005] {
            crate_of(batch, V(x - 0.005, y - 0.045, z0), V(x + 0.005, y + 0.002, z1), c);
        }
    });
    b.fine = was;
}
/// A handrail of pipe along a line on the floor: posts, two rails and a board at the foot.
pub fn railing(b: &mut Builder, line: &[V], tall: f32, paint: Paint) {
    let c = (paint.1, paint.2);
    for w in line.windows(2) {
        let (a, z) = (w[0], w[1]);
        let (d, way) = (z - a, (z - a).unit());
        let n = (d.len() / 1.3).ceil().max(1.) as i32;
        let side = cross(Y, way);
        cluster(b, a.mix(z, 0.) - V(0.03, 0., 0.03), z + V(0.03, tall, 0.03), paint.0, |batch| {
            for i in 0..=n {
                let p = a.mix(z, i as f32 / n as f32);
                rod(batch, p, p + Y * tall, 0.019, c, 8);
                block(batch, p + Y * 0.006, [way * 0.05, Y * 0.006, side * 0.05], c);
            }
            for h in [tall, tall * 0.55] {
                rod(batch, a + Y * h - way * 0.02, z + Y * h + way * 0.02, 0.021, c, 10);
            }
            bar(batch, a + Y * 0.07 + side * 0.022, z + Y * 0.07 + side * 0.022, Y, (0.12, 0.005), c);
        });
    }
}
/// An iron ladder: `foot` is the middle of its lower end, `out` the side it is climbed from.
pub fn ladder(b: &mut Builder, foot: V, top: f32, out: V, tint: u32) {
    let side = cross(Y, out);
    let high = V(foot.0, top, foot.2);
    let c = (tint, 1.);
    cluster(b, foot - side.abs() * 0.24 - out.abs() * 0.1, high + side.abs() * 0.24 + out.abs() * 0.1, PLATE, |batch| {
        for s in [-1., 1.] {
            bar(batch, foot + side * (s * 0.21), high + side * (s * 0.21), out, (0.06, 0.012), c);
            // Held off the wall by brackets.
            let n = ((top - foot.1) / 1.4).ceil() as i32;
            for i in 0..=n {
                let p = foot + side * (s * 0.21) + Y * ((top - foot.1 - 0.2) * i as f32 / n as f32 + 0.1);
                bar(batch, p - out * 0.14, p, Y, (0.05, 0.01), c);
            }
        }
        let n = ((top - foot.1) / 0.28) as i32;
        for i in 0..n {
            let p = foot + Y * (0.2 + 0.28 * i as f32);
            rod(batch, p - side * 0.22, p + side * 0.22, 0.012, (BARE, 0.8), 7);
        }
    });
}
/// A steel profile like a lying or standing H from `a` to `b`. `up` points to one of its two
/// flanges, `size` is (width of the flanges, height).
pub fn profile(b: &mut Builder, a: V, z: V, up: V, (w, h): (f32, f32), paint: Paint) {
    let c = (paint.1, paint.2);
    let side = cross((z - a).unit(), up);
    let fat = side.abs() * (w * 0.5) + up.abs() * (h * 0.5);
    let (low, high) = (V(a.0.min(z.0), a.1.min(z.1), a.2.min(z.2)), V(a.0.max(z.0), a.1.max(z.1), a.2.max(z.2)));
    cluster(b, low - fat, high + fat, paint.0, |batch| {
        for s in [-1., 1.] {
            let d = up * (s * (h * 0.5 - 0.008));
            bar(batch, a + d, z + d, side, (w, 0.016), c);
        }
        bar(batch, a, z, side, (0.012, h - 0.03), c);
    });
    b.solids_for_light.push(Solid::new(low - fat * 0.8, high + fat * 0.8, paint));
}
/// A chain of real links from `a` to `b`, each `long` metres.
pub fn chain(b: &mut Builder, a: V, z: V, long: f32, tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    let (d, way) = ((z - a).len(), (z - a).unit());
    let (u, v) = across(way);
    let (thick, pitch) = (long * 0.11, long * 0.74);
    let n = (d / pitch).round().max(1.) as i32;
    let fat = V(long, long, long) * 0.4;
    let (low, high) = (V(a.0.min(z.0), a.1.min(z.1), a.2.min(z.2)), V(a.0.max(z.0), a.1.max(z.1), a.2.max(z.2)));
    cluster(b, low - fat, high + fat, PLATE, |batch| {
        for i in 0..n {
            let mid = a + way * (d * (i as f32 + 0.5) / n as f32);
            let side = if i % 2 == 0 { u } else { v };
            let (l, w) = (long * 0.5 - thick, long * 0.3);
            let line: Vec<V> = [(l, 0.3), (l * 0.55, 1.), (-l * 0.55, 1.), (-l, 0.3), (-l, -0.3), (-l * 0.55, -1.), (l * 0.55, -1.), (l, -0.3), (l, 0.3)]
                .iter()
                .map(|&(s, t)| mid + way * s + side * (t * w))
                .collect();
            tube_along(batch, &line, thick, (tint, 0.8), 5, false);
        }
    });
    b.fine = was;
}
/// Cables or hoses that hang between two points, side by side.
pub fn cables(b: &mut Builder, a: V, z: V, sag: f32, count: i32, r: f32, tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    let side = cross(Y, z - a);
    let side = if side.len() > 0.01 { side.unit() } else { X };
    let (low, high) = (V(a.0.min(z.0), a.1.min(z.1), a.2.min(z.2)), V(a.0.max(z.0), a.1.max(z.1), a.2.max(z.2)));
    let fat = V(0.05, 0.05, 0.05);
    // A cable that hardly hangs needs few pieces to look round.
    let parts = (4. + sag * 45.).min(14.) as i32;
    cluster(b, low - fat - Y * sag, high + fat, PLASTER, |batch| {
        for k in 0..count {
            let q = side * ((k as f32 - (count - 1) as f32 * 0.5) * r * 2.3);
            let deep = sag * (0.8 + 0.4 * chance((a.0 * 91. + a.2 * 17.) as i32 as u32 + k as u32));
            let line: Vec<V> = (0..=parts)
                .map(|i| {
                    let t = i as f32 / parts as f32;
                    a.mix(z, t) + q - Y * (deep * 4. * t * (1. - t))
                })
                .collect();
            tube_along(batch, &line, r, (tint, 3.7), 6, false);
        }
    });
    b.fine = was;
}

/// An electric motor with ribs along its body. It lies along the front of `s`, from `u0` to
/// `u1`, its shaft at the height `h`, and its fan at the end `u1`.
pub fn motor(b: &mut Builder, s: Stand, (u0, u1): (f32, f32), h: f32, r: f32, tint: u32) {
    let (a, z) = (s.at(u0, h, 0.), s.at(u1, h, 0.));
    let way = (z - a).unit();
    let long = (z - a).len();
    let (low, high) = (V(a.0.min(z.0), a.1 - r * 1.3, a.2.min(z.2)), V(a.0.max(z.0), a.1 + r * 1.7, a.2.max(z.2)));
    let fat = V(r, 0., r) * 1.1 - way.abs() * (r * 1.1);
    let c = (tint, 0.95);
    let ax = Axle::new(a, way);
    cluster(b, low - fat, high + fat, PLATE, |batch| {
        ax.lathe(batch, &[(0., 0.), (0., r * 0.35), (0.02, r * 0.4), (0.03, r * 0.86), (0.06, r * 0.93), (0.1, r * 0.93), (0.1, r * 0.88), (long * 0.8, r * 0.88), (long * 0.8, r * 1.05), (long * 0.97, r * 1.03), (long, r * 0.9), (long, 0.)], (0., 360.), 26, c);
        // Ribs along the body, none where the feet and the box are.
        for i in 0..34 {
            let deg = i as f32 * 360. / 34.;
            let out = ax.out(deg);
            if out.1 > 0.93 || out.1 < -0.8 {
                continue;
            }
            bar(batch, ax.at(0.11, r * 0.93, deg), ax.at(long * 0.79, r * 0.93, deg), cross(way, out), (0.007, r * 0.14), c);
        }
        // Slots of the fan.
        for i in 0..4 {
            ring(batch, z + way * 0.002, (ax.side, ax.up), r * (0.22 + 0.17 * i as f32), 0.006, (SOOT, 1.2), (20, 4));
        }
        // Feet, terminal box, an eye to lift it by.
        for t in [0.2, 0.68] {
            for q in [-1., 1.] {
                let p = a + way * (long * t) + s.v * (q * r * 0.8);
                block(batch, V(p.0, a.1 - r * 0.98, p.2), [way * (long * 0.08), Y * (r * 0.16), s.v * (r * 0.26)], c);
                bolt(batch, V(p.0, a.1 - r * 0.82, p.2) + s.v * (q * r * 0.12), Y, 0.014, (BARE, 0.8));
            }
        }
        block(batch, a + way * (long * 0.4) + Y * (r * 1.18), [way * (long * 0.16), Y * (r * 0.3), s.v * (r * 0.42)], (tint, 1.05));
        ring(batch, a + way * (long * 0.66) + Y * (r * 1.12), (way, Y), r * 0.13, r * 0.035, (BARE, 0.8), (12, 6));
    });
    ax.shadow(b, (0.03, long - 0.03), r * 0.95, false, Paint(PLATE, tint, 1.));
    // The type plate everybody has stopped reading.
    let p = s.at((u0 + u1) * 0.5 - long * 0.08, h + r * 0.55, 0.) + s.v * (r * 0.86);
    trifles(b, p - V(0.06, 0.05, 0.06), p + V(0.06, 0.05, 0.06), PLATE, |batch| {
        block(batch, p, [way * 0.055, (Y * 0.8 - s.v * 0.5) * 0.035, (s.v * 0.8 + Y * 0.5) * 0.004], (0x8d8a80, 0.6));
    });
}

/// A pump with its motor on one bed, `long` metres in all. The pipe of the pressure side goes up
/// at `u` = the returned place, the suction side comes from the front.
pub fn pump(b: &mut Builder, foot: V, turn: f32, long: f32, tint: u32) -> V {
    let s = Stand::new(foot, turn);
    let u = long * 0.5;
    {
        let mut k = Bench::new(b, foot, turn);
        k.board(V(0., 0.09, 0.), V(long, 0.18, 0.62), 0.012, Paint(CONCRETE, 0x4f4c46, 1.));
    }
    let r = 0.2;
    let shaft = 0.62;
    let bed = (IRON, 1.);
    let reach = s.way(u, 0., 0.).abs() + s.way(0., 0., 0.3).abs();
    cluster(b, foot - reach + Y * 0.18, foot + reach + Y * 0.45, PLATE, |batch| {
        for q in [-1., 1.] {
            bar(batch, s.at(-u + 0.06, 0.25, q * 0.22), s.at(u - 0.06, 0.25, q * 0.22), Y, (0.14, 0.05), bed);
            for i in 0..4 {
                let p = s.at(-u + 0.14 + (long - 0.28) * i as f32 / 3., 0.18, q * 0.29);
                bolt(batch, p, Y, 0.016, (BARE, 0.9));
            }
        }
        for i in 0..5 {
            let x = -u + 0.1 + (long - 0.2) * i as f32 / 4.;
            bar(batch, s.at(x, 0.3, -0.22), s.at(x, 0.3, 0.22), Y, (0.05, 0.06), bed);
        }
    });
    motor(b, s, (0.08, u - 0.06), shaft, r, 0x39443f);
    // The snail: a drum with a flange on both sides, and a throat that leaves it upwards.
    let c = s.at(-u + 0.42, shaft, 0.);
    let ax = Axle::new(c, s.u);
    let coat = (tint, 0.95);
    let fat = V(0.36, 0.4, 0.36);
    cluster(b, c - fat, c + fat, PLATE, |batch| {
        ax.lathe(batch, &[(-0.13, 0.), (-0.13, 0.27), (-0.12, 0.29), (-0.11, 0.33), (-0.05, 0.35), (0.05, 0.35), (0.11, 0.33), (0.12, 0.29), (0.13, 0.27), (0.15, 0.14), (0.3, 0.12), (0.34, 0.13), (0.34, 0.)], (0., 360.), 30, coat);
        for q in [-1., 1.] {
            bolt_circle(batch, c + s.u * (q * 0.115), s.u * q, 0.305, 14, 0.015, (0x57524a, 0.9));
        }
        // Foot of the pump and the bearing block.
        for q in [-1., 1.] {
            block(batch, c - Y * 0.27 + s.v * (q * 0.2), [s.u * 0.1, Y * 0.09, s.v * 0.05], coat);
        }
        // Guard over the coupling, in the yellow of all things that take fingers.
        ax.lathe(batch, &[(0.34, 0.1), (0.34, 0.15), (0.5, 0.15), (0.5, 0.1)], (-30., 210.), 24, (YELLOW, 1.1));
        rod(batch, c + s.u * 0.3, c + s.u * 0.56, 0.028, (BARE, 0.5), 10);
    });
    ax.shadow(b, (-0.12, 0.12), 0.32, false, Paint(PLATE, tint, 1.));
    let up = s.at(-u + 0.42, shaft, -0.24);
    cluster(b, up - V(0.12, 0., 0.12), up + V(0.12, 0.5, 0.12), PLATE, |batch| {
        cone(batch, up - Y * 0.05, up + Y * 0.42, (0.1, 0.085), coat, 18);
        flange(batch, up + Y * 0.44, Y, 0.085, coat);
    });
    // Suction side, towards the front.
    let front = s.at(-u + 0.18, shaft, 0.);
    cluster(b, front - V(0.2, 0.2, 0.2), front + V(0.2, 0.2, 0.2), PLATE, |batch| {
        cone(batch, c - s.u * 0.12, c - s.u * 0.28, (0.15, 0.1), coat, 18);
        flange(batch, c - s.u * 0.3, s.u, 0.095, coat);
    });
    gauge(b, up + Y * 0.3 + s.v * 0.14, s.v, 0.05, 0.62);
    up + Y * 0.46
}

/// A cast lamp for damp walls: a housing, a thick glass and a cage. The light itself is a lamp
/// of the level, this is what one sees. `out` is away from the wall.
pub fn bulkhead(b: &mut Builder, p: V, out: V, glow: u32) {
    let side = cross(Y, out);
    let fat = side.abs() * 0.12 + Y * 0.17 + out.abs() * 0.12;
    let ax = Axle::new(p, out);
    let _ = ax;
    cluster(b, p - fat, p + fat, PLATE, |batch| {
        block(batch, p + out * 0.02, [side * 0.085, Y * 0.14, out * 0.02], (IRON, 1.));
        rod(batch, p + Y * 0.13, p + Y * 0.2, 0.014, (SOOT, 1.), 8);
        // The cage: two hoops along and three across.
        for x in [-0.03, 0.03] {
            let line = curve(&[p + side * x - Y * 0.125 + out * 0.03, p + side * x - Y * 0.125 + out * 0.115, p + side * x + Y * 0.125 + out * 0.115, p + side * x + Y * 0.125 + out * 0.03], 0.05);
            tube_along(batch, &line, 0.0045, (BARE, 0.9), 5, false);
        }
        for y in [-0.07, 0., 0.07] {
            let line = curve(&[p - side * 0.075 + Y * y + out * 0.03, p - side * 0.075 + Y * y + out * 0.112, p + side * 0.075 + Y * y + out * 0.112, p + side * 0.075 + Y * y + out * 0.03], 0.04);
            tube_along(batch, &line, 0.0045, (BARE, 0.9), 5, false);
        }
    });
    // The glass, brightest where the bulb is.
    cluster(b, p - fat, p + fat, GLOW, |batch| {
        for (r, h, d, c) in [(0.058, 0.112, 0.085, glow), (0.036, 0.075, 0.098, 0xffe9c4)] {
            batch.color(c, 1.);
            const N: usize = 12;
            let at = |i: usize, w: f32, e: f32| {
                let a = (i % N) as f32 * TAU / N as f32;
                p + side * (a.cos() * r * w) + Y * (a.sin() * h * w) + out * e
            };
            for i in 0..N {
                let out_n = ((at(i, 1., d) - p - out * d) + out * 0.03).unit();
                [at(i, 1., 0.03), at(i + 1, 1., 0.03), at(i + 1, 0.8, d), at(i, 0.8, d)].into_iter().for_each(|q| emit(batch, q, out_n));
                if i % 2 == 0 {
                    [p + out * (d + 0.004), at(i, 0.8, d), at(i + 1, 0.8, d), at(i + 2, 0.8, d)].into_iter().for_each(|q| emit(batch, q, out));
                }
            }
        }
    });
}

/// A bulb in a socket that hangs from `top`, or rises from it. `glow` 0 is one that has burnt out.
pub fn bare_bulb(b: &mut Builder, p: V, top: V, glow: u32, r: f32) {
    let up = (top - p).unit();
    let fat = V(r, r, r) * 3.;
    let was = std::mem::replace(&mut b.fine, true);
    cluster(b, p - fat, p + fat, PLASTER, |batch| {
        rod(batch, p + up * (r * 1.5), p + up * (r * 1.5 + 0.035), r * 0.62, (0x141412, 3.6), 10);
        if (top - p).len() > r * 1.5 + 0.035 {
            rod(batch, p + up * (r * 1.5 + 0.035), top, 0.003, (0x141412, 3.8), 5);
        }
    });
    b.fine = was;
    let c = if glow > 0 { (glow, 1.) } else { (0x4a4538, 3.1) };
    cluster(b, p - fat, p + fat, if glow > 0 { GLOW } else { PLASTER }, |batch| {
        // The glass: a ball that gets narrow towards the socket.
        let ax = Axle::new(p - up * r, up);
        let ball: Vec<(f32, f32)> = (0..=6).map(|i| {
            let a = std::f32::consts::PI * i as f32 / 6. * 0.86;
            (r - r * a.cos(), r * a.sin().max(0.06))
        }).collect();
        ax.lathe(batch, &ball, (0., 360.), 10, c);
    });
}

/// The outline of something that ran out over a floor: how far it reaches in `n` directions, 1 on
/// average.
fn outline(seed: i32, n: usize) -> Vec<f32> {
    let luck = |i: i32| chance((seed * 97 + i * 13) as u32);
    // More waves than corners would only give a zigzag.
    let waves = [(2., 0.17), (3., 0.12), (5., 0.075), (7., 0.05), (11., 0.035), (17., 0.025), (29., 0.014), (47., 0.009)];
    (0..n)
        .map(|i| {
            let a = i as f32 * TAU / n as f32;
            1. + waves.iter().enumerate().filter(|(_, w)| w.0 * 4. < n as f32).map(|(j, (k, high))| high * (a * k + luck(j as i32 + 1) * TAU).sin()).sum::<f32>()
        })
        .collect()
}

/// A flat patch with a ragged and sharp edge: wax, glue, rubber that has worn off.
pub fn blot(b: &mut Builder, mid: V, (rx, rz): (f32, f32), seed: i32, paint: Paint) {
    const N: usize = 120;
    let shape = outline(seed, N);
    let mid = mid + Y * 0.0038;
    let at = |i: usize| {
        let a = (i % N) as f32 * TAU / N as f32;
        mid + V(a.cos() * rx, 0., a.sin() * rz) * shape[i % N]
    };
    let wide = V(rx, 0., rz) * 1.4;
    let middle = mid + Y * 0.1;
    let shade = shelter(middle);
    let cell = b.cell(middle, mid - wide, mid + wide + Y * 0.02);
    let first = cell.batch.count();
    cell.batch.tex(paint.0, shade, 0.);
    cell.batch.color(paint.1, paint.2);
    for i in (0..N).step_by(2) {
        [mid, at(i), at(i + 1), at(i + 2)].into_iter().for_each(|q| emit(&mut cell.batch, q, Y));
    }
    let shape = Shape::Flat { p: mid - wide, u: X * (2. * wide.0), v: Z * (2. * wide.2), n: Y, step: bake::spacing(shade) };
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
}

/// A hole in a floor that somebody has filled with cement: the haze that the wet trowel left
/// around it, a crack all along where it has shrunk away from the old floor, and in it the light
/// and dark strokes of an evening on which nobody wanted to do it twice.
pub fn filled(b: &mut Builder, floor: Kind, mid: V, (rx, rz): (f32, f32), seed: i32) {
    const N: usize = 96;
    const RINGS: usize = 4;
    spill(b, floor, mid, (rx * 1.12, rz * 1.12), seed + 400, 0x59574e, 0.);
    let shape = outline(seed, N);
    let mid = mid + Y * 0.0042;
    let at = |i: usize, grow: f32, more: f32| {
        let a = (i % N) as f32 * TAU / N as f32;
        let way = V(a.cos() * rx, 0., a.sin() * rz) * shape[i % N];
        mid + way * grow + way.unit() * more
    };
    let wide = V(rx, 0., rz) * 1.45;
    let middle = mid + Y * 0.1;
    let shade = shelter(middle);
    let cell = b.cell(middle, mid - wide, mid + wide + Y * 0.02);
    let first = cell.batch.count();
    // Not the concrete of the floors: that one brings its own joints, and they would run right across.
    cell.batch.tex(PLASTER, shade, 0.);
    let turn = chance(seed as u32 * 7) * TAU;
    let cement = |q: V| {
        // Long strokes in one direction, and a cloud or two where it dried last.
        let (u, v) = (q.0 * turn.cos() + q.2 * turn.sin(), q.2 * turn.cos() - q.0 * turn.sin());
        let t = 0.65 * folds(u * 1.3, v * 7., seed as f32) + 0.35 * folds(q.0 * 2.6, q.2 * 2.6, 3.);
        (mixed(0x3f3d36, 0x6b685d, t), 0.85 + 0.15 * t)
    };
    for r in 0..RINGS {
        let (g0, g1) = (r as f32 / RINGS as f32, (r + 1) as f32 / RINGS as f32);
        for i in (0..N).step_by(2) {
            for q in [at(i, g0, 0.), at(i, g1, 0.), at(i + 2, g1, 0.), at(i + 2, g0, 0.)] {
                let c = cement(q);
                cell.batch.color(c.0, c.1);
                emit(&mut cell.batch, q, Y);
            }
        }
    }
    // The crack. In places it is wide enough for a coin, in others it is not there yet.
    let gap = |i: usize| 0.017 * (folds((i % N) as f32 * 0.22, seed as f32, 8.) * 1.7 - 0.45).clamp(0.08, 1.);
    cell.batch.color(0x12110e, 1.);
    for i in (0..N).step_by(2) {
        for (i, out) in [(i, -0.3), (i, 0.7), (i + 2, 0.7), (i + 2, -0.3)] {
            emit(&mut cell.batch, at(i, 1., gap(i) * out) + Y * 0.0006, Y);
        }
    }
    let shape = Shape::Flat { p: mid - wide, u: X * (2. * wide.0), v: Z * (2. * wide.2), n: Y, step: bake::spacing(shade) };
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
}

/// What stands on a floor down here: water from the pipes, oil from the machines. The sheet is
/// painted like the floor below it, and its gloss only says how wet a place is: 0.5 at the rim,
/// which looks exactly like the floor, and 0 in the middle. The edge in between is drawn by
/// `flooded` (water.glsl), because corners are too coarse for it. `tint` is the colour of what
/// was spilled. With `deep` below 0.5 it is only a stain: the stone has long drunk the rest.
pub fn spill(b: &mut Builder, floor: Kind, mid: V, (rx, rz): (f32, f32), seed: i32, tint: u32, deep: f32) {
    // An even number of corners, and few for a drop.
    let n = (10. + 40. * rx.max(rz)).min(40.) as usize / 2 * 2;
    let shape = outline(seed, n);
    let dry = fittings::structure(floor, Y, mid - Y * 0.01, 1.);
    let make = (dry.2 * 0.1).floor() * 10.;
    let mid = mid + Y * 0.0025;
    // How far out, and how wet it is there.
    let rings = [(0.62, 1.), (1., 0.62), (1.24, 0.3), (1.6, 0.)];
    let at = |i: usize, grow: f32| {
        let a = (i % n) as f32 * TAU / n as f32;
        // Further out the edge forgets the bays of the puddle.
        mid + V(a.cos() * rx, 0., a.sin() * rz) * (grow * (1. + (shape[i % n] - 1.) * f32::max(2. - grow, 0.4)))
    };
    let wide = V(rx, 0., rz) * 1.9;
    let middle = mid + Y * 0.1;
    let shade = shelter(middle);
    let cell = b.cell(middle, mid - wide, mid + wide + Y * 0.02);
    let first = cell.batch.count();
    cell.batch.tex(dry.0, shade, 0.);
    let mut put = |q: V, wet: f32| {
        cell.batch.color(mixed(dry.1, tint, wet), make + 0.5 * (1. - wet * deep));
        emit(&mut cell.batch, q, Y);
    };
    for i in (0..n).step_by(2) {
        put(mid, 1.);
        (i..=i + 2).for_each(|i| put(at(i, rings[0].0), 1.));
    }
    for ring in rings.windows(2) {
        for i in 0..n {
            for (i, (grow, wet)) in [(i, ring[0]), (i, ring[1]), (i + 1, ring[1]), (i + 1, ring[0])] {
                put(at(i, grow), wet);
            }
        }
    }
    let shape = Shape::Flat { p: mid - wide, u: X * (2. * wide.0), v: Z * (2. * wide.2), n: Y, step: bake::spacing(shade) };
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
}
/// A patch of oil, fresh or long dried, and the drops around it. Whatever leaks does not hold
/// still, and somebody always walks past with a can.
pub fn oil(b: &mut Builder, mid: V, (rx, rz): (f32, f32), seed: i32, fresh: bool) {
    let (tint, deep) = if fresh { (0x1a150d, 1.) } else { (0x2a251d, 0.52) };
    spill(b, Kind::Concrete, mid, (rx, rz), seed, tint, deep);
    let luck = |i: i32| chance((seed * 61 + i * 17) as u32);
    for i in 0..4 {
        let (a, far) = (luck(i) * TAU, 1.5 + 0.9 * luck(i + 10));
        let r = 0.035 + 0.09 * luck(i + 20) * luck(i + 30);
        spill(b, Kind::Concrete, mid + V(a.cos() * rx, 0., a.sin() * rz) * far, (r, r * (0.7 + 0.5 * luck(i + 40))), seed * 7 + i, tint, deep.min(0.8));
    }
}
/// A colour between two others.
pub fn mixed(a: u32, z: u32, t: f32) -> u32 {
    let one = |s: u32| ((((a >> s) & 255) as f32 * (1. - t) + ((z >> s) & 255) as f32 * t).round() as u32) << s;
    one(16) | one(8) | one(0)
}
/// Smooth random numbers from 0 to 1 in four sizes, for whatever wears off or spreads.
pub fn rubbed(x: f32, z: f32, seed: f32) -> f32 {
    let one = |x: f32, z: f32, seed: f32| {
        let (i, j) = (x.floor(), z.floor());
        let ease = |t: f32| t * t * (3. - 2. * t);
        let (u, v) = (ease(x - i), ease(z - j));
        let at = |k: f32, l: f32| chance(((i + k) * 127. + (j + l) * 311. + seed * 1009.) as i32 as u32);
        (at(0., 0.) * (1. - u) + at(1., 0.) * u) * (1. - v) + (at(0., 1.) * (1. - u) + at(1., 1.) * u) * v
    };
    0.38 * one(x * 0.9, z * 0.9, seed) + 0.27 * one(x * 2.6, z * 2.6, seed + 5.) + 0.19 * one(x * 6.4, z * 6.4, seed + 9.) + 0.16 * one(x * 15., z * 15., seed + 13.)
}
/// Paint on a floor, worn through where people walk. `area` is [x0, x1, z0, z1]. `left` says how
/// much of it is left (0.5: nearly all, 0: half of it), and on the lines `paths` (from, to, half
/// their width) there is hardly any.
pub fn worn(b: &mut Builder, [x0, x1, z0, z1]: [f32; 4], y: f32, left: f32, paths: &[(V, V, f32)], seed: f32, paint: Paint) {
    const CELL: f32 = 0.08;
    let there = |x: f32, z: f32| {
        let p = V(x, 0., z);
        let feet = paths.iter().map(|&(a, e, wide)| {
            let d = e - a;
            let t = ((p - a).dot(d) / d.dot(d)).clamp(0., 1.);
            let r = (p - a - d * t).len() / wide;
            (1. - r * r).max(0.)
        });
        left - 0.62 * feet.fold(0., f32::max) + 1.2 * (rubbed(x, z, seed) - 0.5)
    };
    let shine = |x: f32, z: f32| {
        // Never the same tone twice: dirt, sun and three different tins.
        let f = 0.72 + 0.56 * rubbed(x * 0.7 + 40., z * 0.7, seed + 2.);
        let one = |s: u32| ((((paint.1 >> s) & 255) as f32 * f).min(255.) as u32) << s;
        one(16) | one(8) | one(0)
    };
    let (kx, kz) = (((x1 - x0) / 3.3).ceil() as i32, ((z1 - z0) / 3.3).ceil() as i32);
    for (kx, kz, i, j) in (0..kx).flat_map(|i| (0..kz).map(move |j| (kx, kz, i, j))) {
        let cut = |a: f32, z: f32, k: i32, n: i32| a + (z - a) * k as f32 / n as f32;
        let (a0, a1, c0, c1) = (cut(x0, x1, i, kx), cut(x0, x1, i + 1, kx), cut(z0, z1, j, kz), cut(z0, z1, j + 1, kz));
        let (n, m) = (((a1 - a0) / CELL).ceil() as usize, ((c1 - c0) / CELL).ceil() as usize);
        let at = |i: usize, j: usize| (a0 + (a1 - a0) * i as f32 / n as f32, c0 + (c1 - c0) * j as f32 / m as f32);
        let value: Vec<Vec<f32>> = (0..=n).map(|i| (0..=m).map(|j| there(at(i, j).0, at(i, j).1)).collect()).collect();
        relief(b, (V(a0, y, c0), X * (a1 - a0), Z * (c1 - c0)), Y, paint.0, |batch| {
            batch.normal(0., 1., 0.);
            let mut put = |x: f32, z: f32| {
                batch.color(shine(x, z), paint.2);
                emit(batch, V(x, y + 0.001, z), Y);
            };
            for j in 0..m {
                let mut i = 0;
                while i < n {
                    // Whole cells in one strip, as long as it goes, but short enough for the tones.
                    let full = |i: usize| i < n && [value[i][j], value[i + 1][j], value[i][j + 1], value[i + 1][j + 1]].iter().all(|v| *v > 0.);
                    let mut k = 0;
                    while k < 8 && full(i + k) {
                        k += 1;
                    }
                    if k > 0 {
                        for (i, j) in [(i, j), (i, j + 1), (i + k, j + 1), (i + k, j)] {
                            put(at(i, j).0, at(i, j).1);
                        }
                        i += k;
                        continue;
                    }
                    // At the edge: the part of the cell where the value is above zero.
                    let ring = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
                    let mut shape = Vec::with_capacity(8);
                    for e in 0..4 {
                        let ((a, c), (d, f)) = (ring[e], ring[(e + 1) % 4]);
                        let (v, w) = (value[a][c], value[d][f]);
                        if v > 0. {
                            shape.push(at(a, c));
                        }
                        if (v > 0.) != (w > 0.) {
                            let t = v / (v - w);
                            let (p, q) = (at(a, c), at(d, f));
                            shape.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
                        }
                    }
                    let mut from = 1;
                    while from + 1 < shape.len() {
                        for k in [0, from, from + 1, (from + 2).min(shape.len() - 1)] {
                            put(shape[k].0, shape[k].1);
                        }
                        from += 2;
                    }
                    i += 1;
                }
            }
        });
    }
}
/// A band on a wall whose upper edge is ragged. `a` to `z` runs along the wall at height 0,
/// `top` and `low` are heights, `rag` is how far the edge jumps.
pub fn band(b: &mut Builder, (a, z): (V, V), out: V, (low, top): (f32, f32), rag: f32, lift: f32, paint: Paint) {
    let n = ((z - a).len() / 0.16).ceil() as i32;
    let at = |i: i32, y: f32| {
        let p = a.mix(z, i as f32 / n as f32);
        V(p.0, y, p.2) + out * lift
    };
    let seed = (a.0 * 13. + a.2 * 7. + top * 91.) as i32;
    let edge = |i: i32| top + rag * (chance((seed + i * 3) as u32) - 0.5 + 0.6 * (i as f32 * 0.7 + seed as f32).sin());
    let mid = a.mix(z, 0.5) + Y * ((low + top) * 0.5) + out * 0.1;
    let shade = shelter(mid);
    let long = z - a;
    let cell = b.cell(mid, V(a.0.min(z.0), low, a.2.min(z.2)) - out.abs() * 0.05, V(a.0.max(z.0), top + rag, a.2.max(z.2)) + out.abs() * 0.05);
    let first = cell.batch.count();
    cell.batch.tex(paint.0, shade, 0.);
    cell.batch.color(paint.1, paint.2);
    for i in 0..n {
        for q in [at(i, low), at(i + 1, low), at(i + 1, edge(i + 1)), at(i, edge(i))] {
            emit(&mut cell.batch, q, out);
        }
    }
    let shape = Shape::Flat { p: V(a.0, low, a.2) + out * lift, u: long, v: Y * (top + rag - low), n: out, step: bake::spacing(shade) };
    cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
}

/// Parts that sit on a flat face and are lit like that face: flutes, frames, panels. The face
/// begins at `p` and spans `u` and `v`, and is seen from the side `out`.
pub fn relief(b: &mut Builder, (p, u, v): (V, V, V), out: V, skin: f32, draw: impl FnOnce(&mut Batch)) {
    let mid = p + (u + v) * 0.5 + out * 0.1;
    let end = p + u + v;
    let fat = out.abs() * 0.12;
    let (low, high) = (V(p.0.min(end.0), p.1.min(end.1), p.2.min(end.2)) - fat, V(p.0.max(end.0), p.1.max(end.1), p.2.max(end.2)) + fat);
    let shade = shelter(mid);
    let cell = b.cell(mid, low, high);
    let first = cell.batch.count();
    cell.batch.tex(skin, shade, 0.);
    draw(&mut cell.batch);
    let count = cell.batch.count() - first;
    if count > 0 && takes_light(skin) {
        cell.patches.push(Patch { first, count, shape: Shape::Flat { p: p + out * 0.03, u, v, n: out, step: bake::spacing(shade) } });
    }
}
/// A vault seen from below. It begins at the corner `p` and runs along `along`. `span` leads from
/// one side to the other, and its highest line is `rise` above them.
pub fn barrel(b: &mut Builder, p: V, along: V, span: V, rise: f32, n: usize, paint: Paint) {
    let (wide, way) = (span.len(), span.unit());
    let r = (wide * wide * 0.25 + rise * rise) / (2. * rise);
    let heart = p + span * 0.5 + Y * (rise - r);
    // More than a quarter turn to either side if the vault is higher than half its width.
    let half = (wide * 0.5).atan2(r - rise);
    let pieces = (along.len() / 3.5).ceil() as i32;
    let step = along * (1. / pieces as f32);
    for i in 0..pieces {
        let a = p + step * i as f32;
        let mid = a + (step + span) * 0.5 - Y * 0.1;
        let (low, high) = (a, a + step + span + Y * rise);
        let shade = shelter(mid);
        let cell = b.cell(mid, V(low.0.min(high.0), low.1, low.2.min(high.2)), V(low.0.max(high.0), high.1, low.2.max(high.2)));
        let first = cell.batch.count();
        cell.batch.tex(paint.0, shade, 0.);
        cell.batch.color(paint.1, paint.2);
        let at = |k: usize| {
            let t = half * (2. * k as f32 / n as f32 - 1.);
            let out = way * t.sin() + Y * t.cos();
            (heart + out * r + step * i as f32, out * -1.)
        };
        for k in 0..n {
            let ((p0, n0), (p1, n1)) = (at(k), at(k + 1));
            emit(&mut cell.batch, p0, n0);
            emit(&mut cell.batch, p1, n1);
            emit(&mut cell.batch, p1 + step, n1);
            emit(&mut cell.batch, p0 + step, n0);
        }
        let shape = Shape::Flat { p: a - Y * 0.02, u: step, v: span, n: Y * -1., step: bake::spacing(shade) };
        cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
    }
}

/// Where a tile is missing: how far along the wall, how high above its foot, and how far around.
pub type Gone = (f32, f32, f32);
/// The size of a tile, laid like bricks: three hands by one, as in every old station.
const TILE: (f32, f32) = (0.152, 0.076);
/// A wall of glazed tiles from `a` to `z`, seen from the side `out`. Every one of them is a piece
/// of its own and sits a little askew, so each catches the lamps in its own way. That is what
/// one knows a tiled wall by, long before one sees the joints. `pick` gives the colour of a row.
pub fn glazed(b: &mut Builder, wall: (V, V), out: V, rows: i32, gone: &[Gone], pick: &dyn Fn(i32) -> Tone) {
    glazed_by(b, wall, out, rows, gone, &|row, _| pick(row));
}
/// The same for a wall that changes on its way: `pick` is also told how far along a tile sits.
pub fn glazed_by(b: &mut Builder, (a, z): (V, V), out: V, rows: i32, gone: &[Gone], pick: &dyn Fn(i32, f32) -> Tone) {
    let (long, way) = ((z - a).len(), (z - a).unit());
    let (tw, th) = TILE;
    let pieces = (long / 3.4).ceil() as i32;
    let part = long / pieces as f32;
    let seed = (a.0 * 131. + a.2 * 37. + out.0 * 5. + out.2 * 3. + a.1 * 11.) as i32;
    let tall = Y * (rows as f32 * th);
    for piece in 0..pieces {
        let from = part * piece as f32;
        let p = a + way * from;
        let mid = p + way * (part * 0.5) + tall * 0.5 + out * 0.1;
        let shade = shelter(mid);
        let end = p + way * part + tall;
        let cell = b.cell(mid, V(p.0.min(end.0), p.1, p.2.min(end.2)) - out.abs() * 0.02, V(p.0.max(end.0), end.1, p.2.max(end.2)) + out.abs() * 0.02);
        let first = cell.batch.count();
        // The mortar bed.
        cell.batch.tex(CONCRETE, shade, 0.);
        cell.batch.color(0x37332a, 1.);
        for q in [p, p + way * part, end, p + tall] {
            emit(&mut cell.batch, q + out * 0.0015, out);
        }
        cell.batch.tex(PLASTER, shade, 0.);
        for row in 0..rows {
            let shift = if row % 2 == 0 { 0. } else { tw * 0.5 };
            let y = row as f32 * th;
            let (c0, c1) = (((from - shift) / tw).ceil() as i32, ((from + part - shift) / tw).ceil() as i32);
            // The last piece also takes the half tile at the end, the first the one at the beginning.
            let c0 = if piece == 0 { c0 - 1 } else { c0 };
            for c in c0..c1 {
                let (u0, u1) = ((c as f32 * tw + shift).max(0.) + 0.002, ((c + 1) as f32 * tw + shift).min(long) - 0.002);
                if u1 - u0 < 0.02 {
                    continue;
                }
                let luck = |k: i32| chance((seed + row * 5227 + c * 61 + k * 17) as u32);
                let (u, v) = ((u0 + u1) * 0.5, y + th * 0.5);
                let lost = gone.iter().any(|&(gu, gv, r)| {
                    let d = (((u - gu) / 1.3).powi(2) + (v - gv).powi(2)).sqrt() / r;
                    d < 0.75 + 0.5 * luck(1)
                });
                if lost || luck(2) < 0.008 {
                    continue;
                }
                let (tint, gloss) = pick(row, u);
                // Some have been replaced, with what was in stock.
                let shade = (0.95 + 0.1 * luck(3)) * if luck(4) < 0.022 { 0.7 } else { 1. };
                let mix = |s: u32| ((((tint >> s) & 255) as f32 * shade).min(255.) as u32) << s;
                cell.batch.color(mix(16) | mix(8) | mix(0), 3. + gloss * (0.75 + 0.7 * luck(5)));
                let n = (out + way * (0.022 * (luck(6) - 0.5)) + Y * (0.022 * (luck(7) - 0.5))).unit();
                let at = |u: f32, v: f32| a + way * u + Y * v + out * 0.0055;
                for q in [at(u0, y + 0.002), at(u1, y + 0.002), at(u1, y + th - 0.002), at(u0, y + th - 0.002)] {
                    emit(&mut cell.batch, q, n);
                }
            }
        }
        let shape = Shape::Flat { p: p + out * 0.012, u: way * part, v: tall, n: out, step: bake::spacing(shade) };
        cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
    }
}
/// A line painted on the floor a long time ago. Feet and wheels have taken pieces out of it.
pub fn floor_line(b: &mut Builder, a: V, z: V, wide: f32, worn: f32, tint: u32) {
    let (d, way) = ((z - a).len(), (z - a).unit());
    let side = cross(Y, way);
    let seed = (a.0 * 31. + a.2 * 57.) as i32;
    let n = (d / 0.33).ceil() as i32;
    let luck = |i: i32| chance((seed + i * 7) as u32);
    for piece in 0..(n + 7) / 8 {
        let (i0, i1) = (piece * 8, (piece * 8 + 8).min(n));
        let at = |i: i32| a + way * (d * i as f32 / n as f32);
        let (p, q) = (at(i0), at(i1));
        let mid = (p + q) * 0.5 + Y * 0.1;
        let shade = shelter(mid);
        let half = side.abs() * wide + way.abs() * ((q - p).len() * 0.5);
        let cell = b.cell(mid, mid - half - Y * 0.1, mid + half);
        let first = cell.batch.count();
        cell.batch.tex(CONCRETE, shade, 0.);
        cell.batch.normal(0., 1., 0.);
        for i in i0..i1 {
            // Whole pieces are gone, the others have lost some of their width.
            if luck(i) < worn {
                continue;
            }
            let fade = 0.55 + 0.45 * luck(i + 900);
            let mix = |s: u32| ((((tint >> s) & 255) as f32 * fade) as u32) << s;
            cell.batch.color(mix(16) | mix(8) | mix(0), 1.);
            let edge = |j: i32| {
                let gone = |k: i32| wide * 0.5 * (1. - worn * 0.9 * luck(j + k));
                (at(j) + side * gone(300) + Y * 0.0022, at(j) - side * gone(600) + Y * 0.0022)
            };
            let ((p0, p1), (q0, q1)) = (edge(i), edge(i + 1));
            let slant = way * (0.1 * (luck(i + 50) - 0.5));
            [p0 + slant, q0 + slant, q1 - slant, p1 - slant].into_iter().for_each(|q| emit(&mut cell.batch, q, Y));
        }
        let count = cell.batch.count() - first;
        if count > 0 {
            let shape = Shape::Flat { p: p - side * (wide * 0.5), u: q - p, v: side * wide, n: Y, step: bake::spacing(shade) };
            cell.patches.push(Patch { first, count, shape });
        }
    }
}
/// A pallet of old boards, 14.5 cm high: three below, nine blocks, three across, seven on top.
/// `foot` is the middle of its underside, `gone` a board of the top that somebody has burnt.
pub fn pallet(b: &mut Builder, foot: V, turn: f32, (wide, long): (f32, f32), seed: i32, gone: i32) {
    let r = |i: i32| chance((seed + i * 7) as u32);
    let wood = |i: i32| Paint(WOOD, [0x4a3a29, 0x3d3023, 0x54422e, 0x352a1f][(r(i) * 3.99) as usize], 1.);
    let mut k = Bench::new(b, foot, turn);
    let (w, d) = (wide * 0.5 - 0.05, long * 0.5);
    for u in [-1., 0., 1.] {
        k.board(V(u * w, 0.011, 0.), V(0.1, 0.022, d * 2.), 0.002, wood(10 + u as i32));
        for v in [-1., 0., 1.] {
            k.board(V(u * w, 0.061, v * (d - 0.07)), V(0.1, 0.078, 0.14), 0.003, wood(20 + (u * 3. + v) as i32));
        }
    }
    for v in [-1., 0., 1.] {
        k.board(V(0., 0.111, v * (d - 0.07)), V(w * 2. + 0.1, 0.022, 0.1), 0.002, wood(30 + v as i32));
    }
    for i in (0..7).filter(|&i| i != gone) {
        let v = -d + 0.05 + (d * 2. - 0.1) * i as f32 / 6.;
        k.board(V(0.01 * (r(40 + i) - 0.5), 0.133, v), V(w * 2. + 0.1, 0.022, 0.095), 0.002, wood(50 + i));
    }
}

/// Cloth, plastic or paper: a sheet of `n` by `m` pieces whose corners `at` puts somewhere
/// between 0 and 1. `both` is for cloth that hangs free, otherwise only its outside is drawn.
pub fn cloth(b: &mut Builder, grid: (usize, usize), paint: Paint, both: bool, at: impl Fn(f32, f32) -> V) {
    drape(b, grid, 1, paint, both, at);
}
/// The same for cloth that bends around something. The light of a cloth is measured on a flat
/// sheet through its corners, and what goes over a machine needs `k` of them, one for every part
/// of its way from 0 to 1.
pub fn drape(b: &mut Builder, (n, m): (usize, usize), k: usize, paint: Paint, both: bool, at: impl Fn(f32, f32) -> V) {
    let spot: Vec<Vec<V>> = (0..=n).map(|i| (0..=m).map(|j| at(i as f32 / n as f32, j as f32 / m as f32)).collect()).collect();
    let normal = |i: usize, j: usize| {
        let (a, z) = (spot[i.saturating_sub(1)][j], spot[(i + 1).min(n)][j]);
        let (c, d) = (spot[i][j.saturating_sub(1)], spot[i][(j + 1).min(m)]);
        cross(z - a, d - c).unit()
    };
    for part in 0..k {
        let (i0, i1) = (n * part / k, n * (part + 1) / k);
        let (mut low, mut high) = (spot[i0][0], spot[i0][0]);
        for p in spot[i0..=i1].iter().flatten() {
            low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
            high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
        }
        // On the side its front looks to.
        let (p, u, v) = (spot[i0][0], spot[i1][0] - spot[i0][0], spot[i0][m] - spot[i0][0]);
        let face = cross(u, v).unit();
        let mid = (low + high) * 0.5;
        let shade = shelter(mid);
        for s in if both { &[1., -1.][..] } else { &[1.][..] } {
            let s = *s;
            let cell = b.cell(mid, low, high);
            let first = cell.batch.count();
            cell.batch.tex(paint.0, shade, 0.);
            cell.batch.color(paint.1, paint.2);
            for i in i0..i1 {
                for j in 0..m {
                    for (i, j) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                        let q = normal(i, j) * s;
                        emit(&mut cell.batch, spot[i][j] + q * 0.004, q);
                    }
                }
            }
            // Far enough in front of the cloth that its own folds do not hide the lamps.
            let away = (i0..=i1).flat_map(|i| (0..=m).map(move |j| (i, j))).map(|(i, j)| (spot[i][j] - p).dot(face) * s).fold(0., f32::max);
            let shape = Shape::Flat { p: p + face * (s * (away + 0.01)), u, v, n: face * s, step: bake::spacing(shade) };
            cell.patches.push(Patch { first, count: cell.batch.count() - first, shape });
        }
    }
}
/// Smooth random folds, about -1 to 1, for cloth and heaps.
pub fn folds(x: f32, y: f32, seed: f32) -> f32 {
    ((x * 1.7 + seed).sin() + (y * 2.3 + seed * 1.7).sin() + ((x + y) * 1.1 + seed * 0.6).sin() + (x * 3.9 - y * 2.7 + seed * 2.9).sin() * 0.6) / 3.6
}
/// The paint of cardboard, plastic, cloth and enamel. See [`plain`].
pub const fn dull(tint: u32) -> Paint {
    plain(tint, 1.)
}

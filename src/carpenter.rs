//! A carpenter's tools: boards with rounded edges, turned legs, cushions, cables that sag.
//!
//! Nothing gives a picture away like furniture made of perfect boxes. Real edges are round, if
//! only by three millimetres, and that thin line catches the light of every lamp. So everything
//! here has edges, and the files in src/rooms build their tables and machines with it.
//!
//! A [`Bench`] holds the piece that is being built, in measures of its own: `u` to the right
//! along its front, `h` up, `v` out of the front, all from the middle of its foot.
#![allow(dead_code)]
use super::*;
use bake::{Patch, Shape};
use fittings::{shelter, skin::*, takes_light, Builder, Paint};
use mesh::{cross, emit};
use std::f32::consts::{PI, TAU};

/// Plastic, paint, cardboard or cloth: smooth, without the joints that a wall has. A `gloss`
/// below 1 is polished, above 1 dull.
pub(super) const fn plain(tint: u32, gloss: f32) -> Paint {
    Paint(PLASTER, tint, gloss + 3.)
}
/// Metal, also painted metal: chipped at the edges, but without the deep joints of the plates on
/// a building.
pub(super) const fn metal(tint: u32, gloss: f32) -> Paint {
    Paint(PLATE, tint, gloss)
}

/// Stainless steel, which is wiped now and then and does not rust. `gloss` as above.
pub(super) const fn steel(tint: u32, gloss: f32) -> Paint {
    Paint(PLATE, tint, gloss + 3.)
}

/// Edges rounded by less than this look the same as sharp ones (metres).
const SHARP: f32 = 0.0016;

/// A cylinder or a cone from `a` to `b`, with or without its two ends. It looks like
/// mesh::tube and takes a third of the triangles: an end is a fan, and the bevel around it is
/// left out where it would be thinner than [`SHARP`]. A room has thousands of rods and wires.
pub(super) fn bar(batch: &mut Batch, (a, b): (V, V), (r, end): (f32, f32), paint: Paint, sides: usize, ends: bool) {
    // The thicker, the more sides it takes until nobody sees them (see mesh::tube). Whoever asks
    // for eight or fewer wants to see them.
    let sides = if sides > 8 { sides.max(((r.max(end).sqrt() * 90.) as usize).min(40)) } else { sides };
    let d = (b - a).unit();
    let u = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
    let v = cross(d, u);
    let long = (b - a).len();
    let cut = (long * 0.2).min(r.min(end) * 0.24);
    let cut = if cut < SHARP || !ends { 0. } else { cut };
    let out = |i: usize| {
        let (sin, cos) = (TAU * (i % sides) as f32 / sides as f32).sin_cos();
        u * cos + v * sin
    };
    batch.color(paint.1, paint.2);
    // From one end to the other: how far along, and how thick there.
    let rows = [(0., r - cut), (cut, r), (long - cut, end), (long, end - cut)];
    for pair in rows.windows(2).filter(|pair| pair[1].0 > pair[0].0) {
        let ((s, thick), (t, next)) = (pair[0], pair[1]);
        for i in 0..sides {
            for (n, z, w) in [(out(i), s, thick), (out(i + 1), s, thick), (out(i + 1), t, next), (out(i), t, next)] {
                emit(batch, a + d * z + n * w, (n * (t - s) + d * (thick - next)).unit());
            }
        }
    }
    if !ends {
        return;
    }
    for (at, wide, n) in [(a, r - cut, d * -1.), (b, end - cut, d)] {
        for i in (1..sides - 1).step_by(2) {
            let mut four = [0, i, i + 1, (i + 2).min(sides - 1)];
            if n.dot(d) < 0. {
                four.reverse();
            }
            four.iter().for_each(|k| emit(batch, at + out(*k) * wide, n));
        }
    }
}

pub(super) struct Bench<'a> {
    pub b: &'a mut Builder,
    foot: V,
    right: V,
    up: V,
    front: V,
}

impl<'a> Bench<'a> {
    /// `turn` in degrees: 0 looks south, 90 east, 180 north, like the things of clutter.rs.
    pub fn new(b: &'a mut Builder, foot: V, turn: f32) -> Self {
        let a = turn.to_radians();
        let front = V(a.sin(), 0., a.cos());
        Self { b, foot, right: V(front.2, 0., -front.0), up: Y, front }
    }
    /// A part of the piece that stands askew: its own foot, and turned by `yaw` around the
    /// vertical axis, then tilted backwards by `pitch` (degrees).
    pub fn part(&mut self, foot: V, yaw: f32, pitch: f32) -> Bench<'_> {
        let at = self.at(foot.0, foot.1, foot.2);
        let (s, c) = yaw.to_radians().sin_cos();
        let (right, front) = (self.right * c - self.front * s, self.front * c + self.right * s);
        let (s, c) = pitch.to_radians().sin_cos();
        let (up, front) = (self.up * c - front * s, front * c + self.up * s);
        Bench { b: self.b, foot: at, right, up, front }
    }
    /// From measures of the piece to a place in the world.
    pub fn at(&self, u: f32, h: f32, v: f32) -> V {
        self.foot + self.way(u, h, v)
    }
    /// The same for a direction.
    pub fn way(&self, u: f32, h: f32, v: f32) -> V {
        self.right * u + self.up * h + self.front * v
    }
    /// Dice that always fall the same way for this piece and this number, 0 to 1.
    pub fn dice(&self, i: i32) -> f32 {
        let f = self.foot;
        rand((f.0 * 37. + f.1 * 11. + f.2 * 73.) as i32 + i * 7)
    }

    /// A board or a block: middle, size, and how far its edges are rounded (metres). The light
    /// of the room falls on each of its sides separately, so large ones are fine.
    ///
    /// Rounded edges cost 60 triangles instead of 12. Below `SHARP` nobody would see them, so
    /// small things such as buttons and sheets of paper do without.
    pub fn board(&mut self, mid: V, size: V, round: f32, paint: Paint) {
        let half = size * 0.5;
        let r = round.min(half.0.min(half.1).min(half.2) * 0.95);
        let r = if r < SHARP { 0. } else { r };
        let c = self.at(mid.0, mid.1, mid.2);
        let axes = [self.right, self.up, self.front];
        let long = [half.0, half.1, half.2];
        let reach = axes[0].abs() * half.0 + axes[1].abs() * half.1 + axes[2].abs() * half.2;
        let shade = shelter(c);
        // Whatever is large enough casts a shadow when the light of the room is worked out.
        // That works with upright boxes only.
        let upright = (reach.0 * reach.1 * reach.2) < half.0 * half.1 * half.2 * 1.05 + 1e-7;
        let mut wide = [reach.0, reach.1, reach.2];
        wide.sort_by(f32::total_cmp);
        if upright && wide[1] * wide[2] > 0.02 {
            self.b.solids_for_light.push(bake::Solid::new(c - reach, c + reach, paint));
        }
        for k in 0..3 {
            let (n, u, v) = (axes[k], axes[(k + 1) % 3], axes[(k + 2) % 3]);
            let (hn, hu, hv) = (long[k], long[(k + 1) % 3], long[(k + 2) % 3]);
            let (iu, iv) = (hu - r, hv - r);
            for s in [-1., 1.] {
                let f = n * s;
                let face = c + f * hn;
                let cell = self.b.cell(c, c - reach, c + reach);
                let batch = &mut cell.batch;
                let first = batch.count();
                batch.tex(paint.0, shade, 0.);
                batch.color(paint.1, paint.2);
                batch.normal(f.0, f.1, f.2);
                batch.quad(face - u * iu - v * iv, u * (2. * iu), v * (2. * iv));
                // Half of every rounded edge belongs to this side, up to 45 degrees. The
                // normals turn with it, so it looks round although it is one flat strip.
                // The ends are cut like those of a picture frame and meet at the corners.
                for (a, ia, b, ib) in [(u, iu, v, iv), (v, iv, u, iu)] {
                    for t in [-1., 1.] {
                        if r == 0. {
                            break;
                        }
                        let out = a * t;
                        let turned = (f + out).unit();
                        let (p, q) = (face + out * ia, face + out * (ia + r * 0.7) - f * (r * 0.3));
                        let (near, far) = (b * ib, b * (ib + r * 0.7));
                        for (at, n) in [(p - near, f), (p + near, f), (q + far, turned), (q - far, turned)] {
                            emit(batch, at, n);
                        }
                    }
                }
                if takes_light(paint.0) {
                    let count = batch.count() - first;
                    let shape = Shape::Flat { p: face - u * hu - v * hv, u: u * (2. * hu), v: v * (2. * hv), n: f, step: bake::spacing(shade) };
                    cell.patches.push(Patch { first, count, shape });
                }
            }
        }
    }
    /// A round rod.
    pub fn rod(&mut self, a: V, b: V, r: f32, paint: Paint) {
        self.drum(a, b, (r, r), paint, if r < 0.012 { 8 } else { 14 });
    }
    /// A cylinder or a cone with `sides` sides: its two ends and their radii.
    pub fn drum(&mut self, a: V, b: V, (r, end): (f32, f32), paint: Paint, sides: usize) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        let wide = r.max(end);
        let size = (q - p).abs() + V(wide, wide, wide) * 2.;
        self.b.round((p + q) * 0.5, size, paint.0, |batch| {
            if wide < slender::THIN {
                batch.color(paint.1, paint.2);
                slender::stick(batch, p, q, (r, end), sides.min(slender::sides(wide)));
            } else {
                bar(batch, (p, q), (r, end), paint, sides, true);
            }
        });
    }
    /// A tube through some points, bent round at its corners as far as `bend`: handrails and
    /// frames. Its ends are open, they belong into a wall or a foot. Its straight parts are one
    /// piece each, so that light falls on them where they are.
    pub fn rail(&mut self, path: &[V], bend: f32, r: f32, paint: Paint) {
        const SIDES: usize = 12;
        const RINGS: usize = 5;
        let path: Vec<V> = path.iter().map(|p| self.at(p.0, p.1, p.2)).collect();
        let grown = |a: V, b: V| (b - a).abs() + V(r, r, r) * 2.;
        let mut from = path[0];
        for w in path.windows(3) {
            let (a, c) = (w[0] - w[1], w[2] - w[1]);
            let flat = cross(a.unit(), c.unit());
            if flat.len() < 0.01 {
                continue;
            }
            let (p, q) = (w[1] + a.unit() * bend.min(a.len() * 0.5), w[1] + c.unit() * bend.min(c.len() * 0.5));
            self.b.round((from + p) * 0.5, grown(from, p), paint.0, |batch| bar(batch, (from, p), (r, r), paint, SIDES, false));
            // A curve of the second degree, with the corner as its handle.
            let flat = flat.unit();
            let point = |i: usize, k: usize| {
                let t = i as f32 / RINGS as f32;
                let at = p * ((1. - t) * (1. - t)) + w[1] * (2. * t * (1. - t)) + q * (t * t);
                let d = ((w[1] - p) * (1. - t) + (q - w[1]) * t).unit();
                let (sin, cos) = (TAU * (k % SIDES) as f32 / SIDES as f32).sin_cos();
                let out = flat * cos + cross(d, flat) * sin;
                (at + out * r, out)
            };
            self.b.round((p + q) * 0.5, grown(p, q), paint.0, |batch| {
                batch.color(paint.1, paint.2);
                for i in 0..RINGS {
                    for k in 0..SIDES {
                        for (i, k) in [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)] {
                            let (at, n) = point(i, k);
                            emit(batch, at, n);
                        }
                    }
                }
            });
            from = q;
        }
        let to = path[path.len() - 1];
        self.b.round((from + to) * 0.5, grown(from, to), paint.0, |batch| bar(batch, (from, to), (r, r), paint, SIDES, false));
    }
    /// Turned on a lathe around a vertical axis: a list of (radius, height) from bottom to top.
    /// Legs of tables, lamps, pots, bottles.
    pub fn lathe(&mut self, foot: V, profile: &[(f32, f32)], paint: Paint, sides: usize) {
        let p = self.at(foot.0, foot.1, foot.2);
        let (right, up, front) = (self.right, self.up, self.front);
        let wide = profile.iter().map(|q| q.0).fold(0., f32::max);
        let (low, high) = (profile[0].1, profile[profile.len() - 1].1);
        let size = right.abs() * (2. * wide) + front.abs() * (2. * wide) + up.abs() * (high - low);
        // The slope at each point, from its neighbours.
        let slope = |i: usize| {
            let (a, b) = (profile[i.saturating_sub(1)], profile[(i + 1).min(profile.len() - 1)]);
            let (dr, dh) = (b.0 - a.0, b.1 - a.1);
            let l = (dr * dr + dh * dh).sqrt().max(1e-6);
            (dh / l, -dr / l)
        };
        self.b.round(p + up * ((low + high) * 0.5), size, paint.0, |batch| {
            batch.color(paint.1, paint.2);
            let around = |k: usize| {
                let a = (k % sides) as f32 * TAU / sides as f32;
                right * a.cos() + front * a.sin()
            };
            for i in 0..profile.len() - 1 {
                for k in 0..sides {
                    for (row, turn) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] {
                        let (out, (r, h), (no, nh)) = (around(turn), profile[row], slope(row));
                        emit(batch, p + out * r + up * h, out * no + up * nh);
                    }
                }
            }
        });
    }
    /// Something soft: a cushion, a seat, a mattress. Bulges in the middle of every side.
    pub fn cushion(&mut self, mid: V, size: V, paint: Paint) {
        let c = self.at(mid.0, mid.1, mid.2);
        let (right, up, front) = (self.right, self.up, self.front);
        let h = size * 0.5;
        let reach = right.abs() * size.0 + up.abs() * size.1 + front.abs() * size.2;
        // A ball pressed into the shape of a box.
        let press = |x: f32| x.signum() * x.abs().powf(0.36);
        self.b.round(c, reach, paint.0, |batch| {
            batch.color(paint.1, paint.2);
            const ROWS: usize = 10;
            const SIDES: usize = 20;
            let ball = |i: usize, k: usize| {
                let (a, e) = ((k % SIDES) as f32 * TAU / SIDES as f32, i as f32 * PI / ROWS as f32 - PI * 0.5);
                (e.cos() * a.cos(), e.sin(), e.cos() * a.sin())
            };
            let point = |i: usize, k: usize| {
                let (x, y, z) = ball(i, k);
                let q = V(press(x) * h.0, press(y) * h.1, press(z) * h.2);
                // Flat above and below, round at the edges.
                let n = V(x.signum() * x.abs().powf(1.6) / h.0, y.signum() * y.abs().powf(1.2) / h.1, z.signum() * z.abs().powf(1.6) / h.2).unit();
                (c + right * q.0 + up * q.1 + front * q.2, (right * n.0 + up * n.1 + front * n.2).unit())
            };
            for i in 0..ROWS {
                for k in 0..SIDES {
                    for (i, k) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] {
                        let (p, n) = point(i, k);
                        emit(batch, p, n);
                    }
                }
            }
        });
    }
    /// A cable or a hose from `a` to `b` that hangs down by `sag` in the middle.
    pub fn cable(&mut self, a: V, b: V, sag: f32, r: f32, paint: Paint) {
        let n = ((b - a).len() / 0.12 + sag * 6.).clamp(3., 24.) as i32;
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        let at = |i: i32| {
            let t = i as f32 / n as f32;
            p.mix(q, t) - Y * (sag * 4. * t * (1. - t))
        };
        let size = (q - p).abs() + V(r, r + sag * 0.5, r) * 2.;
        let level = V(p.2 - q.2, 0., q.0 - p.0);
        let across = if level.len() > 1e-4 { level.unit() } else { X };
        self.b.round((p + q) * 0.5 - Y * (sag * 0.5), size, paint.0, |batch| {
            batch.color(paint.1, paint.2);
            slender::hose(batch, n, &at, across, (r, slender::sides(r)), false);
        });
    }
    /// A ring in the plane of `x` and `y` around `mid`: handles, rims, wheels.
    pub fn ring(&mut self, mid: V, (x, y): (V, V), r: f32, thick: f32, paint: Paint) {
        let (p, x, y) = (self.at(mid.0, mid.1, mid.2), self.way(x.0, x.1, x.2), self.way(y.0, y.1, y.2));
        self.b.round(p, V(r, r, r) * 2., paint.0, |batch| {
            let n = if r < 0.02 { 10 } else if r < 0.07 { 14 } else { 20 };
            let at = |k: i32| {
                let a = k as f32 * TAU / n as f32;
                p + x * (a.cos() * r) + y * (a.sin() * r)
            };
            batch.color(paint.1, paint.2);
            slender::hose(batch, n, &at, cross(x, y).unit(), (thick, slender::sides(thick)), true);
        });
    }
    /// A thin sheet that is seen from both sides, given by a corner and two edges: paper,
    /// cloth, a leaf of metal.
    pub fn sheet(&mut self, corner: V, u: V, v: V, paint: Paint) {
        let (p, u, v) = (self.at(corner.0, corner.1, corner.2), self.way(u.0, u.1, u.2), self.way(v.0, v.1, v.2));
        let n = cross(u, v).unit();
        self.b.round(p + (u + v) * 0.5, u.abs() + v.abs(), paint.0, |batch| {
            batch.color(paint.1, paint.2);
            batch.normal(n.0, n.1, n.2);
            batch.quad(p, u, v);
            batch.normal(-n.0, -n.1, -n.2);
            batch.quad(p, v, u);
        });
    }
}

/// A number that looks random and is always the same for the same `i`, 0 to 1.
fn rand(i: i32) -> f32 {
    chance(i as u32)
}

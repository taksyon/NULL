//! Small parts that laboratories and server rooms are full of: handles, taps, hoses, castors,
//! bottles, racks of vials, straps and buckles.
//!
//! carpenter.rs has the large tools, prints.rs the labels and dials. This adds what is needed
//! again and again on the second and the third floor, all of it cheap: a hundred such parts cost
//! less than one photographed chair.
use super::*;
pub(super) use carpenter::Bench;
// By name, so that a new surface in fittings.rs never clashes with a picture of the same name.
pub(super) use fittings::skin::{CONCRETE, GLOW, PLASMA, PLATE, TILES, TREAD, WOOD};
pub(super) use fittings::{shelter, takes_light, Paint};
use mesh::{cross, emit};
pub(super) use prints::Print;
pub(super) use prints_map::*;
pub(super) use std::f32::consts::{PI, TAU};

/// Plastic, enamel, rubber. A low `gloss` is polished, a high one dull.
pub(super) const fn plain(tint: u32, gloss: f32) -> Paint {
    Paint(prints::SMOOTH, tint, gloss)
}
/// Bare or plated metal.
pub(super) const fn metal(tint: u32, gloss: f32) -> Paint {
    Paint(prints::SMOOTH, tint, 2. + gloss)
}
/// Woven cloth, thin enough for some light.
pub(super) const fn cloth(tint: u32) -> Paint {
    Paint(prints::SMOOTH, tint, 4.9)
}
/// What chairs are covered with.
pub(super) const fn hide(tint: u32, gloss: f32) -> Paint {
    Paint(prints::SMOOTH, tint, 6. + gloss)
}
/// Paints that come up everywhere. Nothing here is new, so nothing is white.
pub(super) const ZINC: Paint = metal(0x7d8488, 0.55);
pub(super) const BRUSHED: Paint = metal(0x949b9e, 0.42);
pub(super) const CHROME: Paint = metal(0xb4bbbf, 0.24);
pub(super) const IRON: Paint = metal(0x33383c, 0.8);
pub(super) const DARK: Paint = plain(0x1d2022, 0.7);
pub(super) const BLACK: Paint = plain(0x101213, 0.55);
pub(super) const RUBBER: Paint = plain(0x151617, 0.9);
pub(super) const RESIN: Paint = plain(0x1f2325, 0.38);

pub(super) fn least(a: V, b: V) -> V {
    V(a.0.min(b.0), a.1.min(b.1), a.2.min(b.2))
}
pub(super) fn most(a: V, b: V) -> V {
    V(a.0.max(b.0), a.1.max(b.1), a.2.max(b.2))
}
/// The six sides of a box.
fn faces(batch: &mut Batch, c: V, a: [V; 3]) {
    for k in 0..3 {
        let (n, u, v) = (a[k], a[(k + 1) % 3], a[(k + 2) % 3]);
        for s in [-1., 1.] {
            let f = (n * s).unit();
            batch.normal(f.0, f.1, f.2);
            batch.quad(c + n * s - u - v, u * 2., v * 2.);
        }
    }
}
/// A smooth line through all of these points.
pub(super) fn through(p: &[V], t: f32) -> V {
    let last = p.len() - 1;
    let t = t.clamp(0., last as f32 - 1e-4);
    let i = t as usize;
    let f = t - i as f32;
    let (b, c) = (p[i], p[i + 1]);
    let a = if i == 0 { b * 2. - c } else { p[i - 1] };
    let d = if i + 2 > last { c * 2. - b } else { p[i + 2] };
    let (f2, f3) = (f * f, f * f * f);
    (b * 2. + (c - a) * f + (a * 2. - b * 5. + c * 4. - d) * f2 + (b * 3. - a - c * 3. + d) * f3) * 0.5
}

/// The same line with as few points as possible: none of the others is further away from it than
/// `far`, and the cosine of no bend is smaller than `sharp`.
fn straighten(all: &[V], far: f32, sharp: f32) -> Vec<V> {
    let mut kept = vec![all[0]];
    let mut from = 0;
    while from + 1 < all.len() {
        let mut to = from + 1;
        while to + 1 < all.len() {
            let (a, b) = (all[from], all[to + 1]);
            let d = (b - a).unit();
            let straight = all[from + 1..=to].iter().all(|p| (*p - a - d * (*p - a).dot(d)).len() < far);
            let bend = (all[from + 1] - a).unit().dot((b - all[to]).unit());
            if !straight || bend < sharp {
                break;
            }
            to += 1;
        }
        kept.push(all[to]);
        from = to;
    }
    kept
}
/// A round stick from `p` to `q`, with or without an end at each side.
pub(super) fn stick(batch: &mut Batch, p: V, q: V, (r, end): (f32, f32), sides: usize, foot: bool, head: bool) {
    let d = (q - p).unit();
    let x = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
    let y = cross(d, x);
    let out = |k: usize| {
        let a = (k % sides) as f32 * TAU / sides as f32;
        x * a.cos() + y * a.sin()
    };
    for k in 0..sides {
        let (a, b) = (out(k), out(k + 1));
        for (at, n) in [(p + a * r, a), (p + b * r, b), (q + b * end, b), (q + a * end, a)] {
            emit(batch, at, n);
        }
    }
    for (there, c, n, r) in [(foot, p, d * -1., r), (head, q, d, end)] {
        if there {
            for k in (1..sides - 1).step_by(2) {
                for i in [0, k, k + 1, k + 2] {
                    emit(batch, c + out(i.min(sides)) * r, n);
                }
            }
        }
    }
}

/// Something that is left on a surface: which mark, the point to look from, the way to look, its
/// size, how far it is turned (degrees), and its colour and roughness.
pub(super) type Mark = (Print, V, V, (f32, f32), f32, u32, f32);
/// How far it is to the building itself. What stands in front of a wall does not count: dirt
/// that somebody tried to put on it would hang in the air next to its boxes.
fn wall(l: &Level, from: V, way: V) -> f32 {
    let bare = |k: Kind| !matches!(k, Kind::Glass | Kind::Fitting | Kind::Prop | Kind::Rack | Kind::Machine | Kind::Core | Kind::Door | Kind::Body | Kind::Lift);
    l.w.iter().filter(|s| bare(s.kind)).map(|s| s.ray(from, way)).fold(9f32, f32::min)
}
/// Put marks on the walls, floors and ceilings they are aimed at.
pub(super) fn soil(b: &mut Builder, l: &Level, list: &[Mark]) {
    for &(print, from, way, (w, h), turn, tint, rough) in list {
        let far = wall(l, from, way);
        if far > 8.9 {
            continue;
        }
        let n = way * -1.;
        let right = if n.1.abs() > 0.5 { X } else { cross(Y, n) };
        let up = cross(n, right);
        let (sin, cos) = turn.to_radians().sin_cos();
        let (u, v) = (right * cos + up * sin, up * cos - right * sin);
        prints::mark(b, print, from + way * (far - 0.0025), (u * w, v * h), tint, rough);
    }
}

/// Those marks of a list that lie on nothing, or hang over an edge.
#[cfg(test)]
pub(super) fn loose(l: &Level, list: &[Mark]) -> Vec<String> {
    let far = |p: V, way: V| wall(l, p, way);
    let hangs = |&&(_, from, way, (w, h), turn, ..): &&Mark| {
        let right = if way.1.abs() > 0.5 { X } else { cross(Y, way * -1.) };
        let up = cross(way * -1., right);
        let (sin, cos) = turn.to_radians().sin_cos();
        let (u, v) = (right * cos + up * sin, up * cos - right * sin);
        let mid = far(from, way);
        // Stains fade towards their edge, so only the inner part of them counts.
        let ends = [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)].map(|(i, k)| far(from + u * (w * 0.3 * i) + v * (h * 0.3 * k), way));
        mid > 8.9 || ends.iter().any(|e| *e > mid + 0.02)
    };
    let tell = |m: &Mark| {
        let around: Vec<i32> = (0..12).map(|i| {
            let (s, c) = (i as f32 * 30f32).to_radians().sin_cos();
            let right = if m.2.1.abs() > 0.5 { X } else { cross(Y, m.2 * -1.) };
            let up = cross(m.2 * -1., right);
            ((far(m.1 + right * (c * m.3.0 * 0.4) + up * (s * m.3.1 * 0.4), m.2) - far(m.1, m.2)) * 100.) as i32
        }).collect();
        format!("{:?} seen from {:?} to {:?}: {} m, around {around:?}", m.3, m.1, m.2, far(m.1, m.2))
    };
    list.iter().filter(hangs).map(tell).collect()
}

impl Bench<'_> {
    /// A box without rounded edges, for parts that are small or never seen close. It may stand
    /// askew.
    pub fn block(&mut self, mid: V, size: V, paint: Paint) {
        self.blocks(paint.0, &[(mid, size, paint.1, paint.2)]);
    }
    /// Several of them that share one spot of light: middle, size, colour, gloss.
    pub fn blocks(&mut self, skin: f32, list: &[(V, V, u32, f32)]) {
        let (mut low, mut high) = (V(1e9, 1e9, 1e9), V(-1e9, -1e9, -1e9));
        let axes = [self.way(1., 0., 0.), self.way(0., 1., 0.), self.way(0., 0., 1.)];
        let half = |s: V| [axes[0] * (s.0 * 0.5), axes[1] * (s.1 * 0.5), axes[2] * (s.2 * 0.5)];
        let world: Vec<(V, [V; 3], u32, f32)> = list.iter().map(|(m, s, c, g)| (self.at(m.0, m.1, m.2), half(*s), *c, *g)).collect();
        for (c, h, ..) in &world {
            let r = h[0].abs() + h[1].abs() + h[2].abs();
            (low, high) = (least(low, *c - r), most(high, *c + r));
        }
        self.b.round((low + high) * 0.5, high - low, skin, |batch| {
            for (c, h, tint, gloss) in world {
                batch.color(tint, gloss);
                faces(batch, c, h);
            }
        });
    }
    /// Any smooth shape: `f` gives a point for each `s` and `t` from 0 to 1. `cuts` says into
    /// how many flat pieces it is divided, `lit` how many of them share one patch of light. Seen
    /// from the side where `t` runs to the left of `s`. With a `back` it is a skin of that
    /// thickness and can be seen from behind, too.
    pub fn loft(&mut self, paint: Paint, cuts: (usize, usize), lit: (usize, usize), back: f32, f: &dyn Fn(f32, f32) -> V) {
        let (ns, nt) = cuts;
        let point = |i: f32, j: f32| {
            let p = f(i / ns as f32, j / nt as f32);
            self.at(p.0, p.1, p.2)
        };
        let slope = |i: usize, j: usize| {
            let (i, j) = (i as f32, j as f32);
            let e = 0.35;
            let (a, b) = ((i - e).max(0.), (i + e).min(ns as f32));
            let (c, d) = ((j - e).max(0.), (j + e).min(nt as f32));
            cross(point(b, j) - point(a, j), point(i, d) - point(i, c)).unit()
        };
        let grid: Vec<(V, V)> = (0..=ns).flat_map(|i| (0..=nt).map(move |j| (i, j))).map(|(i, j)| (point(i as f32, j as f32), slope(i, j))).collect();
        let at = |i: usize, j: usize| grid[i * (nt + 1) + j];
        let (ls, lt) = (lit.0.max(1), lit.1.max(1));
        for i0 in (0..ns).step_by(ls) {
            for j0 in (0..nt).step_by(lt) {
                let (i1, j1) = ((i0 + ls).min(ns), (j0 + lt).min(nt));
                let all: Vec<(V, V)> = (i0..=i1).flat_map(|i| (j0..=j1).map(move |j| (i, j))).map(|(i, j)| at(i, j)).collect();
                let n = all.iter().fold(O, |s, q| s + q.1).unit();
                let first = at(i1, j0).0 - at(i0, j0).0 + at(i1, j1).0 - at(i0, j1).0;
                let mut u = first - n * first.dot(n);
                if u.len() < 1e-4 {
                    u = cross(n, if n.1.abs() < 0.9 { Y } else { X });
                }
                let u = u.unit();
                let v = cross(n, u);
                // The rectangle around all of it, in the plane it faces.
                let c = all[0].0;
                let (mut a, mut b) = ([1e9f32; 3], [-1e9f32; 3]);
                for (q, _) in &all {
                    for (k, e) in [u, v, n].into_iter().enumerate() {
                        a[k] = a[k].min((*q - c).dot(e));
                        b[k] = b[k].max((*q - c).dot(e));
                    }
                }
                let corner = c + u * a[0] + v * a[1] + n * b[2];
                let (low, high) = all.iter().fold((V(1e9, 1e9, 1e9), V(-1e9, -1e9, -1e9)), |(l, h), q| (least(l, q.0), most(h, q.0)));
                let mid = (low + high) * 0.5;
                for side in 0..1 + (back > 0.) as usize {
                    let (way, out) = if side == 0 { (n, 0.) } else { (n * -1., back) };
                    let shade = shelter(mid + way * 0.15);
                    let cell = self.b.cell(mid, low, high);
                    let first = cell.batch.count();
                    cell.batch.tex(paint.0, shade, 0.);
                    cell.batch.color(paint.1, paint.2);
                    for i in i0..i1 {
                        for j in j0..j1 {
                            for (i, j) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                                let (p, q) = at(i, j);
                                emit(&mut cell.batch, p - q * out, if side == 0 { q } else { q * -1. });
                            }
                        }
                    }
                    if takes_light(paint.0) {
                        let from = if side == 0 { corner } else { corner - n * (b[2] - a[2] + back) };
                        let shape = bake::Shape::Flat { p: from, u: u * (b[0] - a[0]).max(0.01), v: v * (b[1] - a[1]).max(0.01), n: way, step: bake::spacing(shade) };
                        cell.patches.push(bake::Patch { first, count: cell.batch.count() - first, shape });
                    }
                }
            }
        }
    }
    /// A hose or a cable through a row of points, always round and without kinks. Where it runs
    /// straight it is one long piece, in a bend as many as the eye needs.
    pub fn hose(&mut self, points: &[V], r: f32, paint: Paint) {
        let long: f32 = points.windows(2).map(|p| (p[1] - p[0]).len()).sum();
        let n = ((long / (r * 3.5).clamp(0.02, 0.06)) as usize).clamp(4 * (points.len() - 1), 26 * (points.len() - 1));
        let sides = if r < 0.005 { 4 } else if r < 0.011 { 6 } else if r < 0.045 { 9 } else { 16 };
        let all: Vec<V> = (0..=n)
            .map(|i| through(points, i as f32 / n as f32 * (points.len() - 1) as f32))
            .map(|p| self.at(p.0, p.1, p.2))
            .collect();
        let spine = if r < 0.007 { straighten(&all, 0.0008 + r * 0.3, 0.88) } else { straighten(&all, 0.0004 + r * 0.10, 0.94) };
        // Which way is outwards, handed on from ring to ring, so that nothing gets twisted.
        let mut x = V(0., 0., 0.);
        let rings: Vec<(V, V, V)> = (0..spine.len())
            .map(|i| {
                let d = (spine[(i + 1).min(spine.len() - 1)] - spine[i.saturating_sub(1)]).unit();
                x = if i == 0 { cross(d, if d.1.abs() < 0.92 { Y } else { X }) } else { x - d * x.dot(d) }.unit();
                (spine[i], x, cross(d, x))
            })
            .collect();
        let round = |batch: &mut Batch, from: usize, to: usize| {
            let out = |i: usize, k: usize| {
                let (_, x, y) = rings[i];
                let a = (k % sides) as f32 * TAU / sides as f32;
                x * a.cos() + y * a.sin()
            };
            batch.color(paint.1, paint.2);
            for i in from..to {
                for k in 0..sides {
                    for (i, k) in [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)] {
                        let n = out(i, k);
                        emit(batch, rings[i].0 + n * r, n);
                    }
                }
            }
        };
        // A long one gets its light in several parts.
        let mut from = 0;
        while from + 1 < rings.len() {
            let mut to = from + 1;
            let mut long = (rings[to].0 - rings[from].0).len();
            while to + 1 < rings.len() && long < 0.5 {
                to += 1;
                long += (rings[to].0 - rings[to - 1].0).len();
            }
            let (low, high) = rings[from..=to].iter().fold((V(1e9, 1e9, 1e9), V(-1e9, -1e9, -1e9)), |(l, h), q| (least(l, q.0), most(h, q.0)));
            self.b.round((low + high) * 0.5, high - low + V(r, r, r) * 2., paint.0, |batch| round(batch, from, to));
            from = to;
        }
    }
    /// A thin rod with flat ends. Costs a quarter of one from the carpenter's bench, which is
    /// round at its edges, too.
    pub fn pin(&mut self, a: V, b: V, r: f32, paint: Paint) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        let sides = if r < 0.007 { 6 } else if r < 0.014 { 8 } else { 12 };
        self.b.round((p + q) * 0.5, (q - p).abs() + V(r, r, r) * 2., paint.0, |batch| {
            batch.color(paint.1, paint.2);
            stick(batch, p, q, (r, r), sides, true, true);
        });
    }
    /// A band around something round, from `a` to `b`: a cable tie, a clamp, a rubber sleeve.
    pub fn cuff(&mut self, a: V, b: V, r: f32, paint: Paint) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        self.b.round((p + q) * 0.5, (q - p).abs() + V(r, r, r) * 2., paint.0, |batch| {
            batch.color(paint.1, paint.2);
            stick(batch, p, q, (r, r), 10, false, false);
        });
    }
    /// The same cushion as from the carpenter's bench, but only as finely divided as its size
    /// calls for.
    pub fn pillow(&mut self, mid: V, size: V, paint: Paint) {
        let c = self.at(mid.0, mid.1, mid.2);
        let (right, up, front) = (self.way(1., 0., 0.), self.way(0., 1., 0.), self.way(0., 0., 1.));
        let h = size * 0.5;
        let reach = right.abs() * size.0 + up.abs() * size.1 + front.abs() * size.2;
        let (rows, sides) = if size.0.max(size.2) > 0.4 { (8, 20) } else { (6, 16) };
        let press = |x: f32| x.signum() * x.abs().powf(0.36);
        self.b.round(c, reach, paint.0, |batch| {
            batch.color(paint.1, paint.2);
            let point = |i: usize, k: usize| {
                let (a, e) = ((k % sides) as f32 * TAU / sides as f32, i as f32 * PI / rows as f32 - PI * 0.5);
                let (x, y, z) = (e.cos() * a.cos(), e.sin(), e.cos() * a.sin());
                let q = V(press(x) * h.0, press(y) * h.1, press(z) * h.2);
                // Flat above and below, round at the edges.
                let n = V(x.signum() * x.abs().powf(1.6) / h.0, y.signum() * y.abs().powf(1.2) / h.1, z.signum() * z.abs().powf(1.6) / h.2).unit();
                (c + right * q.0 + up * q.1 + front * q.2, (right * n.0 + up * n.1 + front * n.2).unit())
            };
            for i in 0..rows {
                for k in 0..sides {
                    for (i, k) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] {
                        let (p, n) = point(i, k);
                        emit(batch, p, n);
                    }
                }
            }
        });
    }
    /// A plain box that keeps the light out like a real one.
    pub fn hulk(&mut self, mid: V, size: V, paint: Paint) {
        let (a, b) = (self.at(mid.0 - size.0 * 0.5, mid.1 - size.1 * 0.5, mid.2 - size.2 * 0.5), self.at(mid.0 + size.0 * 0.5, mid.1 + size.1 * 0.5, mid.2 + size.2 * 0.5));
        self.b.solids_for_light.push(bake::Solid::new(least(a, b), most(a, b), paint));
        self.block(mid, size, paint);
    }
    /// A ring in the plane of `x` and `y` around `mid`: rims, wheels, hooks. As fine as its size
    /// calls for.
    pub fn hoop(&mut self, mid: V, (x, y): (V, V), r: f32, thick: f32, paint: Paint) {
        let (p, x, y) = (self.at(mid.0, mid.1, mid.2), self.way(x.0, x.1, x.2), self.way(y.0, y.1, y.2));
        let n = ((r * 160.) as usize).clamp(8, 28);
        let sides = if thick < 0.004 { 4 } else { 6 };
        let z = cross(x, y).unit();
        self.b.round(p, V(r + thick, r + thick, r + thick) * 2., paint.0, |batch| {
            batch.color(paint.1, paint.2);
            let point = |i: usize, k: usize| {
                let (a, e) = ((i % n) as f32 * TAU / n as f32, (k % sides) as f32 * TAU / sides as f32);
                let out = x * a.cos() + y * a.sin();
                let normal = out * e.cos() + z * e.sin();
                (p + out * r + normal * thick, normal)
            };
            for i in 0..n {
                for k in 0..sides {
                    for (i, k) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] {
                        let (at, normal) = point(i, k);
                        emit(batch, at, normal);
                    }
                }
            }
        });
    }
    /// A handle made of a bar on two feet. `out` is how far it stands away from the front.
    pub fn bar(&mut self, a: V, b: V, out: V, r: f32, paint: Paint) {
        let d = (b - a).unit() * (r * 2.5);
        self.hose(&[a, a + out * 0.8 + d * 0.12, a + out + d, (a + b) * 0.5 + out, b + out - d, b + out * 0.8 - d * 0.12, b], r, paint);
    }
    /// A wheel under something that is pushed around: `foot` is where it touches the floor.
    pub fn castor(&mut self, foot: V, r: f32, turn: f32) {
        let mut k = self.part(foot, turn, 0.);
        k.drum(V(-0.012, r, -0.02), V(0.012, r, -0.02), (r, r), RUBBER, 14);
        k.drum(V(-0.014, r, -0.02), V(0.014, r, -0.02), (r * 0.45, r * 0.45), ZINC, 10);
        k.blocks(prints::SMOOTH, &[
            (V(-0.018, r * 1.35, -0.008), V(0.003, r * 1.5, r * 1.1), 0x6d7376, 2.6),
            (V(0.018, r * 1.35, -0.008), V(0.003, r * 1.5, r * 1.1), 0x6d7376, 2.6),
            (V(0., r * 2.1, 0.), V(0.044, 0.006, 0.05), 0x6d7376, 2.6),
        ]);
    }
    /// Four of them at the corners of something `w` wide and `d` deep.
    pub fn castors(&mut self, w: f32, d: f32, r: f32) {
        for (i, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)].into_iter().enumerate() {
            let turn = self.dice(400 + i as i32) * 360.;
            self.castor(V(x * (w * 0.5 - 0.04), 0., z * (d * 0.5 - 0.04)), r, turn);
        }
    }
    /// A picture bent around something round that stands on `foot`. Angles in degrees, 0 is the
    /// front.
    pub fn wrap(&mut self, print: Print, foot: V, r: f32, (low, high): (f32, f32), (from, to): (f32, f32), cuts: usize) {
        for i in 0..cuts {
            let a = |k: usize| (from + (to - from) * k as f32 / cuts as f32).to_radians();
            let p = |k: usize, h: f32| foot + V(a(k).sin() * r, h, a(k).cos() * r);
            let (x, y) = (p(i, low), p(i + 1, low));
            let part = print.part(i as f32 / cuts as f32, 0., 1. / cuts as f32, 1.);
            self.stick(part, (x + y) * 0.5 + Y * ((high - low) * 0.5), (y - x, Y * (high - low)), 0xffffff, 1.);
        }
    }
    /// A small lamp on a front panel.
    pub fn led(&mut self, mid: V, size: f32, color: u32) {
        self.block(mid, V(size, size, size * 0.6), Paint(GLOW, color, 1.));
    }
    /// A bottle, by its number: brown glass, white plastic, a blue cap, all half used.
    pub fn bottle(&mut self, foot: V, which: usize) {
        let k = which % 6;
        let (r, h, neck) = [(0.044, 0.20, 0.016), (0.036, 0.16, 0.02), (0.052, 0.23, 0.02), (0.030, 0.12, 0.013), (0.047, 0.17, 0.034), (0.034, 0.185, 0.012)][k];
        let body = [plain(0x2c1608, 0.12), plain(0x9b9d98, 0.6), plain(0x23120a, 0.12), plain(0x3d4a4c, 0.10), plain(0x8f938c, 0.55), plain(0x1c2a3a, 0.14)][k];
        let cap = [0x1b1d1f, 0x24496b, 0x8a2f22, 0x1b1d1f, 0x6d7271, 0xa2a49e][(which / 6 + k) % 6];
        let turn = self.dice(which as i32 * 3 + 11) * 70. - 35.;
        let wide = h - neck * 1.9 - 0.012;
        self.lathe(foot, &[(r * 0.86, 0.), (r, r * 0.14), (r, wide - r * 0.55), (r * 0.80, wide - r * 0.16), (neck, wide + 0.004), (neck, h - 0.018)], body, 10);
        self.lathe(foot + Y * (h - 0.022), &[(neck * 1.30, 0.), (neck * 1.32, 0.019), (neck * 1.12, 0.022), (0., 0.022)], plain(cap, 0.7), 10);
        let label = BOTTLES.cell(which, 8, 1);
        let tall = (wide - r * 0.8).min(0.105);
        self.wrap(label, foot, r + 0.0006, (r * 0.22, r * 0.22 + tall), (turn - 52., turn + 52.), 4);
    }
    /// Clear glass with something in it: 0 a conical flask, 1 a beaker, 2 a tall cylinder, 3 a
    /// round flask on a cork ring. `fill` from 0 to 1.
    pub fn flask(&mut self, foot: V, which: usize, fill: f32, tint: u32) {
        let shape: &[(f32, f32)] = match which % 4 {
            0 => &[(0.036, 0.), (0.043, 0.006), (0.041, 0.018), (0.014, 0.088), (0.013, 0.118), (0.017, 0.122)],
            1 => &[(0.033, 0.), (0.036, 0.004), (0.036, 0.088), (0.040, 0.094)],
            2 => &[(0.030, 0.), (0.030, 0.005), (0.014, 0.012), (0.014, 0.205), (0.018, 0.211)],
            _ => &[(0.012, 0.010), (0.036, 0.022), (0.050, 0.055), (0.038, 0.090), (0.014, 0.108), (0.013, 0.150), (0.017, 0.153)],
        };
        if which % 4 == 3 {
            self.hoop(foot + Y * 0.009, (X, Z), 0.030, 0.009, plain(0x6a4a2c, 1.));
        }
        self.blown(foot, shape, 14);
        let top = shape[shape.len() - 1].1 * fill;
        if fill > 0.05 {
            // The liquid follows the glass up to its own level.
            let mut inside: Vec<(f32, f32)> = shape.iter().filter(|q| q.1 < top).map(|q| (q.0 * 0.93, q.1 + 0.002)).collect();
            let next = shape.iter().position(|q| q.1 >= top).unwrap_or(shape.len() - 1).max(1);
            let (a, b) = (shape[next - 1], shape[next]);
            let r = a.0 + (b.0 - a.0) * ((top - a.1) / (b.1 - a.1).max(1e-4)).clamp(0., 1.);
            inside.extend([(r * 0.93, top), (0., top)]);
            self.lathe(foot, &inside, plain(tint, 0.10), 12);
        }
    }
    /// A rack with `n` by `m` glass tubes. A few are missing. `glow` for memories that
    /// are still fresh.
    pub fn vials(&mut self, foot: V, (n, m): (usize, usize), turn: f32, glow: bool) {
        let seed = (foot.0 * 91. + foot.1 * 37. + foot.2 * 53.) as i32;
        let gap = 0.021;
        let (w, d) = (n as f32 * gap + 0.012, m as f32 * gap + 0.012);
        let mut k = self.part(foot, turn, 0.);
        let tint = [0x8d918e, 0x3a5368, 0x6f3430, 0x83836f][seed.unsigned_abs() as usize % 4];
        k.blocks(prints::SMOOTH, &[
            (V(0., 0.005, 0.), V(w, 0.008, d), tint, 0.6),
            (V(0., 0.040, 0.), V(w, 0.005, d), tint, 0.6),
            (V(-w * 0.5 + 0.003, 0.022, 0.), V(0.006, 0.044, d), tint, 0.6),
            (V(w * 0.5 - 0.003, 0.022, 0.), V(0.006, 0.044, d), tint, 0.6),
        ]);
        let caps = [0x7e2a26, 0x2d5a86, 0xa9a294, 0x5b4a86, 0x2f6b52, 0xa87f2c];
        // Of those inside the rack one only sees the caps.
        let there: Vec<(V, u32, bool)> = (0..n * m)
            .filter(|i| k.dice(seed + *i as i32) < 0.86)
            .map(|i| {
                let c = caps[(seed + (i / n) as i32 + (k.dice(seed + i as i32 + 70) < 0.12) as i32).rem_euclid(6) as usize];
                let edge = i % n == 0 || i % n == n - 1 || i / n == 0 || i / n == m - 1;
                (V((i % n) as f32 * gap - (n - 1) as f32 * gap * 0.5, 0.009, (i / n) as f32 * gap - (m - 1) as f32 * gap * 0.5), c, edge)
            })
            .collect();
        let foot = k.at(0., 0., 0.);
        let spots: Vec<(V, u32, bool)> = there.iter().map(|(p, c, edge)| (k.at(p.0, p.1, p.2), *c, *edge)).collect();
        let size = V(w.max(d), 0.09, w.max(d));
        k.b.round(foot + Y * 0.045, size, prints::SMOOTH, |batch| {
            for (p, c, edge) in &spots {
                if *edge {
                    batch.color(0x55666a, 0.12);
                    stick(batch, *p, *p + Y * 0.058, (0.0068, 0.0068), 6, false, false);
                }
                batch.color(*c, 0.6);
                stick(batch, *p + Y * 0.056, *p + Y * 0.070, (0.0084, 0.0080), 6, false, true);
            }
        });
        if glow {
            k.b.round(foot + Y * 0.045, size, GLOW, |batch| {
                for (i, (p, ..)) in spots.iter().enumerate().filter(|(i, s)| s.2 && i % 3 != 1) {
                    let c = [0x3fa9c9, 0x3fa9c9, 0x8a62c9, 0xc98a3f][(i * 7 + seed.unsigned_abs() as usize) % 4];
                    batch.color(c, 1.);
                    stick(batch, *p + Y * 0.012, *p + Y * (0.028 + 0.02 * chance(i as u32 + 5)), (0.0071, 0.0071), 6, false, false);
                }
            });
        }
    }
    /// A strap that lies over something, from `a` over `top` to `b`: a band of cloth with a
    /// buckle. `side` is the direction of its width.
    pub fn strap(&mut self, a: V, top: V, b: V, side: V, wide: f32, tint: u32) {
        let w = side.unit() * wide;
        self.loft(plain(tint, 1.5), (14, 1), (7, 1), 0.003, &|s, t| {
            let q = 1. - s;
            // Tighter than a curve of three points: it lies flat on top.
            let p = a * (q * q * q * q) + top * (1. - q * q * q * q - s * s * s * s) + b * (s * s * s * s);
            p + w * (0.5 - t)
        });
        let m = top + (a - top) * 0.10;
        let up = cross(b - a, w).unit() * if cross(b - a, w).1 < 0. { -1. } else { 1. };
        let along = (b - a).unit();
        let mid = m + up * 0.006;
        for (off, long) in [(-0.024, wide * 1.25), (0.024, wide * 1.25)] {
            let c = mid + along * off;
            self.pin(c - side.unit() * (long * 0.5), c + side.unit() * (long * 0.5), 0.0035, BRUSHED);
        }
        for s in [-1., 1.] {
            let c = mid + side.unit() * (s * wide * 0.62);
            self.pin(c - along * 0.024, c + along * 0.024, 0.0035, BRUSHED);
        }
    }
    /// A bag that drips: hangs from `hook`.
    pub fn drip(&mut self, hook: V, tint: u32) {
        let c = hook - Y * 0.15;
        self.loft(plain(tint, 0.18), (10, 8), (5, 4), 0.004, &|s, t| {
            let (x, y) = (s * 2. - 1., t * 2. - 1.);
            let full = (1. - x.abs().powf(3.)).max(0.) * (1. - y.abs().powf(4.)).max(0.) * (0.7 - 0.5 * y);
            c + V(x * 0.055, y * 0.115, 0.004 + full * 0.026)
        });
        self.loft(plain(tint, 0.18), (10, 8), (5, 4), 0., &|s, t| {
            let (x, y) = (1. - s * 2., t * 2. - 1.);
            let full = (1. - x.abs().powf(3.)).max(0.) * (1. - y.abs().powf(4.)).max(0.) * (0.7 - 0.5 * y);
            c + V(x * 0.055, y * 0.115, -0.004 - full * 0.026)
        });
        self.stick(BOTTLES.cell((hook.0 * 7.) as usize, 8, 1), c + V(0., 0.02, 0.031), (X * 0.05, Y * 0.085), 0xc8ccc8, 1.);
        self.pin(hook - Y * 0.04, hook, 0.002, CHROME);
        self.drum(hook - Y * 0.33, hook - Y * 0.265, (0.008, 0.011), plain(0x8d9794, 0.2), 8);
    }
}

/// A piece of furniture that only one storey knows how to draw.
pub(super) fn bench<'a>(b: &'a mut Builder, unit: &level::plans::gear::Unit) -> Bench<'a> {
    Bench::new(b, unit.at, unit.turn as f32 * 90.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cabinet_between_two_walls_leaves_no_hole_in_the_wall_behind_it() {
        let solid = |x: (f32, f32)| Block { p: V((x.0 + x.1) * 0.5, 0.6, 0.3), h: V((x.1 - x.0) * 0.5, 0.7, 0.3), kind: Kind::Concrete };
        let count = |around: &[Block]| {
            let mut b = Builder::new(around);
            b.face(O, X * 1.2, Y * 1.2, Z, &|_, _| IRON);
            b.cells.values().map(|cell| cell.patches.len()).sum::<usize>()
        };
        let open = count(&[]);
        assert!(open > 0);
        let niche = [solid((-0.1, 0.05)), solid((0.35, 0.85)), solid((1.15, 1.3))];
        assert_eq!(count(&niche), open);
        // What nobody can see is still left out.
        assert_eq!(count(&[solid((-0.1, 1.3))]), 0);
    }
}

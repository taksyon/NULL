//! What runs along bare walls: conduits, water pipes, loose cable, and the boxes
//! they end in.
//!
//! There is no list of places. This file walks along every wall of the service
//! rooms, the cellars and Lethe House at the height where electricians work, and
//! notes where the wall is free: something solid behind, nothing in front, no door,
//! poster, sign or shelf. Every stretch that is long enough gets its pipes, and here
//! and there one that comes down to a box. So nothing hangs in the air when a wall
//! moves, and nothing covers what the player should read.
use super::*;
use fittings::{skin::*, storey, Builder, Paint};
use std::collections::BTreeMap;

/// Distance between two looks at the wall.
const STEP: f32 = 0.1;
/// Shorter stretches stay empty.
const SHORT: f32 = 1.8;

/// One side of one wall.
pub(super) struct Face<'a> {
    /// Out of the wall, and along it.
    pub n: V,
    pub u: V,
    /// Where the surface is, measured along `n`.
    pub at: f32,
    /// Floor of the storey.
    pub y: f32,
    /// What is behind the surface, and what is in front of it.
    back: Vec<&'a Block>,
    front: Vec<Block>,
    /// The part of `front` that was hung up since.
    taken: Vec<Block>,
}
impl<'a> Face<'a> {
    fn new(l: &'a Level, (x, front, at, k): Key, (from, to): (f32, f32), busy: &[Block]) -> Self {
        let (axis, u) = if x { (X, Z) } else { (Z, X) };
        let sign = if front { 1. } else { -1. };
        let n = axis * sign;
        let (at, y) = (at as f32 / 100. * sign, levels()[k]);
        // Only what is close to this surface has to be asked later.
        let mid = u * ((from + to) * 0.5) + n * (at + 0.09) + Y * (y + 1.9);
        let zone = Block { p: mid, h: u * ((to - from) * 0.5) + axis * 0.08 + Y * 1.9, kind: Kind::City };
        let things = l.things.iter().map(|t| t.bounds()).chain(busy.iter().copied());
        let lamps = l.lamps.iter().map(|q| Block { p: q.p, h: V(0.3, 0.3, 0.3), kind: Kind::City });
        Face {
            n,
            u,
            at,
            y,
            back: l.w.iter().filter(|s| wall(s) && s.holds(V(0., s.p.1, 0.) + u * s.p.dot(u) + n * (at - 0.04))).collect(),
            front: l.built().iter().copied().chain(things).chain(lamps).filter(|s| s.overlaps(zone)).collect(),
            taken: Vec::new(),
        }
    }
    /// The point `t` metres along, `h` above the floor and `out` in front.
    pub fn point(&self, t: f32, h: f32, out: f32) -> V {
        self.u * t + self.n * (self.at + out) + Y * (self.y + h)
    }
    /// The direction to the right for somebody who looks at the wall.
    pub fn right(&self) -> V {
        cross(Y, self.n)
    }
    /// From now on something is in this place.
    pub fn take(&mut self, (t, h): (f32, f32), (wide, tall): (f32, f32)) {
        let half = self.u.abs() * (wide * 0.5) + self.n.abs() * 0.05 + Y * (tall * 0.5);
        let place = Block { p: self.point(t, h, 0.), h: half, kind: Kind::City };
        self.front.push(place);
        self.taken.push(place);
    }
    /// All stretches of bare wall between two places that are longer than `short`, in a band
    /// around the height `h`.
    pub fn free(&self, (from, to): (f32, f32), (h, tall): (f32, f32), short: f32, wanted: &impl Fn(V) -> bool) -> Vec<(f32, f32)> {
        let mut found = Vec::new();
        let mut start = None;
        let count = ((to - from) / STEP) as i32;
        for i in 0..=count + 1 {
            let t = from + i as f32 * STEP;
            let free = i <= count && self.bare(t, h, (STEP, tall)) && wanted(self.point(t, h, 0.3));
            match (free, start) {
                (true, None) => start = Some(t),
                (false, Some(s)) => {
                    if t - STEP - s > short {
                        found.push((s, t - STEP));
                    }
                    start = None;
                }
                _ => {}
            }
        }
        found
    }
    /// Is there bare wall in a patch this wide and high around a point?
    pub fn bare(&self, t: f32, h: f32, (wide, tall): (f32, f32)) -> bool {
        let free = |b: &Block| {
            let d = b.p - self.point(t, h, 0.);
            d.dot(self.u).abs() > b.h.dot(self.u.abs()) + wide * 0.5 || d.1.abs() > b.h.1 + tall * 0.5
        };
        let solid = |s: f32, v: f32| {
            let q = self.point(t + s * wide * 0.5, h + v * tall * 0.5, -0.04);
            self.back.iter().any(|b| b.holds(q))
        };
        solid(-1., -1.) && solid(1., -1.) && solid(-1., 1.) && solid(1., 1.) && self.front.iter().all(free)
    }
}

/// Which walls get anything, how likely, and how high above the floor.
fn taste(p: V) -> Option<(f32, f32)> {
    let level = storey(p.1);
    if crate::homes::inside(p) {
        return Some((0.85, 2.42));
    }
    match level {
        -1 => Some((0.95, 2.75)),
        0 => Some((0.55, 2.62)),
        1 | 3 => Some((0.6, 2.62)),
        2 => Some((0.35, 2.7)),
        // Gardens and the Director's flat: whoever pays for wood hides the wires.
        _ => None,
    }
}

/// A surface: across x or z, its front or its back, where it is in centimetres, the storey.
type Key = (bool, bool, i32, usize);

/// Floors of the tower, then those of the houses around the start, whose storeys are lower.
fn levels() -> Vec<f32> {
    [UNDER].into_iter().chain(FLOOR).chain([0., 4.]).collect()
}
/// Does a building at this place have the floor with this number?
fn has(p: V, k: usize) -> bool {
    let low = FLOOR.len() + 1;
    match (p.0 > 43., p.2 > -21.) {
        (true, _) => k == low || (2..low).contains(&k),
        (_, true) => k >= low,
        _ => k < low,
    }
}
fn wall(s: &Block) -> bool {
    matches!(s.kind, Kind::Concrete | Kind::Panel | Kind::Brick | Kind::Tile) && s.h.1 > 0.12 && s.h.0.max(s.h.2) > 0.4
}
/// Every wall surface that covers the heights from `low` to `high` above a floor, with its
/// extent. A map that keeps its order, so that the result is the same every time.
fn surfaces(l: &Level, low: f32, high: f32) -> BTreeMap<Key, (f32, f32)> {
    let mut faces: BTreeMap<Key, (f32, f32)> = BTreeMap::new();
    for s in l.w.iter().filter(|s| wall(s)) {
        for (k, y) in levels().iter().enumerate() {
            if s.p.1 - s.h.1 > y + low || s.top() < y + high || !has(s.p, k) {
                continue;
            }
            for (x, n, u) in [(true, X, Z), (false, Z, X)] {
                for front in [false, true] {
                    let at = s.p.dot(n) + s.h.dot(n) * if front { 1. } else { -1. };
                    let (mid, half) = (s.p.dot(u), s.h.dot(u));
                    let e = faces.entry((x, front, (at * 100.).round() as i32, k)).or_insert((1e9, -1e9));
                    *e = (e.0.min(mid - half), e.1.max(mid + half));
                }
            }
        }
    }
    faces
}

pub(super) fn run(b: &mut Builder, l: &Level) {
    let mut busy = std::mem::take(&mut b.busy);
    for (key, span) in surfaces(l, 2.4, 2.8) {
        let mut face = Face::new(l, key, span, &busy);
        let high = taste(face.point((span.0 + span.1) * 0.5, 2.6, 0.3)).map_or(2.6, |(_, h)| h);
        let wanted = |p: V| taste(p).is_some_and(|(_, h)| h == high) && l.zones.iter().find(|z| z.holds(p)).is_some_and(|z| z.open < 0.5);
        for (from, to) in face.free(span, (high, 0.34), SHORT, &wanted) {
            stretch(b, &mut face, from + 0.12, to - 0.12);
        }
        busy.append(&mut face.taken);
    }
    // Lower down there are more walls: many end below the height of the pipes.
    for (key, span) in surfaces(l, 0.3, 1.9) {
        fixings::dress(b, &mut Face::new(l, key, span, &busy), l, span);
    }
}

/// A straight piece of pipe, cut up so that every part is lit by what is near it.
fn line(b: &mut Builder, from: V, to: V, r: f32, tint: u32) {
    let parts = ((to - from).len() / 3.5).ceil().max(1.);
    for i in 0..parts as i32 {
        let (p, q) = (from + (to - from) * (i as f32 / parts), from + (to - from) * ((i + 1) as f32 / parts));
        let size = (q - p).abs() + V(r, r, r) * 2.;
        b.round((p + q) * 0.5, size, PLATE, |batch| tube(batch, p, q, r, r, tint, 9));
    }
}

const IRON: Paint = Paint(PLATE, 0x2c3136, 1.);

/// Fill one free stretch of wall from `from` to `to`.
fn stretch(b: &mut Builder, f: &mut Face, from: f32, to: f32) {
    let seed = (from * 41. + f.at * 173. + f.y * 7. + f.n.0 * 11. + f.n.2 * 29.) as i32;
    let r = |i: i32| rand(seed + i * 7);
    let p = f.point((from + to) * 0.5, 2.6, 0.3);
    let Some((chance, high)) = taste(p) else { return };
    if r(0) > chance {
        return;
    }
    let level = storey(p.1);
    let home = crate::homes::inside(p);
    let deep = level < 0;
    // --- along the wall ---
    let lines = 1 + (r(1) * if deep || home { 2.99 } else { 1.99 }) as i32;
    let tints = if deep || home { [0x5a4637, 0x3d4349, 0x4a3a30] } else { [0x4b5258, 0x3a4046, 0x565046] };
    let mut offsets = Vec::new();
    for i in 0..lines {
        let thick = if i == 0 && (deep || home) && r(2) > 0.5 { 0.042 } else { 0.017 };
        let h = high + 0.11 - i as f32 * 0.075;
        line(b, f.point(from, h, 0.02 + thick), f.point(to, h, 0.02 + thick), thick, tints[(i as usize + (r(3) * 3.) as usize) % 3]);
        offsets.push((h, thick));
    }
    // Clamps hold all of them.
    let clamps = ((to - from) / 1.35).ceil() as i32;
    for i in 0..=clamps {
        let t = from + 0.05 + (to - from - 0.1) * i as f32 / clamps as f32;
        let (top, low) = (offsets[0].0 + offsets[0].1 + 0.012, offsets[lines as usize - 1].0 - 0.03);
        let deep = offsets[0].1 * 2. + 0.028;
        let (a, c) = (f.point(t - 0.014, low, 0.), f.point(t + 0.014, top, deep));
        b.slab(V(a.0.min(c.0), a.1, a.2.min(c.2)), V(a.0.max(c.0), c.1, a.2.max(c.2)), IRON);
    }
    // Somebody was too lazy for clamps: cable that sags from one to the next.
    if (deep || home) && r(4) > 0.35 {
        let color = [0x14171a, 0x331c18, 0x1a262a][(r(5) * 3.) as usize];
        for i in 0..clamps {
            let (s, e) = (from + (to - from) * i as f32 / clamps as f32, from + (to - from) * (i + 1) as f32 / clamps as f32);
            let sag = 0.07 + 0.16 * r(20 + i);
            let at = |k: i32| {
                let q = k as f32 / 5.;
                f.point(s + (e - s) * q, high - 0.10 - sag * 4. * q * (1. - q), 0.026)
            };
            for k in 0..5 {
                let (p, q) = (at(k), at(k + 1));
                b.round((p + q) * 0.5, (q - p).abs() + V(0.02, 0.02, 0.02), LEATHER, |batch| tube(batch, p, q, 0.010, 0.010, color, 6));
            }
        }
    }
    // --- down to a box, every few metres ---
    let mut t = from + 0.5 + 1.6 * r(6);
    let mut i = 30;
    while t < to - 0.3 {
        i += 5;
        let kind = (r(i) * 6.) as i32;
        // Middle of the box above the floor, its size, and the air it needs below.
        let (h, wide, tall) = match kind {
            0 | 1 => (1.42, 0.30, 0.42),
            2 => (1.15, 0.20, 0.28),
            3 => (0.45, 0.16, 0.12),
            4 => (1.9, 0.56, 0.36),
            _ => (1.5, 0.24, 0.24),
        };
        let shaft = (0..20).all(|k| {
            let q = h + (high - 0.3 - h) * k as f32 / 19.;
            f.bare(t, q, (0.10, 0.1))
        });
        if shaft && f.bare(t, h, (wide + 0.1, tall + 0.1)) {
            let (top, r0) = (offsets[lines as usize - 1].0, 0.013);
            line(b, f.point(t, h + tall * 0.5 - 0.01, 0.034), f.point(t, top, 0.034), r0, tints[1]);
            for q in [h + tall * 0.5 + 0.12, top - 0.14] {
                b.brick(f.point(t, q, 0.02), f.u.abs() * 0.06 + f.n.abs() * 0.04 + Y * 0.022, IRON);
            }
            boxes(b, f, kind, t, h, (wide, tall), seed + i);
            // The box, what comes out of it below, and the pipe above.
            f.take((t, h - 0.1), (wide + 0.06, tall + 0.5));
            f.take((t, (h + high) * 0.5), (0.08, high - h));
        }
        t += 2.6 + 3.6 * r(i + 1);
    }
}

/// What hangs at the end of a pipe.
fn boxes(b: &mut Builder, f: &Face, kind: i32, t: f32, h: f32, (wide, tall): (f32, f32), seed: i32) {
    let r = |i: i32| rand(seed * 3 + i * 11);
    let size = |w: f32, t: f32, d: f32| f.u.abs() * w + Y * t + f.n.abs() * d;
    let coat = [0x474d54, 0x5b5138, 0x54302a, 0x35483f, 0x3b4654][(r(0) * 5.) as usize];
    match kind {
        // A breaker box: body, a lid that stands proud, a hinge and a lock.
        0..=2 => {
            b.brick(f.point(t, h, 0.05), size(wide, tall, 0.10), Paint(PLATE, coat, 1.05));
            b.brick(f.point(t, h, 0.104), size(wide - 0.035, tall - 0.035, 0.014), Paint(PLATE, coat, 0.95));
            b.brick(f.point(t + wide * 0.36, h, 0.115), size(0.016, 0.05, 0.014), IRON);
            if r(1) > 0.35 {
                // A warning that nobody reads.
                b.brick(f.point(t - wide * 0.08, h + tall * 0.22, 0.112), size(0.085, 0.055, 0.003), Paint(PLASTER, 0x9a7f2c, 1.));
                b.brick(f.point(t - wide * 0.08, h + tall * 0.22, 0.114), size(0.060, 0.010, 0.003), Paint(PLASTER, 0x1c1c1a, 1.));
            }
            if r(2) > 0.45 {
                let lamp = [0x3fe07a, 0xff9a2c, 0xff3b30][(r(3) * 3.) as usize];
                b.brick(f.point(t - wide * 0.34, h - tall * 0.36, 0.113), size(0.013, 0.013, 0.008), Paint(GLOW, lamp, 1.));
            }
            // Out at the bottom and into the wall, or nowhere.
            for (k, s) in [-0.25, 0.05].into_iter().enumerate() {
                if r(4 + k as i32) > 0.4 {
                    let from = f.point(t + wide * s, h - tall * 0.5, 0.045);
                    let to = f.point(t + wide * s, h - tall * 0.5 - 0.16 - 0.4 * r(6 + k as i32), 0.02);
                    b.round((from + to) * 0.5, (to - from).abs() + V(0.02, 0.02, 0.02), LEATHER, |batch| tube(batch, from, to, 0.009, 0.009, 0x15181b, 6));
                }
            }
        }
        // Two sockets low on the wall.
        3 => {
            b.brick(f.point(t, h, 0.03), size(wide, tall, 0.06), Paint(PLASTER, 0x6f6c62, 1.));
            for s in [-0.25, 0.25] {
                b.brick(f.point(t + wide * s, h, 0.061), size(0.05, 0.06, 0.004), IRON);
            }
        }
        // A louvred outlet.
        4 => {
            b.brick(f.point(t, h, 0.022), size(wide, tall, 0.044), Paint(PLATE, 0x3f444a, 1.05));
            for k in 0..6 {
                let q = h - tall * 0.5 + 0.055 + k as f32 * (tall - 0.11) / 5.;
                b.brick(f.point(t, q, 0.052), size(wide - 0.07, 0.022, 0.026), Paint(PLATE, 0x565c62, 1.));
            }
        }
        // A pressure gauge on a valve.
        _ => {
            let (from, to) = (f.point(t, h, 0.02), f.point(t, h, 0.10));
            b.round((from + to) * 0.5, V(0.2, 0.2, 0.2), PLATE, |batch| {
                tube(batch, from, to, 0.085, 0.085, 0x6a5a34, 18);
                tube(batch, f.point(t, h, 0.099), f.point(t, h, 0.102), 0.070, 0.070, 0xb8b29c, 18);
                let a = r(1) * 4. - 2.;
                let tip = f.point(t, h, 0.106) + f.u * (a.sin() * 0.058) + Y * (a.cos() * 0.058);
                tube(batch, f.point(t, h, 0.106), tip, 0.004, 0.002, 0x7a1512, 5);
            });
            b.rod(f.point(t, h - 0.30, 0.035), f.point(t, h - 0.08, 0.035), 0.016, PLATE, 0x5a4637);
            let hub = f.point(t, h - 0.34, 0.035);
            b.rod(hub - f.u * 0.06, hub + f.u * 0.06, 0.014, PLATE, 0x6e2a20);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Most cellars should have something on the wall, the penthouse nothing.
    #[test]
    fn service_rooms_are_wired_and_nice_ones_are_not() {
        assert!(taste(V(0., UNDER + 2.6, -50.)).is_some());
        assert!(taste(V(0., FLOOR[5] + 2.6, -50.)).is_none());
        let l = level();
        let mut b = Builder::new(&l.w);
        run(&mut b, l);
        let n: usize = b.cells.iter().filter(|(k, _)| k.1 == -1).map(|(_, c)| c.patches.len()).sum();
        assert!(n > 500, "{n} pieces in the cellars");
        assert!(b.cells.keys().all(|k| k.1 < 4), "pipes in the penthouse");
    }
}

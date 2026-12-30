//! What covers the flat roofs around the street: sheets of felt with tar over their seams,
//! patches where it leaked, strips where a wall begins, sheet metal along the edges, and what
//! pigeons leave behind.
//!
//! None of it is thicker than a coin, so nobody trips over it and no rule knows about it. The
//! roofs are found by looking up from every solid box: whatever has only the sky above it and
//! is large enough to stand on is one. The hanging decks are steel, and the roof of the
//! headquarters looks after itself.
use super::fittings::{skin::*, Builder, Paint};
use super::*;

/// The flat top of one box.
#[derive(Clone, Copy, Debug)]
struct Roof {
    low: V,
    high: V,
}
/// Everything that could stand on a roof or cover it, by map square of 4 m.
struct Houses<'a>(HashMap<(i32, i32), Vec<&'a Block>>);
impl<'a> Houses<'a> {
    fn new(l: &'a Level) -> Self {
        let mut all: HashMap<_, Vec<_>> = HashMap::new();
        let square = |x: f32| (x / 4.).floor() as i32;
        for s in l.w.iter().filter(|s| s.kind != Kind::City && s.kind != Kind::Rail) {
            for i in square(s.p.0 - s.h.0)..=square(s.p.0 + s.h.0) {
                for j in square(s.p.2 - s.h.2)..=square(s.p.2 + s.h.2) {
                    all.entry((i, j)).or_default().push(s);
                }
            }
        }
        Self(all)
    }
    /// The highest thing at a place on the map. Below ground where there is nothing.
    fn top(&self, x: f32, z: f32) -> f32 {
        let list = self.0.get(&((x / 4.).floor() as i32, (z / 4.).floor() as i32));
        let over = list.into_iter().flatten().filter(|b| (b.p.0 - x).abs() < b.h.0 && (b.p.2 - z).abs() < b.h.2);
        over.map(|b| b.top()).fold(-9., f32::max)
    }
    /// Is this very spot the open top of a house, `y` high?
    fn open(&self, x: f32, z: f32, y: f32) -> bool {
        (self.top(x, z) - y).abs() < 0.03
    }
}
fn roofs(l: &Level, houses: &Houses) -> Vec<Roof> {
    let mut out = Vec::new();
    for s in l.w.iter().filter(|s| matches!(s.kind, Kind::Concrete | Kind::Brick | Kind::Panel | Kind::Steel | Kind::Stack)) {
        let (low, high) = (s.p - s.h, s.p + s.h);
        let deck = s.kind == Kind::Stack && s.h.1 < 0.35;
        let headquarters = high.2 < -33. && low.0 > -19. && high.0 < 19.;
        if deck || headquarters || high.1 < 7.9 || s.h.0.min(s.h.2) < 1.2 {
            continue;
        }
        let (mut n, mut open) = (0, 0);
        for i in 0..12 {
            for j in 0..12 {
                let at = |a: f32, z: f32, k: i32| a + (z - a) * (k as f32 + 0.5) / 12.;
                n += 1;
                open += houses.open(at(low.0, high.0, i), at(low.2, high.2, j), high.1) as i32;
            }
        }
        if open * 5 > n {
            out.push(Roof { low, high });
        }
    }
    out
}
fn chance(i: i32) -> f32 {
    skyline::chance(i.wrapping_add(77_000))
}

pub(super) fn build(b: &mut Builder, l: &Level) {
    let houses = Houses::new(l);
    for (n, r) in roofs(l, &houses).into_iter().enumerate() {
        let seed = n as i32 * 5003;
        felt(b, &houses, &r, seed);
        rims(b, &houses, &r, seed);
        mess(b, &houses, &r, seed);
    }
    upstands(b, l, &houses);
}

/// Sheets a metre wide, laid along the longer side. The joints are never in line.
fn felt(b: &mut Builder, houses: &Houses, r: &Roof, seed: i32) {
    let size = r.high - r.low;
    let (along, across) = if size.0 > size.2 { (X, Z) } else { (Z, X) };
    let (long, wide) = (size.dot(along), size.dot(across));
    let y = r.high.1;
    let foot = V(r.low.0, y, r.low.2);
    let open = |u: f32, v: f32| {
        let p = foot + along * u + across * v;
        houses.open(p.0, p.2, y)
    };
    let strips = wide.ceil() as i32;
    for i in 0..strips {
        let (v0, v1) = (i as f32, (i as f32 + 1.).min(wide));
        let mut u = -4. * chance(seed + i * 31);
        let mut k = 0;
        while u < long {
            let end = u + 3.4 + 2.6 * chance(seed + i * 31 + k * 7 + 1);
            // Cut off where a house stands on it, or a hatch goes down.
            let (mut a, z) = (u.max(0.), end.min(long));
            while a < z {
                let clear = |q: f32| (0..3).all(|j| open(q, v0 + 0.04 + (v1 - v0 - 0.08) * j as f32 * 0.5));
                while a < z && !clear(a + 0.05) {
                    a += 0.1;
                }
                let mut e = a;
                while e < z && clear(e + 0.05) {
                    e += 0.1;
                }
                let e = e.min(z);
                if e - a > 0.25 {
                    sheet(b, foot, (along, across), (a, e), (v0, v1), seed + i * 131 + k * 17);
                }
                a = e + 0.1;
            }
            u = end;
            k += 1;
        }
    }
}
/// One sheet, the tar along two of its sides, and patches of a later year.
fn sheet(b: &mut Builder, foot: V, (along, across): (V, V), (a, e): (f32, f32), (v0, v1): (f32, f32), seed: i32) {
    let r = |k: i32| chance(seed * 3 + k);
    let up = |lift: f32| foot + Y * lift;
    let tint = [0x373a3e, 0x40434a, 0x313437, 0x494948, 0x3d3c3b][(r(0) * 4.99) as usize];
    let lift = 0.0026 + 0.0012 * r(1);
    // Edges that make the normal point up, whichever way the sheet runs.
    let face = |b: &mut Builder, p: V, u: V, v: V, paint: Paint| {
        let (u, v) = if cross(u, v).1 > 0. { (u, v) } else { (v, u) };
        b.face(p, u, v, Y, &|_, _| paint);
    };
    face(b, up(lift) + along * a + across * v0, along * (e - a), across * (v1 - v0), Paint(CONCRETE, tint, 0.9));
    b.fine = true;
    let tar = |b: &mut Builder, p: V, d: V, side: V, long: f32| {
        // Brushed on by hand: now wider, now thinner, and in places it is gone.
        let n = (long / 0.35).ceil().max(1.) as i32;
        let at = p + d * (long * 0.5);
        b.round(at, (d * long).abs() + V(0.1, 0.02, 0.1), LEATHER, |batch| {
            batch.color(0x0f1012, 0.55);
            batch.normal(0., 1., 0.);
            let width = |i: i32| 0.028 + 0.030 * r(20 + i);
            for i in 0..n {
                if r(200 + i) < 0.08 {
                    continue;
                }
                let (s, t) = (long * i as f32 / n as f32, long * (i + 1) as f32 / n as f32);
                let (w, x) = (width(i), width(i + 1));
                let q = [p + d * s - side * w, p + d * t - side * x, p + d * t + side * x, p + d * s + side * w];
                let q = if cross(q[1] - q[0], q[3] - q[0]).1 > 0. { q } else { [q[3], q[2], q[1], q[0]] };
                for v in q {
                    batch.vertex(v);
                }
            }
        });
    };
    tar(b, up(0.0052) + along * a + across * v0, along, across, e - a);
    tar(b, up(0.0056) + along * a + across * v0, across, along, v1 - v0);
    if r(5) > 0.62 && e - a > 1.4 {
        let (w, t) = (0.35 + 0.5 * r(6), 0.3 + 0.45 * r(7));
        let p = up(0.0066) + along * (a + 0.3 + (e - a - 0.6 - w) * r(8)) + across * (v0 + 0.05 + 0.2 * r(9));
        face(b, p, along * w, across * t, Paint(LEATHER, [0x17181a, 0x1f2022, 0x424240][(r(10) * 2.99) as usize], 0.7));
    }
    b.fine = false;
}
/// Sheet metal along the open edges, in lengths of two metres.
fn rims(b: &mut Builder, houses: &Houses, r: &Roof, seed: i32) {
    let y = r.high.1;
    let mid = (r.low + r.high) * 0.5;
    let half = (r.high - r.low) * 0.5;
    b.fine = true;
    for (k, (out, along)) in [(X, Z), (X * -1., Z), (Z, X), (Z * -1., X)].into_iter().enumerate() {
        let long = half.dot(along);
        let edge = V(mid.0, y, mid.2) + out * half.dot(out.abs());
        let n = (long * 2. / 2.).round().max(1.) as i32;
        for i in 0..n {
            let at = |s: f32| edge + along * (-long + 2. * long * s);
            let (a, z) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
            let c = (a + z) * 0.5;
            let falls = houses.top(c.0 + out.0 * 0.3, c.2 + out.2 * 0.3) < y - 0.4;
            let inner = c - out * 0.2;
            if !falls || !houses.open(inner.0, inner.2, y) || chance(seed + k as i32 * 53 + i) < 0.07 {
                continue;
            }
            let tint = [0x4b5054, 0x43474a, 0x54524c][(chance(seed + 9 + k as i32 * 53 + i) * 2.99) as usize];
            let (p, q) = (a - out * 0.13 + along * 0.006 + Y * 0.002, z + out * 0.012 - along * 0.006 + Y * 0.0085);
            let low = V(p.0.min(q.0), p.1, p.2.min(q.2));
            let high = V(p.0.max(q.0), q.1, p.2.max(q.2));
            b.slab(low, high, Paint(PLATE, tint, 0.8));
        }
    }
    b.fine = false;
}
/// Where a wall rises from a roof, the felt goes up a hand's width and ends under a metal bar.
fn upstands(b: &mut Builder, l: &Level, houses: &Houses) {
    let list = roofs(l, houses);
    b.fine = true;
    for s in l.w.iter().filter(|s| matches!(s.kind, Kind::Concrete | Kind::Brick | Kind::Panel | Kind::Steel | Kind::Stack) && s.h.1 > 0.6) {
        for (out, along) in [(X, Z), (X * -1., Z), (Z, X), (Z * -1., X)] {
            let half = s.h.dot(along);
            let face = s.p + out * s.h.dot(out.abs());
            for r in &list {
                let y = r.high.1;
                if s.p.1 - s.h.1 > y + 0.1 || s.top() < y + 0.5 {
                    continue;
                }
                // Runs of open roof along the foot of this wall.
                let n = (half * 2. / 0.25).ceil() as i32;
                let at = |i: i32| V(face.0, y, face.2) + along * (-half + 2. * half * i as f32 / n as f32);
                let free = |i: i32| {
                    let p = (at(i) + at(i + 1)) * 0.5 + out * 0.12;
                    let inside = (p.0 > r.low.0) && (p.0 < r.high.0) && (p.2 > r.low.2) && (p.2 < r.high.2);
                    inside && houses.open(p.0, p.2, y)
                };
                let mut i = 0;
                while i < n {
                    if !free(i) {
                        i += 1;
                        continue;
                    }
                    let first = i;
                    while i < n && free(i) {
                        i += 1;
                    }
                    let (p, q) = (at(first), at(i));
                    if (q - p).len() < 0.4 {
                        continue;
                    }
                    let mut slab = |d: f32, y0: f32, y1: f32, paint: Paint| {
                        let (p, q) = (p + Y * y0, q + out * d + Y * y1);
                        b.slab(V(p.0.min(q.0), p.1, p.2.min(q.2)), V(p.0.max(q.0), q.1, p.2.max(q.2)), paint);
                    };
                    slab(0.012, 0., 0.19, Paint(LEATHER, 0x1c1e20, 0.8));
                    slab(0.018, 0.175, 0.205, Paint(PLATE, 0x5a5f62, 0.8));
                }
            }
        }
    }
    b.fine = false;
}
/// Pigeons sit in the same places all their lives. The rain spreads what they leave.
fn mess(b: &mut Builder, houses: &Houses, r: &Roof, seed: i32) {
    let y = r.high.1;
    let size = r.high - r.low;
    b.fine = true;
    for k in 0..(size.0 * size.2 / 9.).ceil() as i32 {
        let q = |j: i32| chance(seed + 4000 + k * 41 + j);
        if q(0) < 0.45 {
            continue;
        }
        // Mostly near an edge, where one has a view.
        let (mut u, mut v) = (q(1), q(2));
        if q(3) > 0.4 {
            if q(4) > 0.5 { u = if u > 0.5 { 1. } else { 0. } } else { v = if v > 0.5 { 1. } else { 0. } }
        }
        let mid = r.low + V((size.0 * u).clamp(0.4, size.0 - 0.4), 0., (size.2 * v).clamp(0.4, size.2 - 0.4));
        let mid = V(mid.0, y + 0.0078, mid.2);
        let count = 6 + (q(5) * 22.) as i32;
        b.round(mid, V(1.2, 0.02, 1.2), PLASTER, |batch| {
            batch.normal(0., 1., 0.);
            for j in 0..count {
                let q = |n: i32| chance(seed + 9000 + k * 977 + j * 13 + n);
                let (turn, far) = (q(0) * 6.283, 0.62 * q(1) * q(2).sqrt());
                let p = mid + V(turn.sin() * far, 0.0004 * (j % 5) as f32, turn.cos() * far);
                if !houses.open(p.0, p.2, y) {
                    continue;
                }
                let radius = 0.006 + 0.026 * q(3) * q(3);
                batch.color([0xaaa89e, 0x8e8c82, 0xb8b5a8, 0x6c6a5e][(q(4) * 3.99) as usize], 0.9);
                // A blot with eight uneven corners, and sometimes a tail.
                let tail = if q(5) > 0.7 { 2.2 } else { 1. };
                let rim = |i: i32| {
                    let a = std::f32::consts::TAU * (i % 8) as f32 / 8.;
                    let r = radius * (0.7 + 0.6 * q(10 + i % 8)) * if i % 8 == 0 { tail } else { 1. };
                    p + V((a + turn).sin() * r, 0., (a + turn).cos() * r)
                };
                for i in 0..4 {
                    for v in [p, rim(i * 2), rim(i * 2 + 1), rim(i * 2 + 2)] {
                        batch.vertex(v);
                    }
                }
            }
        });
    }
    b.fine = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn felt_lies_on_the_roofs_and_nowhere_else() {
        let l = level();
        let houses = Houses::new(l);
        let all = roofs(l, &houses);
        assert!(all.len() > 8, "only {} roofs", all.len());
        for r in &all {
            // Neither indoors nor on the street.
            assert!(r.high.1 > 7.);
            let mid = (r.low + r.high) * 0.5;
            assert!(houses.top(mid.0, mid.2) >= r.high.1 - 0.03, "{r:?}");
        }
    }
}

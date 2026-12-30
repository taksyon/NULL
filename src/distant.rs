//! What scenery looks like from afar: the same shapes with far fewer corners.
//!
//! A board from the carpenter's bench has rounded edges, which makes 30 faces of it, and a
//! pipe has twelve sides and a rim at both ends. That looks good at arm's length. From across
//! the street nobody can tell, but the graphics card would still have to work on every corner,
//! several times per picture. So each chunk of scenery exists twice, and from [`AFAR`] metres
//! on the simple one is drawn (`Depot::part` chooses).
//!
//! Nobody builds the simple one by hand. It is worked out from the real one while the game
//! starts: corners slide together as long as no surface moves by more than [`OFF`], which is
//! about half a pixel at that distance. Specks are left out. Boards and rods are most of what
//! there is and easy to recognise, so they have a short cut each.
use super::super::bake::{Patch, Shape};
use super::super::mesh::cross;
use super::*;
use std::f32::consts::PI;
use std::hash::{BuildHasherDefault, Hasher};

/// From how many metres on the simple version is good enough, with the usual field of view.
pub(super) const AFAR: f32 = 14.;
/// How far a surface may move, in metres.
const OFF: f32 = 0.0045;
/// Whatever is smaller than this in all directions is left out.
const SPECK: f32 = 0.025;

/// The simple version of a chunk. The patches tell which corners belong to one thing.
pub(super) fn simple(batch: &Batch, patches: &[Patch]) -> Batch {
    let all = &batch.vertices;
    let mut out = Vec::with_capacity(all.len() / 4);
    let mut order: Vec<&Patch> = patches.iter().collect();
    order.sort_by_key(|p| p.first);
    let mut done = 0;
    for patch in order {
        let (from, to) = (patch.first.max(done), patch.first + patch.count);
        if from >= to {
            continue;
        }
        // What belongs to no patch takes no light: it glows, and shows from any distance.
        out.extend_from_slice(&all[done..from]);
        done = to;
        let thing = &all[from..to];
        if span(thing.iter().map(at)) < SPECK {
            continue;
        }
        if thing.len() == 4 {
            out.extend_from_slice(thing);
        } else if let Some(face) = board(thing, &patch.shape) {
            out.extend(face);
        } else if let Some(sides) = sides(thing) {
            rod(thing, sides, &mut out);
        } else {
            slide(thing, &mut out);
        }
    }
    out.extend_from_slice(&all[done..]);
    Batch { vertices: out, ..Batch::default() }
}

fn at(v: &Vertex) -> V {
    let [x, y, z] = v.position;
    V(x, y, z)
}
fn facing(v: &Vertex) -> V {
    let [x, y, z] = v.normal;
    V(x, y, z)
}
/// The longest side of the box around some points.
fn span(points: impl Iterator<Item = V>) -> f32 {
    let (low, high) = points.fold((V(9e9, 9e9, 9e9), V(-9e9, -9e9, -9e9)), |(a, b), p| {
        (V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2)), V(b.0.max(p.0), b.1.max(p.1), b.2.max(p.2)))
    });
    let size = high - low;
    size.0.max(size.1).max(size.2)
}

/// Where an edge is rounded by this much, putting a sharp one in its place moves it by [`OFF`].
const ROUND: f32 = OFF / 0.42;

/// One side of a board (carpenter.rs) is a face and four strips that bend around its edges.
/// From afar that is a single face up to the very edges.
fn board(thing: &[Vertex], shape: &Shape) -> Option<[Vertex; 4]> {
    let Shape::Flat { p, u, v, .. } = *shape else { return None };
    if thing.len() != 20 || thing.iter().any(|v| v.color != thing[0].color || v.uv[0] != thing[0].uv[0]) {
        return None;
    }
    let [a, b, c] = [0, 1, 3].map(|k| at(&thing[k]));
    let (x, y) = (b - a, c - a);
    let (long, wide) = (x.dot(x), y.dot(y));
    // The face has to be in the middle, or this is something else with five parts.
    let off = (a + (x + y) * 0.5) - (p + (u + v) * 0.5);
    if long < 1e-9 || wide < 1e-9 || off.len() > 0.001 || (a - p).len() > ROUND * 1.5 {
        return None;
    }
    // Its place on the lightmap goes on in the same direction, but not beyond its own part.
    let edge = |k: usize| thing.iter().map(|v| v.uv[k]).fold((f32::MAX, f32::MIN), |(l, h), t| (l.min(t), h.max(t)));
    let ends = [edge(2), edge(3)];
    Some([p, p + u, p + u + v, p + v].map(|q| {
        let (s, t) = ((q - a).dot(x) / long, (q - a).dot(y) / wide);
        let mut corner = thing[0];
        corner.position = [q.0, q.1, q.2];
        for k in 0..2 {
            let [o, i, j] = [0, 1, 3].map(|n| thing[n].uv[k + 2]);
            corner.uv[k + 2] = (o + (i - o) * s + (j - o) * t).clamp(ends[k].0, ends[k].1);
        }
        corner
    }))
}

/// The number of its sides, if this is a rod from mesh.rs: five faces for each side,
/// from the middle of one end over a rim, the long face and another rim to the other middle.
fn sides(thing: &[Vertex]) -> Option<usize> {
    let n = thing.len() / 20;
    if thing.len() % 20 != 0 || n < 4 {
        return None;
    }
    let same = |a: usize, b: usize| (at(&thing[a]) - at(&thing[b])).len() < 2e-5;
    let fits = |i: usize| {
        let (here, next) = (i * 20, (i + 1) % n * 20);
        same(here, 0) && same(here + 1, 0) && same(here + 18, 18) && same(here + 19, 18) && same(here + 9, next + 8) && same(here + 10, next + 11)
    };
    (0..n).all(fits).then_some(n)
}
/// The same rod with as few sides as its thickness allows, and without rims if it is thin.
fn rod(thing: &[Vertex], n: usize, out: &mut Vec<Vertex>) {
    let (a, b) = (at(&thing[0]), at(&thing[18]));
    let way = (b - a).unit();
    let thick = |k: usize| {
        let d = at(&thing[k]) - a;
        (d - way * d.dot(way)).len()
    };
    let r = thick(8).max(thick(11));
    // Between two corners of its outline a side runs inside of the circle, by this much at most.
    let turn = (1. - OFF / r.max(1e-4)).clamp(-1., 1.).acos();
    let least = if r < 0.003 { 3 } else { 4 };
    let m = ((PI / turn).ceil() as usize).clamp(least, n);
    let rim = (at(&thing[8]) - a).dot(way);
    for s in 0..m {
        let (i, j) = (s * n / m * 20, ((s + 1) * n / m - 1) * 20);
        // A strip of the original is as wide as one of its sides. Now it covers several.
        let strip = |k: usize| [thing[i + k], thing[j + k + 1], thing[j + k + 2], thing[i + k + 3]];
        if rim > ROUND * 1.5 {
            (0..5).for_each(|k| out.extend(strip(k * 4)));
            continue;
        }
        let slid = |v: Vertex, by: f32| {
            let p = at(&v) + way * by;
            Vertex { position: [p.0, p.1, p.2], ..v }
        };
        let [p, q, r2, s2] = strip(8);
        let side = [slid(p, -rim), slid(q, -rim), slid(r2, rim), slid(s2, rim)];
        out.extend(side);
        if r * 2. > SPECK {
            // Both ends reach up to the long faces now.
            let there = |look: Vertex, place: Vertex| Vertex { position: place.position, ..look };
            let ([mid, _, y, x], [z, w, end, _]) = (strip(0), strip(16));
            out.extend([mid, there(y, side[1]), there(x, side[0]), there(x, side[0])]);
            out.extend([there(z, side[3]), there(w, side[2]), end, end]);
        }
    }
}

/// Quick and good enough to find corners that lie in the same place.
#[derive(Default)]
struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 29
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u32(*b as u32));
    }
    fn write_u32(&mut self, x: u32) {
        self.0 = (self.0.rotate_left(23) ^ x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
    fn write_i32(&mut self, x: i32) {
        self.write_u32(x as u32);
    }
}
type Table<K, T> = HashMap<K, T, BuildHasherDefault<Mix>>;

/// A shape while its corners slide together.
struct Clay<'a> {
    looks: &'a [Vertex],
    places: Vec<V>,
    /// The three places of each triangle, and which of the looks each corner has. A place on
    /// a hard edge has several: every side sees it with its own normal.
    triangles: Vec<[u32; 3]>,
    worn: Vec<[u32; 3]>,
    alive: Vec<bool>,
    /// The way each triangle faced at first.
    faced: Vec<V>,
    /// Corners that are gone. Each is kept with the triangle that now lies closest to it, and
    /// none of them may end up too far away from the surface.
    gone: Vec<Vec<V>>,
    /// For each place: the triangles that meet there, and the looks it has.
    fans: Vec<Vec<u32>>,
    wardrobe: Vec<Vec<u32>>,
    /// The planes of the triangles that met there at first. They go with a corner when it
    /// slides away, and keep hollows from being filled.
    planes: Vec<Vec<(V, f32)>>,
    /// Where a surface ends: the neighbours along its edge, and the corners that are gone.
    rims: Vec<Vec<u32>>,
    lost: Vec<Vec<V>>,
}
/// Anything else: slide corners along edges to their neighbours, as long as nobody would notice.
fn slide(thing: &[Vertex], out: &mut Vec<Vertex>) {
    // Worn edges are measured from the corners of a face, so those have to stay.
    if thing.iter().any(|v| v.rim != [0.; 4]) {
        return out.extend_from_slice(thing);
    }
    let mut clay = Clay::new(thing);
    clay.drop_specks();
    clay.find_rims();
    // The least noticeable first.
    for limit in [OFF * 0.2, OFF * 0.6, OFF, OFF] {
        if !clay.pass(limit) && limit == OFF {
            break;
        }
    }
    for (worn, _) in clay.worn.iter().zip(&clay.alive).filter(|(_, alive)| **alive) {
        let [a, b, c] = worn.map(|k| thing[k as usize]);
        out.extend([a, b, c, c]);
    }
}
impl<'a> Clay<'a> {
    fn new(looks: &'a [Vertex]) -> Self {
        let mut known: Table<[i32; 3], u32> = Table::default();
        let mut places = Vec::new();
        let mut wardrobe: Vec<Vec<u32>> = Vec::new();
        let numbers: Vec<u32> = looks
            .iter()
            .enumerate()
            .map(|(i, look)| {
                // The last corner of a circle is the first one again, but for the last digit.
                let key = look.position.map(|x| (x * 5000.).round() as i32);
                let n = *known.entry(key).or_insert(places.len() as u32);
                if n as usize == places.len() {
                    places.push(at(look));
                    wardrobe.push(Vec::new());
                }
                let has = &mut wardrobe[n as usize];
                if !has.iter().any(|k| looks[*k as usize].normal == look.normal && looks[*k as usize].color == look.color) {
                    has.push(i as u32);
                }
                n
            })
            .collect();
        let mut clay = Self {
            looks,
            triangles: Vec::new(),
            worn: Vec::new(),
            alive: Vec::new(),
            faced: Vec::new(),
            fans: vec![Vec::new(); places.len()],
            planes: vec![Vec::new(); places.len()],
            rims: vec![Vec::new(); places.len()],
            lost: vec![Vec::new(); places.len()],
            gone: Vec::new(),
            places,
            wardrobe,
        };
        for quad in (0..looks.len() as u32).step_by(4) {
            for corners in QUAD {
                let worn = corners.map(|k| quad + k as u32);
                let triangle = worn.map(|k| numbers[k as usize]);
                let (n, area) = clay.normal(triangle);
                if area < 1e-10 {
                    continue;
                }
                triangle.iter().for_each(|p| clay.fans[*p as usize].push(clay.triangles.len() as u32));
                clay.triangles.push(triangle);
                clay.worn.push(worn);
                clay.faced.push(n);
                clay.alive.push(true);
                clay.gone.push(Vec::new());
            }
        }
        clay
    }
    /// The way a triangle faces, and twice its area.
    fn normal(&self, triangle: [u32; 3]) -> (V, f32) {
        let [a, b, c] = triangle.map(|k| self.places[k as usize]);
        let n = cross(b - a, c - a);
        let l = n.len();
        (if l > 0. { n * (1. / l) } else { O }, l)
    }
    /// Leave out bolts, knobs and the like: whatever is held together by its corners alone.
    fn drop_specks(&mut self) {
        let mut head: Vec<u32> = (0..self.places.len() as u32).collect();
        fn find(head: &mut [u32], mut i: u32) -> u32 {
            while head[i as usize] != i {
                head[i as usize] = head[head[i as usize] as usize];
                i = head[i as usize];
            }
            i
        }
        for t in &self.triangles {
            let first = find(&mut head, t[0]);
            for k in 1..3 {
                let other = find(&mut head, t[k]);
                head[other as usize] = first;
            }
        }
        let mut boxes: Vec<(V, V)> = vec![(V(9e9, 9e9, 9e9), V(-9e9, -9e9, -9e9)); self.places.len()];
        for i in 0..self.places.len() as u32 {
            let (p, whole) = (self.places[i as usize], find(&mut head, i) as usize);
            let (a, b) = boxes[whole];
            boxes[whole] = (V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2)), V(b.0.max(p.0), b.1.max(p.1), b.2.max(p.2)));
        }
        for t in 0..self.triangles.len() {
            let (a, b) = boxes[find(&mut head, self.triangles[t][0]) as usize];
            let size = b - a;
            self.alive[t] = size.0.max(size.1).max(size.2) >= SPECK;
        }
    }
    /// Find the places where a surface ends, or folds back onto itself.
    fn find_rims(&mut self) {
        // A sheet with two sides has two triangles on each side of an edge.
        const NONE: u32 = u32::MAX;
        let mut edges: Table<[u32; 2], [u32; 3]> = Table::default();
        for (t, corners) in self.triangles.iter().enumerate().filter(|(t, _)| self.alive[*t]) {
            for k in 0..3 {
                let there = edges.entry([corners[k], corners[(k + 1) % 3]]).or_insert([NONE; 3]);
                if let Some(free) = there.iter_mut().find(|t| **t == NONE) {
                    *free = t as u32;
                }
            }
        }
        for t in 0..self.triangles.len() {
            let (corners, n) = (self.triangles[t], self.faced[t]);
            if !self.alive[t] {
                continue;
            }
            for k in 0..3 {
                let (a, b) = (corners[k], corners[(k + 1) % 3]);
                add(&mut self.planes[a as usize], n, n.dot(self.places[a as usize]));
                let beyond = edges.get(&[b, a]).copied().unwrap_or([NONE; 3]);
                if !beyond.iter().any(|o| *o != NONE && self.faced[*o as usize].dot(n) > -0.2) {
                    self.rim(a, b);
                    self.rim(b, a);
                }
            }
        }
    }
    fn rim(&mut self, a: u32, b: u32) {
        let rim = &mut self.rims[a as usize];
        if a != b && !rim.contains(&b) {
            rim.push(b);
        }
    }
    /// Go through all edges once. Did anything slide?
    fn pass(&mut self, limit: f32) -> bool {
        let mut moved = false;
        for t in 0..self.triangles.len() {
            for k in 0..3 {
                if !self.alive[t] {
                    break;
                }
                let (a, b) = (self.triangles[t][k], self.triangles[t][(k + 1) % 3]);
                moved |= self.merge(a, b, limit) || self.merge(b, a, limit);
            }
        }
        moved
    }
    /// Slide a corner to its neighbour, if nothing moves too far, turns over or changes its look.
    fn merge(&mut self, from: u32, to: u32, limit: f32) -> bool {
        let goal = self.places[to as usize];
        // Along a curve the surface moves far less than its corner leaves the old planes.
        if self.planes[from as usize].iter().any(|(n, d)| (n.dot(goal) - d).abs() > limit * 3.) {
            return false;
        }
        let itself = self.places[from as usize];
        // The end of a surface only gets fewer corners, but stays where it is.
        let next = match self.rims[from as usize][..] {
            [] => None,
            [a, b] if a == to => Some(b),
            [a, b] if b == to => Some(a),
            _ => return false,
        };
        if let Some(next) = next {
            let line = [self.places[next as usize], goal, goal];
            if self.lost[from as usize].iter().chain([&itself]).any(|p| apart(*p, line) > limit * limit) {
                return false;
            }
        }
        // The triangles that go along, with the places and the look they get.
        let mut fits: Vec<(u32, usize, [V; 3], u32)> = Vec::with_capacity(8);
        for &t in self.fans[from as usize].iter().filter(|t| self.alive[**t as usize]) {
            let mut corners = self.triangles[t as usize];
            if corners.contains(&to) {
                continue;
            }
            let k = corners.iter().position(|p| *p == from).unwrap();
            corners[k] = to;
            let (n, area) = self.normal(corners);
            if area < 1e-9 || n.dot(self.faced[t as usize]) < 0.4 {
                return false;
            }
            fits.push((t, k, corners.map(|p| self.places[p as usize]), 0));
        }
        let near = |p: V| (0..fits.len()).map(|i| (apart(p, fits[i].2), i)).min_by(|a, b| a.0.total_cmp(&b.0));
        let close = |p: V| near(p).filter(|(d, _)| *d <= limit * limit).map(|(_, i)| (p, i));
        let Some(found) = close(itself) else { return false };
        let mut gone = vec![found];
        for p in self.fans[from as usize].iter().filter(|t| self.alive[**t as usize]).flat_map(|t| &self.gone[*t as usize]) {
            match close(*p) {
                Some(found) => gone.push(found),
                None => return false,
            }
        }
        for (t, k, _, worn) in &mut fits {
            let now = &self.looks[self.worn[*t as usize][*k] as usize];
            let alike = |look: &Vertex| look.uv[0] == now.uv[0] && look.color.iter().zip(now.color).all(|(a, b)| (a - b).abs() < 0.06);
            let best = (self.wardrobe[to as usize].iter())
                .filter(|look| alike(&self.looks[**look as usize]))
                .map(|look| (facing(&self.looks[*look as usize]).dot(facing(now)), *look))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            match best {
                Some((dot, look)) if dot > 0.3 => *worn = look,
                _ => return false,
            }
        }
        if self.flat(from, to) {
            return false;
        }
        for t in std::mem::take(&mut self.fans[from as usize]) {
            self.gone[t as usize].clear();
            if self.triangles[t as usize].contains(&to) {
                self.alive[t as usize] = false;
            }
        }
        for (p, i) in gone {
            self.gone[fits[i].0 as usize].push(p);
        }
        for (t, k, _, look) in fits {
            self.triangles[t as usize][k] = to;
            self.worn[t as usize][k] = look;
            self.fans[to as usize].push(t);
        }
        for (n, d) in std::mem::take(&mut self.planes[from as usize]) {
            add(&mut self.planes[to as usize], n, d);
        }
        if let Some(next) = next {
            for p in [to, next] {
                self.rims[p as usize].retain(|p| *p != from);
            }
            self.rim(to, next);
            self.rim(next, to);
            let lost = std::mem::take(&mut self.lost[from as usize]);
            self.lost[to as usize].extend(lost.into_iter().chain([itself]));
        }
        true
    }
    /// Would something thin lose the last of its thickness? Then its front and its back would
    /// lie in the same place, and both would show at once.
    fn flat(&self, from: u32, to: u32) -> bool {
        let fan = |p: u32| self.fans[p as usize].iter().filter(|t| self.alive[**t as usize]).map(|t| self.triangles[*t as usize]);
        let moved: Vec<[u32; 3]> = fan(from).filter(|t| !t.contains(&to)).map(|t| t.map(|p| if p == from { to } else { p })).collect();
        let around: Vec<[u32; 3]> = moved.iter().copied().chain(fan(to).filter(|t| !t.contains(&from))).collect();
        let folded = |a: &[[u32; 3]], b: &[[u32; 3]]| {
            a.iter().any(|a| {
                let n = self.normal(*a).0;
                let edge = |k: usize| [a[(k + 1) % 3], a[k]];
                b.iter().any(|b| {
                    let shares = (0..3).any(|k| (0..3).any(|j| edge(k) == [b[j], b[(j + 1) % 3]]));
                    shares && self.normal(*b).0.dot(n) < -0.95
                })
            })
        };
        let before: Vec<[u32; 3]> = fan(from).collect();
        folded(&moved, &around) && !folded(&before, &before)
    }
}
/// Remember a plane, unless it is there already.
fn add(planes: &mut Vec<(V, f32)>, n: V, d: f32) {
    if !planes.iter().any(|(m, e)| m.dot(n) > 0.9999 && (e - d).abs() < 1e-4) {
        planes.push((n, d));
    }
}
/// How far a point is from a triangle, squared.
fn apart(p: V, [a, b, c]: [V; 3]) -> f32 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let far = |v: V| v.dot(v);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0. && d2 <= 0. {
        return far(ap);
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0. && d4 <= d3 {
        return far(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        return far(ap - ab * (d1 / (d1 - d3)));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0. && d5 <= d6 {
        return far(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        return far(ap - ac * (d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && d4 >= d3 && d5 >= d6 {
        return far(bp - (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let all = va + vb + vc;
    far(ap - ab * (vb / all) - ac * (vc / all))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::mesh::{emit, prism};

    /// How far the farthest corner of `from` lies from the surface of `shape`.
    fn away(from: &[Vertex], shape: &[Vertex]) -> f32 {
        let solid: Vec<[V; 3]> = shape.chunks(4).flat_map(|q| QUAD.map(|t| t.map(|k| at(&q[k])))).filter(|[a, b, c]| cross(*b - *a, *c - *a).len() > 0.).collect();
        from.iter().map(|v| solid.iter().map(|t| apart(at(v), *t)).fold(f32::MAX, f32::min)).fold(0., f32::max).sqrt()
    }
    fn patch(batch: &Batch, shape: Shape) -> Vec<Patch> {
        vec![Patch { first: 0, count: batch.count(), shape }]
    }
    const LINE: Shape = Shape::Line { a: O, b: Y };

    #[test]
    fn a_thin_rod_keeps_its_place_with_half_of_its_faces() {
        for (r, most) in [(0.004, 4), (0.01, 4), (0.05, 8), (0.2, 12)] {
            let mut b = Batch::default();
            prism(&mut b, V(1., 2., 3.), V(1.4, 2.3, 3.2), r, r, 0x808080, 12);
            let thin = simple(&b, &patch(&b, LINE));
            let sides = thin.vertices.iter().filter(|v| facing(v).dot(V(0.4, 0.3, 0.2).unit()).abs() < 0.1).count() / 4;
            assert!(sides >= 4 && sides <= most, "{sides} sides for a radius of {r}");
            // A thick one needs all of its sides.
            let (few, many) = (triangles_of(&thin), triangles_of(&b));
            assert!(few * 2 <= many || r > 0.1, "{few} of {many}");
            assert!(away(&thin.vertices, &b.vertices) < OFF + 0.004, "it moved");
        }
    }

    #[test]
    fn something_turned_on_a_lathe_loses_what_nobody_sees() {
        // A bowl with a foot: many rows, all of them round.
        let rows = [(0.05, 0.), (0.052, 0.004), (0.03, 0.02), (0.03, 0.03), (0.08, 0.06), (0.11, 0.1), (0.112, 0.104), (0.108, 0.104)];
        let mut b = Batch::default();
        b.color(0x997755, 0.5);
        let out = |k: usize| {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 24.).sin_cos();
            V(c, 0., s)
        };
        for w in rows.windows(2) {
            for k in 0..24 {
                for (row, k) in [(w[0], k), (w[1], k), (w[1], k + 1), (w[0], k + 1)] {
                    emit(&mut b, out(k) * row.0 + Y * row.1, out(k));
                }
            }
        }
        let thin = simple(&b, &patch(&b, LINE));
        let (few, many) = (triangles_of(&thin), triangles_of(&b));
        assert!(few * 2 < many, "{few} of {many}");
        assert!(away(&thin.vertices, &b.vertices) < 0.002, "a corner left the surface");
        assert!(away(&b.vertices, &thin.vertices) < 2. * OFF, "the surface moved by {}", away(&b.vertices, &thin.vertices));
    }

    #[test]
    fn a_sheet_seen_from_both_sides_stays_a_sheet() {
        // Cut into strips, with the same strips once more for the back.
        let mut b = Batch::default();
        for i in 0..6 {
            b.normal(0., 1., 0.);
            b.quad(X * (i as f32 * 0.1), Z * 0.3, X * 0.1);
            b.normal(0., -1., 0.);
            b.quad(X * (i as f32 * 0.1), X * 0.1, Z * 0.3);
        }
        let thin = simple(&b, &patch(&b, LINE));
        let area = |b: &Batch| b.vertices.chunks(4).map(|q| QUAD.map(|t| {
            let [a, b, c] = t.map(|k| at(&q[k]));
            cross(b - a, c - a).len() * 0.5
        }).iter().sum::<f32>()).sum::<f32>();
        assert!((area(&thin) - area(&b)).abs() < 1e-4, "{} instead of {}", area(&thin), area(&b));
        assert_eq!(thin.count(), 16, "two triangles for each side");
    }

    fn triangles_of(batch: &Batch) -> usize {
        Piece::new(&batch.vertices, true).indices.len() / 3
    }

    #[test]
    fn from_afar_the_whole_place_has_far_fewer_triangles() {
        use crate::render::fittings;
        let (mut before, mut after, mut spent) = (0, 0, std::time::Duration::ZERO);
        for ((_, storey, _), cell) in fittings::scenery(crate::level()).cells {
            if storey != fittings::STREET && fittings::reach(storey).1 > 1e9 {
                before += triangles_of(&cell.batch);
                let clock = std::time::Instant::now();
                let small = simple(&cell.batch, &cell.patches);
                spent += clock.elapsed();
                after += triangles_of(&small);
            }
        }
        println!("{before} triangles, {after} from afar, in {spent:?} on one core");
        assert!(after * 3 < before * 2, "{after} of {before}");
    }

    #[test]
    fn what_glows_stays_and_specks_go() {
        let mut b = Batch::default();
        b.quad(O, X, Y);
        prism(&mut b, O, Y * 0.02, 0.008, 0.008, 0x808080, 12);
        b.quad(Z, X, Y);
        let speck = Patch { first: 4, count: 240, shape: LINE };
        assert_eq!(simple(&b, &[speck]).count(), 8);
    }

    #[test]
    fn a_board_becomes_one_face_up_to_its_edges() {
        let (p, u, v, r) = (V(1., 1., 1.), X * 0.6, Z * -0.4, 0.008);
        let mut b = Batch::default();
        let corner = |s: f32, t: f32| p + u * s + v * t;
        let inner = |x: f32, y: f32| corner((0.6 * x + r * (1. - 2. * x)) / 0.6, (0.4 * y + r * (1. - 2. * y)) / 0.4);
        b.normal(0., 1., 0.);
        for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            b.vertex(inner(x, y));
        }
        // Of the strips only their number counts here.
        for k in 0..16 {
            b.vertex(inner(0.5, 0.1 * (k % 4) as f32));
        }
        for i in 0..b.count() {
            let d = b.place(i) - p;
            b.baked(i, [0.25 + 0.1 * d.dot(X) / 0.6, 0.5 + 0.1 * d.dot(Z * -1.) / 0.4]);
        }
        let shape = Shape::Flat { p, u, v, n: Y, step: 0.3 };
        let thin = simple(&b, &patch(&b, shape));
        assert_eq!(thin.count(), 4);
        for (i, want) in [p, p + u, p + u + v, p + v].into_iter().enumerate() {
            assert!((thin.place(i) - want).len() < 1e-5);
            let [s, t] = [thin.vertices[i].uv[2], thin.vertices[i].uv[3]];
            assert!((0.25..=0.35).contains(&s) && (0.5..=0.6).contains(&t), "outside of its part of the lightmap: {s} {t}");
        }
    }
}

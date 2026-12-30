//! Traces of use: where feet have worn the floor, and what hands have touched.
//!
//! Dirt and wear are not spread evenly. A floor is dull and grey along the ways people take
//! and still has its polish in the corners. A wall is greasy beside a door and around a
//! switch, and clean a metre further. This file works that out once from the level itself:
//! the ways everybody in the building really walks, from one door to the next, and the
//! places of doors and devices. bake.rs writes the result into the lightmap, one number per
//! place, and hall.frag decides what it looks like on carpet, stone or paint.
use super::*;
use level::Level;

/// Edge length of a square of the map of ways, in metres.
const CELL: f32 = 0.25;
/// Half width of a trodden way, in metres.
const WIDE: f32 = 0.5;
/// Height of one layer of the map. Storeys are further apart than that.
const TALL: f32 = 2.5;
/// Heights are counted from this far down, so that 0 means nobody has been there. An empty map
/// then costs no time and no memory.
const DEEP: f32 = 100.;
/// The map covers this many squares in each direction from the middle.
const HALF: i32 = 480;

pub struct Traces {
    /// How much is walked on every square, and how high the floor is there, layer by layer.
    ways: HashMap<i32, Vec<[f32; 2]>>,
    /// Where hands go: the point, sorted by squares of four metres.
    hands: HashMap<(i32, i32), Vec<V>>,
}

fn block(p: V) -> (i32, i32) {
    ((p.0 / 4.).floor() as i32, (p.2 / 4.).floor() as i32)
}
/// Number of the layer of the map a height belongs to.
fn layer(y: f32) -> i32 {
    (y / TALL).floor() as i32
}
fn index(x: i32, z: i32) -> Option<usize> {
    let inside = |i: i32| (-HALF..HALF).contains(&i);
    (inside(x) && inside(z)).then(|| ((z + HALF) * HALF * 2 + x + HALF) as usize)
}

/// Pairs of places people go between: the posts of everybody's round, every door and the
/// doors next to it, and every chair and the closest door.
fn errands(l: &Level) -> Vec<(V, V)> {
    let mut all = Vec::new();
    for s in &l.cast {
        let n = s.route.len();
        for i in 0..n {
            if n > 1 && (n > 2 || i == 0) {
                all.push((s.route[i].p, s.route[(i + 1) % n].p));
            }
        }
    }
    let floor = |b: &Block| V(b.p.0, b.p.1 - b.h.1 + 0.1, b.p.2);
    let doors: Vec<V> = l.doors.iter().map(|d| floor(&d.shut)).chain(l.lifts.iter().map(|x| floor(&l.w[x.block]))).collect();
    let closest = |a: V, from: usize, count: usize| {
        let mut others: Vec<V> = doors[from..].iter().copied().filter(|b| (b.1 - a.1).abs() < 1. && (*b - a).len() < 40.).collect();
        others.sort_by(|p, q| (*p - a).len().total_cmp(&(*q - a).len()));
        others.truncate(count);
        others.into_iter().map(move |b| (a, b))
    };
    for (i, a) in doors.iter().enumerate() {
        all.extend(closest(*a, i + 1, 3));
    }
    for s in l.w.iter().filter(|b| b.kind == Kind::Seat) {
        all.extend(closest(floor(s), 0, 1));
    }
    all
}

impl Traces {
    pub fn new(l: &Level) -> Self {
        let errands = errands(l);
        let found = bake::parallel(errands.len(), |i| l.nav.path(errands[i].0, errands[i].1));
        let mut ways: HashMap<i32, Vec<[f32; 2]>> = HashMap::new();
        for (path, (from, _)) in found.into_iter().zip(&errands) {
            let mut at = *from;
            let mut gone = 0.;
            for next in path.unwrap_or_default() {
                let (d, long) = (next - at, (next - at).len());
                let side = V(-d.2, 0., d.0) * (1. / long.max(0.01));
                let steps = (long / CELL).ceil() as i32;
                for k in 0..steps {
                    let t = k as f32 / steps as f32;
                    // Nobody walks along a ruler.
                    let s = gone + long * t;
                    let sway = 0.22 * (s * 0.9 + from.0).sin() + 0.12 * (s * 2.3 + from.2).sin();
                    tread(&mut ways, at + d * t + side * sway, long / steps as f32);
                }
                gone += long;
                at = next;
            }
        }
        let mut hands: HashMap<(i32, i32), Vec<V>> = HashMap::new();
        let mut touch = |p: V| hands.entry(block(p)).or_default().push(p);
        for d in &l.doors {
            // Beside the frame, on both sides and on both faces of the wall.
            let b = &d.shut;
            let along = if b.h.0 > b.h.2 { X * (b.h.0 + 0.22) } else { Z * (b.h.2 + 0.22) };
            for s in [-1., 1.] {
                touch(V(b.p.0, b.p.1 - b.h.1 + 1.08, b.p.2) + along * s);
            }
        }
        l.devices.iter().for_each(|d| touch(d.p));
        Self { ways, hands }
    }

    /// How worn a place is, 0 to 1. `n` is the direction the surface faces: floors know about
    /// feet and walls about hands.
    pub fn at(&self, p: V, n: V) -> f32 {
        if n.1 > 0.7 {
            let Some(map) = self.ways.get(&layer(p.1)) else { return 0. };
            let (x, z) = (p.0 / CELL - 0.5, p.2 / CELL - 0.5);
            let (i, j) = (x.floor() as i32, z.floor() as i32);
            let (s, t) = (x - i as f32, z - j as f32);
            // The top of a table is not walked on, even if there is a way through below it.
            let get = |i, j| index(i, j).map_or(0., |k| if p.1 < map[k][1] - DEEP + 0.4 { map[k][0] } else { 0. });
            let sum = (get(i, j) * (1. - s) + get(i + 1, j) * s) * (1. - t) + (get(i, j + 1) * (1. - s) + get(i + 1, j + 1) * s) * t;
            return 1. - (-0.6 * sum).exp();
        }
        if n.1.abs() > 0.3 {
            return 0.;
        }
        let (i, j) = block(p);
        let near = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (i + a, j + b))).filter_map(|k| self.hands.get(&k)).flatten();
        let greasy = near.map(|q| {
            let d = p - *q;
            // Only the face of the wall the thing is on.
            if d.dot(n).abs() > 0.35 {
                return 0.;
            }
            let flat = (d - n * d.dot(n)).flat().len();
            (-(flat / 0.24).powi(2) - (d.1 / 0.30).powi(2)).exp()
        });
        greasy.fold(0., f32::max)
    }
}
/// One step of the length `long` at `p`, felt on the squares around it.
fn tread(ways: &mut HashMap<i32, Vec<[f32; 2]>>, p: V, long: f32) {
    let reach = (WIDE * 1.7 / CELL).ceil() as i32;
    let (x, z) = ((p.0 / CELL).floor() as i32, (p.2 / CELL).floor() as i32);
    // On a stair the next step may already belong to the next layer.
    let (low, high) = (layer(p.1 - 0.3), layer(p.1 + 0.5));
    for number in low..=high {
        let map = ways.entry(number).or_insert_with(|| vec![[0.; 2]; (HALF * HALF * 4) as usize]);
        for j in -reach..=reach {
            for i in -reach..=reach {
                let mid = V((x + i) as f32 * CELL + CELL * 0.5 - p.0, 0., (z + j) as f32 * CELL + CELL * 0.5 - p.2);
                if let Some(k) = index(x + i, z + j) {
                    // Added up along a straight way, this is 1 in the middle of it.
                    map[k][0] += (-mid.dot(mid) / (WIDE * WIDE)).exp() * long / (WIDE * 1.7725);
                    map[k][1] = map[k][1].max(p.1 + DEEP);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_are_worn_where_people_walk_and_walls_are_greasy_beside_doors() {
        let l = level();
        let t = Traces::new(l);
        // Everybody's round leaves a trace under every post that can be reached.
        let (mut worn, mut posts) = (0, 0);
        for s in l.cast.iter().filter(|s| s.route.len() > 2) {
            for post in &s.route {
                posts += 1;
                worn += (t.at(post.p, Y) > 0.2) as usize;
            }
        }
        assert!(posts > 50 && worn * 10 > posts * 9, "{worn} of {posts} posts are worn");
        // Not everything is worn: that would be the same as nothing.
        let places: Vec<f32> = l.nav.regions().filter(|r| r.0.1 > 4. && r.0.1 < 24.).map(|r| t.at(r.0, Y)).collect();
        let calm = places.iter().filter(|w| **w < 0.15).count();
        assert!(calm * 4 > places.len(), "only {calm} of {} places are calm", places.len());
        let d = &l.doors[0].shut;
        let (n, along) = if d.h.0 > d.h.2 { (Z, X * (d.h.0 + 0.2)) } else { (X, Z * (d.h.2 + 0.2)) };
        let hand = V(d.p.0, d.p.1 - d.h.1 + 1.1, d.p.2) + along;
        assert!(t.at(hand, n) > 0.8);
        assert!(t.at(hand + Y * 1.2, n) < 0.05 && t.at(hand + along.unit() * 1.2, n) < 0.05);
    }
}

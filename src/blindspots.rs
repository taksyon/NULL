//! Eyes in the ceiling: searches the whole mission for places where the eyes of the player would be inside something
//! that is drawn: a vault that hangs lower than its solid, tiles below a ceiling, a pipe that
//! nobody made solid.
//!
//! The rules know only boxes. What one sees is made of triangles, and nothing forces the two to
//! agree. So this goes wherever a crouched body can get to from the start, by foot, by hand or by
//! Glitch, and looks at every triangle around the eyes there: standing, crouched, at the top of
//! a jump, and leaning to all four sides.
use super::*;
use std::collections::HashMap;

/// Metres between two places that are tried.
const STEP: f32 = 0.25;
/// From the eye to the corner of the nearest plane that is drawn, with the widest view there is.
const LENS: f32 = 0.11;
/// The box that is searched.
const LOW_END: V = V(-44., -8., -76.);
const HIGH_END: V = V(40., 34., 30.);
/// Squares that the triangles are sorted into.
const SQUARE: f32 = 0.5;

struct Seen {
    corners: Vec<[V; 3]>,
    squares: HashMap<(i32, i32, i32), Vec<u32>>,
}
fn square(p: V) -> (i32, i32, i32) {
    let f = |x: f32| (x / SQUARE).floor() as i32;
    (f(p.0), f(p.1), f(p.2))
}
impl Seen {
    fn new() -> Self {
        let mut s = Seen { corners: vec![], squares: HashMap::new() };
        for ((_, floor, _), cell) in fittings::scenery(level()).cells {
            // Dust, screws and wires are as thin as hairs: they never fill a picture.
            if floor == fittings::STREET || fittings::reach(floor).1 < 1e9 {
                continue;
            }
            for i in (0..cell.batch.count()).step_by(4) {
                let q = [0, 1, 2, 3].map(|k| cell.batch.place(i + k));
                for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                    if mesh::cross(t[1] - t[0], t[2] - t[0]).len() > 1e-7 {
                        s.add(t);
                    }
                }
            }
        }
        s
    }
    fn add(&mut self, t: [V; 3]) {
        let n = self.corners.len() as u32;
        let low = lowest(t) - V(LENS, LENS, LENS);
        let high = highest(t) + V(LENS, LENS, LENS);
        let (a, b) = (square(low), square(high));
        for x in a.0..=b.0 {
            for y in a.1..=b.1 {
                for z in a.2..=b.2 {
                    self.squares.entry((x, y, z)).or_default().push(n);
                }
            }
        }
        self.corners.push(t);
    }
    /// Something closer to the eye than the picture begins.
    fn touching(&self, eye: V) -> Option<u32> {
        let near = |t: &[V; 3]| (closest(eye, t) - eye).len() < LENS;
        self.squares.get(&square(eye))?.iter().copied().find(|n| near(&self.corners[*n as usize]))
    }
    /// Is this more than a wire, a rod or a lamp? Then the eye is still in it `r` metres further on.
    fn wide(&self, eye: V, r: f32) -> bool {
        [X, X * -1., Z, Z * -1.].iter().filter(|d| {
            let p = eye + **d * r;
            self.touching(p).is_some() || self.between(p - Y * 0.5, p).is_some()
        }).count() > 2
    }
    /// Something between two points, one straight above the other.
    fn between(&self, low: V, high: V) -> Option<u32> {
        let (a, b) = (square(low), square(high));
        (a.1..=b.1).find_map(|y| {
            self.squares.get(&(a.0, y, a.2))?.iter().copied().find(|n| {
                let t = &self.corners[*n as usize];
                let side = |a: V, b: V| (b.0 - a.0) * (low.2 - a.2) - (b.2 - a.2) * (low.0 - a.0);
                let w = [side(t[1], t[2]), side(t[2], t[0]), side(t[0], t[1])];
                let sum = w[0] + w[1] + w[2];
                let inside = w.iter().all(|w| *w >= 0.) || w.iter().all(|w| *w <= 0.);
                inside && sum.abs() > 1e-7 && {
                    let y = (w[0] * t[0].1 + w[1] * t[1].1 + w[2] * t[2].1) / sum;
                    y > low.1 && y < high.1
                }
            })
        })
    }
}
fn lowest([a, b, c]: [V; 3]) -> V {
    V(a.0.min(b.0).min(c.0), a.1.min(b.1).min(c.1), a.2.min(b.2).min(c.2))
}
fn highest(t: [V; 3]) -> V {
    lowest(t.map(|p| p * -1.)) * -1.
}
/// The point of a triangle that is closest to `p`.
fn closest(p: V, [a, b, c]: &[V; 3]) -> V {
    let n = mesh::cross(*b - *a, *c - *a).unit();
    let flat = p - n * (p - *a).dot(n);
    let edges = [(*a, *b), (*b, *c), (*c, *a)];
    if edges.iter().all(|(u, v)| mesh::cross(*v - *u, flat - *u).dot(n) >= 0.) {
        return flat;
    }
    let on = |(u, v): (V, V)| u + (v - u) * ((p - u).dot(v - u) / (v - u).dot(v - u).max(1e-9)).clamp(0., 1.);
    edges.map(on).into_iter().min_by(|x, y| (*x - p).len().total_cmp(&(*y - p).len())).unwrap()
}

/// All places for the feet where at least a crouched body fits, reached through the air.
struct Air {
    size: [usize; 3],
    open: Vec<bool>,
    solids: Vec<Block>,
}
impl Air {
    fn new() -> Self {
        let solids: Vec<Block> = level().w.iter().copied()
            .filter(|b| !matches!(b.kind, Kind::Door | Kind::Vent | Kind::Body | Kind::Lift))
            .collect();
        let size = [HIGH_END.0 - LOW_END.0, HIGH_END.1 - LOW_END.1, HIGH_END.2 - LOW_END.2].map(|d| (d / STEP) as usize);
        let mut free = vec![true; size[0] * size[1] * size[2]];
        for b in &solids {
            let (low, high) = (b.p - b.h - V(LOW.0, 2. * LOW.1, LOW.2) - LOW_END, b.p + b.h + V(LOW.0, 0., LOW.2) - LOW_END);
            let span = |a: f32, z: f32, n: usize| ((a / STEP).floor() + 1.).max(0.) as usize..((z / STEP).ceil().max(0.) as usize).min(n);
            for x in span(low.0, high.0, size[0]) {
                for y in span(low.1, high.1, size[1]) {
                    for z in span(low.2, high.2, size[2]) {
                        free[(x * size[1] + y) * size[2] + z] = false;
                    }
                }
            }
        }
        let mut open = vec![false; free.len()];
        let at = |p: V| ((p.0 as usize) * size[1] + p.1 as usize) * size[2] + p.2 as usize;
        let mut todo = vec![at((level::START + Y - LOW_END) * (1. / STEP))];
        while let Some(i) = todo.pop() {
            if !free[i] || open[i] {
                continue;
            }
            open[i] = true;
            let (x, y, z) = (i / size[2] / size[1], i / size[2] % size[1], i % size[2]);
            for (inside, d) in [(x > 0, -((size[1] * size[2]) as isize)), (x + 1 < size[0], (size[1] * size[2]) as isize), (y > 0, -(size[2] as isize)), (y + 1 < size[1], size[2] as isize), (z > 0, -1), (z + 1 < size[2], 1)] {
                if inside {
                    todo.push((i as isize + d) as usize);
                }
            }
        }
        Air { size, open, solids }
    }
    /// The heights between which the feet can be over one point, from a floor to a ceiling.
    fn column(&self, x: usize, z: usize) -> Vec<(f32, f32)> {
        let p = V(x as f32 * STEP, 0., z as f32 * STEP) + LOW_END;
        let mut over: Vec<(f32, f32)> = self.solids.iter()
            .filter(|b| (b.p.0 - p.0).abs() < b.h.0 + LOW.0 && (b.p.2 - p.2).abs() < b.h.2 + LOW.2)
            .map(|b| (b.p.1 - b.h.1 - 2. * LOW.1, b.top()))
            .collect();
        over.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut top, mut free) = (f32::NAN, vec![]);
        for (low, high) in over {
            if low > top + 0.001 {
                free.push((top, low));
            }
            top = top.max(high);
        }
        free.push((top, top + 6.));
        free.retain(|(a, b)| {
            let first = ((a - LOW_END.1) / STEP).ceil().max(0.) as usize;
            let last = ((b - LOW_END.1) / STEP).floor().max(0.) as usize;
            !a.is_nan() && (first..=last.min(self.size[1] - 1)).any(|y| self.open[(x * self.size[1] + y) * self.size[2] + z])
        });
        free
    }
}

/// Every place where the eyes are inside of something: the feet, the eyes, what they do, and
/// the triangle.
fn blind_places(seen: &Seen, air: &Air) -> Vec<(V, V, &'static str, u32)> {
    let row = |x: usize| {
        let mut found = vec![];
        for z in 0..air.size[2] {
            for (low, high) in air.column(x, z) {
                // Nobody jumps higher than this from anywhere.
                let high = high.min(low + 2.6);
                let mut y = low;
                loop {
                    let feet = V(x as f32 * STEP + LOW_END.0, y, z as f32 * STEP + LOW_END.2);
                    let local = near(&air.solids, feet, HUMAN, 1.5);
                    let stands = !local.iter().any(|b| b.overlaps(bounds(feet, HUMAN)));
                    for (what, fits, bent) in [("standing", stands, 0.), ("crouched", true, 1.)] {
                        if !fits {
                            continue;
                        }
                        let up = V(feet.0, feet.1 + 1.62 - 0.62 * bent, feet.2);
                        let mut eye = up;
                        eye.1 -= headroom::duck(&local, feet, eye);
                        let (what, leans) = if y > low { ("jumping", "jumping") } else { (what, "leaning") };
                        let hit = seen.touching(eye).or_else(|| seen.between(feet + Y * 0.7, eye));
                        if let Some(n) = hit {
                            found.push((feet, eye, what, n));
                            continue;
                        }
                        for d in [X, X * -1., Z, Z * -1.] {
                            let lean = headroom::beside(&local, feet + Y * (1.5 - 0.55 * bent), d);
                            let mut eye = up + d * (0.5 * lean) - Y * (0.07 * lean);
                            eye.1 -= headroom::duck(&local, feet, eye);
                            if let Some(n) = seen.touching(eye) {
                                found.push((feet, eye, leans, n));
                                break;
                            }
                        }
                    }
                    if y >= high {
                        break;
                    }
                    y = (y + STEP).min(high);
                }
            }
        }
        found
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        let crew: Vec<_> = (0..12).map(|_| s.spawn(|| {
            let mut all = vec![];
            loop {
                let x = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if x >= air.size[0] {
                    return all;
                }
                all.extend(row(x));
            }
        })).collect();
        crew.into_iter().flat_map(|c| c.join().unwrap()).collect()
    })
}

#[test]
#[ignore = "a list to read, not a judgement"]
fn where_eyes_are_inside() {
    let clock = std::time::Instant::now();
    let (seen, air) = (Seen::new(), Air::new());
    println!("{} triangles, {} of {} places in {:?}", seen.corners.len(), air.open.iter().filter(|x| **x).count(), air.open.len(), clock.elapsed());
    let all = blind_places(&seen, &air);
    println!("{} blind places in {:?}", all.len(), clock.elapsed());
    // What one looks into, by its height and by whether it lies or stands: that finds ceilings.
    type Group<'a> = Vec<&'a (V, V, &'static str, u32)>;
    let mut groups: HashMap<(i32, i32, bool), Group> = HashMap::new();
    let only = std::env::var("WHAT").unwrap_or_default();
    let wide: Option<f32> = std::env::var("WIDE").ok().map(|r| r.parse().unwrap());
    for f in all.iter().filter(|f| only.split(',').any(|w| f.2.contains(w)) && wide.is_none_or(|r| seen.wide(f.1, r))) {
        let t = seen.corners[f.3 as usize];
        let n = mesh::cross(t[1] - t[0], t[2] - t[0]).unit();
        let high = (lowest(t).1 * 10.).round() as i32;
        groups.entry((fittings::storey(f.1.1), high, n.1.abs() > 0.5)).or_default().push(f);
    }
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by_key(|(k, g)| (k.0, -(g.len() as i32)));
    for (k, g) in groups.iter().filter(|g| g.1.len() > 9) {
        let count = |w: &str| g.iter().filter(|f| f.2 == w).count();
        let (a, z) = g.iter().fold((V(99., 99., 99.), V(-99., -99., -99.)), |(a, z), f| (lowest([a, f.1, f.1]), highest([z, f.1, f.1])));
        println!("{:>2} {:>5} (stand {} crouch {} lean {} jump {})  {} from {:.2}  eyes {a:.1?} to {z:.1?}", k.0, g.len(), count("standing"), count("crouched"), count("leaning"), count("jumping"), if k.2 { "lies  " } else { "stands" }, k.1 as f32 * 0.1);
        for i in [g.len() / 4, g.len() * 3 / 4] {
            let (feet, eye, what, n) = g[i];
            let t = seen.corners[*n as usize];
            println!("        {what} feet {:.2} {:.2} {:.2}  eye {:.2} {:.2} {:.2}  {:.2?} {:.2?} {:.2?}", feet.0, feet.1, feet.2, eye.0, eye.1, eye.2, t[0], t[1], t[2]);
        }
    }
}

/// What hangs below ceilings used to be a picture without a solid: eyes were in the vault of the
/// station, above the tiles of the offices and between the slats of the garden.
#[test]
fn eyes_stay_out_of_ceilings_and_out_of_everything_wide() {
    let (seen, air) = (Seen::new(), Air::new());
    let ways: Vec<&Block> = air.solids.iter().filter(|b| footing::overhead(b)).collect();
    let (mut up_there, mut standing) = (vec![], vec![]);
    let all = blind_places(&seen, &air);
    for f in all.iter().filter(|f| seen.wide(f.1, 0.35)) {
        let below = |b: &&&Block| (b.p - f.0).abs().0 < b.h.0 + LOW.0 && (b.p - f.0).abs().2 < b.h.2 + LOW.2;
        let onto = ways.iter().filter(below).any(|b| (0. ..1.4).contains(&(f.0.1 - b.top() + 0.01)));
        if onto {
            up_there.push(f);
        }
        if matches!(f.2, "standing" | "crouched") {
            standing.push(f);
        }
    }
    let list = |all: &[&(V, V, &str, u32)]| all.iter().step_by(all.len() / 12 + 1).map(|f| format!("{} at {:?}, eyes at {:?}, in {:?}\n", f.2, f.0, f.1, seen.corners[f.3 as usize])).collect::<String>();
    // Of some hundred thousand places. What is left are hoses, conduits and the rods that ducts hang
    // on, lamps over the desks of the offices, straps and a tarpaulin to brush against.
    println!("{} on girders and ducts, {} elsewhere", up_there.len(), standing.len());
    assert!(up_there.len() < 50, "{} places on girders and ducts:\n{}", up_there.len(), list(&up_there));
    assert!(standing.len() < 90, "{} places to stand:\n{}", standing.len(), list(&standing));
}

/// Every place that the test above counts, one line each, sorted so that neighbours follow each other.
#[test]
#[ignore = "a list to read, not a judgement"]
fn which_places_count() {
    let (seen, air) = (Seen::new(), Air::new());
    let ways: Vec<&Block> = air.solids.iter().filter(|b| footing::overhead(b)).collect();
    let mut lines = vec![];
    for f in blind_places(&seen, &air).iter().filter(|f| seen.wide(f.1, 0.35)) {
        let below = |b: &&&Block| (b.p - f.0).abs().0 < b.h.0 + LOW.0 && (b.p - f.0).abs().2 < b.h.2 + LOW.2;
        let onto = ways.iter().filter(below).find(|b| (0. ..1.4).contains(&(f.0.1 - b.top() + 0.01)));
        if onto.is_none() && !matches!(f.2, "standing" | "crouched") {
            continue;
        }
        let t = seen.corners[f.3 as usize];
        let (a, z) = (lowest(t), highest(t));
        let on = onto.map_or(String::new(), |b| format!("on {:?} top {:.2} at {:.1?} half {:.2?}", b.kind, b.top(), b.p, b.h));
        lines.push(format!("{} {:>6.1} {:>6.1} {:>6.2} {:8} eye {:.2} {:.2} {:.2} in {:.2?}..{:.2?} {on}", fittings::storey(f.1.1), f.0.0, f.0.2, f.0.1, f.2, f.1.0, f.1.1, f.1.2, a, z));
    }
    lines.sort();
    println!("{}", lines.join("\n"));
}

/// How far what is drawn hangs below the solid ceiling, in steps of 5 cm, as a map in letters:
/// `.` nothing, `a` up to 5 cm, `b` up to 10, and so on; a blank has no ceiling. FROM is the height above
/// which it looks, `PLACE="x0 x1 z0 z1"` the part of the world.
#[test]
#[ignore = "a map to read, not a judgement"]
fn what_hangs_below_the_ceiling() {
    let seen = Seen::new();
    let read = |name: &str, or: &str| -> Vec<f32> {
        std::env::var(name).unwrap_or(or.into()).split_whitespace().map(|n| n.parse().unwrap()).collect()
    };
    let (from, place) = (read("FROM", "-1.9")[0], read("PLACE", "-38 -19 -30 1"));
    let step = read("STEP", "0.5")[0];
    println!("from x {} to the right, every {step} m", place[0]);
    let mut z = place[2];
    while z <= place[3] {
        let mut x = place[0];
        let mut line = String::new();
        while x <= place[1] {
            let p = V(x + 0.03, from, z + 0.03);
            let top = level().w.iter().filter(|b| (b.p.0 - p.0).abs() < b.h.0 && (b.p.2 - p.2).abs() < b.h.2 && b.top() > p.1)
                .map(|b| b.p.1 - b.h.1).fold(99., f32::min);
            line.push(if top > 90. || top <= from { ' ' } else {
                // Halving finds the lowest of them.
                let (mut a, mut b) = (from, top - 0.005);
                if seen.between(p, V(p.0, b, p.2)).is_none() { '.' } else {
                    while b - a > 0.01 {
                        let mid = (a + b) * 0.5;
                        if seen.between(p, V(p.0, mid, p.2)).is_some() { b = mid } else { a = mid }
                    }
                    (b'a' + (((top - b) / 0.05) as u8).min(25)) as char
                }
            });
            x += step;
        }
        println!("{z:>7.1} {line}");
        z += step;
    }
}

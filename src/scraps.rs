//! What nobody sweeps up: butts beside a door, a cup against the wall, the letter somebody
//! dropped and ten others stepped on.
//!
//! Like wiring.rs this works without a list of places. Litter is not spread evenly: feet and
//! wind carry it out of the way, and it stays where a wall stops it. So this goes to the
//! points where somebody could walk, throws dice for how untidy the place is, looks for the
//! next wall, and lays a small group of things there that belong together. What was stepped
//! on is flat and stays in the open. None of it is solid.
use super::*;
use fittings::{skin::*, storey, Builder};
use std::f32::consts::{PI, TAU};
use Bit::*;

/// One kind of thing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Bit {
    Butts,
    Packet,
    Can,
    Trodden,
    Cup,
    Bottle,
    Shards,
    Caps,
    News,
    Flyer,
    Receipt,
    Letter,
    Form,
    Note,
    Ball,
    Bag,
    Carton,
    Meal,
    Crumbs,
    Gum,
    Cable,
    Ties,
    Screws,
    Pen,
    Glove,
    Mask,
    Leaves,
    Post,
    Folder,
    Rag,
}
/// Things that came to lie together.
type Group = &'static [Bit];

/// Every kind of place has its own rubbish: how many of a hundred points have some, what the
/// walls and corners collect, and what lies in the open.
struct Place {
    share: f32,
    walls: &'static [Group],
    open: &'static [Group],
}
/// Paper that the rain has soaked and shoes have trodden flat belongs to the ground of the
/// streets (paving.rs). Here is what has some height, and what is still dry along the walls.
const STREET: Place = Place {
    share: 0.20,
    walls: &[
        &[Butts, Butts, Packet],
        &[Butts, Cup, Can],
        &[News, Bag, Receipt],
        &[Meal, Can, Ball],
        &[Bottle, Shards, Caps],
        &[Carton, Bottle],
        &[Crumbs, Butts],
        &[Bag, Ball, Can],
        &[Cup, Ball, Flyer],
    ],
    open: &[&[Gum], &[Gum, Gum], &[Gum, Butts], &[Crumbs], &[Caps], &[Butts]],
};
const CELLAR: Place = Place {
    share: 0.24,
    walls: &[
        &[Crumbs, Crumbs],
        &[Cable, Ties, Screws],
        &[Butts, Can],
        &[Rag, Can],
        &[Carton, Bottle],
        &[News, Cup, Butts],
        &[Crumbs, Screws, Glove],
        &[Bag, Crumbs],
    ],
    open: &[&[Screws], &[Crumbs], &[Ties], &[Trodden], &[Form], &[Butts], &[Cable]],
};
/// Machines are kept clear of paper, by whoever does not want a fire.
const PLANT: Place = Place {
    share: 0.10,
    walls: &[&[Cable, Ties, Screws], &[Rag, Can], &[Crumbs, Screws, Glove], &[Cup, Butts]],
    open: &[&[Screws], &[Crumbs], &[Ties], &[Trodden], &[Cable]],
};
const LOBBY: Place = Place { share: 0.035, walls: &[&[Receipt], &[Flyer, Ball], &[Cup]], open: &[&[Receipt], &[Flyer], &[Form]] };
/// Few: most of what lies in the offices was put there on purpose (rooms/plan_offices.rs).
const OFFICES: Place = Place {
    share: 0.04,
    walls: &[&[Ball, Ball, Note], &[Pen, Letter], &[Cup, Ball], &[Letter, Form, Letter], &[Crumbs], &[Receipt, Pen], &[Cable, Ties]],
    open: &[&[Letter], &[Note], &[Pen], &[Ball], &[Form, Letter]],
};
const LABS: Place = Place {
    share: 0.07,
    walls: &[&[Glove, Ball], &[Mask], &[Form, Pen], &[Crumbs], &[Caps, Glove]],
    open: &[&[Glove], &[Form], &[Mask], &[Note]],
};
const ARCHIVE: Place = Place {
    share: 0.09,
    walls: &[&[Ties, Screws], &[Folder, Letter, Form, Letter, Form, Form], &[Cable, Ties], &[Cup, Ball], &[Form, Letter]],
    open: &[&[Ties], &[Screws], &[Folder, Form, Letter, Form, Letter], &[Form]],
};
const GARDEN: Place = Place { share: 0.30, walls: &[&[Leaves], &[Leaves, Leaves], &[Leaves, Crumbs]], open: &[&[Leaves]] };
const HOMES: Place = Place {
    share: 0.20,
    walls: &[
        &[Bottle, Can],
        &[Butts, Packet, Can],
        &[News, Cup],
        &[Bag, Bottle, Ball],
        &[Crumbs],
        &[Carton, Bag],
        &[Meal, Ball],
        &[Mask, Receipt],
    ],
    open: &[&[Butts], &[Receipt], &[Crumbs], &[Flyer], &[Trodden]],
};
/// Letters that were pushed under a door, or fell out of the box.
const DOORMAT: Place = Place { share: 0.35, walls: &[&[Post], &[Post, Flyer]], open: &[&[Post], &[Post, Flyer]] };

fn place(l: &Level, p: V) -> Option<&'static Place> {
    let indoors = l.zones.iter().find(|z| z.holds(p + Y)).is_some_and(|z| z.open < 0.5);
    if crate::homes::inside(p) {
        let door = l.doors.iter().any(|d| (d.shut.p - p).flat().len() < 1.1 && (d.shut.p.1 - p.1).abs() < 1.6);
        return Some(if door { &DOORMAT } else { &HOMES });
    }
    Some(match storey(p.1) {
        -1 if p.0 > -18. && p.2 < -36. => &PLANT,
        -1 => &CELLAR,
        5.. => return None,
        _ if !indoors => &STREET,
        0 => &LOBBY,
        1 => &OFFICES,
        2 => &LABS,
        3 => &ARCHIVE,
        _ => &GARDEN,
    })
}

/// Dice that always fall the same way for the same place.
struct Dice(std::cell::Cell<i32>);
impl Dice {
    fn next(&self) -> f32 {
        self.0.set(self.0.get() + 1);
        rand(self.0.get())
    }
    /// Around 0, seldom beyond 1 or below -1.
    fn near(&self) -> f32 {
        (self.next() + self.next() - 1.) * 1.1
    }
    fn pick<T: Copy>(&self, list: &[T]) -> T {
        list[(self.next() * list.len() as f32) as usize % list.len()]
    }
}

pub(super) fn run(b: &mut Builder, l: &Level) {
    let traces = traces::Traces::new(l);
    for (k, node) in l.nav.nodes.iter().enumerate() {
        let dice = Dice(std::cell::Cell::new(k as i32 * 331));
        let Some(place) = place(l, *node).filter(|p| dice.next() < p.share) else { continue };
        // Only what is close by can be in the way.
        let near: Vec<&Block> = l.w.iter().filter(|s| (s.p.0 - node.0).abs() < s.h.0 + 3.2 && (s.p.2 - node.2).abs() < s.h.2 + 3.2).collect();
        // Not on the shaft of a lift, in water, or in the only way through a grate.
        if near.iter().any(|s| matches!(s.kind, Kind::Lift | Kind::Vent | Kind::Grid) && (s.p - *node).flat().len() < 2.4) {
            continue;
        }
        if l.pools.iter().any(|(a, c)| node.0 > a.0 - 1.5 && node.0 < c.0 + 1.5 && node.2 > a.2 - 1.5 && node.2 < c.2 + 1.5 && node.1 < c.1 + 0.3) {
            continue;
        }
        // The next wall, and another one across from it if this is a corner.
        let eye = *node + Y * 0.1;
        let gap = |way: V| near.iter().map(|s| s.ray(eye, way)).fold(9., f32::min);
        let ways = [X, Z, X * -1., Z * -1.];
        let gaps = ways.map(gap);
        let i = (0..4).min_by(|a, b| gaps[*a].total_cmp(&gaps[*b])).unwrap_or(0);
        let against = gaps[i] < 1.8 && dice.next() < 0.85;
        // Most of what lies in the open is gone by the next morning.
        if !against && dice.next() > 0.36 {
            continue;
        }
        let (way, along) = (ways[i], ways[(i + 1) % 4]);
        let mid = if against {
            let j = if gaps[(i + 1) % 4] < gaps[(i + 3) % 4] { (i + 1) % 4 } else { (i + 3) % 4 };
            let aside = if gaps[j] < 1.4 { ways[j] * (gaps[j] - 0.24) } else { along * (dice.near() * 0.7) };
            *node + way * (gaps[i] - 0.16) + aside
        } else {
            *node + V(dice.near(), 0., dice.near()) * 0.8
        };
        let group = dice.pick(if against { place.walls } else { place.open });
        let mut heap = Heap { dice, parts: Vec::new(), shade: fittings::shelter(mid + Y), dim: 1., low: mid, high: mid };
        for bit in group {
            // Along the wall they are strewn wide, away from it hardly at all.
            let reach = if group.len() > 1 { 0.34 } else { 0. };
            let aside = along * (heap.dice.near() * reach);
            let off = heap.dice.near() * reach;
            let p = mid + aside + way * if against { -off.abs() * 0.7 } else { off };
            let Some(y) = floor(&near, V(p.0, node.1, p.2)) else { continue };
            let p = V(p.0, y, p.2);
            // Whatever stood up here has been kicked away long ago.
            if !against && !bit.flat() && traces.at(p, Y) > 0.35 {
                continue;
            }
            // The light in corners is known only for walls and floors.
            let wall = near.iter().map(|s| s.ray(p + Y * 0.1, way)).fold(9., f32::min);
            heap.dim = 0.58 + 0.42 * (wall / 0.5).min(1.);
            heap.lay(*bit, p + Y * 0.002);
        }
        heap.done(b);
    }
    b.traces = Some(traces);
}

/// How high the floor is at a point, if it is level and free there.
fn floor(near: &[&Block], p: V) -> Option<f32> {
    let at = |x: f32, z: f32| {
        let from = p + V(x, 0.45, z);
        from.1 - near.iter().map(|s| s.ray(from, Y * -1.)).fold(9., f32::min)
    };
    let y = at(0.003, 0.002);
    let level = [(0.13, 0.12), (-0.13, 0.12), (0.12, -0.13), (-0.12, -0.13)].iter().all(|(x, z)| (at(*x, *z) - y).abs() < 0.004);
    let free = !near.iter().any(|s| s.holds(V(p.0, y + 0.06, p.2)));
    (level && free && (y - p.1).abs() < 0.35).then_some(y)
}

impl Bit {
    /// Flat enough to stay where people walk.
    fn flat(self) -> bool {
        matches!(self, Butts | Trodden | Shards | Caps | News | Flyer | Receipt | Letter | Form | Note | Crumbs | Gum | Ties | Screws | Glove | Mask | Leaves | Post)
    }
}

/// A group while it is being built: one batch for every surface, so that it takes only a few
/// places on the lightmap.
struct Heap {
    dice: Dice,
    parts: Vec<(f32, Batch)>,
    shade: f32,
    /// How much darker than out in the room it is here.
    dim: f32,
    low: V,
    high: V,
}
/// Colour and gloss.
pub(super) type Look = (u32, f32);
/// Paper and plastic: plaster without its joints, see hall.frag.
pub(super) const fn soft(tint: u32, gloss: f32) -> Look {
    (tint, 3. + gloss)
}
/// Paper with something on it. `kind` is one of the eight of `printed` in surfaces.glsl, and
/// `chance` (0 to 1) makes this sheet different from all others.
pub(super) fn paper(tint: u32, kind: usize, chance: f32) -> Look {
    (tint, 6. + (kind as f32 + 0.05 + 0.9 * chance) / 8.)
}
pub(super) const PAGES: [u32; 5] = [0x8f8a7a, 0x7d7a70, 0x97907c, 0x6f6a5e, 0x86806a];

/// Any four corners, seen from the side `out` points to. Two may be the same.
pub(super) fn facet(batch: &mut Batch, c: [V; 4], out: V) {
    let n = cross(c[1] - c[0], c[2] - c[0]).unit();
    let (c, n) = if n.dot(out) < 0. { ([c[0], c[3], c[2], c[1]], n * -1.) } else { (c, n) };
    batch.normal(n.0, n.1, n.2);
    c.iter().for_each(|p| batch.vertex(*p));
}
/// A sheet of paper around `mid`: its right, its top, and its width and height. One side of it
/// stands up by `lift`, the one in the direction `from`.
pub(super) fn sheet(batch: &mut Batch, mid: V, (right, up): (V, V), (wide, tall): (f32, f32), (lift, from): (f32, f32)) {
    let out = cross(right, up);
    let n = if lift > 0.004 { 4 } else { 1 };
    // From the lower left corner, 0 to 1 in both directions.
    let high = |s: f32, t: f32| lift * (((s * 2. - 1.) * from.cos() + (t * 2. - 1.) * from.sin() - 0.2) / 1.15).clamp(0., 1.).powi(2);
    for i in 0..n * n {
        let (d, s, t) = (1. / n as f32, (i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
        let corners = [(s, t), (s + d, t), (s + d, t + d), (s, t + d)];
        for (s, t) in corners {
            let (a, b) = ((high(s + 0.05, t) - high(s - 0.05, t)) / (0.1 * wide), (high(s, t + 0.05) - high(s, t - 0.05)) / (0.1 * tall));
            let n = (out - right * a - up * b).unit();
            batch.normal(n.0, n.1, n.2);
            batch.vertex(mid + right * ((s - 0.5) * wide) + up * ((t - 0.5) * tall) + out * high(s, t));
        }
        batch.rims(corners.map(|(s, t)| [s * wide, (1. - s) * wide, t * tall, (1. - t) * tall]));
    }
}

impl Heap {
    fn done(self, b: &mut Builder) {
        let (mid, size) = ((self.low + self.high) * 0.5, self.high - self.low);
        for (skin, part) in self.parts {
            b.round(mid, size, skin, |batch| batch.append(part, O));
        }
    }
    fn part(&mut self, skin: f32, look: Look) -> &mut Batch {
        let i = self.parts.iter().position(|p| p.0 == skin).unwrap_or_else(|| {
            let mut batch = Batch::default();
            batch.tex(skin, self.shade, 0.);
            self.parts.push((skin, batch));
            self.parts.len() - 1
        });
        let dim = |shift: u32| ((look.0 >> shift & 255) as f32 * self.dim) as u32;
        let batch = &mut self.parts[i].1;
        batch.color(dim(16) << 16 | dim(8) << 8 | dim(0), look.1);
        batch
    }
    fn grow(&mut self, p: V) {
        self.low = V(self.low.0.min(p.0), self.low.1.min(p.1), self.low.2.min(p.2));
        self.high = V(self.high.0.max(p.0), self.high.1.max(p.1), self.high.2.max(p.2));
    }
    /// Any four corners, seen from the side `out` points to.
    fn facet(&mut self, skin: f32, look: Look, c: [V; 4], out: V) {
        facet(self.part(skin, look), c, out);
        c.iter().for_each(|p| self.grow(*p));
    }
    /// A sheet that lies on the floor. `lift` is how far one side of it curls up.
    fn page(&mut self, at: V, turn: f32, (wide, tall): (f32, f32), look: Look, lift: f32) {
        let (right, up) = (V(turn.cos(), 0., turn.sin()), V(turn.sin(), 0., -turn.cos()));
        let from = self.dice.next() * TAU;
        sheet(self.part(PLASTER, look), at + Y * 0.002, (right, up), (wide, tall), (lift, from));
        for (s, t) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            self.grow(at + right * (s * wide) + up * (t * tall));
        }
        self.grow(at + Y * (0.002 + lift));
    }
    /// Something round that begins at `at` and points along `way`. `rings` are distance and
    /// radius, `n` the number of sides.
    fn lathe(&mut self, skin: f32, look: Look, at: V, way: V, rings: &[(f32, f32)], n: usize) {
        let way = way.unit();
        let u = cross(way, if way.1.abs() < 0.9 { Y } else { X }).unit();
        let v = cross(way, u);
        let out = |i: usize| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            u * c + v * s
        };
        let batch = self.part(skin, look);
        for pair in rings.windows(2) {
            let ((z, r), (z1, r1)) = (pair[0], pair[1]);
            for i in 0..n {
                for (k, along, wide) in [(i, z, r), (i + 1, z, r), (i + 1, z1, r1), (i, z1, r1)] {
                    let m = (out(k) * (z1 - z) - way * (r1 - r)).unit();
                    batch.normal(m.0, m.1, m.2);
                    batch.vertex(at + way * along + out(k) * wide);
                }
            }
        }
        let long = rings.iter().map(|r| r.0).fold(0., f32::max);
        let fat = rings.iter().map(|r| r.1).fold(0., f32::max);
        for p in [at, at + way * long] {
            self.grow(p - V(fat, fat, fat));
            self.grow(p + V(fat, fat, fat));
        }
    }
    /// A cable or a string that wanders over the floor.
    fn rope(&mut self, look: Look, at: V, r: f32, (steps, step): (i32, f32), bend: f32) {
        let (mut p, mut a) = (at + Y * r, self.dice.next() * TAU);
        let mut curl = (self.dice.next() - 0.5) * bend;
        for _ in 0..steps {
            let next = p + V(a.cos(), 0., a.sin()) * step;
            self.lathe(LEATHER, look, p, next - p, &[(-0.1 * r, r), (step + 0.1 * r, r)], if r > 0.003 { 6 } else { 4 });
            curl += (self.dice.next() - 0.5) * bend * 0.5;
            a += curl;
            p = next;
        }
    }
    /// A lump with flat facets: crumpled paper, a crumb of concrete.
    fn lump(&mut self, skin: f32, look: Look, at: V, r: f32, rough: f32) {
        // An icosahedron out of three golden rectangles, bent out of shape.
        const G: f32 = 1.618;
        let mut c = [O; 12];
        for (i, p) in c.iter_mut().enumerate() {
            let (a, b) = (if i % 2 == 0 { 1. } else { -1. }, if i / 2 % 2 == 0 { G } else { -G });
            let d = [V(0., a, b), V(a, b, 0.), V(b, 0., a)][i / 4].unit();
            let q = d * (r * (1. - rough * self.dice.next()));
            *p = at + V(q.0, (q.1 + r * 0.72).max(0.), q.2);
        }
        let mid = at + Y * (r * 0.6);
        for i in 0..12 {
            for j in i + 1..12 {
                for k in j + 1..12 {
                    // Neighbours are the corners with the same distance. Told from the unbent form.
                    let unit = |i: usize| {
                        let (a, b) = (if i % 2 == 0 { 1. } else { -1. }, if i / 2 % 2 == 0 { G } else { -G });
                        [V(0., a, b), V(a, b, 0.), V(b, 0., a)][i / 4]
                    };
                    let edge = |i, j| (unit(i) - unit(j)).len() < 2.1;
                    if edge(i, j) && edge(j, k) && edge(i, k) {
                        self.facet(skin, look, [c[i], c[j], c[k], c[k]], (c[i] + c[j] + c[k]) * (1. / 3.) - mid);
                    }
                }
            }
        }
    }
    /// A soft thing that fell down and stayed as it fell: a bag, a rag. `high` in the middle.
    fn drape(&mut self, skin: f32, look: Look, at: V, (wide, tall): (f32, f32), high: f32) {
        const N: usize = 6;
        let turn = self.dice.next() * TAU;
        let (u, v) = (V(turn.cos(), 0., turn.sin()), V(turn.sin(), 0., -turn.cos()));
        let mut grid = [[O; N + 1]; N + 1];
        for (i, row) in grid.iter_mut().enumerate() {
            for (j, p) in row.iter_mut().enumerate() {
                let (s, t) = (i as f32 / N as f32 * 2. - 1., j as f32 / N as f32 * 2. - 1.);
                // The outline is ragged, and folds run across.
                let r = (s * s + t * t).sqrt().max(0.01);
                let square = s.abs().max(t.abs()) / r;
                let pull = (0.72 + 0.28 * square) * (0.82 + 0.3 * self.dice.next());
                let rim = (1. - s.abs().max(t.abs())).min(0.67) * 1.5;
                let h = high * rim * (0.25 + 0.95 * self.dice.next());
                *p = at + u * (s * wide * 0.5 * pull) + v * (t * tall * 0.5 * pull) + Y * (0.003 + h);
            }
        }
        // Cloth and thin plastic have folds, not facets: every corner looks where its neighbours
        // say, and leans a little towards the ceiling, or half of the thing would be black.
        let out = |i: usize, j: usize| {
            let n = cross(grid[i][(j + 1).min(N)] - grid[i][j.saturating_sub(1)], grid[(i + 1).min(N)][j] - grid[i.saturating_sub(1)][j]).unit();
            (n * n.1.signum() + Y * 0.35).unit()
        };
        for i in 0..N {
            for j in 0..N {
                for (i, j) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                    mesh::emit(self.part(skin, look), grid[i][j], out(i, j));
                    self.grow(grid[i][j]);
                }
            }
        }
    }
    /// A small box that has seen better days. The lid may have something printed on it.
    fn carton(&mut self, at: V, turn: f32, size: V, look: Look, print: Option<Look>) {
        let (u, v) = (V(turn.cos(), 0., turn.sin()), V(turn.sin(), 0., -turn.cos()));
        let mut c = [O; 8];
        for (i, p) in c.iter_mut().enumerate() {
            let f = |bit: usize| if i >> bit & 1 == 1 { 0.5 } else { -0.5 };
            let j = || (self.dice.next() - 0.5) * 0.16;
            *p = at + u * ((f(0) + j()) * size.0) + v * ((f(2) + j()) * size.2) + Y * ((f(1) + 0.5) * (size.1 * (0.8 + j() * 2.)));
        }
        let mid = at + Y * (size.1 * 0.4);
        for f in [[0, 1, 3, 2], [4, 5, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]] {
            let q = f.map(|i| c[i]);
            self.facet(PLASTER, look, q, (q[0] + q[2]) * 0.5 - mid);
        }
        self.facet(PLASTER, print.unwrap_or(look), [c[2], c[3], c[7], c[6]], Y);
        if let (true, Some((_, batch))) = (print.is_some(), self.parts.iter_mut().find(|p| p.0 == PLASTER)) {
            let (w, h) = (size.0, size.2);
            batch.rims([[0., w, 0., h], [w, 0., 0., h], [w, 0., h, 0.], [0., w, h, 0.]]);
        }
    }

    /// Put one thing down at a point of the floor.
    fn lay(&mut self, bit: Bit, at: V) {
        let turn = self.dice.next() * TAU;
        let way = V(turn.cos(), 0., turn.sin());
        let lift = |d: f32, high: f32| if d < 0.45 { 0. } else { high * (d - 0.45) / 0.55 };
        match bit {
            Butts => {
                for _ in 0..3 + (self.dice.next() * 5.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.13 + Y * 0.003;
                    let a = self.dice.next() * TAU;
                    let (way, long) = (V(a.cos(), 0.04, a.sin()), 0.006 + 0.022 * self.dice.next());
                    let filter = self.dice.pick(&[0x8f6b3c, 0x9a7a4e, 0x8a8578]);
                    self.lathe(PLASTER, soft(filter, 0.95), p, way, &[(0., 0.), (0., 0.0037), (0.018, 0.0038)], 5);
                    self.lathe(PLASTER, soft(0x8d897e, 0.95), p, way, &[(0.018, 0.0036), (0.018 + long, 0.0030)], 5);
                    self.lathe(PLASTER, soft(0x1d1a18, 1.), p, way, &[(0.018 + long, 0.0030), (0.022 + long, 0.)], 5);
                }
            }
            Packet => {
                let tint = self.dice.pick(&[0x7c7a74, 0x5a1f1d, 0x23402f, 0x1c1d22, 0x6b5a2c]);
                let flat = 0.35 + 0.65 * self.dice.next();
                let print = paper(tint, 3, self.dice.next());
                self.carton(at, turn, V(0.055, 0.022 * flat, 0.088), soft(tint, 0.55), Some(print));
            }
            Can => {
                let tint = self.dice.pick(&[0x8c2f29, 0x2c5f66, 0x9aa0a3, 0x8a7428, 0x2b2f52]);
                let rings = [(0., 0.), (0.003, 0.022), (0., 0.026), (0.007, 0.0325), (0.107, 0.0325), (0.115, 0.027)];
                self.lathe(PLATE, (tint, 0.5), at + Y * 0.032, way, &rings, 12);
                self.lathe(PLATE, (0x9aa0a3, 0.55), at + Y * 0.032, way, &[(0.115, 0.027), (0.112, 0.024), (0.112, 0.)], 12);
            }
            Trodden => {
                let tint = self.dice.pick(&[0x7c2f2b, 0x2d5d63, 0x8a8f92, 0x7d6a2a]);
                let up = Y + V(self.dice.near(), 0., self.dice.near()) * 0.10;
                self.lathe(PLATE, (tint, 0.6), at, up, &[(0., 0.036), (0.004, 0.038), (0.010, 0.034)], 12);
                self.lathe(PLATE, (0x8a8f92, 0.6), at, up, &[(0.010, 0.034), (0.013, 0.028), (0.010, 0.025), (0.010, 0.)], 12);
            }
            Cup => {
                let p = at + Y * 0.034;
                let paint = self.dice.pick(&[0x8b857a, 0x7f7a70, 0x4b3a2c, 0x2f4a48]);
                let down = (way - Y * 0.13).unit();
                self.lathe(PLASTER, soft(paint, 0.75), p, down * -1., &[(0., 0.040), (0.088, 0.028), (0.088, 0.)], 12);
                if self.dice.next() < 0.6 {
                    self.lathe(PLASTER, soft(0x5b4630, 0.95), p, down * -1., &[(0.022, 0.0385), (0.062, 0.0330)], 12);
                }
                if self.dice.next() < 0.5 {
                    // The lid came off and rolled away.
                    let q = at + V(-way.2, 0., way.0) * 0.12 + Y * 0.001;
                    self.lathe(PLASTER, soft(0x8a8881, 0.35), q, Y, &[(0., 0.043), (0.006, 0.042), (0.007, 0.036), (0.012, 0.034), (0.012, 0.)], 12);
                }
                self.lathe(PLASTER, soft(0x15100c, 0.9), p, down, &[(0., 0.040), (-0.004, 0.)], 12);
            }
            Bottle => {
                let glass = soft(self.dice.pick(&[0x18241a, 0x2a1a0d, 0x26302f]), 0.12);
                let p = at + Y * 0.031;
                self.lathe(PLASTER, glass, p, way, &[(0., 0.), (0., 0.027), (0.004, 0.031), (0.125, 0.031), (0.150, 0.022), (0.168, 0.0135), (0.215, 0.0125), (0.216, 0.0145), (0.226, 0.0145), (0.226, 0.)], 12);
                let label = self.dice.pick(&[0x7a7264, 0x5d2a24, 0x33473f, 0x77683c]);
                self.lathe(PLASTER, soft(label, 0.8), p, way, &[(0.035, 0.0314), (0.100, 0.0314)], 12);
            }
            Shards => {
                let glass = soft(self.dice.pick(&[0x18241a, 0x2a1a0d, 0x26302f]), 0.10);
                for _ in 0..8 + (self.dice.next() * 8.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.17 + Y * 0.002;
                    let r = 0.004 + 0.022 * self.dice.next() * self.dice.next();
                    let a = self.dice.next() * TAU;
                    let mut c = [O; 3];
                    for (i, c) in c.iter_mut().enumerate() {
                        let a = a + (i as f32 + 0.6 * self.dice.next()) * TAU / 3.;
                        *c = p + V(a.cos(), 0., a.sin()) * r + Y * (0.35 * r * self.dice.next());
                    }
                    self.facet(PLASTER, glass, [c[0], c[1], c[2], c[2]], Y);
                }
            }
            Caps => {
                for _ in 0..1 + (self.dice.next() * 3.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.12;
                    let tint = self.dice.pick(&[0x8b8e90, 0x7a2a25, 0x7d6a2a, 0x23262b]);
                    self.lathe(PLATE, (tint, 0.6), p, Y, &[(0., 0.0145), (0.0045, 0.0130), (0.0058, 0.0115), (0.0058, 0.)], 10);
                }
            }
            News => {
                let tint = self.dice.pick(&[0x77736a, 0x6b675c, 0x7d7560]);
                for k in 0..2 {
                    let look = paper(tint, 2, self.dice.next());
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * (0.05 * k as f32) + Y * (0.0015 * (1 - k) as f32);
                    let l = lift(self.dice.next(), 0.05);
                    self.page(p, turn + 0.35 * self.dice.near() * k as f32, (0.275, 0.375), look, l);
                }
            }
            Flyer | Receipt | Letter | Form | Note => {
                let tint = self.dice.pick(&PAGES);
                let (size, kind, curl) = match bit {
                    Flyer => ((0.105, 0.210), 3, 0.02),
                    Receipt => ((0.057, 0.09 + 0.12 * self.dice.next()), 4, 0.035),
                    Letter => ((0.210, 0.297), 0, 0.045),
                    Form => ((0.210, 0.297), 1, 0.045),
                    _ => ((0.076, 0.076), 7, 0.018),
                };
                let tint = if bit == Note { self.dice.pick(&[0x8d7f3a, 0x8a6a3a, 0x5f7d6a]) } else { tint };
                let look = paper(tint, kind, self.dice.next());
                let l = lift(self.dice.next(), curl);
                self.page(at, turn, size, look, l);
            }
            Ball => {
                let r = 0.020 + 0.017 * self.dice.next();
                let tint = self.dice.pick(&PAGES);
                self.lump(PLASTER, soft(tint, 1.), at, r, 0.42);
            }
            Bag => {
                let (tint, gloss) = self.dice.pick(&[(0x14161a, 0.30), (0x6d6f70, 0.38), (0x273449, 0.34), (0x5b5f55, 0.40)]);
                let size = (0.30 + 0.14 * self.dice.next(), 0.24 + 0.14 * self.dice.next());
                let high = 0.05 + 0.05 * self.dice.next();
                self.drape(PLASTER, soft(tint, gloss), at, size, high);
            }
            Rag => {
                let tint = self.dice.pick(&[0x4a4238, 0x3a2f2a, 0x37424d]);
                self.drape(CARPET, soft(tint, 1.), at, (0.34, 0.27), 0.035);
            }
            Carton => {
                // A box somebody trod flat, and slept on: the middle and its flaps.
                let tint = self.dice.pick(&[0x5c4a33, 0x4e3f2d, 0x62503a]);
                let (wide, tall) = (0.42 + 0.30 * self.dice.next(), 0.34 + 0.16 * self.dice.next());
                let v = V(turn.sin(), 0., -turn.cos());
                let look = paper(tint, 6, self.dice.next());
                self.page(at + Y * 0.002, turn, (wide, tall), look, 0.);
                for s in [-1., 1.] {
                    if self.dice.next() < 0.8 {
                        let look = paper(tint, 6, self.dice.next());
                        let deep = 0.12 + 0.05 * self.dice.next();
                        let lean = turn + 0.05 * self.dice.near();
                        let l = 0.015 * self.dice.next() + 0.005;
                        self.page(at + v * (s * (tall + deep) * 0.5), lean, (wide * (0.93 + 0.05 * self.dice.next()), deep), look, l);
                    }
                }
            }
            Meal => {
                // Noodles to take away. The sticks lie beside the box.
                let tint = self.dice.pick(&[0x86806f, 0x6d2a24, 0x8a8472]);
                self.carton(at, turn, V(0.095, 0.085, 0.085), soft(tint, 0.6), None);
                for k in 0..2 {
                    let a = turn + 1.1 + 0.5 * self.dice.near();
                    let p = at + way * 0.10 + V(self.dice.near(), 0., self.dice.near()) * 0.04 + Y * (0.003 + 0.004 * k as f32);
                    self.lathe(WOOD, (0x7a5f3c, 0.9), p, V(a.cos(), 0., a.sin()), &[(0., 0.), (0., 0.0034), (0.21, 0.0022), (0.21, 0.)], 5);
                }
            }
            Crumbs => {
                for _ in 0..5 + (self.dice.next() * 7.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.24;
                    let r = 0.003 + 0.020 * self.dice.next().powi(3);
                    let tint = self.dice.pick(&[0x57585a, 0x6a665e, 0x4b4a48]);
                    if r > 0.007 {
                        self.lump(CONCRETE, (tint, 1.), p, r, 0.45);
                        continue;
                    }
                    // Too small to tell what it looks like: three sides will do.
                    let a = self.dice.next() * TAU;
                    let foot = |i: i32| p + V((a + i as f32 * TAU / 3.).cos(), 0., (a + i as f32 * TAU / 3.).sin()) * r;
                    let top = p + Y * (r * 1.3);
                    for i in 0..3 {
                        let (c, d) = (foot(i), foot(i + 1));
                        self.facet(CONCRETE, (tint, 1.), [c, d, top, top], (c + d) * 0.5 - p);
                    }
                }
            }
            Gum => {
                for _ in 0..4 + (self.dice.next() * 5.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.55 + Y * 0.001;
                    let (r, a) = (0.009 + 0.011 * self.dice.next(), self.dice.next() * TAU);
                    let c: [V; 6] = std::array::from_fn(|i| p + V((a + i as f32 * TAU / 6.).cos(), 0., (a + i as f32 * TAU / 6.).sin()) * (r * (0.8 + 0.3 * self.dice.next())));
                    let tint = self.dice.pick(&[0x141416, 0x1b1a1a, 0x232120]);
                    self.facet(PLASTER, soft(tint, 0.8), [c[0], c[1], c[2], c[3]], Y);
                    self.facet(PLASTER, soft(tint, 0.8), [c[3], c[4], c[5], c[0]], Y);
                }
            }
            Cable => {
                let tint = self.dice.pick(&[0x16181b, 0x4a1f1a, 0x1c3038]);
                let r = 0.003 + 0.004 * self.dice.next();
                self.rope((tint, 0.7), at, r, (10, 0.05), 0.9);
            }
            Ties => {
                for _ in 0..2 + (self.dice.next() * 3.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.14;
                    let tint = self.dice.pick(&[0x101114, 0x77766f]);
                    self.rope((tint, 0.5), p, 0.0014, (6, 0.018), 1.3);
                }
            }
            Screws => {
                for _ in 0..3 + (self.dice.next() * 5.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.15 + Y * 0.004;
                    let a = self.dice.next() * TAU;
                    let long = 0.012 + 0.022 * self.dice.next();
                    self.lathe(PLATE, (0x80858a, 0.6), p, V(a.cos(), -0.06, a.sin()), &[(0., 0.), (0., 0.0048), (0.0035, 0.0021), (long, 0.0014)], 6);
                }
            }
            Pen => {
                let tint = self.dice.pick(&[0x1c2a4a, 0x16171a, 0x571d1d, 0x7a776e]);
                let p = at + Y * 0.0045;
                self.lathe(PLASTER, soft(tint, 0.35), p, way, &[(0., 0.), (0., 0.0036), (0.004, 0.0046), (0.118, 0.0046)], 7);
                self.lathe(PLATE, (0x9a9da0, 0.4), p, way, &[(0.118, 0.0046), (0.134, 0.0016), (0.139, 0.0006)], 7);
            }
            Glove => {
                // Thin rubber, pulled off in a hurry: a wide cuff, the flat palm, and fingers that
                // kept some air and point wherever they like.
                let look = soft(self.dice.pick(&[0x3f5563, 0x74777a, 0x3a4a5c]), 0.62);
                let side = V(-way.2, 0., way.0);
                // How far along, half the width, and how high the middle stands.
                let rows = [(-0.125, 0.047, 0.006), (-0.075, 0.041, 0.010), (-0.020, 0.046, 0.013), (0.035, 0.046, 0.011)];
                let rows = rows.map(|(a, w, h)| (at + way * a + side * (0.006 * self.dice.near()), w * (0.86 + 0.18 * self.dice.next()), h * (0.5 + self.dice.next())));
                for pair in rows.windows(2) {
                    let ((p, w, h), (q, x, j)) = (pair[0], pair[1]);
                    for s in [-1., 1.] {
                        self.facet(PLASTER, look, [p + side * (s * w), q + side * (s * x), q + Y * j, p + Y * h], Y);
                    }
                }
                for k in 0..5 {
                    let thumb = k == 4;
                    let root = if thumb { rows[2].0 - side * 0.036 } else { rows[3].0 + side * (0.0215 * k as f32 - 0.0322) };
                    let long = if thumb { 0.056 } else { [0.060, 0.074, 0.078, 0.070][k] };
                    let mut a = if thumb { -0.8 } else { 0. } + turn + 0.22 * self.dice.near();
                    let (mut p, mut w) = (root - way * 0.004, 0.0108);
                    for i in 0..3 {
                        let d = V(a.cos(), 0., a.sin());
                        let (q, x) = (p + d * (long / 3.), if i == 2 { 0.0045 } else { w * 0.93 });
                        let s = V(-d.2, 0., d.0);
                        let (h, j) = (Y * (0.008 - 0.0015 * i as f32), Y * if i == 2 { 0.003 } else { 0.0065 - 0.0015 * i as f32 });
                        self.facet(PLASTER, look, [p - s * w, q - s * x, q + j, p + h], Y - s * 0.6);
                        self.facet(PLASTER, look, [p + s * w, q + s * x, q + j, p + h], Y + s * 0.6);
                        a += 0.55 * self.dice.near();
                        (p, w) = (q, x);
                    }
                }
            }
            Mask => {
                let look = soft(self.dice.pick(&[0x55707a, 0x7d7f7c, 0x202226]), 0.95);
                let side = V(-way.2, 0., way.0);
                let h = [0.003, 0.012, 0.006, 0.014, 0.004].map(|y| y + 0.006 * self.dice.next());
                for i in 0..4 {
                    let row = |k: usize, s: f32| at + way * (s * 0.085) + side * (-0.045 + 0.0225 * k as f32) + Y * h[k];
                    self.facet(PLASTER, look, [row(i, -1.), row(i, 1.), row(i + 1, 1.), row(i + 1, -1.)], Y);
                }
                for s in [-1., 1.] {
                    let mut last = at + way * (s * 0.085) - side * 0.04;
                    for k in 1..=6 {
                        let t = k as f32 / 6.;
                        let next = at + way * (s * (0.085 + 0.05 * (t * PI).sin())) + side * (-0.04 + 0.08 * t);
                        self.lathe(PLASTER, look, last + Y * 0.003, next - last, &[(0., 0.0013), ((next - last).len(), 0.0013)], 4);
                        last = next;
                    }
                }
            }
            Leaves => {
                for _ in 0..5 + (self.dice.next() * 8.) as i32 {
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.38 + Y * 0.003;
                    let (a, r) = (self.dice.next() * TAU, 0.018 + 0.022 * self.dice.next());
                    let (d, s) = (V(a.cos(), 0., a.sin()) * r, V(-a.sin(), 0., a.cos()) * (r * 0.52));
                    let tint = self.dice.pick(&[0x3b2a16, 0x2d2412, 0x33301a, 0x4a3215, 0x232c16]);
                    let (tip, up) = (Y * (r * 0.55 * self.dice.next()), Y * (r * 0.30 * self.dice.next()));
                    self.facet(PLASTER, soft(tint, 0.75), [p - d, p - s + up, p + d + tip, p + d + tip], Y);
                    self.facet(PLASTER, soft(tint, 0.75), [p - d, p + d + tip, p + s + up, p + s + up], Y);
                }
            }
            Post => {
                for k in 0..2 + (self.dice.next() * 4.) as i32 {
                    let tint = self.dice.pick(&[0x8f8a7a, 0x7a6a4c, 0x868378, 0x6b5238]);
                    let look = paper(tint, 5, self.dice.next());
                    let p = at + V(self.dice.near(), 0., self.dice.near()) * 0.10 + Y * (0.0012 * k as f32);
                    self.page(p, turn + 0.7 * self.dice.near(), (0.220, 0.110), look, 0.);
                }
            }
            Folder => {
                let tint = self.dice.pick(&[0x6f5c3a, 0x5d4a34, 0x3b4a50]);
                let look = paper(tint, 5, self.dice.next());
                self.page(at, turn, (0.235, 0.320), look, 0.02);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Builder {
        let l = level();
        let mut b = Builder::new(&l.w);
        run(&mut b, l);
        b
    }

    #[test]
    fn the_street_is_dirty_and_the_penthouse_is_not() {
        let b = all();
        // Without Lethe House in the east, where nobody sweeps on any floor.
        let count = |level: i32| b.cells.iter().filter(|(k, _)| k.1 == level && k.0 < 6).map(|(_, c)| c.patches.len()).sum::<usize>();
        let counts: Vec<usize> = (-1..6).map(count).collect();
        assert!(counts[0] > 60 && counts[1] > 100, "{counts:?}");
        // Offices, laboratories and the archive get swept, but not well. Nobody lets anything
        // lie around upstairs.
        assert!(counts[2..5].iter().all(|n| (10..counts[1]).contains(n)), "{counts:?}");
        assert_eq!(counts[6], 0, "{counts:?}");
        assert!(counts.iter().sum::<usize>() < 4000, "{counts:?}");
        // The graphics card reads all of it whenever somebody is near.
        let corners: usize = b.cells.values().map(|c| c.batch.count()).sum();
        assert!(corners < 450_000, "{corners} corners of litter");
    }
    #[test]
    fn litter_gathers_along_the_walls_and_not_where_people_walk() {
        let b = all();
        let l = level();
        let traces = b.traces.as_ref().expect("the map of ways is kept for the light");
        let mut ways: Vec<f32> = Vec::new();
        for c in b.cells.values() {
            for i in (0..c.batch.count()).step_by(4) {
                ways.push(traces.at(c.batch.place(i), Y));
            }
        }
        let share = |list: &[f32]| list.iter().filter(|w| **w > 0.5).count() as f32 / list.len() as f32;
        let floors: Vec<f32> = l.nav.nodes.iter().map(|p| traces.at(*p, Y)).collect();
        assert!(share(&ways) < share(&floors) * 0.8, "{} of the litter, {} of the floor", share(&ways), share(&floors));
    }
}

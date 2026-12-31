//! What the towers around the platform look like: fronts, balconies, corridors, pipes,
//! machines, laundry and signs.
//!
//! `outskirts.rs` says where they stand. Here each gets one of eight ways of building
//! (`STYLES`): old flats, a brick hotel, offices, a block with open corridors, steel capsules,
//! floors full of machines, plain glass, and the staircases of all of them. The windows
//! themselves are not built. city.frag works them out for every pixel, with a reveal, a frame,
//! and a room behind the pane that shifts as one walks by. What stands out from the wall is
//! real, because that is what one sees from the side and against the light.
//!
//! Everything is collected first ([`Mason`]). Only when it is known what shines out there is
//! the light worked out for all of it (cityglow.rs).
use super::cityglow::{Glow, Map, Plot, Shine};
use super::*;
use crate::outskirts::{self, Tower};

/// Kinds of surface, see city.frag.
pub(super) mod kind {
    pub const FRONT: f32 = 0.;
    pub const STONE: f32 = 1.;
    pub const LIGHT: f32 = 2.;
    pub const BOARD: f32 = 3.;
}
// Materials of the interiors, by their place in `hall::MATERIALS`.
pub(super) const CONCRETE: f32 = 0.;
pub(super) const PLASTER: f32 = 1.;
pub(super) const BRICK: f32 = 7.;
pub(super) const PLATE: f32 = 9.;
pub(super) const RIBBED: f32 = 11.;

/// A way of building fronts. In metres where nothing else is said.
struct Style {
    /// Height of a storey, and about how wide the piece of wall is that belongs to one window.
    storey: f32,
    bay: f32,
    /// The opening: left and right as parts of the bay, bottom and top above the floor, and how
    /// far the glass lies behind the wall.
    opening: [f32; 5],
    /// Width of the frame, and panes next to and above each other. For capsules: the radius.
    frame: (f32, f32),
    /// Material, tint and brightness of the wall.
    wall: (f32, u32, f32),
    /// Share of windows with light in them, and of louvres that are open.
    lit: f32,
    open: f32,
    /// What is behind the openings: 0 homes, 1 offices, 2 a corridor, 3 machines, 4 capsules.
    form: f32,
    /// Bulbs (1) or cold tubes (0), how dirty the wall is, and how well the panes mirror.
    warm: f32,
    dirt: f32,
    gloss: f32,
}
pub(super) const FLATS: usize = 0;
pub(super) const HOTEL: usize = 1;
pub(super) const OFFICES: usize = 2;
pub(super) const CORRIDORS: usize = 3;
pub(super) const CAPSULES: usize = 4;
pub(super) const MACHINES: usize = 5;
pub(super) const GLASS: usize = 6;
pub(super) const STAIRS: usize = 7;
const STYLES: [Style; 8] = [
    Style { storey: 3.1, bay: 3.2, opening: [0.23, 0.77, 0.92, 2.42, 0.20], frame: (0.055, 2.1), wall: (PLASTER, 0x9a958a, 0.62), lit: 0.20, open: 0., form: 0., warm: 0.75, dirt: 1., gloss: 0.45 },
    Style { storey: 3.4, bay: 2.7, opening: [0.26, 0.74, 0.78, 2.66, 0.28], frame: (0.05, 2.2), wall: (BRICK, 0x8d6552, 0.58), lit: 0.16, open: 0., form: 0., warm: 0.95, dirt: 1., gloss: 0.45 },
    Style { storey: 3.9, bay: 1.5, opening: [0.03, 0.97, 0.72, 3.42, 0.05], frame: (0.035, 1.1), wall: (PLATE, 0x6d747c, 0.42), lit: 0.15, open: 0., form: 1., warm: 0.25, dirt: 0.8, gloss: 0.75 },
    Style { storey: 3.0, bay: 3.4, opening: [0., 1., 1.08, 2.76, 1.55], frame: (0.05, 1.1), wall: (CONCRETE, 0x8f918c, 0.60), lit: 0.30, open: 0., form: 2., warm: 0.4, dirt: 1., gloss: 0.4 },
    Style { storey: 2.6, bay: 2.6, opening: [0.2, 0.8, 0.5, 2.1, 0.16], frame: (0.05, 0.68), wall: (PLATE, 0xa4a49c, 0.62), lit: 0.24, open: 0., form: 4., warm: 0.85, dirt: 0.9, gloss: 0.45 },
    Style { storey: 4.6, bay: 4.4, opening: [0.12, 0.88, 0.9, 3.9, 0.3], frame: (0.05, 1.1), wall: (CONCRETE, 0x7d8084, 0.52), lit: 0.28, open: 0.30, form: 3., warm: 1., dirt: 1., gloss: 0.4 },
    Style { storey: 4.1, bay: 3.0, opening: [0.01, 0.99, 0.82, 4.0, 0.03], frame: (0.03, 2.1), wall: (PLATE, 0x3a4046, 0.40), lit: 0.11, open: 0., form: 1., warm: 0.35, dirt: 0.5, gloss: 1. },
    Style { storey: 1.55, bay: 2.6, opening: [0.22, 0.78, 0.42, 1.28, 0.10], frame: (0.05, 2.1), wall: (CONCRETE, 0x83857f, 0.55), lit: 0.86, open: 0., form: 0., warm: 0.02, dirt: 1., gloss: 0.4 },
];
/// The same as rows of numbers for city.frag.
pub(super) fn styles() -> [[f32; 4]; 32] {
    let mut rows = [[0.; 4]; 32];
    for (s, row) in STYLES.iter().zip(rows.chunks_mut(4)) {
        let [left, right, sill, head, deep] = s.opening;
        let panes = if s.form == 4. { s.frame.1 } else { s.frame.1.floor() + (s.frame.1.fract() * 10.).round() / 10. };
        row[0] = [s.storey, left, right, deep];
        row[1] = [sill, head, s.frame.0, panes];
        row[2] = [s.wall.0, s.wall.2, s.lit, s.open];
        row[3] = [s.form, s.warm, s.dirt, s.gloss];
    }
    rows
}

/// Material, colour, and whether water stands on it.
#[derive(Clone, Copy)]
pub(super) struct Skin(pub f32, pub u32, pub f32);
pub(super) const DARK: Skin = Skin(PLATE, 0x2a2f35, 0.3);
pub(super) const STEEL: Skin = Skin(PLATE, 0x474d54, 0.3);
pub(super) const RUST: Skin = Skin(PLATE, 0x5a4034, 0.3);
pub(super) const BLACK: Skin = Skin(PLATE, 0x0e1013, 0.);
pub(super) const SHEET: Skin = Skin(RIBBED, 0x575a58, 0.2);

/// Repeatable random number from 0 to 1.
pub(super) fn chance(i: i32) -> f32 {
    let mut z = (i as u32).wrapping_mul(0x9e37_79b1);
    z = (z ^ (z >> 15)).wrapping_mul(0x85eb_ca6b);
    z = (z ^ (z >> 13)).wrapping_mul(0xc2b2_ae35);
    (z ^ (z >> 16)) as f32 / u32::MAX as f32
}

/// One face with four corners, before it is lit.
struct Piece {
    at: [V; 4],
    n: [V; 4],
    tint: u32,
    tag: [f32; 4],
    /// Too small to be made out from the other side of the platform.
    fine: bool,
    /// The thick, pale shape of a cable, which only low quality draws (farlines.rs).
    twin: bool,
}
struct Front {
    plot: Plot,
    tint: u32,
    tag: [f32; 4],
    bay: f32,
}
/// A lamp over wet ground, which one sees a second time upside down in it (traffic.rs).
pub(super) struct Mirrored {
    pub lamp: V,
    pub light: V,
    /// How high the ground is, and where it ends: west, east, north, south.
    pub ground: f32,
    pub area: [f32; 4],
}
/// Collects walls, things and lights, and lights them all at the end.
pub(super) struct Mason {
    pieces: Vec<Piece>,
    fronts: Vec<Front>,
    pub shines: Vec<Shine>,
    pub wet: Vec<Mirrored>,
    pub signs: Vec<neon::Hung>,
    pub fine: bool,
    /// What is built now is the thick shape of a cable for low quality.
    twin: bool,
    /// What lies on level faces from now on. Below 1: that much pigeon mess. Above it: sheets
    /// of roofing felt, and the mess on them.
    pub top: f32,
    /// Longest side of one piece, in metres. The light on it can only change from end to end.
    pub long: f32,
    /// Parts of the present wall where nothing may stick out, because a sign or a screen hangs
    /// there: from and to along the wall, from and to in height.
    keep: Vec<[f32; 4]>,
    /// The box that holds every place a camera can be.
    eyes: (V, V),
}
/// What a mason leaves behind.
pub(super) struct Built {
    pub coarse: Batch,
    /// Beams, pipes and ledges, small things, and what is thinner than a finger is long.
    pub slim: Batch,
    pub fine: Batch,
    pub thin: Batch,
    /// The thick shapes of cables for low quality: those seen from afar, and the fine ones.
    pub twins: [Batch; 2],
    pub glow: Glow,
    pub map: Map,
    pub wet: Vec<Mirrored>,
    pub signs: Vec<neon::Hung>,
}

impl Mason {
    pub fn new(eyes: (V, V)) -> Self {
        Self { pieces: Vec::new(), fronts: Vec::new(), shines: Vec::new(), wet: Vec::new(), signs: Vec::new(), fine: false, twin: false, top: 0., long: 4.5, keep: Vec::new(), eyes }
    }
    /// Can anybody ever see a surface here that faces `n`?
    fn seen(&self, p: V, n: V) -> bool {
        let (low, high) = self.eyes;
        let best = V(if n.0 > 0. { high.0 } else { low.0 }, if n.1 > 0. { high.1 } else { low.1 }, if n.2 > 0. { high.2 } else { low.2 });
        (best - p).dot(n) > 0.
    }
    /// Would something on this part of the wall get in the way of a sign?
    fn keeps(&self, u0: f32, u1: f32, y0: f32, y1: f32) -> bool {
        self.keep.iter().any(|k| u0 < k[1] && u1 > k[0] && y0 < k[3] && y1 > k[2])
    }
    fn face(&mut self, at: [V; 4], n: [V; 4], tint: u32, tag: [f32; 4]) {
        if (0..4).any(|i| self.seen(at[i], n[i])) {
            // Counter-clockwise for whoever looks at it. That is how the graphics card knows what
            // faces away, and leaves it out (city.rs).
            let away = cross(at[2] - at[0], at[3] - at[1]).dot(n[0] + n[2]) < 0.;
            let turn = |c: [V; 4]| if away { [c[0], c[3], c[2], c[1]] } else { c };
            self.pieces.push(Piece { at: turn(at), n: turn(n), tint, tag, fine: self.fine, twin: self.twin });
        }
    }
    /// A flat piece. Long ones are cut up, so that the light on them can change on the way.
    pub fn sheet(&mut self, p: V, u: V, v: V, n: V, skin: Skin) {
        let (a, b) = ((u.len() / self.long).ceil().max(1.), (v.len() / self.long).ceil().max(1.));
        let (u, v) = (u * (1. / a), v * (1. / b));
        for i in 0..a as i32 {
            for j in 0..b as i32 {
                let p = p + u * i as f32 + v * j as f32;
                let top = if n.1 > 0.7 { self.top } else { 0. };
                self.face([p, p + u, p + u + v, p + v], [n; 4], skin.1, [kind::STONE, skin.0, skin.2, top]);
            }
        }
    }
    /// A box from its lowest and highest corners.
    pub fn block(&mut self, a: V, z: V, skin: Skin) {
        let low = V(a.0.min(z.0), a.1.min(z.1), a.2.min(z.2));
        let high = V(a.0.max(z.0), a.1.max(z.1), a.2.max(z.2));
        self.boxed(low, high, |m, p, u, v, n| m.sheet(p, u, v, n, skin));
    }
    /// The six sides of a box, each as a corner, two edges and where it faces.
    fn boxed(&mut self, low: V, high: V, mut side: impl FnMut(&mut Self, V, V, V, V)) {
        let size = high - low;
        for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
            for s in [0., 1.] {
                let p = low + n * (s * size.dot(n));
                let n = n * (s * 2. - 1.);
                if self.seen(p, n) {
                    side(self, p, u * size.dot(u), v * size.dot(v), n);
                }
            }
        }
    }
    /// A shining box. `power` 1 is bright. `beat`: it breathes that many times a second.
    pub fn lamp(&mut self, mid: V, size: V, color: u32, power: f32, beat: f32, start: f32) {
        self.boxed(mid - size * 0.5, mid + size * 0.5, |m, p, u, v, n| {
            m.face([p, p + u, p + u + v, p + v], [n; 4], color, [kind::LIGHT, power, beat, start]);
        });
    }
    /// Something round that shines: a bulb, or a paper lantern. `r` wide and `tall` high,
    /// from its middle.
    pub fn lantern(&mut self, mid: V, r: f32, tall: f32, color: u32, power: f32) {
        self.dome(mid, r, tall, color, [kind::LIGHT, power, 0., 0.]);
    }
    /// A warning light: red glass over a bulb that breathes, in a cage, on a post. `foot`: where
    /// the post stands.
    pub fn beacon(&mut self, foot: V, post: f32, r: f32, beat: f32, start: f32) {
        self.rod(foot, foot + Y * post, r * 0.35, DARK);
        let p = foot + Y * post;
        self.pipe(p, p + Y * (r * 0.5), r * 1.15, r * 1.05, 10, DARK);
        self.dome(p + Y * (r * 1.3), r * 0.82, r * 1.0, 0xff2a20, [kind::LIGHT, 1.3, beat, start]);
        for (x, z) in [(1., 0.), (0., 1.)] {
            let side = V(x, 0., z) * (r * 1.02);
            let (low, high) = (p + Y * (r * 0.5), p + Y * (r * 2.0));
            for s in [-1., 1.] {
                self.pipe(low + side * s, high + side * s, r * 0.06, r * 0.06, 4, DARK);
                self.pipe(high + side * s, high + Y * (r * 0.5), r * 0.06, r * 0.06, 4, DARK);
            }
        }
    }
    fn dome(&mut self, mid: V, r: f32, tall: f32, color: u32, tag: [f32; 4]) {
        const ROUND: i32 = 8;
        let ring = |i: i32, j: i32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / ROUND as f32).sin_cos();
            let (y, h) = (j as f32 * 0.6).sin_cos();
            (mid + V(s * h * r, y * tall, c * h * r), V(s * h, y, c * h).unit())
        };
        for i in 0..ROUND {
            for j in -2..2 {
                let [a, b, c, d] = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| ring(i, j));
                self.face([a.0, b.0, c.0, d.0], [a.1, b.1, c.1, d.1], color, tag);
            }
        }
    }
    /// A window with a curtain and light behind it. `p`: its lower left corner.
    pub fn cloth_light(&mut self, p: V, u: V, v: V, n: V, color: u32, power: f32) {
        self.face([p, p + u, p + u + v, p + v], [n; 4], color, [kind::LIGHT, power, 0., 1000. + p.1]);
    }
    /// Milky glass with a little light behind it.
    pub fn glass_light(&mut self, p: V, u: V, v: V, n: V, color: u32, power: f32) {
        self.face([p, p + u, p + u + v, p + v], [n; 4], color, [kind::LIGHT, power, 0., 0.]);
    }
    /// A round bar. Thin ones have five sides, thick ones twelve.
    pub fn rod(&mut self, a: V, z: V, r: f32, skin: Skin) {
        self.pipe(a, z, r, r, if r > 0.4 { 14 } else if r > 0.09 { 8 } else { 5 }, skin);
    }
    pub fn pipe(&mut self, a: V, z: V, r0: f32, r1: f32, sides: i32, skin: Skin) {
        let long = (z - a).len();
        if long < 0.01 {
            return;
        }
        let d = (z - a) * (1. / long);
        let u = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
        let v = cross(d, u);
        let parts = (long / 5.).ceil() as i32;
        let round = |i: i32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            u * c + v * s
        };
        // Which way it runs and how thick it is, for the texture. What runs askew is seen from the
        // nearest side.
        let along = [d.0, d.1, d.2].iter().position(|c| c.abs() > 0.98);
        let tag = [kind::STONE, skin.0, 0., along.map_or(0., |i| -1. - i as f32 - r0.min(0.99))];
        for k in 0..parts {
            let (s, e) = (k as f32 / parts as f32, (k + 1) as f32 / parts as f32);
            let (p, q) = (a + (z - a) * s, a + (z - a) * e);
            let (r, t) = (r0 + (r1 - r0) * s, r0 + (r1 - r0) * e);
            for i in 0..sides {
                let (n, m) = (round(i), round(i + 1));
                self.face([p + n * r, p + m * r, q + m * t, q + n * t], [n, m, m, n], skin.1, tag);
            }
        }
        if r0.max(r1) > 0.05 {
            for (p, r, n) in [(a, r0, d * -1.), (z, r1, d)] {
                for i in 0..sides / 2 {
                    let (i, j) = (i * 2, i * 2 + 2);
                    self.face([p, p + round(i) * r, p + round(i + 1) * r, p + round(j) * r], [n; 4], skin.1, tag);
                }
            }
        }
    }
    /// A cable that hangs in a curve, `sag` metres lower in the middle.
    pub fn cable(&mut self, a: V, z: V, sag: f32, r: f32) {
        let at = |t: f32| a + (z - a) * t - Y * (sag * 4. * t * (1. - t));
        let n = if (z - a).len() > 9. { 14 } else { 6 };
        for i in 0..n {
            let (p, q) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
            self.pipe(p, q, r, r, 4, Skin(PLATE, 0x17191d, 0.));
            // Far away it is thinner than a dot of the screen: low quality gets a thicker one.
            if r <= farlines::THIN {
                let wide = farlines::radius(r);
                self.twin = true;
                self.pipe(p, q, wide, wide, 4, Skin(PLATE, 0x17191d, 0.));
                self.twin = false;
            }
        }
    }
    /// A round thing seen from the front, like a fan behind its grille.
    pub fn disc(&mut self, mid: V, right: V, up: V, r: f32, sides: i32, skin: Skin) {
        let n = cross(right, up);
        let at = |i: i32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            mid + (right * c + up * s) * r
        };
        for i in 0..sides / 2 {
            let i = i * 2;
            self.face([mid, at(i), at(i + 1), at(i + 2)], [n; 4], skin.1, [kind::STONE, skin.0, 0., 0.]);
        }
    }
    /// Windows in one of the `STYLES` on a part of a wall. `step`: metres between two places
    /// where the light is worked out.
    pub fn front(&mut self, w: &Wall, (u0, u1): (f32, f32), (y0, y1): (f32, f32), out: f32, style: usize, seed: i32, tint: u32, step: f32) -> f32 {
        let s = &STYLES[style];
        let wide = u1 - u0;
        let bay = wide / (wide / s.bay).round().max(1.);
        let from = w.at(u0, y0, out);
        let number = (chance(seed * 3 + 1) * 61.).floor() + (chance(seed * 5 + 2) * 16.).floor() / 16.;
        self.fronts.push(Front {
            plot: Plot { from, right: w.right * wide, up: Y * (y1 - y0), out: w.out, step },
            tint: mix(s.wall.1, tint),
            tag: [kind::FRONT, style as f32, from.dot(w.right), number],
            bay,
        });
        bay
    }
    /// Finish: work out the light on everything.
    pub fn build(self) -> Built {
        let glow = Glow::new(self.shines);
        let plots: Vec<Plot> = self.fronts.iter().map(|f| f.plot).collect();
        let map = Map::new(&plots, &glow);
        let mut coarse = Batch::default();
        for (f, [left, low, right, high]) in self.fronts.iter().zip(&map.places) {
            let p = &f.plot;
            coarse.color(f.tint, 1.);
            coarse.normal(p.out.0, p.out.1, p.out.2);
            for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                // Screens want to know where on them a point is.
                coarse.tag(if f.tag[0] == kind::BOARD { [f.tag[0], f.tag[1], x, y] } else { f.tag });
                coarse.vertex(p.from + p.right * x + p.up * y);
            }
            coarse.rims([(left, low), (right, low), (right, high), (left, high)].map(|(x, y)| [*x, *y, f.bay, 0.]));
        }
        // Small faces have the same light everywhere, large ones their own in every corner.
        let small = |p: &Piece| (p.at[2] - p.at[0]).len() < 1.6;
        let mut wanted = Vec::with_capacity(self.pieces.len() * 2);
        for p in self.pieces.iter().filter(|p| p.tag[0] == kind::STONE) {
            if small(p) {
                let mid = (p.at[0] + p.at[1] + p.at[2] + p.at[3]) * 0.25;
                wanted.push((mid, (p.n[0] + p.n[2]).unit()));
            } else {
                wanted.extend((0..4).map(|i| (p.at[i], p.n[i])));
            }
        }
        let mut light = glow.many(&wanted).into_iter();
        let (mut slim, mut fine, mut thin) = (Batch::default(), Batch::default(), Batch::default());
        let mut twins = [Batch::default(), Batch::default()];
        for p in &self.pieces {
            let side = |i: usize| (p.at[(i + 1) % 4] - p.at[i]).len();
            let across = side(0).max(side(2)).min(side(1).max(side(3)));
            let b = match p.fine {
                fine if p.twin => &mut twins[fine as usize],
                true if across < 0.05 => &mut thin,
                true => &mut fine,
                false if across < 0.3 => &mut slim,
                false => &mut coarse,
            };
            b.tag(p.tag);
            b.color(p.tint, 1.);
            for (at, n) in p.at.iter().zip(&p.n) {
                b.normal(n.0, n.1, n.2);
                b.vertex(*at);
            }
            if p.tag[0] == kind::STONE {
                let row = |c: V| [c.0, c.1, c.2, 1.];
                let lit = if small(p) { [row(light.next().unwrap()); 4] } else { std::array::from_fn(|_| row(light.next().unwrap())) };
                b.rims(lit);
            }
        }
        Built { coarse, slim, fine, thin, twins, glow, map, wet: self.wet, signs: self.signs }
    }
}
/// Two colours over each other, as if both were glass.
fn mix(a: u32, b: u32) -> u32 {
    let part = |shift: u32| (((a >> shift & 255) * (b >> shift & 255)) / 255) << shift;
    part(16) | part(8) | part(0)
}

/// One side of a tower: a flat coordinate system to place things on.
#[derive(Clone, Copy)]
pub(super) struct Wall {
    /// Lower left corner.
    pub from: V,
    /// Direction to the right as seen from outside.
    pub right: V,
    pub out: V,
    pub wide: f32,
}
impl Wall {
    /// `u` metres along the wall, `y` above the streets, `d` in front of it.
    pub fn at(&self, u: f32, y: f32, d: f32) -> V {
        V(self.from.0, y, self.from.2) + self.right * u + self.out * d
    }
    /// A box between two such points. If it sits right on the wall, it has no back.
    pub fn slab(&self, m: &mut Mason, a: (f32, f32, f32), z: (f32, f32, f32), skin: Skin) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2));
        let flat = a.2.min(z.2) == 0.;
        m.boxed(low, p + q - low, |m, p, u, v, n| {
            if !(flat && n.dot(self.out) < -0.5) {
                m.sheet(p, u, v, n, skin);
            }
        });
    }
    /// A shining box between two such points.
    pub fn lamp(&self, m: &mut Mason, a: (f32, f32, f32), z: (f32, f32, f32), color: u32, power: f32) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        m.lamp((p + q) * 0.5, (q - p).abs(), color, power, 0., 0.);
    }
}
/// The four sides of a box.
pub(super) fn walls(low: V, high: V) -> [Wall; 4] {
    let mid = (low + high) * 0.5;
    let half = (high - low) * 0.5;
    [(X, Z * -1.), (X * -1., Z), (Z, X), (Z * -1., X * -1.)].map(|(out, right)| {
        let wide = half.dot(right.abs()) * 2.;
        let face = mid + out * half.dot(out.abs());
        Wall { from: V(face.0, low.1, face.2) - right * (wide * 0.5), right, out, wide }
    })
}

// ---------------------------------------------------------------------------
// Towers
// ---------------------------------------------------------------------------

/// Between these heights somebody on the platform can make out small things.
const NEAR: (f32, f32) = (-34., 60.);

pub(super) const PINK: u32 = 0xff3680;
pub(super) const CYAN: u32 = 0x49dbe6;
pub(super) const AMBER: u32 = 0xffa648;
pub(super) const VIOLET: u32 = 0x8d62ff;
pub(super) const RED: u32 = 0xff4a3c;
pub(super) const GREEN: u32 = 0x5cf0a8;

/// Signs with letters above each other: tower, which way its wall faces, how far along it,
/// height, metres per row, text and colour. Few, large, and where one looks.
const BLADES: [(i32, V, f32, f32, f32, &str, u32); 17] = [
    (1, X, 1.6, 3.5, 1.75, "HOTEL", AMBER),
    (1, X, 20.6, 16., 1.35, "CLINIC", VIOLET),
    (2, X, 21., -7., 1.35, "KOMA", CYAN),
    (6, V(-1., 0., 0.), 2.2, 6., 1.5, "LOANS", RED),
    (7, V(0., 0., -1.), 4., 7., 1.6, "RAMEN", RED),
    (8, V(0., 0., -1.), 1.4, 24., 1.7, "SYNTH", PINK),
    (9, V(0., 0., -1.), 2.4, 5., 1.45, "EDEN", AMBER),
    (10, Z, 2.2, 15., 1.7, "SAKE", CYAN),
    (11, Z, 5.5, 31., 1.6, "SYNTH", VIOLET),
    (12, Z, 14.4, 11., 1.6, "PAWN", GREEN),
    (14, V(-1., 0., 0.), 26., 2., 1.7, "24H", RED),
    // Far down the avenue, as tall as houses.
    (50, V(0., 0., 1.), 3., 8., 2.7, "NOVA", CYAN),
    (54, V(0., 0., -1.), 24., 30., 3.1, "KOMA", PINK),
    (55, V(0., 0., -1.), 30., 14., 3.3, "AXON", AMBER),
    (58, V(0., 0., 1.), 24., 26., 3.0, "DREAMS", PINK),
    (62, V(0., 0., -1.), 4., 10., 2.8, "ZERO-K", CYAN),
    (59, V(0., 0., 1.), 5., 6., 3.4, "RAMEN", AMBER),
];

/// The big screens: tower, which way its wall faces, lower left corner, size, picture
/// (ledwall.glsl), colour, text.
pub(super) const SCREENS: [(i32, V, (f32, f32), (f32, f32), f32, u32, &str); 5] = [
    (1, X, (6., 9.5), (13., 19.5), 0., 0xff2f6e, "VOSS REMEMBERS"),
    (5, V(-1., 0., 0.), (12.5, 27.), (13., 19.5), 1., 0x35d6e8, "SELL A MEMORY"),
    (8, V(0., 0., -1.), (5.5, 12.), (13., 19.5), 4., 0x35d6e8, "WE KNOW YOU"),
    (10, Z, (5.4, 13.), (12., 18.), 2., 0xff8a2a, "FORGET MORE"),
    (13, V(0., 0., -1.), (8., 15.), (13., 19.5), 3., 0xb04cff, "LIVE TWICE"),
];

/// Everything out there that stands still.
pub(super) fn still(m: &mut Mason) {
    let towers = outskirts::towers();
    for t in &towers {
        tower(m, t);
    }
    m.long = 4.5;
    for &(seed, out, u, y, row, name, color) in &BLADES {
        let Some(w) = side(&towers, seed, out, y) else { continue };
        blade(m, &w, u, y, row, name, color);
    }
    for &(seed, out, corner, size, design, color, text) in &SCREENS {
        let Some(w) = side(&towers, seed, out, corner.1) else { continue };
        screen(m, &w, corner, size, design, color, text);
    }
}
/// The wall of a tower that faces `out`, at height `y`.
fn side(towers: &[Tower], seed: i32, out: V, y: f32) -> Option<Wall> {
    let t = towers.iter().find(|t| t.seed == seed)?;
    let (low, high) = t.tiers().into_iter().find(|(low, high)| low.1 <= y && y < high.1)?;
    walls(low, high).into_iter().find(|w| (w.out - out).len() < 0.1)
}

/// What `Mason::keep` holds for one wall. A pole with washing reaches as far out as a sign, and
/// a towel in front of neon looks like a hole in it.
fn kept(seed: i32, out: V) -> Vec<[f32; 4]> {
    let here = |s: i32, o: V| s == seed && (o - out).len() < 0.1;
    let blades = BLADES.iter().filter(|b| here(b.0, b.1)).map(|&(_, _, u, y, row, name, _)| {
        let tall = neon::find(name).map_or(name.len() as f32 * 0.95, |s| s.tall) * row;
        [u - 1.3, u + 1.3, y - 0.6, y + tall + 0.6]
    });
    let screens = SCREENS.iter().filter(|s| here(s.0, s.1)).map(|&(_, _, (u, y), (wide, tall), ..)| [u - 0.6, u + wide + 0.6, y - 2.6, y + tall + 0.6]);
    blades.chain(screens).collect()
}

fn tower(m: &mut Mason, t: &Tower) {
    let r = |k: i32| chance(t.seed * 337 + k);
    // Plaster in the colours it had when it was new, long ago.
    let tint = [0xfff4e4, 0xe4ecf4, 0xf6e2d2, 0xdfe8dc, 0xffffff][(r(0) * 4.99) as usize];
    let tiers = t.tiers();
    let step = if t.near { 0.9 } else { 4. };
    m.long = if t.near { 4.5 } else { 15. };
    let count = tiers.len();
    for (i, &(low, high)) in tiers.iter().enumerate() {
        // Set back a little further up: a ledge all around, with a kerb.
        for (k, w) in walls(low, high).into_iter().enumerate() {
            if !m.seen(w.from + w.right * (w.wide * 0.5), w.out) {
                continue;
            }
            let seed = t.seed * 13 + k as i32 * 5 + i as i32 * 3;
            let style = side_style(t, &w);
            let pier = if t.near { 0.9 } else { 0.6 };
            m.fine = false;
            for u in [0., w.wide - pier] {
                w.slab(m, (u, low.1, -0.2), (u + pier, high.1 - 0.04, 0.25), Skin(CONCRETE, 0x5b5e63, 0.));
            }
            let bay = m.front(&w, (pier, w.wide - pier), (low.1, high.1), 0., style, seed, tint, step);
            if t.near {
                m.keep = kept(t.seed, w.out);
                dress(m, &w, (pier, w.wide - pier), (low.1.max(NEAR.0), high.1.min(NEAR.1)), style, bay, seed);
                m.keep.clear();
            } else {
                sketch(m, &w, (low.1.max(-50.), high.1), seed);
            }
        }
        m.fine = false;
        let edge = if t.near { 1.1 } else { 0.8 };
        if t.size.1 > 0. {
            // The roof of this part, with a parapet around it. Where two faces look the same way
            // from exactly the same place, they flicker, so nothing here ends level with its
            // neighbour.
            m.block(V(low.0 - 0.15, high.1 - 0.26, low.2 - 0.15), V(high.0 + 0.15, high.1, high.2 + 0.15), Skin(CONCRETE, 0x3a3c40, 0.9));
            for w in walls(low, high) {
                w.slab(m, (-0.2, high.1 - 0.3, -0.12), (w.wide + 0.2, high.1 + edge, 0.2), Skin(CONCRETE, 0x5e6166, 0.4));
            }
            if i + 1 == count {
                crown(m, t, V(low.0, high.1, low.2), V(high.0, high.1, high.2));
            }
        } else {
            // The house on top brings its own floor. From far away the edge of that floor is left
            // out, and through the gap one would look into this hollow block.
            m.block(V(low.0 + 0.05, high.1, low.2), V(high.0, -0.02, high.2), Skin(PLATE, 0x343b46, 0.));
        }
    }
}
/// Blocks with corridors have them on two sides only. The other two are flats.
fn side_style(t: &Tower, w: &Wall) -> usize {
    if t.front == CORRIDORS && t.near && w.out.0 == 0. && t.seed == 2 {
        return FLATS;
    }
    t.front
}

/// Distant towers get by with a few ledges and pipes that break their outline.
fn sketch(m: &mut Mason, w: &Wall, (y0, y1): (f32, f32), seed: i32) {
    let r = |k: i32| chance(seed * 71 + k);
    let gap = 11. + 9. * r(0);
    let mut y = (y0 / gap).ceil() * gap;
    while y < y1 - 3. {
        w.slab(m, (-0.04, y, 0.), (w.wide + 0.04, y + 0.5, 0.45), Skin(CONCRETE, 0x4a4d52, 0.));
        y += gap;
    }
    for k in 0..2 {
        let u = 2. + r(4 + k) * (w.wide - 5.);
        w.slab(m, (u, y0, 0.), (u + 0.7 + r(8 + k), y0 + (y1 - y0) * (0.5 + 0.5 * r(6 + k)), 0.7), Skin(RIBBED, 0x4a4d50, 0.));
    }
}

/// What stands out from one wall of a near tower.
pub(super) fn dress(m: &mut Mason, w: &Wall, (u0, u1): (f32, f32), (y0, y1): (f32, f32), style: usize, bay: f32, seed: i32) {
    if y1 - y0 < 4. {
        return;
    }
    let storey = STYLES[style].storey;
    let bays = ((u1 - u0) / bay).round() as i32;
    let floors = (y0 / storey).ceil() as i32..((y1 - 1.) / storey).floor() as i32;
    let r = |i: i32, j: i32, k: i32| chance(seed * 7919 + i * 131 + j * 17 + k * 1009);
    // The left edge of a bay.
    let at = |i: i32| u0 + bay * i as f32;
    // Something large leans on the wall here: a screen or a sign.
    match style {
        FLATS => {
            // Some columns of windows have balconies, the others whatever people mounted.
            for i in 0..bays {
                let column = r(i, 0, 1) > 0.62;
                for j in floors.clone() {
                    let y = j as f32 * storey;
                    if column {
                        balcony(m, w, at(i) + 0.15, bay - 0.3, y, seed * 31 + i * 97 + j);
                    } else {
                        window_things(m, w, at(i), bay, y, &STYLES[style], seed * 37 + i * 89 + j);
                    }
                }
                // A drain between every two of them.
                if i > 0 && i % 2 == 0 {
                    drain(m, w, at(i), (y0, y1), storey, r(i, 0, 2));
                }
            }
            for j in floors.clone().filter(|j| j % 4 == 0) {
                w.slab(m, (u0, j as f32 * storey - 0.14, 0.), (u1, j as f32 * storey + 0.06, 0.16), Skin(CONCRETE, 0x5f6164, 0.));
            }
        }
        HOTEL => {
            for j in floors.clone() {
                let y = j as f32 * storey;
                for i in 0..bays {
                    // A stone below every window, and one across the top.
                    let [left, right, sill, head, _] = STYLES[style].opening;
                    let (a, z) = (at(i) + left * bay, at(i) + right * bay);
                    m.fine = true;
                    w.slab(m, (a - 0.1, y + sill - 0.12, 0.), (z + 0.1, y + sill, 0.11), Skin(CONCRETE, 0x777873, 0.));
                    w.slab(m, (a - 0.12, y + head, 0.), (z + 0.12, y + head + 0.2, 0.05), Skin(CONCRETE, 0x6b6c68, 0.));
                    m.fine = false;
                    window_things(m, w, at(i), bay, y, &STYLES[style], seed * 41 + i * 83 + j);
                }
                if j % 5 == 0 {
                    w.slab(m, (u0, y - 0.2, 0.), (u1, y + 0.1, 0.3), Skin(CONCRETE, 0x626360, 0.));
                    w.slab(m, (u0, y - 0.38, 0.), (u1, y - 0.2, 0.16), Skin(CONCRETE, 0x565754, 0.));
                }
            }
            fire_escape(m, w, u0 + bay * (bays - 2) as f32 - 0.7, &floors, storey);
            drain(m, w, u0 + bay * 2., (y0, y1), storey, 0.3);
            drain(m, w, u0 + bay * (bays - 3).max(3) as f32, (y0, y1), storey, 0.8);
        }
        OFFICES => {
            for i in 0..=bays / 2 {
                w.slab(m, (at(i * 2) - 0.05, y0, 0.), (at(i * 2) + 0.05, y1, 0.22), Skin(PLATE, 0x4a5056, 0.));
            }
            for j in floors.clone() {
                let y = j as f32 * storey;
                w.slab(m, (u0, y - 0.05, 0.), (u1, y + 0.03, 0.10), Skin(PLATE, 0x41474d, 0.));
                if j.rem_euclid(9) == 4 {
                    plant(m, w, (u0, u1), y, storey, seed + j);
                }
            }
        }
        CORRIDORS => {
            // The staircase: a shaft of its own in front of the corridors, with light all night.
            let shaft = bays / 2;
            for j in floors.clone() {
                let y = j as f32 * storey;
                w.slab(m, (u0, y - 0.25, 0.), (u1, y - 0.02, 0.13), Skin(CONCRETE, 0x6a6c68, 0.));
                m.fine = true;
                m.rod(w.at(u0, y + 1.16, 0.03), w.at(u1, y + 1.16, 0.03), 0.025, STEEL);
                for i in (0..bays).filter(|i| *i != shaft) {
                    corridor_things(m, w, at(i), bay, y, seed * 43 + i * 79 + j);
                }
                m.fine = false;
            }
            for i in (0..=bays).filter(|i| i % 2 == 0) {
                w.slab(m, (at(i) - 0.16, y0, 0.), (at(i) + 0.16, y1, 0.10), Skin(CONCRETE, 0x64665f, 0.));
            }
            let (a, z) = (at(shaft) + 0.2, at(shaft) + bay - 0.2);
            w.slab(m, (a, y0, 0.), (z, y1 + 1.5, 0.9), Skin(CONCRETE, 0x6c6e6a, 0.));
            m.front(w, (a, z), (y0, y1 + 1.5), 0.91, STAIRS, seed + 77, 0xffffff, 0.9);
            drain(m, w, a - 0.3, (y0, y1), storey, 0.6);
        }
        CAPSULES => {
            m.fine = false;
            for i in 0..bays {
                for j in floors.clone() {
                    capsule(m, w, at(i), bay, j as f32 * storey, storey, seed * 47 + i * 73 + j);
                }
            }
        }
        MACHINES => {
            for j in floors.clone() {
                let y = j as f32 * storey;
                if j % 2 == 0 {
                    w.slab(m, (u0, y - 0.2, 0.), (u1, y + 0.12, 0.35), Skin(CONCRETE, 0x55585c, 0.));
                }
                if j.rem_euclid(5) == 1 {
                    catwalk(m, w, (u0 + bay * 0.3, u1 - bay * 0.3), y + 0.15, seed + j);
                }
            }
            for i in 0..bays {
                if r(i, 0, 4) > 0.45 {
                    riser(m, w, at(i) + 0.4, (y0, y1), r(i, 0, 5), seed + i);
                }
            }
        }
        _ => {
            // Plain glass has nothing to hold on to but the rail of the window cleaners.
            for j in floors.clone().filter(|j| j.rem_euclid(11) == 3) {
                plant(m, w, (u0, u1), j as f32 * storey, storey, seed + j);
            }
        }
    }
    // Cables that somebody led across once, from one hook to the next.
    m.fine = true;
    for k in 0..5 {
        let (a, z) = (u0 + r(k, 1, 6) * (u1 - u0), u0 + r(k, 2, 6) * (u1 - u0));
        let y = y0 + 6. + r(k, 3, 6) * (y1 - y0 - 8.);
        if (a - z).abs() > 2. && style != GLASS {
            m.cable(w.at(a, y, 0.18), w.at(z, y - 1.5 + 3. * r(k, 4, 6), 0.18), 0.35 + 0.5 * r(k, 5, 6), 0.016);
        }
    }
    m.fine = false;
}

/// A machine that cools a room, on brackets, with its hose. `u`, `y`: its lower left corner.
fn cooler(m: &mut Mason, w: &Wall, u: f32, y: f32, seed: i32) {
    let r = |k: i32| chance(seed * 29 + k);
    let was = std::mem::replace(&mut m.fine, true);
    let (wide, tall, deep) = (0.82, 0.58, 0.34);
    let skin = [Skin(PLATE, 0xa6a69d, 0.2), Skin(PLATE, 0x8b8c86, 0.2), Skin(PLATE, 0x9a8f78, 0.2)][(r(0) * 2.99) as usize];
    w.slab(m, (u, y, 0.08), (u + wide, y + tall, 0.08 + deep), skin);
    let mid = w.at(u + wide * 0.40, y + tall * 0.5, 0.085 + deep);
    m.disc(mid, w.right, Y, tall * 0.41, 14, BLACK);
    m.disc(mid + w.out * 0.004, w.right, Y, tall * 0.11, 8, Skin(PLATE, 0x6a6a66, 0.));
    for k in -1..=1 {
        let d = k as f32 * tall * 0.2;
        let half = (0.168f32 * tall * tall - d * d).max(0.).sqrt();
        w.slab(m, (u + wide * 0.40 - half, y + tall * 0.5 + d - 0.008, 0.08 + deep), (u + wide * 0.40 + half, y + tall * 0.5 + d + 0.008, 0.095 + deep), Skin(PLATE, 0x7c7c76, 0.));
    }
    for k in [0.1, wide - 0.14] {
        w.slab(m, (u + k, y - 0.04, 0.), (u + k + 0.04, y, 0.1 + deep), RUST);
        m.rod(w.at(u + k + 0.02, y - 0.3, 0.02), w.at(u + k + 0.02, y - 0.02, 0.04 + deep), 0.014, RUST);
    }
    // The hose drips down the wall.
    let hang = 0.5 + 2.4 * r(1);
    m.rod(w.at(u + wide + 0.05, y + 0.3, 0.05), w.at(u + wide + 0.05, y - hang, 0.04), 0.016, Skin(PLATE, 0xb0aca0, 0.));
    m.fine = was;
}

/// What people hang out of one window of an old house.
fn window_things(m: &mut Mason, w: &Wall, u: f32, bay: f32, y: f32, s: &Style, seed: i32) {
    if m.keeps(u, u + bay, y, y + s.storey) {
        return;
    }
    let r = |k: i32| chance(seed * 53 + k);
    let [left, right, sill, head, _] = s.opening;
    let (a, z) = (u + left * bay, u + right * bay);
    let what = r(0);
    let was = std::mem::replace(&mut m.fine, true);
    if what < 0.24 {
        cooler(m, w, a + r(1) * (z - a - 0.85).max(0.), y + sill - 0.80, seed);
    } else if what < 0.31 {
        // One that hangs in the window itself.
        cooler(m, w, a + 0.05, y + sill + 0.03, seed);
    } else if what < 0.42 {
        // A roof of corrugated iron over the window.
        let deep = 0.55 + 0.3 * r(2);
        let p = w.at(a - 0.15, y + head + 0.36, 0.);
        let (along, slope) = (w.right * (z - a + 0.3), w.out * deep - Y * 0.24);
        let n = (Y * deep + w.out * 0.24).unit();
        let tint = [0x5b6a5e, 0x6a5348, 0x5c6066][(r(3) * 2.99) as usize];
        m.sheet(p, along, slope, n, Skin(RIBBED, tint, 0.));
        m.sheet(p - Y * 0.02, slope, along, n * -1., Skin(RIBBED, 0x3f4240, 0.));
        for k in [a - 0.1, z + 0.1] {
            m.rod(w.at(k, y + head + 0.05, 0.02), w.at(k, y + head + 0.14, deep - 0.05), 0.012, RUST);
        }
    } else if what < 0.52 {
        // Bars, bulging out at the bottom for flower pots.
        for k in 0..=7 {
            let q = a + (z - a) * k as f32 / 7.;
            m.rod(w.at(q, y + sill - 0.05, 0.24), w.at(q, y + head, 0.05), 0.01, DARK);
        }
        for (h, d) in [(sill - 0.05, 0.24), (sill + 0.45, 0.19), (head, 0.05)] {
            m.rod(w.at(a, y + h, d), w.at(z, y + h, d), 0.013, DARK);
        }
        w.slab(m, (a, y + sill - 0.08, 0.), (z, y + sill - 0.05, 0.25), DARK);
        for k in 0..3 {
            if r(10 + k) > 0.45 {
                let q = a + 0.2 + (z - a - 0.4) * (k as f32 + 0.3 * r(14 + k)) / 2.4;
                pot(m, w.at(q, y + sill - 0.05, 0.13), seed + k);
            }
        }
    } else if what < 0.61 {
        // Washing on poles that stick out.
        for k in 0..2 {
            let q = a + (z - a) * (0.2 + 0.55 * k as f32);
            let end = 1.5 + 0.5 * r(20 + k);
            let (p, e) = (w.at(q, y + sill + 0.1, 0.), w.at(q, y + sill + 0.45, end));
            m.rod(p, e, 0.016, Skin(PLATE, 0x8f8f88, 0.));
            for c in 0..3 {
                if r(30 + k * 5 + c) > 0.35 {
                    let t = 0.24 + 0.24 * c as f32;
                    cloth(m, p + (e - p) * t, w.out, 0.32 + 0.12 * r(40 + c), 0.5 + 0.5 * r(50 + c), seed + k * 7 + c);
                }
            }
        }
    } else if what < 0.65 {
        dish(m, w, a - 0.25, y + sill + 0.2, r(4));
    }
    m.fine = was;
}
/// A pot with something green in it that gets too little light.
pub(super) fn pot(m: &mut Mason, p: V, seed: i32) {
    let r = |k: i32| chance(seed * 61 + k);
    m.pipe(p, p + Y * 0.16, 0.07, 0.10, 6, Skin(PLASTER, 0x7a5040, 0.));
    for k in 0..4 {
        let turn = k as f32 * 1.7 + r(1) * 6.;
        let lean = V(turn.sin() * 0.14, 0.18 + 0.22 * r(2 + k), turn.cos() * 0.14);
        let side = V(turn.cos() * 0.06, 0.02, -turn.sin() * 0.06);
        let foot = p + Y * 0.15;
        for s in [1., -1.] {
            m.sheet(foot - side * 0.5, side * s, lean, cross(side * s, lean).unit(), Skin(PLASTER, 0x3f5a3a, 0.));
        }
    }
}
/// A piece of washing that hangs from `p`, `along` the pole.
pub(super) fn cloth(m: &mut Mason, p: V, along: V, wide: f32, tall: f32, seed: i32) {
    let tint = [0xa8a49a, 0x6e4a48, 0x4d5f74, 0x8a7a55, 0x39424c, 0x9a8f8c, 0x59695c][(chance(seed * 67) * 6.99) as usize];
    let n = cross(along, Y);
    let lean = n * (0.12 * (chance(seed * 67 + 1) - 0.5));
    for s in [1., -1.] {
        let (p, u) = if s > 0. { (p - along * (wide * 0.5), along * wide) } else { (p + along * (wide * 0.5), along * -wide) };
        m.sheet(p - Y * tall + lean, u, Y * tall - lean, n * -s, Skin(PLASTER, tint, 0.));
    }
}
/// A dish for whatever comes down from above.
pub(super) fn dish(m: &mut Mason, w: &Wall, u: f32, y: f32, luck: f32) {
    let mid = w.at(u, y, 0.42);
    m.rod(w.at(u, y - 0.25, 0.), w.at(u, y - 0.05, 0.36), 0.02, STEEL);
    let right = (w.right + w.out * (0.4 - 0.8 * luck)).unit();
    let up = (Y + w.out * -0.45).unit();
    m.disc(mid, right, up, 0.34, 12, Skin(PLATE, 0x9b9c98, 0.));
    m.disc(mid - cross(right, up) * 0.02, right * -1., up, 0.34, 12, Skin(PLATE, 0x5d5e5c, 0.));
    m.rod(mid - up * 0.3, mid + cross(right, up) * 0.34, 0.012, STEEL);
}

/// A balcony with whatever does not fit into the flat.
fn balcony(m: &mut Mason, w: &Wall, u: f32, wide: f32, y: f32, seed: i32) {
    if m.keeps(u, u + wide, y - 0.2, y + 2.9) {
        return;
    }
    let r = |k: i32| chance(seed * 59 + k);
    let deep = 1.15;
    w.slab(m, (u, y - 0.18, 0.), (u + wide, y, deep), Skin(CONCRETE, 0x6e706c, 0.));
    let closed = r(0);
    let tint = [0x7d8078, 0x6a7a74, 0x86796a, 0x5d656c][(r(1) * 3.99) as usize];
    if closed < 0.30 {
        // Somebody has made a room out of it, with sheets and old windows.
        w.slab(m, (u, y, 0.), (u + wide, y + 0.95, deep - 0.02), Skin(RIBBED, tint, 0.));
        w.slab(m, (u, y + 2.35, 0.), (u + wide, y + 2.9, deep - 0.02), Skin(PLATE, tint, 0.));
        for q in [u, u + wide - 0.07] {
            w.slab(m, (q, y + 0.95, 0.), (q + 0.07, y + 2.35, deep - 0.02), Skin(PLATE, 0x8c8d88, 0.));
        }
        m.front(w, (u + 0.07, u + wide - 0.07), (y + 0.95 - 0.04, y + 2.36), deep - 0.05, FLATS, seed, 0xffffff, 1.4);
    } else {
        if r(2) > 0.5 {
            // A solid parapet.
            w.slab(m, (u, y, deep - 0.09), (u + wide, y + 0.98, deep), Skin(PLASTER, tint, 0.));
        } else {
            let was = std::mem::replace(&mut m.fine, true);
            let n = (wide / 0.16) as i32;
            for k in 0..=n {
                let q = u + 0.02 + (wide - 0.04) * k as f32 / n as f32;
                m.pipe(w.at(q, y, deep - 0.04), w.at(q, y + 0.98, deep - 0.04), 0.009, 0.009, 4, DARK);
            }
            m.fine = was;
        }
        m.rod(w.at(u, y + 1., deep - 0.04), w.at(u + wide, y + 1., deep - 0.04), 0.025, DARK);
        for q in [u, u + wide - 0.05] {
            w.slab(m, (q, y, 0.), (q + 0.05, y + 0.98, deep), Skin(PLASTER, tint, 0.));
        }
        let was = std::mem::replace(&mut m.fine, true);
        // A line with washing, a machine, boxes, plants.
        if r(3) > 0.45 {
            let h = y + 2.15;
            m.rod(w.at(u, h, deep - 0.2), w.at(u + wide, h, deep - 0.2), 0.008, Skin(PLATE, 0x9a9a94, 0.));
            let n = 2 + (r(4) * 4.) as i32;
            for k in 0..n {
                let q = u + 0.35 + (wide - 0.7) * (k as f32 + 0.3 * r(20 + k)) / n as f32;
                cloth(m, w.at(q, h, deep - 0.2), w.right, 0.34 + 0.25 * r(30 + k), 0.45 + 0.6 * r(40 + k), seed + k);
            }
        }
        if r(5) > 0.55 {
            cooler(m, w, u + 0.1 + r(6) * (wide - 1.1), y + 2.02, seed);
        }
        if r(7) > 0.5 {
            let q = u + 0.2 + r(8) * (wide - 0.9);
            let h = 0.35 + 0.8 * r(9);
            w.slab(m, (q, y, deep - 0.62), (q + 0.5, y + h, deep - 0.16), [Skin(PLASTER, 0x8c7550, 0.), Skin(PLATE, 0x5f6b74, 0.), Skin(PLASTER, 0x6d3f38, 0.)][(r(10) * 2.99) as usize]);
        }
        for k in 0..2 {
            if r(11 + k) > 0.55 {
                pot(m, w.at(u + 0.2 + (wide - 0.4) * r(13 + k), y + 1.02, deep - 0.05), seed + k);
            }
        }
        m.fine = was;
    }
}
/// Bikes, washing, boxes and machines along an open corridor.
fn corridor_things(m: &mut Mason, w: &Wall, u: f32, bay: f32, y: f32, seed: i32) {
    if m.keeps(u, u + bay, y, y + 3.) {
        return;
    }
    let r = |k: i32| chance(seed * 71 + k);
    if r(0) < 0.20 {
        cooler(m, w, u + 0.3 + r(1) * (bay - 1.4), y + 0.25, seed);
    }
    if r(2) < 0.26 {
        // Washing over the rail.
        let n = 1 + (r(3) * 2.5) as i32;
        for k in 0..n {
            let q = u + 0.5 + (bay - 1.) * r(10 + k);
            let (wide, tall) = (0.5 + 0.5 * r(20 + k), 0.5 + 0.35 * r(30 + k));
            cloth(m, w.at(q, y + 1.19, 0.07), w.right, wide, tall, seed + k);
        }
    } else if r(2) < 0.36 {
        for k in 0..3 {
            if r(40 + k) > 0.4 {
                pot(m, w.at(u + 0.5 + k as f32 * 0.8, y + 1.10, -0.06), seed + k);
            }
        }
    } else if r(2) < 0.42 {
        dish(m, w, u + 1.2, y + 0.95, r(4));
    }
}
/// A rain pipe with a joint at every floor.
fn drain(m: &mut Mason, w: &Wall, u: f32, (y0, y1): (f32, f32), storey: f32, luck: f32) {
    let r = 0.055 + 0.04 * luck;
    let skin = if luck > 0.5 { RUST } else { Skin(PLATE, 0x565a5c, 0.) };
    m.rod(w.at(u, y0, r + 0.05), w.at(u, y1, r + 0.05), r, skin);
    let was = std::mem::replace(&mut m.fine, true);
    let mut y = (y0 / storey).ceil() * storey;
    while y < y1 {
        m.pipe(w.at(u, y + 0.5, r + 0.05), w.at(u, y + 0.62, r + 0.05), r * 1.3, r * 1.3, 8, skin);
        m.rod(w.at(u, y + 0.7, r + 0.05), w.at(u + 0.6, y + 0.95, 0.04), r * 0.6, skin);
        y += storey;
    }
    m.fine = was;
}
/// Iron stairs in front of the windows, from landing to landing.
fn fire_escape(m: &mut Mason, w: &Wall, u: f32, floors: &std::ops::Range<i32>, storey: f32) {
    let (wide, deep) = (4.6, 1.25);
    for j in floors.clone().filter(|j| *j < 14) {
        let y = j as f32 * storey + 0.25;
        w.slab(m, (u, y - 0.06, 0.05), (u + wide, y, deep), Skin(PLATE, 0x34383c, 0.4));
        let was = std::mem::replace(&mut m.fine, true);
        for h in [0.55, 1.05] {
            m.rod(w.at(u, y + h, deep - 0.02), w.at(u + wide, y + h, deep - 0.02), 0.018, DARK);
            for q in [u, u + wide] {
                m.rod(w.at(q, y + h, 0.05), w.at(q, y + h, deep - 0.02), 0.018, DARK);
            }
        }
        for k in 0..=5 {
            let q = u + wide * k as f32 / 5.;
            m.rod(w.at(q, y, deep - 0.02), w.at(q, y + 1.05, deep - 0.02), 0.016, DARK);
        }
        let (a, z) = if j % 2 == 0 { (u + 0.7, u + wide - 0.9) } else { (u + wide - 0.7, u + 0.9) };
        for d in [0.55, 1.15] {
            m.rod(w.at(a, y, d), w.at(z, y + storey, d), 0.035, DARK);
        }
        for k in 1..13 {
            let t = k as f32 / 13.;
            let (q, h) = (a + (z - a) * t, y + storey * t);
            w.slab(m, (q - 0.11, h - 0.015, 0.55), (q + 0.11, h + 0.01, 1.15), Skin(PLATE, 0x3a3f44, 0.));
        }
        m.fine = was;
        for q in [u + 0.1, u + wide - 0.1] {
            m.rod(w.at(q, y - 0.9, 0.02), w.at(q, y - 0.05, deep - 0.1), 0.03, DARK);
        }
    }
}
/// A floor of cooling machines behind slats, with a walkway in front of it.
fn plant(m: &mut Mason, w: &Wall, (u0, u1): (f32, f32), y: f32, storey: f32, seed: i32) {
    m.front(w, (u0, u1), (y, y + storey), 0.06, MACHINES, seed, 0xc8ccd0, 0.9);
    w.slab(m, (u0, y - 0.12, 0.), (u1, y + 0.06, 0.8), Skin(PLATE, 0x3b4046, 0.4));
    m.fine = true;
    for h in [0.5, 1.] {
        m.rod(w.at(u0, y + h, 0.77), w.at(u1, y + h, 0.77), 0.018, DARK);
    }
    let n = ((u1 - u0) / 2.) as i32;
    for k in 0..=n {
        let u = u0 + (u1 - u0) * k as f32 / n as f32;
        m.rod(w.at(u, y, 0.77), w.at(u, y + 1., 0.77), 0.016, DARK);
    }
    m.fine = false;
    // One work lamp that somebody forgot.
    let u = u0 + (u1 - u0) * (0.2 + 0.6 * chance(seed * 3));
    work_lamp(m, w, u, y + storey - 0.5, if chance(seed) > 0.5 { 0xffb060 } else { 0xd8ecff });
}
/// A lamp in a cage above a door or a walkway. It lights the wall around it.
pub(super) fn work_lamp(m: &mut Mason, w: &Wall, u: f32, y: f32, color: u32) {
    w.slab(m, (u - 0.09, y - 0.02, 0.), (u + 0.09, y + 0.16, 0.30), DARK);
    w.lamp(m, (u - 0.07, y - 0.07, 0.06), (u + 0.07, y - 0.02, 0.27), color, 1.3);
    m.shines.push(Shine { p: w.at(u, y - 0.25, 0.55), light: lamps::linear(color) * 1.8, wide: 0.35, out: O, halo: 0. });
}
/// A catwalk with a rail and lamps, for whoever looks after the machines.
fn catwalk(m: &mut Mason, w: &Wall, (u0, u1): (f32, f32), y: f32, seed: i32) {
    w.slab(m, (u0, y - 0.07, 0.3), (u1, y, 1.35), Skin(PLATE, 0x3a3e43, 0.3));
    let n = ((u1 - u0) / 2.2).round().max(1.) as i32;
    let was = std::mem::replace(&mut m.fine, true);
    for h in [0.5, 1.05] {
        m.rod(w.at(u0, y + h, 1.32), w.at(u1, y + h, 1.32), 0.018, Skin(PLATE, 0x6b5a2c, 0.));
    }
    for k in 0..=n {
        let u = u0 + (u1 - u0) * k as f32 / n as f32;
        m.rod(w.at(u, y, 1.32), w.at(u, y + 1.05, 1.32), 0.018, Skin(PLATE, 0x6b5a2c, 0.));
        m.rod(w.at(u, y - 0.75, 0.05), w.at(u, y - 0.05, 1.2), 0.03, DARK);
    }
    m.fine = was;
    for k in 0..2 {
        if chance(seed * 5 + k) > 0.35 {
            let u = u0 + (u1 - u0) * (0.15 + 0.6 * k as f32 + 0.15 * chance(seed * 7 + k));
            work_lamp(m, w, u, y + 2.5, [0xffa24a, 0xd8ecff, 0xffc27a][(chance(seed * 11 + k) * 2.99) as usize]);
        }
    }
}
/// Pipes that run up the wall in a bundle, or one square duct.
fn riser(m: &mut Mason, w: &Wall, u: f32, (y0, y1): (f32, f32), luck: f32, seed: i32) {
    let top = y0 + (y1 - y0) * (0.55 + 0.45 * chance(seed * 13));
    if luck < 0.4 {
        w.slab(m, (u, y0, 0.05), (u + 1.3, top, 0.95), SHEET);
        let mut y = y0 + 1.5;
        while y < top {
            w.slab(m, (u - 0.05, y, 0.), (u + 1.35, y + 0.09, 1.), DARK);
            y += 3.;
        }
        // It bends into the wall at the top.
        w.slab(m, (u - 0.05, top, 0.), (u + 1.35, top + 0.5, 1.05), DARK);
    } else {
        let mut q = u;
        for k in 0..4 {
            let r = 0.07 + 0.16 * chance(seed * 17 + k);
            let skin = [RUST, STEEL, Skin(PLATE, 0x4d5a50, 0.), Skin(PLATE, 0x6a665c, 0.)][(chance(seed * 19 + k) * 3.99) as usize];
            m.rod(w.at(q + r, y0, r + 0.12), w.at(q + r, top + k as f32 * 0.4 - 1., r + 0.12), r, skin);
            q += r * 2. + 0.09;
        }
        let mut y = y0 + 1.;
        while y < top - 1.5 {
            w.slab(m, (u - 0.1, y, 0.), (q + 0.05, y + 0.07, 0.12), DARK);
            y += 2.3;
        }
    }
}
/// One steel box of a capsule tower, not quite in line with the others.
fn capsule(m: &mut Mason, w: &Wall, u: f32, bay: f32, y: f32, storey: f32, seed: i32) {
    let r = |k: i32| chance(seed * 73 + k);
    if r(0) < 0.05 {
        // Taken out years ago. The hole is still there.
        return;
    }
    let out = 0.35 + 0.95 * r(1);
    let (a, z) = (u + 0.09, u + bay - 0.09);
    let tint = [0xb4b2a8, 0x9a9c9a, 0xa89a86, 0x8c979c][(r(2) * 3.99) as usize];
    w.slab(m, (a, y + 0.09, 0.), (z, y + storey - 0.09, out), Skin(PLATE, tint, 0.2));
    m.front(w, (u, u + bay), (y, y + storey), out + 0.01, CAPSULES, seed, tint, 1.3);
    m.fine = true;
    if r(3) > 0.6 {
        cooler(m, w, a + 0.1 + r(4) * 1.4, y + storey - 0.08, seed);
    }
    if r(5) > 0.7 {
        m.rod(w.at(a + 0.2, y + 0.2, out + 0.05), w.at(a + 0.2, y - 2.4, out + 0.05), 0.03, RUST);
    }
    m.fine = false;
}

/// A sign standing out from the wall, with letters above each other on both sides.
pub(super) fn blade(m: &mut Mason, w: &Wall, u: f32, y: f32, row: f32, name: &str, color: u32) {
    let scale = row / 1.45;
    let (wide, tall) = neon::find(name).map_or((1.36 * row, name.len() as f32 * 0.95 * row), |s| (s.wide * row, s.tall * row));
    let near = 0.6 * scale;
    let far = near + wide;
    w.slab(m, (u - 0.14 * scale, y - 0.1, near - 0.08), (u + 0.14 * scale, y + tall + 0.1, far + 0.08), Skin(PLATE, 0x23272c, 0.));
    for h in [y + 0.5 * scale, y + tall * 0.5, y + tall - 0.6 * scale] {
        w.slab(m, (u - 0.06 * scale, h, 0.), (u + 0.06 * scale, h + 0.12 * scale, near), STEEL);
        m.rod(w.at(u, h + 0.9 * scale, 0.02), w.at(u, h + 0.1, near + 0.2 * scale), 0.03 * scale, DARK);
    }
    // A cable from the wall that nobody cared to hide.
    m.cable(w.at(u + 0.1, y + tall - 1.2, 0.02), w.at(u + 0.1, y + tall - 0.4, near), 0.3, 0.02);
    let light = lamps::linear(color);
    let other = lamps::linear(neon::partner(color));
    let parts = (tall / wide).round().max(1.) as i32;
    for k in 0..parts {
        let p = w.at(u, y + tall * (k as f32 + 0.5) / parts as f32, near + wide * 0.5);
        m.shines.push(Shine { p, light: (light * 0.75 + other * 0.25) * (0.62 * wide * wide), wide: wide * 0.55, out: O, halo: 0. });
    }
    // Only the largest get a halo of their own.
    if row > 2.5 {
        let p = w.at(u, y + tall * 0.5, near + wide * 0.5);
        m.shines.push(Shine { p, light: light * 0.3, wide: tall * 0.55, out: O, halo: 0.9 * scale * scale });
    }
    if neon::find(name).is_some() {
        for s in [-1., 1.] {
            m.signs.push(neon::Hung {
                name: name.into(),
                mid: w.at(u, y + tall * 0.5, near + wide * 0.5) + w.right * (s * 0.145 * scale),
                right: if s > 0. { w.out * -1. } else { w.out },
                row,
                gap: 0.08 * scale,
                colors: (color, neon::partner(color)),
                // Behind so much rain the largest ones are mostly halo.
                power: if row > 2.5 { 0.5 } else { 0.85 },
                fault: 0.,
                circuit: Circuit::Street,
            });
        }
        return;
    }
    // Without the drawings of the signs: letters made of dots.
    let z = tall / (name.len() as f32 * 9.);
    for s in [-1., 1.] {
        let n = w.right * s;
        let reading = if s > 0. { w.out * -1. } else { w.out };
        for (i, c) in name.chars().enumerate() {
            let top = y + tall - 9. * z * i as f32 - z;
            let left = w.at(u, top, if s > 0. { far - z } else { near + z }) + n * (0.15 * scale);
            dots(m, left, reading, n, &c.to_string(), z, color, 0.7);
        }
    }
}
/// Letters made of small shining squares.
fn dots(m: &mut Mason, from: V, reading: V, n: V, text: &str, z: f32, color: u32, power: f32) {
    let mut cells = Vec::new();
    glyphs(O, text, z, -z, |q, du, dv| cells.push((q, du, dv)));
    for (q, du, dv) in cells {
        let p = from + reading * q.0 + Y * q.1;
        let u = reading * du.0;
        m.face([p, p + u, p + u + dv, p + dv], [n; 4], color, [kind::LIGHT, power, 0., 0.]);
    }
}

/// A screen of light points in a steel frame, with a line of text below.
fn screen(m: &mut Mason, w: &Wall, (u, y): (f32, f32), (wide, tall): (f32, f32), design: f32, color: u32, text: &str) {
    let text_high = 1.9;
    // The frame stands on brackets a metre in front of the wall, with a walkway behind it.
    w.slab(m, (u - 0.45, y - text_high - 0.5, 0.75), (u + wide + 0.45, y + tall + 0.45, 1.25), Skin(PLATE, 0x24282d, 0.));
    for k in 0..4 {
        let h = y - text_high + (tall + text_high) * (k as f32 + 0.3) / 3.6;
        for s in [0.8, wide * 0.5, wide - 0.8] {
            m.rod(w.at(u + s, h - 1.1, 0.02), w.at(u + s, h, 0.8), 0.09, STEEL);
        }
        w.slab(m, (u - 0.6, h - 1.2, 0.1), (u + wide + 0.6, h - 1.1, 0.72), Skin(PLATE, 0x31363b, 0.));
    }
    for s in [0.25, 0.75] {
        w.slab(m, (u + wide * s - 0.5, y + tall + 0.45, 0.7), (u + wide * s + 0.5, y + tall + 0.95, 1.3), DARK);
    }
    m.fronts.push(Front {
        plot: Plot { from: w.at(u, y, 1.28), right: w.right * wide, up: Y * tall, out: w.out, step: 9. },
        tint: color,
        tag: [kind::BOARD, design, 0., 0.],
        bay: 0.,
    });
    // The first one is turned down, as in ledwall.glsl.
    let light = lamps::linear(color) * if design < 0.5 { 0.75 } else { 1. };
    m.shines.push(Shine { p: w.at(u + wide * 0.5, y + tall * 0.55, 1.3), light: light * 52., wide: tall * 0.42, out: w.out, halo: 0.009 });
    // What gets past the frame and lights the wall behind it.
    for (s, h) in [(-0.06, 0.2), (-0.06, 0.8), (1.06, 0.2), (1.06, 0.8), (0.5, 1.06)] {
        m.shines.push(Shine { p: w.at(u + wide * s, y + tall * h, 1.1), light: light * 1.6, wide: 1., out: O, halo: 0. });
    }
    if let Some(shape) = neon::find(text) {
        let row = (wide * 0.94 / shape.wide).min(1.5 / shape.tall);
        m.signs.push(neon::Hung {
            name: text.into(),
            mid: w.at(u + wide * 0.5, y - text_high * 0.5 - 0.1, 1.27),
            right: w.right,
            row,
            gap: 0.06,
            colors: (color, 0xcfe6f2),
            power: 0.8,
            fault: 0.,
            circuit: Circuit::Street,
        });
        return;
    }
    let z = wide / (text.len() as f32 * 6. - 1.) * 0.92;
    dots(m, w.at(u + wide * 0.04, y - 0.6, 1.28), w.right, w.out, text, z, color, 0.7);
}

/// Chance number `k` of what stands on a tower.
fn roof_luck(t: &Tower, k: i32) -> f32 {
    chance(t.seed * 311 + 600 + k)
}
/// The top of the mast on a tower, if it has one, how often its light breathes in a second,
/// and when.
fn beacon(t: &Tower) -> Option<(V, f32, f32)> {
    let r = |k: i32| roof_luck(t, k);
    let (low, high) = *t.tiers().last()?;
    let mid = (low + high) * 0.5;
    let top = high.1 + 3. + 5. * r(0) + 7. + 15. * r(4);
    (t.size.1 > 0. && r(3) > 0.35).then(|| (V(mid.0, top, mid.2), 0.16 + 0.12 * r(7), r(5)))
}
/// All of them, for traffic.rs, which gives each a glow.
pub(super) fn beacons() -> Vec<(V, f32, f32)> {
    outskirts::towers().iter().filter_map(beacon).collect()
}
/// Roofs that smoke, and the light on that smoke.
pub(super) fn chimneys() -> Vec<(V, V)> {
    let towers = outskirts::towers();
    [(3, V(0.044, 0.026, 0.032)), (7, V(0.044, 0.030, 0.028)), (11, V(0.030, 0.034, 0.042)), (1, V(0.060, 0.026, 0.034)), (9, V(0.030, 0.040, 0.044)), (50, V(0.040, 0.044, 0.046)), (56, V(0.054, 0.034, 0.030))]
        .iter()
        .filter_map(|(seed, light)| {
            let t = towers.iter().find(|t| t.seed == *seed)?;
            let (low, high) = *t.tiers().last()?;
            Some((V(low.0 + (high.0 - low.0) * 0.3, high.1 + 3.5, low.2 + (high.2 - low.2) * 0.4), *light))
        })
        .collect()
}

/// What stands on the top of a tower: a house for the lift, tanks, masts with a red light.
fn crown(m: &mut Mason, t: &Tower, low: V, high: V) {
    let r = |k: i32| roof_luck(t, k);
    let mid = (low + high) * 0.5;
    let size = high - low;
    let tall = 3. + 5. * r(0);
    let half = V(size.0 * (0.2 + 0.15 * r(1)), 0., size.2 * (0.2 + 0.15 * r(2)));
    m.block(mid - half, mid + half + Y * tall, Skin(RIBBED, 0x4a4e52, 0.6));
    let top = mid + Y * tall;
    if t.near {
        for k in 0..5 {
            let p = low + V(size.0 * (0.12 + 0.76 * r(10 + k)), 0., size.2 * (0.12 + 0.76 * r(20 + k)));
            if k == 0 {
                tank(m, p, 1.5, 3.4);
            } else {
                m.block(p - V(1.1, 0., 0.8), p + V(1.1, 1.5, 0.8), Skin(PLATE, 0x5a5f64, 0.6));
            }
        }
    }
    if let Some((tip, beat, start)) = beacon(t) {
        m.rod(top, tip, 0.14, STEEL);
        m.beacon(tip, 0., 0.24, beat, start);
    }
}
/// Two parallel chords with zigzag bracing between them, `rise` apart.
pub(super) fn truss(m: &mut Mason, a: V, z: V, rise: V, r: f32, skin: Skin) {
    m.rod(a, z, r, skin);
    m.rod(a + rise, z + rise, r, skin);
    let n = ((z - a).len() / (rise.len() * 1.3)).round().max(1.) as i32;
    let step = (z - a) * (1. / n as f32);
    for i in 0..n {
        let p = a + step * i as f32;
        m.pipe(p, p + step * 0.5 + rise, r * 0.55, r * 0.55, 5, skin);
        m.pipe(p + step * 0.5 + rise, p + step, r * 0.55, r * 0.55, 5, skin);
    }
}
/// A mast of four legs that lean towards each other, `wide` metres from the middle at the
/// foot and `narrow` at the top. `arms` for lines: how far below the top, how long.
pub(super) fn lattice(m: &mut Mason, foot: V, tall: f32, wide: f32, narrow: f32, arms: &[(f32, f32)]) {
    let leg = |k: i32, y: f32| {
        let r = wide + (narrow - wide) * (y / tall).min(1.);
        let (x, z) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][k as usize % 4];
        foot + V(x * r, y, z * r)
    };
    let thick = 0.03 + 0.03 * wide;
    for k in 0..4 {
        m.rod(leg(k, 0.), leg(k, tall), thick, STEEL);
    }
    let mut y = 0.;
    let mut turn = 0;
    while y < tall - 0.4 {
        let r = wide + (narrow - wide) * (y / tall);
        let next = (y + (r * 2.1).max(0.7)).min(tall);
        for k in 0..4 {
            let (a, z) = if turn % 2 == 0 { (k, k + 1) } else { (k + 1, k) };
            m.pipe(leg(a, y), leg(z, next), thick * 0.55, thick * 0.55, 4, STEEL);
            m.pipe(leg(k, next), leg(k + 1, next), thick * 0.5, thick * 0.5, 4, STEEL);
        }
        y = next;
        turn += 1;
    }
    for &(down, long) in arms {
        let p = foot + Y * (tall - down);
        for s in [-1., 1.] {
            let end = p + X * (s * long);
            m.rod(p + Y * 0.8, end, 0.05, STEEL);
            m.rod(p - Z * 0.3, end, 0.05, STEEL);
            m.rod(p + Z * 0.3, end, 0.05, STEEL);
        }
    }
}
/// A water tank on legs.
pub(super) fn tank(m: &mut Mason, p: V, r: f32, tall: f32) {
    let leg = r * 0.66;
    for (x, z) in [(-leg, -leg), (leg, -leg), (-leg, leg), (leg, leg)] {
        m.rod(p + V(x, 0., z), p + V(x, 2., z), 0.08, STEEL);
    }
    m.rod(p + V(-leg, 0.2, -leg), p + V(leg, 1.9, -leg), 0.035, RUST);
    m.rod(p + V(-leg, 0.2, leg), p + V(leg, 1.9, leg), 0.035, RUST);
    m.pipe(p + Y * 1.95, p + Y * 2.05, r * 1.05, r * 1.05, 16, DARK);
    m.pipe(p + Y * 2.05, p + Y * (2. + tall), r, r, 16, Skin(PLASTER, 0x7a6250, 0.));
    for k in 0..4 {
        let y = 2.3 + (tall - 0.6) * k as f32 / 3.;
        m.pipe(p + Y * y, p + Y * (y + 0.06), r * 1.02, r * 1.02, 16, RUST);
    }
    m.pipe(p + Y * (2. + tall), p + Y * (2.9 + tall), r * 1.06, 0.12, 16, Skin(PLATE, 0x4a453f, 0.));
    m.rod(p + V(r * 0.4, 0., 0.), p + V(r * 0.4, 2., 0.), 0.06, RUST);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_and_screens_hang_on_walls_that_face_the_player() {
        let towers = outskirts::towers();
        for (seed, out, u, y, row, name, _) in BLADES {
            let w = side(&towers, seed, out, y).unwrap_or_else(|| panic!("{name} has no wall at {y}"));
            let far = side(&towers, seed, out, y + row * 5.).unwrap_or_else(|| panic!("{name} reaches over the top"));
            assert!((far.at(0., y, 0.) - w.at(0., y, 0.)).len() < 0.1, "{name} hangs across a ledge");
            assert!(u > 0.5 && u < w.wide - 0.5, "{name} hangs beside its wall");
        }
        for (seed, out, (u, y), (wide, tall), _, _, text) in SCREENS {
            let w = side(&towers, seed, out, y - 2.5).unwrap_or_else(|| panic!("{text} has no wall"));
            let top = side(&towers, seed, out, y + tall + 1.).unwrap_or_else(|| panic!("{text} reaches over the top"));
            assert!((top.at(0., y, 0.) - w.at(0., y, 0.)).len() < 0.1, "{text} hangs across a ledge");
            assert!(u > 0.5 && u + wide < w.wide - 0.5, "{text} is wider than its wall");
        }
    }
    #[test]
    fn no_washing_hangs_in_front_of_a_sign() {
        let mut m = Mason::new((V(-90., -90., -90.), V(90., 90., 90.)));
        let w = walls(V(-60., 0., -10.), V(-40., 40., 10.))[0];
        // Whatever there is to hang into a window, on a hundred windows.
        for seed in 0..100 {
            window_things(&mut m, &w, 4., 2.7, 10., &STYLES[HOTEL], seed);
        }
        assert!(m.pieces.len() > 100);
        m.pieces.clear();
        m.keep = vec![[6., 8., 11., 14.]];
        for seed in 0..100 {
            window_things(&mut m, &w, 4., 2.7, 10., &STYLES[HOTEL], seed);
        }
        assert!(m.pieces.is_empty());
        assert!(BLADES.iter().all(|b| !kept(b.0, b.1).is_empty()));
    }
    #[test]
    fn only_sides_that_somebody_can_see_are_built() {
        let mut m = Mason::new((V(-5., -5., -5.), V(5., 5., 5.)));
        let corner = V(19., -1., -1.);
        for (u, v) in [(X, Y), (Y, Z), (Z, X)] {
            let n = V(1., 1., 1.) - u - v;
            m.sheet(corner, u * 2., v * 2., n * -1., STEEL);
            m.sheet(corner + n * 2., u * 2., v * 2., n, STEEL);
        }
        // The far side is missing, all others can be seen from some corner.
        assert_eq!(m.pieces.len(), 5);
        assert!(m.pieces.iter().all(|p| p.n[0].0 < 0.5));
    }
    #[test]
    fn a_thin_cable_of_the_city_gets_a_thick_shape_for_low_quality_and_a_thick_one_does_not() {
        let mut m = Mason::new((V(-50., -50., -50.), V(50., 50., 50.)));
        m.cable(V(0., 60., 0.), V(8., 60., 0.), 0.4, 0.012);
        let twins = m.pieces.iter().filter(|p| p.twin).count();
        assert!(twins > 0 && twins == m.pieces.len() - twins, "one thick side for every side of the cable");
        // Wider than the cable, or it would fall apart into dashes just the same.
        let across = |p: &Piece| (p.at[1] - p.at[0]).len();
        let widest = |twin: bool| m.pieces.iter().filter(|p| p.twin == twin).map(across).fold(0., f32::max);
        assert!(widest(true) > widest(false) * 2.);
        let before = m.pieces.len();
        m.cable(V(0., 62., 0.), V(8., 62., 0.), 0.4, 0.05);
        assert!(m.pieces[before..].iter().all(|p| !p.twin), "a thick one fills its dots");
        assert!(!m.twin);
    }
    #[test]
    fn the_corners_of_every_side_go_round_the_same_way() {
        // Otherwise the graphics card takes a front for a back, and there is a hole in the city.
        let mut m = Mason::new((V(-50., -50., -50.), V(50., 50., 50.)));
        m.block(V(1., 1., 1.), V(3., 4., 5.), STEEL);
        m.lamp(V(-4., 0., 0.), V(1., 1., 1.), 0xffffff, 1., 0., 0.);
        m.lantern(V(0., 9., 0.), 0.4, 0.5, 0xffffff, 1.);
        m.rod(V(0., 0., 0.), V(1., 7., 2.), 0.2, STEEL);
        m.disc(V(0., 0., 9.), X, Y, 1., 12, STEEL);
        for w in walls(V(-9., 0., -9.), V(9., 30., 9.)) {
            m.front(&w, (0., w.wide), (0., 30.), 0., 0, 3, 0xffffff, 4.);
        }
        let built = m.build();
        let mut sides = 0;
        for b in [&built.coarse, &built.slim, &built.fine, &built.thin] {
            for quad in b.corners().map(|(p, n, _)| (V(p[0], p[1], p[2]), V(n[0], n[1], n[2]))).collect::<Vec<_>>().chunks(4) {
                let round = cross(quad[2].0 - quad[0].0, quad[3].0 - quad[1].0);
                assert!(round.dot(quad[0].1 + quad[2].1) > 0., "{:?} faces {:?}", quad[0].0, quad[0].1);
                sides += 1;
            }
        }
        assert!(sides > 60, "only {sides}");
    }
    #[test]
    fn every_style_leaves_wall_around_its_windows() {
        for s in &STYLES {
            let [left, right, sill, head, deep] = s.opening;
            assert!(left < right && sill < head && head < s.storey && deep >= 0.);
        }
        assert!(styles().iter().flatten().all(|x| x.is_finite()));
    }
}

//! Broken glass: what a blow does to a pane, the way of every piece to the floor, and the
//! litter that crunches under a boot. cracks.rs knows where the cracks run, splinters.rs
//! draws it all.
//!
//! For the rules a broken pane is gone in the same step, and the way is free. A game only
//! remembers which pane it was, where it was hit, how hard and when ([`Break`]). All the
//! rest is worked out from that, always with the same result ([`Fall`]). That is why the
//! litter is back after loading although nobody saved it.
//!
//! Nothing here is moved step by step. The way of a piece is a chain of [`Leg`]s, from one
//! bounce to the next, and all of them are known as soon as the pane is hit. Where a piece
//! is at a certain moment follows from the clock alone, in slow motion just as well. When
//! somebody goes through the pane while it breaks (wade.rs), that is saved with it and all
//! is worked out once more. Every piece has random numbers of its own, so those that nobody
//! touches do exactly what they did before.
use super::*;
use cracks::{Dice, Spot};
use glazing::Make;
use std::f32::consts::{PI, TAU};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::{Arc as Shared, Mutex, OnceLock};
use wade::{Bump, Pass};

/// How fast glass falls: as fast as a body without any strength (ragdoll.rs). With the pull
/// of the real world it would hang behind everybody it falls with, because the player and
/// all others come down faster than that here.
const PULL: f32 = ragdoll::PULL;
/// Glass does not fly faster than this once it is out of the way of whoever pushed it. In
/// slowed time the player is a good deal faster.
const FAST: f32 = 13.;
/// Solids farther than this from a pane do not matter to its pieces.
const AROUND: f32 = 6.5;
/// The floor is divided into squares of this size to remember how much glass lies there.
pub const CELL: f32 = 0.12;
/// So far from a broken window its rain and wind are heard.
const DRAUGHT: f32 = 8.;
/// A walk over litter is heard this much farther than over the bare floor.
const CRUNCH: f32 = 0.55;

data! {
    /// What broke a pane.
    #[derive(Copy, Debug)]
    struct Blow {
        /// Where it was hit, and how fast the glass right there flies off, in metres per
        /// second: part of the speed of whatever went through.
        at: V,
        way: V,
        /// Radius of what went through. Glass within it is carried along.
        wide: f32,
        /// Seconds until there is something to see. The rules never wait, but the edge of a
        /// blade is on its way for a moment (`cuts::CROSS`).
        late: f32,
        /// Somebody's body went through. A few pieces are red, if the option BLOOD is on.
        flesh: bool,
    }
}
impl Blow {
    pub const fn new(at: V, way: V, wide: f32) -> Self {
        Self { at, way, wide, late: 0., flesh: false }
    }
    /// Something comes from `p` against a pane and hits it at the nearest place.
    pub fn on(b: &Block, p: V, way: V, wide: f32) -> Self {
        let d = p - b.p;
        let at = b.p + V(d.0.clamp(-b.h.0, b.h.0), d.1.clamp(-b.h.1, b.h.1), d.2.clamp(-b.h.2, b.h.2));
        Self::new(at, way, wide)
    }
}
data! {
    /// A pane that is not there any more. This is all that a saved game keeps.
    #[derive(Debug)]
    struct Break {
        pane: Block,
        blow: Blow,
        when: f32,
        /// Who went through while it came down.
        passes: Vec<Pass>,
    }
}

/// A rotation, as a unit quaternion (x, y, z, w).
#[derive(Clone, Copy, Debug)]
pub struct Turn(pub [f32; 4]);
impl Turn {
    pub const NONE: Self = Self([0., 0., 0., 1.]);
    pub fn about(axis: V, angle: f32) -> Self {
        let (s, c) = (angle * 0.5).sin_cos();
        Self([axis.0 * s, axis.1 * s, axis.2 * s, c])
    }
    /// First `self`, then `b`.
    pub fn then(self, b: Self) -> Self {
        let ([ax, ay, az, aw], [bx, by, bz, bw]) = (self.0, b.0);
        Self([
            bw * ax + bx * aw + by * az - bz * ay,
            bw * ay - bx * az + by * aw + bz * ax,
            bw * az + bx * ay - by * ax + bz * aw,
            bw * aw - bx * ax - by * ay - bz * az,
        ])
    }
    pub fn of(self, v: V) -> V {
        let [x, y, z, w] = self.0;
        let q = V(x, y, z);
        let t = cross(q, v) * 2.;
        v + t * w + cross(q, t)
    }
    fn back(self) -> Self {
        let [x, y, z, w] = self.0;
        Self([-x, -y, -z, w])
    }
    /// The turn that brings the three axes to `u`, `v` and `n`.
    fn frame(u: V, v: V, n: V) -> Self {
        let trace = u.0 + v.1 + n.2;
        let q = if trace > 0. {
            [v.2 - n.1, n.0 - u.2, u.1 - v.0, 1. + trace]
        } else if u.0 > v.1 && u.0 > n.2 {
            [1. + u.0 - v.1 - n.2, v.0 + u.1, n.0 + u.2, v.2 - n.1]
        } else if v.1 > n.2 {
            [v.0 + u.1, 1. + v.1 - u.0 - n.2, n.1 + v.2, n.0 - u.2]
        } else {
            [n.0 + u.2, n.1 + v.2, 1. + n.2 - u.0 - v.1, u.1 - v.0]
        };
        Self(q).unit()
    }
    fn unit(self) -> Self {
        let n = self.0.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
        Self(self.0.map(|x| x / n))
    }
    /// The shortest way to turn direction `a` into `b`.
    fn between(a: V, b: V) -> Self {
        let c = cross(a, b);
        let d = a.dot(b);
        if d < -0.9999 {
            let any = if a.0.abs() < 0.8 { X } else { Y };
            return Self::about(cross(a, any).unit(), PI);
        }
        Self([c.0, c.1, c.2, 1. + d]).unit()
    }
    /// As one turn around an axis, by 0 to pi.
    fn angle(self) -> (V, f32) {
        let [x, y, z, w] = if self.0[3] < 0. { self.0.map(|x| -x) } else { self.0 };
        let s = V(x, y, z).len();
        if s < 1e-5 { (Y, 0.) } else { (V(x, y, z) * (1. / s), 2. * s.atan2(w)) }
    }
}
pub fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}

/// One stretch of the way of a piece: a steady pull and a steady turn. In the air until
/// the next bounce, sliding until it stops, or lying still.
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    /// When it begins, in seconds after the blow.
    pub t: f32,
    p: V,
    v: V,
    a: V,
    q: Turn,
    axis: V,
    w: f32,
    dw: f32,
}
impl Leg {
    pub fn still(t: f32, p: V, q: Turn) -> Self {
        Self { t, p, v: O, a: O, q, axis: Y, w: 0., dw: 0. }
    }
    /// Through the air, falling faster by `pull` every second.
    fn free(pull: f32, t: f32, p: V, v: V, q: Turn, axis: V, w: f32) -> Self {
        Self { t, p, v, a: Y * -pull, q, axis, w, dw: 0. }
    }
    pub fn place(&self, t: f32) -> V {
        let s = (t - self.t).max(0.);
        self.p + self.v * s + self.a * (0.5 * s * s)
    }
    pub fn turn(&self, t: f32) -> Turn {
        let s = (t - self.t).max(0.);
        let angle = s * (self.w + 0.5 * self.dw * s);
        if angle == 0. { self.q } else { self.q.then(Turn::about(self.axis, angle)) }
    }
    pub fn speed(&self, t: f32) -> V {
        self.v + self.a * (t - self.t).max(0.)
    }
    /// Nothing moves any more.
    pub fn rests(&self) -> bool {
        self.a == O && self.v == O && self.w == 0.
    }
    /// When it comes to rest, if this is the last stretch.
    pub fn arrival(&self) -> f32 {
        if self.rests() { self.t } else { 9e9 }
    }
    fn whirl(&self, t: f32) -> V {
        self.axis * (self.w + self.dw * (t - self.t).max(0.))
    }
    /// Change the turn so that it ends with `q` at the time `t`, with about as many
    /// rounds as before.
    fn arrive(&mut self, q: Turn, t: f32) {
        let long = t - self.t;
        if long < 0.03 {
            (self.q, self.w, self.dw) = (q, 0., 0.);
            return;
        }
        let (axis, angle) = self.q.back().then(q).angle();
        let rounds = self.w * long * if axis.dot(self.axis) < 0. { -1. } else { 1. };
        let all = angle + TAU * ((rounds - angle) / TAU).round();
        (self.axis, self.w, self.dw) = (axis, all / long, 0.);
    }
}

/// The pane as it stood, and the blow in its own measure.
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    /// Its middle, the way it faces, to the right, and up. `u`, `v`, `n` is a right hand.
    pub p: V,
    pub n: V,
    pub u: V,
    pub v: V,
    /// Half its size, and how thick the glass is.
    pub w: f32,
    pub h: f32,
    pub thick: f32,
    pub make: Make,
    /// Where it was hit, and on which side of the pane the blow came out.
    pub at: Spot,
    pub side: f32,
    /// It lies flat, above or below people.
    pub flat: bool,
    pub flesh: bool,
    /// What does not fall needs something that holds it: a frame, or for the crumbs of
    /// toughened glass the pane next to it.
    pub held: cracks::Held,
}
impl Pane {
    pub fn new(b: &Break) -> Self {
        let s = glazing::sheet(&b.pane);
        let (mut u, mut v) = (s.u, s.v);
        let flat = s.n == Y;
        // The other way round, a turn would become a mirror image.
        if cross(u, v).dot(s.n) < 0. {
            if flat { v = v * -1. } else { u = u * -1. }
        }
        let d = b.blow.at - s.p;
        let at = (d.dot(u).clamp(-s.w, s.w), d.dot(v).clamp(-s.h, s.h));
        let thick = match s.make {
            Make::Toughened => 0.010,
            Make::Plain => 0.0045,
            Make::Wired => 0.007,
        };
        let side = if b.blow.way.dot(s.n) < 0. { -1. } else { 1. };
        Self { p: s.p, n: s.n, u, v, w: s.w, h: s.h, thick, make: s.make, at, side, flat, flesh: b.blow.flesh, held: [true; 4] }
    }
    /// Its four sides as in [`cracks::Held`]: the way out of the pane, how far that is from
    /// its middle, and half the length of the side.
    fn sides(&self) -> [(V, f32, f32); 4] {
        [(self.u, self.w, self.h), (self.u * -1., self.w, self.h), (self.v, self.h, self.w), (self.v * -1., self.h, self.w)]
    }
    /// A place on the sheet in the world.
    pub fn place(&self, q: Spot) -> V {
        self.p + self.u * q.0 + self.v * q.1
    }
    pub fn turn(&self) -> Turn {
        Turn::frame(self.u, self.v, self.n)
    }
    /// How far a place on the sheet is from the blow.
    fn far(&self, q: Spot) -> f32 {
        (q.0 - self.at.0).hypot(q.1 - self.at.1)
    }
    pub fn area(&self) -> f32 {
        4. * self.w * self.h
    }
}

/// A flat piece: a clump of crumbs, a blade of plain glass or a torn piece of mesh.
#[derive(Clone, Debug)]
pub struct Plate {
    /// The place on the sheet where its middle was, and its corners from there.
    pub mid: Spot,
    pub corners: (u32, u32),
    /// It is there from `born` until it breaks into others at `gone`.
    pub born: f32,
    pub gone: f32,
    pub legs: (u32, u32),
    pub luck: f32,
    /// When it lost its hold. From then on a clump comes loose.
    pub free: f32,
}
/// What a small piece looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    /// As thick as the pane, and about as wide.
    Crumb,
    /// Thin and pointed.
    Splinter,
    /// A flat bit.
    Chip,
}
#[derive(Clone, Copy, Debug)]
pub struct Crumb {
    pub sort: Sort,
    pub size: f32,
    pub luck: f32,
    pub born: f32,
    pub legs: (u32, u32),
    /// When it has come to rest.
    pub rest: f32,
    pub red: bool,
}
/// Something that is heard.
#[derive(Clone, Copy, Debug)]
pub struct Knock {
    pub t: f32,
    pub p: V,
    pub what: Sound,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    /// Thousands of crumbs arrive, 0..1 for how many.
    Hail(f32),
    /// One blade bursts on the floor, 0..1 for how large it was.
    Blade(f32),
    /// Mesh with glass in it is shaken, 0..1 for how hard.
    Mesh(f32),
}
impl Sound {
    /// When the whole front of a building goes, nobody can tell the tenth crash from the
    /// third. So in so many seconds no more than so many of one kind begin.
    fn limit(&self) -> (f32, usize) {
        match self {
            Self::Hail(_) => (0.25, 3),
            Self::Blade(_) => (0.10, 3),
            Self::Mesh(_) => (0.25, 2),
        }
    }
}
/// So many breaking panes are heard in one step.
const CRASHES: usize = 3;

/// Glass on the floor, by squares.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    /// The square, counted from the middle of the world, and the height of the floor.
    pub x: i32,
    pub z: i32,
    pub y: f32,
    /// Square metres of glass for each square metre of floor, and when most of it is there.
    pub much: f32,
    pub when: f32,
}
/// A square of littered floor as one sees it: cut off where the floor ends, and with so much
/// glass at each corner that it thins out to nothing on all sides.
#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub x: i32,
    pub z: i32,
    pub y: f32,
    /// The part of the square that is there: from x and z to x and z, 0..1.
    pub part: [f32; 4],
    /// At its corners: x and z low, x high, z high, both high.
    pub much: [f32; 4],
    pub when: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Litter {
    pub patches: Vec<Patch>,
    find: HashMap<(i32, i32, i32), u32, BuildHasherDefault<Quick>>,
}
/// Turns the number of a square into a place in a table. The one that comes with the
/// language is safe against enemies and takes ten times as long.
#[derive(Clone, Copy, Default)]
struct Quick(u64);
impl Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 29
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_i32(*b as i32));
    }
    fn write_i32(&mut self, i: i32) {
        self.0 = (self.0.rotate_left(21) ^ i as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}
impl Litter {
    fn key(x: i32, z: i32, y: f32) -> (i32, i32, i32) {
        (x, z, (y * 40.).round() as i32)
    }
    fn square(p: V) -> (i32, i32) {
        ((p.0 / CELL).floor() as i32, (p.2 / CELL).floor() as i32)
    }
    fn patch(&mut self, x: i32, z: i32, y: f32) -> &mut Patch {
        let all = &mut self.patches;
        let i = *self.find.entry(Self::key(x, z, y)).or_insert_with(|| {
            all.push(Patch { x, z, y, much: 0., when: 0. });
            all.len() as u32 - 1
        });
        &mut all[i as usize]
    }
    /// More glass for a square, which gets there at the moment `when`.
    fn add(&mut self, x: i32, z: i32, y: f32, much: f32, when: f32) {
        let p = self.patch(x, z, y);
        let all = p.much + much;
        p.when = if all > 1e-9 { (p.when * p.much + when * much) / all } else { when };
        p.much = all;
    }
    fn at(&self, x: i32, z: i32, y: f32) -> Option<&Patch> {
        // The height may be off by a little, so ask the neighbours as well.
        let (x, z, k) = Self::key(x, z, y);
        [k, k - 1, k + 1].iter().find_map(|k| self.find.get(&(x, z, *k))).map(|i| &self.patches[*i as usize])
    }
    /// How much lies in a square in the end, 0 for none.
    pub fn much(&self, x: i32, z: i32, y: f32) -> f32 {
        self.at(x, z, y).map_or(0., |p| p.much)
    }
    /// How much of it has arrived by the moment `t`.
    fn arrived(&self, x: i32, z: i32, y: f32, t: f32) -> f32 {
        self.at(x, z, y).filter(|p| p.when <= t).map_or(0., |p| p.much)
    }
}

/// Everything that comes of one broken pane, worked out once.
#[derive(Clone, Debug)]
pub struct Fall {
    pub pane: Pane,
    pub corners: Vec<Spot>,
    pub legs: Vec<Leg>,
    pub plates: Vec<Plate>,
    /// Sorted by the time when they come to rest.
    pub crumbs: Vec<Crumb>,
    pub flaps: Vec<cracks::Flap>,
    pub pushes: Vec<Push>,
    pub litter: Litter,
    pub tiles: Vec<Tile>,
    bare: Shared<Bare>,
    /// Sorted by time.
    pub knocks: Vec<Knock>,
    /// From here on nothing moves any more.
    pub calm: f32,
    /// Where most of it lies.
    pub foot: V,
    /// The box around everything, from the pane down to the last crumb.
    pub low: V,
    pub high: V,
}
impl Fall {
    /// The stretch of its way that a piece is on.
    #[cfg(test)]
    fn leg(&self, legs: (u32, u32), t: f32) -> &Leg {
        let all = &self.legs[legs.0 as usize..legs.1 as usize];
        let k = all.partition_point(|l| l.t <= t);
        &all[k.max(1) - 1]
    }
    /// The last stretch: where it stays.
    pub fn end(&self, legs: (u32, u32)) -> &Leg {
        &self.legs[legs.1 as usize - 1]
    }
    pub fn shape(&self, plate: &Plate) -> &[Spot] {
        &self.corners[plate.corners.0 as usize..plate.corners.1 as usize]
    }
    /// How far a flap is bent at its tip, in radians, towards the side the blow went.
    pub fn bent(&self, k: usize, t: f32) -> f32 {
        let mut bend = self.hanging(k, t);
        for p in self.pushes.iter().filter(|p| p.flap == k && t > p.t) {
            // Aside while somebody is there. Then it swings back, but it stays bent.
            let open = p.side * (0.9 + 0.6 * p.hard);
            let back = (t - p.past).max(0.);
            let stays = if self.flaps[k].heavy { 0.18 } else { 0.55 };
            let left = stays + (1. - stays) * (-back * 2.6).exp() * (back * TAU / 0.8).cos();
            bend += (open - bend) * smooth((t - p.t) / 0.12) * left;
        }
        bend
    }
    /// The same as long as nobody touches it.
    fn hanging(&self, k: usize, t: f32) -> f32 {
        let f = &self.flaps[k];
        let mut dice = Dice::new(k as u32 * 77 + (f.far * 1000.) as u32);
        let s = t - TEAR - 0.05 * dice.roll();
        if s <= 0. {
            // It gives a little before it tears.
            return 0.05 * (t / TEAR).clamp(0., 1.);
        }
        if f.heavy {
            // Its own weight pulls it straight again, but not all the way.
            let hang = if self.pane.flat { 1.42 } else { 0.42 };
            return hang * (1. - (-s * 9.).exp()) + 1.05 * (-s / 1.25).exp() * (s * TAU / 1.12).sin();
        }
        let end = if self.pane.flat { dice.span(0.7, 1.5) } else { dice.span(0.35, 1.75) };
        end * (1. - (-s * 13.).exp() * (s * 27.).cos())
    }
}
/// What does not change any more when somebody goes through: how high the glass lies where,
/// and when most of it is heard.
#[derive(Debug, Default)]
struct Bare {
    litter: Litter,
    hail: Vec<Knock>,
}
/// Somebody goes through torn mesh and takes a flap along.
#[derive(Clone, Copy, Debug)]
pub struct Push {
    flap: usize,
    /// When he touches it, and when he is past it.
    t: f32,
    past: f32,
    /// 1 for the side the blow went to, and how hard it was, 0..1.
    side: f32,
    hard: f32,
}
/// Seconds until wired glass gives way.
pub const TEAR: f32 = 0.055;

/// Something a piece can fall on, and the moment it breaks itself, if it is a pane.
#[derive(Clone, Copy, Debug)]
struct Solid {
    low: V,
    high: V,
    until: f32,
}
#[derive(Clone, Copy, Debug)]
struct Hit {
    t: f32,
    p: V,
    n: V,
    solid: usize,
}
/// The size of a piece on its way.
#[derive(Clone, Copy)]
enum Body<'a> {
    Small(Sort, f32),
    /// Its corners and half its thickness.
    Flat(&'a [Spot], f32),
}
impl Body<'_> {
    /// How far it reaches from its middle.
    fn reach(&self) -> f32 {
        match self {
            Self::Small(_, size) => size * 0.5,
            Self::Flat(corners, _) => cracks::reach(corners, (0., 0.)),
        }
    }
    /// How high its middle is above the floor when it touches down turned like this.
    fn low(&self, q: Turn) -> f32 {
        match self {
            Self::Small(_, size) => size * 0.5,
            Self::Flat(corners, half) => {
                let (a, b, n) = (q.of(X).1, q.of(Y).1, q.of(Z).1);
                corners.iter().map(|c| -(c.0 * a + c.1 * b)).fold(0., f32::max) + half * n.abs()
            }
        }
    }
}

/// All solids near a pane, sorted into columns: a piece on its way asks only for those in the
/// columns that it flies through. There are a thousand, and it meets one or two of them.
struct Ground<'a> {
    solids: &'a [Solid],
    /// The first column, how many there are to the side and deep, and what stands in them.
    from: (f32, f32),
    size: (usize, usize),
    columns: Vec<Vec<u32>>,
    /// Below this there is nothing any more.
    bottom: f32,
}
impl<'a> Ground<'a> {
    const WIDE: f32 = 0.8;
    /// Every column knows what is this close to it, too.
    const EDGE: f32 = 0.16;
    fn new(solids: &'a [Solid], mid: V) -> Self {
        // Whatever is farther out than this stands in the columns at the border.
        let reach = 24.;
        let from = (mid.0 - reach, mid.2 - reach);
        let n = (2. * reach / Self::WIDE) as usize;
        let mut new = Self { solids, from, size: (n, n), columns: vec![Vec::new(); n * n], bottom: 9e9 };
        for (i, s) in solids.iter().enumerate() {
            new.bottom = new.bottom.min(s.low.1);
            let (a, b) = new.column(s.low.0 - Self::EDGE, s.low.2 - Self::EDGE);
            let (c, d) = new.column(s.high.0 + Self::EDGE, s.high.2 + Self::EDGE);
            for z in b..=d {
                (a..=c).for_each(|x| new.columns[z * n + x].push(i as u32));
            }
        }
        new
    }
    fn column(&self, x: f32, z: f32) -> (usize, usize) {
        let at = |x: f32, from: f32, n: usize| (((x - from) / Self::WIDE).max(0.) as usize).min(n - 1);
        (at(x, self.from.0, self.size.0), at(z, self.from.1, self.size.1))
    }
    /// The solids around a place, seen from above.
    fn at(&self, p: V) -> impl Iterator<Item = &Solid> {
        let (x, z) = self.column(p.0, p.2);
        self.columns[z * self.size.0 + x].iter().map(|i| &self.solids[*i as usize])
    }
}
/// Works out one [`Fall`].
struct Maker<'a> {
    ground: &'a Ground<'a>,
    /// Who goes through.
    passes: &'a [Pass],
    dice: Dice,
    blow: Blow,
    /// The wall that the pane stands on. Blades slide over it.
    sill: Vec<usize>,
    /// Square metres of glass that every crumb stands for.
    each: f32,
    /// How fast the current piece falls.
    pull: f32,
    /// Everything that has come to rest, until it is known on how much else it lies.
    landings: Vec<Landing>,
    f: Fall,
}
/// A piece comes to rest.
struct Landing {
    /// The stretch at the end of which it touches down, before it was turned to lie flat, and
    /// its number.
    leg: Leg,
    number: u32,
    /// When, and on what.
    t: f32,
    floor: f32,
    /// How it lies there if it is alone: which way up, and leaning to which side.
    flat: Turn,
    lean: V,
    loose: f32,
    /// How far it reaches from its middle, and how high up it is in the heap, 0..1.
    reach: f32,
    luck: f32,
}
/// What gets in the way of a piece that still stands in the frame.
enum Sweep {
    /// Somebody runs right into it.
    Hit(Bump),
    /// He goes past so close to it that it loses its neighbours, and with them its hold: at
    /// this moment, and this fast.
    Past(f32, V),
}
/// Glass closer than this to somebody who goes through comes loose.
const BESIDE: f32 = 0.22;
/// A blade is long and thin, and it turns. Somebody touches it when its middle is this part of
/// its length away from him.
const REACH: f32 = 0.4;
/// A flat piece that is on its way: a clump or a blade.
#[derive(Clone, Copy)]
struct Loose {
    mid: Spot,
    corners: (u32, u32),
    born: f32,
    /// See [`Plate::free`].
    free: f32,
    /// The first of its legs.
    from: u32,
    /// It has stood in the pane until now.
    whole: bool,
    /// How often somebody ran into it.
    met: u32,
}
impl Maker<'_> {
    /// Every piece has dice of its own. So it does not matter for the others what becomes of
    /// it, and whoever goes through changes nothing but what he touches.
    fn own<T>(&mut self, what: impl FnOnce(&mut Self) -> T) -> T {
        let mine = Dice::new(self.dice.bits());
        let was = (std::mem::replace(&mut self.dice, mine), self.pull);
        let out = what(self);
        (self.dice, self.pull) = was;
        out
    }
    /// Where a flight ends. `low`: how high the middle of the piece is above whatever it
    /// lands on.
    fn meet(&self, leg: &Leg, low: f32, skip: &[usize]) -> Option<Hit> {
        let (p, v, pull) = (leg.p, leg.v, -leg.a.1);
        let place = |t: f32| p + v * t - Y * (0.5 * pull * t * t);
        let side = low.min(0.03);
        let within = |x: f32, a: f32, b: f32| x > a && x < b;
        // Column by column, a fifth of a second at a time.
        let mut from = 0f32;
        while from < 6. {
            let mut best = from + 0.2;
            let mut hit = None;
            let (a, b) = (place(from), place(best));
            if a.1.max(b.1) < self.ground.bottom - 1. {
                return None;
            }
            let (x0, z0) = self.ground.column(a.0.min(b.0), a.2.min(b.2));
            let (x1, z1) = self.ground.column(a.0.max(b.0), a.2.max(b.2));
            for i in (z0..=z1).flat_map(|z| (x0..=x1).map(move |x| (x, z))).flat_map(|(x, z)| &self.ground.columns[z * self.ground.size.0 + x]) {
                let i = *i as usize;
                let s = &self.ground.solids[i];
                let mut take = |t: f32, n: V, inside: &dyn Fn(V) -> bool| {
                    if t < 0. || t >= best || leg.t + t >= s.until {
                        return;
                    }
                    let q = place(t);
                    if inside(q) {
                        best = t;
                        hit = Some(Hit { t: leg.t + t, p: q, n, solid: i });
                    }
                };
                // On top of it.
                let low = if skip.contains(&i) { 0.02 } else { low };
                let top = s.high.1 + low;
                let over = |q: V| within(q.0, s.low.0, s.high.0) && within(q.2, s.low.2, s.high.2);
                let root = v.1 * v.1 + 2. * pull * (p.1 - top);
                if p.1 <= top && p.1 > s.high.1 - 0.03 && (v.1 <= 0. || root < 0.) {
                    // It lies there already, or hops so little that it never quite leaves.
                    take((2. * v.1 / pull).max(0.), Y, &over);
                } else if root >= 0. {
                    take((v.1 + root.sqrt()) / pull, Y, &over);
                }
                // Against its sides.
                let tall = |q: V| within(q.1, s.low.1, s.high.1);
                if v.0 != 0. {
                    let (face, n) = if v.0 > 0. { (s.low.0 - side, X * -1.) } else { (s.high.0 + side, X) };
                    take((face - p.0) / v.0, n, &|q| tall(q) && within(q.2, s.low.2, s.high.2));
                }
                if v.2 != 0. {
                    let (face, n) = if v.2 > 0. { (s.low.2 - side, Z * -1.) } else { (s.high.2 + side, Z) };
                    take((face - p.2) / v.2, n, &|q| tall(q) && within(q.0, s.low.0, s.high.0));
                }
                // From below.
                let under = s.low.1 - side;
                let root = v.1 * v.1 - 2. * pull * (under - p.1);
                if v.1 > 0. && under > p.1 && root > 0. {
                    take((v.1 - root.sqrt()) / pull, Y * -1., &over);
                }
            }
            if hit.is_some() {
                return hit;
            }
            from += 0.2;
        }
        None
    }
    /// The same for a piece that is turning: how high its middle is when it touches down
    /// depends on when that is.
    fn flight(&self, leg: &Leg, body: &Body, skip: &[usize]) -> Option<Hit> {
        let mut low = body.low(leg.q) * 0.5;
        let mut hit = None;
        for _ in 0..3 {
            hit = self.meet(leg, low, skip);
            let Some(h) = hit.filter(|h: &Hit| h.n.1 > 0.5) else { break };
            let now = body.low(leg.turn(h.t));
            if (now - low).abs() < 0.004 {
                break;
            }
            low = now;
        }
        hit
    }
    /// Is there floor at this height, and nothing standing on it?
    fn floor(&self, p: V, top: f32) -> bool {
        let mut there = false;
        for s in self.ground.at(p).filter(|s| p.0 > s.low.0 && p.0 < s.high.0 && p.2 > s.low.2 && p.2 < s.high.2) {
            if s.high.1 > top + LEVEL && s.low.1 < top + 0.04 {
                return false;
            }
            there |= (s.high.1 - top).abs() < LEVEL;
        }
        there
    }
    /// Which way up a piece comes to rest, if it arrives turned like `q`: that turn, the axis
    /// around which it leans on something, and how far.
    fn lie(&mut self, body: &Body, q: Turn) -> (Turn, V, f32) {
        let (down, loose) = match body {
            // On its broad side, or now and then on one of the others.
            Body::Small(sort, _) => (if *sort != Sort::Crumb || self.dice.bet(0.6) { Z } else if self.dice.bet(0.5) { X } else { Y }, 0.10),
            Body::Flat(..) => (Z, 0.02),
        };
        let now = q.of(down);
        let flat = q.then(Turn::between(now, if now.1 > 0. { Y } else { Y * -1. }));
        let angle = self.dice.roll() * TAU;
        (flat, V(angle.cos(), 0., angle.sin()), loose * self.dice.roll())
    }
    /// Let something fly, bounce, slide and lie down. Returns its legs, and when it rests.
    fn tumble(&mut self, mut leg: Leg, body: Body, lively: f32, much: f32) -> ((u32, u32), f32) {
        let from = self.f.legs.len() as u32;
        let mut rest = 99.;
        let size = body.reach() * 0.5;
        let (mut hops, mut met) = (0, 0);
        for _ in 0..16 {
            let hit = self.flight(&leg, &body, &[]);
            if let Some(b) = self.bump(&leg, size, hit.map_or(leg.t + 5., |h| h.t), met) {
                self.f.legs.push(leg);
                met += 1;
                leg = self.thrown(&leg, &b);
                continue;
            }
            let Some(hit) = hit else {
                // Down between the towers, out of sight.
                self.f.legs.push(leg);
                break;
            };
            hops += 1;
            let v = leg.speed(hit.t);
            if hit.n.1 < 0.5 {
                self.f.legs.push(leg);
                let away = v - hit.n * (v.dot(hit.n) * self.dice.span(1.1, 1.4));
                let q = leg.turn(hit.t);
                leg = Leg::free(self.pull, hit.t, hit.p + hit.n * 0.002, away * 0.7, q, leg.axis, -leg.w * 0.6);
                continue;
            }
            let drop = -v.1;
            let up = drop * self.dice.span(0.10, 0.40) * lively;
            if up > 0.45 && hops < 6 {
                self.f.legs.push(leg);
                let shove = (0.42 * drop * lively).min(1.3);
                let side = V(self.dice.sway() * shove, up, self.dice.sway() * shove);
                let q = leg.turn(hit.t);
                let axis = V(self.dice.sway(), 0.3 * self.dice.sway(), self.dice.sway()).unit();
                let w = self.dice.span(4., 22.);
                leg = Leg::free(self.pull, hit.t, hit.p, v.flat() * self.dice.span(0.4, 0.75) + side, q, axis, w);
                continue;
            }
            // That was the last hop. It turns so that it arrives lying down.
            let floor = self.ground.solids[hit.solid].high.1;
            let (flat, lean, loose) = self.lie(&body, leg.turn(hit.t));
            let q = flat.then(Turn::about(lean, loose));
            let low = body.low(q);
            self.landings.push(Landing { leg, number: self.f.legs.len() as u32, t: hit.t, floor, flat, lean, loose, reach: body.reach(), luck: self.dice.roll() });
            leg.arrive(q, hit.t);
            self.f.legs.push(leg);
            let left = v.flat() * self.dice.span(0.35, 0.7);
            rest = self.slide(hit.t, V(hit.p.0, floor + low, hit.p.2), left, q, floor);
            let end = *self.f.legs.last().unwrap();
            let (x, z) = Litter::square(end.p);
            let patch = self.f.litter.patch(x, z, floor);
            patch.when = (patch.when * patch.much + rest * much) / (patch.much + much).max(1e-9);
            patch.much += much / (CELL * CELL);
            // What it lies on may break, too.
            let until = self.ground.solids[hit.solid].until;
            if until > 99. {
                break;
            }
            let wake = until.max(rest) + 0.05 + 0.05 * self.dice.roll();
            leg = Leg::free(self.pull, wake, end.p, O, end.q, X, self.dice.span(-3., 3.));
            rest = 99.;
        }
        ((from, self.f.legs.len() as u32), rest)
    }
    /// The last bit on the floor, until it stops. Returns when that is.
    fn slide(&mut self, t: f32, at: V, v: V, q: Turn, floor: f32) -> f32 {
        let brake = self.dice.span(3.2, 6.5);
        let way = v.unit();
        let mut far = v.len().powi(2) / (2. * brake);
        // Not over an edge, and not into a wall.
        for _ in 0..6 {
            if far < 0.004 || self.floor(at + way * far, floor) && self.floor(at + way * (far * 0.5), floor) {
                break;
            }
            far *= 0.55;
        }
        if far < 0.004 {
            self.f.legs.push(Leg::still(t, at, q));
            return t;
        }
        let speed = (2. * brake * far).sqrt();
        let long = speed / brake;
        let w = self.dice.sway() * 5.;
        let leg = Leg { t, p: at, v: way * speed, a: way * -brake, q, axis: Y, w, dw: -w / long };
        self.f.legs.push(leg);
        self.f.legs.push(Leg::still(t + long, leg.place(t + long), leg.turn(t + long)));
        t + long
    }

    // --- somebody goes through ---------------------------------------------------

    /// When somebody runs into a piece on its way, before the moment `till`.
    fn bump(&self, leg: &Leg, size: f32, till: f32, met: u32) -> Option<Bump> {
        if met > 2 { None } else { wade::bump(self.passes, leg, size, till) }
    }
    /// How fast a piece is afterwards. It bounces off a little, and it slips off to the side:
    /// nothing rides along in front of a chest for long.
    fn shove(&mut self, v: V, b: &Bump) -> V {
        let to = v - b.way;
        let (into, hard) = (to.dot(b.n).min(0.), to.len());
        let along = to - b.n * to.dot(b.n);
        let ahead = b.way.unit();
        let mut side = b.n - ahead * b.n.dot(ahead);
        if side.len() < 0.08 {
            let any = V(self.dice.sway(), self.dice.sway(), self.dice.sway());
            side = any - ahead * any.dot(ahead);
        }
        let loose = V(self.dice.sway(), self.dice.sway(), self.dice.sway()) * (0.10 * hard);
        b.way + b.n * (-into * self.dice.span(0.06, 0.34)) + along * self.dice.span(0.35, 0.85) + side.unit() * (hard * self.dice.span(0.05, 0.30)) + loose
    }
    /// The way on for a piece that somebody ran into.
    fn thrown(&mut self, leg: &Leg, b: &Bump) -> Leg {
        // A part of a larger piece is somewhere else than the middle of that. What would be
        // inside of him gets out of there quickly.
        let (gap, n) = self.passes[b.pass].off(leg.place(b.t), b.t);
        let b = &Bump { n, ..*b };
        let v = self.shove(leg.speed(b.t), b) + n * (-gap * 12.).clamp(0., 3.5);
        let axis = V(self.dice.sway(), self.dice.sway(), self.dice.sway() + 0.01).unit();
        let w = self.dice.span(2., 7.) + (b.way.len() * self.dice.span(0.2, 1.4)).min(14.);
        let mut new = Leg::free(self.pull, b.t, leg.place(b.t) + b.n * 0.004, v, leg.turn(b.t), axis, w);
        if v.len() > FAST {
            // As fast as that only until it is out of his way.
            let slow = v * (FAST / v.len());
            let ahead = b.way.unit();
            let aside = (v - ahead * v.dot(ahead)).len().max(0.5);
            let out = (b.t + b.aside / aside).min(b.till);
            if out > b.t + 1e-3 && self.meet(&new, 0.01, &[]).is_none_or(|h| h.t > out + 1e-3) {
                self.f.legs.push(new);
                new = Leg::free(self.pull, out, new.place(out), slow, new.turn(out), axis, w);
            } else {
                new.v = slow;
            }
        }
        new
    }
    /// What becomes of a piece that waits at `p` until the moment `hold`, if somebody gets
    /// there first. `kick` is what the blow alone would give it.
    fn swept(&mut self, p: V, size: f32, hold: f32, kick: V) -> Option<Sweep> {
        if self.passes.is_empty() {
            return None;
        }
        let still = Leg::still(0., p, Turn::NONE);
        if let Some(b) = wade::bump(self.passes, &still, size, hold) {
            return Some(Sweep::Hit(b));
        }
        let b = wade::bump(self.passes, &still, size + BESIDE, hold)?;
        let near = (1. - (self.passes[b.pass].closest(p) - size).max(0.) / BESIDE).max(0.);
        let t = b.t + 0.01 + 0.09 * (1. - near) + 0.03 * self.dice.roll();
        let way = b.way * (FAST / b.way.len().max(FAST));
        (t < hold).then(|| Sweep::Past(t, kick * 0.7 + way * (0.4 * near * near)))
    }
    /// Whoever stands on a pane that breaks goes down with it. The glass around his feet
    /// keeps up with him: from now on it falls like him, and this is how fast it is at `t`.
    fn dragged(&mut self, p: V, t: f32) -> V {
        let mut down = 0f32;
        if self.f.pane.flat {
            for o in self.passes.iter().filter(|o| o.pull > PULL && o.from < 0.1) {
                let far = (p - o.ends[0]).flat().len();
                let near = 1. - smooth((far - 0.7) / 1.2);
                let pull = o.pull.min(wade::DROP);
                self.pull = self.pull.max(PULL + (pull - PULL) * near);
                down = down.max((pull * t - 0.6 * o.ways[0].1.min(0.)) * near);
            }
        }
        Y * -down
    }

    /// How much of the blow arrives at a place on the sheet, 0..1.
    fn share(&self, q: Spot) -> f32 {
        let r = self.f.pane.far(q) / (self.blow.wide * 1.25 + 0.03);
        1. / (1. + r * r * r * r)
    }
    /// How fast a piece from this place on the sheet flies off.
    fn kick(&mut self, q: Spot) -> V {
        let pane = self.f.pane;
        let share = self.share(q);
        let hard = self.blow.way.len();
        // With the blow, and away from the middle of it.
        let r = pane.far(q).max(0.01);
        let out = pane.u * ((q.0 - pane.at.0) / r) + pane.v * ((q.1 - pane.at.1) / r);
        let with = self.blow.way * (share * self.dice.span(0.62, 1.12)) + out * (hard * 0.20 * share * self.dice.roll());
        // All others only lose their hold. Most of them lean the way the blow went.
        let lean = pane.side * if self.dice.bet(0.76) { 1. } else { -0.8 };
        let loose = pane.n * (lean * self.dice.span(0.10, 0.85)) + pane.u * (0.22 * self.dice.sway()) + pane.v * (0.2 * self.dice.sway());
        with + loose * (1. - 0.7 * share)
    }
    /// Something small leaves a place at a certain time.
    fn spray(&mut self, sort: Sort, size: f32, t: f32, p: V, v: V) {
        self.own(|m| {
            let q = Turn::about(V(m.dice.sway(), m.dice.sway(), m.dice.sway() + 0.01).unit(), m.dice.roll() * PI);
            let axis = V(m.dice.sway(), m.dice.sway(), m.dice.sway() + 0.01).unit();
            let (w, luck) = (m.dice.span(3., 16.), m.dice.roll());
            let lively = if sort == Sort::Crumb { 1. } else { 0.75 };
            let much = m.each;
            let (legs, rest) = m.tumble(Leg::free(m.pull, t, p, v, q, axis, w), Body::Small(sort, size), lively, much);
            m.f.crumbs.push(Crumb { sort, size, luck, born: t, legs, rest, red: false });
        });
    }
    /// The same for something that stands in the pane until then. If somebody comes earlier,
    /// it goes with him.
    fn trickle(&mut self, sort: Sort, size: f32, t: f32, p: V, v: V) {
        let first = wade::bump(self.passes, &Leg::still(0., p, Turn::NONE), size, t);
        let (t, v) = first.map_or((t, v), |b| (b.t, self.shove(O, &b)));
        self.spray(sort, size, t, p, v * (FAST / v.len().max(FAST)));
    }
    /// Remember an outline, and return its middle and its corners from there.
    fn outline(&mut self, shape: &[Spot]) -> (Spot, (u32, u32)) {
        let mid = cracks::middle(shape);
        let from = self.f.corners.len() as u32;
        self.f.corners.extend(shape.iter().map(|q| (q.0 - mid.0, q.1 - mid.1)));
        (mid, (from, self.f.corners.len() as u32))
    }
    /// A flat piece has got this far. Its luck follows from where it was, so that it is the
    /// same whatever happens to it.
    fn plate(&mut self, l: &Loose, gone: f32) {
        let luck = chance((l.mid.0 * 9173.) as i32 as u32 ^ ((l.mid.1 * 7919.) as i32 as u32).rotate_left(16));
        self.f.plates.push(Plate { mid: l.mid, corners: l.corners, born: l.born, gone, legs: (l.from, self.f.legs.len() as u32), luck, free: l.free });
    }
    fn some(&self, corners: (u32, u32)) -> Vec<Spot> {
        self.f.corners[corners.0 as usize..corners.1 as usize].to_vec()
    }

    // --- toughened ------------------------------------------------------------

    fn toughened(&mut self) {
        let pane = self.f.pane;
        let area = pane.area();
        // Large panes come down in larger clumps.
        let size = (0.105 + 0.005 * area).min(0.15);
        let clumps = cracks::clumps(pane.w, pane.h, pane.at, size, &mut self.dice);
        let count = (area * 230.).clamp(260., 1500.);
        self.each = area / count;
        // Right at the blow it is blown out in single crumbs, most of them with it.
        let hole = (self.blow.wide * 1.1 + 0.04).min(pane.w.min(pane.h));
        let blown = ((hole * hole * PI) / self.each).clamp(110., 260.) as usize;
        for _ in 0..blown {
            let (a, r) = (self.dice.roll() * TAU, hole * self.dice.roll().sqrt());
            let q = (pane.at.0 + a.cos() * r, pane.at.1 + a.sin() * r);
            if q.0.abs() > pane.w || q.1.abs() > pane.h {
                continue;
            }
            let hard = self.blow.way.len();
            let cone = V(self.dice.sway(), self.dice.sway(), self.dice.sway()) * (0.34 * hard);
            let v = if self.dice.bet(0.13) {
                self.blow.way * -self.dice.span(0.08, 0.30) + cone * 0.5
            } else {
                self.blow.way * self.dice.span(0.35, 1.35) + cone
            };
            let (t, size) = (self.dice.roll() * 0.03, self.dice.span(0.007, 0.017));
            self.spray(Sort::Crumb, size, t, pane.place(q), v);
        }
        for shape in clumps {
            self.own(|m| m.clump(&shape));
        }
        // Single crumbs trickle down between them.
        for _ in 0..(count * 0.42) as usize {
            self.own(|m| {
                let q = ((2. * m.dice.roll() - 1.) * pane.w, (2. * m.dice.roll() - 1.) * pane.h);
                let share = m.share(q);
                let t = 0.05 + pane.far(q) / 15. * (1. - 0.8 * share) + 0.35 * m.dice.roll() * m.dice.roll();
                let (v, size) = (m.kick(q), m.dice.span(0.007, 0.014));
                let p = pane.place(q);
                let v = v + m.dragged(p, t);
                m.trickle(Sort::Crumb, size, t, p, v);
            });
        }
        // And a few let go of the frame long after everything else.
        for _ in 0..(6. + 3. * area) as usize {
            let x = 2. * self.dice.roll() - 1.;
            let side = if self.dice.bet(0.6) { 2 } else { self.dice.bet(0.5) as usize };
            let q = [(pane.w * 0.985, x * pane.h), (-pane.w * 0.985, x * pane.h), (x * pane.w, pane.h * 0.985)][side];
            let t = 0.8 + 3.4 * self.dice.roll() * self.dice.roll();
            if !pane.held[side] {
                continue;
            }
            let v = pane.n * (0.35 * self.dice.sway());
            let size = self.dice.span(0.007, 0.013);
            self.spray(Sort::Crumb, size, t, pane.place(q), v);
        }
        // A few arrive first, then the lower half of the pane comes down, then the rest.
        let (p, much) = (self.foot(), (area / 7.).clamp(0.25, 1.));
        for (share, part) in [(0.015, 0.25), (0.14, 1.), (0.62, 0.7)] {
            let t = self.arrival(share);
            self.f.knocks.push(Knock { t, p, what: Sound::Hail(much * part) });
        }
    }
    /// One clump, from the moment when the cracks have run through the pane.
    fn clump(&mut self, shape: &[Spot]) {
        let pane = self.f.pane;
        let turn = pane.turn();
        let (mid, corners) = self.outline(shape);
        let (r, share, p) = (pane.far(mid), self.share(mid), pane.place(mid));
        // It hangs there for a moment. Then the collapse runs outwards from the blow. What
        // stands below the hole has something to stand on for a little longer, but not if a
        // blast takes all of it at once.
        let below = if pane.flat { 0. } else { ((pane.at.1 - mid.1) * 0.05).max(0.) };
        let mut hold = 0.05 + (r / 15.) * (1. - 0.8 * share) + below * (1. - share) + 0.05 * self.dice.roll();
        let dent = 0.030 * (-(r / 0.42) * (r / 0.42)).exp() + 0.004;
        let from = self.f.legs.len() as u32;
        let mut wait = Leg::still(0., p, turn);
        wait.v = pane.n * (pane.side * dent / hold);
        self.f.legs.push(wait);
        // The upper edge comes first, or the lower one, as in a sheet that folds.
        let tilt = pane.u * self.dice.sign() + pane.v * (0.5 * self.dice.sway()) + pane.n * (0.4 * self.dice.sway());
        let mut kick = self.kick(mid);
        let w = self.dice.span(0.2, 1.6) + 7. * share * self.dice.roll();
        let dw = self.dice.span(0.5, 5.);
        kick = kick + self.dragged(p, hold);
        let mut free = 0.;
        let leg = match self.swept(p, 0.6 * cracks::reach(shape, mid), hold, kick) {
            Some(Sweep::Hit(b)) => {
                hold = b.t;
                free = 0.12;
                self.thrown(&wait, &b)
            }
            other => {
                if let Some(Sweep::Past(t, v)) = other {
                    (hold, kick) = (t, v);
                }
                Leg { dw, ..Leg::free(self.pull, hold, wait.place(hold), kick, turn, tilt.unit(), w) }
            }
        };
        // A blast shakes them loose at once.
        let free = hold - free - 0.32 * share * ((self.blow.way.len() - 5.) / 6.).clamp(0., 1.);
        self.descend(Loose { mid, corners, born: 0., free, from, whole: true, met: 0 }, leg);
    }
    /// A clump on its way down. Large ones come apart in the air, and what reaches the
    /// floor bursts there.
    fn descend(&mut self, l: Loose, leg: Leg) {
        let shape = self.some(l.corners);
        let half = self.f.pane.thick * 0.5;
        self.f.legs.push(leg);
        let hit = self.flight(&leg, &Body::Flat(&shape, half), &[]);
        let mut end = hit.map_or(leg.t + 4., |h| h.t);
        let size = cracks::reach(&shape, (0., 0.));
        // Those that waited in the pane are still in one piece.
        let apart = leg.t + self.dice.span(0.07, 0.42);
        let mut parts = size > 0.05 && (l.whole || size > 0.08) && apart < end - 0.05 && self.dice.bet(0.75);
        if parts {
            end = apart;
        }
        let bump = self.bump(&leg, 0.6 * size, end, l.met);
        if let Some(b) = bump {
            (end, parts) = (b.t, true);
        }
        self.plate(&l, end);
        let (at, q, v) = (leg.place(end), leg.turn(end), leg.speed(end));
        if parts {
            // In two, across.
            let a = self.dice.roll() * TAU;
            let p = (0.2 * size * self.dice.sway(), 0.2 * size * self.dice.sway());
            let two = if size > 0.04 { cracks::split(&shape, p, (a.cos(), a.sin())) } else { [shape.clone(), Vec::new()] };
            for part in two.into_iter().filter(|s| !s.is_empty()) {
                self.own(|m| {
                    let (c, corners) = m.outline(&part);
                    let off = q.of(V(c.0, c.1, 0.));
                    let own = v + off.unit() * m.dice.span(0.05, 0.45) + cross(leg.whirl(end), off);
                    let axis = (leg.axis + V(m.dice.sway(), m.dice.sway(), m.dice.sway()) * 0.8).unit();
                    let w = leg.w + leg.dw * (end - leg.t) + m.dice.span(-1., 3.);
                    let from = m.f.legs.len() as u32;
                    let mut leg = Leg::free(m.pull, end, at + off, own, q, axis, w);
                    if let Some(b) = &bump {
                        leg = m.thrown(&leg, b);
                    }
                    let free = if bump.is_some() { l.free.min(end - 0.1) } else { l.free };
                    m.descend(Loose { mid: (l.mid.0 + c.0, l.mid.1 + c.1), corners, born: end, free, from, whole: false, met: l.met + bump.is_some() as u32 }, leg);
                });
            }
            // A few crumbs come off it.
            for _ in 0..if bump.is_some() { (cracks::area(&shape) / self.each * 0.3 + self.dice.roll()) as usize } else { 0 } {
                let c = cracks::inside(&shape, &mut self.dice);
                let v = self.shove(v, &bump.unwrap());
                let size = self.dice.span(0.007, 0.014);
                self.spray(Sort::Crumb, size, end, at + q.of(V(c.0, c.1, 0.)), v * (FAST / v.len().max(FAST)));
            }
            return;
        }
        let Some(hit) = hit else { return };
        // It bursts into the crumbs it was made of.
        let n = (cracks::area(&shape) / self.each * 0.55 + self.dice.roll()) as usize;
        for _ in 0..n.min(14) {
            let c = cracks::inside(&shape, &mut self.dice);
            let off = q.of(V(c.0, c.1, 0.));
            let back = v - hit.n * (v.dot(hit.n) * self.dice.span(1., 1.28));
            let side = V(self.dice.sway(), 0., self.dice.sway()) * (0.24 * v.len()).min(1.5);
            // What was still above the floor keeps falling.
            let v = if off.1 > 0.02 { v * self.dice.span(0.5, 0.9) + side * 0.5 } else { back * 0.75 + side };
            let size = self.dice.span(0.007, 0.015);
            self.spray(Sort::Crumb, size, end, at + off + Y * 0.004, v);
        }
        // Some of it still clings together.
        if hit.n.1 > 0.5 && self.dice.bet(0.30) {
            let mut left = shape;
            let first = self.dice.roll() * TAU;
            for i in 0..5 {
                let a = first + i as f32 * TAU / 5. + 0.6 * self.dice.sway();
                let r = self.dice.span(0.010, 0.034);
                let less = cracks::keep(&left, (a.cos() * r, a.sin() * r), (-a.sin(), a.cos()));
                if cracks::area(&less) > 0.0004 {
                    left = less;
                }
            }
            let (c, corners) = self.outline(&left);
            let lying = self.some(corners);
            let off = q.of(V(c.0, c.1, 0.));
            let leg = Leg::free(self.pull, end, at + off + Y * 0.004, V(v.0 * 0.4, 0.25 * self.dice.roll(), v.2 * 0.4), q, leg.axis, leg.w * 0.5);
            let much = cracks::area(&lying);
            let from = self.f.legs.len() as u32;
            self.tumble(leg, Body::Flat(&lying, half), 0.3, much);
            self.plate(&Loose { mid: (l.mid.0 + c.0, l.mid.1 + c.1), corners, born: end, from, ..l }, 9e9);
        }
    }

    // --- plain ------------------------------------------------------------------

    fn plain(&mut self) {
        let pane = self.f.pane;
        self.each = pane.area() / 900.;
        // Dust and splinters from the place that was hit.
        for _ in 0..56 {
            let hard = self.blow.way.len();
            let (a, r) = (self.dice.roll() * TAU, (self.blow.wide * 0.8 + 0.03).min(0.4) * self.dice.roll());
            let q = ((pane.at.0 + a.cos() * r).clamp(-pane.w, pane.w), (pane.at.1 + a.sin() * r).clamp(-pane.h, pane.h));
            let cone = V(self.dice.sway(), self.dice.sway(), self.dice.sway()) * (0.38 * hard);
            let v = self.blow.way * if self.dice.bet(0.2) { -self.dice.span(0.05, 0.3) } else { self.dice.span(0.3, 1.25) } + cone;
            let (t, size) = (self.dice.roll() * 0.03, self.dice.span(0.008, 0.026));
            self.spray(Sort::Splinter, size, t, pane.place(q), v);
        }
        let blades = cracks::star(pane.w, pane.h, pane.at, pane.held, &mut self.dice);
        // One of those that hang on longest: somebody has to be the last.
        let last = blades.iter().enumerate().filter(|(_, b)| b.held && !b.stays && self.share(cracks::middle(&b.shape)) < 0.3);
        let last = last.max_by(|a, b| cracks::middle(&a.1.shape).1.total_cmp(&cracks::middle(&b.1.shape).1)).map(|(i, _)| i);
        let last = last.filter(|_| self.dice.bet(0.7) && !pane.flat);
        for (i, blade) in blades.iter().enumerate() {
            self.own(|m| m.blade(blade, last == Some(i)));
        }
    }
    /// One blade, from the moment when the cracks have run through the pane.
    fn blade(&mut self, blade: &cracks::Blade, last: bool) {
        let pane = self.f.pane;
        let turn = pane.turn();
        let (mid, corners) = self.outline(&blade.shape);
        let (share, r, at) = (self.share(mid), pane.far(mid), pane.place(mid));
        let from = self.f.legs.len() as u32;
        self.f.legs.push(Leg::still(0., at, turn));
        let l = Loose { mid, corners, born: 0., free: 0., from, whole: true, met: 0 };
        // Those next to the blow go with it. Then what has lost its hold, and last, one
        // after the other, what the frame still held.
        let hold = if blade.stays {
            9e9
        } else if share > 0.35 {
            0.004 + 0.05 * self.dice.roll() * (1. - share)
        } else if last {
            self.dice.span(1.3, 2.8)
        } else if blade.held && !pane.flat {
            let low = mid.1 < 0.;
            0.07 + r * 0.07 + if low { 0.95 } else { 0.42 } * self.dice.roll().powi(3)
        } else {
            0.035 + r * 0.05 + 0.10 * self.dice.roll()
        };
        if let Some((b, q)) = self.struck(&blade.shape, hold) {
            self.plate(&l, b.t);
            return self.crush(blade, &b, q, hold);
        }
        if blade.stays {
            return self.plate(&l, 9e9);
        }
        let kick = self.kick(mid);
        let wide = cracks::reach(&blade.shape, mid);
        let leg = self.leave(at, mid, wide, kick, hold, blade.held && share < 0.35 && !pane.flat, share);
        self.shed(l, leg);
    }
    /// How a blade leaves the frame.
    fn leave(&mut self, at: V, mid: Spot, wide: f32, kick: V, hold: f32, leans: bool, share: f32) -> Leg {
        let pane = self.f.pane;
        let turn = pane.turn();
        if leans {
            // It leans out of the frame before it falls, around the edge that held it.
            let side = pane.side * if self.dice.bet(0.8) { 1. } else { -1. };
            let foot = if mid.1 < 0. { 1. } else { -0.55 };
            let lean = self.dice.span(0.16, 0.30);
            let mut leg = Leg { a: pane.n * (side * self.dice.span(1.6, 3.8)) - Y * self.dice.span(0.8, 3.), ..Leg::still(hold, at, turn) };
            leg.axis = (cross(Y, pane.n * side) * foot + pane.n * (0.35 * self.dice.sway())).unit();
            leg.dw = self.dice.span(4., 11.);
            self.f.legs.push(leg);
            // Unless somebody gets there first.
            let t = self.bump(&leg, REACH * wide, hold + lean, 0).map_or(hold + lean, |b| b.t);
            Leg::free(self.pull, t, leg.place(t), leg.speed(t) + kick * 0.3, leg.turn(t), leg.axis, leg.dw * (t - hold))
        } else {
            let axis = (pane.u * self.dice.sign() + pane.v * self.dice.sway() + pane.n * (0.7 * self.dice.sway())).unit();
            let kick = kick + self.dragged(at, hold);
            Leg::free(self.pull, hold, at, kick, turn, axis, self.dice.span(0.4, 3.2) + 6. * share * self.dice.roll())
        }
    }
    /// Where and when somebody runs into a blade that stands in the frame until `hold`.
    fn struck(&self, shape: &[Spot], hold: f32) -> Option<(Bump, Spot)> {
        let mid = cracks::middle(shape);
        let at = |q: Spot, k: f32| (mid.0 + (q.0 - mid.0) * k, mid.1 + (q.1 - mid.1) * k);
        let places = shape.iter().flat_map(|q| [at(*q, 0.9), at(*q, 0.45)]).chain([mid]);
        let all = places.filter_map(|q| Some((wade::bump(self.passes, &Leg::still(0., self.f.pane.place(q), Turn::NONE), 0.03, hold)?, q)));
        all.min_by(|a, b| a.0.t.total_cmp(&b.0.t))
    }
    /// Somebody runs into a blade in its frame, at the place `q`. It breaks there, and only
    /// what is in his way goes along with him.
    fn crush(&mut self, blade: &cracks::Blade, b: &Bump, q: Spot, hold: f32) {
        let pane = self.f.pane;
        let turn = pane.turn();
        let size = cracks::area(&blade.shape);
        self.f.knocks.push(Knock { t: b.t, p: pane.place(q), what: Sound::Blade((size * 4.).clamp(0.04, 0.4)) });
        for part in self.shiver(blade.shape.clone(), q, 2 + (size * 50.).min(5.) as usize) {
            self.own(|m| {
                let (mid, corners) = m.outline(&part);
                let at = pane.place(mid);
                let wide = cracks::reach(&part, mid);
                let from = m.f.legs.len() as u32;
                let l = Loose { mid, corners, born: b.t, free: 0., from, whole: false, met: 1 };
                let still = Leg::still(b.t, at, turn);
                m.f.legs.push(still);
                // Whoever turns or stops before he gets there leaves it alone.
                let (plan, until) = (m.passes[b.pass].planned(), m.passes[b.pass].till);
                let mut quiet = b.t;
                if plan.closest(at) < 0.04 + 0.3 * wide {
                    let b = wade::bump(&[plan], &still, 0.04 + 0.3 * wide, 9e9).unwrap_or(Bump { t: b.t + 0.02, ..*b });
                    if b.t <= until {
                        let leg = m.thrown(&still, &b);
                        return m.shed(l, leg);
                    }
                    quiet = until;
                }
                // The others stay where they are, if something still holds them.
                let on = |x: f32, far: f32| (x - far).abs() < 0.004;
                let sides = [pane.w, -pane.w, pane.h, -pane.h];
                let foot = |k: usize| part.iter().filter(|q| on(if k < 2 { q.0 } else { q.1 }, sides[k])).count() > 1;
                let held = blade.held && (0..4).any(|k| pane.held[k] && foot(k));
                if held && blade.stays {
                    return m.plate(&l, 9e9);
                }
                let t = quiet + if held { 0.10 + 0.5 * m.dice.roll() } else { 0.01 + 0.08 * m.dice.roll() };
                let kick = m.kick(mid) * 0.6;
                let leg = m.leave(at, mid, wide, kick, t.min(hold.max(quiet + 0.01)), held && !pane.flat, 0.);
                m.shed(l, leg);
            });
        }
    }
    /// Break an outline, `cuts` times: small near the place `tip`, larger away from it.
    fn shiver(&mut self, shape: Vec<Spot>, tip: Spot, cuts: usize) -> Vec<Vec<Spot>> {
        let mut parts = vec![shape];
        for _ in 0..cuts {
            let near = |s: &[Spot]| cracks::area(s) / (0.05 + { let c = cracks::middle(s); (c.0 - tip.0).hypot(c.1 - tip.1) });
            let Some(k) = (0..parts.len()).max_by(|a, b| near(&parts[*a]).total_cmp(&near(&parts[*b]))) else { break };
            let part = parts.swap_remove(k);
            if cracks::area(&part) < 0.0007 {
                parts.push(part);
                break;
            }
            let c = cracks::middle(&part);
            let s = self.dice.span(0.0, 0.45);
            let p = (c.0 + (tip.0 - c.0) * s, c.1 + (tip.1 - c.1) * s);
            // Mostly across the way to the tip, now and then along it.
            let a = (c.1 - tip.1).atan2(c.0 - tip.0) + if self.dice.bet(0.62) { TAU / 4. } else { 0. } + 0.8 * self.dice.sway();
            parts.extend(cracks::split(&part, p, (a.cos(), a.sin())).into_iter().filter(|s| !s.is_empty()));
        }
        parts
    }
    /// A blade on its way down, which bursts wherever it touches something first.
    fn shed(&mut self, l: Loose, leg: Leg) {
        let shape = self.some(l.corners);
        let half = self.f.pane.thick * 0.5;
        self.f.legs.push(leg);
        let sill = std::mem::take(&mut self.sill);
        let hit = self.flight(&leg, &Body::Flat(&shape, half), &sill);
        self.sill = sill;
        let end = hit.map_or(leg.t + 5., |h| h.t);
        let wide = cracks::reach(&shape, (0., 0.));
        if let Some(b) = self.bump(&leg, REACH * wide, end, l.met) {
            // Somebody is in the way. What it breaks into flies on.
            self.plate(&l, b.t);
            let (at, q, v) = (leg.place(b.t), leg.turn(b.t), leg.speed(b.t));
            let tip = q.back().of(b.n * -0.4 * wide);
            let cuts = (cracks::area(&shape) * 60.).min(4.) as usize;
            for part in self.shiver(shape, (tip.0, tip.1), cuts) {
                self.own(|m| {
                    let (c, corners) = m.outline(&part);
                    let off = q.of(V(c.0, c.1, 0.));
                    let from = m.f.legs.len() as u32;
                    let own = Leg::free(m.pull, b.t, at + off, v + cross(leg.whirl(b.t), off), q, leg.axis, leg.w);
                    let leg = m.thrown(&own, &b);
                    m.shed(Loose { mid: (l.mid.0 + c.0, l.mid.1 + c.1), corners, born: b.t, from, whole: false, met: l.met + 1, ..l }, leg);
                });
            }
            return;
        }
        self.plate(&l, end);
        let Some(hit) = hit else { return };
        let (at, q, v, whirl) = (leg.place(hit.t), leg.turn(hit.t), leg.speed(hit.t), leg.whirl(hit.t));
        // The corner that touches first.
        let into = |c: &Spot| q.of(V(c.0, c.1, 0.)).dot(hit.n);
        let tip = *shape.iter().min_by(|a, b| into(a).total_cmp(&into(b))).unwrap();
        let size = cracks::area(&shape);
        let hard = (v.len() / 6.).clamp(0.2, 1.);
        self.f.knocks.push(Knock { t: hit.t, p: hit.p, what: Sound::Blade((size * 9.).clamp(0.05, 1.) * hard) });
        for part in self.shiver(shape, tip, (2. + (size * 90.).min(5.) * hard) as usize) {
            self.own(|m| {
                let (c, corners) = m.outline(&part);
                let lying = m.some(corners);
                let off = q.of(V(c.0, c.1, 0.));
                let own = v + cross(whirl, off);
                let deep = own.dot(hit.n);
                let near = 1. - ((c.0 - tip.0).hypot(c.1 - tip.1) / 0.25).min(1.);
                // Where it hit, it is thrown back. What is still in the air keeps falling.
                let v = own - hit.n * (deep * (0.35 + 0.8 * near * m.dice.span(0.9, 1.25)))
                    + V(m.dice.sway(), 0., m.dice.sway()) * (0.9 * hard) + off.flat().unit() * (0.5 * hard * m.dice.roll());
                let axis = (leg.axis + V(m.dice.sway(), m.dice.sway(), m.dice.sway())).unit();
                let w = leg.w * 0.6 + m.dice.span(-2., 5.) * (1. + near);
                let much = cracks::area(&lying);
                let from = m.f.legs.len() as u32;
                m.tumble(Leg::free(m.pull, hit.t, at + off, v, q, axis, w), Body::Flat(&lying, half), 0.55, much);
                m.plate(&Loose { mid: (l.mid.0 + c.0, l.mid.1 + c.1), corners, born: hit.t, from, ..l }, 9e9);
            });
        }
        for _ in 0..(3. + (size * 60.).min(9.)) as usize {
            let up = -v.dot(hit.n) * self.dice.span(0.08, 0.40);
            let v = v.flat() * 0.35 + hit.n * up + V(self.dice.sway(), 0.15 * self.dice.roll(), self.dice.sway()) * (1.7 * hard);
            let size = self.dice.span(0.007, 0.022);
            self.spray(Sort::Splinter, size, hit.t, hit.p + hit.n * 0.004, v);
        }
    }

    // --- wired --------------------------------------------------------------------

    fn wired(&mut self) {
        let pane = self.f.pane;
        let turn = pane.turn();
        let half = pane.thick * 0.5;
        self.each = pane.area() / 700.;
        let (flaps, out) = cracks::torn(pane.w, pane.h, pane.at, !pane.flat, pane.held, &mut self.dice);
        // Bits of glass fall out of the mesh: at the blow at once, then from everywhere for
        // as long as it shakes.
        for i in 0..(70. + 22. * pane.area()) as usize {
            self.own(|m| {
                let hard = m.blow.way.len();
                let first = i < 46;
                let q = if first {
                    let (a, r) = (m.dice.roll() * TAU, (m.blow.wide + 0.05).min(0.5) * m.dice.roll());
                    (pane.at.0 + a.cos() * r, pane.at.1 + a.sin() * r)
                } else {
                    ((2. * m.dice.roll() - 1.) * pane.w, (2. * m.dice.roll() - 1.) * pane.h)
                };
                let q = (q.0.clamp(-pane.w, pane.w), q.1.clamp(-pane.h, pane.h));
                let cone = V(m.dice.sway(), m.dice.sway(), m.dice.sway());
                let (t, v) = if first {
                    let back = m.dice.bet(0.25);
                    (m.dice.roll() * 0.05, m.blow.way * if back { -0.15 } else { m.dice.span(0.2, 0.95) } + cone * (0.3 * hard))
                } else {
                    (TEAR + 1.5 * m.dice.roll() * m.dice.roll(), pane.n * (pane.side * m.dice.span(-0.3, 1.1)) + cone * 0.4)
                };
                let size = m.dice.span(0.010, 0.027);
                m.trickle(Sort::Chip, size, t, pane.place(q), v);
            });
        }
        // What is torn out holds together and goes down in one piece.
        for shape in out {
            self.own(|m| {
                let (mid, corners) = m.outline(&shape);
                let shape = m.some(corners);
                let from = m.f.legs.len() as u32;
                let p = pane.place(mid);
                let wait = Leg::still(0., p, turn);
                m.f.legs.push(wait);
                let hold = TEAR + 0.05 * m.dice.roll();
                let v = m.kick(mid) * 0.55 + pane.n * (pane.side * m.dice.span(0.5, 1.3)) + m.dragged(p, hold);
                let axis = (pane.u * m.dice.sign() + pane.v * (0.5 * m.dice.sway())).unit();
                let w = m.dice.span(0.8, 3.2);
                let much = cracks::area(&shape);
                let leg = match m.swept(p, 0.3 * cracks::reach(&shape, (0., 0.)), hold, v) {
                    // It is too heavy and too large to fly like a crumb.
                    Some(Sweep::Hit(b)) => Leg { w, axis, ..m.thrown(&wait, &b) },
                    Some(Sweep::Past(t, v)) => Leg::free(m.pull, t, p, v, turn, axis, w),
                    None => Leg::free(m.pull, hold, p, v, turn, axis, w),
                };
                let (legs, _) = m.tumble(leg, Body::Flat(&shape, half), 0.35, much);
                if let Some(hit) = m.f.legs[..legs.1 as usize].get(legs.0 as usize + 1).copied() {
                    m.f.knocks.push(Knock { t: hit.t, p: hit.p, what: Sound::Mesh((much * 1.4).clamp(0.3, 1.)) });
                }
                m.plate(&Loose { mid, corners, born: 0., free: 0., from, whole: true, met: 0 }, 9e9);
            });
        }
        // The heavy flap squeals at the end of each swing.
        for (i, t) in [0.30, 0.86, 1.42].into_iter().enumerate() {
            let p = pane.place((0., pane.h * 0.7));
            self.f.knocks.push(Knock { t: TEAR + t, p, what: Sound::Mesh(0.22 - 0.06 * i as f32) });
        }
        // Whoever goes through pushes the flaps in his way open.
        for (k, f) in flaps.iter().enumerate() {
            let c = cracks::middle(&f.shape);
            let (p, wide) = (pane.place(c), 0.5 * cracks::reach(&f.shape, c));
            for pass in self.passes {
                let Some(b) = wade::bump(&[*pass], &Leg::still(0., p, Turn::NONE), wide, 9e9) else { continue };
                let pace = b.way.dot(pane.n);
                if pace.abs() < 0.3 {
                    continue;
                }
                let past = b.t + (pass.wide + 0.35) / pace.abs();
                self.f.pushes.push(Push { flap: k, t: b.t, past, side: pace.signum() * pane.side, hard: (pace.abs() / 3.).min(1.) });
                self.f.knocks.push(Knock { t: b.t, p, what: Sound::Mesh(0.10 + 0.16 * (pace.abs() / 6.).min(1.)) });
            }
        }
        self.f.flaps = flaps;
    }

    /// When this share of all crumbs has touched down.
    fn arrival(&self, share: f32) -> f32 {
        let mut first: Vec<f32> = self.f.crumbs.iter().map(|c| self.f.legs.get(c.legs.0 as usize + 1).map_or(9., |l| l.t)).collect();
        if first.is_empty() {
            return 0.3;
        }
        let k = ((first.len() - 1) as f32 * share) as usize;
        *first.select_nth_unstable_by(k, f32::total_cmp).1
    }
    /// Where most of it lies.
    fn foot(&self) -> V {
        let (mut p, mut sum) = (O, 1e-6);
        for c in &self.f.litter.patches {
            p = p + V((c.x as f32 + 0.5) * CELL, c.y, (c.z as f32 + 0.5) * CELL) * c.much;
            sum += c.much;
        }
        if sum < 1e-3 { self.f.pane.p } else { p * (1. / sum) }
    }
    /// Smooth out the litter, so that it does not end in squares, and cut it off where the
    /// floor ends.
    fn spread(&mut self) {
        let old = std::mem::take(&mut self.f.litter);
        let ground = self.ground;
        let mid = |x: i32, z: i32, y: f32| V((x as f32 + 0.5) * CELL, y, (z as f32 + 0.5) * CELL);
        let mut asked: HashMap<(i32, i32, i32), Vec<[f32; 4]>, BuildHasherDefault<Quick>> = HashMap::default();
        // By the millimetre: a mat on a floor is less than a step of `Litter::key` above it.
        let mut cover = |x: i32, z: i32, y: f32| asked.entry((x, z, (y * 1000.).round() as i32)).or_insert_with(|| cut(x, z, y, ground.at(mid(x, z, y)))).clone();
        // Does nothing stand on the floor between these two, like a wall? Litter does not
        // creep through to the other side.
        let open = |a: V, b: V| {
            let b = a.mix(b, 0.6);
            let (low, high) = (V(a.0.min(b.0), a.1, a.2.min(b.2)), V(a.0.max(b.0), a.1, a.2.max(b.2)));
            !ground.at(b).any(|s| s.high.1 > a.1 + 0.05 && s.low.1 < a.1 + 0.04 && s.low.0 < high.0 && s.high.0 > low.0 && s.low.2 < high.2 && s.high.2 > low.2)
        };
        const AROUND: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        let mut new = Litter::default();
        for round in 0..2 {
            // The first time everything gives some of its glass to the squares around it. The
            // second time nothing is given away, but there has to be a square on every side
            // where it can thin out to nothing.
            let from = if round == 0 { old.patches.clone() } else { new.patches.clone() };
            for c in &from {
                let mut kept = c.much;
                for (i, (dx, dz)) in AROUND.into_iter().enumerate() {
                    let (x, z) = (c.x + dx, c.z + dz);
                    let known = new.find.contains_key(&Litter::key(x, z, c.y));
                    if !known && (cover(x, z, c.y).is_empty() || !open(mid(c.x, c.z, c.y), mid(x, z, c.y))) {
                        continue;
                    }
                    let much = if round > 0 { 0. } else { c.much * if i < 4 { 0.12 } else { 0.04 } };
                    new.add(x, z, c.y, much, c.when);
                    kept -= much;
                }
                if round == 0 {
                    new.add(c.x, c.z, c.y, kept, c.when);
                }
            }
        }
        for c in &new.patches {
            let corner = |i: i32, j: i32| [(i, j), (i - 1, j), (i, j - 1), (i - 1, j - 1)].iter().map(|(a, b)| new.much(c.x + a, c.z + b, c.y)).sum::<f32>() / 4.;
            let much = [corner(0, 0), corner(1, 0), corner(0, 1), corner(1, 1)];
            if much.iter().sum::<f32>() > 0.004 {
                self.f.tiles.extend(cover(c.x, c.z, c.y).into_iter().map(|part| Tile { x: c.x, z: c.z, y: c.y, part, much, when: c.when }));
            }
        }
        self.f.litter = new;
    }
    /// Where a lot of glass lies, pieces lie on others, and none of them quite flat. That is
    /// only known in the end, so all of them are lifted a little now. `litter` is what lies
    /// there if nobody goes through: or what lies there already would move under his feet.
    fn heap(&mut self, litter: &Litter) {
        for l in std::mem::take(&mut self.landings) {
            let (x, z) = Litter::square(l.leg.place(l.t));
            let high = (litter.much(x, z, l.floor) * 0.006).min(0.022) * l.luck;
            if high < 5e-4 {
                continue;
            }
            // A long blade leans less, or its lower end would be in the floor.
            let more = (high * 9. * l.luck).min(high / l.reach);
            let q = l.flat.then(Turn::about(l.lean, l.loose + more));
            let k = l.number as usize;
            self.f.legs[k] = l.leg;
            self.f.legs[k].arrive(q, l.t);
            // Then it slides, or it lies still at once.
            let slides = !self.f.legs[k + 1].rests();
            for j in k + 1..=k + 1 + slides as usize {
                self.f.legs[j].p.1 += high;
            }
            self.f.legs[k + 1].q = q;
            if slides {
                self.f.legs[k + 2].q = self.f.legs[k + 1].turn(self.f.legs[k + 2].t);
            }
        }
    }
    /// `bare`: what comes of it if nobody goes through, unless this is just that.
    fn finish(mut self, bare: Option<&Shared<Bare>>) -> Fall {
        self.spread();
        self.f.bare = bare.cloned().unwrap_or_else(|| {
            let hail = self.f.knocks.iter().filter(|k| matches!(k.what, Sound::Hail(_))).copied().collect();
            Shared::new(Bare { litter: self.f.litter.clone(), hail })
        });
        let bare = self.f.bare.clone();
        self.heap(&bare.litter);
        // The hail is heard when it would be heard anyway, or some of it would come twice.
        self.f.knocks.retain(|k| !matches!(k.what, Sound::Hail(_)));
        self.f.knocks.extend(&bare.hail);
        self.f.foot = self.foot();
        let f = &mut self.f;
        f.crumbs.sort_by(|a, b| a.rest.total_cmp(&b.rest));
        f.knocks.sort_by(|a, b| a.t.total_cmp(&b.t));
        let pane = f.pane;
        let r = pane.u.abs() * pane.w + pane.v.abs() * pane.h;
        (f.low, f.high) = (pane.p - r, pane.p + r);
        let mut calm = if f.flaps.is_empty() { 0.3f32 } else { 6.5 };
        for p in &f.pushes {
            calm = calm.max(p.past + 3.);
        }
        // Whatever fell out of the world is over after some time.
        for (legs, gone) in f.crumbs.iter().map(|c| (c.legs, 9e9)).chain(f.plates.iter().map(|p| (p.legs, p.gone))) {
            let end = &f.legs[legs.1 as usize - 1];
            let lies = end.rests();
            let t = if gone < 99. { gone } else if lies { end.t } else { end.t + 5. };
            calm = calm.max(t);
            if lies {
                f.low = V(f.low.0.min(end.p.0), f.low.1.min(end.p.1), f.low.2.min(end.p.2));
                f.high = V(f.high.0.max(end.p.0), f.high.1.max(end.p.1), f.high.2.max(end.p.2));
            }
        }
        f.calm = calm;
        if pane.flesh {
            // Whoever went through left something on the glass around the hole.
            for c in &mut f.crumbs {
                c.red = (c.luck * 91.7).fract() < 0.14;
            }
        }
        self.f
    }
}
/// Two floors that differ by less than this are the same for litter.
const LEVEL: f32 = 0.012;
/// The parts of a square that have floor at the height `y`: each from left to right and from
/// back to front, 0..1. None of them overlap, or the litter there would count twice.
fn cut<'a>(x: i32, z: i32, y: f32, solids: impl Iterator<Item = &'a Solid>) -> Vec<[f32; 4]> {
    let (mut left, mut out) = (vec![[0f32, 0., 1., 1.]], Vec::new());
    for s in solids.filter(|s| (s.high.1 - y).abs() < LEVEL) {
        let part = |a: f32, i: i32| (a / CELL - i as f32).clamp(0., 1.);
        let [a, b, c, d] = [part(s.low.0, x), part(s.low.2, z), part(s.high.0, x), part(s.high.2, z)];
        if c - a < 0.02 || d - b < 0.02 {
            continue;
        }
        let mut next = Vec::new();
        for r in left {
            let q = [r[0].max(a), r[1].max(b), r[2].min(c), r[3].min(d)];
            if q[0] >= q[2] || q[1] >= q[3] {
                next.push(r);
                continue;
            }
            out.push(q);
            // What is left of it: before, behind, and at both ends in between.
            next.extend([[r[0], r[1], r[2], q[1]], [r[0], q[3], r[2], r[3]], [r[0], q[1], q[0], q[3]], [q[2], q[1], r[2], q[3]]].into_iter().filter(|r| r[2] - r[0] > 0.01 && r[3] - r[1] > 0.01));
        }
        left = next;
        if left.is_empty() {
            break;
        }
    }
    out
}
/// Slow start, slow end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Work out what comes of a broken pane. `bare` is what comes of it if nobody goes through,
/// if somebody has found that out already.
fn fall(b: &Break, held: cracks::Held, solids: &[Solid], bare: Option<Shared<Bare>>) -> Fall {
    let ground = Ground::new(solids, b.pane.p);
    if b.passes.is_empty() {
        return work(b, held, &ground, &[], None);
    }
    let bare = bare.unwrap_or_else(|| work(b, held, &ground, &[], None).bare);
    work(b, held, &ground, &b.passes, Some(&bare))
}
fn work(b: &Break, held: cracks::Held, ground: &Ground, passes: &[Pass], bare: Option<&Shared<Bare>>) -> Fall {
    let pane = Pane { held, ..Pane::new(b) };
    let bits = [b.pane.p.0, b.pane.p.1, b.pane.p.2, b.blow.at.0, b.blow.at.1, b.blow.at.2, b.blow.way.0, b.blow.way.2, b.when];
    let seed = bits.iter().fold(17u32, |s, x| (s ^ (x * 1000.).round() as i32 as u32).wrapping_mul(0x0100_0193));
    let foot = pane.p.1 - if pane.flat { 0. } else { pane.h };
    let under = |s: &Solid| (s.high.1 - foot).abs() < 0.12 && s.low.0 < pane.p.0 + 0.01 + pane.w * pane.u.0.abs() && s.high.0 > pane.p.0 - 0.01 - pane.w * pane.u.0.abs()
        && s.low.2 < pane.p.2 + 0.01 + pane.w * pane.u.2.abs() && s.high.2 > pane.p.2 - 0.01 - pane.w * pane.u.2.abs();
    let sill = ground.solids.iter().enumerate().filter(|(_, s)| under(s)).map(|(i, _)| i).collect();
    let empty = Fall {
        pane,
        corners: Vec::new(),
        legs: Vec::new(),
        plates: Vec::new(),
        crumbs: Vec::new(),
        flaps: Vec::new(),
        pushes: Vec::new(),
        litter: Litter::default(),
        tiles: Vec::new(),
        bare: Shared::default(),
        knocks: Vec::new(),
        calm: 0.,
        foot: pane.p,
        low: pane.p,
        high: pane.p,
    };
    let mut m = Maker { ground, passes, dice: Dice::new(seed), blow: b.blow, sill, each: 1., pull: PULL, landings: Vec::new(), f: empty };
    match pane.make {
        Make::Toughened => m.toughened(),
        Make::Plain => m.plain(),
        Make::Wired => m.wired(),
    }
    m.finish(bare)
}

/// One broken pane, what its pieces can fall on, and what comes of it, as soon as somebody
/// has worked it out.
#[derive(Clone)]
struct Known {
    of: Break,
    /// How many breaks there were when `ground` was collected.
    seen: usize,
    ground: Shared<Vec<Solid>>,
    held: cracks::Held,
    fall: Shared<OnceLock<Shared<Fall>>>,
    /// What was known until somebody came through, and up to which moment that is enough.
    /// Both are the same up to now, so nobody has to wait for the new one.
    old: Option<(Shared<Fall>, f32)>,
    /// The old one is of no use for the new one: a neighbour broke, so other sides hold the
    /// pane now, and even its cracks may run another way.
    anew: bool,
}
impl Known {
    /// Waits if another thread is just working on it.
    fn fall(&self) -> Shared<Fall> {
        let bare = self.old.as_ref().filter(|_| !self.anew).map(|o| o.0.bare.clone());
        self.fall.get_or_init(|| Shared::new(fall(&self.of, self.held, &self.ground, bare))).clone()
    }
    /// The same for the rules. When they begin to ask for the new one does not depend on how
    /// quickly it is ready.
    fn sure(&self, now: f32) -> Shared<Fall> {
        match &self.old {
            Some((old, until)) if now < *until => old.clone(),
            _ => self.fall(),
        }
    }
}
/// For so many seconds the old one is enough.
const ENOUGH: f32 = 0.03;
/// What has been worked out about all the broken panes. It is no part of a saved game:
/// after loading it is worked out again, with the same result.
#[derive(Default)]
pub struct Heap {
    known: Mutex<Vec<Known>>,
    /// Which sounds of falling pieces have begun a moment ago, and when.
    heard: Vec<(f32, Sound)>,
}
impl Clone for Heap {
    fn clone(&self) -> Self {
        Self { known: Mutex::new(self.known.lock().unwrap().clone()), heard: self.heard.clone() }
    }
}
impl Store for Heap {
    fn put(&self, _: &mut Vec<u8>) {}
    fn get(_: &mut &[u8]) -> Option<Self> {
        Some(Self::default())
    }
    fn shape(out: &mut String) {
        out.push_str("Heap");
    }
}

impl Game {
    /// A pane or a grille breaks. For the rules it is gone at once.
    pub fn shatter(&mut self, block: usize, blow: Blow) {
        let b = self.w[block];
        if !matches!(b.kind, Kind::Glass | Kind::Vent) {
            return;
        }
        self.w[block] = Block::GONE;
        self.changed(b.p, if b.kind == Kind::Vent { vigil::What::Grille } else { vigil::What::Pane });
        if b.kind == Kind::Vent {
            for i in 0..26u32 {
                let r = |k: u32| chance(i * 7 + k + block as u32 * 131) * 2. - 1.;
                let p = b.p + V(b.h.0 * r(0), b.h.1 * r(1), b.h.2 * r(2));
                self.fx.push((p, V(r(3) * 2.4, r(4) * 1.5 - 1., r(5) * 2.4), 0.7, 0x68758a));
            }
            self.sounds.push(Cue::Crash(b.p, 0.4));
            self.noise.push((b.p, 6.));
            return;
        }
        let others = self.breaks.iter().rev().take_while(|o| o.when == self.clock).count();
        self.breaks.push(Break { pane: b, blow, when: self.clock, passes: Vec::new() });
        if others < CRASHES {
            // The clock of the world may run slowly, but not the ears of the player.
            let late = blow.late / self.world_rate();
            self.sounds.push(Cue::Glass(b.p, glazing::make(&b), late));
        }
        self.noise.push((b.p, 15.));
    }
    /// The edge of the blade goes through a pane, looking along `d`. It takes the glass along
    /// the way it cuts, and it is not there yet.
    pub fn slit(&self, at: V, d: V) -> Blow {
        use cuts::Stroke::*;
        // To the right and up, as the player sees it.
        let (right, up) = match self.poise.cuts.now.stroke {
            Down => (-0.75, -0.60),
            Back => (0.95, 0.05),
            Over => (-0.15, -0.95),
            Up => (0.65, 0.70),
            Thrust => (0.05, 0.),
            Sweep => (-0.95, -0.15),
            Cross => (0.70, -0.60),
        };
        let side = self.right();
        let way = d * 4.2 + (side * right + cross(side, d) * up) * 2.4;
        // At the end of a leap the blade is there at once (plunge.rs).
        let late = if self.poise.swing < 0.01 { cuts::CROSS } else { 0.02 };
        Blow { late: late * self.world_rate(), ..Blow::new(at, way, 0.30) }
    }
    /// Every pane within `r` metres of `p` breaks. What did it comes from there and drives
    /// the glass away at `hard` metres per second.
    pub fn shatter_near(&mut self, p: V, r: f32, hard: f32) {
        let panes = self.w.iter().enumerate().filter(|(_, b)| b.kind == Kind::Glass);
        let mut hit: Vec<(f32, usize, Blow)> = panes
            .map(|(i, b)| (i, Blow::on(b, p, O, 0.35 + 0.35 * r)))
            .map(|(i, blow)| ((p - blow.at).len(), i, blow))
            .filter(|(gap, ..)| *gap < r)
            .collect();
        // One after the other, as the wave gets there.
        hit.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (gap, i, blow) in hit {
            let b = self.w[i];
            // Something heavy that lands on glass goes down through it.
            let way = if gap < 0.45 && glazing::sheet(&b).n == Y { Y * -1. } else { (b.p.mix(blow.at, 0.7) - p).unit() };
            let weaker = 1. - 0.6 * gap / r;
            self.shatter(i, Blow { way: way * (hard * weaker), late: gap / 120., ..blow });
        }
    }
    /// Pane number `i` as the eye sees it, if it is still there. For the rules it is gone when
    /// the key is pressed, for the eye only when the blade arrives.
    pub fn pane(&self, i: usize) -> Option<Block> {
        let now = self.w.get(i).copied().filter(|b| b.kind == Kind::Glass);
        now.or_else(|| {
            let was = level().w.get(i)?;
            let waits = |b: &&Break| self.clock < b.when + b.blow.late && b.pane.p == was.p;
            self.breaks.iter().rev().take(24).find(waits).map(|b| b.pane)
        })
    }
    /// What pieces of a pane can fall on. Doors, lifts and hanging loads move away from
    /// under them, so they do not count.
    fn ground(&self, b: &Break) -> Vec<Solid> {
        let around = |k: &Block| {
            let d = (k.p - b.pane.p).abs() - k.h - b.pane.h;
            // The deeper they fall the farther out they land.
            let deep = (b.pane.p.1 - b.pane.h.1 - k.top()).max(0.);
            let reach = AROUND.max(3.2 * deep.sqrt());
            d.0 < reach && d.2 < reach && k.p.1 - k.h.1 < b.pane.top() + 2.
        };
        let moves = |i: usize| self.doors.iter().any(|d| d.block == i) || self.lifts.iter().any(|l| l.block == i) || self.slings.iter().any(|s| s.block == i);
        let solid = |k: &Block, until: f32| ledges::parts(k).into_iter().map(move |(low, high)| Solid { low, high, until });
        let mut out: Vec<Solid> = self.w.iter().enumerate().filter(|(i, k)| around(k) && !moves(*i)).flat_map(|(_, k)| solid(k, 9e9)).collect();
        // Panes that broke later were still there for a while.
        let start = b.when + b.blow.late;
        let later = self.breaks.iter().filter(|o| o.when > b.when && around(&o.pane));
        out.extend(later.flat_map(|o| solid(&o.pane, o.when + o.blow.late - start)));
        out
    }
    /// Which sides of a broken pane still have something next to them that holds what is
    /// left of it.
    fn held(&self, b: &Break) -> cracks::Held {
        let pane = Pane::new(b);
        let tough = pane.make == Make::Toughened;
        let holds = |k: &Block| if k.kind == Kind::Glass { tough } else { !matches!(k.kind, Kind::Body | Kind::Prop) };
        let near: Vec<&Block> = self.w.iter().filter(|k| holds(k) && k.overlaps(Block { h: b.pane.h + V(0.1, 0.1, 0.1), ..b.pane })).collect();
        pane.sides().map(|(out, far, half)| {
            let along = if out.dot(pane.u).abs() > 0.5 { pane.v } else { pane.u };
            // Most of its length, a gap for a cable does not count.
            let there = |x: f32| {
                let d = pane.p + out * (far + 0.03) + along * (half * x);
                near.iter().any(|k| { let d = (d - k.p).abs() - k.h; d.0.max(d.1).max(d.2) < 0.025 })
            };
            [-0.8, -0.4, 0., 0.4, 0.8].into_iter().filter(|x| there(*x)).count() > 2
        })
    }
    /// Bring the list of what is known up to date: one entry for each broken pane, in the
    /// same order. Nothing is worked out yet.
    fn heap(&self) -> std::sync::MutexGuard<'_, Vec<Known>> {
        let mut known = self.heap.known.lock().unwrap();
        let all = self.breaks.len();
        known.truncate(all);
        let same = |k: &Known, b: &Break| k.of.when.to_bits() == b.when.to_bits() && k.of.pane.p == b.pane.p && k.of.blow.at == b.blow.at;
        let line = |b: &Break| (b.passes.len(), b.passes.last().map_or(0, |p| p.till.to_bits()));
        for i in 0..all {
            let b = &self.breaks[i];
            if let Some(k) = known.get(i).filter(|k| same(k, b)) {
                // Somebody has come through since then.
                if line(&k.of) != line(b) {
                    let old = k.fall.get().cloned().or_else(|| k.old.as_ref().map(|o| o.0.clone()));
                    // Its cracks are the old ones, unless those are older than the last break next to it.
                    let anew = k.anew && k.fall.get().is_none();
                    known[i] = Known { of: b.clone(), fall: Shared::default(), old: old.map(|f| (f, self.clock + ENOUGH)), anew, ..k.clone() };
                }
                let k = &known[i];
                // A pane that broke since then may have carried some of it.
                let (low, high) = k.fall.get().or(k.old.as_ref().map(|o| &o.0)).map_or((b.pane.p - b.pane.h - V(AROUND, 9., AROUND), b.pane.p + b.pane.h + V(AROUND, 0., AROUND)), |f| (f.low, f.high));
                let place = Block { p: (low + high) * 0.5, h: (high - low) * 0.5 + V(0.1, 0.1, 0.1), kind: Kind::Body };
                if !self.breaks[k.seen.min(all)..].iter().any(|o| o.when > b.when && o.pane.overlaps(place)) {
                    known[i].seen = all;
                    continue;
                }
            }
            // What fell from this pane before its neighbour broke is the same up to now, as it
            // is when somebody comes through. Without it the rules had to work out the new
            // fall on the spot, five milliseconds in a single step, and the picture had no
            // pieces at all for a moment.
            // That holds for a moment after the neighbour broke, whenever somebody asks.
            let since = self.breaks.iter().filter(|o| o.when > b.when).map(|o| o.when).fold(b.when, f32::max);
            let old = known.get(i).filter(|k| same(k, b)).and_then(|k| k.fall.get().cloned().or_else(|| k.old.as_ref().map(|o| o.0.clone())));
            let new = Known { of: b.clone(), seen: all, ground: Shared::new(self.ground(b)), held: self.held(b), fall: Shared::default(), old: old.map(|f| (f, since + ENOUGH)), anew: true };
            if i < known.len() { known[i] = new } else { known.push(new) }
        }
        known
    }
    /// Everything that comes of all the broken panes, in the same order.
    pub fn falls(&self) -> Vec<(Break, Shared<Fall>)> {
        let known = self.heap().clone();
        known.iter().map(|k| (k.of.clone(), k.fall())).collect()
    }
    /// What comes of one of them, by its number in [`Game::breaks`].
    pub fn fall_of(&self, i: usize) -> Shared<Fall> {
        let known = self.heap()[i].clone();
        known.fall()
    }
    /// The same for the picture, which does not wait: `None` is still being worked out. If
    /// somebody has just come through, it gets what was known before that.
    pub fn glimpse(&self) -> Vec<(Break, Option<Shared<Fall>>)> {
        self.heap().iter().map(|k| (k.of.clone(), k.fall.get().or(k.old.as_ref().map(|o| &o.0)).cloned())).collect()
    }
    /// Pieces of glass arrive on the floor and are heard. Once per step.
    pub fn splinter(&mut self, dt: f32) {
        if self.breaks.is_empty() {
            return;
        }
        self.wade();
        // It takes a millisecond or two per pane, too long between two pictures. So others
        // do it on the side, while the cracks still run over the glass. After loading a
        // game that is done here as well, for all the panes in it.
        let new: Vec<Known> = self.heap().iter().filter(|k| k.fall.get().is_none()).cloned().collect();
        if !new.is_empty() {
            let new = Shared::new(new);
            for k in 0..new.len().min(6) {
                let new = new.clone();
                std::thread::spawn(move || new.iter().skip(k).step_by(6).for_each(|k| drop(k.fall())));
            }
        }
        // After a few seconds nothing falls any more. Later breaks can wake up old litter,
        // but nobody notices that it does so without a sound.
        let now = self.clock;
        if !self.breaks.iter().any(|b| now - b.when < 8.) {
            return;
        }
        // Before that nothing can have reached the floor.
        let since = |k: &Known| Some(now - k.of.when - k.of.blow.late).filter(|t| (0.08..8.).contains(t));
        let known: Vec<(f32, Known)> = self.heap().iter().filter_map(|k| Some((since(k)?, k.clone()))).collect();
        let falls: Vec<(f32, Shared<Fall>)> = known.iter().map(|(t, k)| (*t, k.sure(now))).collect();
        let mut new: Vec<(Knock, &Pane)> = Vec::new();
        for (t, fall) in &falls {
            let from = fall.knocks.partition_point(|k| k.t <= t - dt);
            new.extend(fall.knocks[from..].iter().take_while(|k| k.t <= *t).map(|k| (*k, &fall.pane)));
        }
        // What falls next to the player comes first.
        let ear = self.b.p;
        new.sort_by(|a, b| (a.0.p - ear).len().total_cmp(&(b.0.p - ear).len()));
        self.heap.heard.retain(|h| (0.0..0.3).contains(&(now - h.0)));
        for (k, pane) in new {
            let (long, most) = k.what.limit();
            let same = |s: &Sound| std::mem::discriminant(s) == std::mem::discriminant(&k.what);
            if self.heap.heard.iter().filter(|(t, s)| now - t < long && same(s)).count() >= most {
                continue;
            }
            self.heap.heard.push((now, k.what));
            let p = self.through(pane, k.p);
            self.sounds.push(match k.what {
                Sound::Hail(much) => Cue::Hail(p, much),
                Sound::Blade(much) => Cue::Shard(p, much),
                Sound::Mesh(much) => Cue::Mesh(p, much),
            });
        }
    }
    /// Where a piece is heard that lands at `p`. Sound bends around a low wall: what comes
    /// down behind the sill of the window is heard through the hole above it.
    fn through(&self, pane: &Pane, p: V) -> V {
        let ear = self.eye();
        let (floor, x) = (p + Y * 0.2, (p - pane.p).dot(pane.u));
        let hole = pane.place((x.clamp(-0.8 * pane.w, 0.8 * pane.w), -0.4 * pane.h));
        if !visible(&self.w, ear, floor) && visible(&self.w, ear, hole) { hole } else { floor }
    }
    /// Is a pane a window between a room and the open air? Then the way out of the room.
    pub fn outward(&self, pane: &Block) -> Option<V> {
        let s = glazing::sheet(pane);
        let open = |q: V| self.zone_at(q).map_or(1., |z| z.open);
        let more = open(s.p + s.n * 0.6) - open(s.p - s.n * 0.6);
        (more.abs() > 0.4).then(|| s.n * more.signum())
    }
    /// Rain and wind come in where a window is broken: 0..1 for an ear at `p`.
    pub fn draught(&self, p: V) -> f32 {
        let hole = |b: &Break| {
            let d = (p - b.pane.p).abs() - b.pane.h;
            let gap = V(d.0.max(0.), d.1.max(0.), d.2.max(0.)).len();
            if gap > DRAUGHT || self.clock < b.when + b.blow.late || self.outward(&b.pane).is_none() {
                return 0.;
            }
            let much = (0.45 + 0.08 * Pane::new(b).area()).min(0.85);
            // Around a corner it is less.
            let way = if visible(&self.w, p, b.pane.p) { 1. } else { 0.4 };
            much * way * (1. - gap / DRAUGHT).powf(0.7)
        };
        self.breaks.iter().map(hole).fold(0., f32::max)
    }
    /// How much broken glass lies on the floor under a point: 0 for none, 1 for a floor that
    /// crunches with every step.
    pub fn littered(&self, p: V) -> f32 {
        if self.breaks.is_empty() {
            return 0.;
        }
        let near = |b: &Break| {
            let d = (b.pane.p - p).abs() - b.pane.h;
            d.0 < AROUND && d.2 < AROUND && b.pane.p.1 > p.1 - 1. && self.clock > b.when + b.blow.late + 0.1
        };
        if !self.breaks.iter().any(near) {
            return 0.;
        }
        let (x, z) = Litter::square(p);
        let known = self.heap().clone();
        let mut much = 0.;
        for k in known.iter().filter(|k| near(&k.of)) {
            let (fall, t) = (k.sure(self.clock), self.clock - k.of.when - k.of.blow.late);
            // A boot is larger than a square. What is still in the air crunches under nobody.
            for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                much += fall.litter.arrived(x + dx, z + dz, p.1, t) * 0.2;
            }
        }
        ((much - 0.012) / 0.16).clamp(0., 1.)
    }
    /// The player puts a foot down, and the step would be heard `radius` metres away. On
    /// broken glass it is heard farther. Whoever creeps pushes most of it aside first.
    pub fn crunch(&mut self, radius: f32, sprint: bool) -> f32 {
        let glass = self.littered(self.b.p);
        if glass == 0. {
            return radius;
        }
        let hard = if sprint { 1. } else if self.crouch { 0.3 } else { 0.7 };
        self.sounds.push(Cue::Crunch(None, glass * hard));
        radius * (1. + CRUNCH * glass * hard)
    }
    /// The same for somebody else. Guards do not wonder about each other's steps.
    pub fn crunch_at(&mut self, p: V) {
        let glass = self.littered(p);
        if glass > 0. {
            self.sounds.push(Cue::Crunch(Some(p), glass));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};
    use std::time::Instant;

    /// Panes to break: two of the tower, two shop windows, a window of the works, a skylight
    /// and a piece of the glass floor.
    fn panes(g: &Game) -> Vec<usize> {
        [V(13., 2.4, -34.), V(-9., 2.2, -53.25), V(10.2, 1.6, 2.88), V(7.12, 1.65, -6.85), V(-20.45, 5.6, 3.2), V(-14.65, 7.89, 5.95), V(1., 24.94, -52.)]
            .into_iter()
            .map(|p| {
                let near = |i: &usize| (g.w[*i].p - p).len();
                (0..g.w.len()).filter(|&i| g.w[i].kind == Kind::Glass).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap()
            })
            .collect()
    }
    /// About as hard as the blade.
    fn hit(g: &mut Game, i: usize) -> Shared<Fall> {
        let b = g.w[i];
        let s = glazing::sheet(&b);
        g.shatter(i, Blow::new(b.p + s.u * (s.w * 0.3) - s.v * (s.h * 0.2), s.n * -4.5, 0.3));
        g.falls().last().unwrap().1.clone()
    }

    /// Everything about a fall that can be seen or heard, to compare two of them.
    fn trace(f: &Fall) -> String {
        format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?}", f.corners, f.legs, f.plates, f.crumbs, f.flaps, f.litter.patches, f.knocks)
    }
    /// A plain with one shop window in the middle and a sentry who looks away from it.
    fn shop() -> Game {
        let mut g = arena();
        g.w.push(Block { p: V(0., 1.25, 0.), h: V(1.1, 1.2, 0.03), kind: Kind::Glass });
        g.b.p = V(-20., 0., 0.);
        g.guards[1].face = X;
        g.guards[1].b = body(V(0., 0., 30.));
        g.guards[1].home = g.guards[1].b.p;
        g
    }
    /// Somebody breaks it, and all is quiet again.
    fn broken() -> Game {
        let mut g = shop();
        g.shatter(1, Blow::new(V(0.2, 1.2, 0.), Z * 3., 0.3));
        g.noise.clear();
        run(&mut g, 4.);
        g.sounds.clear();
        g
    }

    #[test]
    fn every_kind_of_glass_breaks_in_its_own_way() {
        let mut g = Game::new();
        for i in panes(&g) {
            let f = hit(&mut g, i);
            let long = |p: &Plate| f.shape(p).iter().map(|q| q.0.hypot(q.1)).fold(0., f32::max);
            let first: Vec<&Plate> = f.plates.iter().filter(|p| p.born <= 0.).collect();
            let size = first.iter().map(|p| long(p)).sum::<f32>() / first.len().max(1) as f32;
            match f.pane.make {
                Make::Toughened => {
                    assert!(f.crumbs.len() > 700 && f.flaps.is_empty(), "{} crumbs", f.crumbs.len());
                    // It hangs for a moment. Then it goes at the point of impact first.
                    let free: Vec<(f32, f32)> = first.iter().map(|p| (f.pane.far(p.mid), p.free)).collect();
                    assert!(free.iter().all(|p| p.1 > 0.03 && p.1 < 0.6), "{free:?}");
                    let mean = |near: bool| {
                        let some: Vec<f32> = free.iter().filter(|p| (p.0 < 0.5) == near).map(|p| p.1).collect();
                        some.iter().sum::<f32>() / some.len() as f32
                    };
                    assert!(mean(true) + 0.04 < mean(false), "{} {}", mean(true), mean(false));
                    assert!(size < 0.3, "clumps of {size} m");
                }
                Make::Plain => {
                    assert!(f.flaps.is_empty() && first.len() < 130 && size > 0.15, "{} pieces of {size} m", first.len());
                    // Long blades, many of which burst on the floor and are heard one by one.
                    assert!(first.iter().any(|p| long(p) > 0.4));
                    assert!(first.iter().filter(|p| p.gone < 90.).count() > 5);
                    let mut heard: Vec<f32> = f.knocks.iter().filter(|k| matches!(k.what, Sound::Blade(_))).map(|k| k.t).collect();
                    heard.dedup_by(|a, b| (*a - *b).abs() < 0.005);
                    assert!(heard.len() > 8, "only {} are heard", heard.len());
                }
                Make::Wired => {
                    // Most of it hangs in the frame, and one piece is so heavy that it swings.
                    assert!(f.crumbs.len() < 300 && f.flaps.len() > 4, "{} crumbs, {} flaps", f.crumbs.len(), f.flaps.len());
                    assert!(f.flaps.iter().any(|p| p.heavy));
                    assert!(f.knocks.iter().any(|k| matches!(k.what, Sound::Mesh(_))));
                }
            }
        }
    }
    #[test]
    fn the_same_blow_always_makes_the_same_pieces() {
        let (mut one, mut two) = (Game::new(), Game::new());
        for i in panes(&one) {
            let first = trace(&hit(&mut one, i));
            assert!(first == trace(&hit(&mut two, i)), "{:?}", two.breaks.last().unwrap().pane);
            // A little to the side it is another window.
            let mut other = Game::new();
            let b = other.w[i];
            let s = glazing::sheet(&b);
            other.shatter(i, Blow::new(b.p - s.u * (s.w * 0.3), s.n * -6., 0.3));
            assert!(first != trace(&other.falls()[0].1));
        }
    }
    #[test]
    fn the_opening_is_free_in_the_same_moment() {
        let mut g = shop();
        g.b.p = V(0.2, 0., 1.);
        let mut keys = [0u8; 512];
        // Forward, but the window is in the way.
        keys[26] = 1;
        for _ in 0..120 {
            g.tick(1. / 120., &keys);
        }
        assert!(g.b.p.2 > 0.1, "walked through a window that is whole: {:?}", g.b.p);
        g.sounds.clear();
        g.shatter(1, Blow { late: cuts::CROSS, ..Blow::new(V(0.2, 1.2, 0.), Z * -4., 0.3) });
        assert_eq!(g.noise.last().map(|n| n.1), Some(15.), "nobody hears it");
        assert!(g.sounds.iter().any(|s| matches!(s, Cue::Glass(..))));
        for _ in 0..12 {
            g.tick(1. / 120., &keys);
        }
        assert!(g.b.p.2 < 0.1, "the picture may take its time, but not the way through: {:?}", g.b.p);
    }
    /// Every single pane of the level, now to one side and now to the other.
    #[test]
    fn every_piece_ends_on_something_solid_near_its_window() {
        let all = Game::new();
        let (mut many, mut inside) = (0, 0);
        for (n, i) in (0..all.w.len()).filter(|&i| all.w[i].kind == Kind::Glass).enumerate() {
            let mut g = all.clone();
            let b = g.w[i];
            let s = glazing::sheet(&b);
            let way = s.n * if n % 2 == 0 { 4.5 } else { -4.5 };
            g.shatter(i, Blow::new(b.p + s.u * (s.w * 0.3) - s.v * (s.h * 0.2), way, 0.3));
            let f = g.falls().last().unwrap().1.clone();
            let name = format!("{:?} at {:?}", f.pane.make, b.p);
            let solids = g.ground(g.breaks.last().unwrap());
            let down = f.crumbs.iter().filter(|c| c.rest < 90.).map(|c| c.legs).chain(f.plates.iter().filter(|p| p.gone > 90. && p.legs.1 - p.legs.0 > 1).map(|p| p.legs));
            let mut lie = 0;
            for legs in down {
                let end = f.end(legs);
                if !end.rests() || end.arrival() > 90. {
                    continue;
                }
                let p = end.place(end.arrival());
                let over = |s: &Solid, edge: f32| p.0 > s.low.0 - edge && p.0 < s.high.0 + edge && p.2 > s.low.2 - edge && p.2 < s.high.2 + edge;
                // What slides to the edge of a table may look out over it a little.
                let floor = solids.iter().filter(|s| over(s, 0.03)).map(|s| s.high.1).filter(|y| *y < p.1 + 0.004).fold(-99., f32::max);
                // A long blade leans on what lies there already, so its middle is a little higher.
                assert!(p.1 - floor < 0.14, "{name}: something hangs {} m above the floor at {p:?}", p.1 - floor);
                let far = (p - f.pane.p).flat().len();
                // Whatever leaves the tower at the top is on its way for two seconds.
                assert!(far < 11. + 0.7 * (f.pane.p.1 - p.1), "{name}: something flew {far} m");
                inside += solids.iter().filter(|s| over(s, -0.005)).any(|s| p.1 > s.low.1 + 0.02 && p.1 < s.high.1 - 0.02) as usize;
                lie += 1;
            }
            many += lie;
            // Some windows look out over the gap between the towers, where there is no floor.
            let floor = |side: f32| below(&g.w, s.p + way.unit() * (1.2 * side), 60.) < 59.;
            let away = |c: &Crumb| { let l = f.end(c.legs); (l.place(l.t + 0.3) - s.p).dot(way) > 0. };
            let lost = f.crumbs.iter().filter(|c| c.rest > 90. && (away(c) || floor(-1.))).count();
            assert!(!floor(1.) || lie > 60 && lost * 40 < f.crumbs.len(), "{name}: {lie} lie on the floor, {lost} are lost");
        }
        // A wall that ends in the middle of a window hides a few.
        assert!(inside * 2000 < many, "{inside} of {many} are stuck in a wall");
    }
    /// Every piece of a fall while it is there: its place at a moment, and how large it is.
    fn pieces(f: &Fall, t: f32) -> Vec<(V, f32)> {
        let crumbs = f.crumbs.iter().filter(|c| c.born <= t).map(|c| (f.leg(c.legs, t).place(t), c.size * 0.5));
        let plates = f.plates.iter().filter(|p| p.born <= t && t < p.gone).map(|p| (f.leg(p.legs, t).place(t), cracks::reach(f.shape(p), (0., 0.))));
        crumbs.chain(plates).collect()
    }
    /// The chest behind the shop window, the planters in the lobby, desks and machines: what
    /// one can see, glass can hit.
    #[test]
    fn no_piece_flies_through_a_wall_or_a_chest() {
        let all = Game::new();
        let (mut many, mut inside) = (0, 0);
        for (n, i) in (0..all.w.len()).filter(|&i| all.w[i].kind == Kind::Glass).enumerate() {
            let mut g = all.clone();
            let b = g.w[i];
            let s = glazing::sheet(&b);
            let way = s.n * if n % 2 == 0 { 6. } else { -6. };
            g.shatter(i, Blow::new(b.p - s.u * (s.w * 0.2) - s.v * (s.h * 0.3), way, 0.3));
            let f = g.falls().last().unwrap().1.clone();
            let solids = g.ground(g.breaks.last().unwrap());
            let around = Ground::new(&solids, b.p);
            // The frame itself holds the pane, so its pieces begin inside of it.
            let frame = Block { h: b.h + V(0.03, 0.03, 0.03), ..b };
            let mut k = 1;
            while k as f32 * 0.05 < f.calm.min(2.5) {
                for (p, _) in pieces(&f, k as f32 * 0.05) {
                    if frame.overlaps(Block { p, h: O, kind: Kind::Body }) {
                        continue;
                    }
                    many += 1;
                    inside += around.at(p).any(|s| p.0 > s.low.0 + 0.02 && p.0 < s.high.0 - 0.02 && p.1 > s.low.1 + 0.02 && p.1 < s.high.1 - 0.02 && p.2 > s.low.2 + 0.02 && p.2 < s.high.2 - 0.02) as usize;
                }
                k += 1;
            }
        }
        assert!(many > 1_000_000 && inside * 1000 < many, "{inside} of {many} are inside of something");
    }
    #[test]
    fn litter_ends_where_the_floor_ends_and_leaves_no_square_out() {
        let all = Game::new();
        for i in (0..all.w.len()).filter(|&i| all.w[i].kind == Kind::Glass) {
            let mut g = all.clone();
            let f = hit(&mut g, i);
            let name = format!("{:?} at {:?}", f.pane.make, f.pane.p);
            let solids = g.ground(g.breaks.last().unwrap());
            let at = |t: &Tile, i: f32, j: f32| {
                let [a, b, c, d] = t.part;
                V((t.x as f32 + a + (c - a) * i) * CELL, t.y, (t.z as f32 + b + (d - b) * j) * CELL)
            };
            let on = |p: V| solids.iter().any(|s| (s.high.1 - p.1).abs() < LEVEL && p.0 > s.low.0 - 2e-3 && p.0 < s.high.0 + 2e-3 && p.2 > s.low.2 - 2e-3 && p.2 < s.high.2 + 2e-3);
            for t in &f.tiles {
                for (i, j) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.), (0.5, 0.5)] {
                    assert!(on(at(t, i, j)), "{name}: litter lies on air at {:?}", at(t, i, j));
                }
            }
            // Where glass lies there is a picture of it.
            let whole = |x: i32, z: i32, y: f32| f.tiles.iter().filter(|t| (t.x, t.z) == (x, z) && (t.y - y).abs() < LEVEL).map(|t| (t.part[2] - t.part[0]) * (t.part[3] - t.part[1])).sum::<f32>();
            for c in f.litter.patches.iter().filter(|c| c.much > 0.03) {
                let floor: f32 = cut(c.x, c.z, c.y, solids.iter()).iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
                assert!((whole(c.x, c.z, c.y) - floor).abs() < 0.02, "{name}: {} of {floor} of the square at {:?}", whole(c.x, c.z, c.y), (c.x, c.z));
            }
            // It thins out towards every side, without a step: at a corner where squares meet,
            // all of them say the same.
            let mut corners: HashMap<(i32, i32), Vec<(f32, f32)>> = HashMap::new();
            for t in &f.tiles {
                for (k, (i, j)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
                    let all = corners.entry((t.x + i, t.z + j)).or_default();
                    if let Some(o) = all.iter().find(|o| (o.0 - t.y).abs() < 0.002) {
                        assert!((o.1 - t.much[k]).abs() < 0.02, "{name}: {o:?} and {:?} meet at one corner of {t:?}", (t.y, t.much[k]));
                    }
                    all.push((t.y, t.much[k]));
                }
            }
        }
    }
    /// Somebody `wide` runs through the middle of a pane at `speed` metres per second.
    fn runner(b: &Break, speed: f32) -> Pass {
        let s = glazing::sheet(&b.pane);
        let foot = V(b.pane.p.0, b.pane.p.1 - b.pane.h.1, b.pane.p.2) + s.n * 1.6;
        Pass { who: 0, from: 0.05, till: 0.05 + 3. / speed, ends: [foot + Y * 0.32, foot + Y * 1.54], ways: [s.n * -speed; 2], wide: 0.4, pull: 0. }
    }
    #[test]
    fn whoever_goes_through_touches_the_glass_in_his_way_and_no_other() {
        for (p, speed) in [(V(13., 2.4, -34.), 5.), (V(13., 2.4, -34.), 40.), (V(10.2, 1.6, 2.88), 5.), (V(-20.45, 5.6, 3.2), 5.)] {
            let mut g = Game::new();
            let i = (0..g.w.len()).filter(|&i| g.w[i].kind == Kind::Glass).min_by(|&a, &b| (g.w[a].p - p).len().total_cmp(&(g.w[b].p - p).len())).unwrap();
            let before = hit(&mut g, i);
            let pass = runner(&g.breaks[0], speed);
            let name = format!("{:?} at {speed} m/s", before.pane.make);
            let ghost = |f: &Fall| {
                // How many pieces are inside of him, over all moments.
                (0..60).map(|k| 0.05 + k as f32 * 0.02).filter(|t| *t < pass.till).map(|t| {
                    pieces(f, t).iter().filter(|(p, _)| Pass { wide: 0.22, ..pass }.inside(*p, t)).count()
                }).sum::<usize>()
            };
            let was = ghost(&before);
            g.breaks[0].passes.push(pass);
            g.heap = Heap::default();
            let after = g.falls()[0].1.clone();
            let is = ghost(&after);
            assert!(was > 15 && is * 12 < was, "{name}: {was} pieces went through him, and now {is}");
            // What he does not come near falls as if he was not there.
            let ways = |f: &Fall| -> Vec<(V, String)> {
                let way = |legs: (u32, u32), what: String| (f.legs[legs.0 as usize].p, format!("{what} {:?}", &f.legs[legs.0 as usize..legs.1 as usize]));
                let plates = f.plates.iter().filter(|p| p.born <= 0.).map(|p| way(p.legs, format!("{:?}", p.mid)));
                plates.chain(f.crumbs.iter().map(|c| way(c.legs, format!("{}", c.size)))).collect()
            };
            let same: std::collections::HashSet<String> = ways(&after).into_iter().map(|w| w.1).collect();
            // Blades are long.
            let gap = if before.pane.make == Make::Plain { 0.75 } else { 0.35 };
            let far: Vec<(V, String)> = ways(&before).into_iter().filter(|w| pass.closest(w.0) > gap).collect();
            let kept = far.iter().filter(|w| same.contains(&w.1)).count();
            assert!(far.len() > 12 && kept * 10 > far.len() * 8, "{name}: {kept} of {} pieces beside him fall as before", far.len());
            // And up to the moment when he is there nothing has changed at all.
            let first = pieces(&before, 0.05);
            assert_eq!(first.len(), pieces(&after, 0.05).len());
        }
    }
    #[test]
    fn saving_and_loading_brings_the_litter_back() {
        let mut g = Game::new();
        g.menu = false;
        let mut all = panes(&g);
        // Next to a pane that is gone already, so that both hold each other's crumbs.
        let next = (0..g.w.len()).filter(|&i| i != all[0] && g.w[i].kind == Kind::Glass).min_by(|&a, &b| {
            let near = |i: usize| (g.w[i].p - g.w[all[0]].p).len();
            near(a).total_cmp(&near(b))
        });
        all.push(next.unwrap());
        // Somebody runs through the first one while it comes down.
        g.b = body(V(13., 0.3, -35.2));
        g.yaw = PI;
        // Forward, and up over the sill.
        let mut keys = [0u8; 512];
        (keys[26], keys[44]) = (1, 1);
        for (n, i) in all.into_iter().enumerate() {
            hit(&mut g, i);
            for _ in 0..if n == 0 { 90 } else { 48 } {
                g.tick(1. / 120., if n == 0 { &keys } else { &[0; 512] });
            }
        }
        assert!(!g.breaks[0].passes.is_empty() && g.b.p.2 > -33.5, "nobody went through: {:?}", g.b.p);
        g.sounds.clear();
        let empty = store::encode(&Game::new()).len();
        let bytes = store::encode(&g);
        // By now everybody has feet that stand somewhere, some 200 bytes each.
        assert!(bytes.len() < empty + 75_000, "{} bytes more", bytes.len() - empty);
        let copy: Game = store::decode(&bytes).expect("save must load");
        let (was, is) = (g.falls(), copy.falls());
        assert_eq!(was.len(), is.len());
        for ((b, was), (_, is)) in was.iter().zip(&is) {
            assert!(trace(was) == trace(is), "another picture after loading: {:?}", b.pane);
            let p = was.foot;
            assert_eq!(g.littered(p), copy.littered(p));
        }
    }
    #[test]
    fn a_step_on_broken_glass_is_heard_a_little_farther() {
        // How a sentry who stands `far` away from the litter takes three steps on it.
        let walk = |mut g: Game, far: f32, crouch: bool| {
            let foot = g.falls().first().map_or(V(0., 0., 0.8), |f| f.1.foot);
            g.b.p = V(foot.0 - 1., 0., foot.2);
            g.yaw = PI / 2.;
            g.sneak = crouch;
            g.guards[1].b = body(V(foot.0, 0., foot.2 + far));
            g.guards[1].home = g.guards[1].b.p;
            g.guards[1].face = Z;
            let mut keys = [0u8; 512];
            keys[26] = 1;
            for _ in 0..if crouch { 200 } else { 110 } {
                g.tick(1. / 120., &keys);
            }
            let crunches = g.sounds.iter().filter(|s| matches!(s, Cue::Crunch(..))).count();
            (g.guards[1].mind == Mind::Suspicious, crunches)
        };
        assert_eq!(walk(shop_without_glass(), 5.2, false), (false, 0));
        let (heard, crunches) = walk(broken(), 5.2, false);
        assert!(heard && crunches > 0, "{heard} {crunches}");
        assert!(!walk(broken(), 8., false).0, "not through the whole street");
        assert!(!walk(broken(), 5.2, true).0, "whoever creeps is careful");
    }
    fn shop_without_glass() -> Game {
        let mut g = shop();
        g.w.truncate(1);
        run(&mut g, 4.);
        g.sounds.clear();
        g
    }
    #[test]
    fn a_broken_window_lets_the_rain_be_heard() {
        let mut g = Game::new();
        g.menu = false;
        // In the lobby, two metres behind the glass, and far from it.
        let i = panes(&g)[0];
        let near = V(13., 0.3, -36.);
        let far = V(0., 0.3, -52.);
        let indoors = |g: &mut Game, p: V| {
            g.b.p = p;
            g.ambience(false).indoors
        };
        let before = [near, far].map(|p| indoors(&mut g, p));
        assert!(before[0] > 0.6, "{before:?}");
        hit(&mut g, i);
        run(&mut g, 0.2);
        let after = [near, far].map(|p| indoors(&mut g, p));
        assert!(after[0] < before[0] - 0.2 && after[1] == before[1], "{before:?} {after:?}");
        // A pane between two rooms changes nothing.
        assert!(g.outward(&Block { p: V(-9., 2.2, -53.25), h: V(0.04, 1.9, 1.2), kind: Kind::Glass }).is_none());
    }
    #[test]
    fn what_lies_on_a_glass_floor_falls_on_when_that_breaks() {
        let mut g = arena();
        // A window above a floor of glass, five metres up.
        g.w.push(Block { p: V(0., 5., 0.), h: V(3., 0.05, 3.), kind: Kind::Glass });
        g.w.push(Block { p: V(0., 6.25, 0.), h: V(1., 1.2, 0.03), kind: Kind::Glass });
        g.shatter(2, Blow::new(V(0., 6., 0.), Z * 2., 0.3));
        run(&mut g, 4.);
        let above = |g: &Game| {
            let f = g.falls()[0].1.clone();
            let t = g.clock - g.breaks[0].when;
            f.crumbs.iter().filter(|c| c.born < t && f.leg(c.legs, t).place(t).1 > 4.).count()
        };
        assert!(above(&g) > 100, "{}", above(&g));
        g.shatter(1, Blow::new(V(0., 5., 0.), Y * -3., 0.3));
        run(&mut g, 4.);
        assert!(above(&g) < 5, "{} still hang in the air", above(&g));
    }
    #[test]
    fn whoever_falls_through_a_glass_floor_falls_with_the_glass() {
        let mut g = Game::new();
        g.menu = false;
        (g.b.p, g.cheats.god) = (V(1., 25.1, -53.), true);
        run(&mut g, 0.3);
        g.shatter_near(g.b.p, 0.5, 5.);
        assert_eq!(g.breaks.len(), 1);
        let f = |g: &Game| g.falls()[0].1.clone();
        // Where he will land.
        let mut later = g.clone();
        run(&mut later, 2.);
        let foot = later.b.p;
        let (mut crunch, mut land) = (None, None);
        for k in 0..240 {
            g.tick(1. / 120., &[0; 512]);
            let t = k as f32 / 120.;
            if crunch.is_none() && g.littered(foot) > 0. {
                crunch = Some(t);
            }
            if land.is_none() && g.b.ground {
                land = Some(t);
            }
            if land.is_none() && t > 0.2 {
                // He is in the middle of it all the way down, and not alone in front of it.
                let mid = g.b.p + Y * 0.9;
                let around = pieces(&f(&g), t).iter().filter(|(p, _)| (*p - mid).flat().len() < 1.6 && (p.1 - mid.1).abs() < 1.3).count();
                assert!(around > 60, "only {around} pieces around him after {t:.2} s");
            }
        }
        let (land, crunch) = (land.expect("he never lands"), crunch.expect("it never crunches"));
        assert!((0.5..1.2).contains(&land), "{land}");
        assert!(crunch > land - 0.15, "the bare floor crunches after {crunch} s, and he lands after {land} s");
        assert!(crunch < land + 0.5, "he lies there for a while before the glass comes");
    }
    #[test]
    fn a_whole_row_of_windows_does_not_drown_everything_else() {
        let mut g = arena();
        for i in 0..20 {
            g.w.push(Block { p: V(i as f32 * 2.2 - 21., 1.25, 0.), h: V(1.1, 1.2, 0.03), kind: Kind::Glass });
        }
        g.shatter_near(V(0., 1.2, 3.), 60., 12.);
        assert_eq!(g.breaks.len(), 20);
        let crashes = g.sounds.iter().filter(|s| matches!(s, Cue::Glass(..))).count();
        assert_eq!(crashes, CRASHES);
        // The nearest ones are the ones that are heard.
        assert!(g.sounds.iter().all(|s| !matches!(s, Cue::Glass(p, ..) if p.0.abs() > 5.)));
        g.sounds.clear();
        run(&mut g, 4.);
        let blades = g.sounds.iter().filter(|s| matches!(s, Cue::Shard(..))).count();
        assert!((10..=130).contains(&blades), "{blades} blades in four seconds");
    }

    #[test]
    #[ignore = "prints numbers"]
    fn numbers() {
        let mut g = Game::new();
        for i in panes(&g) {
            let b = g.w[i];
            let start = Instant::now();
            let f = hit(&mut g, i);
            let took = start.elapsed().as_secs_f32() * 1000.;
            // The machine may be busy with something else, so the best of a few.
            let least = |what: &mut dyn FnMut()| (0..12).map(|_| { let start = Instant::now(); what(); start.elapsed().as_secs_f32() * 1000. }).fold(f32::MAX, f32::min);
            let k = g.heap().last().unwrap().clone();
            let around = Ground::new(&k.ground, b.p);
            println!("{} solids: collected in {:.2} ms, sorted in {:.2} ms, the way of all pieces once {:.2} ms, all of it {:.2} ms", k.ground.len(), least(&mut || drop(g.ground(&k.of))), least(&mut || drop(Ground::new(&k.ground, b.p))), least(&mut || drop(work(&k.of, k.held, &around, &[], None))), least(&mut || drop(fall(&k.of, k.held, &k.ground, None))));
            let lost = f.crumbs.iter().filter(|c| c.rest > 90.).count();
            let landed = |t: f32| f.crumbs.iter().filter(|c| c.rest < t).count();
            let far = f.crumbs.iter().filter(|c| c.rest < 90.).map(|c| (f.end(c.legs).p - b.p).flat().len()).fold(0., f32::max);
            let sum: f32 = f.litter.patches.iter().map(|p| p.much * CELL * CELL).sum();
            let most = f.litter.patches.iter().map(|p| p.much).fold(0., f32::max);
            println!("{:?}", f.knocks.iter().filter(|k| !matches!(k.what, Sound::Blade(_))).map(|k| (k.t, k.what)).collect::<Vec<_>>());
            println!("{:?} {:?} {:.1} m2: {} crumbs ({lost} lost, rest by 0.5/1/1.5/2/3 s: {} {} {} {} {}), {} plates, {} legs, {} flaps, calm {:.1}, far {far:.1}, litter {sum:.2} m2 in {} (most {most:.2}), {} knocks, {took:.1} ms",
                f.pane.make, b.p, f.pane.area(), f.crumbs.len(), landed(0.5), landed(1.), landed(1.5), landed(2.), landed(3.), f.plates.len(), f.legs.len(), f.flaps.len(), f.calm, f.litter.patches.len(), f.knocks.len());
        }
    }
}

//! Vectors, axis-aligned solids and ray queries shared by every system.
//!
//! World axes: +X is east, +Y is up, +Z is south (the player spawns in the south
//! looking north, towards -Z). One unit is one metre.
//!
//! Every solid in the game is a `Block`: a box that never rotates. That keeps
//! collision, line of sight and bullets down to a handful of comparisons each.
use std::ops::*;

/// A 3D vector: `.0` is x, `.1` is y (height), `.2` is z.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        V(self.0 * b, self.1 * b, self.2 * b)
    }
}
// Unit axes and the origin. `Y * 2.` reads as "two metres up".
pub const Y: V = V(0., 1., 0.);
pub const X: V = V(1., 0., 0.);
pub const Z: V = V(0., 0., 1.);
pub const O: V = V(0., 0., 0.);
impl V {
    /// How far `self` points along `b`. Also picks one component: `v.dot(X)` is v.0.
    pub fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    /// Length in metres.
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// Same direction, length 1. The floor avoids dividing by zero.
    pub fn unit(self) -> Self {
        self * (1. / self.len().max(0.0001))
    }
    /// Drop the vertical part, for walking directions and ground distances.
    pub fn flat(self) -> Self {
        V(self.0, 0., self.2)
    }
    pub fn abs(self) -> Self {
        V(self.0.abs(), self.1.abs(), self.2.abs())
    }
    /// Blend towards `b`. 0 keeps `self`, 1 gives `b`.
    pub fn mix(self, b: Self, t: f32) -> Self {
        self + (b - self) * t
    }
}

data! {
    /// What a solid is made of. Drives sight, sound, damage and rendering.
    #[derive(Default, Hash, PartialOrd, Ord)]
    enum Kind {
        #[default] Body,
        // The original approach keeps its dedicated renderer.
        Ground, Stack, Prop,
        Concrete, Steel, Panel, Marble, Carpet, Wood, Tile, Brick, Grid,
        Glass, Rail, Vent, Door, Vault, Lift,
        Rack, Desk, Seat, Planter, Machine, Stall, Bed, Core, Pipe,
        // Overhead: sheet metal ducts, girders and cable trays. All of them
        // carry a person, and none of them is part of anybody's patrol.
        Duct, Beam, Tray,
        // Neighbouring towers and the bridges to them (outskirts.rs).
        City,
        // Large furniture that backrooms.rs places and outfit.rs draws.
        Fitting,
    }
}
impl Kind {
    /// Light and sight pass through, while bodies and projectiles stop.
    pub fn clear(self) -> bool {
        matches!(self, Kind::Glass | Kind::Rail)
    }
    /// Patrols treat furniture tops and moving parts as obstacles, not floor.
    pub fn floor(self) -> bool {
        use Kind::*;
        !matches!(
            self,
            Body | Prop | Rail | Vent | Door | Vault | Lift | Rack | Desk | Seat | Planter
                | Machine | Stall | Bed | Core | Pipe | Duct | Beam | Tray | City | Fitting
        )
    }
}

data! {
    #[derive(Copy, Debug)]
    struct Block {
        /// Centre of the box.
        p: V,
        /// Half extents: distance from the centre to each face.
        h: V,
        kind: Kind,
    }
}
impl Block {
    /// Broken panes keep their slot so indices elsewhere remain valid.
    pub const GONE: Self = Self {
        p: V(0., -9999., 0.),
        h: O,
        kind: Kind::Body,
    };
    /// A plain concrete box from its centre and half extents.
    pub fn new(p: V, h: V) -> Self {
        Self {
            p,
            h,
            kind: Kind::Concrete,
        }
    }
    /// Height of the upper face, where feet would stand.
    pub fn top(self) -> f32 {
        self.p.1 + self.h.1
    }
    /// Is this point inside the box?
    pub fn holds(self, q: V) -> bool {
        let d = (q - self.p).abs();
        d.0 <= self.h.0 && d.1 <= self.h.1 && d.2 <= self.h.2
    }
    /// Do two boxes intersect? Boxes that merely touch do not count, so a body
    /// resting on a floor is not "inside" it.
    pub fn overlaps(self, b: Self) -> bool {
        let d = self.p - b.p;
        let s = self.h + b.h;
        d.0.abs() < s.0 - 0.0001 && d.1.abs() < s.1 - 0.0001 && d.2.abs() < s.2 - 0.0001
    }
    /// Which way the surface at `q` faces, for a ray that arrived along `d`.
    /// Always one of the six axis directions, pointing towards the viewer.
    pub fn face(self, q: V, d: V) -> V {
        let o = q - self.p;
        // How deep the point lies behind each face it could have come through.
        // The face it did come through is the one it lies on.
        [X, Y, Z]
            .map(|axis| {
                let side = -d.dot(axis).signum();
                let depth = (self.h.dot(axis) - side * o.dot(axis)).abs();
                (if d.dot(axis) == 0. { 99. } else { depth }, axis * side)
            })
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
            .1
    }
    /// Distance from `o` along direction `d` to this box, or 999 for a miss.
    ///
    /// Slab test: on each axis work out when the ray enters and leaves the box.
    /// It hits if the latest entry comes before the earliest exit.
    pub fn ray(self, o: V, d: V) -> f32 {
        let q = self.p - o;
        let mut near = 0f32;
        let mut far = 999f32;
        for (x, v, r) in [
            (q.0, d.0, self.h.0),
            (q.1, d.1, self.h.1),
            (q.2, d.2, self.h.2),
        ] {
            // Travelling parallel to this pair of faces: either always between
            // them or never.
            if v.abs() < 0.00001 {
                if x.abs() > r {
                    return 999.;
                }
                continue;
            }
            let (a, b) = ((x - r) / v, (x + r) / v);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        if near <= far {
            near
        } else {
            999.
        }
    }
}
/// Distance to the first solid, glass included.
pub fn wall(scene: &[Block], p: V, d: V) -> f32 {
    scene.iter().map(|b| b.ray(p, d)).fold(999., f32::min)
}
/// Nothing solid between two points, glass included.
pub fn clear(scene: &[Block], a: V, b: V) -> bool {
    let d = (b - a).unit();
    let reach = (b - a).len() - 0.01;
    !scene.iter().any(|s| s.ray(a, d) < reach)
}
/// Distance down to whatever is below a point, or 999 if that is further than
/// `reach`. Much cheaper than `wall`, because most boxes are somewhere else.
pub fn below(scene: &[Block], p: V, reach: f32) -> f32 {
    scene
        .iter()
        .filter(|b| (b.p.0 - p.0).abs() <= b.h.0 && (b.p.2 - p.2).abs() <= b.h.2)
        .map(|b| if (b.p.1 - p.1).abs() <= b.h.1 { 0. } else { p.1 - b.top() })
        .filter(|d| *d >= 0. && *d < reach)
        .fold(999., f32::min)
}
/// Line of sight. Glass and railings do not hide anyone.
pub fn visible(scene: &[Block], a: V, b: V) -> bool {
    let d = (b - a).unit();
    let reach = (b - a).len() - 0.01;
    !scene.iter().any(|s| !s.kind.clear() && s.ray(a, d) < reach)
}
/// Is there washing on a line between two points?
pub fn veiled(a: V, b: V) -> bool {
    let d = (b - a).unit();
    let reach = (b - a).len();
    crate::level().sheets.iter().any(|s| s.ray(a, d) < reach)
}
/// Pseudo-random number in 0..1 for a given seed (an integer hash). The same
/// seed always gives the same answer, which keeps the simulation repeatable.
pub fn chance(seed: u32) -> f32 {
    let mut z = seed.wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
    z = (z ^ (z >> 15)).wrapping_mul(0x85eb_ca6b);
    z = (z ^ (z >> 13)).wrapping_mul(0xc2b2_ae35);
    (z ^ (z >> 16)) as f32 / u32::MAX as f32
}

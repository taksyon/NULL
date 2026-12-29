//! The rooms behind the north corridor, and the panic room: large furniture that
//! gives each of them a purpose.
//!
//! level.rs builds the walls and clutter.rs strews small things about. In between
//! are pieces made for one kind of room: pallet racks, lockers, rolling archive
//! shelves, a wall of forgotten memories. All of them are places to hide. Nothing
//! that should be climbed is taller than `physics::mantle_goal` can reach, and the
//! rack in the store room leads up to the duct above it.
//!
//! This file says what stands where, and which parts of it are solid. outfit.rs
//! draws it. Both use the same measures: metres from the middle of the foot, `u` to
//! the right along the front, `h` up, and `v` out towards the front.
use super::*;
use crate::clutter::{self, Piece};
use level::{Circuit, Form, Lamp, Level, FLOOR};

/// What a piece is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// Shelves for pallets. `tall` ones have a second deck.
    Racking { tall: bool },
    /// Two rows of lockers, back to back.
    Lockers,
    /// Motor, pump, and pipes to the ceiling.
    Pump,
    Copier,
    /// Archive shelves on rails, moved with a wheel at the end.
    Roller,
    /// Stored memories nobody came back for.
    Vault,
    /// A cloth on a frame with wheels.
    Drape,
    Gurney,
    /// Seedlings under violet light.
    Grow,
    /// Timber bench with pots and soil.
    Potting,
    /// Steel table with a vice.
    Worktop,
    Vending,
    Kitchen,
    /// Desk with a wall of screens above it.
    Console,
    /// Rifles behind bars.
    Guncase,
    Bunk,
    /// Gas cylinders on a chain.
    Cylinders,
    /// Tank of liquid nitrogen.
    Dewar,
}
use What::*;

/// Length, height and depth of the space it takes up.
pub fn size(what: What) -> V {
    match what {
        Racking { tall: true } => V(2.7, 2.95, 1.1),
        Racking { tall: false } => V(2.7, 1.9, 1.1),
        Lockers => V(3., 1.86, 0.92),
        Pump => V(2.4, 1.1, 0.95),
        Copier => V(1.25, 1.1, 0.7),
        Roller => V(2.8, 1.86, 0.8),
        Vault => V(3., 1.88, 0.66),
        Drape => V(2.2, 2.1, 0.12),
        Gurney => V(2., 0.78, 0.72),
        Grow => V(2.2, 1.88, 0.6),
        Potting => V(2., 0.9, 0.7),
        Worktop => V(1.9, 0.9, 0.75),
        Vending => V(0.95, 1.86, 0.8),
        Kitchen => V(2.4, 0.92, 0.62),
        Console => V(2.4, 0.78, 0.8),
        Guncase => V(1.2, 1.85, 0.34),
        Bunk => V(2., 1.6, 0.9),
        Cylinders => V(1.1, 1.5, 0.36),
        Dewar => V(1.1, 1.8, 1.1),
    }
}

/// Height of the walkable decks of a pallet rack.
pub const DECKS: [f32; 2] = [1.34, 2.62];

/// One piece in its place.
#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub what: What,
    /// Middle of the foot.
    pub at: V,
    /// Quarter turns: 0 looks south, 1 east, 2 north, 3 west.
    pub turn: u8,
}
impl Unit {
    /// Directions of `u` (right along the front) and `v` (out of the front).
    pub fn axes(&self) -> (V, V) {
        match self.turn {
            0 => (X, Z),
            1 => (Z * -1., X),
            2 => (X * -1., Z * -1.),
            _ => (Z, X * -1.),
        }
    }
    /// From measures of the piece to a place in the world.
    pub fn at(&self, u: f32, h: f32, v: f32) -> V {
        let (right, front) = self.axes();
        self.at + right * u + Y * h + front * v
    }
    /// Lowest and highest corner in the world of a box given in its own measures.
    pub fn span(&self, a: V, b: V) -> (V, V) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        (V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2)), V(p.0.max(q.0), p.1.max(q.1), p.2.max(q.2)))
    }
    /// A number that belongs to this place, for small differences.
    pub fn seed(&self) -> i32 {
        (self.at.0 * 37. + self.at.1 * 11. + self.at.2 * 73.) as i32
    }
    /// The parts one bumps into.
    fn solids(&self) -> Vec<(V, V)> {
        let s = size(self.what);
        let (u, v) = (s.0 * 0.5, s.2 * 0.5);
        match self.what {
            // Hollow: one can lie on the decks and crawl through below them.
            Racking { tall } => {
                let mut out = Vec::new();
                for x in [-1., 1.] {
                    for z in [-1., 1.] {
                        let c = V(x * (u - 0.05), 0., z * (v - 0.05));
                        out.push((c - V(0.05, 0., 0.05), c + V(0.05, s.1, 0.05)));
                    }
                }
                for deck in &DECKS[..1 + tall as usize] {
                    out.push((V(-u, deck - 0.11, -v), V(u, *deck, v)));
                }
                out
            }
            Grow | Vault => vec![(V(-u, 0., -v), V(u, s.1, v))],
            // The mattress of the upper bunk is also the ceiling of the lower one.
            Bunk => vec![(V(-u, 0., -v), V(u, 0.46, v)), (V(-u, 1.36, -v), V(u, 1.5, v))],
            // Pipes on their way to the ceiling.
            Pump => vec![
                (V(-u, 0., -v), V(u, 0.94, v)),
                (V(0.72, 0.94, -0.12), V(0.96, 3.6, 0.12)),
            ],
            // Cupboards above the counter.
            Kitchen => vec![(V(-u, 0., -v), V(u, s.1, v)), (V(-u, 1.5, -v), V(u, 2.15, 0.02))],
            Console => vec![(V(-u, 0., -v), V(u, s.1, v)), (V(-u, 0.95, -v), V(u, 2.05, -0.2))],
            Dewar => vec![(V(-0.48, 0., -0.48), V(0.48, 1.8, 0.48))],
            _ => vec![(V(-u, 0., -v), V(u, s.1, v))],
        }
    }
}

const fn unit(what: What, x: f32, storey: usize, z: f32, turn: u8) -> Unit {
    Unit { what, at: V(x, FLOOR[storey], z), turn }
}

/// The same outside of the storeys of the tower.
const fn outside(what: What, x: f32, y: f32, z: f32, turn: u8) -> Unit {
    Unit { what, at: V(x, y, z), turn }
}

/// Everything there is.
pub const UNITS: &[Unit] = &[
    // L0. Pumps behind the breaker, the lockers of the guards, the stores.
    unit(Pump, -8.2, 0, -67.2, 0),
    unit(Pump, -8.6, 0, -64.9, 2),
    unit(Lockers, 1., 0, -64.5, 0),
    unit(Lockers, 1., 0, -68.0, 0),
    unit(Vending, -3.45, 0, -68.02, 1),
    unit(Racking { tall: true }, 8.35, 0, -65.0, 1),
    unit(Racking { tall: false }, 11.25, 0, -67.3, 3),
    // L1. Print shop, the paper archive, the workshop.
    unit(Copier, -9.2, 1, -66.3, 0),
    unit(Copier, -7.7, 1, -66.3, 0),
    unit(Worktop, -10.4, 1, -64.3, 1),
    unit(Roller, -2.2, 1, -66.1, 1),
    unit(Roller, -1.36, 1, -66.1, 1),
    unit(Roller, 0.45, 1, -66.1, 1),
    unit(Roller, 1.29, 1, -66.1, 1),
    unit(Roller, 2.13, 1, -66.1, 1),
    unit(Racking { tall: true }, 9.6, 1, -67.1, 0),
    unit(Worktop, 12.2, 1, -64.6, 3),
    // L2. Chemicals for the extraction theatre, and the room where they wait.
    unit(Worktop, 2.8, 2, -66.4, 1),
    unit(Cylinders, -3.5, 2, -66.4, 1),
    unit(Dewar, -1.2, 2, -65.6, 0),
    unit(Dewar, -1.2, 2, -67.0, 0),
    unit(Gurney, 8.7, 2, -66.4, 1),
    unit(Gurney, 11.6, 2, -66.2, 1),
    unit(Drape, 10.15, 2, -66.6, 1),
    unit(Drape, 8.5, 2, -64.7, 0),
    unit(Drape, 11.75, 2, -64.5, 0),
    // L3. Coolant, everybody's memories, and spare servers.
    unit(Dewar, -9.3, 3, -65.4, 0),
    unit(Pump, -7.2, 3, -65.4, 0),
    unit(Vault, -0.9, 3, -66.0, 1),
    unit(Vault, 2.9, 3, -66.0, 3),
    unit(Racking { tall: true }, 9.6, 3, -65.2, 0),
    // L4. Where the staff of the garden eat, and where the garden grows up.
    unit(Kitchen, -3.55, 4, -68.64, 1),
    unit(Vending, 5.45, 4, -68.4, 3),
    unit(Grow, 8.9, 4, -66.2, 1),
    unit(Grow, 11.3, 4, -66.2, 3),
    unit(Potting, 9.9, 4, -69.4, 0),
    // More machines: the café, the open-plan office, the market, the dead station.
    unit(Vending, 14.5, 0, -57.47, 0),
    unit(Vending, -17.4, 1, -36.0, 1),
    outside(Vending, 19.2, 0., 7.2, 1),
    outside(Vending, -37.38, level::UNDER, -26.3, 1),
    // The panic room.
    unit(Console, 7.6, 5, -63.4, 0),
    unit(Guncase, 5.35, 5, -60.2, 1),
    unit(Bunk, 10.35, 5, -62.8, 3),
];

/// Add the solid parts, the lights and what lies on the shelves. Called before
/// clutter.rs, whose things may lie on these as well.
pub fn build(l: &mut Level) {
    for unit in UNITS {
        for (a, b) in unit.solids() {
            let (low, high) = unit.span(a, b);
            l.solid(Kind::Fitting, low, high);
        }
        glow(l, unit);
    }
}

/// The light some of the pieces give off.
fn glow(l: &mut Level, unit: &Unit) {
    // Height, distance to the front, colour, reach and brightness.
    let (h, v, color, reach, power) = match unit.what {
        Vending => (1.3, 0.75, 0xbfe6ff, 4.2, 0.45),
        Grow => (1.0, 0.75, 0xa64dff, 4.8, 0.55),
        Vault => (1.1, 0.7, 0x58d2ff, 4.2, 0.34),
        Console => (1.4, 0.4, 0x7fc8ff, 3.6, 0.35),
        _ => return,
    };
    let p = unit.at(0., h, v);
    // It belongs to the room it stands in, and to the electricity of that room.
    let holds = |lamp: &&Lamp| {
        lamp.flicker >= 0. && p.0 > lamp.min.0 && p.0 < lamp.max.0 && p.1 > lamp.min.1 && p.1 < lamp.max.1
            && p.2 > lamp.min.2 && p.2 < lamp.max.2
    };
    let near = |lamp: &&Lamp| (lamp.p - p).len();
    let room = l.lamps.iter().filter(holds).min_by(|a, b| near(a).total_cmp(&near(b)));
    // Outside there is not always a lamp to ask.
    let around = V(5., 2.5, 5.);
    let grid = if p.1 < -1. { Circuit::Station } else { Circuit::Street };
    let (min, max, circuit) = room.map_or((p - around, p + around, grid), |r| (r.min, r.max, r.circuit));
    l.lamps.push(Lamp { p, color, reach, power, circuit, min, max, form: Form::Glow, flicker: 0. });
}

/// Goods on the pallet racks and on the lockers: real boxes, one can hide behind
/// them. The places are given in the measures of the piece.
pub fn stock(l: &mut Level) {
    use Piece::*;
    for unit in UNITS {
        let n = unit.seed();
        let goods: Vec<(f32, Piece, f32, f32, f32)> = match unit.what {
            Racking { tall } => {
                let mut out = Vec::new();
                // On the floor below: one half is full, the other is a way through.
                let side = if chance(n as u32) < 0.5 { 1. } else { -1. };
                out.extend([
                    (0., Chest, side * 0.62, 0.1, 4.),
                    (0., Chest, side * 0.62, 0.1, -3.),
                ]);
                for (k, deck) in DECKS[..1 + tall as usize].iter().enumerate() {
                    // The upper deck is full along the back, so that nobody lying
                    // there is seen from that side. The lower one has a gap.
                    let side = if k == 0 { -side } else { side };
                    for i in 0..3 - k {
                        let u = side * (1.02 - 0.45 * i as f32);
                        let turn = 6. * (chance((n + i as i32 * 7 + k as i32) as u32) - 0.5);
                        out.push((*deck, Carton, u, -0.2, turn));
                        if i < 2 {
                            out.push((*deck, Carton, u + 0.03, -0.2, -turn * 2.));
                        }
                    }
                    out.push((*deck, Crate, -side * 0.95, 0.2, 5.));
                }
                out
            }
            Lockers => vec![(1.86, Carton, 1.1, 0.05, 90.), (1.86, Boots, -1.15, 0.1, 30.), (1.86, Bag, 0.5, 0., 40.)],
            Worktop => vec![(0.9, Meter, -0.6, 0., 20.), (0.9, Clipboard, 0.1, 0.1, 8.)],
            Potting => vec![(0.9, Tub, 0.65, 0., 90.)],
            Kitchen => vec![(0.92, Kettle, 0.9, -0.05, 20.), (0.92, Microwave, -0.75, -0.08, 0.)],
            Console => vec![(0.78, Thermos, 0.95, 0.15, 30.), (0.78, Papers, -0.7, 0.1, 80.)],
            _ => continue,
        };
        let facing = [0., 90., 180., -90.][unit.turn as usize];
        for (h, piece, u, v, degrees) in goods {
            let p = unit.at(u, h, v);
            clutter::shelve(l, piece, p, facing + degrees);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No piece may stand inside another one, inside a wall or in a doorway.
    #[test]
    fn everything_fits() {
        let l = level::level();
        for (i, a) in UNITS.iter().enumerate() {
            let s = size(a.what);
            let (low, high) = a.span(V(-s.0 * 0.5, 0.02, -s.2 * 0.5), V(s.0 * 0.5, s.1, s.2 * 0.5));
            let me = Block { p: (low + high) * 0.5, h: (high - low) * 0.5 - V(0.01, 0.01, 0.01), kind: Kind::Fitting };
            for b in l.w.iter().filter(|b| b.kind != Kind::Fitting && b.kind != Kind::Prop) {
                assert!(!b.overlaps(me), "{a:?} stands in {:?} at {:?}", b.kind, b.p);
            }
            for b in &UNITS[..i] {
                let s = size(b.what);
                let (low, high) = b.span(V(-s.0 * 0.5, 0.02, -s.2 * 0.5), V(s.0 * 0.5, s.1, s.2 * 0.5));
                let other = Block { p: (low + high) * 0.5, h: (high - low) * 0.5, kind: Kind::Fitting };
                assert!(!other.overlaps(me), "{a:?} stands in {b:?}");
            }
            for d in &l.doors {
                let n = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
                let way = Block { h: d.shut.h + n * 0.9, ..d.shut };
                assert!(!way.overlaps(me), "{a:?} blocks the door at {:?}", d.shut.p);
            }
        }
    }

    /// One can climb onto the lower deck of a rack, from there onto the upper one,
    /// and lie on both.
    #[test]
    fn racks_can_be_climbed() {
        let l = level::level();
        for unit in UNITS.iter().filter(|u| matches!(u.what, Racking { .. })) {
            let (right, front) = unit.axes();
            let free = [-0.6, 0., 0.6, -0.9, 0.9].into_iter().any(|u| {
                [front, front * -1.].into_iter().any(|side| {
                    let foot = unit.at + right * u + side * (0.55 + 0.33) + Y * 0.01;
                    physics::mantle_goal(foot, side * -1., &l.w).is_some_and(|(p, _)| p.1 > unit.at.1 + 1.)
                })
            });
            assert!(free, "{unit:?} cannot be climbed");
        }
    }
}

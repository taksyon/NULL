//! Furniture and machines of the laboratories and the archive: where each piece stands, and
//! which parts of it are solid.
//!
//! No shop has a scanner for memories, so these are built by hand. One list says what stands
//! where. The rules turn it into boxes ([`build`]), and labware.rs and serverware.rs draw the
//! same list. Both use the same measures: metres from the middle of the foot, `u` to the right
//! along the front, `h` up, and `v` out towards the front.
use super::*;
use crate::level::Circuit;

/// What a piece is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gear {
    /// Cupboards along a wall, one letter for every 60 cm: `d` a door, `D` a door that never
    /// shuts, `t` three drawers, `s` a sink, `k` room for somebody's knees, `o` open, `x` a
    /// door that is gone. With `shelf`, two shelves above them.
    Counter { plan: &'static str, shelf: bool },
    /// The same, lower and not as deep, for below a window.
    Low { plan: &'static str },
    /// A bench to work at from both sides, with a shelf along its middle.
    Island { plan: &'static str },
    /// Where one works with things that must not be breathed in. The sash is half down.
    Hood,
    /// Samples, behind glass and lit from inside.
    Fridge,
    /// The chair. The number says in which state it is.
    Couch(u8),
    /// Everything that is wired to the head of whoever sits in the chair.
    Tower(u8),
    /// The scanner, a ring with a bed that slides into it.
    Ring,
    /// Where the scanner is run from.
    Console,
    /// A wall of steel and thick glass between the console and the scanner. The glass itself
    /// is a pane like any other.
    Shield,
    /// A bed on wheels. They come lying down and are walked out.
    Stretcher,
    /// Rubber over the cables on the floor, in pieces of 90 cm: how many.
    Ramp(u8),
    /// A curtain on a rail, pushed together: how long the part is that hangs down.
    Curtain(f32),
    /// A basin to wash one's hands.
    Washstand,
    /// Bottles of gas, chained to the wall.
    Bottles,
    /// So many server cabinets side by side, with a trough for cables on top. The second
    /// number says what is in them, see serverware.rs.
    Row(u8, u8),
    /// Drawers on both sides, with a label for everybody who ever sold something: how many
    /// next to each other.
    Index(u8),
    /// Where machines are opened and rarely closed again.
    Workbench,
    /// It hangs on a rail in front of the memories.
    Ladder,
    /// A tile of the raised floor has been taken up. The frame keeps people from falling in.
    Pit,
    /// It blows cold air below the floor.
    Cooler,
    /// The machine that makes the cold, as long as the number says.
    Chiller(f32),
    /// Where all cables end. Nobody has a plan of them.
    Patchwall,
    /// The night watch over the network.
    Netdesk,
    /// All memories at once, close to absolute zero.
    Core,
    /// Its keyboard.
    Lectern,
    /// Where people sign. The front is their side of it.
    Interview,
    /// A mirror from the front and a window from behind. No shot goes through.
    Mirror,
    /// The desk behind the mirror, where every word is kept.
    Listening,
    /// Machines with the voices of all donors.
    Tapes,
    /// The frame of an opening 1.2 m wide.
    Doorway,
    /// Slats in front of the upper part of a window: how wide.
    Blind(f32),
    /// A bed of steel. The number says who sleeps there.
    Bunk(u8),
    /// Basin and toilet of a cell.
    Basin,
    /// Food hatch, number and papers beside the door of a cell.
    Hatch(u8),
    /// The guard's desk in front of the cells.
    Post,
    /// The clothes and bags of those inside.
    Hooks,
    /// A lamp in a cage on the wall, 2.7 m high.
    Bulkhead(u32),
    /// A builder's lamp on three legs.
    Tripod,
    /// A small table on one leg.
    Stand,
    /// What came down in the fire.
    Ruin,
    /// A plank along a wall to hold on to: how long.
    Handrail(f32),
    /// Steel around a corner. 1 if the wall runs to the right of it, -1 if to the left.
    Corner(i8),
    /// Seats on a beam: how many.
    Waiting(u8),
    /// A sack on wheels for used sheets.
    Linen,
    Noticeboard,
    /// Soap on the wall.
    Dispenser,
    /// Light switches below each other: how many.
    Switches(u8),
    /// A sign of enamel, by its number in `DOORPLATES`.
    Plate(u8),
    /// Pipes with cables in them along a wall: how long.
    Conduits(f32),
    /// The pipes that carry the cold across a corridor: how far.
    Coolant(f32),
    /// The same two pipes on their way through the room of the core and down into it.
    Coldline,
    /// And down through the raised floor of the network room.
    Downpipe,
    /// Something printed on a wall, by its number in passages.rs.
    Paper(u8),
    /// The board that says what lies where, for whoever comes out of the lift: 0 for the
    /// laboratories, 1 for the archive.
    Wayfinder(u8),
    /// Servers on top of each other, tied to a cart.
    Pile,
    /// Fuses behind a door that may be open.
    Fusebox(bool),
    /// Dead drives on their way to the shredder.
    Cage,
    /// A vessel full of liquid nitrogen. `true` if a hose leads to the next one.
    Cryo(bool),
    /// The cabinet the Retriever sleeps in, open at the front.
    Kennel,
    /// Shelves full of memories in glasses, two sided. The number says which row it is.
    Jars(u8),
    /// Medicine behind glass.
    Cupboard,
    /// A table where trolleys are loaded.
    Preptable,
    /// A curtain on wheels.
    Screen,
}
use Gear::*;

/// How wide one letter of a plan is.
pub const MODULE: f32 = 0.6;
/// How wide a server cabinet is.
pub const CABINET: f32 = 0.64;
/// How wide a drawer of the index is.
pub const TILL: f32 = 0.2723;
/// Height of a worktop.
pub const TOP: f32 = 0.92;
pub const LOW: f32 = 0.84;

/// Something on its place.
#[derive(Clone, Copy)]
pub struct Unit {
    pub what: Gear,
    pub at: V,
    /// Quarter turns: 0 looks south, 1 east, 2 north, 3 west.
    pub turn: u8,
}
impl Unit {
    /// From measures of the piece to a place in the world.
    pub fn at(&self, u: f32, h: f32, v: f32) -> V {
        let (right, front) = match self.turn {
            0 => (X, Z),
            1 => (Z * -1., X),
            2 => (X * -1., Z * -1.),
            _ => (Z, X * -1.),
        };
        self.at + right * u + Y * h + front * v
    }
    /// Lowest and highest corner in the world of a box given in its own measures.
    pub fn span(&self, (a, b): (V, V)) -> (V, V) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        (V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2)), V(p.0.max(q.0), p.1.max(q.1), p.2.max(q.2)))
    }
    /// The parts one bumps into.
    pub fn solids(&self) -> Vec<(V, V)> {
        // A block that stands on the floor: width, height, depth.
        let block = |w: f32, h: f32, d: f32| vec![(V(-w * 0.5, 0., -d * 0.5), V(w * 0.5, h, d * 0.5))];
        match self.what {
            Counter { plan, shelf } => {
                let w = plan.len() as f32 * MODULE;
                let mut all = block(w, TOP, 0.62);
                if shelf {
                    all.push((V(-w * 0.5, 1.46, -0.31), V(w * 0.5, 2.16, 0.)));
                }
                all
            }
            Low { plan } => block(plan.len() as f32 * MODULE, LOW, 0.5),
            Island { plan } => {
                let w = plan.len() as f32 * MODULE;
                let mut all = block(w, TOP, 1.5);
                all.push((V(-w * 0.5 + 0.9, TOP, -0.16), V(w * 0.5 - 0.3, 1.72, 0.16)));
                all
            }
            // Open where the hands go in.
            Hood => vec![
                (V(-0.9, 0., -0.42), V(0.9, 0.9, 0.42)),
                (V(-0.9, 0.9, -0.42), V(0.9, 2.45, -0.30)),
                (V(-0.9, 0.9, -0.30), V(-0.8, 2.45, 0.40)),
                (V(0.8, 0.9, -0.30), V(0.9, 2.45, 0.40)),
                (V(-0.8, 1.38, 0.28), V(0.8, 2.45, 0.40)),
            ],
            Fridge => block(0.76, 1.98, 0.74),
            Couch(_) => vec![
                (V(-0.44, 0., -0.45), V(0.44, 0.62, 1.02)),
                (V(-0.40, 0., -1.02), V(0.40, 1.12, -0.45)),
            ],
            Tower(_) => block(0.62, 1.74, 0.66),
            Ring => vec![
                (V(-1.1, 0., -0.48), V(1.1, 2.02, 0.48)),
                (V(-0.36, 0., 0.48), V(0.36, 0.92, 2.45)),
            ],
            Console => block(2.4, 0.76, 0.82),
            Shield => vec![
                (V(-1.3, 0., -0.06), V(1.3, 1.0, 0.06)),
                (V(-1.3, 1.0, -0.06), V(-1.22, 2.06, 0.06)),
                (V(1.22, 1.0, -0.06), V(1.3, 2.06, 0.06)),
                (V(-1.22, 1.96, -0.06), V(1.22, 2.06, 0.06)),
            ],
            Stretcher => vec![(V(-1.02, 0., -0.36), V(1.02, 0.86, 0.36))],
            Curtain(w) => vec![(V(-w * 0.5, 0.14, -0.08), V(w * 0.5, 2.24, 0.08))],
            Washstand => vec![(V(-0.32, 0., -0.24), V(0.32, 0.9, 0.24))],
            Bottles => block(0.86, 1.52, 0.3),
            Row(n, _) => block(n as f32 * CABINET + 0.16, 2.4, 1.1),
            Index(n) => block(n as f32 * TILL + 0.06, 1.06, 1.1),
            Workbench => block(2.4, 0.9, 0.8),
            Ladder => block(0.5, 2.06, 0.5),
            Pit => block(0.74, 1.0, 0.74),
            Cooler => block(1.7, 1.98, 0.9),
            Chiller(w) => block(w, 2.4, 1.6),
            Patchwall => block(3.2, 2.3, 0.7),
            Netdesk => block(5., 0.8, 1.2),
            Core => block(2.4, 3.6, 2.4),
            Lectern => block(1.8, 1.05, 0.8),
            Interview => block(1.5, 0.76, 0.76),
            // The front of the glass is where looking_glass.rs draws its picture.
            Mirror => vec![(V(-1.6, 0.95, -0.10), V(1.6, 2.1, 0.))],
            Listening => block(3.6, 0.8, 0.8),
            Tapes => block(2., 2.2, 0.8),
            Bunk(_) => block(2., 0.45, 0.9),
            Basin => vec![(V(-0.25, 0., -0.35), V(0.25, 0.86, 0.32))],
            Post => block(1.3, 0.76, 0.5),
            Tripod => vec![(V(-0.16, 0., -0.16), V(0.16, 1.85, 0.16))],
            Stand => block(0.5, 0.91, 0.38),
            Ruin => block(1.6, 0.8, 1.),
            Waiting(n) => {
                let w = n as f32 * 0.54;
                vec![(V(-w * 0.5, 0., -0.28), V(w * 0.5, 0.45, 0.25)), (V(-w * 0.5, 0.45, -0.30), V(w * 0.5, 0.84, -0.18))]
            }
            Linen => block(1.0, 0.96, 0.62),
            Fusebox(_) => vec![(V(-0.28, 1.06, 0.), V(0.28, 1.84, 0.2))],
            Cage => block(0.9, 1.56, 0.64),
            Downpipe => vec![(V(-0.24, 0., 0.14), V(0.24, 2.3, 0.52))],
            Cryo(_) => block(0.96, 1.7, 0.96),
            Kennel => vec![
                (V(-0.55, 0., -0.57), V(0.55, 2.5, -0.42)),
                (V(-0.55, 0., -0.42), V(-0.45, 2.5, 0.38)),
                (V(0.45, 0., -0.42), V(0.55, 2.5, 0.38)),
                (V(-0.45, 2.38, -0.42), V(0.45, 2.5, 0.38)),
            ],
            Jars(_) => block(3., 1.88, 0.66),
            Cupboard => block(1.2, 1.98, 0.46),
            Preptable => block(1.9, 0.9, 0.75),
            Screen => block(2.2, 2.1, 0.12),
            // Flat on a wall or on the floor, or above everybody's head.
            Handrail(_) | Corner(_) | Noticeboard | Dispenser | Switches(_) | Plate(_) | Conduits(_) | Coolant(_) | Coldline | Paper(_) => Vec::new(),
            // The cart below it is a thing of clutter.rs, and solid.
            Wayfinder(_) | Pile => Vec::new(),
            Doorway | Blind(_) | Hatch(_) | Hooks | Bulkhead(_) | Ramp(_) => Vec::new(),
        }
    }
}

impl Unit {
    /// What it hides of the wall it hangs on. Whoever looks for bare wall later (wiring.rs) keeps
    /// clear of these places, so that no pipe runs over a notice.
    pub fn hides(&self) -> Vec<Block> {
        // How wide, and from which to which height.
        let area = |w: f32, low: f32, high: f32| (V(-w * 0.5, low, 0.), V(w * 0.5, high, 0.1));
        let parts = match self.what {
            // Nobody would screw another rail next to this one, so it counts as longer.
            Handrail(w) => vec![area(w + 2.2, 0.8, 1.04)],
            Corner(side) => vec![(V(side as f32 * 0.05 - 0.07, 0.1, 0.), V(side as f32 * 0.05 + 0.07, 1.5, 0.1))],
            Noticeboard => vec![area(1.5, 1.1, 2.1)],
            Wayfinder(_) => vec![area(1.5, 1.4, 2.35)],
            Dispenser => vec![area(0.28, 0.95, 1.55)],
            // Their pipe goes up to the ceiling.
            Switches(_) => vec![area(0.5, 0.95, 1.3), area(0.1, 1.3, 3.4)],
            Fusebox(_) => vec![area(0.7, 1., 4.6)],
            Plate(_) => vec![area(0.5, 1.6, 1.85)],
            Paper(0) => vec![area(0.6, 1.25, 1.9)],
            Paper(1) => vec![(V(-0.45, 1.2, 0.), V(0.7, 1.8, 0.1))],
            Paper(_) => vec![area(1.1, 1.35, 1.85)],
            Conduits(w) => {
                let socket = |u: f32| (V(u - 0.16, 1.0, 0.), V(u + 0.16, 2.3, 0.1));
                vec![area(w + 0.1, 2., 2.75), socket(-0.28 * w + 0.04), socket(0.31 * w + 0.04)]
            }
            Hooks => vec![area(1.5, 0.7, 1.9)],
            Hatch(_) => vec![area(0.6, 0.8, 2.3)],
            Blind(w) => vec![area(w + 0.1, 2.4, 3.2)],
            Coolant(_) | Coldline => vec![area(0.6, 2.2, 2.7)],
            Downpipe => vec![area(0.8, 0., 4.6)],
            _ => Vec::new(),
        };
        let block = |part| {
            let (low, high) = self.span(part);
            Block { p: (low + high) * 0.5, h: (high - low) * 0.5, kind: Kind::City }
        };
        parts.into_iter().map(block).collect()
    }
}

/// The old lamp that stands on a piece: its foot, and how far it is turned.
pub fn reading(what: Gear) -> Option<(V, f32)> {
    match what {
        Index(n) => Some((V(if n > 9 { -0.35 } else { -0.62 }, 1.06, -0.02), -24.)),
        Listening => Some((V(0.98, 0.80, -0.20), -20.)),
        Workbench => Some((V(0.62, 0.90, -0.20), -35.)),
        Netdesk => Some((V(2.2, 0.80, -0.05), -30.)),
        _ => None,
    }
}
impl Unit {
    /// Where the bulb of that lamp is.
    pub fn bulb(&self) -> Option<V> {
        reading(self.what).map(|(foot, yaw)| {
            let (s, c) = yaw.to_radians().sin_cos();
            self.at(foot.0 + 0.17 * s, foot.1 + 0.42, foot.2 + 0.17 * c)
        })
    }
}

const fn unit(what: Gear, x: f32, storey: usize, z: f32, turn: u8) -> Unit {
    Unit { what, at: V(x, FLOOR[storey], z), turn }
}

/// Everything there is.
pub const UNITS: &[Unit] = &[
    // --- The extraction theatre ---
    // Along the wall with the doors: wet work in the west, the hood and the samples in the east.
    unit(Counter { plan: "dtsDdtkdt", shelf: true }, -13.5, 2, -45.58, 0),
    unit(Counter { plan: "tdsD", shelf: true }, 10.5, 2, -45.58, 0),
    unit(Hood, 12.85, 2, -45.47, 0),
    unit(Fridge, 14.22, 2, -45.52, 0),
    // Below the window for the audience.
    unit(Low { plan: "dodtdd" }, -3.5, 2, -45.64, 0),
    unit(Low { plan: "ddtxdt" }, 3.5, 2, -45.64, 0),
    unit(Low { plan: "tddod" }, -17.6, 2, -40.0, 1),
    // Four places to sit down and forget.
    unit(Couch(0), -14.0, 2, -38.1, 2),
    unit(Tower(0), -12.75, 2, -36.95, 2),
    unit(Couch(1), -9.5, 2, -38.1, 2),
    unit(Tower(1), -8.3, 2, -36.95, 2),
    unit(Couch(2), -5.0, 2, -38.1, 2),
    unit(Tower(2), -3.8, 2, -36.95, 2),
    unit(Couch(3), 9.5, 2, -38.1, 2),
    unit(Curtain(2.4), -11.75, 2, -37.5, 1),
    unit(Curtain(0.9), -6.75, 2, -36.6, 1),
    unit(Curtain(3.0), 11.5, 2, -38.0, 1),
    // In the middle of it all.
    unit(Ring, 0., 2, -38.3, 2),
    unit(Console, 6.5, 2, -38.3, 2),
    unit(Shield, 4.9, 2, -39.0, 3),
    unit(Ramp(4), 3.0, 2, -37.35, 0),
    unit(Stretcher, -2.4, 2, -44.62, 0),
    unit(Stretcher, 16.9, 2, -42.4, 1),
    // Glassware, under the only good lamp.
    unit(Island { plan: "sdtkkdto" }, 14.3, 2, -39.4, 1),
    unit(Fridge, 17.5, 2, -37.4, 3),
    unit(Bottles, 17.7, 2, -36.0, 3),
    unit(Washstand, -8.7, 2, -34.36, 2),
    // --- The consent room ---
    // Who signs sits in the light and sees themselves. Who listens sits behind the mirror.
    unit(Mirror, 12.6, 2, -49.4, 0),
    unit(Doorway, 16.9, 2, -49.4, 2),
    unit(Interview, 12.9, 2, -47.75, 0),
    unit(Listening, 12.6, 2, -50.05, 2),
    unit(Index(6), 13.5, 2, -53., 0),
    unit(Tapes, 17.4, 2, -56.4, 3),
    unit(Blind(6.), 9.16, 2, -54., 1),
    unit(Paper(0), 15.3, 2, -49.3, 0),
    // --- The cells ---
    unit(Bunk(0), -16.85, 2, -57.4, 0),
    unit(Bunk(1), -16.85, 2, -53.4, 0),
    unit(Bunk(2), -16.85, 2, -49.4, 0),
    unit(Basin, -12.46, 2, -57.4, 3),
    unit(Basin, -12.46, 2, -50.55, 3),
    unit(Basin, -12.46, 2, -46.55, 3),
    unit(Hatch(0), -11.9, 2, -54.7, 1),
    unit(Hatch(1), -11.9, 2, -53.3, 1),
    unit(Hatch(2), -11.9, 2, -49.3, 1),
    unit(Bulkhead(0xc9dcc4), -12.1, 2, -56., 3),
    unit(Bulkhead(0xc9dcc4), -12.1, 2, -52., 3),
    unit(Bulkhead(0xc9dcc4), -12.1, 2, -48., 3),
    unit(Post, -9.37, 2, -54.6, 3),
    unit(Hooks, -9.1, 2, -56.35, 3),
    Unit { what: Kennel, at: crate::hunter::KENNEL, turn: 0 },
    // --- Project NULL ---
    // Everything was burned but the couch.
    unit(Couch(4), -8., 2, -66., 0),
    unit(Stand, -9.1, 2, -65.5, 1),
    unit(Tripod, -5.8, 2, -66.1, 3),
    unit(Row(3, 5), -10.6, 2, -69.2, 0),
    unit(Ruin, -6., 2, -69.1, 0),
    unit(Bulkhead(0xff5f86), -6.4, 2, -62.1, 2),
    // --- The corridor and the galleries of the second floor ---
    // From the stairs to the chairs. Whoever comes here for the first time follows the line.
    unit(Handrail(4.8), -11.5, 2, -61.9, 0),
    unit(Handrail(6.8), -3.5, 2, -61.9, 0),
    unit(Handrail(6.8), 5.5, 2, -61.9, 0),
    unit(Handrail(2.7), 12.4, 2, -61.9, 0),
    unit(Handrail(8.3), -13.5, 2, -58.1, 2),
    unit(Handrail(8.3), 13.5, 2, -58.1, 2),
    unit(Handrail(4.7), -8.9, 2, -55.4, 1),
    unit(Handrail(4.6), -8.9, 2, -48.65, 1),
    unit(Handrail(1.7), 8.9, 2, -49.9, 3),
    unit(Corner(1), -8.9, 2, -58.1, 2),
    unit(Corner(-1), 8.9, 2, -58.1, 2),
    unit(Switches(2), -13.96, 2, -61.9, 0),
    unit(Switches(1), -6.96, 2, -61.9, 0),
    unit(Switches(1), 2.04, 2, -61.9, 0),
    unit(Switches(2), 11.04, 2, -61.9, 0),
    unit(Switches(1), -8.9, 2, -51.0, 1),
    unit(Noticeboard, -11.6, 2, -58.1, 2),
    unit(Linen, -3.7, 2, -61.46, 0),
    unit(Stretcher, 5.0, 2, -61.42, 0),
    unit(Waiting(4), 8.58, 2, -54.9, 3),
    unit(Plate(1), 8.9, 2, -50.2, 3),
    unit(Plate(2), -8.42, 2, -46.1, 2),
    unit(Plate(2), 8.42, 2, -46.1, 2),
    unit(Dispenser, -8.42, 2, -46.1, 2),
    unit(Dispenser, 8.42, 2, -46.1, 2),
    unit(Dispenser, 8.9, 2, -46.75, 3),
    // Where the lift lets people out.
    unit(Wayfinder(0), 15.9, 2, -58.1, 2),
    unit(Handrail(2.9), 14.1, 2, -64.1, 1),
    unit(Corner(-1), 14.1, 2, -61.9, 0),
    unit(Switches(2), 14.1, 2, -62.38, 1),
    unit(Dispenser, 17.3, 2, -58.1, 2),
    unit(Bottles, 17.6, 2, -63.9, 3),
    // Its store, and the room where people wait lying down.
    unit(Cryo(true), -1.2, 2, -65.6, 1),
    unit(Cryo(false), -1.2, 2, -67.0, 1),
    unit(Bottles, -3.72, 2, -66.4, 1),
    unit(Preptable, 2.8, 2, -66.4, 1),
    unit(Fridge, -2.9, 2, -69.5, 0),
    unit(Fridge, -2.12, 2, -69.5, 0),
    unit(Cupboard, -0.95, 2, -69.64, 0),
    unit(Stretcher, 8.7, 2, -66.4, 1),
    unit(Stretcher, 11.6, 2, -66.2, 1),
    unit(Screen, 10.15, 2, -66.6, 1),
    unit(Screen, 8.5, 2, -64.7, 0),
    unit(Screen, 11.75, 2, -64.5, 0),
    // --- The archive ---
    // Fronts look at each other across the cold aisles, backs across the warm ones. The rows
    // next to the hall hold the memories themselves.
    unit(Row(6, 1), -15., 3, -42.2, 1),
    unit(Row(5, 2), -15., 3, -36.8, 1),
    unit(Row(6, 2), -11.5, 3, -42.2, 3),
    unit(Row(5, 1), -11.5, 3, -36.8, 3),
    unit(Row(6, 0), -8., 3, -42.2, 1),
    unit(Row(5, 0), -8., 3, -36.8, 1),
    unit(Row(6, 0), 8., 3, -42.2, 3),
    unit(Row(5, 0), 8., 3, -36.8, 3),
    unit(Row(6, 1), 11.5, 3, -42.2, 1),
    unit(Row(5, 4), 11.5, 3, -36.8, 1),
    unit(Row(6, 2), 15., 3, -42.2, 3),
    unit(Row(5, 1), 15., 3, -36.8, 3),
    unit(Index(13), 0., 3, -39.9, 0),
    unit(Workbench, 5.2, 3, -34.56, 2),
    unit(Ladder, -7.18, 3, -41.2, 1),
    unit(Pit, -13.5, 3, -43.5, 0),
    unit(Cooler, -17.42, 3, -36.2, 1),
    unit(Cooler, 17.42, 3, -36.2, 3),
    // Network control.
    unit(Patchwall, -13.1, 3, -46.47, 2),
    unit(Netdesk, -16.6, 3, -52., 1),
    unit(Workbench, -12.6, 3, -50., 1),
    unit(Row(4, 3), -12.2, 3, -57.33, 0),
    // The core and what keeps it cold.
    unit(Core, 15.6, 3, -52., 3),
    unit(Lectern, 12.8, 3, -52., 3),
    unit(Row(4, 4), 13.4, 3, -57.33, 0),
    unit(Chiller(5.), -8., 3, -68.6, 0),
    unit(Chiller(4.), 10., 3, -68.6, 0),
    unit(Cryo(false), -9.3, 3, -65.4, 0),
    // What nobody came back for.
    unit(Jars(0), -0.9, 3, -66.0, 1),
    unit(Jars(1), 2.9, 3, -66.0, 3),
    // Its corridor. The cold crosses it twice, to the network and to the core.
    unit(Coolant(3.8), 11.6, 3, -61.9, 0),
    unit(Coolant(3.8), -10.4, 3, -61.9, 0),
    unit(Coldline, 11.6, 3, -57.9, 0),
    unit(Downpipe, -10.4, 3, -57.9, 0),
    unit(Conduits(6.4), 13.0, 3, -46.1, 2),
    unit(Conduits(4.6), -9.1, 3, -55.5, 3),
    unit(Paper(1), -9.1, 3, -55.3, 3),
    unit(Paper(2), 12.2, 3, -46.1, 2),
    unit(Conduits(4.8), -11.5, 3, -61.9, 0),
    unit(Conduits(6.8), 5.5, 3, -61.9, 0),
    unit(Conduits(4.5), -8.9, 3, -55.5, 1),
    unit(Conduits(4.2), -8.9, 3, -48.5, 1),
    unit(Fusebox(false), -8.9, 3, -48.9, 1),
    unit(Paper(2), -8.9, 3, -46.78, 1),
    unit(Conduits(8.3), 13.5, 3, -58.1, 2),
    unit(Fusebox(true), 5.3, 3, -61.9, 0),
    unit(Fusebox(false), 6.2, 3, -61.9, 0),
    unit(Plate(3), 4.0, 3, -61.9, 0),
    unit(Cage, -3.7, 3, -61.45, 0),
    unit(Corner(1), -8.9, 3, -58.1, 2),
    unit(Corner(-1), 8.9, 3, -58.1, 2),
    unit(Switches(2), -6.96, 3, -61.9, 0),
    unit(Switches(2), 2.04, 3, -61.9, 0),
    unit(Switches(1), -8.9, 3, -51.0, 1),
    // Where the lift lets people out: what came down from upstairs, and what will go to the cage.
    unit(Wayfinder(1), 15.9, 3, -58.1, 2),
    unit(Pile, 17.15, 3, -63.2, 0),
    unit(Fusebox(false), 14.1, 3, -63.4, 1),
    unit(Switches(1), 14.1, 3, -62.38, 1),
    unit(Corner(-1), 14.1, 3, -61.9, 0),
];

/// What it is for everybody but the eye: listen.rs lets servers, pumps and the core hum.
fn kind(what: Gear) -> Kind {
    match what {
        Row(..) | Patchwall => Kind::Rack,
        Ring | Cooler | Chiller(_) => Kind::Machine,
        Core => Kind::Core,
        // As good as the wall around it.
        Mirror | Kennel => Kind::Steel,
        _ => Kind::Fitting,
    }
}
/// Where the shelves of the unclaimed hum, for listen.rs.
pub fn hum() -> Option<V> {
    UNITS.iter().find(|u| matches!(u.what, Jars(_))).map(|u| u.at + Y)
}
/// Is this solid box part of something on the list? Then it is drawn from here.
pub fn owns(s: &Block) -> bool {
    let inside = |unit: &Unit| {
        kind(unit.what) == s.kind
            && unit.solids().into_iter().any(|part| {
                let (low, high) = unit.span(part);
                ((low + high) * 0.5 - s.p).len() < 0.01
            })
    };
    matches!(s.kind, Kind::Rack | Kind::Machine | Kind::Core | Kind::Steel) && UNITS.iter().any(inside)
}
/// The corridors got their lamps with their walls, the same on every storey. Not all of them are
/// still as they were: `power` 0 is a dead one, anything else is a share of what it gave.
pub fn wear_out(l: &mut Level, storey: usize, (x, z): (f32, f32), power: f32, flicker: f32) {
    let there = |lamp: &level::Lamp| (lamp.p.0 - x).abs() < 0.3 && (lamp.p.2 - z).abs() < 0.3 && (0. ..5.).contains(&(lamp.p.1 - FLOOR[storey]));
    if let Some(i) = l.lamps.iter().position(there) {
        if power == 0. {
            let lamp = l.lamps.remove(i);
            l.dead.push(lamp);
        } else {
            l.lamps[i].power *= power;
            l.lamps[i].flicker = flicker;
        }
    }
}
/// Is this lamp above a chair switched on?
pub fn theatre_lamp(state: u8) -> bool {
    state == 0 || state == 2
}
/// Does the tube number `i` below the shelf of the counter at `p` still work?
pub fn shelf_lamp(p: V, i: i32) -> bool {
    !(p.0 < 0. && i == 1)
}

/// A lamp that stays in its room: `y` is the floor, then the west, east, north and south wall.
#[allow(clippy::too_many_arguments)]
pub fn lamp(circuit: Circuit, p: V, color: u32, reach: f32, power: f32, form: Form, flicker: f32, y: f32, room: [f32; 4]) -> level::Lamp {
    level::Lamp {
        p,
        color,
        reach,
        power,
        circuit,
        min: V(room[0] - 0.15, y - 0.3, room[2] - 0.15),
        max: V(room[1] + 0.15, y + 4.8, room[3] + 0.15),
        form,
        flicker,
    }
}

/// Make them solid. fittings.rs leaves this kind of box alone, and labware.rs draws it.
pub fn build(l: &mut Level) {
    for unit in UNITS {
        for part in unit.solids() {
            let (low, high) = unit.span(part);
            l.solid(kind(unit.what), low, high);
        }
        if unit.what == Shield {
            let (low, high) = unit.span((V(-1.22, 1.045, -0.025), V(1.22, 1.96, 0.025)));
            l.solid(Kind::Glass, low, high);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The solid parts of a piece in the world, a little smaller than they are: touching is fine.
    fn parts(unit: &Unit, less: f32) -> Vec<Block> {
        unit.solids()
            .into_iter()
            .map(|part| {
                let (low, high) = unit.span(part);
                let half = (high - low) * 0.5;
                let h = V((half.0 - less).max(0.005), (half.1 - less).max(0.005), (half.2 - less).max(0.005));
                Block { p: (low + high) * 0.5, h, kind: Kind::Fitting }
            })
            .collect()
    }

    #[test]
    fn no_cabinet_stands_in_a_wall_a_door_or_another_cabinet() {
        let l = level();
        let ours = |b: &Block| UNITS.iter().flat_map(|u| parts(u, 0.)).any(|part| (part.p - b.p).len() < 0.01);
        // What moves or lies around has tests of its own.
        let rest: Vec<&Block> = l
            .w
            .iter()
            .filter(|b| !matches!(b.kind, Kind::Prop | Kind::Door | Kind::Lift | Kind::Body | Kind::City) && !ours(b))
            .collect();
        let mut wrong = Vec::new();
        for (i, unit) in UNITS.iter().enumerate() {
            for part in parts(unit, 0.03) {
                for b in rest.iter().filter(|b| b.overlaps(part)) {
                    wrong.push(format!("{:?} at {:?} is inside {:?} at {:?}", unit.what, unit.at, b.kind, b.p));
                }
                for other in &UNITS[i + 1..] {
                    if parts(other, 0.03).iter().any(|b| b.overlaps(part)) {
                        wrong.push(format!("{:?} at {:?} is inside {:?} at {:?}", unit.what, unit.at, other.what, other.at));
                    }
                }
                for d in &l.doors {
                    let out = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
                    if (Block { h: d.shut.h + out * 0.8, ..d.shut }).overlaps(part) {
                        wrong.push(format!("{:?} at {:?} is in the way of the door at {:?}", unit.what, unit.at, d.shut.p));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn what_is_screwed_to_a_wall_has_a_wall_behind_it() {
        let l = level();
        let mut wrong = Vec::new();
        for unit in UNITS {
            // How far it reaches to both sides, and at which height it is held.
            let (reach, h) = match unit.what {
                Handrail(w) => (w * 0.5 - 0.05, 0.92),
                Conduits(w) => (w * 0.5 - 0.05, 2.5),
                Coolant(w) => (w * 0.5 - 0.05, 2.5),
                Noticeboard => (0.5, 1.5),
                Wayfinder(_) => (0.6, 1.7),
                Dispenser | Switches(_) => (0.05, 1.2),
                Fusebox(_) => (0.25, 1.5),
                Paper(_) => (0.3, 1.5),
                Downpipe => (0.1, 1.5),
                _ => continue,
            };
            for u in [-reach, 0., reach] {
                let (inside, before) = (unit.at(u, h, -0.05), unit.at(u, h, 0.03));
                let solid = |p: V| l.w.iter().any(|b| b.kind != Kind::Fitting && b.kind != Kind::Prop && b.holds(p));
                if !solid(inside) || solid(before) {
                    wrong.push(format!("{:?} at {:?}, {u:.1} m from its middle", unit.what, unit.at));
                }
            }
        }
        assert!(wrong.is_empty(), "nothing to hold on to, or buried in it:\n{}", wrong.join("\n"));
    }

    #[test]
    fn every_old_lamp_has_a_light_in_its_shade() {
        let l = level();
        for (unit, bulb) in UNITS.iter().filter_map(|u| Some((u, u.bulb()?))) {
            let light = l.lamps.iter().map(|lamp| (lamp.p - bulb).len()).fold(f32::MAX, f32::min);
            assert!(light < 0.05, "{:?} at {:?}: the nearest light is {light} m away", unit.what, unit.at);
        }
    }
}

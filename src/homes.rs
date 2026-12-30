//! Lethe House: the block of flats across the bridge from the night market.
//!
//! Voss Neural owns the building, and the tenants pay their rent in memories. It
//! is an optional part of the mission and full of ways up: a light well with open
//! stairs, washing lines and pipes, flats with sleeping lofts, a roof with water
//! tanks, and a crane whose arm ends one Glitch away from the tower.
//!
//! ```text
//!        x 44      48.7 50.5     57.5 59.3     64
//!  z -42  +--------+-------------+--------+
//!         |  N0         N1           N2   |     Every storey has the same plan:
//!  -33.8  +--------+-------------+--------+     twelve flats around a gallery,
//!         |  W0    |   gallery   |   E0   |     and the light well in the middle.
//!    -28  +--------+  +-------+  +--------+     At street level W1 is the gateway
//!  bridge ==  W1      | light |      E1   |     to the bridge.
//!    -22  +--------+  | well  |  +--------+
//!         |  W2    |  +-------+  |   E2   |
//!  -16.2  +--------+-------------+--------+
//!         |  S0         S1           S2   |
//!     -6  +--------+-------------+--------+
//! ```
//! This file says where everything is and who lives there. tenement.rs draws the
//! parts that are more than plain boxes.
use super::*;

/// Outline of the building.
pub const LETHE: Rect = [44., 64., -42., -6.];
/// The light well, open from the ground to the sky.
pub const WELL: Rect = [50.5, 57.5, -32., -18.];
/// Inner faces of the flats around the gallery.
pub const RING: Rect = [48.7, 59.3, -33.8, -16.2];
/// Walking height of the roof.
pub const ROOF: f32 = 20.;
/// Middle of the bridge across from the market.
pub const BRIDGE: f32 = -25.;
/// The arm of the crane: height of its walkway, where it runs, and its ends.
pub const JIB: f32 = 26.;
pub const JIB_Z: f32 = -36.1;
pub const JIB_X: [f32; 2] = [21.5, 44.2];
/// Storey and cell of flat 3-03, where the player used to live.
pub const HOME: (usize, usize) = (3, 2);
/// The terminal with the debts of everybody in the house.
pub const LEDGER: V = V(44.35, 1.45, -31.6);

/// Is this point in or on top of Lethe House?
pub fn inside(p: V) -> bool {
    p.0 > 43. && p.0 < 64.2 && p.2 > -43. && p.2 < -5.
}

/// One of the twelve flats on a storey.
#[derive(Clone, Copy)]
pub struct Flat {
    /// Storey, 0 is street level.
    pub level: usize,
    /// Position, counted W0, W1, W2, E0, E1, E2, N0, N1, N2, S0, S1, S2.
    pub cell: usize,
    pub open: bool,
}
impl Flat {
    pub fn area(self) -> Rect {
        let rows = [-33.8, -28., -22., -16.2];
        let columns = [44., 51., 57.5, 64.];
        let k = self.cell % 3;
        match self.cell / 3 {
            0 => [44., 48.7, rows[k], rows[k + 1]],
            1 => [59.3, 64., rows[k], rows[k + 1]],
            2 => [columns[k], columns[k + 1], -42., -33.8],
            _ => [columns[k], columns[k + 1], -16.2, -6.],
        }
    }
    /// Is this point in the flat?
    pub fn holds(self, p: V) -> bool {
        let [a, b, c, d] = self.area();
        p.0 > a && p.0 < b && p.2 > c && p.2 < d && p.1 > self.floor() - 0.2 && p.1 < self.floor() + 4.8
    }
    pub fn floor(self) -> f32 {
        if self.level == 0 { 0. } else { FLOOR[self.level] }
    }
    /// Direction from the front door out onto the gallery.
    pub fn out(self) -> V {
        [X, X * -1., Z, Z * -1.][self.cell / 3]
    }
    /// Middle of the front door, on the floor.
    pub fn door(self) -> V {
        let [a, b, c, d] = self.area();
        let y = self.floor();
        match self.cell {
            0..=2 => V(b, y, c + 1.1),
            3..=5 => V(a, y, c + 1.1),
            6 => V(49.7, y, d),
            7 => V(52.2, y, d),
            8 => V(58.4, y, d),
            9 => V(49.7, y, c),
            10 => V(52.2, y, c),
            _ => V(58.4, y, c),
        }
    }
    /// Middle of the window next to the door, if there is room for one.
    pub fn window(self) -> Option<V> {
        let [a, b, c, d] = self.area();
        let y = self.floor() + 1.65;
        match self.cell {
            0..=2 => Some(V(b, y, c + 4.55)),
            3..=5 => Some(V(a, y, c + 4.55)),
            7 => Some(V(55.6, y, d)),
            10 => Some(V(55.6, y, c)),
            _ => None,
        }
    }
    /// The number on the door.
    pub fn number(self) -> String {
        format!("{}-{:02}", self.level, self.cell + 1)
    }
}
/// The flats that can be entered. The seal of the landlord is on all others.
const LIVED_IN: [(usize, usize); 11] =
    [(0, 0), (0, 2), (0, 4), (1, 1), (1, 3), (1, 10), (2, 0), (2, 5), (2, 7), (3, 2), (3, 4)];
pub fn flats() -> impl Iterator<Item = Flat> {
    (0..4).flat_map(|level| {
        (0..12)
            .filter(move |&cell| (level, cell) != (0, 1)) // the gateway
            .map(move |cell| Flat { level, cell, open: LIVED_IN.contains(&(level, cell)) })
    })
}

/// Walls, floors, stairs, lamps and equipment.
pub fn build(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Homes;
    let [x0, x1, z0, z1] = LETHE;
    let [wx0, wx1, wz0, wz1] = WELL;
    let [rx0, rx1, rz0, rz1] = RING;

    // Zones. The first one that holds a point counts, so the light well and the
    // roof come before the house around them.
    l.zone("LETHE BRIDGE", [31., 43.6, BRIDGE - 2.4, BRIDGE + 2.4], (-0.5, 12.), 0.3, 0.75);
    l.zone("LIGHT WELL", WELL, (-0.5, 60.), 0.7, 1.);
    l.zone("LETHE ROOFS", [42., 64.4, -44., -4.], (19.7, 60.), 0.2, 1.);
    l.zone("CRANE", [20.6, 42., -40., -34.], (24.5, 60.), 0.1, 1.);
    l.zone("LETHE HOUSE", LETHE, (-0.5, 19.8), 0.55, 0.05);

    // --- The bridge ---
    l.slab(Ground, [31., 43.4, BRIDGE - 2.2, BRIDGE + 2.2], 0., 0.6, &[]);
    for i in 0..3 {
        let (a, b) = (31.1 + 4.1 * i as f32, 35.2 + 4.1 * i as f32);
        for z in [BRIDGE - 2.16, BRIDGE + 2.16] {
            l.solid(Rail, V(a, 0., z - 0.04), V(b, 1.1, z + 0.04));
        }
    }
    l.put(Stall, 37.2, 0., BRIDGE - 1.35, V(2.4, 1., 0.9));
    // Its tin roof can be walked on.
    l.solid(City, V(33.4, 3.1, BRIDGE - 2.3), V(43., 3.2, BRIDGE + 2.3));

    // --- Floors ---
    // Pillars below the first gallery, at the corners of the light well.
    for (x, z) in [(wx0 - 0.2, wz0 - 0.2), (wx1 + 0.2, wz0 - 0.2), (wx0 - 0.2, wz1 + 0.2), (wx1 + 0.2, wz1 + 0.2)] {
        l.put(Concrete, x, 0., z, V(0.4, 4.6, 0.4));
    }
    l.slab(Ground, [43.4, x1, z0 - 0.6, z1 + 0.6], 0., 0.6, &[]);
    for i in 1..=4 {
        let y = if i == 4 { ROOF } else { FLOOR[i] };
        let mut holes = vec![WELL];
        if i == 4 {
            // The hatch above 3-03 has been off its hinges for years.
            holes.push([44.9, 46.1, -20.3, -19.1]);
        }
        // Every storey juts out: a ledge all the way around.
        l.slab(Concrete, [x0 - 0.75, x1, z0 - 0.75, z1 + 0.75], y, 0.4, &holes);
    }

    // --- Walls ---
    for i in 0..4 {
        let y = if i == 0 { 0. } else { FLOOR[i] };
        let span = (y, if i == 3 { ROOF } else { FLOOR[i + 1] } - 0.4);
        let here: Vec<Flat> = flats().filter(|f| f.level == i && f.open).collect();
        let pick = |cells: std::ops::Range<usize>| here.iter().copied().filter(move |f| cells.contains(&f.cell));
        // Outside: a window for every flat that somebody lives in.
        let outer = |cells: std::ops::Range<usize>, along_x: bool| -> Vec<Hole> {
            pick(cells)
                .map(|f| {
                    let [a, b, c, d] = f.area();
                    let at = if along_x { (a + b) * 0.5 } else { (c + d) * 0.5 };
                    window(at, 2.2, 0.95, 1.5)
                })
                .collect()
        };
        let mut west = outer(0..3, false);
        if i == 0 {
            west.push(gap(BRIDGE, 4.6, 3.7));
        }
        if i == 3 {
            // Nobody replaced the panes of 3-03.
            west[0].fill = Fill::Open;
        }
        l.wall(Brick, Z, x0, (z0, z1), span, 0.3, c, &west);
        l.wall(Brick, X, z0, (x0, x1), span, 0.3, c, &outer(6..9, true));
        l.wall(Brick, X, z1, (x0, x1), span, 0.3, c, &outer(9..12, true));
        l.wall(Brick, Z, x1 - 0.15, (z0, z1), span, 0.3, c, &[]);

        // Towards the gallery: a door each, and a window where there is room.
        let front = |cells: std::ops::Range<usize>, along_x: bool| -> Vec<Hole> {
            pick(cells)
                .flat_map(|f| {
                    let along = |p: V| if along_x { p.0 } else { p.2 };
                    let lock = if (f.level, f.cell) == (3, 2) { Lock::Sealed } else { Lock::Free };
                    let mut holes = vec![door(along(f.door()), lock)];
                    holes.extend(f.window().map(|w| window(along(w), 1.5, 1., 1.3)));
                    holes
                })
                .collect()
        };
        let (mut wall_w, mut wall_e) = (front(0..3, false), front(3..6, false));
        if i == 0 {
            wall_w.push(gap(BRIDGE, 5.2, 4.2));
            // The noodle bar sells through its window. The laundry has no glass.
            let counter = wall_w.iter_mut().find(|h| h.at > -18. && h.sill > 0.).unwrap();
            (counter.w, counter.fill) = (2.1, Fill::Open);
            wall_e.iter_mut().for_each(|h| if h.sill > 0. { h.fill = Fill::Open });
        }
        l.wall(Panel, Z, rx0, (rz0, rz1), span, 0.2, c, &wall_w);
        l.wall(Panel, Z, rx1, (rz0, rz1), span, 0.2, c, &wall_e);
        l.wall(Panel, X, rz0, (x0, x1), span, 0.2, c, &front(6..9, true));
        l.wall(Panel, X, rz1, (x0, x1), span, 0.2, c, &front(9..12, true));

        for f in flats().filter(|f| f.level == i) {
            let [a, b, c_, d] = f.area();
            if !f.open {
                // Closed for good: solid, so that nothing can end up in there.
                l.solid(Panel, V(a + 0.1, y, c_ + 0.1), V(b - 0.1, span.1, d - 0.1));
                continue;
            }
            // Floor covering, and walls to both sides.
            let floor = [Tile, Tile, Tile, Wood, Carpet, Wood, Wood, Carpet, Concrete, Wood, Wood]
                [LIVED_IN.iter().position(|k| *k == (f.level, f.cell)).unwrap()];
            l.slab(floor, [a + 0.1, b - 0.1, c_ + 0.1, d - 0.1], y + 0.015, 0.015, &[]);
            if f.cell < 6 {
                l.solid(Panel, V(a, y, c_ - 0.1), V(b, span.1, c_ + 0.1));
                l.solid(Panel, V(a, y, d - 0.1), V(b, span.1, d + 0.1));
            } else {
                l.solid(Panel, V(a - 0.1, y, c_), V(a + 0.1, span.1, d));
                l.solid(Panel, V(b - 0.1, y, c_), V(b + 0.1, span.1, d));
            }
        }
        // The gateway.
        if i == 0 {
            for z in [-28., -22.] {
                l.solid(Brick, V(x0, y, z - 0.15), V(rx0, span.1, z + 0.15));
            }
        }

        // --- The gallery ---
        if i > 0 {
            // Stairs arrive and leave on the east side of the odd storeys and on
            // the west side of the even ones.
            let odd = i % 2 == 1;
            let stairs = -29.3;
            for (x, open) in [(wx0, !odd), (wx1, odd)] {
                let from = if open { stairs } else { wz0 };
                let n = 3;
                for k in 0..n {
                    let at = |k: i32| from + (wz1 - from) * k as f32 / n as f32;
                    l.solid(Rail, V(x - 0.03, y, at(k)), V(x + 0.03, y + 1.1, at(k + 1)));
                }
            }
            for z in [wz0, wz1] {
                l.solid(Rail, V(wx0, y, z - 0.03), V(wx1, y + 1.1, z + 0.03));
            }
        }
    }

    // --- Stairs ---
    // Four open flights at the north end of the light well, each as long as the
    // well is wide. They take turns in two lanes and in direction.
    for i in 0..4 {
        let y = if i == 0 { 0. } else { FLOOR[i] };
        let east = i % 2 == 0;
        let (x, dir) = if east { (wx0, X) } else { (wx1, X * -1.) };
        let (lane, wide) = if east { (-31.3, 1.4) } else { (-29.95, 1.3) };
        l.stairs(Grid, V(x, y, lane), dir, wide, 20, 0.25, 0.35);
    }

    // --- In the light well ---
    // Two planks that somebody laid from one side to the other, and pipes that
    // carry a person as well as water.
    l.solid(Wood, V(50.2, 10.05, -22.5), V(57.8, 10.12, -21.5));
    for (y, z) in [(7.6, -26.4), (12.4, -19.6), (17.3, -25.2)] {
        l.solid(Beam, V(wx0 - 1.8, y - 0.3, z - 0.18), V(wx1 + 1.8, y, z + 0.18));
    }
    // A dead fountain, and what was dumped around it.
    l.solid(Concrete, V(52.6, 0., -24.6), V(55.4, 0.5, -21.8));
    l.solid(Concrete, V(53.7, 0.5, -23.5), V(54.3, 1.5, -22.9));

    // --- Lofts ---
    // Half of every flat has a second level to sleep on.
    for f in flats().filter(|f| f.open && f.level > 0) {
        let [a, b, c, d] = f.area();
        let y = f.floor() + 2.55;
        let (low, high) = match f.cell / 3 {
            // The one in 3-03 is narrower: its wall was needed for something else.
            0 => (V(a + 0.15, y - 0.1, c + 0.1), V(a + if f.level == 3 { 1.7 } else { 2.1 }, y, d - 0.1)),
            1 => (V(b - 2.1, y - 0.1, c + 0.1), V(b - 0.3, y, d - 0.1)),
            2 => (V(a + 0.1, y - 0.1, c + 0.15), V(b - 0.1, y, c + 2.6)),
            _ => (V(a + 0.1, y - 0.1, d - 2.6), V(b - 0.1, y, d - 0.15)),
        };
        l.solid(Wood, low, high);
    }

    roof(l);
    equip(l);
    light(l);
}

/// The roof, the crane, and the hoist down to the market.
fn roof(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Homes;
    let [x0, x1, z0, z1] = LETHE;
    let [wx0, wx1, wz0, wz1] = WELL;
    let y = ROOF;
    let (west, north, south) = (x0 - 0.75, z0 - 0.75, z1 + 0.75);
    // Parapet, with a gap where the ledge below is worth a look.
    l.solid(Concrete, V(west, y, north), V(west + 0.3, y + 0.9, -23.));
    l.solid(Concrete, V(west, y, -20.6), V(west + 0.3, y + 0.9, south));
    l.solid(Concrete, V(west + 0.3, y, north), V(x1, y + 0.9, north + 0.3));
    l.solid(Concrete, V(west + 0.3, y, south - 0.3), V(x1, y + 0.9, south));
    for (a, b) in [
        (V(wx0 - 0.03, y, -29.3), V(wx0 + 0.03, y + 1.1, wz1)),
        (V(wx0 - 0.03, y, wz0), V(wx0 + 0.03, y + 1.1, -30.6)),
        (V(wx1 - 0.03, y, wz0), V(wx1 + 0.03, y + 1.1, wz1)),
        (V(wx0, y, wz0 - 0.03), V(wx1, y + 1.1, wz0 + 0.03)),
        (V(wx0, y, wz1 - 0.03), V(wx1, y + 1.1, wz1 + 0.03)),
    ] {
        l.solid(Rail, a, b);
    }
    // Water tanks on stilts.
    for (x, z) in [(61.4, -38.8), (52.6, -39.)] {
        l.solid(Grid, V(x - 1.6, y + 2.6, z - 1.6), V(x + 1.6, y + 2.72, z + 1.6));
        for (i, k) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            l.put(Steel, x + i * 1.4, y, z + k * 1.4, V(0.16, 2.6, 0.16));
        }
        l.put(Pipe, x, y + 2.72, z, V(2.4, 2.5, 2.4));
    }
    // The pigeon loft: a shed with a flat roof.
    l.solid(Wood, V(59.6, y + 2.5, -13.4), V(63.8, y + 2.62, -8.2));
    l.wall(Wood, X, -13.2, (59.8, 63.7), (y, y + 2.5), 0.1, c, &[]);
    l.wall(Wood, X, -8.4, (59.8, 63.7), (y, y + 2.5), 0.1, c, &[]);
    l.wall(Wood, Z, 59.8, (-13.2, -8.4), (y, y + 2.5), 0.1, c, &[gap(-11.8, 1.1, 2.1), gap_up(-9.6, 1.4, 1., 0.9)]);
    l.put(Rack, 63.3, y, -10.8, V(0.5, 1.9, 3.6));
    // Vegetables under a purple lamp.
    for z in [-14.2, -11.4, -8.6] {
        l.put(Planter, 47.2, y, z, V(4.2, 0.6, 1.1));
    }
    // Stair housing and vents: cover on the way across.
    l.put(Machine, 47., y, -40.4, V(2.6, 1.3, 1.7));
    l.put(Machine, 61.8, y, -29., V(1.8, 1.3, 3.));
    l.put(Machine, 61.8, y, -19.6, V(1.8, 1.3, 2.6));

    // --- The crane ---
    // It was going to add four storeys. A stair leads up to the arm.
    l.stairs(Grid, V(45.2, y, -27.4), Z * -1., 1., 24, 0.25, 0.3);
    l.solid(Grid, V(44.2, JIB - 0.12, -37.6), V(48.2, JIB, -34.6));
    for (x, z) in [(46.3, -37.3), (47.9, -37.3), (46.3, -35.7), (47.9, -35.7)] {
        l.solid(City, V(x - 0.09, y, z - 0.09), V(x + 0.09, 34., z + 0.09));
    }
    let [end, foot] = JIB_X;
    for k in 0..6 {
        let at = |k: i32| end + (foot - end) * k as f32 / 6.;
        l.solid(Grid, V(at(k), JIB - 0.1, JIB_Z - 0.5), V(at(k + 1), JIB, JIB_Z + 0.5));
    }
    // The cab, and the counterweights behind the mast.
    l.solid(City, V(46.7, JIB - 0.1, -34.5), V(48.1, JIB + 1.85, -33.2));
    l.solid(City, V(48.2, JIB - 0.3, -37.), V(55.6, JIB, -36.));
    l.solid(City, V(53.6, JIB - 2.2, -37.3), V(55.6, JIB - 0.3, -35.7));
    // Its hook still moves: up from the back of the market to the arm, and down.
    let block = l.solid(Lift, V(24., 0.85, -39.), V(26.2, 1., -36.65));
    l.lifts.push(self::Lift {
        block,
        stops: vec![1., JIB],
        goal: 1,
        wait: 3.,
        auto: true,
        circuit: Circuit::Street,
    });
}
/// An opening above the floor without anything in it.
fn gap_up(at: f32, w: f32, sill: f32, h: f32) -> Hole {
    Hole { at, w, sill, h, fill: Fill::Open }
}

/// Machines, doors, documents and loot.
fn equip(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Homes;
    let [_, one, two, three, ..] = FLOOR;

    // 0-01, tenant services: counter, files, and the chair for paying the rent.
    l.put(Desk, 46.9, 0.015, -29.5, V(0.7, 1.05, 2.6));
    l.device(Gadget::Ledger, LEDGER, 0, c);
    l.item(Item::Credits, 46.9, 1.065, -30.4, 0);
    l.item(Item::Note, 46.9, 1.065, -28.7, 12);
    l.cam(V(48.4, 4., -28.4), V(-0.9, -0.7, -1.), c);
    // 0-03, the noodle bar: counter below the window.
    l.put(Desk, 48.1, 0.015, -17.45, V(0.7, 1., 2.2));
    l.put(Machine, 44.6, 0.015, -20.4, V(0.8, 0.9, 1.8));
    // 0-05, the laundry. The fuses are at the back, behind the machines.
    for z in [-27.1, -26.2, -25.3, -24.4] {
        l.put(Machine, 63.3, 0.015, z, V(0.7, 0.95, 0.8));
    }
    l.device(Gadget::Breaker, V(63.6, 1.45, -22.7), 0, c);
    l.item(Item::Credits, 63.3, 0.98, -26.2, 0);

    // 1-02: a cleaner who works in the tower. Their card hangs by the door.
    l.put(Desk, 47.9, one + 0.015, -23.1, V(1.1, 0.75, 1.3));
    l.item(Item::Card, 47.8, one + 0.78, -23.3, 0);
    l.item(Item::Note, 48., one + 0.78, -22.8, 14);
    // 1-04: somebody who writes everything down.
    l.put(Desk, 62.6, one + 0.015, -28.8, V(1.6, 0.75, 0.9));
    l.item(Item::Note, 62.4, one + 0.78, -28.8, 13);
    l.item(Item::Shard, 63., one + 2.57, -33., 0);
    // 1-11: a family of five, all of them out at the moment.
    l.item(Item::Supplies, 56.6, one + 2.57, -7.2, 0);
    // 2-01: a painter.
    l.item(Item::Credits, 44.6, two + 2.57, -32.6, 0);
    // 2-06: here people pay to remember. Three couches and a shelf of cells.
    l.item(Item::Cell, 63., two + 0.02, -21.4, 0);
    l.item(Item::Cell, 63.2, two + 2.57, -17., 0);
    // 2-08: cleared out last week. What the collectors noted is still there.
    l.item(Item::Note, 54.2, two + 0.02, -40.8, 16);
    l.item(Item::Ammo, 51.8, two + 2.57, -41.2, 0);
    // 3-03: see below. 3-05: the pigeon keeper, who used to drive the crane.
    l.item(Item::Note, 60.4, three + 0.02, -26.8, 17);
    l.item(Item::Supplies, 63., three + 2.57, -27.2, 0);
    // The empty flat with no name on the bell. Somebody kept paying for it.
    l.item(Item::Note, 45., three + 2.57, -17.4, 15);
    l.item(Item::Shard, 47.9, three + 0.02, -16.9, 0);
    l.item(Item::Shard, 44.6, three + 2.57, -17., 0);

    // On the roof and in the light well.
    l.item(Item::Credits, 61.4, ROOF + 2.72, -37.4, 0);
    l.item(Item::Ammo, 62.4, ROOF, -12.4, 0);
    l.item(Item::Credits, 54., 1.5, -23.2, 0);
    l.item(Item::Credits, 56.6, 7.6, -26.4, 0);
    l.item(Item::Shard, 55., JIB, -36.5, 0);
}

fn light(l: &mut Level) {
    let c = Circuit::Homes;
    // One lamp for every flat.
    for f in flats().filter(|f| f.open) {
        let y = f.floor();
        let [a, b, z0, z1] = f.area();
        // On the side without the loft.
        let r = match f.cell / 3 {
            _ if f.level == 0 => [a, b, z0, z1],
            0 => [a + 2.1, b, z0, z1],
            1 => [a, b - 2.1, z0, z1],
            2 => [a, b, z0 + 2.6, z1],
            _ => [a, b, z0, z1 - 2.6],
        };
        let (color, power) = [
            (0xcfe6ff, 0.75), // tenant services
            (0xffa95a, 0.7),  // noodles
            (0xbfeee0, 0.55), // laundry
            (0xffc98a, 0.5),
            (0xffb060, 0.5),
            (0xffcf96, 0.45),
            (0xfff0d6, 0.65), // painter
            (0xb35cff, 0.5),  // the memory den
            (0x9fc4d8, 0.3),
            (0x7f95b0, 0.24), // 3-03
            (0xffb870, 0.5),
        ][LIVED_IN.iter().position(|k| *k == (f.level, f.cell)).unwrap()];
        l.lamps(r, (y, y + 4.6), (1, 1), color, power, 7.5, c);
        // The light may reach the whole flat, below and above the loft.
        let lamp = l.lamps.last_mut().unwrap();
        (lamp.min, lamp.max) = (V(a - 0.2, y - 0.3, z0 - 0.2), V(b + 0.2, y + 4.8, z1 + 0.2));
        if f.level == 3 && f.cell == 2 {
            lamp.flicker = 1.3;
        }
    }
    // Bulbs along the galleries, one in three of them dead.
    let bulbs = [(49.6, -31.), (49.6, -22.6), (58.4, -26.6), (58.4, -18.), (54., -33.), (54., -17.)];
    for i in 0..4 {
        let y = if i == 0 { 0. } else { FLOOR[i] };
        for (k, (x, z)) in bulbs.into_iter().enumerate() {
            let broken = (k + i * 2) % 3 == 2;
            let lamp = Lamp {
                p: V(x, y + 3.9, z),
                color: [0xffa24e, 0xffb469, 0xff8f4a][(k + i) % 3],
                reach: 7.,
                power: 0.55,
                circuit: c,
                min: V(48.5, y - 0.3, -34.),
                max: V(59.5, y + 4.7, -16.),
                form: Form::Shade,
                flicker: if (k * 3 + i * 5) % 11 == 4 { 0.6 + i as f32 } else { 0. },
            };
            if broken { &mut l.dead } else { &mut l.lamps }.push(lamp);
        }
    }
    // Everything else is a bulb or a sign out in the open. The boxes keep the
    // light of the bridge out of the house, and that of the well inside it.
    let well = (V(48.6, -0.3, -33.9), V(59.4, 24., -16.1));
    let bridge = (V(30., -0.3, -31.), V(48.8, 5., -19.));
    let roof = (V(42.8, 19.9, -43.), V(64.2, 30., -5.));
    let front = (V(30., -1., -43.), V(44., 26., -5.));
    for (x, y, z, color, reach, power, flicker, (min, max)) in [
        // Neon in the light well, one colour to a storey.
        (50.8, 3.6, -19.4, 0xff3a78, 9., 0.7, 0., well),
        (57.2, 8.6, -28.6, 0x3fd8ff, 9., 0.6, 0., well),
        (50.8, 13.4, -20., 0xffa640, 8., 0.5, 0.8, well),
        (57.2, 18.2, -19.6, 0xff3a78, 9., 0.5, 0., well),
        // Lanterns under the roof of the bridge.
        (34.6, 2.7, BRIDGE, 0xffb060, 6.5, 0.6, 0., bridge),
        (38.8, 2.7, BRIDGE, 0xff5a78, 6.5, 0.5, 0., bridge),
        (42.6, 2.7, BRIDGE, 0xffb060, 7., 0.6, 0.5, bridge),
        (46.4, 4., BRIDGE, 0xcfe6ff, 7., 0.55, 0., bridge),
        // The roof.
        (47.2, 21.9, -11.4, 0xc050ff, 6.5, 0.7, 0., roof),
        (59.4, 22.2, -10.8, 0xffb060, 6., 0.45, 0., roof),
        (56., 22.4, -36.2, 0xff4030, 7., 0.35, 0., roof),
        (44.6, 21.6, -31., 0xffa640, 6.5, 0.4, 0., roof),
        // 3-03: somebody left a lamp burning by the chessboard.
        (46.3, 16.15, -17.2, 0xff9438, 3.2, 0.5, 0.35, (V(43.8, 14.8, -22.2), V(48.8, 19.8, -16.))),
        // The name of the house, in letters two metres tall.
        (42.4, 21., -31., 0x46e0d0, 10., 0.6, 0., front),
        (42.4, 21., -15., 0x46e0d0, 10., 0.6, 0., front),
        (42.9, 6.8, -12., 0xff3a78, 9., 0.5, 0., front),
    ] {
        l.lamps.push(Lamp { p: V(x, y, z), color, reach, power, circuit: c, min, max, form: Form::Bulb, flicker });
    }
    // Sheets on the lines. They hide people from each other, and stop nobody.
    for (x, y, z, wide, tall) in [
        (52.2, 2.6, -27.6, 1.5, 1.7),
        (54.4, 2.5, -27.6, 1.3, 1.5),
        (55.9, 2.7, -20.4, 1.6, 1.8),
        (53.2, 7.4, -24.2, 1.4, 1.5),
        (55.3, 7.5, -24.2, 1.6, 1.7),
        (52.4, 12.5, -27.8, 1.6, 1.6),
        (55.4, 12.4, -23.6, 1.3, 1.4),
        (53.4, 17.6, -22.6, 1.5, 1.7),
        (51.2, 22.3, -10.2, 1.6, 1.8),
        (53.1, 22.3, -10.2, 1.4, 1.6),
        (55., 22.3, -10.2, 1.7, 1.8),
        (52., 22.2, -13., 1.7, 1.7),
        (54.2, 22.2, -13., 1.6, 1.8),
    ] {
        l.sheets.push(Block { p: V(x, y - tall * 0.5, z), h: V(wide, tall, 0.04) * 0.5, kind: Kind::Body });
    }
}

/// Who lives here, and who collects.
pub fn people(l: &mut Level) {
    use Act::*;
    use Role::*;
    let [_, one, two, three, ..] = FLOOR;
    let mut add = |role, look, route: Vec<Post>| l.cast.push(Spawn { role, look, route });

    // --- The collectors ---
    add(Guard, Look::Guard, vec![
        post(47.6, 0., -30.4, 1., 0., 20., Work),
        post(49.6, 0., -29., 1., 0.4, 12., Idle),
    ]);
    add(Guard, Look::Guard, vec![
        post(49.6, one, -20., 1., 0., 6., Alert),
        post(58.4, one, -18., -1., 0., 5., Idle),
        post(58.4, two, -19., -1., 0., 7., Alert),
        post(49.6, two, -26.4, 1., 0., 6., Idle),
    ]);
    add(Enforcer, Look::Enforcer, vec![
        post(56.4, 0., -25.6, -1., 0., 14., Idle),
        post(51.6, 0., -20.4, -0.4, -1., 9., Alert),
    ]);
    add(Guard, Look::Guard, vec![
        post(58.4, three, -24., -1., 0., 8., Idle),
        post(54., three, -17.1, 0., -1., 6., Alert),
        post(49.6, three, -26., 1., 0., 6., Idle),
    ]);
    add(Marksman, Look::Marksman, vec![
        post(44.4, ROOF, -21.8, -1., 0., 14., Alert),
        post(45.6, ROOF, -17.2, -1., 0.4, 9., Alert),
    ]);
    add(Drone, Look::Guard, vec![
        post(40., 24.2, -14., -1., 0., 3., Idle),
        post(54., 24.6, -15., 0., -1., 3., Idle),
        post(58., 24.4, -35., -1., 0., 3., Idle),
        post(40., 24.8, -31., -1., 0., 3., Idle),
    ]);

    // --- The tenants ---
    let mut n = 40u8;
    let mut home = |look: Option<Look>, x: f32, y: f32, z: f32, fx: f32, fz: f32, act: Act| {
        n += 1;
        add(Civilian, look.unwrap_or(Look::Civilian(n)), vec![post(x, y, z, fx, fz, 90., act)]);
    };
    // On the bridge.
    home(Some(Look::Worker(11)), 35.4, 0., -26.2, 0.6, 0.8, Work);
    home(None, 36.6, 0., -24.8, -0.8, -1., Talk);
    home(None, 41.4, 0., -23.5, 0.3, 1., Idle);
    // In front of the counter, and behind it.
    home(None, 45.4, 0.02, -31.5, 1., -0.2, Sit);
    home(Some(Look::Worker(12)), 47., 0.02, -17.6, 1., 0., Work);
    home(None, 49.95, 0., -18.6, -1., 0.2, Sit);
    home(None, 49.8, 0., -16.8, -1., -0.2, Idle);
    // The laundry.
    home(None, 62.2, 0.02, -25.4, 1., 0., Work);
    home(None, 60.5, 0.02, -24.7, 0.5, -1., Sit);
    // Two neighbours by the railing, one storey up.
    home(None, 53.2, one, -17.3, 0.5, -1., Talk);
    home(None, 54.2, one, -17.2, -0.7, -1., Idle);
    // Who writes everything down.
    home(None, 61.4, one + 0.02, -29.9, 0.3, 1., Work);
    // The painter, in front of the picture.
    home(Some(Look::Worker(13)), 47., two + 0.02, -31.6, -0.3, -1., Work);
    // The den: one sells, one is trying to remember.
    home(None, 62.3, two + 0.02, -17.3, 1., 0.2, Sit);
    home(None, 61.4, two + 0.02, -18.9, 1., 0.3, Talk);
    // The pigeon keeper.
    home(Some(Look::Worker(14)), 61.6, ROOF, -10.8, 1., 0., Work);
}

/// Furniture and rubbish. See clutter.rs for how the lists work.
pub fn furnish(l: &mut Level) {
    use crate::clutter::{put, Piece::*};
    const S: f32 = 0.;
    const E: f32 = 90.;
    const N: f32 = 180.;
    const W: f32 = -90.;
    let [_, one, two, three, ..] = FLOOR;
    // The bridge and the gateway.
    put(l, 0., &[
        (Bag, 42.8, -26.6, 20.), (Bag, 42.0, -26.7, 80.), (Empties, 34.0, -26.5, 176.), (Crate, 38.4, -26.6, 88.),
        (Crate, 38.4, -26.6, 80.), (Propane, 35.1, -26.8, 0.), (Tyre, 32.4, -23.3, 70.),
        (SellMemory, 46.2, -27.6, S), (Recall, 47.2, -27.6, S), (Curfew, 45.2, -27.6, S), (TagKept, 46.4, -22.4, N),
        (Can, 44.8, -22.7, N), (Bag, 45.6, -22.7, 60.),
    ]);
    // On the counter of the bridge.
    put(l, 0., &[(Candles, 36.2, -26.55, 0.), (Vase, 36.25, -26.15, 0.), (Photo, 36.75, -26.2, 10.), (Horse, 38.2, -26.5, 200.)]);
    // The bottom of the light well.
    put(l, 0., &[
        (Can, 57., -19.1, W), (Can, 57., -19.9, -80.), (Bag, 56.9, -20.8, 30.), (Bag, 56.1, -21.1, 130.),
        (Bag, 56.9, -21.6, 200.), (Tyre, 51.3, -28.6, 0.), (Monobloc, 51.2, -24.4, 80.),
        (Monobloc, 51.4, -22.9, 120.), (Television, 51., -27.2, 70.), (Wheelchair, 55.9, -28., 200.),
        (Handtruck, 49.2, -27.4, 40.), (TagUp, 54.4, -33.4, S), (LostCat, 50., -33.4, S), (Missing, 57.1, -33.4, S), (Payphone, 55.9, -33.4, S), (Boombox, 51.0, -25.2, 80.),
        (ForgetMore, 51.4, -16.6, N), (TagWho, 57.4, -16.6, N), (Utility, 59., -31.4, W), (Utility, 59., -30.7, W),
        (Chest, 58.9, -17., W), (Cart, 51.8, -26.2, 20.),
    ]);
    // Tenant services.
    put(l, 0., &[
        (Barber, 45.3, -30.3, 60.), (Laptop, 46.9, -29.5, E), (Papers, 46.95, -30.2, 80.), (Screen, 44.8, -32.9, 45.),
        (Cabinet, 48.2, -28.7, W), (Drawers, 46.6, -33.2, S), (Consent, 47.8, -33.5, S), (WeKeep, 44.4, -28.9, E),
        (Meter, 46.95, -30.75, 20.), (Potplant, 44.7, -28.6, 0.),
    ]);
    // Noodles.
    put(l, 0., &[
        (Kettle, 44.6, -20.9, E), (Register, 48.1, -19.4, W), (Cooker, 44.6, -19.8, E), (Thermos, 48.1, -17.9, 0.), (Shelves, 46.4, -16.7, N), (Crate, 45., -17., 10.),
        (Crate, 45., -17., 20.), (Carton, 45.9, -21.4, 0.), (Propane, 44.6, -21.6, 0.), (Stool, 49.3, -18.6, 0.),
        (Barstool, 49.45, -17.9, W), (Barstool, 49.5, -19.5, 30.), (Clock, 44.4, -17.1, E),
    ]);
    // Laundry.
    put(l, 0., &[
        (Crate, 61.8, -27.4, 0.), (Crate, 61.8, -27.4, 9.), (Carton, 60.9, -22.5, 90.), (Spray, 63.3, -25.3, 30.), (Monobloc, 60., -24.9, 80.),
        (Wetfloor, 61.6, -24.6, 40.), (Missing, 61.4, -27.6, S),
    ]);
    // 1-02, the cleaner.
    put(l, one, &[
        (Bookshelf, 44.7, -27.2, E), (Sofa, 46.6, -27.4, S), (RugGrey, 46.6, -25.2, 90.), (Table, 46.4, -25.4, 90.), (Food, 46.8, -25.4, 40.), (Cooker, 44.6, -26.0, E), (Cassette, 44.45, -22.75, E),
        (Thermos, 46.4, -25.4, 0.), (Crt, 44.5, -23., E), (Sidetable, 44.5, -23., E), (Boots, 48.2, -25.1, W),
        (Wetfloor, 45.7, -22.5, 200.), (Crate, 46.4, -22.5, 90.), (Crate, 46.4, -22.5, 99.), (Employee, 44.4, -22.7, E),
    ]);
    // 1-04, notes everywhere.
    put(l, one, &[
        (Notebook, 62.9, -28.8, 170.), (Papers, 61.9, -28.7, 10.), (Papers, 60.3, -30.6, 40.), (Papers, 60.9, -31.6, 100.),
        (Papers, 61.3, -32.4, 160.), (Cat, 63.3, -29.9, W), (Cassette, 62.2, -28.7, 190.), (Cabinet, 61.3, -33.3, S), (Photo, 61.3, -33.35, 10.),
        (Armchair, 62.6, -31.9, -60.), (Lamp, 62.95, -28.8, 90.), (LostCat, 62.4, -33.5, S), (Missing, 63.1, -33.5, S),
        (Clock, 60.9, -28.4, N),
    ]);
    // 1-11, the family.
    put(l, one, &[
        (RugRed, 54., -13.4, 0.), (Table, 54., -13.4, 0.), (Dining, 53., -13.4, E), (Dining, 55., -13.4, W),
        (Dining, 54., -12.3, N), (Dining, 54., -14.5, S), (Kettle, 54., -13.2, 30.), (Food, 53.7, -13.5, 70.), (Cooker, 51.6, -14.6, E), (Boombox, 56.8, -13.8, W), (Duck, 52., -10., 40.),
        (Horse, 56.6, -11., 200.), (Crt, 56.9, -14.6, W), (Commode, 51.6, -11.2, E), (Bookshelf, 56.9, -9.4, W),
        (Photo, 51.6, -11.2, E), (Bag, 51.7, -7.0, 20.), (Suitcase, 52.6, -6.6, 0.), (SuitcaseB, 53.5, -6.6, 5.),
        (Chest, 55.4, -6.6, N), (LiveTwice, 51.4, -13.4, E),
    ]);
    // 2-01, the painter. Every picture shows the same face, from memory.
    put(l, two, &[
        (Rembrandt, 45.6, -33.4, S), (Portrait, 47., -33.4, S), (Vanitas, 44.4, -33.0, E), (Portrait, 48.4, -30.6, W),
        (Stool, 46.4, -31.4, 0.), (Spray, 46.4, -31.4, 20.), (Crate, 48.1, -29.6, 0.),
        (Bust, 44.7, -29., E), (Folding, 44.9, -32.4, 60.), (Drawers, 45.7, -28.4, N), (RugGrey, 46.3, -30.6, 88.),
    ]);
    // 2-06, the den.
    put(l, two, &[
        (Lounge, 61.5, -21.1, 30.), (Lounge, 62.9, -20.6, -20.), (Lounge, 62.9, -18.3, -110.), (Sidetable, 62.1, -19.4, S),
        (Candles, 62.1, -19.4, 0.), (Dartboard, 60.8, -21.6, S), (Gasmask, 62.9, -16.8, 200.), (LiveTwice, 62.4, -21.6, S), (Rack, 60., -16.8, N),
        (Recall, 63.5, -19., W),
    ]);
    // 2-08, repossessed: only what nobody wanted.
    put(l, two, &[
        (Carton, 52.2, -40.8, 10.), (Carton, 52.9, -41.1, -8.), (Carton, 52.4, -40.9, 30.), (Mirror, 57.1, -37.6, W),
        (Papers, 54.6, -38.4, 60.), (Bag, 56.6, -41.2, 0.), (Mousetrap, 56.6, -35.4, 20.), (WeKeep, 53.8, -34.4, N),
        (Horse, 55.6, -40.9, 160.), (Cooker, 51.7, -38.6, E), (Picture, 51.4, -36.8, E),
    ]);
    // 3-05, the pigeon keeper.
    put(l, three, &[
        (Armchair, 60.3, -23.9, 120.), (Bookshelf, 60.6, -22.6, N), (Doormat, 60.8, -25.7, 90.), (Toolbox, 63.2, -23., 20.),
        (Chest, 62.6, -27.4, S), (Microwave, 62.7, -27.5, S), (Crate, 61.5, -27.6, 10.), (Boots, 61.7, -22.5, N), (Sofa, 63.1, -25.3, W),
        (Landscape, 62.4, -27.8, S),
    ]);
    // 3-03. Nothing here has been touched for six years.
    put(l, three, &[
        (Table, 46.6, -17.2, 90.), (Chess, 46.7, -17.2, 20.), (Candles, 46.1, -17.15, 0.), (Stool, 47.6, -17.9, 0.), (Mirror, 44.4, -17.2, E),
        (Boots, 48.3, -19.6, 0.), (Gasmask, 44.8, -21.4, 40.), (TagNull, 47.15, -16.6, N), (Papers, 46.4, -20., 30.), (Cassette, 46.9, -17.35, 160.), (Books, 48.3, -19.0, W), (Cooker, 48.3, -18.4, W),
        (Suitcase, 45.0, -21.7, S), (Bookshelf, 46.5, -21.5, S),
    ]);
    // On the lofts.
    for (y, list) in [
        (one, &[(Blanket, 45.1, -26.9, 0.), (Pillows, 45.1, -27.6, 0.), (Alarm, 44.5, -25.4, E), (Suitcase, 44.6, -23., E)][..]),
        (one, &[(Blanket, 62.8, -29.6, 0.), (Papers, 62.6, -31.4, 20.), (Binder, 62.8, -32.2, 60.)][..]),
        (one, &[(Blanket, 51.9, -7.5, 0.), (Blanket, 53.4, -7.5, 0.), (Blanket, 54.9, -7.5, 0.), (Shark, 53.4, -8.2, 160.)][..]),
        (two, &[(Blanket, 45.1, -29.4, 0.), (Quill, 44.4, -31., E)][..]),
        (two, &[(Pillows, 62.8, -20.8, 0.), (Pillows, 62.8, -19.6, 90.), (Candles, 63.2, -18.4, 0.)][..]),
        (three, &[(Blanket, 62.8, -23.2, 0.), (Crate, 62.6, -26., 0.), (Crate, 62.6, -26., 14.)][..]),
        (three, &[(Blanket, 45.1, -21., 0.), (Candles, 45.7, -17.2, 0.), (Photo, 45.4, -16.9, 200.)][..]),
    ] {
        put(l, y + 2.55, list);
    }
    // The galleries: doormats' worth of everybody's life.
    for (y, list) in [
        (one, &[
            (Can, 49.1, -21.4, E), (Bag, 49.1, -20.7, 30.), (Suitcase, 59., -20.2, W), (Potplant, 50., -33.2, 0.),
            (Monobloc, 52.6, -33.2, 10.), (Daybed, 55.4, -33.2, S), (Tyre, 58.9, -25.2, 80.), (Curfew, 48.9, -20.6, E), (Extinguisher, 59., -21.4, W),
        ][..]),
        (two, &[
            (Crate, 49.1, -22.6, 80.), (Crate, 49.1, -22.6, 95.), (Jerrycan, 56.4, -33.4, 0.), (Handtruck, 53.4, -33.1, 170.),
            (Wheelchair, 55.6, -16.9, 100.), (Remembers, 59.1, -26.6, W), (Bag, 58.9, -24.4, 0.), (Ladder, 49.2, -29.4, 85.), (Potplant, 58.75, -29.2, 30.),
        ][..]),
        (three, &[
            (Cabinet, 49.05, -24.8, E), (Boots, 49.2, -23.2, E), (Can, 51.6, -33.3, S), (Carton, 56.4, -33.3, 5.),
            (Carton, 56.4, -33.3, 22.), (TagEye, 54.6, -33.4, S), (Bag, 58.9, -29.8, 60.),
        ][..]),
    ] {
        put(l, y, list);
    }
    // The roof.
    put(l, ROOF, &[
        (Monobloc, 45.2, -23.4, 260.), (Crate, 44.6, -24.4, 0.), (Thermos, 44.6, -24.4, 0.), (Monobloc, 57.6, -11.8, 40.),
        (Monobloc, 58.2, -13.4, 150.), (Propane, 58.9, -8.4, 0.), (Cement, 51., -38.6, 90.), (Cement, 51., -38.1, 86.),
        (Cement, 51., -38.4, 95.), (Barrier, 57.8, -34.4, 80.), (Crate, 49.6, -8., 0.), (Crate, 49.6, -8., 9.), (Bag, 44.2, -7.4, 0.),
        (Toolcart, 49.4, -38.2, 80.), (Tyre, 63., -34., 0.), (Tyre, 63., -34., 30.), (Television, 59.2, -23.6, W),
        (Sofa, 61.2, -23.6, W), (Boombox, 60.0, -24.95, -50.), (Picnic, 54.6, -11.8, 20.), (Crate, 60., -25., 10.), (Jerrycan, 49., -34.6, 0.), (Broadleaf, 63.2, -15., 0.),
    ]);
    put(l, one, &[(Aircon, 43.7, -31., W), (Aircon, 43.7, -13.2, W), (Aircon, 43.7, -36.4, W)]);
    put(l, two, &[(Aircon, 43.7, -26.2, W), (Aircon, 43.7, -9.4, W)]);
    put(l, three, &[(Aircon, 43.7, -30.2, W), (Aircon, 43.7, -38.6, W), (Aircon, 43.7, -11.6, W)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flat_can_be_walked_to_from_the_market() {
        let l = level();
        let near = |p: V| {
            let nodes = l.nav.nodes.iter().filter(|n| (n.1 - p.1).abs() < 0.3);
            *nodes.min_by(|a, b| (**a - p).len().total_cmp(&(**b - p).len())).unwrap()
        };
        let start = near(V(26., 0., -20.));
        for f in flats().filter(|f| f.open) {
            let [a, b, c, d] = f.area();
            let middle = V((a + b) * 0.5, f.floor(), (c + d) * 0.5);
            let at = near(middle);
            assert!((at - middle).len() < 2.6, "nowhere to stand in {}", f.number());
            assert!(l.nav.connected(start, at), "no way to {}", f.number());
            assert!((f.door() + f.out() * 0.5 - near(f.door() + f.out())).len() < 2., "{}", f.number());
        }
        // The roof, the top of the crane, and the end of its arm.
        for p in [V(54., ROOF, -14.), V(45., JIB, -36.), V(23., JIB, JIB_Z)] {
            assert!((near(p) - p).len() < 1.6 && l.nav.connected(start, near(p)), "{p:?}");
        }
        // From there it is one Glitch to the scaffolding, and one back.
        let jump = V(JIB_X[0], JIB, JIB_Z) - V(20.4, 22.5, -38.6);
        assert!(jump.len() < 5.);
    }
}

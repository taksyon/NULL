//! The buildings between the approach and the west alley: x -21 to -5.5, z -18 to 18.
//!
//! Meridian Cooling and Pump Works keeps the servers of the tower cold, day and night,
//! and some of the people who work here have stopped going home.
//!
//! ```text
//!    west alley                                      street
//!      x -20.6      -15.5 -13.6        -8.2  -6.5
//!  z -17  +------------+---------------+-----+      stairs up along the north wall
//!         |  loading   |               |     |
//!  -10.9  <= dock      +---------------+-----+      from the dock to the street:
//!         |            |  way through        =>     doors on both sides
//!   -8.6  +------------+---------------+-----+
//!         |  closed                    |     |      upstairs: workers' rooms
//!     -4  +----------------------------+-----+
//!        <=   Valve Lane, open to the sky     =>     two footbridges above it
//!   -1.2  +----------------------------+-----+
//!         |  pump hall, two storeys    |     |      upstairs: control room, gantry
//!        <=                                  =>
//!     10  +------------+---------------+-----+
//!        <= wash room  |  canteen            =>     its roof is a terrace
//!     17  +------------+---------------------+
//!             stairs up along the south wall
//! ```
//! Four ways lead through at street level. One storey up, at 4 m, a gallery runs along
//! the street from the terrace to the stairs in the north, with a second one on the
//! alley side, so that everything is part of a loop. The roofs at 4, 8, 12, 16 and 20 m
//! are the steps of the old way up with Glitch.
//!
//! This file says what is solid, who works here and where things are. westfront.rs
//! draws the details.
use super::*;

/// Outline of the works.
pub const WORKS: Rect = [-20.6, -6.5, -17., 17.];
/// Walking height of the gallery and the rooms along it, and of the roofs above them.
pub const DECK_UP: f32 = 4.;
pub const ROOF: f32 = 8.;
/// North of this the works lean against the terrace of the tower: no gap is left.
pub const LEAN: f32 = -11.;
/// Side of that terrace.
pub const LEAN_X: f32 = -5.5;
/// Thickness of floors.
const SLAB: f32 = 0.3;
/// The wall behind the gallery on the street side, and that on the alley side.
pub const BACK: f32 = -8.2;
pub const BACK_WEST: f32 = -18.9;
/// North and south side of the lane, of the pump hall and of the canteen.
pub const LANE: (f32, f32) = (-4., -1.2);
pub const HALL: (f32, f32) = (-1.2, 10.);
/// The covered way from the dock to the street, and the open hallway above it.
pub const CUT: (f32, f32) = (-10.9, -8.6);
pub const HALLWAY: (f32, f32) = (-11.7, -10.);

/// Is this point in, on or right in front of the works?
pub fn inside(p: V) -> bool {
    p.0 > -21.4 && p.0 < -6. && p.2 > -18.7 && p.2 < 18.7 && p.1 > -0.5
}

/// Heights of the storeys: from floor to ceiling.
const GROUND: (f32, f32) = (0., DECK_UP - SLAB);
const UPPER: (f32, f32) = (DECK_UP, ROOF - SLAB);

pub fn build(l: &mut Level) {
    zones(l);
    floors(l);
    canteen(l);
    pump_hall(l);
    lane(l);
    lodge(l);
    towers(l);
    gallery(l);
    machines(l);
    loot(l);
    light(l);
}

/// The first zone that holds a point counts, so the rooms come before the street.
fn zones(l: &mut Level) {
    let [w, e, n, s] = WORKS;
    let (low, high) = ((-0.3, 3.9), (3.9, 7.9));
    let mut rooms = Level::default();
    rooms.zone("CONTROL ROOM", [-13.6, BACK, HALL.0, 3.], high, 0.2, 0.05);
    rooms.zone("PUMP HALL", [w, e, HALL.0, HALL.1], low, 0.75, 0.08);
    rooms.zone("PUMP HALL", [w, BACK, HALL.0, HALL.1], high, 0.75, 0.08);
    rooms.zone("WORKS CANTEEN", [w, e, HALL.1, s], low, 0.3, 0.05);
    rooms.zone("LOADING DOCK", [w, e, n, LANE.0], low, 0.55, 0.12);
    rooms.zone("WORKERS' ROOMS", [-13.5, BACK, -7., LANE.0], high, 0.12, 0.05);
    rooms.zone("WORKERS' ROOMS", [-13.5, BACK, -14.5, HALLWAY.0], high, 0.12, 0.05);
    rooms.zone("WORKERS' ROOMS", [BACK_WEST, BACK, HALLWAY.0, HALLWAY.1], high, 0.45, 0.35);
    rooms.zone("VALVE LANE", [w, e, LANE.0, LANE.1], (-0.3, 3.9), 0.6, 1.);
    l.zones.splice(0..0, rooms.zones);
}

/// What people walk on inside. Outside it is the street.
fn floors(l: &mut Level) {
    let [w, e, n, s] = WORKS;
    let edge = 0.02;
    for (kind, r) in [
        (Kind::Tile, [w + edge, e - edge, HALL.1 - 0.15, s - 0.1]),
        (Kind::Concrete, [w + edge, e - edge, HALL.0 + edge, HALL.1 - 0.15]),
        (Kind::Concrete, [w + edge, -13.6, n + 0.1, -7.4]),
        (Kind::Concrete, [-13.6, e - edge, CUT.0, CUT.1]),
    ] {
        l.slab(kind, r, 0.015, 0.015, &[]);
    }
}

/// One storey with a terrace on top. In at the street, out at the alley.
fn canteen(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Street;
    let [w, e, _, s] = WORKS;
    let n = HALL.1;
    l.wall(Brick, X, s - 0.15, (w, e), GROUND, 0.3, c, &[window(-11.1, 1.8, 1., 1.4)]);
    l.wall(Brick, Z, e - 0.15, (n, s - 0.3), GROUND, 0.3, c, &[gap(12.3, 1.8, 2.5)]);
    l.wall(Brick, Z, w + 0.15, (n, s - 0.3), GROUND, 0.3, c, &[gap(12.7, 1.7, 2.5)]);
    // Between the canteen and the wash room.
    l.wall(Tile, Z, -15.4, (n, s - 0.3), GROUND, 0.2, c, &[gap(12.5, 1.8, 2.5)]);
    l.slab(Concrete, [w, e, n, s], DECK_UP, SLAB, &[]);
    // A shelf for lost property above the lockers. Nobody has been up there for years.
    l.solid(Wood, V(w + 0.3, 2.35, 14.4), V(-15.5, 2.45, s - 0.3));
    l.put(Steel, -18., 0., 14.46, V(0.1, 2.35, 0.1));
    // The duct along the wall to the pump hall is warm, and just wide enough.
    l.solid(Duct, V(-15.3, 2.13, n), V(-9.2, 2.55, n + 1.));
    // Counter, stove and tables. westfront.rs draws them.
    for (a, b) in canteen_fittings() {
        l.solid(Fitting, a, b);
    }
}
/// What stands in the canteen and the wash room, as lowest and highest corners.
pub fn canteen_fittings() -> [(V, V); 8] {
    [
        (V(-15.3, 0., 14.), V(-12.7, 1.05, 14.5)),
        (V(-14.9, 0., 16.1), V(-13.1, 0.9, 16.7)),
        // Three tables.
        (V(-11.5, 0., 14.2), V(-10.7, 0.76, 16.2)),
        (V(-9.3, 0., 14.6), V(-8.5, 0.76, 16.4)),
        (V(-7.35, 0., 14.1), V(-6.8, 0.98, 16.3)),
        // Wash trough, and two rows of lockers below the shelf.
        (V(-19.9, 0., 10.), V(-16.6, 0.92, 10.55)),
        (V(-20.3, 0., 16.15), V(-15.9, 1.95, 16.7)),
        (V(-18.5, 0., 14.9), V(-16.8, 0.45, 15.3)),
    ]
}

/// Two storeys high, with a gantry, and with the control room in one corner.
fn pump_hall(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Street;
    let [w, e, ..] = WORKS;
    let (n, s) = HALL;
    let (floor, top) = UPPER;
    // --- Street level ---
    l.wall(Brick, Z, e - 0.15, (n, s), GROUND, 0.3, c, &[gap(5.4, 3., 3.), window(1.5, 1.6, 1.5, 1.2)]);
    l.wall(Brick, Z, w + 0.15, (n, s), (0., top), 0.3, c, &[
        gap(5.6, 3., 3.),
        window(1.4, 1.6, 1.5, 1.2),
        window(3.2, 1.8, 4.6, 2.),
        window(5.9, 1.8, 4.6, 2.),
    ]);
    // Towards the canteen, and one storey up onto its roof.
    l.wall(Brick, X, s - 0.15, (w, e - 0.3), GROUND, 0.3, c, &[gap(-7.8, 1.4, 2.5)]);
    l.slab(Brick, [w, e, s - 0.3, s], DECK_UP, SLAB, &[]);
    l.wall(Brick, X, s - 0.15, (w, BACK), UPPER, 0.3, c, &[gap(-14.8, 1.5, 2.5), window(-10.6, 2.6, 0.9, 1.6)]);
    // Towards the lane. The upper door leads onto the footbridge.
    l.wall(Brick, X, n + 0.15, (w, e), GROUND, 0.3, c, &[gap(-15.4, 1.6, 2.5)]);
    l.slab(Brick, [w, -8.5, n, n + 0.3], DECK_UP, SLAB, &[]);
    l.wall(Brick, X, n + 0.15, (w, BACK), UPPER, 0.3, c, &[gap(-19.7, 1.4, 2.5), window(-11., 2., 1., 1.4)]);
    // Behind the gallery.
    l.wall(Panel, Z, BACK - 0.15, (n + 0.3, s - 0.3), (floor, top), 0.3, c, &[
        gap(0.1, 1.5, 2.5),
        window(2., 1.1, 1., 1.4),
        window(5.2, 2.6, 1., 1.6),
        window(8.1, 1.6, 1., 0.75),
    ]);

    // --- Control room ---
    l.slab(Concrete, [-13.6, -8.5, n + 0.3, 3.], DECK_UP, SLAB, &[]);
    l.wall(Panel, X, 2.9, (-13.6, -8.5), UPPER, 0.2, c, &[window(-11.2, 3.4, 0.9, 1.5)]);
    l.wall(Panel, Z, -13.5, (n + 0.3, 2.8), UPPER, 0.2, c, &[gap(0.3, 1.4, 2.4)]);

    // --- Gantry ---
    l.solid(Grid, V(w + 0.3, DECK_UP - 0.1, n + 0.3), V(-13.6, DECK_UP, 1.1));
    l.solid(Grid, V(-15.5, DECK_UP - 0.1, 1.1), V(-13.8, DECK_UP, s - 0.3));
    l.stairs(Grid, V(-9., 0., 9.), X * -1., 1.3, 16, 0.25, 0.3);
    l.banister(V(-9., 0., 9.), X * -1., Z * -1., 1.3, 16, 0.25, 0.3);
    for (a, b) in [
        (V(w + 0.3, 0., 1.07), V(-15.5, 0., 1.13)),
        (V(-15.53, 0., 1.1), V(-15.47, 0., s - 0.3)),
        (V(-13.83, 0., 3.), V(-13.77, 0., 8.3)),
    ] {
        l.solid(Rail, a + Y * DECK_UP, b + Y * (DECK_UP + 1.1));
    }
    for (x, z) in [(-15.4, 3.4), (-13.9, 3.4), (-15.4, 7.7), (-13.9, 7.7)] {
        l.put(Steel, x, 0., z, V(0.16, DECK_UP - 0.1, 0.16));
    }

    // --- Roof ---
    // Panes above the gantry: whoever drops through them lands on it.
    let skylight = [-15.7, -13.6, 5.4, 7.6];
    l.slab(Concrete, [w, BACK, 3., s], ROOF, SLAB, &[skylight]);
    l.slab(Concrete, [w, -13.5, n, 3.], ROOF, SLAB, &[]);
    l.slab(Concrete, [-13.5, BACK, n, 3.], ROOF, SLAB, &[]);
    let [a, b, z0, z1] = skylight;
    for k in 0..2 {
        let z = |k: i32| z0 + (z1 - z0) * k as f32 / 2.;
        l.solid(Glass, V(a, ROOF - 0.15, z(k)), V(b, ROOF - 0.07, z(k + 1)));
    }

    // --- Pumps and the big pipes ---
    for (a, b) in pumps() {
        l.solid(Fitting, a, b);
    }
    for (a, b) in mains() {
        l.solid(Pipe, a, b);
    }
}
/// Outline of every pump.
pub fn pumps() -> [(V, V); 3] {
    [
        (V(-12.6, 0., 0.9), V(-9.4, 1.75, 2.7)),
        (V(-19.8, 0., 1.4), V(-16.8, 1.75, 3.1)),
        (V(-19.8, 0., 7.7), V(-16.8, 1.75, 9.3)),
    ]
}
/// The pipes that are thick enough to walk on or to hide behind.
pub fn mains() -> [(V, V); 5] {
    let w = WORKS[0] + 0.3;
    [
        // Below the roof, from wall to wall: a good place to look down from.
        (V(w, 5.9, 7.6), V(BACK - 0.3, 6.5, 8.2)),
        // Down to the pumps.
        (V(-18.6, 1.75, 7.6), V(-18., 5.9, 8.2)),
        (V(-18.6, 1.75, 1.9), V(-18., 3.9, 2.5)),
        (V(-11.3, 1.75, 1.5), V(-10.7, 3.7, 2.1)),
        // Along the wall to the alley.
        (V(w, 2.9, 7.4), V(w + 0.5, 3.4, 9.7)),
    ]
}

/// Where steam escapes a little, all the time: the place, the direction, and how many
/// metres it gets. Drawn by plumes.rs. Nobody can hide in it.
pub const LEAKS: [(V, V, f32); 10] = [
    // By the red valves in the pump hall, and from the flange of a pump.
    (V(-17.6, 2.32, -0.62), V(0.35, 0.1, 0.93), 1.),
    (V(-17.95, 1.72, 7.6), V(0.7, 0.25, -0.67), 0.8),
    // Standpipes in Valve Lane.
    (V(-10.5, 1.55, -3.72), V(-0.25, 0.2, 0.95), 0.9),
    (V(-14.9, 3.2, -3.7), V(0.2, -0.45, 0.87), 0.7),
    // The big pot in the kitchen.
    (V(-14.05, 1.3, 16.35), Y, 0.6),
    // Long Night Noodles: the pots under the hood, the kitchen behind it, and somebody's bowl.
    (V(10.02, 1.26, 16.40), Y, 0.8),
    (V(10.72, 1.22, 16.42), Y, 0.55),
    (V(10.36, 1.10, 15.2), Y, 0.28),
    (V(15.4, 1.2, 14.0), Y, 0.8),
    (V(12.6, 0.82, 11.92), Y, 0.25),
];
/// What can be heard in the works, and how loud (listen.rs).
pub fn hums() -> Vec<(V, audio::Hum, f32)> {
    use audio::Hum::*;
    let mut out = Vec::new();
    for (low, high) in pumps() {
        let p = (low + high) * 0.5;
        out.push((p, Transformer, 0.55));
        out.push((p + Y * 0.3, Fan, 0.5));
    }
    for (p, _, long) in &LEAKS[..4] {
        out.push((*p, Steam, 0.16 * long));
    }
    out.extend([
        // The hood above the stove, the taps in the wash room, the board upstairs.
        (V(-14., 2.4, 16.4), Fan, 0.28),
        (V(-18.2, 0.9, 10.4), Water, 0.22),
        (V(-11.2, DECK_UP + 2.9, 2.6), Neon, 0.3),
        // The quiet rooms: the fuse box behind the warning in the way through, a gutter that
        // drips into the gate of the dock, and what the keeper has on the stove.
        (V(-11., 1.6, -10.7), Transformer, 0.22),
        (V(-19.9, 0.2, -12.2), Water, 0.13),
        (V(-10.7, DECK_UP + 0.9, -6.5), Steam, 0.07),
        // Machines on walls and roofs.
        (V(-7., 4.8, 7.), Fan, 0.25),
        (V(-8., 4.8, -11.), Fan, 0.5),
    ]);
    out
}

/// Valve Lane: open to the sky, with two footbridges and a bridge for pipes.
fn lane(l: &mut Level) {
    use Kind::*;
    let (n, s) = LANE;
    // The footbridges are the gallery itself, see below. High above them runs a grate
    // beside the coolant lines: the step from the roof at 12 m to the one at 16 m.
    l.solid(Grid, V(-12.6, 11.88, n), V(-11.4, 12., s));
    l.solid(Rail, V(-11.43, 12., n), V(-11.37, 13.1, s));
}

/// The dock with the way through at street level, and the workers' rooms above.
fn lodge(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Street;
    let [w, e, n, _] = WORKS;
    let s = LANE.0;
    // --- Street level ---
    l.wall(Brick, Z, w + 0.15, (n, -7.4), GROUND, 0.3, c, &[gap(-12.4, 3.6, 2.8)]);
    l.wall(Brick, X, n + 0.15, (w + 0.3, -13.6), GROUND, 0.3, c, &[]);
    // Closed for good, or never open to people like you: solid.
    for (a, b) in [
        (V(w, 0., -7.4), V(-13.6, GROUND.1, s)),
        (V(-13.6, 0., CUT.1), V(e, GROUND.1, s)),
        (V(-13.6, 0., n), V(e, GROUND.1, CUT.0)),
        (V(e, 0., n), V(LEAN_X, GROUND.1, LEAN)),
    ] {
        l.solid(Brick, a, b);
    }
    // Lintels at both ends of the way through.
    for x in [-13.6, e - 0.4] {
        l.solid(Brick, V(x, 2.8, CUT.0), V(x + 0.4, GROUND.1, CUT.1));
    }
    // A container that never left. There is room between it and the ceiling.
    l.solid(Fitting, V(w + 0.35, 0., -9.6), V(-16.2, 2.35, -7.5));

    // --- Upstairs ---
    l.slab(Concrete, [w, e, n, s], DECK_UP, SLAB, &[]);
    l.slab(Concrete, [e, LEAN_X, n, LEAN], DECK_UP, SLAB, &[]);
    let shut = |l: &mut Level, r: Rect| {
        l.solid(Panel, V(r[0], UPPER.0, r[2]), V(r[1], UPPER.1, r[3]));
    };
    shut(l, [BACK_WEST, -13.4, HALLWAY.1, s]);
    shut(l, [-13.4, BACK, HALLWAY.1, -7.]);
    shut(l, [w, -13.5, n, HALLWAY.0]);
    shut(l, [-13.5, BACK, n, -14.5]);
    // The room of the pump keeper, above the lane.
    l.wall(Panel, X, s - 0.15, (-13.4, BACK), UPPER, 0.3, c, &[window(-11.4, 1.6, 0.95, 1.35)]);
    l.wall(Panel, Z, BACK - 0.15, (-7., s - 0.3), UPPER, 0.3, c, &[gap(-5., 1.4, 2.35), window(-6.35, 0.8, 1., 1.3)]);
    // The room of somebody who did not come back from a shift.
    l.wall(Panel, X, HALLWAY.0 - 0.15, (-13.5, BACK), UPPER, 0.3, c, &[gap(-10.9, 1.4, 2.35)]);
    l.wall(Panel, Z, BACK - 0.15, (-14.5, HALLWAY.0 - 0.3), UPPER, 0.3, c, &[window(-13.1, 1.4, 0.9, 1.4)]);
    // Roofs.
    l.slab(Concrete, [BACK_WEST, BACK, n, s], ROOF, SLAB, &[]);
    l.slab(Concrete, [w, BACK_WEST, n, HALLWAY.0], ROOF, SLAB, &[]);
}

/// What stands on the roofs: the steps to the top at 12, 16 and 20 m.
fn towers(l: &mut Level) {
    use Kind::*;
    let [_, e, n, _] = WORKS;
    let over = ROOF - SLAB;
    // Offices above the control room. They stand out over the gallery.
    l.solid(Brick, V(-13.5, ROOF, HALL.0), V(BACK, 12., 3.));
    l.solid(Brick, V(BACK, over, HALL.0), V(e, 12., 3.));
    // The settling tanks.
    l.solid(Steel, V(-18.5, ROOF, -10.), V(-11.5, 16., LANE.0));
    // The cooling tower.
    l.solid(Concrete, V(-13.5, ROOF, n), V(BACK, 20., -11.));
    l.solid(Concrete, V(BACK, over, n), V(LEAN_X, 20., LEAN));
    // A plate that leads over to the hanging decks.
    l.stack(-6., 12., 0., 3., 0.45, 3.);
    // A cooling unit on the terrace.
    l.stack(-12., 5., 15., 2., 1., 2.);
}

/// The walkways at 4 m with their railings, and the stairs at both ends.
fn gallery(l: &mut Level) {
    use Kind::*;
    let [w, e, n, s] = WORKS;
    let y = DECK_UP;
    // Along the street: above the front rooms of the pump hall, then across the lane.
    l.slab(Concrete, [-8.5, e, HALL.0, HALL.1 - 0.3], y, SLAB, &[]);
    l.solid(Grid, V(BACK, y - 0.12, LANE.0), V(e, y, LANE.1));
    l.solid(Grid, V(w + 0.1, y - 0.12, LANE.0), V(BACK_WEST, y, LANE.1));
    // Posts below the parts of the building that stand out.
    for z in [HALL.0 + 0.15, 2.3, LEAN - 0.15] {
        l.put(Steel, e - 0.06, y, z, V(0.12, ROOF - SLAB - y, 0.24));
    }
    // Stairs from the start of the street onto the terrace, and down in the north.
    l.stairs(Grid, V(-12.2, 0., s + 0.75), X * -1., 1.5, 16, 0.25, 0.35);
    l.banister(V(-12.2, 0., s + 0.75), X * -1., Z, 1.5, 16, 0.25, 0.35);
    l.solid(Grid, V(-19.4, y - 0.12, s), V(-17.8, y, s + 1.5));
    l.stairs(Grid, V(BACK - 5.6, 0., n - 0.75), X, 1.5, 16, 0.25, 0.35);
    l.banister(V(BACK - 5.6, 0., n - 0.75), X, Z * -1., 1.5, 16, 0.25, 0.35);
    l.solid(Grid, V(BACK, y - 0.12, n - 1.5), V(LEAN_X, y, n));
    // Railings stand on the outer edge, so that a Glitch to the edge lands inside.
    // Where one is missing, somebody has always jumped down there.
    let out = 0.02;
    let along_z = |l: &mut Level, x: f32, a: f32, b: f32| {
        l.solid(Rail, V(x - 0.03, y, a), V(x + 0.03, y + 1.1, b));
    };
    // Between the first two the footbridge begins, see midway.rs.
    for (a, b) in [(LEAN, midway::BRIDGE.0), (midway::BRIDGE.1, LANE.0), (LANE.0, LANE.1), (LANE.1, 3.6), (3.6, 6.4), (8., 12.4), (12.4, 15.8)] {
        along_z(l, e + out, a, b);
    }
    along_z(l, BACK, LANE.0, LANE.1);
    for (a, b) in [(HALLWAY.0, -9.), (-7.4, LANE.0), (LANE.0, LANE.1)] {
        along_z(l, w + if a == LANE.0 { 0.1 } else { -out }, a, b);
    }
    along_z(l, BACK_WEST, LANE.0, LANE.1);
    along_z(l, w - out, 10., 13.4);
    along_z(l, w - out, 15., s);
    along_z(l, -19.4, s, s + 1.5);
    let along_x = |l: &mut Level, z: f32, a: f32, b: f32| {
        l.solid(Rail, V(a, y, z - 0.03), V(b, y + 1.1, z + 0.03));
    };
    along_x(l, s + out, -17.8, -13.6);
    along_x(l, s + out, w, -19.4);
    along_x(l, s + 1.5, -19.4, -17.8);
    along_x(l, n - 1.5, BACK, LEAN_X);
    along_z(l, LEAN_X - out, n - 1.5, n);
}

/// Large things that people walk around.
fn machines(l: &mut Level) {
    use Kind::*;
    // Pallets and a low wall of crates in the dock.
    l.put(Fitting, -14.6, 0., -15.6, V(1.7, 1.3, 1.7));
    // Two beds upstairs. One of them has not been slept in for a while.
    l.put(Bed, -12.85, DECK_UP, -5.4, V(1., 0.4, 2.));
    l.put(Bed, -12.9, DECK_UP, -13.45, V(1., 0.4, 2.));
    // The desks in the control room, below the window to the hall.
    l.solid(Fitting, V(-12.9, DECK_UP, 2.05), V(-9.5, DECK_UP + 0.92, 2.8));
}

fn loot(l: &mut Level) {
    let up = DECK_UP;
    // As before: one file, one shard and supplies on the way up.
    l.item(Item::Intel, -9., 4., 14., 0);
    l.item(Item::Shard, -15., ROOF, 9., 0);
    l.item(Item::Supplies, -10., 20., -14., 0);
    // For those who look around.
    l.item(Item::Credits, -14.2, 1.05, 14.3, 0);
    l.item(Item::Shard, -19.6, 2.45, 16.2, 0);
    l.item(Item::Ammo, -12., 6.5, 7.9, 0);
    l.item(Item::Credits, -17.6, 2.35, -8.6, 0);
    l.item(Item::Supplies, -12.7, up + 0.6, -5.2, 0);
    l.item(Item::Credits, -9.4, up + 1.13, -14.2, 0);
    // The log of the control room, and what the neighbours left in the empty room.
    l.item(Item::Note, -9.72, up + 0.93, 2.42, mission::NOTE_LOG);
    l.item(Item::Note, -12.08, up + 0.557, -12.42, mission::NOTE_ROOM);
}

fn light(l: &mut Level) {
    let [w, e, n, s] = WORKS;
    let c = Circuit::Street;
    let up = DECK_UP;
    let canteen = (V(-15.5, -0.3, 9.6), V(e + 0.1, 3.8, s + 0.1));
    let wash = (V(w - 0.1, -0.3, 9.6), V(-15.3, 3.8, s + 0.1));
    let hall = (V(w - 0.1, -0.3, HALL.0 - 0.1), V(e + 0.1, 7.9, HALL.1 + 0.1));
    let control = (V(-13.7, up - 0.3, HALL.0 - 0.1), V(BACK + 0.1, 7.9, 3.1));
    let dock = (V(w - 0.1, -0.3, n - 0.1), V(-13.5, 3.8, -7.3));
    let cut = (V(-13.8, -0.3, CUT.0 - 0.1), V(e + 0.1, 3.8, CUT.1 + 0.1));
    let keeper = (V(-13.5, up - 0.2, -7.1), V(BACK + 0.1, 7.9, LANE.0 + 0.1));
    let empty = (V(-13.6, up - 0.2, -14.6), V(BACK + 0.1, 7.9, HALLWAY.0 + 0.1));
    use Form::*;
    for (x, y, z, color, reach, power, flicker, form, (min, max)) in [
        // Canteen: warm lamps over the tables, a cold one over the wash trough.
        (-10., 2.55, 14.6, 0xffb060, 7., 0.62, 0., Shade, canteen),
        (-13.9, 2.5, 15.3, 0xffc98a, 5.5, 0.5, 0., Shade, canteen),
        // The paper lantern by the door: whoever stands in the rain sees that it is warm.
        (-8.6, 2.72, 13.4, 0xff8a48, 6., 0.7, 0., Glow, canteen),
        (-18.2, 2.9, 11.6, 0xb8e0d8, 6.5, 0.42, 1.7, Bulb, wash),
        // Pump hall: work lamps high up, a red one by the valves.
        (-11., 5.6, 5.4, 0xffb469, 9., 0.62, 0., Shade, hall),
        (-18.2, 5.6, 5.2, 0xffa04a, 8.5, 0.5, 0.9, Shade, hall),
        (-20.1, 2.6, 0.2, 0xff3a26, 5.5, 0.4, 0., Bulb, hall),
        // Control room: mostly the light of the board above the desk. Any lower, and its
        // mirror image hangs in the window like a ball.
        (-11.2, up + 3.05, 2.45, 0x6fe0b0, 6., 0.5, 0., Glow, control),
        (-9.3, up + 2.3, 0.2, 0xffa860, 4.5, 0.3, 0., Shade, control),
        // Dock and the way through.
        (-17., 2.75, -12.6, 0xffb868, 7.5, 0.6, 0., Shade, dock),
        (-10., 3.1, -9.75, 0xffa04a, 6.5, 0.5, 0.4, Bulb, cut),
        // Upstairs.
        (-11., up + 2.35, -5.7, 0xffb060, 5.5, 0.5, 0., Shade, keeper),
        (-12.05, up + 0.75, -12.4, 0xff7a3a, 3.5, 0.3, 0., Glow, empty),
    ] {
        l.lamps.push(Lamp { p: V(x, y, z), color, reach, power, circuit: c, min, max, form, flicker });
    }
    // Outside: a warm bulb where somebody goes in and out, red above the machines, and
    // darkness in between.
    l.street_lamps(&[
        (-6.2, 3., 12.3, 0xffb060, 8., 0.7, 0.),
        (-6.2, 3.4, 6.45, 0xff4a30, 8., 0.5, 0.),
        (-21.3, 3.1, 5.6, 0xffa04a, 7., 0.5, 0.),
        (-10.4, 3.1, -1.45, 0xffa04a, 6., 0.42, 0.6),
        (-6.2, 3.2, -9.75, 0xffa860, 7., 0.45, 0.),
        (-21.1, 3.7, -12.4, 0xffc27a, 8., 0.5, 0.),
        (-15.4, 2.95, -1.5, 0xffa04a, 5., 0.32, 0.),
        (-12.9, 3.05, 17.35, 0xffb060, 7., 0.42, 0.),
        (-14.6, 3.1, -17.4, 0x9fc4d0, 7., 0.34, 0.),
        (-7.9, 6.6, 7., 0xffa860, 6., 0.4, 0.),
        (-7.9, 6.5, -8.2, 0xffa04a, 5.5, 0.38, 0.),
        (-15.4, 6.6, -10.4, 0xff8a40, 5.5, 0.3, 0.8),
        (-19.2, 6.5, -6., 0xffa04a, 5.5, 0.35, 0.),
        (-9.6, 10.6, 3.3, 0xff3a2a, 7., 0.4, 0.),
    ]);
}

/// Who works here, and who keeps an eye on it.
pub fn people(l: &mut Level) {
    use Act::*;
    use Role::*;
    let up = DECK_UP;
    let mut add = |role, look, route: Vec<Post>| l.cast.push(Spawn { role, look, route });
    // One guard for the whole works: along the terrace and the gallery, down the stairs
    // in the north, back through the lane, and up again through the pump hall.
    add(Guard, Look::Guard, vec![
        post(-12., up, 13., 0.2, 1., 6., Idle),
        post(-7., up, -2.6, 1., 0.1, 6., Alert),
        post(-7., up, -14., 1., -0.2, 5., Idle),
        post(-16., 0., -2.6, 1., 0., 7., Alert),
        post(-14.6, up, 6.4, 1., 0., 5., Idle),
    ]);

    let mut n = 60u8;
    let mut hand = |look: Option<Look>, route: &[(f32, f32, f32, f32, f32, f32, Act)]| {
        n += 1;
        let route = route.iter().map(|&(x, y, z, fx, fz, wait, act)| post(x, y, z, fx, fz, wait, act)).collect();
        add(Civilian, look.unwrap_or(Look::Worker(n)), route);
    };
    // The canteen: a cook, and three people between two shifts.
    hand(Some(Look::Civilian(61)), &[(-14., 0.02, 15.2, 0.1, -1., 90., Work)]);
    hand(None, &[(-10., 0.02, 14., 0., 1., 90., Sit)]);
    hand(Some(Look::Civilian(63)), &[(-10., 0.02, 16.4, 0., -1., 90., Sit)]);
    hand(Some(Look::Civilian(64)), &[(-8., 0.02, 15.1, 1., 0., 90., Sit)]);
    // Washing off what the pumps leave on people.
    hand(None, &[(-18.6, 0.02, 11., 0., -1., 90., Work)]);
    // The mechanic goes from pump to pump, and up to complain.
    hand(None, &[
        (-18.2, 0.02, 3.6, 0., -1., 22., Work),
        (-18.2, 0.02, 7.2, 0., 1., 16., Work),
        (-12., up, 0.2, 0.3, 1., 12., Talk),
        (-11., 0.02, 3.2, 0., -1., 18., Work),
    ]);
    // Whoever watches the screens, and whoever unloads.
    hand(None, &[(-10.2, up, 1.2, 0., 1., 90., Sit)]);
    hand(None, &[(-17., 0.02, -10.15, 0., 1., 20., Work), (-15.4, 0.02, -13.8, 0., -1., 26., Work)]);
    // The pump keeper, at home. Two neighbours on the terrace.
    hand(Some(Look::Civilian(70)), &[(-9.4, up, -5., 1., 0., 90., Sit)]);
    hand(None, &[(-18., up, 14., 0.9, 0.4, 90., Talk)]);
    hand(Some(Look::Civilian(72)), &[(-17., up, 14.5, -0.9, -0.5, 90., Idle)]);
}

/// Furniture and rubbish. See clutter.rs for how the lists work.
pub fn furnish(l: &mut Level) {
    use crate::clutter::{put, Piece::*};
    const S: f32 = 0.;
    const E: f32 = 90.;
    const N: f32 = 180.;
    const W: f32 = -90.;
    let up = DECK_UP;
    // The canteen: chairs from everywhere, a counter, notices that nobody reads.
    put(l, 0., &[
        (Monobloc, -10., 14.95, 200.), (Dining, -10., 15.75, 10.), (Barstool, -7.85, 15.75, E), (Dining, -12.1, 15.6, 80.),
        (Barstool, -7.9, 14.3, 80.), (Stool, -12.0, 14.6, 0.),
        (Meal, -11.2, 14.7, 100.), (Sauces, -11.1, 15.5, 84.), (Papers, -8.9, 15.2, 20.), (Meal, -8.8, 16.0, 200.), (Sauces, -8.95, 15.52, 95.), (Kettle, -7.1, 14.5, 60.), (Bowls, -7.12, 15.5, W),
        (Register, -13.1, 14.25, N), (Teaset, -14.8, 14.25, 5.), (Kettle, -14.5, 16.4, N), (Carton, -13.0, 15.0, 0.),
        (Cabinet, -14.7, 10.4, S), (Microwave, -14.7, 10.35, S), (Commode, -13.4, 10.4, S), (Extinguisher, -12.4, 10.3, S), (Potplant, -9.4, 10.45, 0.),
        (Clock, -15.1, 14.9, E), (WeKeep, -15.1, 11.0, E), (Employee, -15.1, 13.8, E), (Payphone, -6.95, 13.6, W), (LostCat, -6.95, 15.9, W),
        (Wetfloor, -12.6, 13.4, 30.), (Propane, -12.95, 16.4, 0.), (Crate, -12.95, 15.6, 80.), (Brooms, -7.9, 10.4, S),
    ]);
    // The wash room, and what lies on the shelf above it.
    put(l, 0., &[
        (Boots, -17.2, 15.1, 20.), (Boots, -16.4, 15.1, -10.), (Crate, -20.0, 15.6, 85.), (Crate, -20.0, 15.6, 94.), (Bag, -20.0, 14.8, 0.), (Wetfloor, -17.6, 11.1, 60.),
        (Danger, -16.0, 10.3, S), (Missing, -15.7, 11.0, W), (Spray, -17.1, 10.3, 20.), (Crate, -20.0, 14.0, 95.),
    ]);
    put(l, 2.45, &[
        (Carton, -16.4, 15.9, 20.), (Carton, -16.3, 15.2, 70.), (Suitcase, -17.2, 16.4, S), (Gasmask, -16.9, 15.6, 100.), (Horse, -19.9, 15.4, 120.),
    ]);
    // The pump hall: tools on wheels, spare parts, and the things that go wrong.
    put(l, 0., &[
        (Toolcart, -14.6, 1.7, 85.), (Compressor, -8.0, 0.3, 80.), (Cabinet, -7.1, 3.1, W), (Toolbox, -7.1, 3.1, W), (Propane, -7.1, -0.5, 0.), (Propane, -7.5, -0.6, 40.),
        (Danger, -16.3, 9.4, N), (Extinguisher, -15.8, 9.4, N), (Handtruck, -14.4, 3.2, 170.), (Utility, -14.9, -0.5, S), (Utility, -14.2, -0.5, S), (Crate, -13.2, 3.0, 10.),
        (Cement, -11.6, 9.0, 88.), (Cement, -11.6, 9.0, 95.), (Barrier, -16.2, 3.4, 84.), (Drill, -9.0, 3.1, 30.), (Floodlight, -16.2, 0.4, 200.),
        (Jerrycan, -16.3, 8.6, 80.), (Crate, -12.8, 9.0, 85.), (Curfew, -19.9, 3.6, E), (Tyre, -19.6, -0.4, 80.),
    ]);
    // The control room: three old screens still work.
    put(l, up, &[
        (Chair, -11.2, 1.45, S), (Crt, -11.9, 2.5, N), (Crt, -11.2, 2.52, N), (Crt, -10.5, 2.5, N), (Thermos, -10.0, 2.3, 0.), (Papers, -12.5, 2.4, 80.),
        (Cabinet, -9.1, -0.7, S), (Cabinet, -12.8, -0.7, S), (Television, -12.8, -0.62, S), (Binder, -9.1, -0.7, 20.), (Clock, -8.6, 1.15, W), (Bag, -13.1, 1.4, 0.), (Danger, -13.3, 1.9, E),
    ]);
    // The dock.
    put(l, 0., &[
        (Rack, -18.4, -16.3, S), (Rack, -17.4, -16.3, S), (Handtruck, -13.95, -14.2, W), (Barrier, -19.7, -15.6, 88.), (Propane, -20.0, -14.4, 0.),
        (Propane, -20.0, -13.9, 60.), (Cement, -14.4, -12.9, 0.), (Cement, -14.4, -12.9, 8.), (Jerrycan, -13.95, -7.8, 80.), (Bag, -14.7, -7.8, 30.),
        (Curfew, -13.9, -11.9, W), (Recall, -13.9, -12.8, W), (Extinguisher, -15.6, -7.7, N), (Wetfloor, -15.0, -8.6, 40.), (Clipboard, -14.6, -15.6, 30.),
        (Crate, -12.9, -8.9, 5.), (Carton, -12.2, -8.95, 80.), (PalletTruck, -16.2, -12.4, 20.), (Danger, -11.0, -10.6, S), (SellMemory, -9.0, -8.8, N),
    ]);
    // Behind the bins of Valve Lane.
    put(l, 0., &[
        (Can, -16.9, -3.6, S), (Can, -16.1, -3.6, 8.), (Bag, -15.4, -3.6, 30.), (Bag, -14.8, -3.7, 100.), (Tyre, -9.3, -3.8, 5.), (Crate, -10.2, -3.7, 4.), (Crate, -10.2, -3.7, 12.),
        (TagKept, -12.9, -3.7, S), (Missing, -8.0, -3.7, S), (Carton, -18.2, -1.6, 85.), (Propane, -11.9, -1.5, 0.), (ForgetMore, -8.6, -1.5, N),
    ]);
    // The keeper's room: small, tidy, and warmer than the rest of the city.
    put(l, up, &[
        (RugRed, -10.7, -5.6, 0.), (Armchair, -10.5, -5.4, 80.), (Bookshelf, -11.9, -6.65, S), (Cooker, -10.7, -6.65, S), (Crt, -9.0, -6.6, -30.),
        (Sidetable, -9.0, -6.7, S), (Cat, -11.7, -4.7, 160.), (Potplant, -12.95, -4.6, 0.), (Boots, -8.75, -5.95, W),
        (Landscape, -9.75, -6.8, S),
    ]);
    // The other room. A bed, a suitcase that was never packed, and a candle that the
    // neighbours keep lighting.
    put(l, up, &[
        (Sidetable, -11.95, -12.35, N), (Photo, -11.82, -12.26, 160.), (Suitcase, -11.2, -14.1, 85.), (Boots, -11.9, -14.2, S), (Cabinet, -9.4, -14.2, S), (Alarm, -9.6, -14.2, 10.),
        (Missing, -12.5, -12.2, N), (Papers, -10.6, -13.2, 40.),
    ]);
    // Along the gallery and in the hallway.
    put(l, up, &[
        (Potplant, -7.85, -7.5, 0.), (Boots, -7.95, -6.95, E), (Bag, -7.9, 9.3, 30.), (Crate, -7.9, 3.4, 90.), (Crate, -7.9, 3.4, 82.), (Crate, -7.9, -8.6, 95.), (Crate, -7.9, -8.6, 104.),
        (Aircon, -8.0, 4.3, E), (Bag, -16.9, -11.4, 0.), (Carton, -18.2, -11.4, 80.), (Missing, -14.6, -11.5, S), (TagWho, -16.6, -10.2, N),
    ]);
    // The terrace: where the shift takes its breaks.
    put(l, up, &[
        (Picnic, -17.4, 11.7, 88.), (Monobloc, -11.2, 11.2, 30.), (Can, -9.4, 10.6, 0.), (Monobloc, -8.6, 11.9, 200.), (Crate, -12.6, 11.0, 10.), (Boombox, -12.6, 11.0, 5.),
        (Jerrycan, -7.3, 12.2, 30.), (Propane, -20.0, 10.6, 0.), (Broadleaf, -20.1, 11.6, 0.), (Broadleaf, -20.1, 12.5, 70.),
    ]);
    // The roofs, up to the top.
    for (y, list) in [
        (ROOF, &[(Propane, -19.9, 9.5, 0.), (Propane, -19.8, 9.0, 60.), (Can, -12.6, -10.6, S), (Toolbox, -9.2, -10.4, 30.), (Tyre, -19.6, -16.2, 80.), (Tyre, -19.6, -16.2, 100.)][..]),
        (12., &[(Toolbox, -12.8, 2.2, 35.)][..]),
        (16., &[(Bag, -17.6, -9.2, 60.)][..]),
        (20., &[(Propane, -12.9, -16.3, 0.), (Propane, -12.5, -16.4, 30.)][..]),
    ] {
        put(l, y, list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A quiet mission: nobody in the way, nobody watching.
    fn quiet() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g
    }
    /// Run through these points without ever letting go of the key. Returns the
    /// slowest moment after the start, in metres per second, or where it ended.
    fn run(g: &mut Game, points: &[V]) -> Result<f32, String> {
        g.b = body(points[0] + Y * 0.02);
        g.b.ground = true;
        let mut keys = [0; 512];
        (keys[26], keys[225]) = (1, 1);
        let (mut slowest, mut steps) = (99f32, 0);
        for goal in &points[1..] {
            let mut left = 120 * 8;
            loop {
                let to = *goal - g.b.p;
                if to.flat().len() < 0.45 && to.1.abs() < 1. {
                    break;
                }
                (g.yaw, g.pitch) = (to.0.atan2(-to.2), 0.);
                let before = g.b.p;
                g.tick(1. / 120., &keys);
                steps += 1;
                if steps > 60 {
                    slowest = slowest.min((g.b.p - before).flat().len() * 120.);
                }
                left -= 1;
                if left == 0 {
                    return Err(format!("stuck at {:?} on the way to {goal:?}", g.b.p));
                }
            }
        }
        Ok(slowest)
    }

    #[test]
    fn every_way_through_can_be_run_in_both_directions() {
        let mut bad = Vec::new();
        for (name, way) in [
            ("canteen", &[V(-5., 0., 12.3), V(-15.4, 0., 12.5), V(-22., 0., 12.8)][..]),
            ("pump hall", &[V(-5., 0., 5.4), V(-22., 0., 5.6)][..]),
            ("lane", &[V(-5., 0., -2.5), V(-22., 0., -2.5)][..]),
            ("dock", &[V(-5., 0., -9.7), V(-14.4, 0., -9.9), V(-19., 0., -12.2), V(-22., 0., -12.4)][..]),
            ("terrace to the north", &[V(-9., 4., 13.), V(-7.2, 4., 10.4), V(-7.2, 4., -17.4)][..]),
            ("gallery to the alley side", &[V(-7.3, 4., -9.), V(-7.3, 4., -10.9), V(-19.7, 4., -10.9), V(-19.7, 4., 0.1), V(-14.7, 4., 0.1), V(-14.7, 4., 12.)][..]),
            ("control room", &[V(-7.3, 4., -1.), V(-7.8, 4., 0.1), V(-14.6, 4., 0.3)][..]),
            ("kitchen door", &[V(-7.8, 0., 12.), V(-7.8, 0., 7.)][..]),
        ] {
            for back in [false, true] {
                let mut points = way.to_vec();
                if back {
                    points.reverse();
                }
                match run(&mut quiet(), &points) {
                    Ok(slowest) if slowest > 5. => {}
                    other => bad.push(format!("{name}, back {back}: {other:?}")),
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn stairs_lead_up_and_down() {
        for way in [
            [V(-10., 0., 17.8), V(-18.6, 4., 17.8), V(-18.6, 4., 15.)],
            [V(-16., 0., -17.8), V(-7.3, 4., -17.8), V(-7.3, 4., -13.)],
            [V(-7.6, 0., 9.), V(-14.6, 4., 9.), V(-14.8, 4., 12.)],
        ] {
            for back in [false, true] {
                let mut points = way.to_vec();
                if back {
                    points.reverse();
                }
                let mut g = quiet();
                let end = run(&mut g, &points);
                assert!(end.is_ok() && g.hp == 100., "{way:?} {back}: {end:?}");
            }
        }
    }

    #[test]
    fn guards_find_their_way_everywhere() {
        let l = level();
        for goal in [
            V(-9., 0., 12.), V(-18., 0., 13.), V(-14., 0., 5.), V(-14., 0., -2.6), V(-16., 0., -13.), V(-10., 0., -10.),
            V(-10., 4., 13.), V(-7., 4., 0.), V(-7., 4., -14.), V(-20., 4., -8.), V(-15., 4., 6.), V(-11., 4., 0.),
            V(-10., 4., -5.), V(-11., 4., -13.), V(-12., 4., -11.),
        ] {
            assert!(l.nav.path(START, goal).is_some(), "no way to {goal:?}");
            let end = *l.nav.path(START, goal).unwrap().last().unwrap();
            assert!((end - goal).len() < 1.3, "{goal:?} ends at {end:?}");
        }
    }

    /// The roofs are for people with Flux and for climbers, not for patrols.
    #[test]
    fn no_patrol_comes_onto_the_roofs() {
        let l = level();
        for p in [V(-12., 8., 6.), V(-10., 12., 1.), V(-15., 16., -7.)] {
            assert!(!l.nav.connected(START, p), "{p:?}");
        }
    }

    /// Up there somebody can lie down and let a patrol walk by below.
    #[test]
    fn every_large_room_has_a_hiding_place_above_head_height() {
        let l = level();
        for p in [V(-18., 2.45, 15.4), V(-12., 2.55, 10.5), V(-14., 6.5, 7.9), V(-18., 2.35, -8.5)] {
            let me = bounds(p + Y * 0.005, LOW);
            assert!(!l.w.iter().any(|b| b.overlaps(me)), "no room at {p:?}");
            assert!(l.w.iter().any(|b| (b.top() - p.1).abs() < 0.02 && b.holds(p - Y * 0.02)), "nothing to lie on at {p:?}");
        }
    }

    /// Nobody has to squeeze through the works, or between them and their neighbours:
    /// wherever walls or fixed things stand on both sides, two people can pass.
    #[test]
    fn there_are_no_slots_between_the_buildings() {
        let l = level();
        for (floor, r) in [(0f32, [-30., 5.5, -21., 19.]), (DECK_UP, [-21., -5.6, -18.4, 18.4])] {
            // What stands in the way at the height of the hips. Furniture can be pushed
            // or climbed over, and rooms may have corners behind it.
            let stands = |b: &&Block| {
                !matches!(b.kind, Kind::Prop | Kind::Fitting | Kind::Bed) && b.p.1 - b.h.1 < floor + 1.4 && b.top() > floor + 0.7
            };
            let walls: Vec<&Block> = l.w.iter().filter(stands).collect();
            // Free width around a point, to both sides together. 0 inside a wall.
            let gap = |p: V, along: V| {
                let side = V(1., 0., 1.) - along;
                let (mut up, mut down) = (99f32, 99f32);
                for b in &walls {
                    let (d, h) = (b.p - p, b.h.dot(along));
                    if d.dot(side).abs() < b.h.dot(side) - 0.01 {
                        let d = d.dot(along);
                        if d + h > 0. {
                            up = up.min(d - h);
                        }
                        if d - h < 0. {
                            down = down.min(-d - h);
                        }
                    }
                }
                if up < 0. || down < 0. { 0. } else { up + down }
            };
            for (along, across) in [(X, Z), (Z, X)] {
                let (a, z) = if along == X { ((r[0], r[1]), (r[2], r[3])) } else { ((r[2], r[3]), (r[0], r[1])) };
                let mut v = z.0;
                while v < z.1 {
                    let mut u = a.0;
                    while u < a.1 {
                        let p = along * u + across * v + Y * (floor + 1.);
                        // Longer than a doorway is deep, and narrower than two people.
                        let tight = |p: V| (0.4..1.25).contains(&gap(p, along));
                        let slot = tight(p) && tight(p + across * 0.6) && tight(p - across * 0.6);
                        assert!(!slot, "only {:.2} m wide at {p:?}", gap(p, along));
                        u += 0.5;
                    }
                    v += 0.5;
                }
            }
        }
    }

    /// Look at a point from the feet position `from` and press the use key once.
    fn use_from(g: &mut Game, from: V, at: V) {
        g.b = body(from + Y * 0.02);
        g.b.ground = true;
        let to = at - g.eye();
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.atan2(to.flat().len()));
        g.interact();
    }

    /// Notes, the valve and everything else to pick up really can be reached.
    #[test]
    fn things_to_find_can_be_picked_up() {
        let near = |n: &Loot| inside(n.p) && n.p.0 < -6.;
        for (from, at) in [
            (V(-9.7, 4., 1.3), V(-9.72, 4.93, 2.42)),
            (V(-11.2, 4., -12.4), V(-12.08, 4.557, -12.42)),
            (V(-14.2, 0.02, 13.3), V(-14.2, 1.05, 14.3)),
            (V(-9.4, 4., -13.), V(-9.4, 5.13, -14.2)),
            (V(-11.6, 4., -5.2), V(-12.7, 4.6, -5.2)),
        ] {
            let mut g = quiet();
            let before = g.loot.iter().filter(|n| near(n)).count();
            use_from(&mut g, from, at);
            assert_eq!(g.loot.iter().filter(|n| near(n)).count(), before - 1, "{at:?} from {from:?}: {:?}", g.msg);
        }
        let mut g = quiet();
        let valve = steam::VALVES.iter().position(|(p, _)| p.0 < -7. && inside(*p)).unwrap();
        use_from(&mut g, V(-7.9, 0.02, 8.2), steam::VALVES[valve].0);
        assert!(!g.ready(valve), "the valve cannot be turned");
    }

    /// Through the skylight onto the gantry, and over the edge where the railing is
    /// missing: nobody gets hurt or stuck.
    #[test]
    fn the_short_ways_down_work() {
        let mut g = quiet();
        g.shatter_near(V(-14.6, 7.9, 6.5), 1.2, 5.);
        for (from, to, floor) in [
            (V(-14.6, 8., 9.), V(-14.6, 4., 6.6), 4.),
            (V(-7.2, 4., 7.2), V(-4.5, 0., 7.2), 0.),
            (V(-7.2, 4., 16.4), V(-4.5, 0., 16.4), 0.),
            (V(-20.2, 4., -8.2), V(-23., 0., -8.2), 0.),
        ] {
            g.b = body(from + Y * 0.02);
            g.b.ground = true;
            g.hp = 100.;
            let mut keys = [0; 512];
            keys[26] = 1;
            for _ in 0..360 {
                let d = to - g.b.p;
                g.yaw = d.0.atan2(-d.2);
                keys[26] = (d.flat().len() > 0.3) as u8;
                g.tick(1. / 120., &keys);
            }
            let end = g.b.p;
            assert!((end.1 - floor).abs() < 0.1 && (end - to).flat().len() < 0.7 && g.hp > 60., "{from:?}: {end:?} {}", g.hp);
        }
    }

    /// The patrol really walks its whole round, and the mechanic his.
    #[test]
    fn rounds_through_the_works_are_walked() {
        let l = level();
        let mut g = quiet_with_people();
        let rounds: Vec<usize> = (0..g.guards.len())
            .filter(|&i| l.cast[g.guards[i].spawn].route.len() > 1 && l.cast[g.guards[i].spawn].route.iter().all(|p| inside(p.p)))
            .collect();
        assert!(rounds.len() >= 3, "{}", rounds.len());
        let mut seen: Vec<Vec<bool>> = rounds.iter().map(|&i| vec![false; l.cast[g.guards[i].spawn].route.len()]).collect();
        for _ in 0..120 * 200 {
            g.tick(1. / 120., &[0; 512]);
            for (k, &i) in rounds.iter().enumerate() {
                for (n, p) in l.cast[g.guards[i].spawn].route.iter().enumerate() {
                    seen[k][n] |= (g.guards[i].b.p - p.p).len() < 0.9;
                }
            }
        }
        for (k, &i) in rounds.iter().enumerate() {
            assert!(seen[k].iter().all(|s| *s), "{:?} {:?} now {:?}", l.cast[g.guards[i].spawn].route[0].p, seen[k], g.guards[i].b.p);
        }
    }
    /// Everybody is there, but the player waits far below, where nobody sees him.
    fn quiet_with_people() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.b = body(START + Y * 0.02);
        g
    }

    /// Steam comes out of the wall into the open, not into the next wall, and the pumps
    /// can be heard from the floor of their hall.
    #[test]
    fn leaks_are_in_the_open_and_the_hall_hums() {
        let l = level();
        for (p, out, long) in LEAKS {
            let end = p + out * long;
            assert!(!l.w.iter().any(|b| b.holds(end)), "{p:?}");
        }
        let mut g = quiet();
        g.b = body(V(-14.6, 0.02, 5.4));
        assert!(g.ambience(false).hums.iter().filter(|h| h.1 == audio::Hum::Transformer).count() >= 3);
        g.power[Circuit::Street as usize] = false;
        assert!(!g.ambience(false).hums.iter().any(|h| h.1 == audio::Hum::Transformer));
    }
}

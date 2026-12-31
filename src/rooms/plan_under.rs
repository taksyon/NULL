//! Below the street: station, maintenance, generator hall, sump and kennel: what stands where.
//!
//! The walls, the doors and the floors are in `undercity` (level.rs). This file fills them.
//! Boxes in the lists below are drawn by look_under.rs and its neighbours, piece by piece: a
//! turbine is a few boxes for whoever hides behind it, and a few hundred parts for the eye.
//!
//! ```text
//! generator hall, north is up      W: door to maintenance, N: to the stairs, E: to the lift
//!
//!   N        header pipes and two feed pumps along the wall
//!  cat-  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  . E
//!  walk   oil    [unit 1]        [unit 2]     lid    [cabin]
//!  above  skid    runs     desk   is open    under
//!  .  .  .  .  .  .  .  .  .  .  .  .  .  .  the hoist
//!  W ====== rails in the floor ==== wagon     .  ( sump )
//!  workbench, tools        switchgear  !      .  (      )
//! ```
use super::*;
use clutter::put;

#[path = "plan_works.rs"]
pub mod works;

/// Middle of the two turbines, on the floor.
pub const UNITS: [V; 2] = [V(-9., UNDER, -47.), V(0., UNDER, -47.)];
/// Height of their shafts.
pub const SHAFT: f32 = UNDER + 1.42;
/// The upper half of the open one, parked on timbers under the hoist: the middle of its foot.
pub const LID: V = V(4.6, UNDER + 0.3, -48.2);
/// Lamps that hang in something nobody else has: the signal, the last bulb of the north tunnel, the
/// arm over the desk of unit 1 and the work lamp on its tripod. Their housings are in look_station.rs
/// and look_hall.rs, all others come from fixtures.rs.
pub const SIGNAL_LAMP: V = V(-19.7, -4.8, 2.95);
pub const TUNNEL_LAMP: V = V(-19.62, -4.1, -34.33);
pub const DESK_LAMP: V = V(-5.8, UNDER + 1.44, -43.5);
pub const WORK_LAMP: V = V(2.375, UNDER + 1.57, -45.52);
/// The foreman's cabin: from, to.
pub const CABIN: (V, V) = (V(8.3, UNDER, -51.4), V(11.8, UNDER + 2.6, -47.));
/// The basin below the hall, its floor and the water in it.
pub const SUMP: [f32; 4] = [6., 11., -44., -38.];
pub const SUMP_FLOOR: f32 = UNDER - 1.2;
pub const SUMP_WATER: f32 = UNDER - 0.62;
/// The channel for cables in front of the switchgear, and the piece of it that is open.
pub const TRENCH: [f32; 4] = [-3.4, 6.7, -37.45, -36.95];
pub const OPEN: [f32; 4] = [-1.4, -0.5, -37.45, -36.95];
/// Gutters with a grating over them. Both run into the sump.
pub const GUTTERS: [[f32; 4]; 2] = [[-6.8, -6.5, -52.5, -39.75], [-6.8, 6., -39.75, -39.45]];

/// A low kerb around the basin. It leaves out the corner with the steps.
pub const KERB: &[(Kind, V, V)] = &[
    (Kind::Concrete, V(5.84, UNDER, -44.16), V(6., UNDER + 0.12, -39.1)),
    (Kind::Concrete, V(11., UNDER, -44.16), V(11.16, UNDER + 0.12, -37.84)),
    (Kind::Concrete, V(6., UNDER, -44.16), V(11., UNDER + 0.12, -44.)),
    (Kind::Concrete, V(7.12, UNDER, -38.), V(11., UNDER + 0.12, -37.84)),
];
/// The handrail beside it, and the sandbags at its lowest edge.
pub const GUARD: (Kind, V, V) = (Kind::Rail, V(5.89, UNDER + 0.12, -44.1), V(5.95, UNDER + 1.1, -40.6));
pub const SANDBAGS: (Kind, V, V) = (Kind::Fitting, V(9.2, UNDER, -37.82), V(11.2, UNDER + 0.4, -37.46));
/// The walkway along the west wall, two metres and a bit above the floor, and its handrail.
pub const CATWALK: [(Kind, V, V); 2] = [(Kind::Grid, V(-17.8, -3.3, -55.8), V(-15.6, -3.2, -45.)), (Kind::Rail, V(-15.66, -3.2, -55.8), V(-15.6, -2.1, -45.))];
/// Where steam escapes a little, all the time: the place, the direction, how many metres it
/// gets. Drawn by plumes.rs.
pub const LEAKS: [(V, V, f32); 6] = [
    // The stop valve of unit 1, and a joint above it.
    (V(-7.42, SHAFT - 0.1, -49.4), V(0.5, 0.35, 0.79), 0.9),
    (V(-9.5, SHAFT + 0.86, -49.4), V(-0.4, 0.9, -0.2), 0.8),
    // Header pipes at the north wall.
    (V(-3.2, -2.5, -55.3), V(0.1, -0.7, 0.7), 1.1),
    (V(3.9, -2.05, -55.3), V(0., 0.5, 0.87), 0.9),
    // The corridor, and a grate in the platform.
    (V(-24.3, -2.25, -36.9), V(-0.8, -0.5, 0.3), 0.8),
    (V(-37.6, -3.1, -22.6), V(0.9, 0.2, 0.3), 0.7),
];

const fn around(at: V, x: (f32, f32), y: (f32, f32), z: (f32, f32), kind: Kind) -> (Kind, V, V) {
    (kind, V(at.0 + x.0, y.0, at.2 + z.0), V(at.0 + x.1, y.1, at.2 + z.1))
}
const BED: f32 = UNDER + 0.5;
/// Boxes with a look of their own.
pub const BOXES: &[(Kind, V, V)] = {
    use Kind::*;
    let ([one, two], h, lid) = (UNITS, SHAFT, LID);
    &[
        // Unit 1 runs. From north to south: high pressure, low pressure, bearing, generator, exciter.
        around(one, (-1.8, 1.8), (UNDER, BED), (-4., 4.), Concrete),
        around(one, (-1., 1.), (BED, h + 0.9), (-3.6, -0.95), Machine),
        // The front bearing: whoever crouched beside it on the bed had the eyes in its lid.
        around(one, (-0.4, 0.4), (BED, BED + 0.94), (-3.93, -3.6), Machine),
        around(one, (-1.35, 1.35), (BED, h + 1.36), (-0.95, 1.3), Machine),
        around(one, (-0.45, 0.45), (BED, h + 0.4), (1.3, 1.8), Machine),
        around(one, (-1.05, 1.05), (BED, h + 1.05), (1.8, 3.5), Machine),
        around(one, (-0.45, 0.45), (BED, h + 0.45), (3.5, 4.), Machine),
        around(one, (-1.56, -1.16), (BED, h + 0.45), (-2.6, -2.2), Pipe),
        around(one, (1.16, 1.56), (BED, h + 0.45), (-2.6, -2.2), Pipe),
        // Unit 2 has been open for so long that it has become the store for spare parts.
        around(two, (-1.8, 1.8), (UNDER, BED), (-4., 4.), Concrete),
        around(two, (-1., 1.), (BED, h), (-3.6, -0.95), Steel),
        around(two, (-1.35, 1.35), (BED, h), (-0.95, 1.3), Steel),
        around(two, (-0.5, 0.5), (h, h + 0.5), (-3.6, -0.95), Steel),
        around(two, (-0.75, 0.75), (h, h + 0.95), (-0.85, 1.2), Steel),
        around(two, (-0.45, 0.45), (BED, h + 0.4), (1.3, 1.8), Steel),
        around(two, (-1.1, 1.1), (BED, h + 1.05), (1.8, 3.6), Steel),
        // Its lid. There is room for one below it.
        around(lid, (-1.5, -0.86), (UNDER, UNDER + 1.1), (-1.1, 1.1), Fitting),
        around(lid, (0.86, 1.5), (UNDER, UNDER + 1.1), (-1.1, 1.1), Fitting),
        // Nobody fits between its top and the girder with the hoist.
        around(lid, (-1.1, 1.1), (UNDER + 1.15, UNDER + 1.7), (-1.1, 1.1), Fitting),
        // Tank, pumps and coolers of the lubricating oil.
        (Machine, V(-14.3, UNDER, -49.), V(-12.5, UNDER + 1.45, -46.2)),
        // The desk with the instruments of unit 1.
        (Steel, V(-6.05, UNDER, -44.7), V(-5.45, UNDER + 1.05, -43.3)),
        // Switchgear, left and right of the main switch.
        (Fitting, V(-3.4, UNDER, -36.85), V(2.5, UNDER + 2.15, -36.2)),
        (Fitting, V(4.9, UNDER, -36.85), V(6.7, UNDER + 2.15, -36.2)),
        // Feed pumps below the header pipes.
        (Machine, V(-8.7, UNDER, -55.72), V(-6.9, UNDER + 1.1, -54.98)),
        (Machine, V(-5.6, UNDER, -55.72), V(-3.8, UNDER + 1.1, -54.98)),
        // Two pumps that keep the sump from becoming a lake.
        (Machine, V(6.5, UNDER, -45.2), V(8.3, UNDER + 1.1, -44.46)),
        (Machine, V(8.9, UNDER, -45.2), V(10.7, UNDER + 1.1, -44.46)),
        // A wagon for heavy parts at the end of its rails.
        (Steel, V(2.1, UNDER, -42.6), V(3.9, UNDER + 0.46, -41.4)),
        // Workbench.
        (Fitting, V(-13.9, UNDER, -36.95), V(-10.7, UNDER + 0.92, -36.2)),
        // Columns that carry the girders.
        (Steel, V(-5.15, UNDER, -36.5), V(-4.85, UNDER + 2.68, -36.2)),
        (Steel, V(-5.15, UNDER, -55.8), V(-4.85, UNDER + 2.68, -55.5)),
        (Steel, V(4.45, UNDER, -36.5), V(4.75, UNDER + 2.68, -36.2)),
        (Steel, V(4.45, UNDER, -55.8), V(4.75, UNDER + 2.68, -55.5)),
        // Exhausts into the ceiling. That of unit 2 has been cut off.
        around(one, (-0.35, 0.35), (h + 1.38, -0.1), (-0.05, 0.65), Pipe),
        around(two, (-0.35, 0.35), (-1.9, -0.1), (-0.05, 0.65), Pipe),
    ]
};

/// The edge of the platform, and the middle of the track beside it.
pub const EDGE: f32 = -24.;
pub const RAIL: f32 = -22.2;
/// The ground between the sleepers, and the water that has stood on it for years.
pub const TRACKBED: f32 = UNDER - 1.1;
pub const FLOOD: f32 = UNDER - 0.93;
/// The far ends of the tunnels, north and south, and their two side walls.
pub const TUNNEL: (f32, f32) = (-39.6, 12.6);
pub const BORE: (f32, f32) = (-23.85, -19.2);
/// Rows of columns, with a girder from wall to wall over each.
pub const COLUMNS: [f32; 4] = [-24., -18., -12., -6.];
pub const COLUMN: f32 = -31.;
/// The carriage that never left: from, to.
pub const CAR: (V, V) = (V(-23.8, UNDER - 0.3, -21.), V(-20.6, UNDER + 2.5, -7.));
/// What was a newspaper kiosk: the half with its shutters down, and the roof over both.
pub const KIOSK: (V, V) = (V(-37.8, UNDER, -21.7), V(-35.47, UNDER + 2.42, -19.3));
pub const AWNING: (V, V) = (V(-37.8, UNDER + 2.42, -22.6), V(-32.3, UNDER + 2.52, -18.7));
/// The board with its name, along the front of the roof.
pub const FASCIA: (V, V) = (V(-37.8, UNDER + 2.28, -18.78), V(-32.3, UNDER + 2.52, -18.7));
/// The girder from wall to wall over the foot of the stairs, as high as the ones it holds.
pub const YOKE: (V, V) = (V(-28.2, UNDER + 2.68, 0.3), V(-24.8, UNDER + 3.02, 0.7));
/// The camp: a tent and the lamp in it, pallets that carry a mattress, a wall made of doors.
pub const TENT: (V, V) = (V(-37.35, UNDER, -4.0), V(-35.45, UNDER + 1.2, -2.25));
pub const TENT_LAMP: V = V(-36.62, UNDER + 0.62, -3.3);
pub const PALLETS: (V, V) = (V(-37.6, UNDER, -10.0), V(-36.38, UNDER + 0.29, -7.96));
pub const DOORS: (V, V) = (V(-37.68, UNDER, -12.05), V(-35.55, UNDER + 1.96, -11.95));
/// Bulbs on a cable, along the edge of the tarpaulin over the bed.
pub const BULBS: [V; 5] = [V(-35.2, UNDER + 1.86, -10.7), V(-35.2, UNDER + 1.8, -9.9), V(-35.2, UNDER + 1.79, -9.0), V(-35.2, UNDER + 1.8, -8.2), V(-35.2, UNDER + 1.87, -7.45)];
/// The name of the station in a box with a light in it, below the girder that one sees first.
pub const SIGN: (V, V) = (V(-29.95, UNDER + 2.62, -6.09), V(-27.21, UNDER + 3.12, -5.91));

/// Boxes of the station with a look of their own.
pub const STATION: &[(Kind, V, V)] = {
    use Kind::*;
    const fn column(z: f32) -> (Kind, V, V) {
        (Tile, V(COLUMN - 0.4, UNDER, z - 0.4), V(COLUMN + 0.4, UNDER + 5., z + 0.4))
    }
    let y = UNDER;
    &[
        column(COLUMNS[0]),
        column(COLUMNS[1]),
        column(COLUMNS[2]),
        column(COLUMNS[3]),
        // The stones along the edge, and the wall below them, set back a little.
        (Concrete, V(EDGE - 0.5, y - 0.24, -29.8), V(EDGE, y, 0.3)),
        (Concrete, V(EDGE - 0.6, TRACKBED, -29.8), V(EDGE - 0.4, y - 0.24, 0.3)),
        // Gravel, from one end of the tunnels to the other.
        (Concrete, V(EDGE - 0.6, TRACKBED - 0.4, TUNNEL.0), V(-19., TRACKBED, TUNNEL.1)),
        // Roofs and ends of the tunnels. The one in the south has come down.
        (Concrete, V(EDGE, -2.4, TUNNEL.0), V(-19., -2., -30.2)),
        (Concrete, V(EDGE, TRACKBED, TUNNEL.0 - 0.4), V(-19., -2., TUNNEL.0)),
        (Concrete, V(EDGE - 0.3, -2.4, 0.7), V(-19., -2., TUNNEL.1)),
        (Concrete, V(EDGE - 0.3, TRACKBED, TUNNEL.1), V(-19., -2., TUNNEL.1 + 0.4)),
        (Concrete, V(BORE.0, TRACKBED, 9.7), V(BORE.1, y - 0.3, TUNNEL.1)),
        // Plates of the vault lie on the upper half. Nobody gets below them, and nobody gets close
        // enough to have the eyes in the plates, lumps and bent rails that stick out of the slope.
        (Concrete, V(BORE.0, TRACKBED, 9.95), V(BORE.1, -2., TUNNEL.1)),
        // It carries the end of the girder along the platform, over the foot of the stairs.
        (Beam, YOKE.0, YOKE.1),
        // Two ticket machines and the kiosk.
        (Machine, V(-37.78, y, -15.05), V(-37.03, y + 2., -14.05)),
        (Machine, V(-37.78, y, -13.95), V(-37.03, y + 2., -12.95)),
        (Fitting, KIOSK.0, KIOSK.1),
        (Fitting, AWNING.0, AWNING.1),
        (Fitting, FASCIA.0, FASCIA.1),
        (Stall, V(-35.3, y, -20.6), V(-32.7, y + 1.1, -19.4)),
        (Fitting, TENT.0, TENT.1),
        (Fitting, PALLETS.0, PALLETS.1),
        (Fitting, DOORS.0, DOORS.1),
        (Fitting, SIGN.0, SIGN.1),
    ]
};
/// Rooms without a view of the outside: the hall with the basin, the changing room as far as the
/// door to the stairs leaves no doubt, and where the goods lift stops, with its shaft.
const CLOSED: [[f32; 4]; 3] = [[-18., 12., -56., -36.], [-18., -12., -59., -56.], [12., 18., -70., -54.]];
/// From the station and the corridor behind it, only the stairs lead the eye outside.
const BELOW: [[f32; 4]; 2] = [[-38., -19., -30., 0.2], [-28., -18., -44., -30.]];
/// Where the view up those stairs begins: the middle of the opening, and how far it reaches.
const MOUTH: (V, f32) = (V(-26.5, -3.5, 0.5), 3.1);
/// Can nothing of the world above be in this picture, whichever doors are open? Then nobody has to
/// draw the city, or the shadows of those who walk under the night sky. `sees`: is any part of a
/// sphere in the picture?
pub fn buried(eye: V, sees: impl Fn(V, f32) -> bool) -> bool {
    let inside = |r: &[f32; 4]| eye.0 > r[0] && eye.0 < r[1] && eye.2 > r[2] && eye.2 < r[3];
    eye.1 < -1. && (CLOSED.iter().any(inside) || BELOW.iter().any(inside) && !sees(MOUTH.0, MOUTH.1))
}

/// Is this box one of ours?
pub fn own(s: &Block) -> bool {
    let (low, high) = CAR;
    let car = matches!(s.kind, Kind::Steel | Kind::Seat) && s.p.0 - s.h.0 > low.0 - 0.01 && s.p.0 + s.h.0 < high.0 + 0.01 && s.p.2 - s.h.2 > low.2 - 0.01 && s.p.2 + s.h.2 < high.2 + 0.01;
    car || BOXES.iter().chain(KERB).chain(STATION).chain(works::WORKS).chain(&CATWALK).chain([&GUARD, &SANDBAGS]).any(|&(kind, a, b)| kind == s.kind && s.p == (a + b) * 0.5 && s.h == (b - a).abs() * 0.5)
}

pub fn change(l: &mut Level) {
    for &(kind, a, b) in BOXES.iter().chain(KERB).chain(STATION).chain(&CATWALK).chain([&GUARD, &SANDBAGS]) {
        l.solid(kind, a, b);
    }
    station(l);
    hall(l);
    works::change(l);
}

/// The platform, the tunnels and the carriage.
fn station(l: &mut Level) {
    use Kind::*;
    let (c, y) = (Circuit::Station, UNDER);
    l.slab(Tile, [-38., EDGE - 0.5, -30., 0.5], y, 0.5, &[]);
    // Side walls of the tunnels. North of the platform the corridor stands on them.
    let (x0, x1) = BORE;
    l.solid(Concrete, V(x0 - 0.3, TRACKBED - 0.4, TUNNEL.0), V(x0, y, -30.));
    l.solid(Brick, V(x0 - 0.35, TRACKBED - 0.4, 0.7), V(x0, -2., TUNNEL.1));
    l.solid(Brick, V(x1, TRACKBED - 0.4, TUNNEL.0), V(x1 + 0.4, -2., -30.));
    l.solid(Brick, V(x1, TRACKBED - 0.4, 0.5), V(x1 + 0.4, -2., TUNNEL.1));
    // Where the edge has broken away there is a heap to climb, so nobody is trapped below.
    for z in [-27., -2.] {
        l.stairs(Concrete, V(EDGE + 1.05, TRACKBED, z), X * -1., 2., 3, 0.275, 0.35);
    }
    // A carriage that never left. Walk through it or over it. Its front looks south.
    let (low, high) = CAR;
    let (floor, roof) = (low.1 + 0.2, high.1 - 0.2);
    // The platform is a hand's width higher than the floor of the carriage. Whoever steps up is
    // lifted by a whole stair first, and needs that much room above the head in the doorway.
    const HEAD: f32 = 2.14;
    l.solid(Steel, low, V(high.0, floor, high.2));
    l.solid(Steel, V(low.0, roof, low.2), high);
    // The plate over the coupler at its open end (rear in look_carriage.rs), which one can step on.
    // Without it, eyes in the water of the track were inside of the plate.
    l.solid(Fitting, V(RAIL - 0.5, low.1, low.2 - 0.58), V(RAIL + 0.5, floor - 0.015, low.2));
    for x in [low.0 + 0.05, high.0 - 0.05] {
        l.wall(Steel, Z, x, (low.2, high.2), (floor, roof), 0.1, c, &[gap(-18., 1.6, HEAD), gap(-10., 1.6, HEAD), window(-14., 4., 0.9, 1.1)]);
    }
    l.wall(Steel, X, high.2 - 0.05, (low.0 + 0.1, high.0 - 0.1), (floor, roof), 0.1, c, &[window(-23.05, 0.9, 0.95, 1.05), window(-21.35, 0.9, 0.95, 1.05)]);
    l.wall(Steel, X, low.2 + 0.05, (low.0 + 0.1, high.0 - 0.1), (floor, roof), 0.1, c, &[gap(-22.2, 1.1, HEAD)]);
    for z in [-16.35, -14., -11.65] {
        l.put(Seat, -21.1, floor, z, V(0.7, 0.5, 1.6));
    }
    l.put(Seat, -23.32, floor, -14., V(0.7, 0.5, 3.2));
    // The desk of the driver.
    l.solid(Fitting, V(low.0 + 0.12, floor, -7.52), V(high.0 - 0.12, floor + 0.86, -7.1));
    // What is left of the lighting. It shines out through the doors.
    l.lamps.push(Lamp {
        p: V(-22.2, roof - 0.22, -12.6),
        color: 0xcfe6da,
        reach: 6.5,
        power: 0.42,
        circuit: c,
        min: V(-28.5, TRACKBED - 0.2, -24.),
        max: V(-19.1, roof + 0.02, -5.),
        form: Form::Glow,
        flicker: 0.37,
    });
    // Small lights: the signal in the south, one lamp that has burnt in the north tunnel since the
    // trains stopped, and the bulb below the roof of the kiosk.
    for (p, color, reach, power, z0, z1) in [
        (SIGNAL_LAMP, 0xff3a26, 7.5, 0.5, -4., 13.),
        (TUNNEL_LAMP, 0xffb060, 6.5, 0.45, -40., -27.),
        (V(-34., -3.85, -20.3), 0xffc27a, 5., 0.6, -26., -15.),
    ] {
        l.lamps.push(Lamp { p, color, reach, power, circuit: c, min: V(-38., -7.6, z0), max: V(-19., -1., z1), form: Form::Bulb, flicker: 0. });
    }
    // The camp: a storm lamp in the kitchen, the bulbs over the bed, the lamp in the tent. Each
    // only lights its own corner. Then the sign, which lights the floor below it from both sides.
    for (p, color, reach, power, low, high, flicker) in [
        (V(-36.32, y + 0.52, -6.72), 0xff9c4c, 4.6, 0.5, V(-37.9, y - 0.2, -11.9), V(-31.2, y + 3., -2.4), FLAME),
        (BULBS[2] - Y * 0.06, 0xffb868, 4.2, 0.42, V(-37.9, y - 0.2, -13.), V(-31.2, y + 2.6, -5.4), 0.),
        (TENT_LAMP, 0xffab5c, 3.6, 0.6, V(-37.4, y - 0.1, -5.2), V(-32.6, y + 1.15, -1.2), 0.),
        (V((SIGN.0 .0 + SIGN.1 .0) * 0.5, SIGN.0 .1 - 0.12, -6.), 0xd8e0b8, 7., 0.42, V(-37.8, y - 1.3, -13.), V(-21., SIGN.0 .1 - 0.01, 2.5), 0.),
        // Where the train says that it does not go anywhere, and a lamp on the stairs.
        (V(-22.2, y + 2.1, -6.55), 0xffc070, 3.4, 0.3, V(-24.2, y - 1.3, -7.05), V(-19.1, y + 3.2, -3.4), 0.),
        (V(-25.2, y + 3.3, 3.95), 0xffb060, 6., 0.55, V(-28.1, y - 0.1, -3.), V(-24.9, y + 5.9, 11.), 0.),
    ] {
        l.lamps.push(Lamp { p, color, reach, power, circuit: c, min: low, max: high, form: Form::Glow, flicker });
    }
}

/// Floors with channels in them, the basin and the cabin.
fn hall(l: &mut Level) {
    use Kind::*;
    let (c, y) = (Circuit::Station, UNDER);
    let mut holes = vec![SUMP, TRENCH];
    holes.extend(GUTTERS);
    l.slab(Concrete, [-18., 12., -56., -36.], y, 0.4, &holes);
    // Nothing in the floor is deeper than a step, so nobody gets caught in it.
    let [a, b, d, e] = TRENCH;
    l.slab(Concrete, [a, b, d, e], y - 0.32, 0.1, &[]);
    l.slab(Grid, TRENCH, y, 0.03, &[OPEN]);
    for r in GUTTERS {
        l.slab(Concrete, r, y - 0.26, 0.14, &[]);
        l.slab(Grid, r, y, 0.04, &[]);
    }
    // The basin: walls below the slab, and steps in one corner.
    let [a, b, d, e] = SUMP;
    let deep = SUMP_FLOOR;
    l.slab(Concrete, SUMP, deep, 0.4, &[]);
    l.solid(Concrete, V(a - 0.3, deep, d - 0.3), V(a, y - 0.4, e + 0.3));
    l.solid(Concrete, V(b, deep, d - 0.3), V(b + 0.3, y - 0.4, e + 0.3));
    l.solid(Concrete, V(a, deep, d - 0.3), V(b, y - 0.4, d));
    l.solid(Concrete, V(a, deep, e), V(b, y - 0.4, e + 0.3));
    for i in 0..3 {
        let top = y - 0.3 * (i + 1) as f32;
        l.solid(Concrete, V(a, deep, e - 0.34 * (i + 1) as f32), V(a + 1.1, top, e - 0.34 * i as f32));
    }
    // Where the foreman sat: steel below, glass above, and a roof that carries a person.
    let (low, high) = CABIN;
    let (x0, x1, z0, z1) = (low.0 + 0.04, high.0, low.2 + 0.04, high.2 - 0.04);
    let tall = (y, high.1 - 0.08);
    l.wall(Steel, Z, x0, (low.2, high.2), tall, 0.08, c, &[gap(-47.75, 1., 2.1), window(-49.95, 2.6, 1., 1.12)]);
    l.wall(Steel, X, z0, (low.0 + 0.08, x1), tall, 0.08, c, &[window(10., 2.8, 1., 1.12)]);
    l.wall(Steel, X, z1, (low.0 + 0.08, x1), tall, 0.08, c, &[window(10.1, 2.6, 1., 1.12)]);
    l.slab(Steel, [low.0 - 0.1, high.0, low.2 - 0.1, high.2 + 0.1], high.1, 0.08, &[]);
    l.lamps.push(Lamp {
        p: V(9.9, high.1 - 0.42, -49.2),
        color: 0xd2ead8,
        reach: 6.5,
        power: 0.55,
        circuit: c,
        // It shines out through the windows onto the floor of the hall.
        min: V(5., y - 1., -54.5),
        max: V(11.95, high.1 - 0.05, -44.),
        form: Form::Tube,
        flicker: 0.,
    });
    // Above the workbench, the desk of unit 1 and the basin: small lamps with a pool of light each.
    for (p, color, reach, power, form) in [
        (V(-13.12, y + 1.42, -36.72), 0xffd6a0, 3.4, 0.75, Form::Bulb), (DESK_LAMP, 0xffcf96, 3.2, 0.5, Form::Shade), (V(11.5, y + 2.15, -42.4), 0xffb060, 6.5, 0.6, Form::Bulb),
        (V(-17.6, y + 2.95, -40.6), 0xffb060, 5.5, 0.5, Form::Bulb), (V(11.6, y + 2.95, -52.7), 0xffb060, 5.5, 0.5, Form::Bulb),
    ] {
        l.lamps.push(Lamp {
            p,
            color,
            reach,
            power,
            circuit: c,
            min: V(-18.2, y - 1.4, -56.2),
            max: V(12.2, -0.1, -35.8),
            form,
            flicker: 0.,
        });
    }
    // A work lamp on a stand, for whoever will repair unit 2 one day.
    l.lamps.push(Lamp {
        p: WORK_LAMP,
        color: 0xffdca8,
        reach: 7.5,
        power: 0.9,
        circuit: c,
        min: V(-8., y - 1.4, -53.),
        max: V(8.4, -0.1, -38.),
        form: Form::Bulb,
        flicker: 0.,
    });
}

pub fn furnish(l: &mut Level) {
    station_things(l);
    hall_things(l);
    works::furnish(l);
}

const E: f32 = 90.;
const W: f32 = -90.;
const N: f32 = 180.;
const S: f32 = 0.;

fn station_things(l: &mut Level) {
    use clutter::Piece::*;
    let y = UNDER;
    // Where people live: beds, a tent, a kitchen, and what they could carry.
    put(l, y, &[
        (Bookshelf, -37.2, -0.95, E), (RugRed, -34.3, -5.0, 82.), (Wheelchair, -34.0, -1.0, 140.), (Mattress, -36.98, -8.98, 2.), (Pillows, -37.0, -9.62, 4.),
        (SuitcaseB, -37.2, -11.2, E), (Suitcase, -36.55, -11.5, 12.), (Bag, -37.35, -10.65, 0.), (Boots, -36.05, -9.25, 60.),
        (Monobloc, -34.6, -8.0, -120.), (SmallGas, -37.35, -7.35, 20.), (Pot, -37.35, -7.35, 50.), (Crate, -36.35, -6.85, 5.),
        (StormLamp, -36.24, -6.78, 30.), (Kettle, -36.5, -6.95, 70.), (TrayCrate, -37.1, -6.75, 84.), (Pan, -37.1, -6.75, 100.),
        (Jerrycan, -36.3, -7.55, 80.), (Jerrycan, -36.02, -7.5, 95.), (Crate, -35.7, -6.55, 80.), (Candles, -35.7, -6.55, 0.),
        (Washtub, -34.4, -10.9, 0.), (Television, -33.0, -10.5, 215.), (Football, -33.2, -3.0, 40.), (Duck, -34.75, -2.55, 200.),
        (Horse, -34.95, -4.4, 140.), (Ukulele, -35.75, -9.9, 100.), (Books, -37.1, -4.75, 10.), (Chalk, -28.75, -12.6, 6.),
    ]);
    // Its model reaches down to the ground on both sides of a bed, as high as this one.
    l.things.push(clutter::Thing { item: Blanket, p: V(-36.96, y + 0.05, -8.75), turn: 0.05, fit: clutter::Fit::Instead });
    // The soup kitchen, and its rubbish.
    put(l, y, &[
        (Kettle, -35.0, -19.75, 160.), (Medkit, -33.15, -20.33, 3.), (Pot, -34.6, -20.3, 30.), (Teaset, -34.1, -19.8, 8.), (Crate, -32.2, -20.7, 80.),
        (Crate, -32.2, -20.7, 95.), (Monobloc, -34.9, -22.0, 160.), (Stool, -32.8, -18.2, 0.), (Stool, -33.45, -18.3, 40.),
        (Bag, -37.1, -25.2, 70.), (Can, -36.5, -24.6, E), (Tyre, -36.7, -23.5, 100.), (Shutter, -37.21, -19., S), (Shutter, -36.09, -19., S),
    ]);
    // The platform.
    put(l, y, &[
        (Can, -31.0, -14.9, E), (Bag, -30.7, -15.6, 10.), (Handtruck, -30.1, -23.4, 40.), (Barrier, -29.6, -2.6, 82.),
        (Cement, -31.1, -27.6, 5.), (Cement, -31.1, -27.6, -6.), (Cement, -30.5, -27.6, 2.), (Can, -29.4, -29.2, S),
        (Mousetrap, -30.2, -9.1, 40.), (SteelBench, -30.92, -9.0, E), (SteelBench, -30.92, -21.0, E), (WoodBench, -31.05, -16.6, 88.),
        (WoodBench, -32.1, -0.15, N), (Food, -30.95, -8.1, 80.),
    ]);
    // What has ended up on the track.
    put(l, TRACKBED, &[
        (Tyre, -20.5, -4.2, 70.), (Suitcase, -23.0, -4.9, 35.), (Can, -20.2, -0.9, 200.), (Monobloc, -20.7, -24.6, 205.), (Crate, -23.0, -23.6, 60.),
        (Crate, -21.9, 2.4, 20.), (Tyre, -22.9, 4.6, 110.),
    ]);
    // Names, orders and the way out, on the tiles.
    let hang = |l: &mut Level, list: &[(clutter::Piece, f32, f32, f32, f32)]| {
        for &(item, x, z, deg, h) in list {
            let clutter::Rest::Hung(own) = item.rest() else { panic!("{item:?} does not hang") };
            put(l, y + h - own, &[(item, x, z, deg)]);
        }
    };
    hang(l, &[
        (NameLit, -28.58, -5.7, S, 2.87), (NameLit, -28.58, -6.3, N, 2.87), (NameBoard, -19.6, -23.7, W, 1.95), (NameDrowned, -19.6, -3.3, W, 1.95),
        (WayOut, -29.1, 0., N, 2.32), (StaffOnly, -24.53, -29.4, S, 2.34), (Danger, -24.53, -29.4, S, 1.68), (LineMap, -37.4, -16.3, E, 1.6),
        (LostCat, -37.4, -17.34, E, 1.42), (Tickets, -36.7, -14.55, E, 1.88), (Tickets, -36.7, -13.45, E, 1.88), (Missing, -37.4, -12.63, E, 1.6),
        (LiveRail, -19.6, -6.4, W, 1.1), (LiveRail, -19.6, -21.7, W, 1.1), (NewsBoard, -34.9, -18.5, S, 2.4), (SoupMenu, -33.4, -19.1, S, 0.62), (LayersA, -35.3, -20.1, E, 1.5), (LayersB, -35.3, -21.05, E, 1.62),
        // On the way down.
        (LayersB, -27.7, 2.3, E, 2.5), (LayersC, -27.7, 3.2, E, 2.9), (Hoarding, -25.4, 2.6, W, 2.75), (TagVex, -25.4, 5.4, W, 4.0), (TagZek, -27.7, 6.6, E, 4.6), (LayersA, -27.7, 8.6, E, 5.5),
        // Layer over layer of what was once important.
        (LayersB, -37.4, -28.85, E, 1.62), (TagKept, -35.7, -29.4, S, 1.5), (LayersA, -33.8, -29.4, S, 1.6), (LayersC, -32.86, -29.4, S, 1.66), (Curfew, -31.6, -29.4, S, 1.7),
        (TagEye, -34.6, 0., N, 1.62), (LayersC, -32.2, 0., N, 1.6), (ForgetMore, -31.0, 0., N, 1.6), (Remembers, -29.0, 0., N, 1.55), (TagNull, -19.6, -27.7, W, 1.45),
        // A small hand, and an old one.
        (ChildHouse, -37.4, -5.0, E, 1.28), (ChildFace, -37.4, -4.55, E, 1.14), (ChildTrain, -37.4, -2.0, E, 1.05), (WaterNote, -37.4, -5.42, E, 1.44),
        // The train.
        (Orfeo, -24.0, -14.0, W, 0.4), (TagVex, -24.0, -19.8, W, 0.34), (TagNoah, -24.0, -8.1, W, 0.36), (TagZek, -20.3, -15., E, 0.4), (Blind, -22.2, -6.8, S, 2.1),
        (LineStrip, -23.5, -10., E, 2.14), (LineStrip, -20.9, -18., W, 2.14), (CarNumber, -24.0, -16.9, W, 0.98),
    ]);
    // Where water, rust and smoke have been.
    hang(l, &[
        (DampWall, -37.4, -16.6, E, 3.45), (LimeRun, -37.4, -26.9, E, 1.8), (Soot, -37.4, -7.3, E, 1.7), (DampWall, -30.2, -29.4, S, 3.2), (RustRun, -27.4, -29.4, S, 1.7),
        (DampWall, -32.0, 0., N, 3.75), (LimeRun, -30.1, 0., N, 1.9), (LimeRun, -19.6, -5.4, W, 1.35), (Soot, -19.6, -0.75, W, 1.4), (LimeRun, -19.6, -25.6, W, 1.35),
    ]);
}

fn hall_things(l: &mut Level) {
    use clutter::Piece::*;
    let y = UNDER;
    // Below the catwalk, and along the west wall.
    put(l, y, &[
        (Rack, -17.4, -51.0, E), (Rack, -17.4, -50.0, E), (Shelves, -17.4, -40.0, E), (DrumBlue, -17.3, -53.2, 20.),
        (DrumRed, -17.3, -53.9, 70.), (DrumBlue, -16.7, -53.6, 110.), (OilCan, -16.7, -53.6, 40.),
    ]);
    // The bench of whoever keeps all this alive, and the tools on the wall above it.
    put(l, y, &[
        (Vice, -13.35, -36.72, N), (DrillPress, -11.05, -36.56, N), (Toolbox, -12.3, -36.55, 172.), (OilCan, -12.78, -36.5, 60.),
        (RustCan, -11.95, -36.42, 0.), (OilTin, -11.7, -36.4, 100.), (Stool, -12.5, -37.5, 20.),
        (Can, -14.5, -36.6, N), (StepLadder, -15.6, -36.8, 170.),
    ]);
    for (item, x, h) in [
        (PipeWrench, -13.5, 1.75), (Spanner, -13.25, 1.82), (Hammer, -13.0, 1.78), (Hacksaw, -12.5, 1.98), (Handsaw, -12.45, 1.7),
        (BoltCutters, -11.95, 1.72), (Crowbar, -11.65, 1.8), (Sledgehammer, -11.3, 1.7),
    ] {
        put(l, y + h - 1.7, &[(item, x, -36.2, N)]);
    }
    // North wall.
    put(l, y, &[
        (Drawers, -11.9, -55.5, S), (Cart, -10.4, -55.1, S), (Can, -13.1, -55.3, S), (PartsCrate, -2.5, -55.2, 8.),
        (OldCrate, -1.3, -55.45, 3.), (OldCrate, -1.3, -55.45, -5.), (HoseReel, 0.6, -55.8, S), (Jerrycan, 1.6, -55.55, 0.),
        (Jerrycan, 2.1, -55.55, 12.), (Jerrycan, 2.6, -55.5, -6.), (Chest, 6.4, -55.4, 0.), (Chest, 7.8, -55.4, 3.),
        (Chest, 6.5, -55.4, -4.), (Drill, 8.9, -55.4, 0.), (Toolchest, 10.1, -55.4, 3.), (Welder, 3.6, -55.35, 8.),
    ]);
    // Around the open turbine. Somebody means to come back to it.
    put(l, y, &[
        (StoreCart, 2.75, -50.6, 82.), (Toolbox, 2.7, -50.8, 95.), (Meter, 2.75, -50.2, 60.), (Floodlight, 2.55, -45.3, -131.),
        (StepLadder, -2.45, -48.8, E), (PartsCrate, -3.9, -49.9, 84.), (OldCrate, -4.35, -48.7, 95.), (OldCrate, -4.35, -48.7, 88.),
        (Wetfloor, -4.6, -52.4, 30.), (DrumRed, 3.45, -42.15, 40.), (PartsCrate, 2.6, -41.98, 92.),
    ]);
    // The basin and the corner behind it.
    put(l, y, &[
        (Utility, 11.5, -45.6, W), (Utility, 11.5, -46.3, W), (Tyre, 11.6, -41., 82.), (Lifebuoy, 11.8, -39.6, W), (Waders, 11.5, -42.2, -60.),
        (Propane, 11.5, -38., 0.), (Propane, 11.5, -37.5, 30.), (Propane, 11.5, -36.9, 60.), (Handtruck, 9.6, -36.7, -170.),
    ]);
    // Whoever sleeps above the heads of the guards has left in a hurry.
    put(l, CATWALK[0].2 .1, &[(Thermos, -17.55, -54.9, 40.), (Books, -17.5, -52.95, 75.), (OilTin, -17.45, -46.0, 10.), (RustCan, -17.25, -46.15, 0.)]);
    // What the machines are called, and what one must not do to them.
    let hang = |l: &mut Level, list: &[(clutter::Piece, f32, f32, f32, f32)]| {
        for &(item, x, z, deg, h) in list {
            let clutter::Rest::Hung(own) = item.rest() else { panic!("{item:?} does not hang") };
            put(l, y + h - own, &[(item, x, z, deg)]);
        }
    };
    hang(l, &[
        (HighVolts, 3.62, -36.2, N, 2.06), (Clock, 11.8, -48.2, W, 2.06), (DoNotStart, 0.1, -36.85, N, 1.36), (TypePlate, -6.05, -43.62, W, 0.34),
        // Water, rust and a fire that was put out in time.
        (DampWall, -17.8, -52.2, E, 4.55), (LimeRun, -17.8, -48.9, E, 4.6), (RustRun, -12.4, -55.8, S, 2.2), (LimeRun, 0.35, -55.8, S, 2.3),
        (RustRun, 5.85, -55.8, S, 2.1), (Soot, -0.75, -36.2, N, 3.2), (DampWall, 8.6, -36.2, N, 2.5), (LimeRun, 10.5, -36.2, N, 1.9), (DampWall, 11.8, -43.6, W, 2.9),
        (RustRun, 11.8, -40.7, W, 1.5), (LimeRun, 11.8, -52.0, W, 3.6), (TagMoth, -17.8, -44.95, E, 1.45), (TagLuz, 11.8, -36.95, W, 1.7),
    ]);
    // The tank for the oil stands further back than its tray.
    l.things.push(clutter::Thing { item: TypePlate, p: V(-13.36, y + 0.63, -46.483), turn: 0., fit: clutter::Fit::Instead });
    // Standing on the ground of the basin, up to its shoulders in water.
    clutter::shelve(l, DrumBlue, V(10.45, SUMP_FLOOR, -43.35), 0.);
    // The cabin.
    put(l, y, &[
        (Cabinet, 11.5, -48.2, W), (Kettle, 11.5, -48.2, -60.), (Bureau, 8.95, -50.1, E), (RadioSet, 8.8, -50.55, E),
        (Notebook, 9.0, -49.9, 80.), (Thermos, 8.75, -49.6, 0.), (Chair, 9.85, -50.1, W), (Powerbox, 11.8, -49.4, W), (Extinguisher, 8.2, -47.25, W),
        (Clipboard, 9.15, -50.4, 105.), (Binder, 8.72, -49.35, 20.),
        // Somebody has carried an armchair down four storeys, and never told anybody why.
        (Armchair, 11.2, -50.72, -74.), (OldCrate, 11.52, -49.78, W), (Boombox, 11.62, -49.76, W), (RustCan, 11.36, -49.6, 0.),
    ]);
    // On the inside of the door, which nobody shuts.
    l.things.push(clutter::Thing { item: Dartboard, p: V(8.86, y + 1.38, -47.19), turn: N.to_radians(), fit: clutter::Fit::Instead });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn out_of_the_carriage_one_walks_straight_onto_the_platform() {
        use crate::physics::{body, stride, HUMAN};
        for z in [-18., -10.] {
            let mut b = body(V(-22.2, CAR.0 .1 + 0.201, z));
            b.ground = true;
            for _ in 0..90 {
                b.v = V(-5., b.v.1, 0.);
                stride(&mut b, HUMAN, &level().w, 1. / 120.);
            }
            assert!(b.p.0 < EDGE - 0.6 && (b.p.1 - UNDER).abs() < 0.03, "stuck at {:?}", b.p);
        }
    }
    #[test]
    fn below_the_street_only_the_stairs_lead_the_eye_outside() {
        // The doors are no part of these boxes, as if all of them stood open.
        let w: Vec<Block> = level().w.iter().filter(|b| b.p.1 - b.h.1 < 0.4).cloned().collect();
        for [x0, x1, z0, z1] in CLOSED.into_iter().chain(BELOW) {
            for i in 0..48 {
                let part = |n: i32, of: i32| (n as f32 + 0.5) / of as f32;
                let eye = V(x0 + (x1 - x0) * part(i % 8, 8), UNDER + [1., 1.62, 4.4][i as usize % 3], z0 + (z1 - z0) * part(i / 8, 6));
                // Nobody stands inside a machine, or in the ground beside a corridor.
                if w.iter().any(|b| b.holds(eye)) || below(&w, eye, 6.5) > 6. {
                    continue;
                }
                assert!(buried(eye, |_, _| false), "{eye:?}");
                for n in 0..300 {
                    let up = 1. - 2. * part(n, 300);
                    let (s, c) = (n as f32 * 2.399_963 + i as f32).sin_cos();
                    let flat = (1. - up * up).sqrt();
                    let d = V(flat * c, up, flat * s);
                    let end = eye + d * wall(&w, eye, d);
                    if end.1 < 0.31 {
                        continue;
                    }
                    // The air shaft and the lift shaft go up through the tower, and are closed there.
                    let shaft = [[-17.9, -16.2, -44.3, -43.1], [14.05, 17.95, -69.95, -65.95]].iter().any(|r: &[f32; 4]| end.0 > r[0] && end.0 < r[1] && end.2 > r[2] && end.2 < r[3]);
                    let mouth = eye + d * ((MOUTH.0.2 - eye.2) / d.2);
                    let stairs = x1 < -17. && d.2 > 0. && (mouth - MOUTH.0).len() < MOUTH.1;
                    assert!(shaft || stairs, "from {eye:?} one sees {end:?}");
                }
            }
        }
    }
}

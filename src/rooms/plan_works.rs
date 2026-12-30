//! Maintenance, the changing room, the goods lift and the old kennels: what stands where.
//!
//! These are the rooms between the rooms. Everybody who works below the street comes through
//! here twice a day and nobody looks at them. The walls and doors are in `undercity` (level.rs),
//! what it looks like is in look_works.rs.
//!
//! ```text
//! corridor, north is up                       behind the hall, x -18 to -12 and 12 to 18
//!
//!  stop ====rails====================== door    stairs                 cage  |  goods lift
//!    lockers   |  bag, cans, crate   pipes      hooks, helmets         bars  |  hatching
//!  utility     '---channel---------------       lockers  .  trough     shelves  .  drums
//!  table  .  drum         motor   wheel         bench    .             .        .  crates
//!  shelves   cement                             clock  door  board     door     .  waste chute
//!  valve   boards, trolley
//!        door to the station
//! ```
use super::*;

const Y0: f32 = UNDER;

/// A channel in the floor of the corridor, under gratings. It turns with the corridor.
pub const CHANNEL: [[f32; 4]; 2] = [[-26.15, -25.85, -41.42, -30.8], [-25.85, -18.5, -41.42, -41.12]];
/// Where it is blocked the water stands, and somebody has laid boards.
pub const BOARDS: (V, V) = (V(-25.78, Y0, -37.7), V(-25.22, Y0 + 0.06, -34.1));
/// The rails of the wagon end here.
pub const STOP: (V, V) = (V(-27.78, Y0, -42.5), V(-27.3, Y0 + 0.62, -41.5));
/// Two cable drums: one that is still needed, and one that has become a table.
pub const DRUM: (V, V) = (V(-24.97, Y0, -39.78), V(-24.2, Y0 + 1.3, -38.48));
pub const TABLE: (V, V) = (V(-27.82, Y0, -39.37), V(-26.92, Y0 + 0.6, -38.47));
/// Lockers for whoever works here, with a number on every door.
pub const LOCKERS: (V, V) = (V(-26.72, Y0, -43.84), V(-24.72, Y0 + 1.95, -43.34));
/// A motor on a pallet and the wheel that belongs to it, leaning on the wall.
pub const MOTOR: (V, V) = (V(-23.3, Y0, -41.06), V(-21.9, Y0 + 0.95, -40.2));
pub const WHEEL: (V, V) = (V(-21.5, Y0, -40.5), V(-20.5, Y0 + 1., -40.17));
/// Arms on the wall with pipes of every kind.
pub const PIPES: (V, V) = (V(-21.5, Y0, -43.84), V(-18.7, Y0 + 1.8, -43.42));

/// The changing room: lockers, a bench in front of them, and a trough to wash in.
pub const CHANGE: (V, V) = (V(-17.84, Y0, -61.), V(-17.34, Y0 + 1.95, -57.8));
pub const BENCH: (V, V) = (V(-16.5, Y0, -60.6), V(-16.14, Y0 + 0.46, -58.2));
pub const TROUGH: (V, V) = (V(-12.72, Y0, -60.75), V(-12.16, Y0 + 0.88, -58.65));

/// Next to the lift: the bars of the kennel, its gate, its roof and the bed at the back.
pub const BARS: (V, V) = (V(12.15, Y0, -66.2), V(12.92, Y0 + 2.5, -66.13));
pub const GATE: (V, V) = (V(13.79, Y0 + 0.05, -67.12), V(13.86, Y0 + 2.15, -66.2));
pub const CAGE: (V, V) = (V(12.15, Y0 + 2.5, -69.85), V(13.9, Y0 + 2.56, -66.1));
pub const COT: (V, V) = (V(12.2, Y0, -69.8), V(13.86, Y0 + 0.28, -68.95));
/// The rubbish of twenty-five storeys comes down here, into a container.
pub const BIN: (V, V) = (V(16.52, Y0, -55.6), V(17.82, Y0 + 1.2, -53.95));
pub const CHUTE: (V, V) = (V(16.78, Y0 + 2.05, -55.15), V(17.58, -0.1, -54.4));
/// A pallet of drums, with the truck still below it.
pub const LOAD: (V, V) = (V(16.55, Y0, -62.35), V(17.75, Y0 + 0.23, -61.15));
pub const TRUCK: (V, V) = (V(16.86, Y0, -61.15), V(17.44, Y0 + 0.3, -60.8));

/// Small lamps with a cage around them: the place and the direction they look.
pub const LAMPS: [(V, V); 4] = [
    (V(-12.18, Y0 + 2.2, -59.7), V(-1., 0., 0.)),
    (V(13.02, Y0 + 2.28, -69.82), V(0., 0., 1.)),
    (V(-24.18, Y0 + 2.2, -36.9), V(-1., 0., 0.)),
    (V(17.36, Y0 + 2.62, -65.88), V(0., 0., 1.)),
];

/// Boxes with a look of their own.
pub const WORKS: &[(Kind, V, V)] = {
    use Kind::*;
    &[
        (Wood, BOARDS.0, BOARDS.1),
        (Fitting, STOP.0, STOP.1),
        (Fitting, DRUM.0, DRUM.1),
        (Fitting, TABLE.0, TABLE.1),
        (Fitting, LOCKERS.0, LOCKERS.1),
        (Fitting, MOTOR.0, MOTOR.1),
        (Fitting, WHEEL.0, WHEEL.1),
        (Fitting, PIPES.0, PIPES.1),
        (Fitting, CHANGE.0, CHANGE.1),
        (Fitting, BENCH.0, BENCH.1),
        (Fitting, TROUGH.0, TROUGH.1),
        (Rail, BARS.0, BARS.1),
        (Rail, GATE.0, GATE.1),
        (Grid, CAGE.0, CAGE.1),
        (Wood, COT.0, COT.1),
        (Fitting, BIN.0, BIN.1),
        (Fitting, CHUTE.0, CHUTE.1),
        (Fitting, LOAD.0, LOAD.1),
        (Fitting, TRUCK.0, TRUCK.1),
    ]
};

pub fn change(l: &mut Level) {
    let (c, y) = (Circuit::Station, UNDER);
    for &(kind, a, b) in WORKS {
        l.solid(kind, a, b);
    }
    let [north, east] = CHANNEL;
    l.slab(Kind::Concrete, [-28., -24., -44., -30.], y, 0.4, &[north, [east[0], -24., east[2], east[3]]]);
    l.slab(Kind::Concrete, [-24., -18., -44., -40.], y, 0.4, &[[-24., east[1], east[2], east[3]]]);
    for r in CHANNEL {
        l.slab(Kind::Concrete, r, y - 0.26, 0.14, &[]);
        l.slab(Kind::Grid, r, y, 0.04, &[]);
    }
    for ((p, out), (color, reach, power, low, high)) in LAMPS.into_iter().zip([
        // Over the trough, in the kennel, and where the corridor is darkest.
        (0xffbe78, 4.6, 0.55, V(-17.9, y - 0.1, -61.95), V(-12.1, y + 5.8, -56.1)),
        (0xffa850, 6.5, 0.42, V(11.9, y - 0.1, -69.9), V(18., y + 4.5, -58.)),
        (0xffb060, 4.8, 0.4, V(-27.9, y - 0.35, -43.9), V(-24., y + 4.9, -30.1)),
        // Beside the goods lift.
        (0xffb868, 5.5, 0.42, V(12.1, y - 0.1, -65.95), V(17.95, y + 5.8, -57.)),
    ]) {
        l.lamps.push(Lamp { p: p + out * 0.16, color, reach, power, circuit: c, min: low, max: high, form: Form::Bulb, flicker: 0. });
    }
    // The corridor has three lamps. They hang high enough to show the pipes from above.
    for (x, z, low, high) in [
        (-26., -34.7, V(-28.15, y - 0.3, -44.15), V(-23.85, -1.1, -29.85)), (-26., -41.3, V(-28.15, y - 0.3, -44.15), V(-17.85, -1.1, -29.85)),
        (-21., -42., V(-28.15, y - 0.3, -44.15), V(-17.85, -1.1, -39.85)),
    ] {
        l.lamps.push(Lamp { p: V(x, -2.2, z), color: 0xffb469, reach: 7.8, power: 0.78, circuit: c, min: low, max: high, form: Form::Shade, flicker: 0. });
    }
}

const E: f32 = 90.;
const W: f32 = -90.;
const N: f32 = 180.;
const S: f32 = 0.;

pub fn furnish(l: &mut Level) {
    use clutter::Piece::*;
    let y = UNDER;
    // The corridor, from the station to the hall.
    put(l, y, &[
        (Shelves, -27.4, -36.2, E), (Shelves, -27.4, -37.4, E), (Toolcart, -24.7, -33.2, W), (Toolbox, -24.7, -33.4, -100.),
        (Cement, -24.6, -38.0, 4.), (Cement, -24.6, -38.0, -5.), (Cement, -24.6, -37.2, 2.), (Utility, -27.4, -40.2, E),
        (Powerbox, -27.4, -34.4, E), (Tub, -19.5, -40.6, 85.), (Bag, -24.2, -43.4, 25.), (Jerrycan, -23.6, -43.6, 10.),
        (Jerrycan, -23.2, -43.6, -8.), (Crate, -22.2, -43.5, 4.), (Ladder, -24.8, -35.2, 85.),
        (RadioSet, -27.5, -39.0, 80.), (Thermos, -27.06, -38.86, 20.), (Stool, -26.5, -38.45, 30.),
    ]);
    // The changing room.
    put(l, y, &[
        (Can, -17.3, -61.5, E), (Bag, -13.6, -61.5, 20.), (Carton, -12.6, -57.2, 5.), (Carton, -12.6, -57.8, -7.), (Carton, -12.6, -57.5, 12.),
        (Extinguisher, -12.5, -61.45, W), (Boots, -16.85, -59.0, 100.), (Clock, -16.35, -56.6, N),
    ]);
    // In front of the goods lift.
    put(l, y, &[
        (Shelves, 12.6, -61.0, E), (Shelves, 12.6, -62.2, E), (Chest, 17.4, -57.0, 90.), (Crate, 17.5, -58.4, 88.), (Crate, 17.5, -58.4, 80.),
        (Tub, 17.5, -59.3, 0.), (Toolbox, 17.4, -57.2, 70.), (Handtruck, 13.0, -58.8, 70.), (Clock, 15., -52.4, N),
        (DrumBlue, 16.86, -62.03, 10.), (DrumRed, 17.44, -62.0, 80.), (DrumBlue, 17.0, -61.45, 200.), (OilCan, 17.44, -62.0, 50.),
        (Bag, 16.86, -54.27, 80.), (Bag, 17.5, -54.42, 200.), (Bag, 16.88, -55.1, 10.), (Carton, 17.5, -55.18, 30.),
        // What the dogs have left.
        (Tyre, 12.75, -68.2, 20.), (Boots, 13.35, -68.35, 200.),
    ]);
    for (item, at, deg) in [
        (Carton, V(-17.6, y + 1.95, -58.5), 10.), (Carton, V(-17.58, y + 1.95, -60.7), 84.),
    ] {
        clutter::shelve(l, item, at, deg);
    }
    let hang = |l: &mut Level, list: &[(clutter::Piece, f32, f32, f32, f32)]| {
        for &(item, x, z, deg, h) in list {
            let clutter::Rest::Hung(own) = item.rest() else { panic!("{item:?} does not hang") };
            put(l, y + h - own, &[(item, x, z, deg)]);
        }
    };
    hang(l, &[
        // Which way, and what one must not do.
        (ToHall, -25.6, -43.4, S, 2.34), (ToTrain, -27.4, -41.75, E, 1.86), (Recall, -27.4, -35.15, E, 1.65), (Danger, -24.4, -35.4, W, 1.7), (HighVolts, -27.4, -34.4, E, 1.14),
        (KeepClear, -27.4, -33.75, E, 0.5), (DoNotStart, -24.6, -31.6, W, 1.5), (StaffOnly, -24.6, -30.9, W, 1.75),
        (ChangingRoom, -13.75, -55.4, S, 1.95), (TimeCards, -17.05, -56.6, N, 1.42), (NoticeBoard, -13.35, -56.6, N, 1.55), (WashHands, -12.6, -58.1, W, 1.8),
        (Recall, -17.4, -57.0, E, 1.65), (Employee, -12.6, -57.0, W, 1.72),
        (GoodsOnly, 17.32, -65.45, S, 1.72), (Beware, 12.6, -65.5, E, 1.55), (WeKeep, 17.4, -60.0, W, 1.65), (ClawWall, 12.6, -67.4, E, 0.62),
        // What water has done.
        (RustRun, -24.6, -32.2, W, 2.2), (LimeRun, -27.4, -31.15, E, 2.3), (DampWall, -24.6, -38.0, W, 2.9), (RustRun, -23.9, -43.4, S, 1.9), (LimeRun, -22.6, -40.6, N, 2.2),
        (LimeRun, -16.6, -61.5, S, 3.1), (DampWall, -17.4, -59.4, E, 3.3), (RustRun, 12.6, -57.6, E, 2.2), (DampWall, 17.4, -57.6, W, 3.0), (LimeRun, 17.4, -63.6, W, 2.4), (RustRun, 12.6, -64.2, E, 2.4),
    ]);
    // On the floor.
    put(l, y, &[
        (Hatching, 14.98, -65.55, S), (Hatching, 16.86, -65.55, S), (WheelMarks, 15.55, -63.4, 0.), (BootMarks, -13.75, -58.9, 40.), (BootMarks, -14.3, -57.3, 15.),
        (ClawFloor, 13.05, -67.2, 10.),
    ]);
    // On the lab floor, in front of the pod: a line for the staff, and why there is one.
    put(l, hunter::KENNEL.1, &[(Hatching, -10.9, -56.62, S), (ClawFloor, -10.75, -55.7, 25.)]);
    // On its bars: who lived here, and who lives here now.
    l.things.push(clutter::Thing { item: DogNames, p: V(12.52, y + 1.52, -66.115), turn: 0., fit: clutter::Fit::Instead });
    // Plates strapped to the pipes.
    for (item, h, z, x) in [(TagSteam, -2.75, -35.2, -27.235), (TagSea, -3.2, -34.0, -27.51), (TagDrain, -3.43, -38.8, -27.59)] {
        l.things.push(clutter::Thing { item, p: V(x, h, z), turn: E.to_radians(), fit: clutter::Fit::Instead });
    }
}

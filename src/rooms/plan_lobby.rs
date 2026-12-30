//! The ground floor: lobby, security office, cafe, stairs and the corridor behind them: what stands where.
//!
//! Two kinds of people come here. Clients buy memories and wait on leather, by the window in
//! the west. Donors sell theirs and wait in the east, on steel, with a number in their hand.
//! Between them everybody passes the gates, which have stood open since the last technician
//! was let go. A guard looks into the bags instead.
use super::*;
// Two of the things have the same names as parts of the level.
use super::{Circuit, Lamp};
use clutter::{hang, mark, put, Fit, Piece::*, Thing};

/// The floor of this storey.
const Y0: f32 = FLOOR[0];
const C: Circuit = Circuit::Lobby;
/// How far the stone stands out from the walls behind it.
const STONE: f32 = 0.03;
/// The north wall of the hall, in front of its stone.
const NORTH: f32 = -61.87;
/// The machines in it (x), where people take out what they have brought.
const TELLERS: [f32; 3] = [-4.95, -3.5, -2.05];
/// Two troughs with trees nobody waters, between the benches around the core. There were four.
const TUBS: [(f32, f32); 2] = [(2.55, -49.4), (-2.55, -54.6)];
/// Directions a thing can face, as in clutter.rs.
const S: f32 = 0.;
const E: f32 = 90.;
const N: f32 = 180.;
const W: f32 = -90.;

pub fn change(l: &mut Level) {
    use Kind::*;
    gates(l);
    // The reception reaches around its staff on both sides.
    for x in [-2.61, 2.61] {
        l.put(Desk, x, Y0, -44.04, V(0.38, 1.12, 1.02));
    }
    // What a queue is told to follow. It leads nowhere any more.
    for x in [-2.55, -0.95] {
        l.put(Rail, x, Y0, -41.5, V(1.5, 0.95, 0.05));
    }
    // Donors: two rows of steel seats in front of the board with the numbers, and a desk to
    // fill in the forms while standing.
    for z in [-40.7, -42.5] {
        l.put(Seat, 15.6, Y0, z, V(2.36, 0.45, 0.5));
    }
    l.put(Desk, 10.2, Y0, -45.66, V(0.96, 1.06, 0.42));
    // A low table between the sofas of the clients.
    l.put(Desk, -15.4, Y0, -42., V(1.2, 0.4, 0.62));
    // Benches around the core. People come to sit near somebody they have sold.
    for (x, z) in [(0., -48.9), (0., -55.1)] {
        l.put(Seat, x, Y0, z, V(2.4, 0.45, 0.55));
    }
    for x in [-3.1, 3.1] {
        l.put(Seat, x, Y0, -52., V(0.55, 0.45, 2.4));
    }
    for (x, z) in TUBS {
        l.put(Planter, x, Y0, z, V(0.72, 0.5, 0.72));
    }
    // As deep as the walls beside their keys. (The kind is that of machines: solid, drawn
    // in look_lobby.rs, no floor to walk on.)
    for x in TELLERS {
        l.put(Fitting, x, Y0, NORTH + 0.17, V(0.7, 2.15, 0.34));
    }
    // Security: a console below the wall of cameras.
    l.put(Desk, -12.9, Y0, -57.42, V(2.6, 0.76, 0.86));
    l.put(Seat, -12.75, Y0, -56.45, V(0.5, 0.45, 0.5));
    // And a table for breaks that last until somebody comes in.
    l.put(Desk, -11.3, Y0, -53.2, V(1.5, 0.75, 0.86));
    for (x, z) in [(-11.62, -52.45), (-10.85, -54.0), (-12.42, -53.35)] {
        l.put(Seat, x, Y0, z, V(0.5, 0.45, 0.5));
    }
    // Cafe: stools at the counter.
    for z in [-56.5, -55.55] {
        l.put(Seat, 15.45, Y0, z, V(0.4, 0.61, 0.4));
    }
    // The two leaves of the main door part in the middle.
    for d in l.doors.iter_mut().filter(|d| d.shut.p.2 > -34.5 && (-2. ..0.).contains(&d.shut.p.0) && d.shut.p.1 < 4.) {
        d.slide = d.slide * -1.;
    }
    cladding(l);
    lamps(l);
}

/// The way in: turnstiles, an arch that looks for metal, a machine that looks into bags.
fn gates(l: &mut Level) {
    use Kind::*;
    // The glass wings of the turnstiles, folded back against their pedestals. Those of the
    // third lane fell shut when its motor died. Whoever breaks the glass still has to duck,
    // because the bar on top of the frame stays.
    for (x, sides) in [(-2.6, &[1.][..]), (-0.9, &[-1., 1.]), (0.9, &[-1.])] {
        for side in sides {
            l.put(Glass, x + side * 0.185, Y0 + 0.2, -37.07, V(0.014, 1.2, 0.56));
        }
    }
    for x in [1.4, 2.1] {
        l.put(Glass, x, Y0 + 0.2, -37.37, V(0.63, 1.2, 0.014));
        l.put(Rail, x, Y0 + 1.4, -37.37, V(0.65, 0.024, 0.024));
    }
    // Which lane is for whom: a box of light on rods, high enough to walk below it.
    l.put(Fitting, 0., Y0 + 2.31, -38.3, V(5.3, 0.36, 0.2));
    // The arch stands beside the guard. Its sides are solid, so is the beam on top.
    for x in [-5.39, -4.51] {
        l.put(Machine, x, Y0, -37.4, V(0.08, 2.14, 0.58));
    }
    l.put(Machine, -4.95, Y0 + 2.14, -37.4, V(0.96, 0.2, 0.58));
    // Bags go through here: a table with rollers, the machine, another table.
    l.put(Machine, 5., Y0, -37.1, V(0.96, 1.34, 1.7));
    l.put(Machine, 5., Y0, -38.27, V(0.72, 0.74, 0.62));
    l.put(Machine, 5., Y0, -35.75, V(0.72, 0.74, 0.98));
    // Whoever is not checked shall not simply walk past.
    for s in [-1., 1.] {
        l.put(Rail, s * 5.86, Y0, -37.4, V(0.7, 1.05, 0.06));
        l.put(Rail, s * 6.22, Y0, -38.5, V(0.06, 1.05, 2.16));
    }
    // The founder, in marble. Clients pass him on their way to the sofas.
    l.put(Marble, -9.2, Y0, -42.6, V(0.46, 1.12, 0.46));
}

/// The same hole without what fills it.
fn open(h: Hole) -> Hole {
    Hole { fill: Fill::Open, ..h }
}

/// Slabs of dark stone in front of the walls that visitors see. The openings are those of the
/// walls behind them, see `lobby` and `headquarters` in level.rs.
fn cladding(l: &mut Level) {
    let span = (Y0, 4.6);
    let h = STONE * 0.5;
    let mut clad = |axis, at, from, to, holes: &[Hole]| {
        let holes: Vec<Hole> = holes.iter().map(|h| open(*h)).collect();
        l.wall(Kind::Marble, axis, at, (from, to), span, STONE, C, &holes);
    };
    // The lobby: below the galleries of the first floor, then its two ends.
    clad(X, -45.9 + h, -17.85, -8.9, &[door(-12., Lock::Staff), crawl(-16.2, true)]);
    clad(X, -45.9 + h, 8.9, 17.85, &[gap(13., 3., 3.), crawl(13.4, false)]);
    let front = [-1., 1.].map(|x| Hole { w: 1.9, h: 2.9, ..door(x, Lock::Free) });
    clad(X, -34.15 - h, -17.85, 17.85, &[front[0], front[1], window(-13., 7., 0.5, 3.2), window(-5.6, 4.6, 0.5, 3.2), window(5.6, 4.6, 0.5, 3.2), window(13., 7., 0.5, 3.2)]);
    clad(Z, -17.85 + h, -45.87, -34.15, &[window(-40., 5., 0.9, 2.4)]);
    clad(Z, 17.85 - h, -45.87, -34.15, &[window(-41.6, 5.4, 0.5, 2.8)]);
    // The hall around the core.
    clad(Z, -8.9 + h, -58.1, -45.87, &[window(-52., 5., 1., 1.8)]);
    clad(Z, 8.9 - h, -58.1, -45.87, &[gap(-52., 6., 3.2)]);
    // The north wall, as far as one can see it from the hall. Beyond that paint has to do.
    clad(X, NORTH - h, -12., 12., &[door(-8., Lock::Staff), door(1., Lock::Free), door(10., Lock::Free)]);
    // The cafe has tiles, as high as a chair can hit the wall.
    let mut tiled = |axis, at, from, to, holes: &[Hole]| {
        let holes: Vec<Hole> = holes.iter().map(|h| open(*h)).collect();
        l.wall(Kind::Tile, axis, at, (from, to), (Y0, Y0 + 1.46), STONE, C, &holes);
    };
    tiled(X, -46.1 - h, 9.1, 17.85, &[gap(13., 3., 3.), crawl(13.4, false)]);
    tiled(X, -57.9 + h, 9.1, 17.85, &[vent(16.), crawl(13.4, false)]);
    tiled(Z, 9.1 + h, -57.87, -46.13, &[gap(-52., 6., 3.2)]);
    tiled(Z, 17.85 - h, -57.87, -46.13, &[window(-52., 5., 0.9, 2.4)]);
}

/// Small lamps that belong to a piece of furniture. What they shine from is drawn with it, so
/// they have no housing of their own ([`Form::Glow`]).
fn lamps(l: &mut Level) {
    // The cafe saves power: its tubes are half as bright as they were, and three tin shades
    // hang low over the counter and one of the tables.
    for lamp in l.lamps.iter_mut().filter(|lamp| lamp.circuit == C && lamp.p.0 > 9. && (-58. ..-46.).contains(&lamp.p.2) && lamp.p.1 < 5.) {
        lamp.power *= 0.6;
    }
    for (x, high, z) in [(16.3, 2.16, -56.35), (16.3, 2.2, -54.1), (12., 2.02, -53.)] {
        l.lamps.push(Lamp {
            p: V(x, Y0 + high, z), color: 0xffb765, reach: 3.4, power: 0.75, circuit: C,
            min: V(9., Y0 - 0.3, -58.), max: V(18., Y0 + 4.6, -46.), form: Form::Shade, flicker: 0.,
        });
    }
    let mut glow = |p: V, color: u32, reach: f32, power: f32| {
        let r = V(reach, 0., reach);
        l.lamps.push(Lamp { p, color, reach, power, circuit: C, min: V(p.0, Y0 - 0.3, p.2) - r, max: V(p.0, p.1 + 0.3, p.2) + r, form: Form::Glow, flicker: 0. });
    };
    // Hidden behind the bronze strip of the reception, washing down its front.
    for x in [-1.95, 0., 1.95] {
        glow(V(x, 1.36, -43.05), 0xffbe80, 1.7, 0.55);
    }
    // The bars under its shelf, on the side of the staff. look_lobby.rs draws them.
    for x in [-1.28, 1.32] {
        glow(V(x, 1.31, -43.61), 0xffcf98, 1.5, 0.34);
    }
    // The standing lamp of the clients, and the one on the reception.
    glow(V(-16.95, 1.78, -39.75), 0xffa860, 3.6, 0.6);
    glow(V(2.35, 1.76, -43.36), 0xd8e0a0, 1.6, 0.4);
    // Over the directory, and in the cage with the weapons.
    glow(V(-6.6, 2.72, -39.36), 0xffd2a0, 2.6, 0.5);
    glow(V(-10., 2.4, -57.14), 0xcfe4f0, 2.4, 0.5);
    // The wall of cameras, the prices of the cafe, the way out.
    glow(V(-12.9, 1.95, -57.4), 0x9fc8d8, 3.6, 0.5);
    glow(V(17.45, 2.5, -56.1), 0xffc078, 2.8, 0.45);
    // The way out, on the front of the duct above the doors. A girder is in its way in the middle.
    glow(V(0.62, 3.25, -35.98), 0x58d088, 2.2, 0.22);
    // Below the light box, as far as its tubes are alive, and between the pedestals of the
    // two lanes that still work: strips of light under their lids.
    for x in [-1.76, 0.] {
        glow(V(x, Y0 + 2.26, -38.3), 0xfff0d2, 3.4, 0.42);
        glow(V(x * 0.995, Y0 + 0.93, -37.4), 0xc8e6d8, 1.5, 0.3);
    }
    // Under the hoods of the two machines that still work, and over the names of the donors.
    // One of the brass shades there has been dark for years.
    for x in [TELLERS[0], TELLERS[2]] {
        glow(V(x, Y0 + 1.96, NORTH + 0.36), 0xffdfae, 1.7, 0.42);
    }
    glow(V(4.5, Y0 + 2.48, NORTH + 0.33), 0xffcf9c, 3.0, 0.7);
    // Candles at the foot of the core. They need no electricity. The lamps hang higher than the
    // flames: close above the stone their mirror images would be two glaring eggs.
    for (x, y, z, power) in [(-0.24, 0.8, -51.02, 0.2), (0.34, 0.68, -50.94, 0.17)] {
        let (p, r) = (V(x, Y0 + y, z), V(2.7, 0., 2.7));
        l.lamps.push(Lamp { p, color: 0xffa65c, reach: 2.7, power, circuit: C, min: V(p.0, Y0 - 0.3, p.2) - r, max: V(p.0, Y0 + 3.1, p.2) + r, form: Form::Glow, flicker: level::FLAME });
    }
    // Monitors shine into the room and not onto themselves.
    if let Some(cameras) = l.lamps.iter_mut().find(|lamp| (lamp.p - V(-12.9, 1.95, -57.4)).len() < 0.01) {
        cameras.min.2 = -57.43;
    }
}

pub fn furnish(l: &mut Level) {
    lobby(l);
    hall(l);
    security(l);
    cafe(l);
    traces(l);
    vendors(l);
}

/// The vending machines, here and in the rest of the city. backrooms.rs says where they stand.
/// What shines in them is a second model in the same place.
fn vendors(l: &mut Level) {
    for unit in vending::machines() {
        let models = [[VendorSlake, VendorSlakeLit], [VendorMnemo, VendorMnemoLit]][vending::brand(unit)];
        for item in models {
            l.things.push(Thing { item, p: unit.at(0., 0., 0.), turn: (unit.turn as f32 * 90.).to_radians(), fit: Fit::Stowed });
        }
    }
}

/// What feet, wheels and coffee have left on the floor.
fn traces(l: &mut Level) {
    mark(l, Y0, &[
        // The queue, one behind the other. The people at the reception stand on two of them.
        (MarkWait, -1.1, -42.05, 3.), (MarkWait, 1.5, -41.8, -5.), (MarkWait, 1.45, -40.35, 4.), (MarkWait, -1.05, -40.6, -2.), (MarkWait, 8.35, -37.95, 0.), (MarkWait, 15.45, -55., -88.),
        (MarkCrackA, -2.1, -36.3, 20.), (MarkCrackB, 5.4, -43.2, 70.), (MarkCrackA, -6.4, -47.6, -35.), (MarkCrackB, 2.6, -47.9, 140.), (MarkCrackA, -8.4, -38.9, 100.), (MarkCrackB, 9.9, -44.2, 10.),
        (MarkCrackA, 5.2, -57.1, -15.), (MarkMend, -5.77, -43.28, 0.), (MarkMend, 5.77, -49.72, 180.), (MarkMend, 10.27, -40.28, 0.),
        // Heels in the lanes, in the doors and at the counter, wheels in the corridor.
        (MarkScuffs, -0.9, -35.7, 90.), (MarkScuffs, 0.85, -39.7, 84.), (MarkScuffs, -4.3, -45.6, 60.), (MarkScuffs, 4.7, -47., 100.), (MarkScuffs, -7.6, -60.4, 4.), (MarkScuffs, 3., -59.7, 176.),
        (MarkScuffs, 10., -60.6, -20.), (MarkScuffs, -12., -45.1, 90.), (MarkScuffs, 15.2, -53.6, 80.), (MarkScuffs, 13., -45.2, 88.), (MarkScuffs, 16., -64.6, 90.), (MarkScuffs, -13.2, -50.9, 30.),
        // Around machines that have been taken away, and where nobody is supposed to park.
        (MarkTape, 10.62, -38.62, 0.), (MarkTape, 10.4, -64.2, 0.), (MarkTape, 8.6, -66.2, 180.), (MarkTape, 15.3, -64.8, 90.),
        (MarkRings, -9.9, -44.6, 40.), (MarkRings, 13.5, -51., 10.), (MarkRings, 14.4, -55.8, 160.), (MarkRings, -2.2, -59.1, 70.), (MarkRings, -14.7, -49.9, 200.),
    ]);
}

fn lobby(l: &mut Level) {
    put(l, Y0, &[
        // Reception. The staff stand behind it, to the north, and so does everything they use.
        (DeskB, -1.3, -43.87, N), (DeskA, 1.35, -43.88, N), (Forms, -0.55, -43.35, S), (BankerLamp, 2.35, -43.36, 10.), (Clipboard, 0.75, -43.36, 170.),
        (Pens, 1.15, -43.33, 20.), (DeskBin, 0.78, -44.45, 8.), (Wetfloor, -5.2, -45.2, 25.),
        // Clients: a rug, a lamp, last year's magazines.
        (RugGrey, -15.4, -42., S), (LoungeLamp, -16.95, -39.75, 78.), (Magazines, -15.4, -42., 6.), (Sidetable, -14.05, -40.4, 90.), (Thermos, -14.05, -40.4, 0.),
        (Potplant, -17.35, -37.65, 60.), (OfficeTree, -13.6, -45.2, 40.),
        // Donors: a stand with forms, and a bin for those who thought better of it.
        (Forms, 10.2, -45.64, S), (SlimBin, 11.05, -45.6, S), (Suitcase, 16.95, -41.35, 24.), (LaptopBag, 14.5, -40.05, 60.),
        // The gates. A lamp shows what is in the bag on the belt.
        (XrayScreen, 5.32, -37.3, E), (LaptopBag, 5., -35.6, 84.), (SlimBin, 3.75, -36.6, 90.),
        (Potplant, -8.4, -45.4, 0.), (Potplant, 8.4, -45.4, 70.), (Potplant, -3.6, -34.7, 20.), (OfficeTree, 3.6, -34.7, 140.),
        // The founder, a banner, and the machines that were to replace the reception.
        (Bust, -9.2, -42.6, 24.), (RollUp, -4.45, -43.9, 7.), (Kiosk, 8.35, -38.75, 4.), (KioskDead, 9.45, -38.7, -7.),
    ]);
    // These two hang from something that is no wall.
    for (item, p) in [(LaneSign, V(0., Y0 + 2.49, -38.3)), (PaperBroken, V(1.42, Y0 + 1.29, -37.35))] {
        l.things.push(Thing { item, p, turn: 0., fit: Fit::Stowed });
    }
    hang(l, Y0, &[
        (SteelLogo, 0., -43.0, 0.58, S), (FloorDirectory, -6.6, -39.4, 1.55, S), (FirePlan, -10.4, -45.6, 1.5, S), (SignClients, -14.35, -45.6, 1.95, S),
        (SignDonors, 10.2, -45.6, 1.95, S), (SellMemory, 17.6, -45.2, 1.6, W), (Consent, 9.45, -45.6, 1.62, S), (ExitBox, 0.62, -35.7, 2.79, N),
        (Remembers, 6.6, -39.4, 1.7, S), (Clock, -16.95, -45.6, 2.36, S), (SignXray, 4.35, -37.4, 0.95, W),
        (OverSecurity, -10.2, -45.6, 2.2, S), (Plate05, -13.12, -45.6, 1.52, S), (QueueBoard, 15.75, -45.6, 2.4, S),
    ]);
}

/// The hall around the core, and the corridor north of it.
fn hall(l: &mut Level) {
    hang(l, Y0, &[
        // Where clients keep what they do not trust the archive with.
        (VaultWall, -8.6, -57.2, 1.32, E), (VaultWall, -8.6, -55.7, 1.32, E), (VaultWall, -8.6, -47.6, 1.32, E), (SignVaults, -8.6, -56.45, 2.62, E),
        (VaultWall, 8.6, -57.2, 1.32, W), (VaultWall, 8.6, -55.75, 1.32, W), (VaultWall, 8.6, -47.6, 1.32, W), (SignVaults, 8.6, -56.45, 2.62, W),
        (CorkBoard, -6.42, -61.6, 1.5, S), (FirePlan, -9.6, -61.6, 1.5, S), (ExitBox, -1.12, -61.6, 2.14, S),
        // Who has given something, and how much.
        (NamesA, 3.78, -61.6, 1.36, S), (NamesB, 5.4, -61.6, 1.36, S), (NamesC, 7.02, -61.6, 1.36, S), (NamesSlogan, 5.4, -61.6, 2.32, S), (NamesLight, 4.42, -61.6, 2.53, S), (NamesLight, 6.38, -61.6, 2.53, S),
        // The way.
        (Plate01, -16.1, -61.6, 1.52, S), (Plate02, -9.12, -61.6, 1.52, S), (Plate03, -0.12, -61.6, 1.52, S), (Plate04, 8.88, -61.6, 1.52, S),
        (FlagStair, -13.85, -61.6, 2.34, S), (FlagLockers, -0.12, -61.6, 2.34, S), (FlagStore, 11.15, -61.6, 2.34, S), (FlagLift, 13.7, -61.6, 2.34, S), (Storey0, -17.05, -61.6, 1.6, S),
    ]);
    // The machines, and what shines in two of them. The sign hangs from the ceiling.
    let standing = |item, x: f32, y: f32, z: f32| Thing { item, p: V(x, Y0 + y, z), turn: 0., fit: Fit::Stowed };
    let [a, b, c] = TELLERS;
    l.things.extend([(TellerA, a), (TellerALit, a), (TellerB, b), (TellerC, c), (TellerCLit, c)].map(|(item, x)| standing(item, x, 0., NORTH)));
    l.things.extend([standing(CrossSign, 0., 2.68, -58.85), standing(Receipts, -3.3, 0., NORTH + 0.36), standing(NamesFallen, 6.4, 0., NORTH)]);
    // The shelves in the locker room (level.rs, drawn in look_lobby.rs).
    for (item, x) in [(LinenA, -2.6), (LinenB, -1.2), (LinenC, 3.4), (LinenA, 4.8)] {
        l.things.push(Thing { item, p: V(x, Y0, -69.3), turn: 0., fit: Fit::Stowed });
    }
    put(l, Y0, &[(Boots, -2.25, -68.72, 12.), (Boots, 3.05, -68.75, -30.), (Bag, 5.35, -67.6, 60.), (Tub, 2.35, -69.4, 4.)]);
    // Who waits at the core. Somebody sleeps on the western bench, and has gone to wash.
    put(l, Y0, &[(Suitcase, -3.62, -52.75, 84.), (Boots, -3.05, -53.42, 200.), (Thermos, -3.12, -51.15, 40.), (Magazines, 0.55, -55.1, 176.), (Can, 5.9, -57.4, 30.)]);
    // Where the corridor is only for staff. Donors go up lying down, and what the guards take off
    // goes down once a week, if somebody remembers.
    let bed = standing(Gurney, 17.42, 0., -62.35);
    l.things.push(bed);
    // One stands on the mattress, not on the rail beside it.
    l.w.push(Block { p: bed.p + Y * 0.36, h: V(0.35, 0.36, 0.97), kind: Kind::Prop });
    put(l, Y0, &[(DripStand, 17.52, -63.75, 0.), (Laundry, -17.38, -59.0, 86.), (Bag, -17.3, -60.1, 40.)]);
    // What people bring to the core.
    l.things.extend([Shrine, ShrineLit].map(|item| standing(item, 0., 0., -52.)));
    for (i, (x, z)) in TUBS.into_iter().enumerate() {
        l.things.push(Thing { item: DeadTree, p: V(x, Y0 + 0.43, z), turn: 1.9 * i as f32, fit: Fit::Stowed });
    }
    // Up on the landing around the core, where the technicians used to stand.
    put(l, 3.2, &[(Toolbox, -1.62, -50.45, 24.)]);
    put(l, Y0, &[
        (SlimBin, 8.45, -58.6, W), (SlimBin, 2.52, -61.6, S),
    ]);
}

fn security(l: &mut Level) {
    put(l, Y0, &[
        // The console. Whoever sits there looks north, at the cameras.
        (DeskB, -12.9, -57.36, S), (Thermos, -14.0, -57.2, 0.), (DeskBin, -11.3, -56.7, 70.),
        // The old desk by the window.
        (DeskC, -16.78, -53.25, E), (ArmLamp, -16.95, -50.3, 60.), (Clipboard, -16.55, -51.4, 80.), (Pens, -17.05, -51.2, 100.),
        // Lockers beside the door, and what has to be at hand.
        (LockerRow, -14.7, -46.5, N), (Extinguisher, -13.45, -46.6, N), (Boots, -15.5, -47.35, 150.),
        // The table. Black is winning, and it has been black's move for two days.
        (Chess, -11.5, -53.2, 12.), (Thermos, -11.02, -53.46, 0.), (Food, -10.82, -53.1, 97.),
        (Drawers, -17.3, -56.2, E), (Cabinet, -9.5, -48.55, W), (Boombox, -9.45, -48.64, W), (Thermos, -9.5, -48.17, 60.),
        (Chest, -9.6, -55.0, 90.), (Chest, -9.6, -55.0, 87.), (Medkit, -9.6, -55.2, 80.), (Carton, -9.7, -47.6, 0.), (Crt, -9.6, -53.7, W), (StepLadder, -9.75, -51.6, 75.),
    ]);
    hang(l, Y0, &[
        (CameraWall, -12.9, -57.5, 1.86, S), (Dartboard, -16.35, -46.6, 1.73, N), (SignArmoury, -10., -57.6, 2.45, S), (CorkBoard, -9.5, -47.0, 1.55, W),
        (CoatHooks, -13.45, -46.5, 1.78, N), (CoatDark, -13.47, -46.5, 1.21, N), (FirePlan, -10.75, -46.5, 1.5, N),
    ]);
}

fn cafe(l: &mut Level) {
    put(l, Y0, &[
        (Coffee, 10.5, -57.1, S), (Teaset, 16.45, -56.7, 95.), (Register, 16.4, -55.15, W), (Food, 16.45, -55.85, 80.), (Boombox, 16.5, -52.95, W),
        (Crate, 17.5, -54.1, E), (Crate, 17.5, -54.1, 84.), (Crate, 17.5, -53.4, 95.), (Thermos, 12.25, -53.2, 70.), (Thermos, 15.3, -49.32, 0.),
        (Notebook, 11.85, -52.8, 100.), (Laptop, 15.0, -49.0, W), (Wetfloor, 13.6, -55.6, 70.),
        (SlimBin, 9.45, -48.3, E), (SlimBin, 9.45, -47.6, E), (OfficeTree, 17.3, -46.9, 200.), (ServiceCartB, 12.75, -57.3, 88.),
    ]);
    hang(l, Y0, &[
        (MenuBoard, 17.5, -56.15, 2.3, W), (OldLobby, 13.25, -57.5, 1.74, S), (MarkGone, 12.2, -57.5, 1.86, S), (Picture, 17.4, -48.5, 1.88, W),
        (CorkBoard, 10.2, -46.5, 1.44, N), (SignStaff, 17.5, -57.6, 1.6, W),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a guard walks from one side of the gates to the other.
    fn through(x: f32) -> f32 {
        let (a, b) = (V(x, Y0, -35.6), V(x, Y0, -39.6));
        let way = level().nav.path(a, b).unwrap_or_else(|| panic!("no way from {a:?} to {b:?}"));
        let mut from = a;
        way.iter().map(|p| std::mem::replace(&mut from, *p)).zip(&way).map(|(a, b)| (*b - a).len()).sum()
    }

    #[test]
    fn two_lanes_and_the_arch_are_open_and_the_third_lane_is_shut() {
        for x in [-4.95, -1.75, 0., 3.7] {
            assert!(through(x) < 5., "{x}: {}", through(x));
        }
        assert!(through(1.75) > 5.5, "{}", through(1.75));
    }

    #[test]
    fn whoever_breaks_the_shut_lane_still_has_to_duck() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.iter_mut().for_each(|who| who.hp = 0);
        g.b.p = V(1.4, Y0 + 0.01, -36.6);
        g.yaw = 0.;
        let walk = |g: &mut Game, crouch: bool| {
            let mut keys = [0; 512];
            keys[26] = 1;
            keys[224] = crouch as u8;
            (0..150).for_each(|_| g.tick(1. / 120., &keys));
            g.b.p.2
        };
        assert!(walk(&mut g, true) > -37.2, "through whole glass");
        g.shatter_near(V(1.4, Y0 + 0.8, -37.2), 0.3, 1.);
        // A step back, and time to stand up.
        g.b.p = V(1.4, Y0 + 0.01, -36.5);
        crate::tests::run(&mut g, 0.6);
        assert!(walk(&mut g, false) > -37.2, "upright through the bar");
        assert!(walk(&mut g, true) < -38., "stuck at {:?}", g.b.p);
    }

    #[test]
    fn one_runs_into_the_machines_on_the_north_wall_where_one_sees_them() {
        let l = level();
        for x in TELLERS {
            let seen = l.things.iter().find(|t| matches!(t.item, TellerA | TellerB | TellerC) && (t.p.0 - x).abs() < 0.01);
            let seen = seen.expect("no machine").bounds();
            let felt = l.w.iter().find(|s| s.kind == Kind::Fitting && (s.p - seen.p).flat().len() < 0.02);
            let felt = felt.unwrap_or_else(|| panic!("a machine made of air at {x}"));
            // The hood reaches out over whoever stands there, by a hand on both sides. The model
            // stands on the floor, although it counts as something that hangs on the wall.
            assert!((seen.h.0 - felt.h.0).abs() < 0.1 && (seen.h.1 - felt.h.1).abs() < 0.03, "{seen:?} {felt:?}");
            assert!(felt.p.1 - felt.h.1 < Y0 + 0.01, "{felt:?}");
        }
    }

    #[test]
    fn nobody_is_fenced_in_between_the_benches_the_trees_and_the_candles() {
        for (x, z) in [(1., -1.), (1., 1.), (-1., -1.), (-1., 1.)] {
            let (a, b) = (V(x * 1.6, Y0, -52. + z * 1.6), V(x * 4.6, Y0, -52. + z * 4.6));
            let way = level().nav.path(a, b).unwrap_or_else(|| panic!("no way out at {a:?}"));
            let long = [a].iter().chain(&way).zip(&way).map(|(p, q)| (*q - *p).len()).sum::<f32>();
            // Around the planter, which people on their way used to walk through.
            assert!(long < (b - a).len() * 1.6, "{a:?}: {long}");
        }
    }

    #[test]
    fn the_candles_at_the_core_need_no_electricity_and_light_a_bottle() {
        let mut g = Game::new();
        g.menu = false;
        let near = |l: &Lamp| l.flicker == level::FLAME && (l.p - V(0., Y0, -51.)).flat().len() < 1.;
        let candles: Vec<usize> = (0..level().lamps.len()).filter(|i| near(&level().lamps[*i])).collect();
        assert_eq!(candles.len(), 2);
        g.power.iter_mut().for_each(|on| *on = false);
        g.generator = false;
        assert!(candles.iter().all(|i| g.lit(*i)));
        let i = g.bits.iter().position(|b| b.kind == toss::Junk::Bottle).unwrap();
        g.grasp(i);
        g.b.p = V(0.2, Y0 + 0.01, -49.9);
        assert!(g.flame_at_hand());
    }

    #[test]
    fn whoever_waits_at_the_reception_does_not_stand_in_the_queue_ropes() {
        let l = level();
        for s in l.cast.iter().flat_map(|s| &s.route).filter(|p| (Y0 - 0.1..1.).contains(&p.p.1) && p.p.2 < -34. && p.p.2 > -46.) {
            let body = Block::new(s.p + Y * 0.9, V(0.3, 0.8, 0.3));
            assert!(!l.w.iter().any(|w| w.kind == Kind::Rail && w.overlaps(body)), "{:?}", s.p);
        }
    }
}

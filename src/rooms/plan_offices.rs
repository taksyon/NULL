//! The first floor: open-plan office, records and the meeting room: what stands where.
//!
//! Memories are paid for here. Forty people used to do the billing, now a handful do, between
//! desks of others that nobody has cleared. The desks stand in pairs, back to back, with a wall
//! of cloth between them and wings at their sides, so whoever crouches gets from one end of the
//! hall to the other unseen, and whoever sits there does not see who stands behind him.
use super::*;
// Two of the things have the same names as parts of the level.
use super::{Circuit, Lamp};
use clutter::{hang, mark, put, Fit, Piece::*, Thing};

/// The floor of this storey.
const Y1: f32 = FLOOR[1];
const C: Circuit = Circuit::Offices;
/// How far the panels stand out from the walls, and how high they reach.
const PANEL: f32 = 0.03;
const HIGH: f32 = 2.72;
/// Directions a thing can face, as in clutter.rs.
const S: f32 = 0.;
const E: f32 = 90.;
const N: f32 = 180.;
const W: f32 = -90.;

pub fn change(l: &mut Level) {
    use Kind::*;
    // The other halves of the double desks. The first halves and the cloth walls behind them
    // are in level.rs.
    for (x, z) in [(-14.5, -41.89), (-9.5, -41.89), (14.5, -41.89), (-9.5, -36.39), (9.5, -36.39)] {
        l.put(Desk, x, Y1, z, V(2., 0.75, 0.9));
    }
    for (x, z) in [(-9.5, -40.99), (14.5, -40.99), (-9.5, -35.49), (-1.1, -38.95), (0.9, -41.05)] {
        l.put(Seat, x, Y1, z, V(0.55, 0.5, 0.55));
    }
    // Lower wings of cloth at the sides, as long as there are desks beside them.
    for (x, z, south) in [(-14.5, -42.4, true), (-9.5, -42.4, true), (9.5, -42.4, false), (14.5, -42.4, true), (-14.5, -36.9, false), (-9.5, -36.9, true), (9.5, -36.9, true), (14.5, -36.9, false)] {
        for side in [-1., 1.] {
            let (from, to) = (z - 0.9, if south { z + 0.9 } else { z - 0.05 });
            l.put(Panel, x + side * 1.19, Y1, (from + to) * 0.5, V(0.06, 1.18, to - from));
        }
    }
    // A sofa for the break, with its back to the city.
    l.put(Seat, -2.35, Y1, -34.85, V(1.85, 0.7, 0.85));
    l.put(Desk, -2.4, Y1, -36.05, V(1.1, 0.42, 0.6));
    // Paper on its way to the shredder, as high as somebody who crouches.
    l.put(Fitting, 3.6, Y1, -42.9, V(1.66, 0.8, 0.88));
    // Four columns carry the laboratories.
    for x in [-6.6, 6.6] {
        for z in [-42.4, -37.2] {
            l.put(Concrete, x, Y1, z, V(0.56, 4.6, 0.56));
        }
    }
    // Filing cabinets, two of them with a drawer that no longer closes. Water. (The kind is
    // that of machines in the back rooms: solid, drawn in look_offices.rs, no floor to walk on.)
    for (x, z, size) in [
        (-13.2, -45.56, V(1.88, 1.33, 0.62)), (-12.5, -45.05, V(0.44, 0.28, 0.4)), (12.95, -45.56, V(1.41, 1.33, 0.62)), (9.5, -42.1, V(1.8, 1.02, 0.46)), (9.05, -41.69, V(0.84, 0.3, 0.36)),
        (-6.14, -42.4, V(0.34, 1.3, 0.34)),
    ] {
        let up = match size.1 {
            s if s < 0.29 => 0.98,
            s if s < 0.31 => 0.68,
            _ => 0.,
        };
        l.put(Fitting, x, Y1 + up, z, size);
    }
    // Records: more carriages, pushed against those that are there.
    for z in [-53.69, -50.31] {
        l.put(Rack, -14.6, Y1, z, V(4.2, 2.3, 0.7));
    }
    // A sideboard in the meeting room.
    l.put(Desk, 15.6, Y1, -46.38, V(2.2, 0.8, 0.44));
    // Cupboards on the wall above the counter of the print shop.
    l.put(Fitting, -9., Y1 + 1.5, -69.68, V(2.8, 0.66, 0.34));
    panels(l);
    lamps(l);
}

/// The same hole without what fills it.
fn open(h: Hole) -> Hole {
    Hole { fill: Fill::Open, ..h }
}

/// Panels in front of the raw walls, up to where the ducts begin. The openings are those of the
/// walls behind them, see `offices` and `headquarters` in level.rs.
fn panels(l: &mut Level) {
    let h = PANEL * 0.5;
    let mut clad = |axis, at, from, to, holes: &[Hole]| {
        let holes: Vec<Hole> = holes.iter().map(|h| open(*h)).collect();
        l.wall(Kind::Panel, axis, at, (from, to), (Y1, Y1 + HIGH), PANEL, C, &holes);
    };
    // The hall.
    clad(X, -45.9 + h, -17.85, -8.9, &[vent(-16.)]);
    clad(X, -45.9 + h, 8.9, 17.85, &[]);
    clad(X, -34.15 - h, -17.85, 17.85, &[window(-13., 7., 0.5, 3.2), window(-5.6, 4.6, 0.5, 3.2), window(0., 3.8, 0.5, 3.2), window(5.6, 4.6, 0.5, 3.2), window(13., 7., 0.5, 3.2)]);
    clad(Z, -17.85 + h, -45.87, -34.18, &[window(-40., 5., 0.9, 2.4)]);
    clad(Z, 17.85 - h, -45.87, -34.18, &[window(-41.6, 5.4, 0.5, 2.8)]);
    // The corridor in the north.
    clad(X, -58.1 - h, -17.85, -8.9, &[]);
    clad(X, -58.1 - h, 8.9, 17.85, &[]);
    clad(X, -61.9 + h, -17.85, 13.9, &[door(-15., Lock::Free), door(-8., Lock::Staff), door(1., Lock::Free), door(10., Lock::Free)]);
    clad(Z, -17.85 + h, -61.87, -58.13, &[]);
    clad(Z, 17.85 - h, -65.87, -58.13, &[]);
    // The galleries around the atrium.
    clad(Z, -8.9 + h, -57.97, -45.87, &[door(-52., Lock::Staff)]);
    clad(Z, 8.9 - h, -57.97, -45.87, &[door(-48., Lock::Free), window(-53.5, 7., 0.3, 2.8)]);
    // The meeting room, in veneer.
    clad(X, -57.9 + h, 9.1, 17.85, &[]);
    clad(X, -46.1 - h, 9.1, 17.85, &[]);
    clad(Z, 17.85 - h, -57.87, -46.13, &[window(-52., 5., 0.9, 2.4)]);
    clad(Z, 9.1 + h, -57.87, -46.13, &[door(-48., Lock::Free), window(-53.5, 7., 0.3, 2.8)]);
}

fn lamps(l: &mut Level) {
    // The tubes were bought in different decades, and none of them is white any more.
    let mine = |p: V| p.2 < -34. && p.2 > -58. && p.0.abs() < 18. && (Y1..Y1 + 4.6).contains(&p.1);
    for (i, lamp) in l.lamps.iter_mut().filter(|lamp| lamp.circuit == C && mine(lamp.p)).enumerate() {
        lamp.color = [0xe6efff, 0xf6e7c6, 0xdcefe0, 0xe8f1ff, 0xf2e2d2][i * 3 % 5];
    }
    // In the archive they hang where one reads the cards, not above the shelves.
    for lamp in l.lamps.iter_mut().filter(|lamp| lamp.circuit == C && mine(lamp.p) && lamp.p.0 < -9. && lamp.p.2 < -46.) {
        lamp.p.0 = -11.;
    }
    // Lamps on desks. What they shine from is drawn with them.
    let mut glow = |p: V, color: u32, reach: f32, power: f32| {
        let r = V(reach, 0., reach);
        l.lamps.push(Lamp { p, color, reach, power, circuit: C, min: V(p.0, Y1 - 0.3, p.2) - r, max: V(p.0, p.1 + 0.4, p.2) + r, form: Form::Glow, flicker: 0. });
    };
    for (x, z) in [(-9.84, -37.28), (9.16, -42.78), (-17.05, -52.75)] {
        glow(V(x, Y1 + 1.14, z), 0xe8dc9c, 2., 0.42);
    }
    for (x, z) in [(-13.85, -42.85), (15.15, -37.35)] {
        glow(V(x, Y1 + 1.3, z), 0xffb46a, 2.2, 0.5);
    }
    glow(V(16.4, Y1 + 1.26, -46.45), 0xffb062, 2.8, 0.5);
    glow(V(-3.8, Y1 + 1.55, -34.95), 0xffa860, 3.2, 0.55);
}

pub fn furnish(l: &mut Level) {
    desks(l);
    hall(l);
    records(l);
    meeting(l);
    print(l);
    traces(l);
}

/// Coffee in the carpet, and the wheels of trolleys on the vinyl.
fn traces(l: &mut Level) {
    mark(l, Y1, &[
        (MarkRings, -12., -41.1, 20.), (MarkRings, 3.4, -38.6, 130.), (MarkRings, 7., -47.6, 250.), (MarkRings, -4.6, -36.4, 80.), (MarkRings, 11.8, -44.6, 310.), (MarkRings, 1.9, -60.7, 45.),
        (MarkScuffs, -8.2, -64.4, 5.), (MarkScuffs, -6.3, -66.9, 82.), (MarkScuffs, 1.1, -64.7, 92.), (MarkScuffs, -10.4, -52., 90.), (MarkScuffs, 9.9, -64.1, 85.), (MarkScuffs, -13.6, -52., 178.),
        (MarkTape, -5.1, -68., 180.), (MarkRings, 3.6, -67.4, 10.),
    ]);
}

fn desks(l: &mut Level) {
    put(l, Y1, &[
        // Those who sit in the north of their cloth wall look south, and the other way round.
        (DeskB, -14.5, -43., N), (DeskF, -14.5, -41.89, S), (DeskC, -9.5, -43., N), (DeskA, -9.5, -41.89, S),
        (DeskA, -14.5, -37.5, N), (DeskE, -9.5, -37.5, N), (DeskD, -9.5, -36.39, S),
        (DeskE, 9.5, -43., N), (DeskD, 14.5, -43., N), (DeskC, 14.5, -41.89, S),
        (DeskC, 9.5, -37.5, N), (DeskF, 9.5, -36.39, S), (DeskB, 14.5, -37.5, N),
        // Everybody has a lamp or something that needs water.
        (ArmLamp, -13.7, -42.72, 215.), (BankerLamp, -9.84, -37.28, N), (BankerLamp, 9.16, -42.78, 172.), (ArmLamp, 15.3, -37.2, 150.),
        (Cactus, -8.64, -42.18, 20.), (Cactus, -13.72, -37.2, 80.), (Thermos, -10.32, -42.72, 30.), (Thermos, 13.72, -41.6, 10.),
        // Bins and bags beside the chairs.
        (DeskBin, -13.35, -44.0, 10.), (DeskBin, -10.8, -39.0, 80.), (DeskBin, 10.72, -44.0, -8.), (DeskBin, 13.2, -38.75, 5.), (LaptopBag, -15.62, -44.1, 70.),
        (LaptopBag, 8.6, -44.2, 200.), (RollingFile, -10.75, -40.7, 184.), (RollingFile, 13.3, -40.6, 12.), (RollingFile, 15.75, -44.1, 172.), (LaptopBag, 10.75, -39.2, 95.),
    ]);
    // What they pin to the cloth.
    hang(l, Y1, &[
        (PinnedA, -14.1, -42.7, 1.13, N), (PinnedB, -9.9, -42.7, 1.13, N), (PinnedC, -9.1, -42.1, 1.14, S), (PinnedC, -14.9, -37.2, 1.14, N), (PinnedB, -9.2, -37.2, 1.13, N),
        (PinnedA, 9.8, -42.7, 1.13, N), (PinnedB, 14.8, -42.1, 1.13, S), (PinnedA, 9.1, -37.2, 1.13, N), (PinnedC, 14.1, -37.2, 1.14, N),
    ]);
}

fn hall(l: &mut Level) {
    // This one has a solid box around it (see `change`), so that it is cover.
    l.things.push(Thing { item: Shred, p: V(3.6, Y1, -42.9), turn: 0.04, fit: Fit::Stowed });
    put(l, Y1, &[
        // The table for whatever has to be sorted. The note on it is for the player.
        (Forms, -1.25, -40.1, 8.), (Papers, 0.75, -40.25, 170.), (Clipboard, 1.3, -39.75, 20.), (Stapler, 0.32, -39.6, 40.), (Thermos, -0.45, -40.35, 0.), (Binder, 1.55, -40.3, 12.), (Binder, 1.55, -40.3, 25.),
        // On and beside the cabinets.
        (Carton, -13.75, -45.6, 85.), (Binder, -13.2, -45.6, 80.), (Binder, -13.2, -45.6, 97.), (OfficeTree, -9.55, -45.35, 30.),
        (Cactus, 12.5, -45.62, 0.), (Carton, 13.35, -45.6, 4.), (Reams, 9.95, -42.12, 4.),
        (OfficeTree, 17.25, -45.3, 200.), (SlimBin, 14.3, -45.65, S), (SlimBin, -11.6, -45.65, S),
        // Under the hole in the ceiling somebody has left the ladder.
        (StepLadder, 2.6, -37.2, 24.), (Tub, 3.5, -36.5, 12.), (Wetfloor, 4.15, -37.3, -30.),
        // The break.
        (LoungeLamp, -3.8, -34.95, 160.), (Magazines, -2.4, -36.05, 184.), (Thermos, -2.05, -36.1, 0.), (OfficeTree, -0.95, -34.75, 80.),
        // Post for people who have left.
        (ServiceCart, 5.0, -42.75, 4.), (Carton, 5.0, -42.8, 80.), (Carton, 17.4, -34.95, 0.), (Carton, 17.4, -35.55, 8.), (Carton, 17.4, -35.2, -6.),
        (OfficeTree, -8.7, -34.75, 110.), (Potplant, 2.6, -34.75, 0.), (Handtruck, 2.35, -43.75, 160.), (Potplant, 17.35, -37.6, 100.), (Shredder, 6.6, -36.6, S), (Shredder, -11.2, -45.6, 4.),
        (Carton, -15.6, -40.95, 24.),
    ]);
    hang(l, Y1, &[
        (CorkBoard, -10.6, -45.6, 1.5, S), (FirePlan, -15.33, -45.6, 1.5, S), (Clock, 15.5, -45.6, 2.2, S), (CoatHooks, 16.3, -45.6, 1.72, S), (CoatDark, 16.28, -45.6, 1.14, S), (Remembers, -8.7, -34.4, 1.65, N),
        (FirePlan, 2.6, -34.4, 1.5, N), (Employee, 8.7, -34.4, 1.6, N), (Clock, -8.7, -34.4, 2.35, N), (Recall, 17.6, -36.4, 1.6, W),
        // The columns.
        (Extinguisher, -6.6, -42.0, 0.55, S), (FirePlan, -6.6, -42.0, 1.55, S), (Employee, 6.6, -42.0, 1.55, S), (PaperBroken, 6.6, -42.8, 1.5, N),
        (CoatHooks, 6.2, -42.4, 1.72, W), (CoatTan, 6.2, -42.37, 1.14, W), (PaperBroken, -6.2, -37.2, 1.45, E),
        // The galleries.
        (Plate15, -8.6, -53.12, 1.52, E), (FlagRecords, -8.6, -53.12, 2.42, E), (Plate16, 8.6, -49.12, 1.52, W), (FlagMeeting, 8.6, -49.12, 2.42, W),
        (OldStreet, -8.6, -49.4, 1.62, E), (WeKeep, -8.6, -54.6, 1.62, E), (Landscape, 8.6, -46.55, 1.6, W), (FirePlan, -8.6, -50.75, 1.5, E),
    ]);
}

/// The boards of the carriages, as in `carriage` of look_offices.rs: two metres of files each,
/// on every side that is not pushed against the next.
fn records(l: &mut Level) {
    let mut kinds = [FilesA, FilesB, FilesC].into_iter().cycle();
    for (z, turn) in [(-56.6, N), (-56.6, S), (-54.4, N), (-53.69, S), (-50.31, N), (-49.6, S), (-47.4, N), (-47.4, S)] {
        for x in [-15.62, -13.58] {
            let v = if turn == S { 0.175 } else { -0.175 };
            l.things.push(Thing { item: kinds.next().unwrap(), p: V(x, Y1, z + v), turn: turn.to_radians(), fit: Fit::Stowed });
        }
        kinds.next();
    }
    put(l, Y1, &[
        (BankerLamp, -17.12, -52.72, 80.), (Crt, -17.05, -51.55, E), (Binder, -16.5, -51.4, 95.), (Binder, -16.5, -51.4, 80.), (Papers, -16.5, -52.6, 84.),
        (Carton, -17.45, -48.6, 4.), (Carton, -17.45, -48.6, -5.), (Carton, -17.45, -49.2, 10.), (Carton, -9.6, -57.4, 0.), (Carton, -9.6, -56.8, 5.), (Carton, -9.6, -57.1, -6.),
        (ServiceCart, -11.3, -53.75, 8.), (Carton, -11.3, -53.8, 95.), (StepLadder, -11.5, -50.1, -70.), (Carton, -9.65, -49.3, 88.), (Carton, -9.65, -48.7, 97.), (Carton, -9.65, -49.0, 84.),
        (Handtruck, -9.7, -47.2, W), (SlimBin, -9.45, -53.3, W),
    ]);
    hang(l, Y1, &[
        (CardA, -12.3, -56.6, 1.66, E), (CardB, -12.3, -54.4, 1.66, E), (CardA, -12.3, -53.69, 1.66, E), (CardC, -12.3, -50.31, 1.66, E), (CardB, -12.3, -49.6, 1.66, E), (CardA, -12.3, -47.4, 1.66, E),
        (FirePlan, -9.3, -50.6, 1.5, W), (Clock, -9.3, -53.6, 2.2, W), (Danger, -13.4, -46.4, 1.6, N), (CorkBoard, -9.3, -55.2, 1.5, W),
    ]);
}

fn meeting(l: &mut Level) {
    put(l, Y1, &[
        (MeetingSet, 13.6, -52.3, 4.), (Notebook, 13.0, -54.2, W), (Thermos, 13.05, -51.0, 0.), (Notebook, 14.2, -53.9, 85.), (Clipboard, 14.2, -50.9, 100.), (Pens, 13.2, -49.6, 30.),
        (Magazines, 13.5, -54.6, 80.), (StoneLamp, 16.4, -46.4, N), (Kettle, 14.95, -46.42, 170.), (Teaset, 15.64, -46.38, 176.), (Food, 14.62, -46.4, 90.),
        (OfficeTree, 17.3, -57.2, 60.), (SlimBin, 17.4, -48.4, W), (LaptopBag, 12.35, -56.0, 20.), (Potplant, 9.75, -57.3, 0.),
    ]);
    hang(l, Y1, &[(WhiteBoard, 11.9, -46.4, 1.55, N), (Clock, 17.6, -48.6, 2.1, W), (Landscape, 10.9, -57.6, 1.65, S), (FirePlan, 9.4, -46.7, 1.5, E)]);
}

/// The rooms behind the corridor: printing, stationery, air and power.
fn print(l: &mut Level) {
    put(l, Y1, &[
        (Reams, -9.95, -69.2, S), (Reams, -9.25, -69.22, 6.), (Papers, -8.4, -69.1, 88.), (Papers, -7.6, -69.2, 95.), (Stapler, -7.1, -69.0, 30.), (Forms, -6.75, -69.25, S),
        (Carton, -11.5, -68.9, 0.), (Carton, -11.5, -68.3, 4.), (Carton, -11.5, -68.6, -6.), (Drawers, -4.6, -64.4, W), (Tub, -11.5, -66.8, 0.),
        (SlimBin, -6.0, -66.2, S), (DeskBin, -10.2, -67.5, 20.), (ServiceCart, -5.0, -66.9, 6.), (Reams, -5.0, -66.9, 86.),
        // Stationery. The cards at the shelves hang there, see below.
        (Shelves, -0.9, -69.5, S), (Shelves, 0.4, -69.5, S), (Shelves, 1.7, -69.5, S), (Carton, 5.4, -69.4, 0.), (Carton, 5.4, -69.4, 12.), (Chest, -3.5, -65.0, 90.), (Carton, -3.5, -65.2, 80.),
        // Air and power.
        (Toolcart, 6.7, -66.4, E), (Toolbox, 6.7, -66.6, 100.), (Handtruck, 13.4, -63.4, W), (Ladder, 8.6, -69.2, 6.), (Crate, 13.5, -66.0, 90.), (Crate, 13.5, -66.0, 80.), (Powerbox, 13.5, -67.6, W),
    ]);
    hang(l, Y1, &[
        (CardB, -2.2, -64.6, 1.5, S), (CardA, -1.36, -64.6, 1.5, S), (CardC, 0.45, -64.6, 1.5, S), (CardA, 1.29, -64.6, 1.5, S), (CardB, 2.13, -64.6, 1.5, S),
        // The corridor.
        (Plate11, -16.1, -61.6, 1.52, S), (Plate12, -9.12, -61.6, 1.52, S), (Plate13, -0.12, -61.6, 1.52, S), (Plate14, 8.88, -61.6, 1.52, S),
        (FlagStair, -13.85, -61.6, 2.34, S), (FlagPrint, -9.12, -61.6, 2.34, S), (FlagLift, 13.7, -61.6, 2.34, S), (Storey1, -17.05, -61.6, 1.6, S),
        (CorkBoard, 5.6, -61.6, 1.5, S), (FirePlan, -5.95, -61.6, 1.5, S), (MarkGone, -12.6, -58.4, 1.62, N), (Consent, -10.4, -58.4, 1.6, N), (Clock, 12.4, -58.4, 2.2, N),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The solid box that holds a point just below or inside a thing.
    fn solid(p: V, kind: Kind) -> Option<Block> {
        level().w.iter().copied().find(|w| w.kind == kind && w.holds(p))
    }

    #[test]
    fn a_desk_full_of_work_lies_on_a_desk() {
        let mut desks = 0;
        for t in level().things.iter().filter(|t| matches!(t.item, DeskA | DeskB | DeskC | DeskD | DeskE | DeskF)) {
            let desk = solid(t.p - Y * 0.05, Kind::Desk).unwrap_or_else(|| panic!("{:?} at {:?} lies on nothing", t.item, t.p));
            let (over, half) = (t.bounds(), desk.h + V(0.15, 9., 0.15));
            let reach = (over.p - desk.p).abs() + over.h;
            assert!(reach.0 < half.0 && reach.2 < half.2, "{:?} at {:?} sticks out", t.item, t.p);
            desks += 1;
        }
        assert!(desks > 12, "{desks}");
    }

    #[test]
    fn every_carriage_of_the_archive_has_files_that_stay_inside() {
        let l = level();
        let files: Vec<_> = l.things.iter().filter(|t| matches!(t.item, FilesA | FilesB | FilesC)).collect();
        for t in &files {
            let rack = solid(t.p + Y * 0.5, Kind::Rack).unwrap_or_else(|| panic!("{:?} floats", t.p));
            let (over, reach) = (t.bounds(), rack.h + V(0.01, 0.01, 0.01));
            let d = (over.p - rack.p).abs() + over.h;
            assert!(d.0 < reach.0 && d.1 < reach.1 && d.2 < reach.2, "{:?}: {d:?} in {reach:?}", t.p);
        }
        for r in l.w.iter().filter(|r| r.kind == Kind::Rack && r.p.0 < -9. && r.p.2 > -58. && (Y1..Y1 + 2.).contains(&r.p.1)) {
            assert!(files.iter().any(|t| r.holds(t.p + Y * 0.5)), "an empty carriage at {:?}", r.p);
        }
    }

    #[test]
    fn whoever_sneaks_between_the_desks_is_hidden_by_the_cloth() {
        // From chair to chair across a double desk, eyes at the height of somebody who crouches.
        let l = level();
        for (x, z) in [(-14.5, -42.4), (-9.5, -42.4), (-9.5, -36.9), (9.5, -36.9), (14.5, -42.4)] {
            let (a, b) = (V(x, Y1 + 1.06, z - 1.3), V(x, Y1 + 1.06, z + 1.3));
            let t = l.w.iter().filter(|w| !w.kind.clear()).map(|w| w.ray(a, (b - a).unit())).fold(99., f32::min);
            assert!(t < 2.6, "one can look through at {x} {z}");
        }
    }
}

//! The first floor: open-plan office, records and the meeting room: what it looks like.
//!
//! A hall like thousands of others: cloth walls, a ceiling of loose tiles, blinds that nobody
//! straightens. It is the only place in the tower where nothing tries to impress, so it is made
//! of what is cheap, and that has had fifteen years to turn grey.
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin::*, Builder, Paint};
use office_kit::{between, ceiling, cloth, convector, desk, diffuser, dispenser, files, laid, louvres, panels, partition, shelf_end, socket, tone, trodden, trunking, Tile, BLACK, DULL, RUBBER, STEEL};

const Y1: f32 = FLOOR[1];
/// Lower and upper panels of the hall, and the veneer of the meeting room.
const LAMINATE: Paint = plain(0x3f3d38, 0.8);
const FABRIC: Paint = plain(0x716c5c, 1.2);
const VENEER: Paint = Paint(WOOD, 0x35291f, 3.6);
/// Paint of the filing cabinets, by the year they were bought.
const FILING: [u32; 4] = [0x5e6257, 0x5e6257, 0x7b7462, 0x4b5257];
/// The top of the tiles, and the height of the boards in a carriage of the archive (the files
/// on them are models from tools/shape_ground.py, which has the same numbers).
const CEILING: f32 = level::plans::soffits::TILES;
const BOARDS: [f32; 5] = [0.14, 0.56, 0.98, 1.4, 1.82];

pub fn draws(b: &mut Builder, _l: &Level, s: &Block) -> bool {
    let V(x, _, z) = s.p;
    if s.kind == Kind::Carpet && (s.p.1 + s.h.1 - Y1).abs() < 0.01 && x.abs() < 18.2 && z < -33. {
        flooring(b, s);
        return true;
    }
    if storey(s) != 1 || x.abs() > 18.2 || !(-70.2..-33.8).contains(&z) {
        return false;
    }
    let size = s.h * 2.;
    let foot = s.p - Y * s.h.1;
    let like = |a: f32, b: f32| (a - b).abs() < 0.004;
    match s.kind {
        Kind::Panel if size.0.min(size.2) < 0.04 => wall(b, s),
        Kind::Panel if size.1 < 1.5 && size.0.min(size.2) < 0.09 => {
            let (long, turn) = if size.0 > size.2 { (size.0, 0.) } else { (size.2, 90.) };
            let fabric = cloth(if x < 0. { 0x6a6555 } else { 0x545c58 });
            partition(&mut Bench::new(b, foot, turn), long, size.1, fabric, size.1 > 1.3);
        }
        Kind::Desk if z < -68. => worktop(b, s),
        Kind::Desk if size.1 < 0.5 => lobby::low_table(b, s),
        Kind::Desk if x > 9. && z > -47. && z < -46. => sideboard(b, s),
        Kind::Desk if size.0.max(size.2) > 2.5 => meeting_table(b, s),
        Kind::Desk => desk(&mut Bench::new(b, foot, if size.0 > size.2 { 0. } else { 90. }), V(size.0.max(size.2), size.1, size.0.min(size.2)), Paint(WOOD, 0x4a3b2d, 3.7), 0b10),
        Kind::Rack if x < -9. && size.0 > 4. => carriage(b, s),
        Kind::Planter => lobby::trough(b, s),
        Kind::Fitting if z < -69. && like(size.1, 0.66) => cupboards(b, s),
        Kind::Fitting if z > -46. && like(size.1, 1.33) => files(&mut Bench::new(b, foot, 0.), (size.0, size.1, size.2), 4, &FILING[if x < 0. { 0 } else { 2 }..], if x < 0. { &[(3, 3, 0.4)] } else { &[] }),
        Kind::Fitting if z > -46. && like(size.1, 1.02) => files(&mut Bench::new(b, foot, 0.), (size.0, size.1, size.2), 3, &FILING[1..], &[(0, 2, 0.36)]),
        Kind::Fitting if z > -46. && like(size.1, 1.3) => dispenser(&mut Bench::new(b, foot, 90.)),
        _ => return false,
    }
    true
}

pub fn build(b: &mut Builder, l: &Level) {
    ceilings(b);
    windows(b);
    columns(b, l);
    rails(b);
    floor(b, l);
    display(b);
}

fn storey(s: &Block) -> i32 {
    fittings::storey(s.p.1)
}

/// One stretch of the panels in front of a wall (`panels` in plan_offices.rs).
fn wall(b: &mut Builder, s: &Block) {
    let long = s.h.0.max(s.h.2) * 2.;
    let across = if s.h.0 > s.h.2 { Z } else { X };
    // Its face looks away from the wall behind it.
    let out = if b.covered(s.p - across * 0.05) { across } else { across * -1. };
    let foot = V(s.p.0, FLOOR[1], s.p.2) - out * 0.015;
    let (low, high) = (s.p.1 - s.h.1 - FLOOR[1], s.p.1 + s.h.1 - FLOOR[1]);
    let meeting = s.p.0 > 9.05 && s.p.2 < -46.05;
    b.solids_for_light.push(bake::Solid::new(s.p - s.h, s.p + s.h, if meeting { VENEER } else { FABRIC }));
    let mut k = Bench::new(b, foot, out.0.atan2(out.2).to_degrees());
    let span = (-long * 0.5, long * 0.5);
    let thick = 0.022;
    if long < 0.12 {
        return;
    }
    const RAIL: f32 = 0.98;
    let base = low < 0.02;
    if base {
        k.board(V(0., 0.055, thick * 0.5 + 0.004), V(long, 0.11, thick + 0.008), 0.004, plain(0x1a1b1c, 1.));
    }
    let low = if base { 0.115 } else { low };
    let (lower, upper) = if meeting { (VENEER, VENEER) } else { (LAMINATE, FABRIC) };
    if high.min(RAIL) - low > 0.03 {
        panels(&mut k, span, (low, high.min(RAIL)), lower, thick);
    }
    if high > RAIL + 0.05 {
        panels(&mut k, span, (low.max(RAIL + 0.03), high - 0.02), upper, thick);
        k.board(V(0., high - 0.01, thick * 0.5 + 0.003), V(long, 0.02, thick + 0.008), 0.003, DULL);
        if low < RAIL {
            k.board(V(0., RAIL + 0.015, thick * 0.5 + 0.006), V(long, 0.03, thick + 0.012), 0.005, DULL);
        }
    }
    // Power and data run around the hall, except where it is too short to be worth it.
    if !meeting && base && high > 2. && long > 1.9 {
        let mut t = k.part(V(0., 0., thick), 0., 0.);
        trunking(&mut t, span.0 + 0.06, span.1 - 0.06, 0.86);
    }
}

/// The suspended ceilings. Above them it is dark, and wet since the pipes of the laboratories
/// on the next floor were laid.
fn ceilings(b: &mut Builder) {
    let shaft = |p: V| p.0 < -16.1 && (-44.4..-43.1).contains(&p.2);
    let luck = |p: V| chance((p.0 * 53. + p.2 * 17.).abs() as u32 * 11 + 3);
    let common = |p: V| match luck(p) {
        _ if shaft(p) => Tile::Gone,
        x if x < 0.035 => Tile::Gone,
        x if x < 0.12 => Tile::Stained,
        x if x < 0.13 => Tile::Loose,
        _ => Tile::Whole,
    };
    ceiling(b, (-17.85, 17.85), (-45.88, -34.18), CEILING, &|p| {
        // Water found its way through here last month.
        match (p - V(3., CEILING, -37.1)).flat().len() {
            d if d < 0.75 => Tile::Gone,
            d if d < 1. => Tile::Loose,
            d if d < 1.7 => Tile::Stained,
            _ => common(p),
        }
    });
    ceiling(b, (9.12, 17.85), (-57.85, -46.12), CEILING, &common);
    ceiling(b, (-17.85, -9.12), (-57.85, -46.12), CEILING, &common);
    for (x, z) in [(-14.55, -39.88), (-3.75, -44.68), (8.25, -39.88), (15.45, -35.08), (-8.55, -35.08), (4.05, -40.48)] {
        diffuser(&mut Bench::new(b, V(x, CEILING - 0.006, z), 0.));
    }
    // What hangs out of the hole: cables, and a hose that somebody wanted to repair.
    let mut k = Bench::new(b, V(3., Y1, -37.1), 0.);
    for (i, (u, v, long, r)) in [(-0.3, 0.1, 1.5, 0.006), (-0.22, -0.2, 0.9, 0.009), (0.05, 0.25, 1.9, 0.005), (0.3, -0.05, 0.7, 0.012), (0.12, -0.3, 1.2, 0.005)].into_iter().enumerate() {
        let top = V(u, CEILING - Y1 + 0.15, v);
        let end = V(u + 0.09, top.1 - long, v + 0.05);
        k.cable(top, end, 0.02, r, plain([0x15171a, 0x4a2a20, 0x15171a, 0x5c5a50, 0x203040][i], 0.9));
        k.cable(end, end + V(0.08, 0.1, 0.03), 0.09, r, plain(0x15171a, 0.9));
    }
}

/// Blinds and heaters at the windows of the hall and the meeting room.
fn windows(b: &mut Builder) {
    for (x, z, turn, wide, sill, tall, side) in [
        (-13., -34.15, 180., 7., 0.5, 3.2, 1.), (-5.6, -34.15, 180., 4.6, 0.5, 3.2, -1.), (0., -34.15, 180., 3.8, 0.5, 3.2, 1.), (5.6, -34.15, 180., 4.6, 0.5, 3.2, 1.),
        (13., -34.15, 180., 7., 0.5, 3.2, -1.), (-17.85, -40., 90., 5., 0.9, 2.4, -1.), (17.85, -41.6, -90., 5.4, 0.5, 2.8, 1.), (17.85, -52., -90., 5., 0.9, 2.4, -1.),
    ] {
        let mut k = Bench::new(b, V(x, Y1, z), turn);
        let mut t = k.part(V(0., 0., 0.07), 0., 0.);
        louvres(&mut t, wide - 0.1, sill + tall - 0.05, tall - 0.1, side);
        convector(&mut k, wide - 0.5);
    }
}

/// Steel at the corners of the columns, where the trolleys hit them, and a base.
fn columns(b: &mut Builder, l: &Level) {
    for s in l.w.iter().filter(|s| s.kind == Kind::Concrete && storey(s) == 1 && (s.h.0 - 0.28).abs() < 0.002 && (s.h.2 - 0.28).abs() < 0.002) {
        let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            for (a, c) in [(0.05, 0.004), (0.004, 0.05)] {
                k.board(V(u * (0.282 - a * 0.5 + 0.002), 0.68, v * (0.282 - c * 0.5 + 0.002)), V(a, 1.36, c), 0.0015, STEEL);
            }
        }
        k.board(V(0., 0.06, 0.), V(0.585, 0.12, 0.585), 0.006, plain(0x1a1b1c, 1.));
        for (yaw, high) in [(90., 0.32), (180., 1.12)] {
            let mut t = k.part(O, yaw, 0.);
            socket(&mut t.part(V(-0.12, high, 0.28), 0., 0.), high > 1.);
        }
    }
}

/// One carriage of the archive: a steel shelf on wheels, two metres and a half high. The wheel
/// at the end that faces the door moves four tonnes of paper with one hand.
fn carriage(b: &mut Builder, s: &Block) {
    let V(long, tall, deep) = s.h * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let (paint, dark) = (plain(0x606a60, 0.75), metal(0x2c3130, 0.9));
    k.board(V(0., 0.075, 0.), V(long - 0.04, 0.09, deep - 0.06), 0.004, dark);
    // Uprights: the ends are closed, the middle is a frame.
    for u in [-1., 1.] {
        k.board(V(u * (long * 0.5 - 0.016), tall * 0.5 + 0.02, 0.), V(0.032, tall - 0.04, deep), 0.006, paint);
    }
    k.board(V(0., tall * 0.5, 0.), V(0.03, tall - 0.2, deep - 0.03), 0.004, paint);
    k.board(V(0., tall - 0.015, 0.), V(long - 0.066, 0.03, deep), 0.005, paint);
    // A sheet between the two sides, so that nothing is pushed through.
    k.board(V(0., tall * 0.5, 0.), V(long - 0.07, tall - 0.22, 0.006), 0.001, dark);
    for h in BOARDS {
        for v in [-1., 1.] {
            k.board(V(0., h - 0.012, v * deep * 0.25), V(long - 0.066, 0.024, deep * 0.5 - 0.008), 0.004, paint);
        }
    }
    shelf_end(&mut k.part(V(long * 0.5, 0., 0.), 90., 0.), deep);
}

/// What people walk on: carpet in tiles, trodden pale where everybody walks, brown carpet from
/// one piece in the meeting room, and vinyl wherever something is stored or printed.
fn flooring(b: &mut Builder, s: &Block) {
    // The ways that wear it down: along the middle of the hall, around the atrium, to the doors.
    const WAYS: [(V, V); 6] = [
        (V(-12., 0., -40.2), V(12.5, 0., -40.2)), (V(-7.5, 0., -39.5), V(-7.5, 0., -60.)), (V(7.5, 0., -39.5), V(7.5, 0., -60.)), (V(-15., 0., -60.), V(16., 0., -60.)),
        (V(-5., 0., -45.2), V(5., 0., -45.2)), (V(16., 0., -60.), V(16., 0., -65.)),
    ];
    // Carpet tiles and sheets of vinyl have one colour each, so the corner does not matter.
    laid(b, s, 0.5, (&[], &[]), &|p, _| {
        let (i, j) = ((p.0 * 2.).floor() as i32, (p.2 * 2.).floor() as i32);
        let luck = chance((i * 131 + j * 17 + 9000) as u32);
        let inner = (-57.95..-46.05).contains(&p.2);
        if p.2 < -62. || inner && p.0 < -9.05 {
            return tone(plain(if inner { 0x474c44 } else { 0x4c4d47 }, 0.62), 0.95 + 0.1 * luck);
        }
        if inner && p.0 > 9.05 {
            return Paint(CARPET, 0x37302a, 1.);
        }
        // The pile of every second tile runs the other way and looks darker.
        let turned = if (i + j) & 1 == 0 { 0.94 } else { 1.05 };
        let base = if luck > 0.975 { 0x46443c } else { between(0x353a3f, 0x47453f, 0.75 * trodden(&WAYS, 1.5, p)) };
        tone(Paint(CARPET, base, 1.), turned * (0.95 + 0.1 * luck))
    });
}

/// Rails in the floor of the archive, along which the carriages roll.
fn rails(b: &mut Builder) {
    let mut k = Bench::new(b, V(-14.6, Y1, -52.), 0.);
    for u in [-1.75, 0., 1.75] {
        k.board(V(u, 0.004, 0.), V(0.11, 0.008, 11.2), 0.002, metal(0x3e4344, 0.8));
        k.board(V(u, 0.0095, 0.), V(0.03, 0.006, 11.2), 0.002, STEEL);
    }
}

/// What lies on the carpet: mats below the chairs, a cable to the table in the middle.
fn floor(b: &mut Builder, l: &Level) {
    for s in l.w.iter().filter(|s| s.kind == Kind::Seat && storey(s) == 1 && s.p.2 > -46. && s.p.0.abs() > 8.) {
        let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
        if k.dice(1) > 0.35 {
            let yaw = 5. * (k.dice(2) - 0.5);
            k.part(V(0.06, 0.003, 0.), yaw, 0.).board(O, V(1.16, 0.005, 0.92), 0.002, plain(0x1d2022, 0.42));
        }
    }
    // Rubber over the cable, or somebody would fall over it. Somebody did.
    let mut k = Bench::new(b, V(-6.3, Y1, -42.05), 0.);
    let mut t = k.part(O, -26., 0.);
    for i in 0..5 {
        let u = 0.5 + i as f32 * 0.99;
        t.board(V(u, 0.009, 0.), V(0.98, 0.018, 0.13), 0.009, RUBBER);
        t.board(V(u, 0.014, 0.), V(0.98, 0.014, 0.05), 0.006, RUBBER);
    }
    // A tile of the carpet is missing, and the lid of the floor below it.
    for (x, z, yaw) in [(-3.2, -38.4, 2.), (12.05, -39.6, -1.)] {
        let mut k = Bench::new(b, V(x, Y1, z), yaw);
        k.board(V(0., 0.002, 0.), V(0.5, 0.003, 0.5), 0.001, metal(0x4c5051, 0.8));
        for (u, v) in [(-0.21, -0.21), (0.21, -0.21), (0.21, 0.21), (-0.21, 0.21)] {
            k.drum(V(u, 0.003, v), V(u, 0.005, v), (0.012, 0.011), BLACK, 10);
        }
        k.part(V(0.5, 0.012, 0.36), 24., 0.).board(O, V(0.5, 0.008, 0.5), 0.003, Paint(CARPET, 0x353a3f, 1.));
    }
}

/// The counter of the print shop: cupboards below a grey top, one door open.
fn worktop(b: &mut Builder, s: &Block) {
    let V(long, tall, deep) = s.h * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let door = plain(0x6d685a, 0.9);
    k.board(V(0., 0.05, -0.03), V(long - 0.04, 0.1, deep - 0.1), 0.003, BLACK);
    k.board(V(0., 0.1 + (tall - 0.14) * 0.5, -0.02), V(long, tall - 0.14, deep - 0.06), 0.003, plain(0x57544a, 0.9));
    k.board(V(0., tall - 0.02, 0.), V(long + 0.02, 0.04, deep + 0.02), 0.006, plain(0x3b3d3e, 0.55));
    let n = (long / 0.5).round();
    let wide = long / n;
    for i in 0..n as i32 {
        let u = -long * 0.5 + wide * (i as f32 + 0.5);
        let left = i % 2 == 0;
        let edge = wide * 0.5 - 0.004;
        let hinge = if left { u - edge } else { u + edge };
        let yaw = if i == 3 { 62. } else if k.dice(i) > 0.8 { 5. } else { 0. } * if left { -1. } else { 1. };
        if i == 3 {
            k.board(V(u, 0.1 + (tall - 0.15) * 0.5, deep * 0.5 - 0.0495), V(wide - 0.03, tall - 0.18, 0.002), 0.0005, BLACK);
        }
        let mut t = k.part(V(hinge, 0.1 + (tall - 0.15) * 0.5, deep * 0.5 - 0.04), yaw, 0.);
        let out = if left { 1. } else { -1. };
        t.board(V(out * edge, 0., 0.), V(wide - 0.008, tall - 0.16, 0.018), 0.003, tone(door, 0.94 + 0.1 * chance(i as u32 + 60)));
        t.board(V(out * (wide - 0.07), tall * 0.28, 0.022), V(0.012, 0.11, 0.02), 0.005, DULL);
    }
}

/// Cupboards on the wall above that counter, four doors wide. One door has been taken off and
/// leans in the corner, one hangs on a single hinge that is bent. Below them a channel with sockets.
fn cupboards(b: &mut Builder, s: &Block) {
    let V(long, tall, deep) = s.h * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let (shell, door) = (plain(0x57544a, 0.9), plain(0x6d685a, 0.9));
    let wide = long / 4.;
    // The carcass is open in front: back, floor, lid, uprights and a shelf.
    k.board(V(0., tall * 0.5, -deep * 0.5 + 0.004), V(long, tall, 0.008), 0.001, tone(shell, 0.6));
    for h in [0.009, tall - 0.009] {
        k.board(V(0., h, 0.), V(long, 0.018, deep), 0.002, shell);
    }
    for i in 0..5 {
        let u = (-long * 0.5 + wide * i as f32).clamp(-long * 0.5 + 0.009, long * 0.5 - 0.009);
        k.board(V(u, tall * 0.5, 0.), V(0.018, tall - 0.036, deep - 0.002), 0.002, tone(shell, if (1..4).contains(&i) { 0.7 } else { 1. }));
    }
    k.board(V(0., tall * 0.5, -0.02), V(long - 0.04, 0.016, deep - 0.05), 0.002, tone(shell, 0.75));
    let handle = |t: &mut Bench, u: f32| {
        t.rod(V(u, -tall * 0.5 + 0.05, 0.034), V(u, -tall * 0.5 + 0.17, 0.034), 0.005, DULL);
        for h in [0.06, 0.16] {
            t.rod(V(u, -tall * 0.5 + h, 0.008), V(u, -tall * 0.5 + h, 0.034), 0.004, DULL);
        }
    };
    // Two are shut, the third stands open. The fourth is gone: files and a tin on its shelves.
    for i in 0..3 {
        let left = i % 2 == 0;
        let out = if left { 1. } else { -1. };
        let hinge = -long * 0.5 + wide * i as f32 + if left { 0.003 } else { wide - 0.003 };
        let yaw = [0., 3.5, -74.][i];
        let mut t = k.part(V(hinge, tall * 0.5, deep * 0.5 + 0.009), yaw, 0.);
        t.board(V(out * (wide * 0.5 - 0.003), 0., 0.), V(wide - 0.007, tall - 0.006, 0.018), 0.002, tone(door, 0.95 + 0.08 * chance(i as u32 + 71)));
        handle(&mut t, out * (wide - 0.06));
    }
    let u = long * 0.5 - wide * 0.5;
    for (i, (at, thick, high, tint)) in [(-0.27, 0.07, 0.29, 0x2e3a44), (-0.195, 0.07, 0.29, 0x4a3a30), (-0.12, 0.05, 0.27, 0x4d4b42), (0.02, 0.24, 0.17, 0x5a4a34)].into_iter().enumerate() {
        k.board(V(u + at, 0.018 + high * 0.5, 0.02 - 0.015 * i as f32), V(thick, high, 0.24), 0.004, plain(tint, 1.));
    }
    k.board(V(u - 0.1, tall * 0.5 + 0.062, -0.03), V(0.32, 0.11, 0.22), 0.004, plain(0x8a8678, 1.));
    k.lathe(V(u + 0.2, tall * 0.5 + 0.009, 0.02), &[(0.05, 0.), (0.05, 0.13), (0.052, 0.132), (0.052, 0.14), (0., 0.142)], metal(0x5a5c58, 0.8), 18);
    // The door that is missing.
    let mut t = k.part(V(long * 0.5 + 0.62, -0.545, -deep * 0.5 + 0.11), 0., 13.);
    t.board(V(0., tall * 0.5, 0.), V(wide - 0.007, tall - 0.006, 0.018), 0.002, tone(door, 0.9));
    t.rod(V(-0.29, 0.05, 0.034), V(-0.29, 0.17, 0.034), 0.005, DULL);
    // Measured from the counter, because that is where the plugs hang down to.
    trunking(&mut Bench::new(b, V(s.p.0, Y1 + 0.95, s.p.2 - deep * 0.5), 0.), -long * 0.5 + 0.1, long * 0.5 + 1.9, 0.2);
}

/// A low cupboard with sliding doors for glasses and what goes into them.
fn sideboard(b: &mut Builder, s: &Block) {
    let V(long, tall, deep) = s.h * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, 180.);
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            k.board(V(u * (long * 0.5 - 0.09), 0.075, v * (deep * 0.5 - 0.06)), V(0.035, 0.15, 0.035), 0.004, metal(0x26282a, 0.7));
        }
    }
    let body = tone(VENEER, 0.85);
    k.board(V(0., (0.15 + tall) * 0.5, -0.008), V(long, tall - 0.15, deep - 0.016), 0.004, body);
    k.board(V(0., (0.17 + tall - 0.02) * 0.5, deep * 0.5 - 0.015), V(long - 0.05, tall - 0.21, 0.003), 0.001, BLACK);
    for (i, u) in [-0.255, 0.02, 0.262].into_iter().enumerate() {
        let v = deep * 0.5 - 0.012 + if i == 1 { 0.009 } else { 0. };
        k.board(V(u * long * 1.02, (0.17 + tall - 0.02) * 0.5, v), V(long * 0.35, tall - 0.22, 0.008), 0.002, tone(VENEER, 1.1 + 0.08 * i as f32));
        k.board(V(u * long * 1.02 + long * 0.14, (0.17 + tall) * 0.5, v + 0.0045), V(0.02, 0.09, 0.003), 0.001, BLACK);
    }
}

/// The large screen at the end of the meeting room. It has not shown anything since the last
/// quarter, and nobody took the cable out.
fn display(b: &mut Builder) {
    let mut k = Bench::new(b, V(13.3, Y1 + 1.62, -57.87), 0.);
    k.board(V(0., 0., 0.03), V(1.6, 0.6, 0.05), 0.006, BLACK);
    k.board(V(0., 0., 0.07), V(2.36, 1.36, 0.04), 0.012, plain(0x121416, 0.6));
    k.board(V(0., 0.012, 0.0905), V(2.3, 1.29, 0.004), 0.0015, plain(0x090a0c, 0.62));
    k.board(V(1.08, -0.655, 0.0915), V(0.03, 0.006, 0.003), 0.001, Paint(GLOW, 0x8a1f12, 1.));
    k.board(V(0., 0.74, 0.07), V(0.2, 0.045, 0.05), 0.012, BLACK);
    k.drum(V(0., 0.74, 0.09), V(0., 0.74, 0.1), (0.014, 0.012), plain(0x0a0c14, 0.1), 14);
    k.cable(V(0.5, -0.66, 0.06), V(0.62, -1.3, 0.05), 0.05, 0.006, RUBBER);
    k.cable(V(0.44, -0.66, 0.06), V(0.7, -1.3, 0.04), 0.1, 0.004, RUBBER);
}

/// Five boards of dark veneer on steel frames, with a channel for cables in the middle.
fn meeting_table(b: &mut Builder, s: &Block) {
    let long = s.h.0.max(s.h.2) * 2.;
    let deep = s.h.0.min(s.h.2) * 2.;
    let tall = s.h.1 * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, if s.h.0 > s.h.2 { 0. } else { 90. });
    let veneer = Paint(WOOD, 0x4a3a2e, 0.55);
    let frame = metal(0x2a2e33, 0.8);
    let n = (long / 2.1).round().max(1.);
    let each = long / n;
    for i in 0..n as i32 {
        let u = -long * 0.5 + each * (i as f32 + 0.5);
        for side in [-1., 1.] {
            let half = (deep - 0.16) * 0.5;
            k.board(V(u, tall - 0.016, side * (half * 0.5 + 0.08)), V(each - 0.006, 0.032, half), 0.004, veneer);
        }
        // The channel with its flaps, one of them open.
        k.board(V(u, tall - 0.05, 0.), V(each - 0.03, 0.012, 0.15), 0.002, plain(0x101214, 1.));
        k.board(V(u - each * 0.24, tall - 0.008, 0.), V(each * 0.46, 0.012, 0.15), 0.003, frame);
        if k.dice(i) > 0.4 {
            k.board(V(u + each * 0.24, tall - 0.008, 0.), V(each * 0.46, 0.012, 0.15), 0.003, frame);
        } else {
            k.cable(V(u + 0.2, tall - 0.03, 0.02), V(u + 0.45, tall - 0.026, deep * 0.24), -0.012, 0.004, plain(0x16181a, 0.8));
        }
        // Frames below the joints: a foot, two posts, a beam.
        for end in [-0.5, 0.5] {
            if end > 0. && i + 1 < n as i32 {
                continue;
            }
            let x = u + each * end * if (i == 0 && end < 0.) || end > 0. { 0.82 } else { 1. };
            for side in [-1., 1.] {
                k.board(V(x, (tall - 0.03) * 0.5, side * deep * 0.3), V(0.05, tall - 0.06, 0.05), 0.006, frame);
            }
            k.board(V(x, 0.02, 0.), V(0.07, 0.04, deep * 0.78), 0.01, frame);
            k.board(V(x, tall - 0.055, 0.), V(0.05, 0.05, deep * 0.8), 0.006, frame);
        }
        k.board(V(u, tall - 0.06, 0.), V(each, 0.06, 0.05), 0.005, frame);
    }
}

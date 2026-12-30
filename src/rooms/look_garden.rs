//! The fourth floor: garden, boardroom, bar, bridge and vault: what it looks like.
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin::*, structure, Paint};
use joinery::*;
use stemware::{goblet, tumbler};
use level::plans::garden::{BASIN, BEAM, BELLS, SPOTS, STEMS};
use level::{Form, Lamp};

const Y4: f32 = 20.;
/// Below the floor of the penthouse.
const TOP: f32 = 24.6;
const BOARDROOM: Area = [-17.85, -9.1, -57.9, -46.1];
const BAR: Area = [9.1, 17.85, -57.9, -46.1];
/// The garden itself, between the rooms and the glass front.
const GARDEN: Area = [-17.85, 17.85, -45.9, -34.15];
/// The two galleries beside the shaft of the atrium.
const WEST: Area = [-8.9, -6., -58., -45.9];
const EAST: Area = [6., 8.9, -58., -45.9];

fn inside(p: V, a: Area) -> bool {
    p.0 > a[0] && p.0 < a[1] && p.2 > a[2] && p.2 < a[3] && p.1 > Y4 - 0.1 && p.1 < TOP + 0.1
}

/// The board sits between walnut from floor to ceiling.
const BOARD_WALL: Dress = Dress { rows: &[0.14, 1.02, 3.02, 4.56], wide: 1.12, deep: 0.018, paint: Paint(WOOD, 0x443528, 0.62), foot: NERO, strip: BRASS };
/// The bar is a shade darker, and lower down.
const BAR_WALL: Dress = Dress { rows: &[0.14, 1.32, 4.56], wide: 0.94, deep: 0.018, paint: Paint(WOOD, 0x382a1f, 0.66), foot: NERO, strip: BRASS };
/// The garden has walls of stone, laid in long courses.
const GARDEN_WALL: Dress = Dress { rows: &[0.14, 0.78, 1.42, 2.06, 2.70, 3.34, 3.98, 4.58], wide: 1.9, deep: 0.018, paint: STONE, foot: Paint(CONCRETE, 0x232529, 0.8), strip: STONE };
const STONE: Paint = Paint(CONCRETE, 0x33353a, 0.9);
/// Behind the lifts live the people who serve. Wood only as high as a trolley reaches, and above
/// it the wallpaper that the first owner chose.
const CORRIDOR: Area = [-17.85, 17.85, -61.9, -58.1];
const GUEST: Area = [-11.85, -4.15, -69.85, -62.1];
const STAFF: Area = [-3.85, 5.85, -69.85, -62.1];
const STORE: Area = [6.15, 13.85, -69.85, -62.1];
const HALL_LOW: Dress = Dress { rows: &[0.14, 1.06, 1.14], wide: 0.82, deep: 0.018, paint: Paint(WOOD, 0x35281e, 0.62), foot: NERO, strip: BRASS };
const HALL_HIGH: Dress = Dress { rows: &[1.145, 4.59], wide: 1.06, deep: 0.003, paint: plain(0x4a4236, 1.05), foot: NERO, strip: plain(0x4a4236, 1.) };
const GUEST_LOW: Dress = Dress { rows: &[0.14, 0.92, 0.99], wide: 0.62, deep: 0.018, paint: plain(0x2d332f, 0.55), foot: plain(0x171a18, 0.6), strip: plain(0x2d332f, 0.5) };
const GUEST_HIGH: Dress = Dress { rows: &[0.995, 4.59], wide: 0.70, deep: 0.003, paint: plain(0x51483c, 1.05), foot: NERO, strip: plain(0x51483c, 1.) };
const STAFF_LOW: Dress = Dress { rows: &[0.14, 1.26, 1.31], wide: 1.22, deep: 0.018, paint: plain(0x33403c, 0.42), foot: plain(0x141716, 0.6), strip: plain(0x33403c, 0.5) };
const STAFF_HIGH: Dress = Dress { rows: &[1.315, 4.59], wide: 2.6, deep: 0.003, paint: plain(0x4c4a42, 1.05), foot: NERO, strip: plain(0x4c4a42, 1.) };
const TILED: Dress = Dress { rows: &[0.14, 0.52, 0.90, 1.28, 1.66, 2.04], wide: 0.38, deep: 0.010, paint: plain(0x3f4642, 0.24), foot: plain(0x1c1f1e, 0.5), strip: plain(0x3f4642, 0.3) };
const STORE_HIGH: Dress = Dress { rows: &[2.045, 4.59], wide: 2.6, deep: 0.003, paint: plain(0x413f3a, 1.05), foot: NERO, strip: plain(0x413f3a, 1.) };
const DRESSED: [(Area, &Dress); 13] = [
    (BOARDROOM, &BOARD_WALL), (BAR, &BAR_WALL), (GARDEN, &GARDEN_WALL), (WEST, &BOARD_WALL), (EAST, &BOARD_WALL),
    (CORRIDOR, &HALL_LOW), (CORRIDOR, &HALL_HIGH), (GUEST, &GUEST_LOW), (GUEST, &GUEST_HIGH), (STAFF, &STAFF_LOW), (STAFF, &STAFF_HIGH),
    (STORE, &TILED), (STORE, &STORE_HIGH),
];

pub fn draws(b: &mut Builder, l: &Level, s: &Block) -> bool {
    let (low, high) = (s.p - s.h, s.p + s.h);
    if !(-18.2..18.2).contains(&s.p.0) || !(-70.2..-33.).contains(&s.p.2) || low.1 < Y4 - 0.45 || high.1 > TOP + 0.05 {
        return false;
    }
    match s.kind {
        // The floor itself. What lies on it is put down in `build`.
        Kind::Wood if (high.1 - Y4).abs() < 0.01 && s.h.1 < 0.25 => {
            bed(b, s, &|n, shade, at| structure(s.kind, n, at, shade), &|shade, at| {
                if shade < 0.5 { Paint(CONCRETE, 0x3a3f47, 1.) } else if inside(at, GARDEN) { Paint(CARPET, 0x1b1e12, 1.) } else { Paint(WOOD, 0x15100c, 1.) }
            });
        }
        Kind::Wood | Kind::Panel | Kind::Concrete if s.h.0.min(s.h.2) < 0.2 && s.h.1 > 0.09 => return wall(b, s),
        Kind::Duct if inside(s.p, BOARDROOM) || inside(s.p, BAR) || (s.h.2 > 5. && s.p.0.abs() > 16.) => boxed(b, s, TOP),
        Kind::Planter => bed_of_stone(b, s),
        Kind::Seat if s.h.2 > 0.95 && s.h.1 < 0.3 => bench(b, s),
        Kind::Desk if s.h.2 > 3.4 => board_table(b, s),
        Kind::Desk if s.h.2 > 2.9 && s.p.0 > 15. => counter(b, s),
        Kind::Desk if inside(s.p, STAFF) => canteen(b, s),
        Kind::Rack if s.p.0 > 17. && s.h.2 > 2.9 => bottles(b, s),
        _ => {
            let _ = l;
            return false;
        }
    }
    true
}

/// The three tubes of the long lamp hang in one housing, which is built below. Everything else
/// that shines up here stands on a table or a floor and brings its own shade.
pub fn houses(lamp: &Lamp) -> bool {
    // The landing outside has lamps on the same circuit, which hang in fixtures.rs.
    lamp.circuit == Circuit::Garden && lamp.p.2 < -34. && (lamp.form == Form::Bulb || (lamp.p - BEAM).flat().len() < 2.6)
}

pub fn build(b: &mut Builder, l: &Level) {
    garden(b, l);
    galleries(b);
    boardroom(b);
    bar(b);
}

/// A wall between two rooms, or between a room and the garden: every side as its room wants it.
fn wall(b: &mut Builder, s: &Block) -> bool {
    let out = if s.h.0 < s.h.2 { X } else { Z };
    let mine: Vec<(Face, &Dress)> = [1., -1.]
        .into_iter()
        .map(|t| Face::of(s, out * t))
        .flat_map(|f| DRESSED.iter().filter_map(move |(area, dress)| Some((f.within(*area)?, *dress))))
        .collect();
    if mine.is_empty() {
        return false;
    }
    b.sides(s.p - s.h, s.p + s.h, &|n, shade, at| match DRESSED.iter().find(|(area, _)| inside(at, *area)) {
        // Behind the leaves it is dark. Reveals of doors and windows are of the same wood.
        Some(_) if n.1 == 0. && n.dot(out).abs() > 0.5 => DARK,
        Some((_, dress)) => Paint(dress.paint.0, toned(dress.paint.1, 0.7), 0.8),
        None => structure(s.kind, n, at, shade),
    });
    for (f, dress) in mine {
        panel(b, &f, Y4, dress);
    }
    true
}

// --- Behind the lifts ---

/// Where the staff eat: two canteen tables that somebody pushed together, and a break that has
/// just begun for one of them and is almost over for the other.
fn canteen(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.0 * 2., s.h.2 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let steel = metal(0x44474a, 0.55);
    for (t, turn) in [(-1., 0.5), (1., -0.8)] {
        let mut p = k.part(V(t * long * 0.25, 0., t * 0.006), turn, 0.);
        let w = long * 0.5 - 0.014;
        p.board(V(0., tall - 0.013, 0.), V(w, 0.026, deep), 0.004, plain(0x5c5a50, 0.34));
        // The band around the edge has come off at one corner.
        for (z, short) in [(-1., 0.), (1., if t > 0. { 0.17 } else { 0. })] {
            p.slip(V(-short * 0.5, tall - 0.013, z * (deep * 0.5 + 0.0006)), V(w - 0.01 - short, 0.022, 0.0012), plain(0x1b1c1a, 0.4));
            p.board(V(0., tall - 0.053, z * (deep * 0.5 - 0.085)), V(w - 0.12, 0.045, 0.022), 0.003, steel);
        }
        for x in [-1., 1.] {
            p.slip(V(x * (w * 0.5 + 0.0006), tall - 0.013, 0.), V(0.0012, 0.022, deep - 0.01), plain(0x1b1c1a, 0.4));
            p.board(V(x * (w * 0.5 - 0.06), tall - 0.053, 0.), V(0.022, 0.045, deep - 0.12), 0.003, steel);
            for z in [-1., 1.] {
                let (u, v) = (x * (w * 0.5 - 0.055), z * (deep * 0.5 - 0.055));
                p.board(V(u, (tall - 0.03) * 0.5, v), V(0.034, tall - 0.034, 0.034), 0.004, steel);
                p.slip(V(u, 0.011, v), V(0.042, 0.022, 0.042), plain(0x0e0e0e, 0.8));
            }
        }
    }
    let china = plain(0x8d887c, 0.22);
    // Noodles, on a tray.
    let mut p = k.part(V(0.68, tall, -0.27), 176., 0.);
    p.board(V(0., 0.006, 0.), V(0.42, 0.012, 0.29), 0.005, plain(0x3a1813, 0.3));
    p.lathe(V(-0.04, 0.012, 0.01), &[(0.036, 0.), (0.042, 0.006), (0.078, 0.038), (0.094, 0.072), (0.090, 0.072), (0.079, 0.052), (0.001, 0.050)], china, 26);
    p.lathe(V(-0.04, 0.012, 0.01), &[(0.081, 0.054), (0.001, 0.0545)], plain(0x4a2c10, 0.10), 20);
    for i in 0..9 {
        let a = i as f32 * 0.7;
        let (u, v) = (-0.04 + a.sin() * 0.030, 0.01 + (a * 1.7).cos() * 0.028);
        p.cord(V(u - a.cos() * 0.04, 0.066, v - a.sin() * 0.03), V(u + a.cos() * 0.045, 0.067, v + a.sin() * 0.035), -0.006, 0.0022, plain(0x9c8655, 0.5));
    }
    for d in [0., 0.011] {
        p.wire(V(0.075 + d, 0.016, 0.11), V(0.105 + d * 2., 0.017, -0.11), 0.0032, Paint(WOOD, 0x6a4a2c, 0.6));
    }
    tumbler(&mut p, V(0.15, 0.012, -0.08), 0.5);
    // A tin with rice in it, its lid, a fork, and coffee from the kettle.
    let mut p = k.part(V(-0.72, tall, 0.27), 8., 0.);
    let tin = metal(0x6c6e6c, 0.36);
    p.board(V(0., 0.004, 0.), V(0.20, 0.006, 0.13), 0.002, tin);
    for t in [-1., 1.] {
        p.board(V(0., 0.026, t * 0.064), V(0.20, 0.048, 0.003), 0.001, tin);
        p.board(V(t * 0.0985, 0.026, 0.), V(0.003, 0.048, 0.13), 0.001, tin);
    }
    p.cushion(V(-0.034, 0.020, 0.), V(0.122, 0.036, 0.120), plain(0x8e897a, 0.9));
    p.cushion(V(0.062, 0.017, 0.), V(0.064, 0.030, 0.118), plain(0x3a1c0c, 0.35));
    p.board(V(0.235, 0.006, 0.02), V(0.206, 0.010, 0.136), 0.003, tin);
    p.cord(V(-0.15, 0.003, 0.08), V(-0.146, 0.003, -0.02), 0., 0.004, tin);
    p.slip(V(-0.146, 0.003, -0.05), V(0.020, 0.002, 0.05), tin);
    mug(&mut p, V(-0.16, 0., -0.12), 70., 0x2e4a4c);
    // Whoever sat there has gone, and left the cup and what one leaves on a table.
    let mut p = k.part(V(-0.62, tall, -0.26), 20., 0.);
    mug(&mut p, V(0.10, 0., 0.04), 200., 0x6a665c);
    p.lathe(V(-0.02, 0., 0.), &[(0.040, 0.), (0.043, 0.004), (0.046, 0.022), (0.042, 0.022), (0.036, 0.006), (0.001, 0.006)], plain(0x2a2e30, 0.2), 20);
    for (a, l) in [(0.3f32, 0.030), (2.2, 0.022), (4.4, 0.026)] {
        p.wire(V(-0.02 + a.cos() * 0.022, 0.010, a.sin() * 0.022), V(-0.02 + a.cos() * (0.022 + l), 0.024, a.sin() * (0.022 + l)), 0.0035, plain(0xa0987c, 0.9));
    }
    // Yesterday's paper, folded: headline, picture, columns.
    let mut p = k.part(V(0.74, tall, 0.25), -11., 0.);
    p.board(V(0., 0.004, 0.), V(0.29, 0.007, 0.21), 0.002, soft(0x726e62));
    p.slip(V(0.004, 0.0085, -0.003), V(0.285, 0.0015, 0.205), soft(0x7c786c));
    let ink = plain(0x24231f, 0.9);
    p.slip(V(-0.02, 0.0094, -0.082), V(0.20, 0.0004, 0.020), ink);
    p.slip(V(0.072, 0.0094, -0.010), V(0.112, 0.0004, 0.080), plain(0x3a3833, 0.9));
    for row in 0..13 {
        let v = -0.050 + row as f32 * 0.0112;
        let wide = 0.118 - 0.04 * (row % 5 == 4) as i32 as f32;
        p.slip(V(-0.128 + wide * 0.5, 0.0094, v), V(wide, 0.0004, 0.0032), ink);
        if row > 7 {
            p.slip(V(0.016 + wide * 0.5, 0.0094, v), V(wide, 0.0004, 0.0032), ink);
        }
    }
    // Rings of old cups.
    for (u, v, r) in [(0.21, 0.17, 0.037), (0.02, -0.12, 0.036), (-0.95, 0.02, 0.037), (0.98, 0.20, 0.036)] {
        k.lathe(V(u, tall, v), &[(r - 0.003, 0.0004), (r, 0.0007), (r + 0.002, 0.0004)], plain(0x2a1d12, 0.4), 22);
    }
}

/// A mug with an ear, and something black in it.
fn mug(k: &mut Bench, foot: V, turn: f32, tint: u32) {
    let mut m = k.part(foot, turn, 0.);
    let paint = plain(tint, 0.18);
    m.lathe(V(0., 0., 0.), &[(0.030, 0.), (0.037, 0.005), (0.039, 0.030), (0.039, 0.086), (0.0375, 0.089), (0.0355, 0.086), (0.0350, 0.058)], paint, 22);
    m.lathe(V(0., 0., 0.), &[(0.0355, 0.058), (0.001, 0.0585)], plain(0x120a05, 0.06), 16);
    m.hoop(V(0.040, 0.046, 0.), (X, Y), 0.023, 0.0046, paint);
}

// --- The boardroom ---

fn boardroom(b: &mut Builder) {
    planks(b, BOARDROOM, Y4, (0.19, 2.4), Paint(WOOD, 0x35281c, 0.55));
    // A carpet under the table, with a darker border.
    let [w, e, n, s] = [-17.0, -10.2, -57.2, -47.5];
    spread(b, [w, e, n, s], Y4 + 0.006, Paint(CARPET, 0x1a0c0d, 1.));
    spread(b, [w + 0.24, e - 0.24, n + 0.24, s - 0.24], Y4 + 0.008, Paint(CARPET, 0x4c3a24, 1.));
    spread(b, [w + 0.27, e - 0.27, n + 0.27, s - 0.27], Y4 + 0.010, Paint(CARPET, 0x321316, 1.));
    // The ceiling: a grid of beams around dark fields.
    let wood = Paint(WOOD, 0x3a2417, 0.7);
    let [w, e, n, s] = BOARDROOM;
    for i in 0..5 {
        let x = w + (e - w) * i as f32 / 4.;
        b.slab(V((x - 0.10).max(w), TOP - 0.26, n), V((x + 0.10).min(e), TOP, s), wood);
    }
    for i in 0..6 {
        let z = n + (s - n) * i as f32 / 5.;
        b.slab(V(w, TOP - 0.24, (z - 0.10).max(n)), V(e, TOP - 0.01, (z + 0.10).min(s)), wood);
    }
    long_lamp(b);
    screens(b);
}

/// Five metres of light in a black housing, on four wires.
fn long_lamp(b: &mut Builder) {
    let mut k = Bench::new(b, BEAM, 90.);
    let black = metal(0x17150f, 0.7);
    for t in [-1., 1.] {
        k.board(V(0., 0.03, t * 0.056), V(5., 0.075, 0.012), 0.003, black);
        k.board(V(t * 2.503, 0.03, 0.), V(0.012, 0.075, 0.122), 0.003, BRASS);
    }
    k.board(V(0., 0.062, 0.), V(5., 0.012, 0.11), 0.003, black);
    // The pane in front of the tubes.
    k.slip(V(0., -0.006, 0.), V(4.96, 0.012, 0.094), Paint(GLOW, 0xe0a868, 1.));
    for u in [-2.2, 2.2] {
        k.wire(V(u, 0.068, 0.), V(u, TOP - BEAM.1 - 0.2, 0.), 0.0025, metal(0x4a4a48, 0.6));
        k.lathe(V(u, 0., 0.), &[(0.04, TOP - BEAM.1 - 0.27), (0.04, TOP - BEAM.1 - 0.24)], black, 14);
    }
    k.cord(V(2.2, 0.07, 0.), V(2.35, TOP - BEAM.1 - 0.2, 0.05), 0.04, 0.003, plain(0x141210, 0.8));
}

/// What the company is worth tonight, on eight panes.
fn screens(b: &mut Builder) {
    let mut k = Bench::new(b, V(-13.6, Y4 + 1.12, -57.9), 0.);
    let (wide, tall) = (1.38, 0.80);
    k.board(V(0., 0.80, 0.03), V(wide * 4. + 0.10, tall * 2. + 0.10, 0.05), 0.006, plain(0x0a0a0b, 0.5));
    for i in 0..4 {
        for j in 0..2 {
            let c = V((i as f32 - 1.5) * wide, tall * (j as f32 + 0.5), 0.07);
            k.board(c, V(wide - 0.014, tall - 0.014, 0.03), 0.004, plain(0x08080a, 0.12));
            let on = i * 2 + j != 1 && i * 2 + j != 7;
            if on {
                figures(&mut k, c + V(0., 0., 0.0156), (wide - 0.10, tall - 0.10), (i * 2 + j) as i32);
            }
            // The light that tells whether it is on. The two dark ones show how dusty all are.
            k.slip(c + V(wide * 0.45, -tall * 0.47, 0.016), V(0.02, 0.003, 0.003), Paint(GLOW, if on { 0x203040 } else { 0x501008 }, 1.));
        }
    }
    // Cables that were meant to vanish behind the wood.
    k.cord(V(-2.4, 0.02, 0.05), V(-2.55, -1.0, 0.05), 0.02, 0.006, plain(0x101010, 0.8));
    k.cord(V(-2.36, 0.02, 0.05), V(-2.42, -1.0, 0.06), 0.03, 0.005, plain(0x18130e, 0.8));
}

/// One pane of numbers without words: a course that falls, columns, or rows of small faces that
/// are for sale.
fn figures(k: &mut Bench, mid: V, (wide, tall): (f32, f32), sort: i32) {
    let r = |i: i32| dice(sort * 91 + i);
    let glow = |c: u32| Paint(GLOW, c, 1.);
    // What lies over something else is a hair in front of it (`up`), or two chunks would take
    // turns in winning.
    let mut bar = |x: f32, y: f32, w: f32, h: f32, up: i32, c: u32| {
        k.slip(mid + V((x - 0.5) * wide, (y - 0.5) * tall, 0.0012 * up as f32), V(w * wide, h * tall, 0.0008), glow(c));
    };
    // A thin grid behind everything, and a line of headings.
    for i in 0..5 {
        bar(0.5, 0.08 + 0.18 * i as f32, 0.96, 0.0025, 0, 0x0c1a20);
    }
    for i in 0..4 {
        bar(0.10 + 0.24 * i as f32, 0.95, 0.10 + 0.05 * r(i), 0.022, 0, 0x1c3a44);
    }
    match sort % 3 {
        0 => {
            let mut y = 0.72;
            for i in 0..42 {
                let step = (r(i + 10) - 0.56) * 0.09;
                let next = f32::clamp(y + step, 0.10, 0.84);
                let x = 0.03 + 0.0225 * i as f32;
                bar(x, (y + next) * 0.5, 0.012, (next - y).abs() + 0.012, 2, if step < 0. { 0x7a2210 } else { 0x2a6a58 });
                bar(x, (y + next) * 0.5, 0.0018, (next - y).abs() + 0.05, 1, if step < 0. { 0x4a160a } else { 0x1a4438 });
                y = next;
            }
        }
        1 => {
            for i in 0..18 {
                let h = 0.12 + 0.60 * r(i + 60) * (0.4 + 0.6 * i as f32 / 18.);
                bar(0.05 + 0.053 * i as f32, 0.08 + h * 0.5, 0.034, h, 1, if i > 14 { 0x8a5a1c } else { 0x25505e });
            }
        }
        _ => {
            for i in 0..8 {
                for j in 0..4 {
                    let (x, y) = (0.075 + 0.121 * i as f32, 0.17 + 0.205 * j as f32);
                    let sold = r(i * 4 + j + 200) > 0.7;
                    bar(x, y, 0.095, 0.17, 1, if sold { 0x2a0d08 } else { 0x0f2228 });
                    bar(x, y + 0.02, 0.034, 0.075, 2, if sold { 0x5a1c10 } else { 0x35606a });
                    bar(x, y - 0.052, 0.066, 0.045, 2, if sold { 0x5a1c10 } else { 0x2c525c });
                }
            }
        }
    }
}

/// The long table: leaves of walnut around a river of black stone, on two feet of stone.
fn board_table(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 90.);
    let n = 8;
    let each = long / n as f32;
    let river = 0.56;
    let half = (deep - river) * 0.5;
    for i in 0..n {
        let u = -long * 0.5 + each * (i as f32 + 0.5);
        for t in [-1., 1.] {
            let veneer = Paint(WOOD + WIPED, toned(0x403020, 0.9 + 0.2 * k.dice(i * 2 + t as i32)), 0.44);
            k.board(V(u, tall - 0.027, t * (river + half) * 0.5), V(each - 0.0025, 0.054, half - 0.006), 0.006, veneer);
        }
        if i % 2 == 0 {
            k.board(V(u + each * 0.5, tall - 0.028, 0.), V(each * 2. - 0.002, 0.052, river - 0.004), 0.004, Paint(MARBLE + WIPED, NERO.1, NERO.2));
        }
        // A strip of brass where wood and stone meet.
        for t in [-1., 1.] {
            k.slip(V(u, tall - 0.0275, t * river * 0.5), V(each, 0.0565, 0.006), BRASS);
        }
    }
    // The frame below, and the two feet.
    let dark = Paint(WOOD, 0x21140d, 0.8);
    for t in [-1., 1.] {
        k.board(V(0., tall - 0.105, t * (deep * 0.5 - 0.16)), V(long - 0.36, 0.09, 0.04), 0.004, dark);
        k.board(V(t * (long * 0.5 - 0.18), tall - 0.105, 0.), V(0.04, 0.09, deep - 0.32), 0.004, dark);
    }
    for u in [-2.1, 2.1] {
        k.board(V(u, (tall - 0.06) * 0.5, 0.), V(1.05, tall - 0.06, 0.74), 0.012, NERO);
        k.board(V(u, 0.02, 0.), V(1.13, 0.04, 0.82), 0.006, BRASS);
    }
    k.board(V(0., 0.36, 0.), V(3.2, 0.34, 0.05), 0.004, dark);
    // A place for everybody: a pad of leather, a glass, a microphone that is always on.
    for i in 0..4 {
        for t in [-1., 1.] {
            let u = [-2.55, -0.85, 0.85, 2.55][i];
            let j = i as i32 * 2 + (t > 0.) as i32;
            let r = k.dice(j + 40);
            let mut p = k.part(V(u + 0.05 * (r - 0.5), tall, t * 0.72), if t > 0. { 0. } else { 180. } + 8. * (r - 0.5), 0.);
            p.slip(V(0., 0.003, 0.), V(0.52, 0.006, 0.36), Paint(LEATHER, 0x17110d, 0.8));
            if r > 0.3 {
                p.slip(V(0.02 * r, 0.008, -0.01), V(0.21, 0.004, 0.297), soft(0x8e887a));
                p.wire(V(0.15, 0.011, -0.08), V(0.18, 0.011, 0.06), 0.004, BRASS);
            }
            tumbler(&mut p, V(-0.33, 0., -0.12), if r > 0.6 { 0.6 } else { 0. });
            p.lathe(V(0.30, 0., -0.20), &[(0.045, 0.), (0.045, 0.012), (0.02, 0.02)], metal(0x1c1a17, 0.6), 14);
            p.cord(V(0.30, 0.02, -0.20), V(0.27, 0.27, -0.09), -0.03, 0.004, metal(0x1c1a17, 0.7));
            p.lathe(V(0.27, 0.26, -0.09), &[(0.007, 0.), (0.010, 0.006), (0.010, 0.03), (0.004, 0.036)], plain(0x141414, 0.9), 10);
        }
    }
    // Water for everybody in the middle, and what the chairman smokes.
    for (u, sort) in [(-1.7, 3), (1.6, 6)] {
        let p = V(u, tall, 0.04);
        k.lathe(p, &[(0.05, 0.), (0.056, 0.01), (0.060, 0.09), (0.034, 0.17), (0.026, 0.21), (0.033, 0.25)], plain(0x4a5254, 0.1), 18);
        for i in 0..sort {
            let a = i as f32 * 1.05;
            tumbler(&mut k, V(u + 0.17 * a.cos(), tall, 0.04 + 0.17 * a.sin()), 0.);
        }
    }
    let ash = V(-3.05, tall, 0.34);
    k.lathe(ash, &[(0.075, 0.), (0.085, 0.01), (0.085, 0.032), (0.066, 0.032), (0.058, 0.010), (0.001, 0.010)], plain(0x2c2a26, 0.12), 20);
    k.wire(ash + V(0.03, 0.036, 0.0), ash + V(0.15, 0.045, 0.03), 0.0085, plain(0x3a2110, 0.9));
    k.wire(ash + V(0.022, 0.0355, -0.002), ash + V(0.032, 0.0362, 0.0), 0.0088, plain(0x77726a, 1.2));
}

// --- The bar ---

fn bar(b: &mut Builder) {
    planks(b, BAR, Y4, (0.14, 1.7), Paint(WOOD, 0x2c2018, 0.6));
    // Behind the counter one stands on rubber, not on wood.
    spread(b, [16.55, 17.2, -55., -49.], Y4 + 0.008, plain(0x101112, 0.8));
    // The ceiling is painted black, with slats below it.
    battens(b, BAR, TOP, (0.05, 0.09, 0.21), Paint(WOOD, 0x35221a, 0.8));
    for p in BELLS {
        pendant(b, p, TOP - 0.09, 0.15, metal(0x6b4a22, 0.5), 0xffb060);
    }
    // One of the seats belongs to somebody who drinks alone.
    let mut k = Bench::new(b, V(11.5, Y4 + 0.555, -56.4), 0.);
    tumbler(&mut k, V(-0.1, 0., 0.16), 0.7);
}

/// The counter: a slab of black stone on a front of leather, with a rail for the feet.
fn counter(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    // The guests stand west of it.
    let mut k = Bench::new(b, s.p - Y * s.h.1, -90.);
    let half = deep * 0.5;
    let dark = Paint(WOOD, 0x2b1a11, 0.7);
    k.board(V(0., 0.55, -0.02), V(long - 0.10, 1.0, deep - 0.20), 0.004, dark);
    k.board(V(0., 0.06, 0.0), V(long - 0.06, 0.12, deep - 0.16), 0.006, plain(0x0d0d0e, 0.7));
    // Leather in fields, each with a frame of wood around it.
    let n = 7;
    let each = (long - 0.10) / n as f32;
    for i in 0..n {
        let u = -(long - 0.10) * 0.5 + each * (i as f32 + 0.5);
        k.cushion(V(u, 0.56, half - 0.125), V(each - 0.07, 0.74, 0.09), Paint(LEATHER, toned(0x1f2a20, 0.85 + 0.3 * k.dice(i)), 0.75));
        k.board(V(u - each * 0.5, 0.56, half - 0.105), V(0.055, 0.86, 0.05), 0.006, Paint(WOOD, 0x402718, 0.6));
    }
    k.board(V(long * 0.5 - 0.05, 0.56, half - 0.105), V(0.055, 0.86, 0.05), 0.006, Paint(WOOD, 0x402718, 0.6));
    for h in [0.155, 0.965] {
        k.board(V(0., h, half - 0.105), V(long - 0.10, 0.05, 0.055), 0.006, Paint(WOOD, 0x402718, 0.6));
    }
    // The stone, worn round where thirty years of elbows lay.
    k.board(V(0., tall - 0.025, 0.), V(long + 0.04, 0.05, deep), 0.014, Paint(MARBLE + WIPED, NERO.1, 0.56));
    k.board(V(0., tall - 0.062, half - 0.03), V(long + 0.02, 0.024, 0.014), 0.004, BRASS);
    // The rail for the feet and the one for the hands.
    for (h, v, r) in [(0.20, half + 0.05, 0.024), (0.90, half + 0.02, 0.016)] {
        k.rod(V(-long * 0.5 + 0.08, h, v), V(long * 0.5 - 0.08, h, v), r, BRASS);
        for i in 0..5 {
            let u = (i as f32 / 4. - 0.5) * (long - 0.6);
            k.rod(V(u, h, v), V(u, h, half - 0.09), r * 0.7, BRASS);
            k.lathe(V(u, 0., 0.), &[(0.0005, 0.), (0.001, 0.001)], BRASS, 3);
        }
        for t in [-1., 1.] {
            k.lathe(V(t * (long * 0.5 - 0.07), h - r * 1.5, v), &[(0.001, 0.), (r * 1.2, r * 0.5), (r * 1.5, r * 1.5), (r * 1.2, r * 2.5), (0.001, r * 3.)], BRASS, 14);
        }
    }
    // Two taps in the middle, on a column of brass, and the grid that catches the foam.
    let u = -0.55;
    k.board(V(u, tall + 0.006, -0.05), V(0.44, 0.012, 0.26), 0.003, metal(0x2a2b2c, 0.5));
    for i in 0..9 {
        k.slip(V(u - 0.19 + 0.0475 * i as f32, tall + 0.0135, -0.05), V(0.012, 0.004, 0.23), metal(0x6e6c66, 0.45));
    }
    k.lathe(V(u, tall, -0.24), &[(0.075, 0.), (0.075, 0.015), (0.045, 0.03), (0.040, 0.25), (0.052, 0.28)], BRASS, 20);
    k.rod(V(u - 0.17, tall + 0.32, -0.24), V(u + 0.17, tall + 0.32, -0.24), 0.045, BRASS);
    for (i, d) in [-0.11, 0.0, 0.11].into_iter().enumerate() {
        k.wire(V(u + d, tall + 0.31, -0.20), V(u + d, tall + 0.29, -0.13), 0.011, BRASS);
        k.wire(V(u + d, tall + 0.295, -0.132), V(u + d, tall + 0.235, -0.128), 0.010, BRASS);
        let grip = plain([0x1a1412, 0x4a120e, 0x20281e][i], 0.4);
        k.lathe(V(u + d, tall + 0.35, -0.205), &[(0.008, 0.), (0.010, 0.03), (0.019, 0.06), (0.022, 0.15), (0.014, 0.175), (0.001, 0.18)], grip, 14);
    }
    // The sink on the side of the barkeeper, with its tap.
    k.board(V(1.75, tall - 0.003, -0.16), V(0.52, 0.010, 0.38), 0.004, metal(0x62635f, 0.42));
    k.slip(V(1.75, tall + 0.0025, -0.16), V(0.45, 0.002, 0.31), plain(0x0c0d0d, 0.3));
    k.lathe(V(1.75, tall, -0.38), &[(0.026, 0.), (0.024, 0.02), (0.012, 0.03), (0.012, 0.24)], metal(0x77756e, 0.35), 14);
    k.cord(V(1.75, tall + 0.24, -0.38), V(1.75, tall + 0.20, -0.18), -0.06, 0.011, metal(0x77756e, 0.35));
    // What stands around at two in the morning.
    let mut sort = 0;
    for (u, v) in [(-2.52, 0.12), (-2.33, -0.06), (0.35, 0.18), (0.98, 0.02), (2.62, 0.05)] {
        sort += 1;
        tumbler(&mut k, V(u, tall, v), [0.5, 0., 0.8, 0., 0.3][sort as usize - 1]);
    }
    for (u, v, i) in [(-2.75, -0.18, 5), (-2.62, -0.26, 11), (0.62, -0.2, 17), (2.78, -0.2, 2)] {
        bottle(&mut k, V(u, tall, v), i, Seen::Around);
    }
    // A cloth over the edge of the sink, a bowl of nuts, coasters.
    crumpled(&mut k, V(1.36, tall, -0.12), V(0.24, 0.045, 0.30), 3, soft(0x5a5448));
    k.lathe(V(0.72, tall, 0.15), &[(0.045, 0.), (0.08, 0.045), (0.085, 0.05), (0.07, 0.04), (0.001, 0.028)], metal(0x59431f, 0.7), 18);
    for u in [-2.52, 0.35, -1.45, 2.05] {
        k.lathe(V(u, tall, if u < -2. { 0.12 } else { 0.18 }), &[(0.047, 0.), (0.047, 0.0025), (0.001, 0.003)], plain(0x3a120f, 1.), 16);
    }
}

/// The wall of bottles behind the bar. The light sits below the front edge of every board.
fn bottles(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, -90.);
    let wood = Paint(WOOD, 0x3a2417, 0.6);
    let back = -deep * 0.5;
    // Cupboards below, with doors and small knobs.
    k.board(V(0., 0.45, -0.03), V(long, 0.80, deep - 0.06), 0.004, wood);
    k.board(V(0., 0.04, -0.05), V(long - 0.04, 0.08, deep - 0.12), 0.004, plain(0x0d0d0e, 0.8));
    k.board(V(0., 0.88, 0.0), V(long + 0.02, 0.04, deep), 0.008, Paint(MARBLE + WIPED, NERO.1, NERO.2));
    for i in 0..10 {
        let u = (i as f32 - 4.5) * long * 0.0985;
        // One of the doors is a fridge and hums.
        if i == 6 || i == 7 {
            k.board(V(u, 0.46, deep * 0.5 - 0.055), V(long * 0.095, 0.74, 0.03), 0.004, metal(0x1c1d1f, 0.6));
            k.slip(V(u, 0.46, deep * 0.5 - 0.0395), V(long * 0.075, 0.62, 0.003), Paint(GLOW, 0x1a1008, 1.));
            for j in 0..6 {
                bottle(&mut k, V(u - 0.19 + 0.076 * j as f32, 0.17, deep * 0.5 - 0.075), i * 40 + j, Seen::Little);
            }
        } else {
            k.board(V(u, 0.46, deep * 0.5 - 0.055), V(long * 0.095, 0.74, 0.024), 0.005, Paint(WOOD, toned(0x452b1b, 0.9 + 0.2 * k.dice(i)), 0.55));
        }
        let side = if i % 2 == 0 { 0.4 } else { -0.4 };
        k.lathe(V(u + side * long * 0.095, 0., 0.), &[(0.001, 0.), (0.0011, 0.001)], BRASS, 3);
        k.wire(V(u + side * long * 0.095, 0.58, deep * 0.5 - 0.05), V(u + side * long * 0.095, 0.58, deep * 0.5 - 0.018), 0.011, BRASS);
    }
    // The back of it is a mirror that has gone brown.
    k.slip(V(0., (0.9 + tall) * 0.5, back + 0.02), V(long, tall - 0.9, 0.03), metal(0x3a2c1c, 0.30));
    for t in [-1., -0.34, 0.34, 1.] {
        k.board(V(t * (long * 0.5 - 0.02), (0.9 + tall) * 0.5, -0.06), V(0.04, tall - 0.9, deep - 0.12), 0.004, wood);
    }
    k.board(V(0., tall - 0.03, -0.05), V(long + 0.04, 0.06, deep - 0.06), 0.008, wood);
    let boards = [0.90, 1.31, 1.71];
    for (j, h) in boards.into_iter().enumerate() {
        if j > 0 {
            k.board(V(0., h - 0.012, -0.07), V(long - 0.06, 0.024, deep - 0.16), 0.004, wood);
            k.board(V(0., h - 0.012, deep * 0.5 - 0.145), V(long - 0.06, 0.030, 0.012), 0.003, BRASS);
        }
        // The strip of light belongs to the board above.
        let above = if j < 2 { boards[j + 1] - 0.028 } else { tall - 0.064 };
        k.slip(V(0., above, deep * 0.5 - 0.16), V(long - 0.12, 0.007, 0.012), Paint(GLOW, 0xc87830, 1.));
        let mut u = -long * 0.5 + 0.10;
        let mut n = 0;
        while u < long * 0.5 - 0.10 {
            let r = k.dice(j as i32 * 100 + n);
            n += 1;
            // Not where the uprights are.
            let post = [-0.34, 0.34].iter().any(|t| (u - t * long * 0.5).abs() < 0.075);
            if r > 0.12 && !post {
                bottle(&mut k, V(u, h, -0.05 - 0.05 * r), j as i32 * 71 + n * 3, Seen::Front);
                if r > 0.55 {
                    bottle(&mut k, V(u + 0.045, h, -0.165), j as i32 * 91 + n * 5, Seen::Little);
                }
            }
            u += 0.098 + 0.03 * r;
        }
    }
    // Glasses hang upside down from the lowest beam of the ceiling above the counter.
    let rail = tall + 0.02;
    for i in 0..16 {
        let u = (i as f32 - 7.5) * 0.17;
        let mut g = k.part(V(u, rail + 0.2, 0.04), 0., 180.);
        goblet(&mut g, V(0., 0., 0.), 0.);
    }
    k.board(V(0., rail + 0.215, 0.04), V(2.9, 0.022, 0.16), 0.004, wood);
    for u in [-1.42, 1.42] {
        k.wire(V(u, tall - 0.02, 0.04), V(u, rail + 0.21, 0.04), 0.008, BRASS);
    }
}

// --- The garden ---

/// Paths of basalt between the beds, moss in the joints, and leaves that hang from everything.
fn garden(b: &mut Builder, l: &Level) {
    let stone = Paint(CONCRETE, 0x303236, 0.62);
    // Large slabs where people walk. The floor leaves out the shaft of the ventilation.
    for area in [[-PATH, PATH, -45.9, -34.15], [7.1, 17.85, -45.9, -34.15], [-16.25, -7.1, -45.9, -34.15], [-17.85, -16.25, -43.2, -34.15], [-17.85, -16.25, -45.9, -44.28]] {
        slabs(b, area, Y4, (1.25, 0.84), 0.014, stone);
    }
    // Small ones on both sides of the way, where the wheels of the gardener have to stay out,
    // and between the two an iron grate that swallows the water.
    for [w, e] in [[-7.1, -PATH - GRATE], [PATH + GRATE, 7.1]] {
        slabs(b, [w, e, -45.9, -34.15], Y4, (0.17, 0.15), 0.013, Paint(CONCRETE, 0x2b2c2f, 0.60));
    }
    for t in [-1., 1.] {
        grate(b, t * (PATH + GRATE * 0.5), (-45.9, -34.15));
    }
    // Slats below the ceiling, further apart than in the bar.
    battens(b, [-17.85, 17.85, -45.9, -34.15], TOP, (0.07, 0.14, 0.42), Paint(WOOD, 0x34261a, 0.85));
    for p in STEMS {
        stem(b, p);
    }
    for p in SPOTS {
        spot(b, p, TOP - 0.14, 0xffd8a8);
    }
    for s in l.w.iter().filter(|s| s.kind == Kind::Planter && s.p.1 > Y4 && s.p.1 < Y4 + 1.) {
        around(b, s);
    }
    // What grows down from the girders and over the edge of the walls.
    let mut n = 0;
    for s in l.w.iter().filter(|s| s.kind == Kind::Beam && s.p.1 > Y4 && s.p.1 < TOP) {
        let along = if s.h.0 > s.h.2 { X } else { Z };
        let long = s.h.dot(along) * 2.;
        for i in 0..(long / 1.3) as i32 {
            n += 1;
            let at = s.p + along * (long * (dice(n * 7) - 0.5)) + (V(1., 0., 1.) - along) * (0.19 * (dice(n * 7 + 1) - 0.5) * 2.);
            if inside(at, GARDEN) && dice(n * 7 + 2 + i) > 0.35 {
                vines(b, V(at.0, s.p.1 + s.h.1, at.2), 0.5 + 1.1 * dice(n * 7 + 3), n);
            }
        }
    }
    for i in 0..46 {
        let x = -17.4 + 8.0 * dice(i * 5 + 900);
        vines(b, V(x, Y4 + 4.3 - 0.5 * dice(i * 5 + 901), -45.86), 0.7 + 1.9 * dice(i * 5 + 902), i + 500);
    }
    watering(b);
    // Where people come in from the bridge: a mat, and the rain they brought along.
    let [w, e, n, s] = [-1.25, 1.25, -35.55, -34.25];
    spread(b, [w, e, n, s], Y4 + 0.014, Paint(CARPET, 0x14110e, 1.));
    spread(b, [w + 0.06, e - 0.06, n + 0.06, s - 0.06], Y4 + 0.017, Paint(CARPET, 0x2a2018, 1.));
    // It is the stone that one sees, only darker, and around the water it is merely damp.
    let (water, damp) = (Paint(CONCRETE, 0x1d1f21, 0.07), Paint(CONCRETE, 0x282a2d, 0.40));
    for (i, (x, z, w, d)) in [
        (0.35, -36.20, 0.62, 0.30), (-0.80, -36.55, 0.34, 0.20), (0.05, -37.20, 0.20, 0.15), (-1.60, -35.40, 0.22, 0.38), (4.78, -41.70, 0.20, 0.52), (4.60, -40.50, 0.12, 0.18),
    ].into_iter().enumerate() {
        puddle(b, V(x + 0.05, Y4 + 0.0034 + 0.0002 * i as f32, z), (w * 1.5 + 0.07, d * 1.5 + 0.07), damp, i as i32 + 60);
        puddle(b, V(x, Y4 + 0.0050 + 0.0002 * i as f32, z), (w, d), water, i as i32 + 60);
    }
    fallen(b, [-4.9, 4.9, -45.5, -34.6], 70, 11);
    fallen(b, [-10.9, -7.1, -43.4, -36.6], 46, 12);
    fallen(b, [7.1, 10.9, -43.4, -36.6], 46, 13);
}

/// Half the width of the way through the garden, and the width of the drains beside it.
const PATH: f32 = 2.52;
const GRATE: f32 = 0.16;

/// A drain that runs from north to south: grates of cast iron, each half a metre long, in a
/// frame of steel. Below them it is black.
fn grate(b: &mut Builder, x: f32, (from, to): (f32, f32)) {
    let (y, half) = (Y4 + 0.002, GRATE * 0.5);
    spread(b, [x - half, x + half, from, to], y - 0.001, Paint(PLATE, 0x060606, 1.4));
    b.fine = true;
    let each = 0.5;
    for i in 0..((to - from) / each) as i32 {
        let start = from + each * i as f32;
        let mid = V(x, y, start + each * 0.5);
        // Polished by shoes, eaten by water, and one was replaced by a lighter one.
        let tint = toned(0x3a3a3b, 0.75 + 0.4 * dice(i * 3 + x as i32) + if dice(i * 3 + 1) > 0.93 { 0.5 } else { 0. });
        b.round(mid, V(GRATE, 0.02, each), PLATE, |batch| {
            batch.color(tint, 0.72);
            // The top and the two long sides of every bar. Nobody sees its ends.
            let mut bar = |low: V, high: V| {
                let size = high - low;
                let sides = if size.0 > size.2 {
                    [(low, Y * size.1, X * size.0), (V(low.0, low.1, high.2), X * size.0, Y * size.1)]
                } else {
                    [(low, Z * size.2, Y * size.1), (V(high.0, low.1, low.2), Y * size.1, Z * size.2)]
                };
                for (p, u, v) in [(V(low.0, high.1, low.2), Z * size.2, X * size.0), sides[0], sides[1]] {
                    let n = mesh::cross(u, v).unit();
                    batch.normal(n.0, n.1, n.2);
                    batch.quad(p, u, v);
                }
            };
            let h = 0.008;
            for t in [-1., 1.] {
                let side = x + t * (half - 0.010);
                bar(V(side - 0.009, y, start + 0.002), V(side + 0.009, y + h, start + each - 0.002));
            }
            for j in 0..=14 {
                let z = start + 0.006 + (each - 0.012) * j as f32 / 14.;
                let wide = if j % 7 == 0 { 0.011 } else { 0.0070 };
                bar(V(x - half + 0.018, y, (z - wide).max(start + 0.002)), V(x + half - 0.018, y + h - 0.001, (z + wide).min(start + each - 0.002)));
            }
        });
    }
    b.fine = false;
}

/// Leaves that nobody has swept up yet. Most lie flat, some have curled.
fn fallen(b: &mut Builder, [w, e, n, s]: Area, count: i32, sort: i32) {
    b.tiny = true;
    for i in 0..count {
        let r = |j: i32| dice(sort * 1009 + i * 13 + j);
        // More of them at the sides, where the beds are.
        let u = (r(0) - 0.5) * 2.;
        let at = V((w + e) * 0.5 + (e - w) * 0.5 * u.signum() * u.abs().powf(0.6), Y4 + 0.006 + 0.004 * r(1), n + (s - n) * r(2));
        let mut k = Bench::new(b, at, 360. * r(3));
        let (long, wide) = (0.045 + 0.055 * r(4), 0.016 + 0.018 * r(5));
        let paint = Paint(LEAF, [0x3a2a12, 0x2a2c14, 0x4a3214, 0x241c10][(r(6) * 3.99) as usize], 0.8);
        let curl = 0.004 + 0.018 * r(7) * r(7);
        // Two halves, a little folded along the middle.
        for t in [-1., 1.] {
            k.sheet(V(0., 0., -long * 0.5), V(t * wide, curl, long * 0.18), V(0., curl * 0.3, long * 0.82), paint);
        }
    }
    b.tiny = false;
}

/// Boards on both sides of the atrium, from the garden to the corridor.
fn galleries(b: &mut Builder) {
    for area in [WEST, EAST] {
        planks(b, area, Y4, (0.19, 2.4), Paint(WOOD, 0x35281c, 0.5));
    }
    planks(b, CORRIDOR, Y4, (0.19, 2.4), Paint(WOOD, 0x32261c, 0.55));
    planks(b, GUEST, Y4, (0.12, 1.5), Paint(WOOD, 0x3a2d21, 0.72));
    slabs(b, STAFF, Y4, (0.60, 0.60), 0.003, plain(0x343a36, 0.44));
    slabs(b, STORE, Y4, (0.30, 0.30), 0.006, plain(0x3c3733, 0.40));
}

/// A lamp for a garden: a thin stem, and a hat that keeps the light down among the leaves.
fn stem(b: &mut Builder, p: V) {
    let mut k = Bench::new(b, p, 30. * p.0);
    let iron = metal(0x24211c, 0.9);
    k.wire(V(0., -0.48, 0.), V(0., 0.02, 0.), 0.011, iron);
    k.lathe(V(0., 0., 0.), &[(0.115, 0.03), (0.118, 0.036), (0.10, 0.062), (0.045, 0.092), (0.012, 0.10)], iron, 20);
    k.lathe(V(0., 0., 0.), &[(0.11, 0.031), (0.030, 0.052)], Paint(GLOW, 0x5a3a18, 1.), 18);
    k.lathe(V(0., 0., 0.), &[(0.020, -0.03), (0.026, -0.01), (0.026, 0.03), (0.018, 0.045)], Paint(GLOW, 0xffc070, 1.), 12);
    k.cord(V(0.01, -0.40, 0.), V(0.4, -0.44, 0.22), 0.01, 0.005, plain(0x101010, 0.9));
}

/// A trough of basalt blocks with a cap, filled with earth up to a hand below the rim. The one
/// in the east holds water instead.
fn bed_of_stone(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let wet = (s.p - BASIN).flat().len() < 0.1;
    let rim = 0.13;
    b.solids_for_light.push(bake::Solid::new(low, V(high.0, high.1 - 0.1, high.2), Paint(CONCRETE, 0x2c2a26, 1.)));
    for out in [X, X * -1., Z, Z * -1.] {
        let f = Face::of(s, out);
        // Two courses of blocks, shifted against each other.
        let n = (f.wide / 0.82).round().max(1.);
        for (j, (from, to)) in [(0.0, 0.29), (0.295, 0.585)].into_iter().enumerate() {
            let each = f.wide / n;
            let shift = if j == 1 { 0.5 } else { 0. };
            for i in 0..=n as i32 {
                let (a, c) = (((i as f32 - shift) * each).max(0.), ((i as f32 + 1. - shift) * each).min(f.wide));
                if c - a < 0.05 {
                    continue;
                }
                let r = dice(seed(f.p) + i * 5 + j as i32 * 31);
                let paint = Paint(CONCRETE, toned(0x34363a, 0.75 + 0.5 * r), 0.85);
                let back = f.at(a + 0.003, from, -0.03 - 0.008 * r);
                leaf(b, back, f.right * (c - a - 0.006), Y * (to - from), 0.03, paint);
            }
        }
    }
    let mut k = Bench::new(b, V(s.p.0, low.1, s.p.2), 0.);
    let (w, d, tall) = (s.h.0 * 2., s.h.2 * 2., s.h.1 * 2.);
    let cap = |t: f32| Paint(CONCRETE, toned(0x3c3e42, t), 0.7);
    for (n, long, t) in [(0, w, -1.), (1, w, 1.), (2, d - rim * 2., -1.), (3, d - rim * 2., 1.)] {
        let count = (long / 1.3).round().max(1.);
        for i in 0..count as i32 {
            let u = (i as f32 + 0.5) * long / count - long * 0.5;
            let size = long / count - 0.004;
            let tone = cap(0.85 + 0.3 * k.dice(i + n * 9));
            if n < 2 {
                k.board(V(u, tall - 0.03, t * (d - rim) * 0.5), V(size, 0.06, rim + 0.02), 0.01, tone);
            } else {
                k.board(V(t * (w - rim) * 0.5, tall - 0.03, u), V(rim + 0.02, 0.06, size), 0.01, tone);
            }
        }
    }
    let area = [low.0 + rim, high.0 - rim, low.2 + rim, high.2 - rim];
    if wet {
        water(b, area, high.1);
    } else {
        soil(b, area, high.1 - 0.10);
    }
}

/// Earth is never flat: a sheet with hills and hollows, with moss where it stays wet.
pub(super) fn soil(b: &mut Builder, [w, e, n, s]: Area, y: f32) {
    let (nx, nz) = (((e - w) / 0.28) as i32, ((s - n) / 0.28) as i32);
    let at = |i: i32, j: i32| {
        let (x, z) = (w + (e - w) * i as f32 / nx as f32, n + (s - n) * j as f32 / nz as f32);
        let edge = (i.min(nx - i).min(j).min(nz - j) as f32 * 0.5).min(1.);
        V(x, y + edge * (0.10 * dice(i * 31 + j * 7 + (w * 13.) as i32) - 0.02), z)
    };
    let slope = |i: i32, j: i32| {
        let (i, j) = (i.clamp(1, nx - 1), j.clamp(1, nz - 1));
        mesh::cross(at(i, j + 1) - at(i, j - 1), at(i + 1, j) - at(i - 1, j)).unit()
    };
    let size = V(e - w, 0.2, s - n);
    for (skin, tint, lift, dry) in [(CARPET, 0x1d150e, 0., -1.), (CARPET, 0x2c3417, 0.012, 0.55)] {
        b.round(V((w + e) * 0.5, y + 0.3, (n + s) * 0.5), size, skin, |batch| {
            batch.color(tint, 1.);
            for i in 0..nx {
                for j in 0..nz {
                    if dice(i / 2 * 17 + j / 2 * 5 + (n * 7.) as i32) < dry {
                        continue;
                    }
                    for (i, j) in [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)] {
                        mesh::emit(batch, at(i, j) + Y * lift, slope(i, j));
                    }
                }
            }
        });
    }
}

/// The basin: black water a hand below the rim, a pipe that drips, leaves that nobody fishes out.
fn water(b: &mut Builder, [w, e, n, s]: Area, top: f32) {
    let y = top - 0.075;
    for (p, q) in [(V(w, y - 0.1, n - 0.02), V(e, top - 0.01, n)), (V(w, y - 0.1, s), V(e, top - 0.01, s + 0.02)), (V(w - 0.02, y - 0.1, n), V(w, top - 0.01, s)), (V(e, y - 0.1, n), V(e + 0.02, top - 0.01, s))] {
        b.slab(p, q, Paint(CONCRETE, 0x1d211d, 0.5));
    }
    // Water that nobody touches is a black mirror.
    b.face(V(w, y, n), Z * (s - n), X * (e - w), Y, &|_, _| plain(0x0b110e, 0.02));
    let mut k = Bench::new(b, V((w + e) * 0.5, y, (n + s) * 0.5), 0.);
    k.b.fine = true;
    for i in 0..15 {
        let r = 0.055 + 0.085 * k.dice(i + 40);
        let p = V((k.dice(i + 80) - 0.5) * (e - w - 0.34), 0.003 + 0.0012 * (i % 4) as f32, (k.dice(i + 120).powi(2) - 0.5) * (s - n - 0.5));
        lily_pad(&mut k, p, r, i);
    }
    // Three of them bloom, the only white in this garden: so the eye finds the water in the dark.
    for (i, (u, v, open)) in [(-0.21, -0.27, 1.), (0.16, -0.13, 0.45), (-0.12, 0.16, 0.8)].into_iter().enumerate() {
        water_lily(&mut k, V(u * (e - w), 0.006, v * (s - n)), open, i as i32);
    }
    k.b.fine = false;
    // The pipe it is filled from comes over the rim at the north end.
    let z = (n - s) * 0.5;
    let old = metal(0x6a4a2a, 0.75);
    k.rod(V(0.2, -0.55, z - 0.17), V(0.2, 0.28, z - 0.17), 0.022, old);
    k.cord(V(0.2, 0.28, z - 0.17), V(0.2, 0.22, z + 0.16), -0.05, 0.022, old);
    k.eyelet(V(0.2, 0.02, z - 0.17), (X, Z), 0.045, 0.008, metal(0x5a1a12, 0.7));
    k.wire(V(0.2, 0.213, z + 0.16), V(0.2, 0.0, z + 0.162), 0.0028, plain(0x9aa4a4, 0.1));
}

/// A leaf of a water lily: waxy, with a cut towards the middle, veins, and a brown rim that
/// curls up here and there.
fn lily_pad(k: &mut Bench, p: V, r: f32, i: i32) {
    const SIDES: i32 = 34;
    let (turn, cut) = (k.dice(i) * std::f32::consts::TAU, 0.10 + 0.16 * k.dice(i + 160));
    let (green, vein, brown) = [(0x16220e, 0x2c3b18, 0x2a170b), (0x1b270f, 0x35421c, 0x331c0d), (0x2a200e, 0x3f3318, 0x241208)][i as usize % 3];
    let waves: [f32; 3] = std::array::from_fn(|j| k.dice(i * 3 + j as i32 + 200) * 6.);
    let at = k.at(p.0, p.1, p.2);
    let Paint(kind, _, wax) = plain(0, 0.24);
    // How far out, how high there.
    let ring = |n: usize, a: f32| {
        let curl = ((a * 2. + waves[0]).sin() + (a * 3. + waves[1]).sin() * 0.7 + (a * 7. + waves[2]).sin() * 0.25).max(0.);
        [(0.0, 0.0010), (0.42, 0.0004), (0.86, 0.0014 + 0.002 * curl), (1.0, 0.0030 + 0.011 * curl)][n]
    };
    let point = |n: usize, j: i32| {
        let part = j as f32 / SIDES as f32;
        let a = turn + cut + part * (std::f32::consts::TAU - 2. * cut);
        let (out, high) = ring(n, a);
        // The two lobes beside the cut are round, not pointed.
        let lobe = 1. - 0.10 * (1. - (part.min(1. - part) * 9.).min(1.)).powi(2);
        let way = V(a.cos(), 0., a.sin());
        let slope = if n == 0 { 0. } else { (high - ring(n - 1, a).1) / (r * (out - ring(n - 1, a).0)) };
        (at + way * (r * out * lobe) + Y * high, (Y - way * slope * 0.8).unit())
    };
    k.b.round(at, V(r * 2.1, 0.03, r * 2.1), kind, |batch| {
        for j in 0..SIDES {
            for n in 0..3 {
                for (n, j) in [(n, j), (n + 1, j), (n + 1, j + 1), (n, j + 1)] {
                    let (q, up) = point(n, j);
                    batch.color(if n == 3 { brown } else if n == 0 || j % 2 == 0 { vein } else { green }, wax);
                    mesh::emit(batch, q, up);
                }
            }
        }
    });
}

/// A flower of a water lily, `open` from 0 (a bud) to 1.
fn water_lily(k: &mut Bench, p: V, open: f32, i: i32) {
    let at = k.at(p.0, p.1, p.2);
    let Paint(kind, _, dull) = soft(0);
    let start = k.dice(i + 300) * 6.;
    k.b.round(at + Y * 0.035, V(0.17, 0.08, 0.17), kind, |batch| {
        // Four rings of petals. The outer ones lie almost on the water, the inner ones stand.
        for (row, (count, long, lies)) in [(8, 0.074, 0.16f32), (8, 0.066, 0.55), (7, 0.054, 0.95), (5, 0.042, 1.22)].into_iter().enumerate() {
            for j in 0..count {
                let wild = dice(i * 101 + row as i32 * 17 + j);
                let a = start + (j as f32 + 0.5 * (row % 2) as f32 + 0.22 * (wild - 0.5)) * std::f32::consts::TAU / count as f32;
                let (way, side) = (V(a.cos(), 0., a.sin()), V(-a.sin(), 0., a.cos()));
                let steep = 1.45 + (lies + 0.14 * (wild - 0.5) - 1.45) * open;
                // Along the petal: how far, how wide, and it bends up a little on the way.
                let mut spine = [(at + way * 0.006, way, 0.); 5];
                let (mut q, steps) = (at + way * 0.006, [(0., 0.40), (0.30, 0.86), (0.60, 1.00), (0.86, 0.62), (1.0, 0.04)]);
                for n in 0..5 {
                    let bend = steep + 0.42 * steps[n].0 * open;
                    let go = way * bend.cos() + Y * bend.sin();
                    if n > 0 {
                        q = q + go * (long * (steps[n].0 - steps[n - 1].0));
                    }
                    spine[n] = (q, Y * bend.cos() - way * bend.sin(), steps[n].1 * long * 0.17);
                }
                for n in 0..4 {
                    for (left, right) in [(-1f32, 0f32), (0., 1.)] {
                        let quad = [(n, left), (n + 1, left), (n + 1, right), (n, right)].map(|(n, s)| {
                            let (q, up, wide) = spine[n];
                            // Hollow like a spoon, and rosy where it begins.
                            let tint = [0x7d5f5c, 0x9a8b84, 0xa79e96, 0xaba49c, 0xa59a8c][n];
                            (q + side * (s * wide) + up * (0.30 * wide * s * s), (up - side * (s * 0.5)).unit(), tint)
                        });
                        for (q, up, tint) in quad {
                            batch.color(tint, dull);
                            mesh::emit(batch, q, up);
                        }
                        for (q, up, tint) in quad.into_iter().rev() {
                            batch.color(toned(tint, 0.72), dull);
                            mesh::emit(batch, q - up * 0.0006, up * -1.);
                        }
                    }
                }
            }
        }
    });
    if open > 0.6 {
        for j in 0..11 {
            let (a, far) = (j as f32 * 2.4, 0.003 + 0.0022 * j as f32 / 2.);
            let foot = p + V(a.cos() * far, 0.012, a.sin() * far);
            k.wire(foot, foot + V(a.cos() * far * 0.7, 0.017 - 0.0004 * j as f32, a.sin() * far * 0.7), 0.0014, soft(0x8a5a12));
        }
    }
}

/// Pebbles and moss along the foot of a bed, where nobody walks.
fn around(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let start = seed(s.p);
    b.tiny = true;
    for (k, (p, along, long)) in [
        (low, X, high.0 - low.0),
        (V(low.0, low.1, high.2), X, high.0 - low.0),
        (low, Z, high.2 - low.2),
        (V(high.0, low.1, low.2), Z, high.2 - low.2),
    ]
    .into_iter()
    .enumerate()
    {
        let out = if along == X { Z } else { X } * if k % 2 == 0 { -1. } else { 1. };
        let mid = p + along * (long * 0.5) + out * 0.08 + Y * 0.02;
        b.round(mid, along * long + out.abs() * 0.3 + Y * 0.05, CONCRETE, |batch| {
            for i in 0..(long * 46.) as i32 {
                let r = |j: i32| dice(start + k as i32 * 977 + i * 11 + j);
                // Most lie close to the stone, a few were kicked away.
                let far = 0.012 + 0.17 * r(0) * r(0) * r(1);
                let at = p + along * (long * r(2)) + out * far;
                let size = 0.010 + 0.022 * r(3) * r(3);
                batch.color(toned([0x4a4843, 0x35363a, 0x5a5348, 0x2a2b2c][(r(4) * 3.99) as usize], 0.7 + 0.5 * r(5)), 0.7);
                pebble(batch, at, size, r(6) * 3.1);
            }
        });
    }
    b.tiny = false;
}

/// A stone the size of a nut: a hat of six sides whose light makes it round.
fn pebble(batch: &mut geometry::Batch, at: V, r: f32, turn: f32) {
    let rim = |i: i32| {
        let (s, c) = (turn + i as f32 * std::f32::consts::TAU / 6.).sin_cos();
        (at + V(c * r, 0., s * r * 0.8), V(c, 0.25, s).unit())
    };
    for i in [0, 2, 4] {
        for (p, n) in [(at + Y * (r * 0.62), Y), rim(i), rim(i + 1), rim(i + 2)] {
            mesh::emit(batch, p, n);
        }
    }
}

/// A few shoots of ivy that hang down from `top` by about `long` metres.
fn vines(b: &mut Builder, top: V, long: f32, sort: i32) {
    let r = |i: i32| dice(sort * 401 + i);
    let shoots = 2 + (r(0) * 3.) as i32;
    let mid = top - Y * (long * 0.5);
    b.fine = true;
    b.round(mid, V(0.5, long, 0.5), LEAF, |batch| {
        for k in 0..shoots {
            let r = |i: i32| r(k * 97 + i + 5);
            let reach = long * (0.55 + 0.45 * r(0));
            let foot = top + V((r(1) - 0.5) * 0.34, 0.02 * r(2), (r(3) - 0.5) * 0.10);
            let count = (reach / 0.045) as i32;
            for i in 0..count {
                let q = |j: i32| dice(sort * 401 + k * 97 + i * 13 + j + 50);
                let t = i as f32 / count as f32;
                // The shoot swings a little on its way down.
                let sway = V((t * 5. + r(4) * 6.).sin() * 0.05 * t, 0., (t * 4. + r(5) * 6.).cos() * 0.04 * t);
                let node = foot + sway - Y * (reach * t);
                let a = q(0) * std::f32::consts::TAU;
                let out = V(a.cos(), -0.25 - 0.5 * q(1), a.sin()).unit();
                let size = (0.034 + 0.040 * q(2)) * (1.1 - 0.5 * t);
                let side = mesh::cross(out, Y).unit() * (size * 0.46);
                let tip = node + out * (size * 1.5);
                let belly = node + out * (size * 0.62) + Y * (size * 0.12);
                let n = mesh::cross(side, out).unit();
                let n = if n.1 < 0. { n * -1. } else { n };
                batch.color(toned([0x2c3d1c, 0x24331a, 0x3a4720, 0x4a4520][(q(3) * q(4) * 4.) as usize % 4], 0.75 + 0.5 * q(5)), 1.);
                for (p, lean) in [(node, 0.), (belly + side, 0.5), (tip, 0.), (belly - side, -0.5)] {
                    mesh::emit(batch, p, (n + side.unit() * lean).unit());
                }
            }
        }
    });
    b.fine = false;
}

/// Benches of oak on feet of cast iron, and grey where people sit.
fn bench(b: &mut Builder, s: &Block) {
    let mut k = Bench::new(b, s.p - Y * s.h.1, 90.);
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let iron = metal(0x1d1e20, 0.9);
    for i in 0..6 {
        let v = (i as f32 - 2.5) * (deep - 0.06) / 6.;
        let worn = if (1..5).contains(&i) { 1.25 } else { 0.95 };
        k.board(V(0.004 * (k.dice(i) - 0.5), tall - 0.02, v), V(long, 0.04, (deep - 0.06) / 6. - 0.014), 0.008, Paint(WOOD, toned(0x4a3826, worn * (0.85 + 0.3 * k.dice(i + 9))), 0.8));
    }
    for u in [-long * 0.5 + 0.22, long * 0.5 - 0.22] {
        k.board(V(u, tall - 0.052, 0.), V(0.05, 0.024, deep - 0.08), 0.004, iron);
        for t in [-1., 1.] {
            let foot = V(u, 0.012, t * (deep * 0.5 - 0.07));
            k.cord(V(u, tall - 0.06, t * (deep * 0.5 - 0.22)), foot, -0.05, 0.016, iron);
            k.board(foot, V(0.07, 0.024, 0.11), 0.006, iron);
        }
        k.cord(V(u, tall * 0.42, -deep * 0.33), V(u, tall * 0.42, deep * 0.33), -0.06, 0.012, iron);
    }
    k.wire(V(-long * 0.5 + 0.22, tall * 0.36, 0.), V(long * 0.5 - 0.22, tall * 0.36, 0.), 0.012, iron);
    // Bolts, two in every slat.
    for u in [-long * 0.5 + 0.22, long * 0.5 - 0.22] {
        for i in 0..6 {
            let v = (i as f32 - 2.5) * (deep - 0.06) / 6.;
            k.lathe(V(u, tall, v), &[(0.009, 0.), (0.007, 0.003), (0.001, 0.004)], iron, 8);
        }
    }
}

/// Copper pipes on the wall beside the boardroom, three valves, and thin hoses to every bed.
fn watering(b: &mut Builder) {
    let copper = metal(0x6e4526, 0.62);
    let mut k = Bench::new(b, V(-10.4, Y4, -45.88), 0.);
    k.rod(V(-0.55, 0.52, 0.07), V(0.95, 0.52, 0.07), 0.021, copper);
    k.rod(V(0.95, 0.0, 0.07), V(0.95, 0.54, 0.07), 0.021, copper);
    for (i, u) in [-0.45, 0.0, 0.45].into_iter().enumerate() {
        k.wire(V(u, 0.52, 0.07), V(u, 0.95, 0.07), 0.015, copper);
        k.lathe(V(u, 0.70, 0.07), &[(0.019, 0.), (0.028, 0.012), (0.028, 0.05), (0.019, 0.062)], BRASS, 14);
        k.wire(V(u, 0.731, 0.07), V(u, 0.731, 0.135), 0.008, BRASS);
        k.eyelet(V(u, 0.731, 0.137), (X, Y), 0.042, 0.0065, metal([0x6a1a12, 0x1c3a52, 0x6a1a12][i], 0.7));
        k.wire(V(u - 0.042, 0.731, 0.137), V(u + 0.042, 0.731, 0.137), 0.005, metal(0x3a1410, 0.8));
        // Each hose leaves through the floor.
        k.cord(V(u, 0.95, 0.07), V(u + 0.10, 0.02, 0.20), -0.22, 0.011, plain(0x14150f, 0.7));
    }
    k.lathe(V(0.72, 0.0, 0.), &[(0.001, 0.), (0.0011, 0.001)], copper, 3);
    // The gauge reads too much, as always.
    k.wire(V(0.72, 0.53, 0.07), V(0.72, 0.62, 0.07), 0.010, copper);
    k.rod(V(0.72, 0.67, 0.05), V(0.72, 0.67, 0.095), 0.052, BRASS);
    k.rod(V(0.72, 0.67, 0.09), V(0.72, 0.67, 0.0965), 0.045, plain(0x8a867a, 0.6));
    k.wire(V(0.72, 0.67, 0.0985), V(0.745, 0.695, 0.0985), 0.002, plain(0x5a1410, 0.8));
    // Black hose along the inner rim of the beds, with a dripper every half metre.
    for (from, to) in [
        (V(-15.8, 20.60, -41.88), V(-11.2, 20.60, -41.86)), (V(-15.8, 20.60, -38.12), V(-11.2, 20.60, -38.13)),
        (V(-5.38, 20.60, -42.3), V(-5.37, 20.60, -37.7)), (V(11.2, 20.60, -41.88), V(15.8, 20.60, -41.87)),
        (V(11.2, 20.60, -38.12), V(15.8, 20.60, -38.13)),
    ] {
        let mut k = Bench::new(b, from, 0.);
        let way = to - from;
        k.cord(V(0., 0., 0.), way, -0.012, 0.0085, plain(0x101210, 0.8));
        for i in 0..9 {
            let p = way * ((i as f32 + 0.5) / 9.);
            k.wire(p + Y * 0.004, p - Y * 0.012 + V(0.02, 0., 0.02), 0.006, plain(0x201a10, 0.9));
        }
    }
    // The hose that is always in the way: from the tap at the wall to the nearest bed.
    let hose = plain(0x1c2a1a, 0.6);
    let mut k = Bench::new(b, V(-15.0, Y4 + 0.012, -45.6), 0.);
    let way = [
        V(0., 0.75, 0.), V(0.08, 0.02, 0.18), V(0.65, 0., 0.55), V(1.5, 0., 0.42), V(2.1, 0., 0.85), V(1.7, 0., 1.35), V(0.9, 0., 1.22),
        V(0.35, 0., 1.55), V(0.55, 0., 2.02), V(1.1, 0., 2.16),
    ];
    for i in 0..way.len() - 1 {
        // Two arcs a piece, so that nothing has a corner.
        let (a, c) = (way[i], way[i + 1]);
        let before = if i > 0 { way[i - 1] } else { a };
        let after = way[(i + 2).min(way.len() - 1)];
        let curve = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            (a * 2. + (c - before) * t + (before * 2. - a * 5. + c * 4. - after) * t2 + (a * 3. - before - c * 3. + after) * t3) * 0.5
        };
        for j in 0..7 {
            let lift = |p: V| V(p.0, p.1.max(0.), p.2);
            k.wire(lift(curve(j as f32 / 7.)), lift(curve((j + 1) as f32 / 7.)), 0.0115, hose);
        }
    }
    k.lathe(V(1.1, -0.008, 2.16), &[(0.012, 0.), (0.018, 0.01), (0.018, 0.03), (0.010, 0.036)], BRASS, 12);
}

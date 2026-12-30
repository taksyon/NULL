//! The fifth floor: where Voss lives: what it looks like. The roof around it is in look_roof.rs.
//!
//! A rich man's house at three in the morning. The lamps are small and warm, everything between
//! them is dark, and nothing in here was ever carried in through a shop door. What stands around
//! tells who he is: he watches people through a telescope, he keeps their memories in brass
//! frames, his table is laid for six and one of them ate.
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin::*, structure, Paint};
use geometry::Batch;
use joinery::*;
use stemware::{goblet, tumbler};
use level::plans::penthouse::*;

const Y5: f32 = 25.;
/// Below the roof.
const TOP: f32 = 29.6;
const HOUSE: Area = [-11., 11., -64., -42.];
const LIVING: Area = [-10.85, 10.85, -58., -42.15];
const STUDY: Area = [-2.9, 4.85, -63.85, -58.2];
const BEDROOM: Area = [-10.85, -3.1, -63.85, -58.2];
const PANIC: Area = [5.15, 10.85, -63.85, -58.2];
/// Tiles around the tub.
const WET: Area = [-10.85, -8.45, -61.45, -58.2];

const LACQUER: Paint = plain(0x070708, 0.05);
const IRON: Paint = metal(0x1b1c1e, 0.85);
const STEEL: Paint = metal(0x6c6c68, 0.38);
const CHINA: Paint = plain(0x8f8a7e, 0.16);

const HOME_WALL: Dress = Dress { rows: &[0.14, 1.02, 3.80, 4.58], wide: 1.16, deep: 0.018, paint: Paint(WOOD, 0x3a2d22, 0.64), foot: NERO, strip: SEAM };
/// The brass in the joints of the panels has gone dull.
const SEAM: Paint = metal(0x54411f, 0.74);
const STUDY_WALL: Dress = Dress { rows: &[0.14, 0.98, 3.42, 4.58], wide: 0.92, deep: 0.018, paint: Paint(WOOD, 0x35281d, 0.62), foot: NERO, strip: SEAM };
/// Leather with padding behind it. The rooms on the third floor have the same, for other reasons.
const BED_WALL: Dress = Dress { rows: &[0.14, 1.25, 2.36, 3.47, 4.58], wide: 1.1, deep: 0.018, paint: Paint(LEATHER, 0x25211e, 0.86), foot: NERO, strip: Paint(LEATHER, 0x25211e, 0.86) };
const PANIC_WALL: Dress = Dress { rows: &[0.14, 1.60, 3.06, 4.58], wide: 1.2, deep: 0.018, paint: metal(0x2a2d31, 0.8), foot: metal(0x15161a, 0.9), strip: metal(0x2a2d31, 0.8) };
/// Outside: slabs of black stone with rain on them.
const SKIN: Dress = Dress { rows: &[0.14, 1.62, 3.10, 4.60], wide: 1.42, deep: 0.022, paint: Paint(CONCRETE, 0x4a4c50, 0.62), foot: metal(0x24272b, 0.6), strip: Paint(CONCRETE, 0x4a4c50, 0.62) };
const ROOMS: [(Area, &Dress); 4] = [(LIVING, &HOME_WALL), (STUDY, &STUDY_WALL), (BEDROOM, &BED_WALL), (PANIC, &PANIC_WALL)];

fn within(p: V, [w, e, n, s]: Area) -> bool {
    p.0 > w && p.0 < e && p.2 > n && p.2 < s
}
/// Is this the box between these two corners?
fn is(s: &Block, (low, high): (V, V)) -> bool {
    (s.p - (low + high) * 0.5).len() < 0.02
}

/// The lamps of the house are things with shades, or hang in housings that are built below.
pub fn houses(lamp: &level::Lamp) -> bool {
    lamp.circuit == Circuit::Penthouse && within(lamp.p, HOUSE) && !within(lamp.p, PANIC)
}

pub fn draws(b: &mut Builder, _l: &Level, s: &Block) -> bool {
    let (low, high) = (s.p - s.h, s.p + s.h);
    if !(-18.2..18.2).contains(&s.p.0) || !(-70.2..-33.).contains(&s.p.2) || high.1 < Y5 - 0.05 {
        return false;
    }
    let home = within(s.p, [-11.3, 11.3, -64.3, -41.7]);
    match s.kind {
        // The slab between the garden and the roof. Its underside is the ceiling of the garden,
        // painted black so that nobody looks at it.
        Kind::Concrete if (high.1 - Y5).abs() < 0.01 && s.h.1 < 0.25 => {
            let finish = |n: V, shade: f32, at: V| {
                if n.1 < -0.5 && shade > 0.5 && at.2 > -58. {
                    plain(0x26231f, 1.)
                } else if n.1 == 0. && shade > 0.5 {
                    // The edge around the glass floor is faced with dark steel.
                    metal(0x1d1b18, 0.7)
                } else {
                    structure(s.kind, n, at, shade)
                }
            };
            bed(b, s, &finish, &|_, at| if within(at, HOUSE) { Paint(WOOD, 0x15100c, 1.) } else { Paint(CONCRETE, 0x101113, 0.9) });
        }
        // The roof of the house, black from below.
        Kind::Concrete if home && low.1 > TOP - 0.02 => {
            b.sides(low, high, &|n, _, _| if n.1 < -0.5 { plain(0x1c1916, 1.) } else if n.1 > 0.5 { Paint(CONCRETE, 0x101113, 0.9) } else { metal(0x1e2024, 0.6) });
        }
        Kind::Concrete if is(s, CHIMNEY) => chimney(b, s),
        Kind::Concrete if is(s, MANTEL) || is(s, CONSOLE) => {
            b.solids_for_light.push(bake::Solid::new(low, high, NERO));
            let mut k = Bench::new(b, s.p, 0.);
            k.board(V(0., 0., 0.), s.h * 2., 0.008, NERO);
            if is(s, CONSOLE) {
                // Two brackets of brass carry it.
                for t in [-0.8, 0.8] {
                    k.board(V(t, -0.16, -s.h.2 + 0.03), V(0.03, 0.26, 0.012), 0.003, BRASS);
                    k.wire(V(t, -0.27, -s.h.2 + 0.03), V(t, -0.035, s.h.2 - 0.05), 0.010, BRASS);
                }
            }
        }
        Kind::Panel | Kind::Wood | Kind::Steel if home && s.h.0.min(s.h.2) < 0.2 && s.h.1 > 0.09 && s.h.0.max(s.h.2) > 0.2 && !is(s, SHELVES) => wall(b, s),
        Kind::Beam if home => boxed(b, s, TOP),
        Kind::Wood if is(s, SHELVES) => library(b, s),
        Kind::Wood if is(s, LARDER) => larder(b, s),
        Kind::Desk if is(s, COUNTER) => counter(b, s),
        Kind::Desk if is(s, ISLAND) => island(b, s),
        Kind::Desk if is(s, TABLE) => table(b, s),
        Kind::Desk if is(s, PIANO) => piano(b, s),
        Kind::Desk if is(s, CHESSBOARD) => chess_table(b, s),
        Kind::Desk if home => desk(b, s),
        Kind::Fitting if is(s, TUB) => tub(b, s),
        Kind::Fitting if (s.p - SPYGLASS).flat().len() < 0.05 => telescope(b),
        Kind::Core if home => cradle(b, s),
        Kind::Planter if home => trough(b, s),
        _ => return false,
    }
    true
}

pub fn build(b: &mut Builder, _l: &Level) {
    floors(b);
    let wood = Paint(WOOD, 0x2b2019, 0.8);
    for area in [[-10.85, 10.85, -58., -46.1], [-10.85, -2.1, -46.1, -42.15], [2.1, 10.85, -46.1, -42.15], STUDY] {
        battens(b, area, TOP, (0.06, 0.12, 0.30), wood);
    }
    faces(b);
    kitchen_wall(b);
    chandelier(b);
    for (i, p) in HOODS.into_iter().enumerate() {
        pendant(b, p, TOP - 0.12, 0.17 + 0.0 * i as f32, metal(0x14130f, 0.55), 0xffb868);
    }
    bedroom(b);
    leak(b);
}

/// What burns: the logs, and a few candles. It moves, so it is drawn for every picture.
pub fn fires(g: &Game, camera: &hall::Camera, batch: &mut Batch) {
    let far = (EMBERS - camera.eye).len();
    if far > 45. || camera.eye.1 < Y5 - 6. {
        return;
    }
    for (x, tall, late) in [(-0.24, 0.30, 0.), (0.02, 0.44, 3.7), (0.25, 0.27, 7.1)] {
        let at = EMBERS + V(x, -0.02, 0.02);
        if camera.sees(at, 0.5) {
            flames::wick(batch, camera.right, at, tall, g.clock * 0.8 + late);
        }
    }
    for (i, p) in WICKS.into_iter().enumerate() {
        if camera.sees(p, 0.1) {
            flames::wick(batch, camera.right, p, 0.042, g.clock * 0.35 + i as f32 * 2.3);
        }
    }
}

// --- What the rooms are made of ---

/// Walls: inside as the room wants it, outside sheets of metal.
fn wall(b: &mut Builder, s: &Block) {
    let out = if s.h.0 < s.h.2 { X } else { Z };
    let mut parts: Vec<(Face, &Dress)> = Vec::new();
    for t in [1., -1.] {
        let f = Face::of(s, out * t);
        if !within(f.at(f.wide * 0.5, 0., 0.3), HOUSE) {
            parts.push((f, &SKIN));
            continue;
        }
        for (area, dress) in ROOMS {
            parts.extend(f.within(area).map(|f| (f, dress)));
        }
    }
    b.sides(s.p - s.h, s.p + s.h, &|n, _, at| {
        if n.1 == 0. && n.dot(out).abs() > 0.5 {
            return DARK;
        }
        // Reveals of doors and windows.
        if within(at, HOUSE) { Paint(WOOD, 0x2a2019, 0.8) } else { metal(0x1b1d20, 0.7) }
    });
    for (f, dress) in parts {
        panel(b, &f, Y5, dress);
    }
}

fn floors(b: &mut Builder) {
    let oak = Paint(WOOD, 0x33271c, 0.60);
    for area in [[-10.85, -6.07, -58., -42.15], [-6.07, 6.07, -45.93, -42.15], [6.07, 10.85, -58., -48.4]] {
        planks(b, area, Y5, (0.23, 3.0), oak);
    }
    slabs(b, [6.07, 10.85, -48.36, -42.15], Y5, (0.9, 0.9), 0.004, Paint(MARBLE, 0x1b1c1f, 0.36));
    b.slab(V(6.07, Y5 - 0.004, -48.4), V(10.85, Y5 + 0.003, -48.36), BRASS);
    // The edge of the glass: a frame of steel, screwed down.
    let rim = metal(0x2e2b26, 0.6);
    for (low, high) in [
        (V(-6.08, Y5 - 0.02, -58.), V(-5.97, Y5 + 0.010, -45.92)), (V(5.97, Y5 - 0.02, -58.), V(6.08, Y5 + 0.010, -45.92)),
        (V(-5.97, Y5 - 0.02, -46.03), V(5.97, Y5 + 0.010, -45.92)), (V(-5.97, Y5 - 0.02, -58.), V(5.97, Y5 + 0.010, -57.95)),
    ] {
        b.slab(low, high, rim);
    }
    b.fine = true;
    for i in 0..24 {
        let t = 0.25 + i as f32 * 0.5;
        for p in [V(-6.025, 0., -58. + t), V(6.025, 0., -58. + t), V(-6. + t, 0., -45.975)] {
            let p = V(p.0, Y5 + 0.010, p.2);
            thread(b, p, p + Y * 0.002, 0.010, Paint(PLATE, 0x8a7a58, 1.));
        }
    }
    b.fine = false;
    planks(b, STUDY, Y5, (0.15, 1.9), Paint(WOOD, 0x2e231a, 0.60));
    let pile = Paint(CARPET, 0x2a2521, 1.);
    spread(b, [WET[1], BEDROOM[1], BEDROOM[2], BEDROOM[3]], Y5 + 0.004, pile);
    spread(b, [BEDROOM[0], WET[1], BEDROOM[2], WET[2]], Y5 + 0.004, pile);
    slabs(b, WET, Y5, (0.6, 0.6), 0.003, Paint(MARBLE, 0x16181a, 0.20));
    b.slab(V(WET[1] - 0.012, Y5 - 0.002, WET[2]), V(WET[1] + 0.012, Y5 + 0.007, WET[3]), BRASS);
    b.slab(V(WET[0], Y5 - 0.002, WET[2] - 0.012), V(WET[1], Y5 + 0.007, WET[2] + 0.012), BRASS);
    // A raised floor, as in a room full of computers: the cables run below it.
    slabs(b, PANIC, Y5, (0.6, 0.6), 0.004, plain(0x1b1c1e, 0.62));
    // Thresholds.
    for x in [-7., 1., 8.] {
        b.slab(V(x - 0.8, Y5 - 0.01, -58.2), V(x + 0.8, Y5 + 0.006, -58.), NERO);
    }
}

// --- The fire ---

/// A breast of black stone with a hole in it. The hole is deep enough for real logs.
fn chimney(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let (mid, half, from, to, deep) = (s.p.0, 0.66, Y5 + 0.32, Y5 + 1.02, 0.50);
    let front = high.2;
    let soot = Paint(BRICK, 0x221a15, 1.);
    for (a, c) in [
        (low, V(mid - half, high.1, front)), (V(mid + half, low.1, low.2), high),
        (V(mid - half, low.1, low.2), V(mid + half, from, front)), (V(mid - half, to, low.2), V(mid + half, high.1, front)),
        (V(mid - half, from, low.2), V(mid + half, to, front - deep)),
    ] {
        b.slab(a, c, DARK);
    }
    // Firebrick inside, black from years of evenings.
    let tall = to - from;
    leaf(b, V(mid - half, from, front - deep), X * (2. * half), Y * tall, 0.012, soot);
    leaf(b, V(mid - half, from, front), Z * -deep, Y * tall, 0.012, soot);
    leaf(b, V(mid + half, from, front - deep), Z * deep, Y * tall, 0.012, soot);
    leaf(b, V(mid - half, from, front - deep), Z * deep, X * (2. * half), 0.012, Paint(CONCRETE, 0x1d1a18, 1.));
    // Stone in front: a base, two posts, a lintel, and above the ledge two tall slabs a side.
    let f = Face::of(s, Z);
    let post = f.wide * 0.5 - half - 0.022;
    let stone = |i: i32| Paint(MARBLE, toned(0x17181a, 0.85 + 0.3 * dice(i + 70)), 0.34);
    leaf(b, f.at(0.002, 0., 0.), X * (f.wide - 0.004), Y * 0.296, 0.022, stone(1));
    leaf(b, f.at(0.002, 0.30, 0.), X * post, Y * 0.74, 0.022, stone(2));
    leaf(b, f.at(f.wide - post - 0.002, 0.30, 0.), X * post, Y * 0.74, 0.022, stone(3));
    leaf(b, f.at(0.002, 1.044, 0.), X * (f.wide - 0.004), Y * 0.136, 0.022, stone(4));
    for (row, (y0, y1)) in [(1.25, 2.93), (2.934, 4.59)].into_iter().enumerate() {
        for i in 0..2 {
            leaf(b, f.at(0.002 + i as f32 * f.wide * 0.5, y0, 0.), X * (f.wide * 0.5 - 0.004), Y * (y1 - y0), 0.022, stone(5 + i + row as i32 * 2));
        }
    }
    for t in [1., -1.] {
        let f = Face::of(s, X * t);
        for (i, (y0, y1)) in [(0., 1.18), (1.184, 2.93), (2.934, 4.59)].into_iter().enumerate() {
            leaf(b, f.at(0.002, y0, 0.), f.right * (f.wide - 0.004), Y * (y1 - y0), 0.022, stone(11 + i as i32));
        }
    }
    // The stone in front of the fire keeps the sparks off the wood.
    leaf(b, V(low.0 - 0.08, Y5, front), Z * 0.52, X * (f.wide + 0.16), 0.016, stone(20));

    let mut k = Bench::new(b, V(mid, Y5, front + 0.022), 0.);
    for t in [-1., 1.] {
        k.board(V(t * (half + 0.008), 0.67, -0.012), V(0.026, 0.72, 0.034), 0.004, BRASS);
    }
    k.board(V(0., 1.028, -0.012), V(half * 2. + 0.042, 0.026, 0.034), 0.004, BRASS);
    k.board(V(0., 0.312, -0.012), V(half * 2. + 0.042, 0.022, 0.034), 0.004, BRASS);

    // The grate, the logs, and what is left of the last ones.
    let mut k = Bench::new(b, V(mid, from + 0.012, front - 0.26), 0.);
    for i in 0..9 {
        let u = (i as f32 - 4.) * 0.105;
        k.wire(V(u, 0.07, -0.15), V(u, 0.07, 0.15), 0.008, IRON);
        k.wire(V(u, 0.07, 0.15), V(u, 0.14, 0.165), 0.008, IRON);
    }
    for (v, h) in [(-0.13, 0.055), (0.13, 0.055)] {
        k.wire(V(-0.46, h, v), V(0.46, h, v), 0.010, IRON);
    }
    for t in [-1., 1.] {
        for v in [-0.13, 0.13] {
            k.wire(V(t * 0.42, 0., v), V(t * 0.42, 0.06, v), 0.010, IRON);
        }
        // Firedogs, polished by somebody whose name he does not know.
        k.lathe(V(t * 0.50, 0., 0.19), &[(0.045, 0.), (0.045, 0.012), (0.014, 0.03), (0.012, 0.16), (0.026, 0.19), (0.030, 0.215), (0.022, 0.245), (0.001, 0.262)], BRASS, 16);
    }
    let bark = |i: i32| plain(toned(0x1c130d, 0.7 + 0.6 * dice(i + 31)), 1.);
    for (i, (a, c, r)) in [
        (V(-0.36, 0.135, -0.06), V(0.33, 0.125, -0.04), 0.062), (V(-0.31, 0.130, 0.075), V(0.38, 0.140, 0.055), 0.054),
        (V(-0.28, 0.225, 0.045), V(0.24, 0.215, -0.055), 0.048), (V(0.05, 0.25, 0.10), V(0.40, 0.17, -0.08), 0.034),
    ]
    .into_iter()
    .enumerate()
    {
        k.stud(a, c, (r, r * 0.92), bark(i as i32), 11);
    }
    for i in 0..46 {
        let r = |j: i32| dice(i * 7 + j + 400);
        let (u, v) = ((r(0) - 0.5) * 0.86, (r(1) - 0.5) * 0.28);
        let size = 0.018 + 0.034 * r(2);
        let hot = r(3);
        let paint = if hot > 0.45 { Paint(FLARE, if hot > 0.8 { 0xc8480c } else { 0x7a1f06 }, 0.6) } else { plain(0x171210, 1.) };
        let h = if r(4) > 0.5 { 0.085 } else { 0.012 + 0.02 * r(5) };
        let mut p = k.part(V(u, h, v), 360. * r(6), 30. * r(5));
        p.board(V(0., 0., 0.), V(size, size * 0.7, size * 0.8), size * 0.2, paint);
    }
    k.lathe(V(0.02, 0., 0.0), &[(0.40, 0.002), (0.26, 0.028), (0.001, 0.040)], plain(0x3a3632, 1.), 18);

    // Wood for a week in the gap beside it.
    let mut k = Bench::new(b, V((LIVING[0] + low.0) * 0.5, Y5, front - 0.05), 0.);
    let mut n = 0;
    for row in 0..9 {
        for i in 0..3 {
            n += 1;
            let r = 0.048 + 0.016 * k.dice(n);
            let u = (i as f32 - 1.) * 0.122 + if row % 2 == 0 { 0.02 } else { -0.02 } + 0.01 * k.dice(n + 50);
            let h = 0.07 + row as f32 * 0.112;
            let out = -0.03 - 0.07 * k.dice(n + 90);
            k.stud(V(u, h, out - 0.45), V(u, h, out), (r, r), plain(toned(0x2c2119, 0.7 + 0.6 * k.dice(n + 20)), 1.), 10);
            k.stud(V(u, h, out), V(u, h, out + 0.002), (r * 0.88, r * 0.88), Paint(WOOD, toned(0x7a5c3a, 0.7 + 0.4 * k.dice(n + 70)), 1.), 10);
        }
    }
    // Poker, shovel and brush on a stand.
    let mut k = Bench::new(b, V(low.0 + 0.10, Y5 + 0.016, front + 0.30), 20.);
    k.lathe(V(0., 0., 0.), &[(0.10, 0.), (0.10, 0.015), (0.02, 0.03), (0.009, 0.05), (0.009, 0.62), (0.018, 0.64), (0.001, 0.67)], IRON, 18);
    k.eyelet(V(0., 0.58, 0.), (X, Z), 0.055, 0.005, IRON);
    for (i, a) in [0.4f32, 2.5, 4.6].into_iter().enumerate() {
        let (u, v) = (a.cos() * 0.055, a.sin() * 0.055);
        k.wire(V(u, 0.08, v), V(u, 0.66, v), 0.005, IRON);
        k.lathe(V(u, 0.60, v), &[(0.006, 0.), (0.012, 0.03), (0.012, 0.09), (0.004, 0.105)], BRASS, 10);
        match i {
            0 => k.wire(V(u, 0.08, v), V(u + 0.03, 0.06, v), 0.005, IRON),
            1 => k.slip(V(u, 0.10, v), V(0.09, 0.13, 0.006), IRON),
            _ => k.lathe(V(u, 0.05, v), &[(0.028, 0.), (0.024, 0.08), (0.008, 0.10)], plain(0x1a1410, 1.), 10),
        }
    }
}

// --- The faces ---

/// What he keeps of the people he took it from: single moments, each behind glass with a small
/// light behind it and a number below. Some have gone dark.
fn faces(b: &mut Builder) {
    const WIDE: i32 = 9;
    const ROWS: i32 = 5;
    let f = Face { p: V(-4.62, Y5 + 1.02, -57.978), right: X, out: Z, wide: 3.24, tall: 2.1 };
    // They hang on a field of black felt with an edge of brass.
    let (w, h) = (3.62, 2.44);
    let mut k = Bench::new(b, V(-3.0, Y5 + 2.07, -57.98), 0.);
    for i in 0..3 {
        k.board(V((i as f32 - 1.) * w / 3., 0., 0.004), V(w / 3. - 0.003, h, 0.014), 0.004, plain(0x0b0a09, 0.95));
    }
    for t in [-1., 1.] {
        k.board(V(t * (w * 0.5 + 0.008), 0., 0.008), V(0.016, h + 0.032, 0.026), 0.003, BRASS);
        k.board(V(0., t * (h * 0.5 + 0.008), 0.008), V(w, 0.016, 0.026), 0.003, BRASS);
    }
    let mut k = Bench::new(b, f.p + Z * 0.010, 0.);
    for i in 0..WIDE {
        for j in 0..ROWS {
            let n = i * 17 + j * 5;
            let r = |q: i32| dice(n * 13 + q + 2100);
            let mid = V(0.18 + i as f32 * 0.36, 0.23 + j as f32 * 0.42, 0.);
            // One was taken down. The felt behind it is paler, and the hook is still there.
            if (i, j) == (6, 2) {
                k.slip(mid + V(0., 0.02, 0.0), V(0.27, 0.33, 0.0012), plain(0x191713, 1.));
                k.wire(mid + V(0., 0.16, 0.), mid + V(0., 0.165, 0.02), 0.003, BRASS);
                k.slip(mid + V(0., -0.185, 0.003), V(0.09, 0.018, 0.004), BRASS);
                continue;
            }
            let askew = if (i, j) == (2, 1) { 4. } else { (r(0) - 0.5) * 0.7 };
            let (s, c) = f32::to_radians(askew).sin_cos();
            let turn = |u: f32, h: f32, v: f32| mid + V(u * c - h * s, u * s + h * c + 0.02, v);
            for (u, h, w, t) in [(-0.128, 0., 0.018, 0.336), (0.128, 0., 0.018, 0.336), (0., 0.159, 0.238, 0.018), (0., -0.159, 0.238, 0.018)] {
                // Boards cannot lean sideways, so each is drawn from two points.
                let (from, to) = if t > w { (V(u, h - t * 0.5, 0.), V(u, h + t * 0.5, 0.)) } else { (V(u - w * 0.5, h, 0.), V(u + w * 0.5, h, 0.)) };
                let (p, q) = (turn(from.0, from.1, 0.014), turn(to.0, to.1, 0.014));
                k.wire(p, q, 0.010, metal(0x6e5429, 0.55));
            }
            k.slip(mid + V(0., -0.185, 0.003), V(0.09, 0.018, 0.004), BRASS);
            let dark = r(1) > 0.84;
            let (p, right, up) = (k.at(turn(-0.119, -0.15, 0.010).0, turn(-0.119, -0.15, 0.010).1, 0.010), X * c + Y * s, Y * c - X * s);
            let size = V(0.26, 0.33, 0.02);
            if dark {
                k.b.round(p + right * 0.12 + up * 0.15, size, PLASTER, |batch| {
                    batch.color(0x0c0c0e, 3.08);
                    batch.normal(0., 0., 1.);
                    batch.quad(p, right * 0.238, up * 0.30);
                });
            } else {
                k.b.round(p + right * 0.12 + up * 0.15, size, GLOW, |batch| {
                    batch.normal(0., 0., 1.);
                    moment(batch, p, right * 0.238, up * 0.30, n);
                });
            }
        }
    }
    // The cable that feeds them runs down to the floor.
    k.wire(V(3.2, -1.0, 0.0), V(3.2, -0.16, 0.0), 0.006, plain(0x0c0c0c, 0.8));
}

/// One remembered moment, as blurred as remembered moments are. No two are alike: ten kinds,
/// each seen from its own distance, and faded in its own way.
fn moment(batch: &mut Batch, p: V, right: V, up: V, n: i32) {
    let r = |q: i32| dice(n * 29 + q + 5000);
    let blob = |x: f32, y: f32, cx: f32, cy: f32, w: f32, h: f32| (-((x - cx) / w).powi(2) - ((y - cy) / h).powi(2)).exp();
    let soft = |d: f32| (0.5 - d * 12.).clamp(0., 1.);
    let kind = (r(0) * 9.99) as i32;
    let (sx, sy) = (0.30 + 0.4 * r(1), 0.36 + 0.26 * r(2));
    // Somebody standing: legs, body, head.
    let person = |x: f32, y: f32, cx: f32, tall: f32| {
        let (x, y) = ((x - cx) / tall, y / tall);
        (blob(x, y, 0., 0.30, 0.13, 0.42) + blob(x, y, 0., 0.62, 0.17, 0.16) + blob(x, y, 0., 0.90, 0.075, 0.085) * 1.4).min(1.)
    };
    let color = |x: f32, y: f32| -> V {
        match kind {
            // The sea, with the sun going down.
            0 => {
                let sky = V(0.42, 0.24, 0.13) * (1. - ((y - sy) * 1.6).abs()).max(0.) + V(0.10, 0.10, 0.14) * y;
                let sea = V(0.05, 0.07, 0.09) + V(0.30, 0.17, 0.08) * blob(x, 0., sx, 0., 0.10, 9.) * (y / sy);
                sea.mix(sky, soft(sy - y)) + V(0.8, 0.5, 0.24) * blob(x, y, sx, sy + 0.12, 0.08, 0.06)
            }
            // Somebody in a doorway, with the light behind them.
            1 => {
                let door = soft((x - sx).abs() - 0.19) * soft(y - 0.88);
                let light = V(0.62, 0.48, 0.30) * door + V(0.16, 0.11, 0.07) * blob(x, y, sx, 0.1, 0.4, 0.3);
                light.mix(V(0.02, 0.015, 0.012), person(x, y, sx + 0.05, 0.62))
            }
            // A street at night through wet glass.
            2 => {
                let mut c = V(0.02, 0.03, 0.045);
                for i in 0..8 {
                    let q = |j: i32| r(20 + i * 5 + j);
                    let tint = [V(0.60, 0.30, 0.08), V(0.50, 0.10, 0.10), V(0.10, 0.28, 0.36), V(0.50, 0.42, 0.27)][(q(0) * 3.99) as usize];
                    let size = 0.05 + 0.06 * q(3);
                    c = c + tint * (0.8 * blob(x, y, q(1), 0.15 + 0.7 * q(2), size, size * 0.8));
                }
                c
            }
            // A face, too close.
            3 => {
                let skin = [V(0.44, 0.26, 0.17), V(0.26, 0.14, 0.09), V(0.50, 0.34, 0.25)][(r(4) * 2.99) as usize];
                let size = 0.8 + 0.5 * r(5);
                let (x, y) = ((x - sx) / size, (y - 0.5) / size);
                let face = soft(blob(x, y, 0., 0., 0.30, 0.40) * -0.5 + 0.2);
                let c = V(0.05, 0.05, 0.055).mix(skin * (0.55 + 0.9 * (x + 0.3)).max(0.1), face);
                let hair = blob(x, y, -0.02, 0.44, 0.38, 0.19) + blob(x, y, -0.30, 0.1, 0.10, 0.4);
                let eyes = blob(x, y, -0.115, 0.06, 0.055, 0.026) + blob(x, y, 0.115, 0.06, 0.055, 0.026) + 0.6 * blob(x, y, 0.01, -0.20, 0.09, 0.024) + 0.3 * blob(x, y, 0.03, -0.07, 0.03, 0.05);
                c.mix(V(0.03, 0.02, 0.015), (hair + eyes * 0.85).min(1.))
            }
            // A garden, a long time ago, and a child in red.
            4 => {
                let mut c = V(0.07, 0.10, 0.045).mix(V(0.20, 0.22, 0.13), y);
                for i in 0..6 {
                    c = c + V(0.22, 0.22, 0.12) * blob(x, y, r(40 + i), 0.45 + 0.5 * r(50 + i), 0.07, 0.06);
                }
                c.mix(V(0.40, 0.09, 0.07), person(x, y, sx, 0.36) * 0.95)
            }
            // A window in the morning, seen from a bed.
            5 => {
                let pane = |x0: f32| soft((x - x0).abs() - 0.09);
                let tall = soft((y - 0.62).abs() - 0.22) * (1. - 0.8 * soft((y - 0.62).abs() - 0.005));
                V(0.05, 0.05, 0.06) + V(0.55, 0.56, 0.54) * ((pane(sx) + pane(sx + 0.22)) * tall) + V(0.14, 0.13, 0.11) * blob(x, y, sx - 0.1, 0.10, 0.28, 0.12)
            }
            // A cake, and everybody who came.
            6 => {
                let mut c = V(0.05, 0.03, 0.025) + V(0.20, 0.10, 0.05) * blob(x, y, 0.5, 0.35, 0.5, 0.35);
                for i in 0..4 {
                    let q = 0.14 + 0.24 * i as f32;
                    c = c.mix(V(0.40, 0.22, 0.13), 0.75 * blob(x, y, q, 0.66 + 0.08 * r(30 + i), 0.075, 0.09));
                }
                c = c.mix(V(0.48, 0.40, 0.33), soft((y - 0.24).abs() - 0.07) * soft((x - 0.5).abs() - 0.26));
                for i in 0..7 {
                    c = c + V(0.9, 0.55, 0.2) * blob(x, y, 0.29 + 0.07 * i as f32, 0.37, 0.018, 0.035);
                }
                c
            }
            // A road at night, and somebody coming the other way.
            7 => {
                let far = (0.56 - y).max(0.);
                let road = soft((x - sx).abs() - 0.03 - far * 0.9) * soft(y - 0.56);
                let line = soft((x - sx).abs() * 6. - far * 0.35) * soft(y - 0.52) * (0.5 + 0.5 * (y * y * 90.).sin());
                V(0.015, 0.02, 0.03) + V(0.10, 0.10, 0.11) * road + V(0.30, 0.28, 0.20) * line
                    + V(0.95, 0.90, 0.75) * (blob(x, y, sx - 0.10, 0.57, 0.045, 0.036) + blob(x, y, sx - 0.02, 0.57, 0.045, 0.036))
            }
            // Two people on a hill.
            8 => {
                let hill = soft(y - 0.26 - 0.10 * (x * 3. + sx * 5.).sin());
                let c = V(0.42, 0.30, 0.24).mix(V(0.16, 0.18, 0.26), y);
                let two = person(x, y - 0.24, sx, 0.34).max(person(x, y - 0.24, sx + 0.15, 0.30));
                c.mix(V(0.035, 0.03, 0.028), hill.max(two))
            }
            // Snow, a tree, nobody.
            _ => {
                let c = V(0.34, 0.36, 0.40).mix(V(0.20, 0.23, 0.29), y);
                let trunk = soft((x - sx - 0.03 * (y * 9.).sin()).abs() * 3. - 0.06) * soft(0.18 - y);
                let crown = blob(x, y, sx, 0.78, 0.26, 0.17) * 0.8;
                c.mix(V(0.05, 0.05, 0.055), trunk.max(crown))
            }
        }
    };
    // How it has faded: brown, blue, pink, or hardly at all.
    let faded = [V(1.15, 0.86, 0.58), V(0.72, 0.92, 1.10), V(1.12, 0.82, 0.78), V(1., 0.95, 0.85)][(r(6) * 3.99) as usize];
    let much = 0.25 + 0.65 * r(7);
    let (flip, shine) = (r(8) > 0.5, 0.52 + 0.55 * r(3));
    // Vertices carry the colours, and what lies between them blurs by itself.
    const NX: i32 = 12;
    const NY: i32 = 15;
    let grade = |i: i32, j: i32| {
        let (x, y) = (i as f32 / NX as f32, j as f32 / NY as f32);
        let c = color(if flip { 1. - x } else { x }, y);
        let grey = c.0 * 0.3 + c.1 * 0.59 + c.2 * 0.11;
        let c = c.mix(faded * grey, much) * (shine * (1.08 - 0.9 * ((x - 0.5).powi(2) + (y - 0.5).powi(2))));
        let part = |v: f32| (v.clamp(0., 1.) * 255.) as u32;
        (part(c.0) << 16) | (part(c.1) << 8) | part(c.2)
    };
    let shades: Vec<u32> = (0..=NX).flat_map(|i| (0..=NY).map(move |j| (i, j))).map(|(i, j)| grade(i, j)).collect();
    for i in 0..NX {
        for j in 0..NY {
            for (i, j) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                batch.color(shades[(i * (NY + 1) + j) as usize], 1.);
                batch.vertex(p + right * (i as f32 / NX as f32) + up * (j as f32 / NY as f32));
            }
        }
    }
}

// --- The table ---

/// Black stone on two feet of iron, laid for six.
fn table(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 90.);
    k.board(V(0., tall - 0.02, 0.), V(long, 0.04, deep), 0.008, Paint(MARBLE + WIPED, 0x151618, 0.20));
    k.board(V(0., tall - 0.055, 0.), V(long - 0.16, 0.03, deep - 0.16), 0.004, IRON);
    for u in [-long * 0.30, long * 0.30] {
        for t in [-1., 1.] {
            k.board(V(u, tall * 0.5 - 0.03, t * 0.20), V(0.10, tall - 0.10, 0.05), 0.006, IRON);
        }
        k.board(V(u, 0.015, 0.), V(0.14, 0.03, 0.80), 0.006, IRON);
        k.board(V(u, tall - 0.08, 0.), V(0.12, 0.03, 0.72), 0.006, IRON);
    }
    k.board(V(0., 0.16, 0.), V(long * 0.60, 0.05, 0.06), 0.006, BRASS);
    // A runner of heavy linen that hangs over both ends, three candles, a bowl of fruit that
    // nobody eats.
    let hem = soft(0x4a3a22);
    k.slip(V(0., tall + 0.0015, 0.), V(long + 0.010, 0.003, 0.34), soft(0x2b251d));
    for t in [-1., 1.] {
        k.slip(V(0., tall + 0.0022, t * 0.146), V(long + 0.010, 0.003, 0.010), hem);
        k.slip(V(0., tall + 0.0022, t * 0.132), V(long + 0.010, 0.003, 0.003), hem);
        let end = t * (long * 0.5 + 0.004);
        k.board(V(end, tall - 0.085, 0.), V(0.004, 0.175, 0.34), 0.001, soft(0x2b251d));
        k.board(V(end + t * 0.001, tall - 0.150, 0.), V(0.004, 0.010, 0.34), 0.001, hem);
        // Knotted threads, some of them longer than others.
        for i in 0..28 {
            let z = (i as f32 + 0.5) / 28. * 0.34 - 0.17;
            let down = 0.026 + 0.012 * k.dice(i * 5 + 3);
            k.wire(V(end, tall - 0.171, z), V(end + t * 0.002, tall - 0.171 - down, z + 0.004 * (k.dice(i * 3) - 0.5)), 0.0013, hem);
        }
    }
    for (u, h) in [(0.45, 0.285), (0., 0.355), (-0.45, 0.285)] {
        k.lathe(V(u, tall, 0.), &[(0.048, 0.), (0.050, 0.006), (0.030, 0.014), (0.008, 0.028), (0.007, h - 0.17), (0.016, h - 0.155), (0.013, h - 0.140)], BRASS, 16);
        k.lathe(V(u, tall, 0.), &[(0.0105, h - 0.142), (0.0105, h - 0.012), (0.007, h - 0.006), (0.001, h - 0.008)], plain(0x9c917a, 0.7), 12);
        k.wire(V(u, tall + h - 0.01, 0.), V(u, tall + h + 0.002, 0.), 0.0012, plain(0x15100c, 1.));
        // Wax that ran down.
        k.lathe(V(u + 0.009, tall, 0.004), &[(0.002, h - 0.10), (0.0035, h - 0.09), (0.002, h - 0.02)], plain(0x9c917a, 0.7), 6);
    }
    k.lathe(V(0.92, tall + 0.003, 0.), &[(0.05, 0.), (0.06, 0.008), (0.13, 0.055), (0.135, 0.062), (0.11, 0.045), (0.001, 0.018)], metal(0x3c3830, 0.45), 22);
    for (i, (u, v, r)) in [(0.88, -0.03, 0.036), (0.95, -0.045, 0.034), (0.97, 0.03, 0.037), (0.90, 0.045, 0.035), (0.925, 0.0, 0.036)].into_iter().enumerate() {
        let h = if i == 4 { 0.10 } else { 0.055 };
        let skin = [0x5a1510, 0x6a2a14, 0x4c100e, 0x5e4418, 0x521410][i];
        k.lathe(V(u, tall + h - r, v), &[(0.001, 0.), (r * 0.7, r * 0.3), (r, r), (r * 0.72, r * 1.72), (r * 0.18, r * 1.86), (0.001, r * 1.78)], plain(skin, 0.26), 18);
    }
    // One of the six places has been used.
    for (i, u) in [1.05, 0., -1.05].into_iter().enumerate() {
        for t in [-1., 1.] {
            let used = i == 1 && t > 0.;
            // No two folds of cloth are alike.
            let place = i as i32 * 2 + (t > 0.) as i32;
            let dice: Vec<f32> = (0..40).map(|j| k.dice(place * 40 + j)).collect();
            let mut p = k.part(V(u, tall, t * 0.395), if t > 0. { 0. } else { 180. }, 0.);
            // A plate of brass below one of china with a line of gold.
            p.lathe(V(0., 0., 0.), &[(0.10, 0.), (0.157, 0.009), (0.160, 0.0112), (0.157, 0.0122), (0.128, 0.0080), (0.122, 0.0062), (0.001, 0.006)], metal(0x5c4524, 0.26), 40);
            let off = if used { 0.014 } else { 0. };
            let mid = V(off, 0.0066, -off);
            p.lathe(mid, &[(0.055, 0.), (0.090, 0.005), (0.1235, 0.0155), (0.1245, 0.0172), (0.1232, 0.0184), (0.092, 0.0086), (0.085, 0.0062), (0., 0.0058)], CHINA, 40);
            p.lathe(mid + Y * 0.0004, &[(0.1204, 0.0175), (0.1178, 0.0167)], metal(0x8c6b35, 0.26), 40);
            // Fork on the left, knife and spoon on the right.
            let silver = metal(0x9a978e, 0.22);
            fork(&mut p, V(-0.198, 0., 0.004), silver);
            let mut right = p.part(V(0.186, 0., 0.004), if used { 17. } else { 0. }, 0.);
            knife(&mut right, V(0., 0., 0.), silver);
            spoon(&mut p, V(0.222, 0., 0.012), silver);
            goblet(&mut p, V(0.15, 0., -0.17), if used { 0.7 } else { 0. });
            if used {
                // Two ribs, the sauce that somebody wiped up with bread, and what the wine left.
                let bone = plain(0x8a7450, 0.62);
                for (u, v, turn, long) in [(-0.020, -0.012, 24., 0.062f32), (0.012, 0.022, -38., 0.052)] {
                    let mut rib = p.part(mid + V(u, 0.0082, v), turn, 0.);
                    let step = |s: f32, w: f32| (V(0.016 * (1. - s * s), 0.0035 - 0.0012 * s * s, long * s), w, w * 0.62, 0.);
                    forged(&mut rib, &[step(-1., 0.0012), step(-0.94, 0.0058), step(-0.72, 0.0046), step(-0.2, 0.0036), step(0.4, 0.0040), step(0.8, 0.0052), step(0.95, 0.0066), step(1., 0.0014)], bone);
                }
                for (i, (u, v, r)) in [(-0.034, 0.030, 0.020), (-0.012, 0.043, 0.016), (0.012, 0.048, 0.011), (0.034, 0.046, 0.006), (0.040, -0.030, 0.007)].into_iter().enumerate() {
                    p.lathe(mid + V(u, 0.0062 + 0.0003 * i as f32, v), &[(r, 0.), (r * 0.8, 0.0007), (0., 0.0008)], plain(0x260c06, 0.16), 14);
                }
                // Thrown down beside the plate.
                crumpled(&mut p, V(-0.30, 0., 0.06), V(0.19, 0.040, 0.23), 1, soft(0x5a5346));
                p.lathe(V(0.15, 0.0, -0.09), &[(0.018, 0.0012), (0., 0.0016)], plain(0x26060a, 0.25), 18);
            } else {
                // A napkin, pulled through a ring so that it opens into pleats at both ends.
                for end in [-1f32, 1.] {
                    for j in 0..6i32 {
                        let (side, high) = (j as f32 - 2.5, if j % 2 == 0 { 0.004 } else { 0. });
                        let far = 0.088 + 0.007 * dice[(j + 11 + 8 * (end > 0.) as i32) as usize];
                        let step = |s: f32, h: f32, w: f32, t: f32| (V(side * (0.0040 + 0.0105 * s), h + high * (0.4 + s), end * far * s), w, t, 0.);
                        forged(&mut p, &[step(0., 0.029, 0.0045, 0.0080), step(0.2, 0.030, 0.0060, 0.0090), step(0.6, 0.024, 0.0098, 0.0062), step(0.95, 0.0205, 0.0125, 0.0032), step(1., 0.0200, 0.0110, 0.0006)], soft(0x481a17));
                    }
                }
                p.eyelet(V(0., 0.029, 0.), (X, Y), 0.0165, 0.0028, metal(0x8c6b35, 0.26));
            }
        }
    }
}

/// The chain it hangs from, and the light in its candles.
fn chandelier(b: &mut Builder) {
    let mut k = Bench::new(b, CROWN, 0.);
    let up = TOP - CROWN.1;
    k.lathe(V(0., 0., 0.), &[(0.07, up - 0.05), (0.075, up - 0.04), (0.05, up)], BRASS, 18);
    let mut h = 1.0;
    let mut i = 0;
    while h < up - 0.05 {
        let side = if i % 2 == 0 { X } else { Z };
        k.eyelet(V(0., h + 0.022, 0.), (side, Y), 0.021, 0.0035, metal(0x5a4524, 0.6));
        h += 0.036;
        i += 1;
    }
    k.cord(V(0.012, 0.95, 0.), V(0.02, up - 0.04, 0.01), 0.0, 0.004, plain(0x100e0b, 0.9));
}

// --- The kitchen ---

/// Three tall cupboards: a fridge, two ovens, a larder.
fn larder(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    // `u` runs south, the fronts look west.
    let mut k = Bench::new(b, V(s.p.0 + s.h.0, s.p.1 - s.h.1, s.p.2), -90.);
    let front = deep;
    k.board(V(0., tall * 0.5, deep * 0.5 - 0.02), V(long, tall, deep - 0.04), 0.004, Paint(WOOD, 0x1c1511, 0.8));
    k.slip(V(0., 0.05, deep * 0.5 - 0.05), V(long, 0.10, deep - 0.06), plain(0x0a0a0a, 0.8));
    let each = long / 3.;
    let wood = |i: i32| Paint(WOOD, toned(0x33271d, 0.88 + 0.24 * dice(i + 610)), 0.58);
    let pull = |k: &mut Bench, u: f32, from: f32, to: f32| {
        k.wire(V(u, from, front + 0.036), V(u, to, front + 0.036), 0.008, BRASS);
        for h in [from + 0.04, to - 0.04] {
            k.wire(V(u, h, front - 0.01), V(u, h, front + 0.036), 0.006, BRASS);
        }
    };
    for i in 0..3 {
        let u = (i as f32 - 1.) * each;
        if i == 1 {
            // Two ovens in black glass, one above the other, between a drawer and a flap.
            for (h, t) in [(0.21, 0.21), (2.17, 0.62)] {
                k.board(V(u, h, front - 0.011), V(each - 0.006, t - 0.006, 0.022), 0.003, wood(i * 5 + h as i32));
            }
            for h in [0.625, 1.235] {
                k.board(V(u, h, front - 0.008), V(each - 0.008, 0.60, 0.028), 0.004, plain(0x0a0a0b, 0.06));
                k.slip(V(u, h + 0.255, front + 0.0065), V(each - 0.02, 0.075, 0.002), metal(0x1a1a1b, 0.5));
                k.wire(V(u - 0.23, h + 0.185, front + 0.045), V(u + 0.23, h + 0.185, front + 0.045), 0.009, STEEL);
                for t in [-0.2, 0.2] {
                    k.wire(V(u + t, h + 0.185, front), V(u + t, h + 0.185, front + 0.045), 0.006, STEEL);
                }
                for t in [-0.21, 0.21] {
                    k.wire(V(u + t, h + 0.255, front + 0.007), V(u + t, h + 0.255, front + 0.028), 0.017, STEEL);
                }
            }
            // The clock of the upper one blinks on for ever. Nobody ever set it.
            for (j, on) in [1.5f32, 0.5, -0.5, -1.5].into_iter().enumerate() {
                k.slip(V(u + on * 0.016 + if j < 2 { 0.004 } else { -0.004 }, 1.490, front + 0.0085), V(0.0095, 0.017, 0.0008), Paint(GLOW, 0x7a3a10, 1.));
            }
        } else {
            for (j, (h0, h1)) in [(0.105, 0.92), (0.926, 2.49)].into_iter().enumerate() {
                k.board(V(u, (h0 + h1) * 0.5, front - 0.011), V(each - 0.006, h1 - h0 - 0.006, 0.022), 0.003, wood(i * 7 + j as i32));
            }
            let side = if i == 0 { each * 0.5 - 0.06 } else { -each * 0.5 + 0.06 };
            pull(&mut k, u + side, 0.99, 1.75);
            pull(&mut k, u + side, 0.45, 0.86);
        }
    }
    // A note on the fridge, held by a magnet. The cook is paid by the word.
    let mut p = k.part(V(-each - 0.05, 1.52, front + 0.001), 3., 0.);
    p.slip(V(0., 0., 0.), V(0.105, 0.148, 0.0012), soft(0x8c8570));
    for i in 0..6 {
        p.slip(V(-0.008 * (i % 2) as f32, 0.045 - 0.017 * i as f32, 0.0010), V(0.075 - 0.012 * (i % 3) as f32, 0.0028, 0.0004), plain(0x26201c, 1.));
    }
    p.wire(V(0., 0.066, 0.), V(0., 0.066, 0.006), 0.009, plain(0x5a1410, 0.4));
}

/// The counter along the wall, with the hob in it.
fn counter(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, V(s.p.0 + s.h.0, s.p.1 - s.h.1, s.p.2), -90.);
    let front = deep - 0.03;
    k.board(V(0., (tall - 0.04) * 0.5 + 0.05, front * 0.5 - 0.02), V(long, tall - 0.14, front - 0.04), 0.004, Paint(WOOD, 0x1a1410, 0.8));
    k.slip(V(0., 0.05, front * 0.5 - 0.05), V(long, 0.10, front - 0.08), plain(0x0a0a0a, 0.8));
    let n = 6;
    let each = long / n as f32;
    for i in 0..n {
        let u = (i as f32 + 0.5) * each - long * 0.5;
        let wood = |j: i32| Paint(WOOD, toned(0x33271d, 0.88 + 0.24 * dice(i * 9 + j + 640)), 0.58);
        // Drawers below the hob, doors elsewhere.
        let rows: &[(f32, f32)] = if i == 2 || i == 3 { &[(0.105, 0.39), (0.395, 0.68), (0.685, 0.865)] } else { &[(0.105, 0.70), (0.705, 0.865)] };
        for (j, (h0, h1)) in rows.iter().enumerate() {
            // One drawer never shuts.
            let out = if i == 3 && j == 1 { 0.045 } else { 0. };
            k.board(V(u, (h0 + h1) * 0.5, front - 0.011 + out), V(each - 0.005, h1 - h0 - 0.004, 0.022), 0.003, wood(j as i32));
            k.wire(V(u - 0.11, h1 - 0.045, front + 0.028 + out), V(u + 0.11, h1 - 0.045, front + 0.028 + out), 0.006, BRASS);
            for t in [-0.09, 0.09] {
                k.wire(V(u + t, h1 - 0.045, front + out - 0.002), V(u + t, h1 - 0.045, front + 0.028 + out), 0.0045, BRASS);
            }
        }
    }
    k.board(V(0., tall - 0.02, deep * 0.5), V(long + 0.004, 0.04, deep), 0.006, Paint(MARBLE + WIPED, NERO.1, NERO.2));
    // The hob: black glass, four rings, one of them still hot.
    k.slip(V(0., tall + 0.003, 0.34), V(0.80, 0.006, 0.50), plain(0x0a0a0b, 0.05));
    for (i, (u, v, r)) in [(-0.22, 0.23, 0.105), (0.22, 0.23, 0.085), (-0.22, 0.45, 0.085), (0.22, 0.45, 0.105)].into_iter().enumerate() {
        let hot = i == 3;
        for q in 0..if hot { 4 } else { 1 } {
            let r = r - q as f32 * 0.022;
            k.lathe(V(u, tall + 0.0062, v), &[(r, 0.), (r - 0.003, 0.0004), (r - 0.006, 0.)], if hot { Paint(GLOW, 0x8a1c06, 1.) } else { plain(0x3a3a3c, 0.4) }, 28);
        }
    }
}

/// What hangs on the wall above the counter: stone, a shelf with a strip of light below it, a
/// rail with pans, and the hood.
fn kitchen_wall(b: &mut Builder) {
    let (low, high) = COUNTER;
    let long = high.2 - low.2;
    let base = high.1 - Y5;
    for i in 0..3 {
        let each = long / 3.;
        leaf(b, V(high.0 - 0.001, high.1, high.2 - each * i as f32 - 0.002), Z * -(each - 0.004), Y * 0.66, 0.016, Paint(MARBLE, toned(0x1a1b1e, 0.9 + 0.2 * dice(i + 660)), 0.34));
    }
    let mut k = Bench::new(b, V(high.0 - 0.016, Y5, (low.2 + high.2) * 0.5), -90.);
    // The hood above the hob, and its pipe through the roof.
    let steel = metal(0x2a2a2b, 0.42);
    k.board(V(0., 1.80, 0.25), V(0.92, 0.09, 0.50), 0.006, steel);
    k.slip(V(0., 1.752, 0.25), V(0.80, 0.008, 0.40), metal(0x5a5a58, 0.5));
    for t in [-0.22, 0.22] {
        k.lathe(V(t, 1.745, 0.34), &[(0.030, 0.004), (0.001, 0.003)], Paint(GLOW, 0xffc890, 1.), 12);
    }
    k.board(V(0., 3.2, 0.15), V(0.30, 2.74, 0.28), 0.006, steel);
    // Shelves on both sides of it.
    for t in [-1., 1.] {
        let mid = t * (0.46 + (long * 0.5 - 0.46) * 0.5 + 0.02);
        let wide = long * 0.5 - 0.46 - 0.06;
        for h in [1.60, 1.98] {
            k.board(V(mid, h, 0.14), V(wide, 0.03, 0.27), 0.004, Paint(WOOD, 0x33271d, 0.6));
            for q in [-0.4, 0.4] {
                k.wire(V(mid + q * wide, h - 0.02, 0.), V(mid + q * wide, h - 0.02, 0.22), 0.007, BRASS);
            }
        }
        k.slip(V(mid, 1.578, 0.245), V(wide - 0.06, 0.010, 0.016), metal(0x2a2620, 0.6));
        k.slip(V(mid, 1.572, 0.245), V(wide - 0.08, 0.004, 0.010), Paint(GLOW, 0xd89a58, 1.));
        // Jars, bowls and cups.
        let mut u = mid - wide * 0.5 + 0.09;
        let mut i = 0;
        while u < mid + wide * 0.5 - 0.07 {
            let r = |j: i32| dice(i * 11 + j + 700 + (t * 90.) as i32);
            let (w, h) = (0.038 + 0.018 * r(0), 0.11 + 0.10 * r(1));
            if r(2) > 0.3 {
                k.lathe(V(u, 1.615, 0.13 + 0.05 * r(3)), &[(w * 0.94, 0.), (w, 0.006), (w, h), (w * 0.86, h + 0.01)], plain([0x2a2018, 0x3a3022, 0x1c1a16, 0x4a3c28][(r(4) * 3.99) as usize], 0.10), 14);
                k.lathe(V(u, 1.615 + h + 0.006, 0.13 + 0.05 * r(3)), &[(w * 0.98, 0.), (w * 0.98, 0.016), (0.001, 0.018)], metal(0x4a4436, 0.6), 14);
            } else {
                for q in 0..3 {
                    k.lathe(V(u, 1.615 + q as f32 * 0.018, 0.14), &[(0.03, 0.), (0.055, 0.028), (0.057, 0.030), (0.050, 0.026)], CHINA, 18);
                }
            }
            if r(5) > 0.25 {
                bottle(&mut k, V(u + 0.02, 1.995, 0.12), i * 7 + 300 + t as i32, Seen::Front);
            }
            u += 0.13 + 0.05 * r(6);
            i += 1;
        }
    }
    // Pans on hooks, below the shelf in the north.
    let rail = V(-1.18, 1.46, 0.045);
    k.wire(rail - X * 0.52, rail + X * 0.52, 0.006, BRASS);
    for (i, (u, r)) in [(-0.40, 0.10), (-0.13, 0.125), (0.17, 0.09), (0.40, 0.07)].into_iter().enumerate() {
        let copper = metal([0x7a4626, 0x24262a, 0x7a4626, 0x55402c][i], 0.42);
        let top = rail + V(u, -0.01, 0.012);
        k.wire(top, top - Y * 0.20, 0.0055, IRON);
        let mid = top - Y * (0.20 + r);
        k.drum(mid - Z * 0.002, mid + Z * 0.040, (r * 0.92, r), copper, 24);
        k.drum(mid + Z * 0.0402, mid + Z * 0.0412, (r * 0.94, r * 0.94), plain(0x141312, 0.5), 24);
        k.eyelet(mid + Z * 0.041, (X, Y), r * 0.97, 0.003, copper);
    }
    // Sockets, two of them, one with a cable that leads nowhere.
    for u in [0.72, 0.86] {
        k.board(V(u, base + 0.20, 0.006), V(0.082, 0.082, 0.010), 0.003, metal(0x3a3630, 0.6));
        k.rod(V(u, base + 0.20, 0.0112), V(u, base + 0.20, 0.0120), 0.021, plain(0x0c0c0c, 0.6));
    }
    k.cord(V(0.72, base + 0.20, 0.02), V(0.98, base + 0.012, 0.16), 0.03, 0.0035, plain(0x101010, 0.7));
}

/// The island: stone that runs down at both ends, slats of wood in front, a sink on top.
fn island(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.2 * 2., s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, -90.);
    let stone = Paint(MARBLE, 0x1b1c1f, 0.30);
    k.board(V(0., tall - 0.025, 0.), V(long, 0.05, deep), 0.006, Paint(MARBLE + WIPED, stone.1, stone.2));
    for t in [-1., 1.] {
        k.board(V(t * (long * 0.5 - 0.025), (tall - 0.05) * 0.5, 0.), V(0.05, tall - 0.05, deep), 0.006, stone);
    }
    // The side with the stools is set back for the knees.
    k.board(V(0., (tall - 0.05) * 0.5 + 0.04, -0.13), V(long - 0.10, tall - 0.13, deep - 0.30), 0.004, Paint(WOOD, 0x17110d, 0.8));
    k.slip(V(0., 0.04, -0.13), V(long - 0.10, 0.08, deep - 0.38), plain(0x0a0a0a, 0.8));
    let front = -0.13 + (deep - 0.30) * 0.5;
    let n = 46;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 * (long - 0.12) - (long - 0.12) * 0.5;
        k.board(V(u, (tall - 0.05) * 0.5 + 0.04, front + 0.012), V(0.030, tall - 0.14, 0.022), 0.005, Paint(WOOD, toned(0x3a2c20, 0.8 + 0.4 * k.dice(i)), 0.6));
    }
    // Doors on the side of the cook.
    for i in 0..5 {
        let each = (long - 0.10) / 5.;
        let u = (i as f32 - 2.) * each;
        let back = -deep * 0.5 + 0.02;
        k.board(V(u, 0.47, back - 0.011 + 0.002), V(each - 0.005, 0.76, 0.022), 0.003, Paint(WOOD, toned(0x33271d, 0.88 + 0.24 * k.dice(i + 60)), 0.58));
        k.wire(V(u - 0.10, 0.79, back - 0.035), V(u + 0.10, 0.79, back - 0.035), 0.006, BRASS);
        for t in [-0.08, 0.08] {
            k.wire(V(u + t, 0.79, back - 0.01), V(u + t, 0.79, back - 0.035), 0.0045, BRASS);
        }
    }
    // The sink: a hole of steel with a wet bottom, a tap in a high bow, and what lies next to it.
    let (u, v) = (0.38, -0.14);
    k.slip(V(u, tall + 0.001, v), V(0.60, 0.004, 0.42), metal(0x4e4e4b, 0.36));
    k.slip(V(u, tall + 0.0034, v), V(0.55, 0.0012, 0.37), plain(0x0b0c0c, 0.12));
    k.lathe(V(u, tall + 0.004, v), &[(0.032, 0.), (0.028, 0.0015), (0.001, 0.001)], metal(0x77756e, 0.4), 16);
    let foot = V(u, tall, v - 0.27);
    k.lathe(foot, &[(0.027, 0.), (0.027, 0.012), (0.015, 0.02), (0.014, 0.30)], BRASS, 16);
    let mut last = foot + V(0., 0.30, 0.);
    for i in 1..=9 {
        let a = i as f32 / 9. * std::f32::consts::PI;
        let next = foot + V(0., 0.30 + a.sin() * 0.10, 0.10 - a.cos() * 0.10);
        k.wire(last, next, 0.013, BRASS);
        last = next;
    }
    k.wire(last, last - Y * 0.06, 0.015, BRASS);
    k.wire(foot + V(0.02, 0.10, 0.), foot + V(0.085, 0.14, 0.), 0.006, BRASS);
    // A cloth over the edge, a brush in a jar, plates that somebody else will wash.
    // The cloth hangs between two handles.
    let each = (long - 0.10) / 5.;
    let gap = (((u - 0.42) / each - 0.5).round() + 0.5) * each;
    draped(&mut k.part(V(gap, tall, -deep * 0.5), 180., 0.), V(0., 0., 0.), (0.29, 0.17, 0.27), soft(0x5c574a), 0x3a1c18);
    k.lathe(V(u + 0.40, tall, v - 0.20), &[(0.04, 0.), (0.044, 0.008), (0.044, 0.11), (0.040, 0.11), (0.038, 0.02)], plain(0x26221c, 0.3), 16);
    for (i, a) in [0.3f32, 1.9, 3.6].into_iter().enumerate() {
        let from = V(u + 0.40, tall + 0.02, v - 0.20);
        let to = from + V(a.cos() * 0.05, 0.26 - 0.03 * i as f32, a.sin() * 0.05);
        k.wire(from, to, 0.006, Paint(WOOD, 0x4a3622, 0.9));
        k.lathe(to - Y * 0.01, &[(0.008, 0.), (0.020, 0.025), (0.018, 0.05), (0.001, 0.06)], Paint(WOOD, 0x4a3622, 0.9), 10);
    }
    for i in 0..4 {
        let r = 0.115 + 0.004 * k.dice(i + 80);
        k.lathe(V(u + 0.66 + 0.006 * k.dice(i + 90), tall + 0.002 + i as f32 * 0.013, 0.10), &[(r * 0.6, 0.), (r, 0.014), (r * 1.01, 0.017), (r * 0.75, 0.009), (0., 0.008)], CHINA, 32);
    }
    let mut top = k.part(V(u + 0.67, tall + 0.056, 0.10), 47., 0.);
    fork(&mut top, V(0., 0., 0.), metal(0x9a978e, 0.22));
}

// --- The south side ---

/// A grand piano with its lid shut. Nobody plays, but it was the most expensive one.
fn piano(b: &mut Builder, s: &Block) {
    let long = s.h.0 * 2.;
    // Whoever played would sit in the east and look west. `v` runs towards that seat, `u` north.
    let mut k = Bench::new(b, V(s.p.0 + s.h.0, s.p.1 - s.h.1, s.p.2), 90.);
    let half = 0.74;
    // The long side is straight, the other one swings in, because low strings are long and
    // high ones short.
    let curve = [
        (0.74f32, -0.36f32), (0.74, -0.60), (0.715, -0.76), (0.63, -0.90), (0.48, -1.01), (0.33, -1.14), (0.22, -1.32), (0.15, -1.52),
        (0.07, -1.74), (-0.04, -1.93), (-0.20, -2.06), (-0.40, -2.125), (-0.58, -2.10), (-0.69, -2.02), (-0.74, -1.90),
    ];
    let scale = (long - 0.03) / 2.125;
    let outline: Vec<(f32, f32)> = curve.iter().map(|q| (q.0, q.1 * scale)).collect();
    let (low, lid) = (0.655, 0.975);
    let foot = k.at(0., 0., 0.);
    let (right, front) = (k.way(1., 0., 0.), k.way(0., 0., 1.));
    let at = |(u, v): (f32, f32), h: f32| foot + right * u + Y * h + front * v;
    let mid = at((0., -long * 0.5), 0.83);
    let size = right.abs() * 1.6 + front.abs() * long + Y * 0.4;
    // The rim, with normals that run smoothly around it.
    let out: Vec<V> = (0..outline.len())
        .map(|i| {
            let (a, c) = (outline[i.saturating_sub(1)], outline[(i + 1).min(outline.len() - 1)]);
            (right * (a.1 - c.1) * 1. + front * (c.0 - a.0)).unit()
        })
        .collect();
    k.b.round(mid, size, LACQUER.0, |batch| {
        batch.color(LACQUER.1, LACQUER.2);
        for i in 0..outline.len() - 1 {
            for (j, h) in [(i, low), (i + 1, low), (i + 1, lid), (i, lid)] {
                mesh::emit(batch, at(outline[j], h), out[j]);
            }
        }
        // The straight side.
        let (p, q) = ((-half, -1.90 * scale), (-half, -0.36 * scale));
        for (c, h) in [(p, low), (q, low), (q, lid), (p, lid)] {
            mesh::emit(batch, at(c, h), right * -1.);
        }
        // Below, where only somebody who hides will look.
        batch.color(0x120d0a, 3.9);
        for i in 0..outline.len() - 1 {
            for (c, h) in [((-half, outline[i].1), low), (outline[i], low), (outline[i + 1], low), ((-half, outline[i + 1].1), low)] {
                mesh::emit(batch, at(c, h), Y * -1.);
            }
        }
    });
    // The lid stands over the rim by a finger and has a thin bright edge.
    let wider: Vec<(f32, f32)> = outline.iter().zip(&out).map(|(q, n)| (q.0 + n.dot(right) * 0.014, q.1 + n.dot(front) * 0.014)).collect();
    let lid_at = k.at(0., lid + 0.012, -long * 0.5);
    k.b.round(lid_at, right.abs() * 1.6 + front.abs() * long + Y * 0.03, LACQUER.0, |batch| {
        batch.color(LACQUER.1, 3.02);
        for i in 0..wider.len() - 1 {
            for (c, n) in [((-half - 0.014, wider[i].1), Y), (wider[i], Y), (wider[i + 1], Y), ((-half - 0.014, wider[i + 1].1), Y)] {
                mesh::emit(batch, at(c, lid + 0.022), n);
            }
            for (j, h) in [(i, lid + 0.001), (i + 1, lid + 0.001), (i + 1, lid + 0.022), (i, lid + 0.022)] {
                mesh::emit(batch, at(wider[j], h), out[j]);
            }
        }
        let (p, q) = ((-half - 0.014, wider[wider.len() - 1].1), (-half - 0.014, wider[0].1));
        for (c, h) in [(p, lid + 0.001), (q, lid + 0.001), (q, lid + 0.022), (p, lid + 0.022)] {
            mesh::emit(batch, at(c, h), right * -1.);
        }
    });
    k.wire(V(half + 0.012, lid - 0.004, -0.62), V(half + 0.018, lid - 0.004, -0.62), 0.012, BRASS);
    // The end with the keys: two arms, the bed they lie on, the fall behind them.
    let black = LACQUER;
    for t in [-1., 1.] {
        k.board(V(t * (half - 0.03), 0.765, -0.17), V(0.06, 0.25, 0.36), 0.014, black);
    }
    k.board(V(0., 0.655, -0.17), V(half * 2. - 0.01, 0.05, 0.36), 0.006, black);
    k.board(V(0., 0.685, -0.012), V(half * 2. - 0.12, 0.05, 0.022), 0.004, black);
    k.board(V(0., 0.86, -0.235), V(half * 2. - 0.12, 0.24, 0.022), 0.006, black);
    k.board(V(0., 0.985, -0.29), V(half * 2. + 0.02, 0.022, 0.16), 0.005, black);
    let wide = half * 2. - 0.14;
    let ivory = plain(0x9a917c, 0.28);
    for i in 0..52 {
        let u = (i as f32 + 0.5) / 52. * wide - wide * 0.5;
        // Two of them stay down.
        let h = if i == 23 || i == 37 { 0.704 } else { 0.710 };
        k.slip(V(u, h, -0.100), V(wide / 52. - 0.0012, 0.020, 0.150), Paint(ivory.0, toned(ivory.1, 0.92 + 0.12 * dice(i + 800)), ivory.2));
        if matches!(i % 7, 0 | 2 | 3 | 5 | 6) && i < 51 {
            k.slip(V(u + wide / 104., 0.727, -0.127), V(0.0105, 0.016, 0.094), plain(0x0a0a0a, 0.25));
        }
    }
    k.slip(V(0., 0.7225, -0.222), V(wide, 0.006, 0.006), Paint(CARPET, 0x4a1210, 1.));
    // Three legs on brass wheels, and the lyre with the pedals.
    for (u, v) in [(-0.60, -0.36), (0.60, -0.36), (-0.36, -1.72 * scale)] {
        k.lathe(V(u, 0.07, v), &[(0.034, 0.), (0.036, 0.03), (0.048, 0.40), (0.060, 0.54), (0.066, 0.585)], black, 8);
        k.lathe(V(u, 0., v), &[(0.018, 0.012), (0.030, 0.022), (0.030, 0.05), (0.020, 0.072)], BRASS, 12);
        k.rod(V(u - 0.012, 0.024, v + 0.02), V(u + 0.012, 0.024, v + 0.02), 0.024, BRASS);
    }
    for t in [-1., 1.] {
        k.wire(V(t * 0.07, 0.13, -0.42), V(t * 0.10, 0.655, -0.38), 0.014, black);
    }
    k.board(V(0., 0.105, -0.41), V(0.30, 0.07, 0.14), 0.01, black);
    for u in [-0.075, 0., 0.075] {
        k.board(V(u, 0.085, -0.30), V(0.032, 0.008, 0.13), 0.003, BRASS);
    }
    // The bench in front of it, a little too far away for anybody to have played.
    let mut p = k.part(V(0.03, 0., 0.46), 7., 0.);
    p.cushion(V(0., 0.455, 0.), V(0.72, 0.09, 0.35), Paint(LEATHER, 0x141210, 0.7));
    p.board(V(0., 0.40, 0.), V(0.70, 0.05, 0.33), 0.006, black);
    for (u, v) in [(-0.31, -0.13), (0.31, -0.13), (-0.31, 0.13), (0.31, 0.13)] {
        p.board(V(u, 0.19, v), V(0.045, 0.38, 0.045), 0.006, black);
    }
    // Sheets of music that slid onto the lid.
    let mut p = k.part(V(-0.35, lid + 0.0225, -0.55), 24., 0.);
    for i in 0..3 {
        let c = V(0.02 * i as f32, 0.0012 * (i + 1) as f32, 0.03 * i as f32);
        p.slip(c, V(0.23, 0.0008, 0.31), soft(0x8f8872));
        if i == 2 {
            for j in 0..7 {
                p.slip(c + V(0., 0.0007, -0.12 + 0.04 * j as f32), V(0.19, 0.0003, 0.010), plain(0x5e5848, 1.));
            }
        }
    }
}

/// A trough of black sheet metal for the one plant that grows up here.
fn trough(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.solids_for_light.push(bake::Solid::new(low, high - Y * 0.08, IRON));
    let mut k = Bench::new(b, V(s.p.0, low.1, s.p.2), 0.);
    let (w, h, d) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let shell = metal(0x26221d, 0.55);
    k.board(V(0., 0.03, 0.), V(w - 0.10, 0.06, d - 0.10), 0.004, plain(0x0a0a0a, 0.9));
    for t in [-1., 1.] {
        k.board(V(0., h * 0.5 + 0.03, t * (d * 0.5 - 0.012)), V(w, h - 0.06, 0.024), 0.008, shell);
        k.board(V(t * (w * 0.5 - 0.012), h * 0.5 + 0.03, 0.), V(0.024, h - 0.06, d - 0.04), 0.008, shell);
        k.board(V(0., h - 0.012, t * (d * 0.5 - 0.010)), V(w + 0.006, 0.024, 0.030), 0.004, BRASS);
        k.board(V(t * (w * 0.5 - 0.010), h - 0.012, 0.), V(0.030, 0.024, d - 0.03), 0.004, BRASS);
    }
    garden::soil(b, [low.0 + 0.03, high.0 - 0.03, low.2 + 0.03, high.2 - 0.03], high.1 - 0.09);
}

/// A round table on one foot.
fn chess_table(b: &mut Builder, s: &Block) {
    let tall = s.h.1 * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let r = 0.44;
    k.lathe(V(0., 0., 0.), &[(r - 0.012, tall - 0.034), (r, tall - 0.024), (r, tall - 0.006), (r - 0.006, tall), (0., tall + 0.0002)], Paint(WOOD + WIPED, 0x35281d, 0.38), 36);
    k.lathe(V(0., 0., 0.), &[(0.19, 0.), (0.19, 0.014), (0.13, 0.03), (0.045, 0.06), (0.034, 0.12), (0.050, 0.24), (0.034, 0.36), (0.040, 0.44), (0.12, tall - 0.036)], Paint(WOOD, 0x2c2018, 0.5), 22);
    // Two glasses. One is empty.
    tumbler(&mut k, V(-0.33, tall, 0.14), 0.);
    tumbler(&mut k, V(0.32, tall, -0.17), 0.6);
}

/// Brass on three legs of wood, and it does not point at the stars.
fn telescope(b: &mut Builder) {
    let mut k = Bench::new(b, SPYGLASS, -62.);
    let wood = Paint(WOOD, 0x3a2a1c, 0.55);
    let head = V(0., 1.30, 0.);
    for a in [0.5f32, 2.6, 4.7] {
        let foot = V(a.cos() * 0.40, 0.02, a.sin() * 0.40);
        let mid = head.mix(foot, 0.55);
        for t in [-0.016, 0.016] {
            let side = V(-a.sin(), 0., a.cos()) * t;
            k.wire(head + side - Y * 0.05, mid + side, 0.010, wood);
        }
        k.wire(mid + (head - mid) * 0.10, foot, 0.011, wood);
        k.lathe(mid - Y * 0.02, &[(0.020, 0.), (0.022, 0.02), (0.020, 0.04)], BRASS, 10);
        k.lathe(foot - Y * 0.02, &[(0.002, 0.), (0.010, 0.03), (0.013, 0.07)], BRASS, 10);
    }
    k.lathe(head - Y * 0.08, &[(0.035, 0.), (0.050, 0.02), (0.050, 0.05), (0.020, 0.07), (0.016, 0.12)], BRASS, 18);
    // The tube points down across the street, into other people's windows.
    let axis = V(0., -0.30, 0.954);
    let pivot = head + Y * 0.10;
    let on = |t: f32| pivot + axis * t;
    k.drum(on(-0.30), on(0.52), (0.037, 0.040), BRASS, 22);
    k.drum(on(0.50), on(0.68), (0.048, 0.050), metal(0x2a2620, 0.6), 22);
    k.drum(on(0.681), on(0.683), (0.043, 0.043), plain(0x0a0c10, 0.04), 20);
    for t in [-0.29, -0.05, 0.18, 0.50] {
        k.drum(on(t), on(t + 0.012), (0.044, 0.044), metal(0x6e5429, 0.4), 20);
    }
    k.drum(on(-0.46), on(-0.30), (0.024, 0.026), BRASS, 18);
    k.drum(on(-0.52), on(-0.45), (0.030, 0.019), plain(0x0e0d0c, 0.6), 16);
    k.wire(on(-0.12) + V(0.03, 0.03, 0.), on(0.14) + V(0.03, 0.045, 0.), 0.010, BRASS);
    k.wire(on(-0.02) + V(-0.075, -0.02, 0.), on(-0.02) + V(0.075, -0.02, 0.), 0.012, BRASS);
}

// --- The study ---

/// Books up to the ceiling, with cupboards below and a ladder on a rail.
fn library(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let wood = Paint(WOOD, 0x31251b, 0.62);
    b.solids_for_light.push(bake::Solid::new(low, high - Z * 0.24, Paint(WOOD, 0x241a13, 1.)));
    let n = 8;
    let each = wide / n as f32;
    let shelves = [0.80, 1.16, 1.50, 1.86, 2.20, 2.56, 2.90, 3.24];
    let mut k = Bench::new(b, V(s.p.0, low.1, high.2), 0.);
    k.slip(V(0., tall * 0.5, -deep + 0.01), V(wide, tall, 0.02), Paint(WOOD, 0x17110d, 0.9));
    k.board(V(0., 0.05, -deep * 0.5 + 0.02), V(wide, 0.10, deep), 0.004, NERO);
    k.board(V(0., 0.775, -deep * 0.5 + 0.035), V(wide, 0.03, deep + 0.06), 0.006, wood);
    k.slip(V(0., 0.43, -deep * 0.5), V(wide - 0.01, 0.66, deep - 0.03), Paint(WOOD, 0x17110d, 0.9));
    k.board(V(0., tall - 0.06, -deep * 0.5 + 0.025), V(wide, 0.12, deep + 0.05), 0.012, wood);
    for i in 0..=n {
        let u = (i as f32 * each - wide * 0.5).clamp(-wide * 0.5 + 0.018, wide * 0.5 - 0.018);
        k.board(V(u, tall * 0.5 + 0.3, -deep * 0.5), V(0.036, tall - 0.70, deep - 0.004), 0.004, wood);
    }
    for i in 0..n {
        let u = (i as f32 + 0.5) * each - wide * 0.5;
        for t in [-1., 1.] {
            k.board(V(u + t * each * 0.25, 0.43, -0.004), V(each * 0.5 - 0.006, 0.65, 0.022), 0.004, Paint(WOOD, toned(0x31251b, 0.85 + 0.3 * k.dice(i * 2 + t as i32 + 40)), 0.58));
            k.lathe(V(u + t * 0.045, 0.47, 0.018), &[(0.001, 0.), (0.010, 0.004), (0.010, 0.012), (0.001, 0.016)], BRASS, 10);
        }
        for h in &shelves[1..] {
            k.board(V(u, h - 0.012, -deep * 0.5 - 0.004), V(each - 0.036, 0.024, deep - 0.02), 0.003, wood);
        }
    }
    for h in [2.72, 2.76] {
        k.rod(V(-wide * 0.5 + 0.03, h, 0.055), V(wide * 0.5 - 0.03, h, 0.055), if h > 2.73 { 0.004 } else { 0.011 }, BRASS);
    }
    for i in 0..n {
        for (j, h) in shelves.iter().enumerate() {
            let above = shelves.get(j + 1).map_or(tall - 0.13, |q| q - 0.026);
            let p = V(low.0 + i as f32 * each + 0.020, low.1 + h, high.2 - 0.03);
            let f = Face { p, right: X, out: Z, wide: each - 0.040, tall: above - h };
            let r = dice(i * 31 + j as i32 * 7 + 1200);
            if r > 0.90 {
                // Not books: small boxes with a number each. They are warm to the touch.
                cassettes(b, &f, i * 31 + j as i32);
            } else {
                books(b, &f, deep - 0.05, if r > 0.62 { 0.55 + r * 0.35 } else { 1. });
            }
        }
    }
    // The ladder leans against its rail.
    let mut k = Bench::new(b, V(3.35, low.1, high.2), 0.);
    let up = V(0., 2.92, 0.075);
    let foot = V(0., 0.03, 0.72);
    for t in [-1., 1.] {
        let side = X * (t * 0.20);
        k.wire(foot + side, up + side, 0.017, wood);
        k.wire(up + side - V(0., 0.16, 0.), up + side + V(0., -0.18, -0.03), 0.012, BRASS);
        k.drum(foot + side - X * 0.012, foot + side + X * 0.012, (0.03, 0.03), plain(0x0f0f0f, 0.8), 14);
    }
    for i in 1..10 {
        let p = foot.mix(up, i as f32 / 10.);
        k.board(p, V(0.40, 0.020, 0.075), 0.004, wood);
    }
}

/// A row of memory boxes: all alike, each with a label and a light that says it is still there.
fn cassettes(b: &mut Builder, f: &Face, sort: i32) {
    let mut k = Bench::new(b, f.p, 0.);
    let n = (f.wide / 0.062) as i32;
    for i in 0..n {
        let r = |j: i32| dice(sort * 53 + i * 7 + j);
        if r(0) > 0.9 {
            continue;
        }
        let (u, tall) = (0.031 + i as f32 * 0.062, 0.22);
        let out = -0.02 - 0.012 * r(1);
        k.board(V(u, tall * 0.5, out - 0.09), V(0.056, tall, 0.18), 0.004, metal(0x17181a, 0.6));
        k.slip(V(u, tall * 0.62, out + 0.0006), V(0.040, 0.075, 0.0012), plain(toned(0x8a8370, 0.7 + 0.4 * r(2)), 1.));
        for j in 0..3 {
            k.slip(V(u - 0.004 * j as f32, tall * (0.72 - 0.08 * j as f32), out + 0.0014), V(0.026 - 0.004 * j as f32, 0.004, 0.0004), plain(0x2a2620, 1.));
        }
        if r(3) > 0.35 {
            k.slip(V(u + 0.017, 0.03, out + 0.0012), V(0.004, 0.004, 0.002), Paint(GLOW, if r(4) > 0.25 { 0x6a3a12 } else { 0x701808 }, 1.));
        }
    }
}

/// The desk: a slab of walnut with leather let into it, on two chests of drawers.
fn desk(b: &mut Builder, s: &Block) {
    let (long, deep, tall) = (s.h.0 * 2., s.h.2 * 2., s.h.1 * 2.);
    b.solids_for_light.push(bake::Solid::new(s.p - s.h, s.p + s.h, Paint(WOOD, 0x241a13, 1.)));
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let wood = Paint(WOOD, 0x38291d, 0.46);
    k.board(V(0., tall - 0.022, 0.), V(long, 0.044, deep), 0.010, Paint(WOOD + WIPED, wood.1, wood.2));
    k.slip(V(0., tall + 0.0006, 0.04), V(long - 0.36, 0.0016, deep - 0.26), Paint(LEATHER, 0x1c2a20, 0.7));
    k.slip(V(0., tall + 0.0002, 0.04), V(long - 0.33, 0.0014, deep - 0.23), metal(0x7a5c2c, 0.5));
    k.board(V(0., tall - 0.056, 0.), V(long - 0.05, 0.026, deep - 0.05), 0.008, Paint(WOOD, 0x2a1e15, 0.6));
    for t in [-1., 1.] {
        let u = t * (long * 0.5 - 0.36);
        k.board(V(u, 0.38, 0.), V(0.60, 0.64, deep - 0.12), 0.006, Paint(WOOD, 0x2a1e15, 0.6));
        k.board(V(u, 0.035, 0.), V(0.64, 0.07, deep - 0.08), 0.010, wood);
        for (i, (h, size)) in [(0.18, 0.22), (0.40, 0.20), (0.60, 0.17)].into_iter().enumerate() {
            let out = if t > 0. && i == 2 { 0.07 } else { 0. };
            k.board(V(u, h, deep * 0.5 - 0.055 + out), V(0.54, size - 0.012, 0.024), 0.006, wood);
            // A lip of light around every drawer, and a handle that drops.
            for q in [-0.13, 0.13] {
                k.stud(V(u + q, h + 0.012, deep * 0.5 - 0.043 + out), V(u + q, h + 0.012, deep * 0.5 - 0.034 + out), (0.012, 0.010), BRASS, 12);
            }
            k.cord(V(u - 0.13, h + 0.010, deep * 0.5 - 0.032 + out), V(u + 0.13, h + 0.010, deep * 0.5 - 0.032 + out), 0.030, 0.0042, BRASS);
        }
    }
    k.board(V(0., 0.44, -deep * 0.5 + 0.09), V(long - 1.3, 0.56, 0.025), 0.004, Paint(WOOD, 0x2a1e15, 0.6));
    // A glass, an ashtray, a pen, and paper that waits for a signature.
    tumbler(&mut k, V(0.80, tall, 0.26), 0.4);
    let mut p = k.part(V(-0.12, tall + 0.0015, 0.22), -6., 0.);
    for i in 0..3 {
        p.slip(V(0.004 * i as f32, 0.001 + 0.0012 * i as f32, -0.003 * i as f32), V(0.21, 0.001, 0.297), soft(0x8e8877));
    }
    for i in 0..11 {
        p.slip(V(-0.01 * (i % 2) as f32, 0.0042, -0.12 + 0.019 * i as f32), V(0.16 - 0.03 * (i % 3) as f32, 0.0002, 0.0035), plain(0x38332b, 1.));
    }
    p.wire(V(0.13, 0.006, -0.06), V(0.155, 0.006, 0.075), 0.0045, plain(0x0c0b0a, 0.3));
}

// --- The bedroom ---

/// The machine beside the bed that keeps him young: a jar of cold light, pumps below it, hoses
/// that end at the pillow.
fn cradle(b: &mut Builder, s: &Block) {
    let mid = V(s.p.0, s.p.1 - s.h.1, s.p.2);
    b.solids_for_light.push(bake::Solid::new(mid - V(0.4, 0., 0.4), mid + V(0.4, 0.62, 0.4), IRON));
    let mut k = Bench::new(b, mid, 0.);
    let shell = metal(0x23262a, 0.5);
    k.board(V(0., 0.33, 0.), V(0.84, 0.56, 0.80), 0.02, shell);
    k.board(V(0., 0.03, 0.), V(0.78, 0.06, 0.74), 0.004, plain(0x0c0c0d, 0.8));
    k.board(V(0., 0.625, 0.), V(0.88, 0.03, 0.84), 0.010, metal(0x3a3d40, 0.42));
    // Service doors, a grille, and a row of knobs.
    for t in [-1., 1.] {
        k.board(V(t * 0.205, 0.30, 0.402), V(0.39, 0.42, 0.008), 0.003, metal(0x2a2d31, 0.5));
        k.wire(V(t * 0.05, 0.38, 0.418), V(t * 0.05, 0.24, 0.418), 0.005, STEEL);
    }
    for i in 0..7 {
        k.slip(V(0.205, 0.17 + 0.022 * i as f32, 0.4065), V(0.26, 0.009, 0.004), plain(0x08080a, 0.9));
    }
    for i in 0..4 {
        k.drum(V(-0.32 + 0.09 * i as f32, 0.56, 0.40), V(-0.32 + 0.09 * i as f32, 0.56, 0.425), (0.017, 0.014), plain(0x14140f, 0.5), 14);
    }
    // Its screen shows a heart that has beaten for a hundred and twelve years.
    k.slip(V(0.22, 0.56, 0.403), V(0.24, 0.085, 0.006), plain(0x060708, 0.08));
    let mut last = V(0.11, 0.555, 0.4068);
    for i in 1..24 {
        let u = 0.11 + 0.0096 * i as f32;
        let beat = [0., 0., 0.004, 0., -0.006, 0.028, -0.012, 0.][i % 8];
        let next = V(u, 0.555 + beat, 0.4068);
        k.wire(last, next, 0.0011, Paint(GLOW, 0x2f7a72, 1.));
        last = next;
    }
    // The jar: thick glass with light in it that is brightest at the bottom.
    let r = 0.27;
    for (h, t) in [(0.64, 0.07), (2.02, 0.10)] {
        k.lathe(V(0., h, 0.), &[(r + 0.05, 0.), (r + 0.055, 0.01), (r + 0.055, t - 0.01), (r + 0.045, t)], STEEL, 30);
    }
    let at = k.at(0., 0., 0.);
    k.b.round(at + Y * 1.36, V(2. * r, 1.34, 2. * r), GLOW, |batch| {
        for i in 0..30 {
            let a = |i: i32| i as f32 * std::f32::consts::TAU / 30.;
            for j in 0..6 {
                let rows = [0.71, 0.86, 1.10, 1.40, 1.68, 1.86, 2.02];
                let glow = [0x2a6c70, 0x1d4e54, 0x14383e, 0x0e282e, 0x0a1d22, 0x081519, 0x060f12];
                for (i, j) in [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)] {
                    let n = V(a(i).cos(), 0., a(i).sin());
                    // Something hangs in there that swallows the light.
                    let dim = 0.55 + 0.45 * (a(i) * 2. + rows[j as usize] * 2.6).sin().abs();
                    batch.color(toned(glow[j as usize], dim), 1.);
                    mesh::emit(batch, at + n * r + Y * rows[j as usize], n);
                }
            }
        }
    });
    for i in 0..4 {
        let a = i as f32 * 1.5708 + 0.785;
        k.wire(V(a.cos() * (r + 0.035), 0.70, a.sin() * (r + 0.035)), V(a.cos() * (r + 0.035), 2.03, a.sin() * (r + 0.035)), 0.009, STEEL);
    }
    k.lathe(V(0., 2.12, 0.), &[(0.17, 0.), (0.16, 0.05), (0.05, 0.075), (0.001, 0.08)], shell, 20);
    // Hoses: two up to the bed, one down into the floor.
    let hose = plain(0x171310, 0.45);
    k.cord(V(-0.08, 2.16, 0.02), V(-1.18, 1.02, -0.42), 0.10, 0.013, hose);
    k.cord(V(-0.05, 2.17, -0.05), V(-1.36, 0.98, -0.40), 0.16, 0.009, plain(0x3a100c, 0.35));
    k.cord(V(0.12, 2.14, -0.04), V(0.40, 0.64, -0.30), -0.20, 0.016, hose);
    k.cord(V(-0.40, 0.42, 0.2), V(-0.86, 0.60, 0.55), 0.10, 0.007, plain(0x24262a, 0.6));
    k.lathe(V(-1.18, 0.98, -0.42), &[(0.010, 0.), (0.020, 0.02), (0.020, 0.06), (0.012, 0.075)], STEEL, 12);
}

/// The tub under the west window: iron with white enamel, and nobody let the water out.
fn tub(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.solids_for_light.push(bake::Solid::new(low, high - Y * 0.12, Paint(PLASTER, 0x55534d, 1.)));
    let mut k = Bench::new(b, V(s.p.0, low.1, s.p.2), 90.);
    // Half its length and half its width, on the outside of the rim.
    let half = (s.h.2, s.h.0);
    let enamel = plain(0x7f7a6e, 0.14);
    let shell = plain(0x101113, 0.35);
    oval(&mut k, half, &[(0.72, 0.02), (0.86, 0.10), (0.94, 0.30), (0.97, 0.52), (1.0, 0.565)], shell);
    oval(&mut k, half, &[(1.0, 0.565), (1.01, 0.575), (0.99, 0.588), (0.94, 0.588), (0.91, 0.575)], enamel);
    oval(&mut k, half, &[(0.91, 0.575), (0.88, 0.45), (0.80, 0.24), (0.62, 0.14), (0.001, 0.12)], enamel);
    // Cold grey water with a skin on it.
    oval(&mut k, half, &[(0.868, 0.412), (0.001, 0.4122)], plain(0x1a1e1d, 0.03));
    // A rim of dirt just above it.
    oval(&mut k, half, &[(0.872, 0.414), (0.879, 0.432)], plain(0x4a4436, 0.6));
    // Four feet of brass.
    for (u, v) in [(-0.55, -0.22), (0.55, -0.22), (-0.55, 0.22), (0.55, 0.22)] {
        k.lathe(V(u, 0., v), &[(0.030, 0.), (0.036, 0.012), (0.024, 0.04), (0.034, 0.10)], BRASS, 12);
    }
    // The tap stands on the floor beside it.
    let (u, v) = (0.0, 0.52);
    for t in [-0.05, 0.05] {
        k.wire(V(u + t, 0., v), V(u + t, 0.82, v), 0.012, BRASS);
        k.lathe(V(u + t, 0., v), &[(0.035, 0.), (0.035, 0.006), (0.013, 0.014)], BRASS, 14);
        k.stud(V(u + t * 1.3, 0.86, v), V(u + t * 2.3, 0.86, v), (0.017, 0.022), BRASS, 12);
    }
    k.wire(V(u - 0.075, 0.86, v), V(u + 0.075, 0.86, v), 0.019, BRASS);
    k.cord(V(u, 0.87, v), V(u, 0.80, v - 0.24), -0.05, 0.013, BRASS);
    k.wire(V(u, 0.80, v - 0.24), V(u, 0.77, v - 0.24), 0.017, BRASS);
    k.cord(V(u + 0.05, 0.84, v), V(u + 0.10, 0.95, v), -0.0, 0.007, BRASS);
    // One drop, always about to fall.
    k.lathe(V(u, 0.752, v - 0.24), &[(0.001, 0.), (0.004, 0.006), (0.001, 0.016)], plain(0x9aa4a4, 0.05), 8);
    // A board across it with soap, a brush, and a glass.
    k.board(V(-0.46, 0.602, 0.), V(0.17, 0.018, 0.86), 0.005, Paint(WOOD, 0x4a3826, 0.8));
    k.cushion(V(-0.46, 0.626, 0.16), V(0.06, 0.030, 0.09), plain(0x8a8062, 0.4));
    tumbler(&mut k, V(-0.47, 0.611, -0.18), 0.5);
}

/// Something round that is longer than wide: `half` are half its length and half its width, the
/// profile gives the share of that and the height.
fn oval(k: &mut Bench, half: (f32, f32), profile: &[(f32, f32)], paint: Paint) {
    const SIDES: usize = 40;
    let (o, right, front) = (k.at(0., 0., 0.), k.way(1., 0., 0.), k.way(0., 0., 1.));
    // Between an ellipse and a box with round corners.
    let press = |x: f32| x.signum() * x.abs().powf(0.72);
    let around = |i: usize| {
        let a = (i % SIDES) as f32 * std::f32::consts::TAU / SIDES as f32;
        (press(a.cos()), press(a.sin()), V(a.cos() / half.0, 0., a.sin() / half.1).unit())
    };
    let size = right.abs() * (2. * half.0) + front.abs() * (2. * half.1) + Y * 0.6;
    k.b.round(o + Y * 0.3, size, paint.0, |batch| {
        batch.color(paint.1, paint.2);
        for j in 0..profile.len() - 1 {
            for i in 0..SIDES {
                for (j, i) in [(j, i), (j + 1, i), (j + 1, i + 1), (j, i + 1)] {
                    let (x, z, n) = around(i);
                    let (a, c) = (profile[j.saturating_sub(1)], profile[(j + 1).min(profile.len() - 1)]);
                    let (dr, dh) = ((c.0 - a.0) * half.1, c.1 - a.1);
                    let l = (dr * dr + dh * dh).sqrt().max(1e-5);
                    let n = (right * n.0 + front * n.2) * (dh / l) - Y * (dr / l);
                    let (r, h) = profile[j];
                    mesh::emit(batch, o + right * (x * r * half.0) + front * (z * r * half.1) + Y * h, n);
                }
            }
        }
    });
}

/// Water on the tiles, a towel, candles, and wet feet that went to bed.
fn bedroom(b: &mut Builder) {
    // Puddles: flat shapes that mirror the window. Every one lies a hair higher than the last.
    let wet = plain(0x0b0c0c, 0.02);
    for (i, (x, z, w, d)) in [(-9.42, -60.1, 0.34, 0.52), (-9.62, -59.32, 0.42, 0.24), (-9.05, -59.62, 0.22, 0.17), (-9.25, -60.75, 0.16, 0.24), (-10.35, -59.15, 0.28, 0.16)].into_iter().enumerate() {
        puddle(b, V(x, Y5 + 0.003 + 0.0006 * i as f32, z), (w, d), wet, i as i32);
    }
    // Four steps towards the door of the machine.
    for (i, (x, z, a)) in [(-8.78, -59.75, 0.5f32), (-8.62, -60.02, 0.7)].into_iter().enumerate() {
        let at = V(x, Y5 + 0.003, z);
        let ahead = V(a.sin(), 0., -a.cos());
        puddle(b, at, (0.045, 0.045), wet, 20 + i as i32);
        puddle(b, at + ahead * 0.13, (0.05, 0.055), wet, 30 + i as i32);
    }
    let mut k = Bench::new(b, V(-9.52, Y5, -58.72), 24.);
    // A stool of teak with a towel on it, and another one that did not make it.
    let teak = Paint(WOOD, 0x4e3a26, 0.75);
    for i in 0..5 {
        k.board(V(0., 0.43, -0.13 + 0.065 * i as f32), V(0.40, 0.022, 0.055), 0.005, teak);
    }
    for (u, v) in [(-0.17, -0.12), (0.17, -0.12), (-0.17, 0.12), (0.17, 0.12)] {
        k.board(V(u, 0.21, v), V(0.032, 0.42, 0.032), 0.004, teak);
    }
    k.board(V(0., 0.14, 0.), V(0.32, 0.022, 0.022), 0.003, teak);
    let cloth = Paint(CARPET, 0x6a6558, 1.);
    k.cushion(V(0.02, 0.470, 0.), V(0.34, 0.055, 0.24), cloth);
    k.cushion(V(0.03, 0.515, 0.01), V(0.31, 0.050, 0.22), Paint(CARPET, 0x5a564b, 1.));
    let mut k = Bench::new(b, V(-9.32, Y5, -60.42), 60.);
    k.cushion(V(0., 0.025, 0.), V(0.62, 0.05, 0.34), Paint(CARPET, 0x47443b, 0.8));
    k.cushion(V(0.14, 0.055, 0.05), V(0.30, 0.06, 0.24), Paint(CARPET, 0x4e4a40, 0.8));
    // A throw over the foot of the other bed. It was laid there once and never moved.
    let mut k = Bench::new(b, V(-4.32, Y5, -61.95), 0.);
    let velvet = Paint(CARPET, 0x3c1514, 0.9);
    k.board(V(0., 0.662, 0.), V(1.74, 0.03, 0.62), 0.012, velvet);
    for t in [-1., 1.] {
        k.board(V(t * 0.868, 0.50, 0.), V(0.022, 0.34, 0.62), 0.008, velvet);
    }
    // The drain.
    let mut k = Bench::new(b, V(-9.1, Y5 + 0.001, -60.3), 0.);
    k.slip(V(0., 0.001, 0.), V(0.10, 0.003, 0.60), metal(0x4a4842, 0.5));
    for i in 0..18 {
        k.slip(V(0., 0.0028, -0.27 + 0.0318 * i as f32), V(0.075, 0.0008, 0.010), plain(0x060606, 1.));
    }
    // Candles on the rim at the foot of the tub.
    for (i, p) in WICKS[3..].iter().enumerate() {
        let foot = V(p.0, Y5 + 0.588, p.2);
        let h = p.1 - foot.1;
        let mut k = Bench::new(b, foot, 0.);
        k.lathe(V(0., 0., 0.), &[(0.030, 0.), (0.031, h - 0.030), (0.027, h - 0.016), (0.018, h - 0.020), (0.001, h - 0.016)], plain(0x948870, 0.7), 14);
        k.wire(V(0., h - 0.018, 0.), V(0.001, h, 0.), 0.0012, plain(0x15100c, 1.));
        k.lathe(V(0.026 - 0.05 * i as f32, 0., 0.012), &[(0.007, 0.), (0.005, 0.02), (0.003, h - 0.03)], plain(0x948870, 0.7), 7);
    }
}

/// The skylight has let the rain in for years. The man who owns the city has put a bucket below.
fn leak(b: &mut Builder) {
    let at = V(-1.62, Y5, -45.35);
    let wet = Paint(WOOD, 0x1c140d, 0.06);
    puddle(b, at + V(0.08, 0.0028, 0.04), (0.74, 0.56), Paint(WOOD, 0x261c13, 0.36), 119);
    for (i, (x, z, w, d)) in [(0.05, 0.02, 0.46, 0.34), (0.62, 0.20, 0.17, 0.12), (-0.44, 0.34, 0.12, 0.10), (0.36, -0.36, 0.09, 0.07), (0.98, 0.42, 0.05, 0.05)].into_iter().enumerate() {
        puddle(b, at + V(x, 0.0035 + 0.0005 * i as f32, z), (w, d), wet, i as i32 + 120);
    }
    let mut k = Bench::new(b, at + Y * 0.004, 35.);
    let zinc = metal(0x5c5f60, 0.48);
    k.lathe(O, &[(0.108, 0.), (0.112, 0.004), (0.112, 0.020), (0.122, 0.024), (0.152, 0.255), (0.160, 0.262), (0.160, 0.270), (0.152, 0.272)], zinc, 28);
    k.lathe(O, &[(0.152, 0.272), (0.149, 0.258), (0.140, 0.185)], metal(0x3c3e3f, 0.6), 28);
    k.lathe(O, &[(0.1405, 0.186), (0.001, 0.1862)], plain(0x0a0b0a, 0.03), 24);
    for h in [0.085, 0.175] {
        let r = 0.122 + 0.030 * (h - 0.024) / 0.231;
        k.lathe(V(0., h, 0.), &[(r - 0.001, -0.004), (r + 0.003, 0.), (r + 0.001, 0.004)], zinc, 28);
    }
    // The handle has fallen to one side.
    let way = |i: i32| {
        let a = i as f32 / 10. * std::f32::consts::PI;
        V(a.cos() * 0.163, 0.252 - a.sin() * 0.095, a.sin() * 0.135)
    };
    for i in 0..10 {
        k.wire(way(i), way(i + 1), 0.0035, zinc);
    }
    k.stud(V(0., way(5).1, way(5).2 - 0.001), V(0.05, way(5).1, way(5).2 - 0.002), (0.011, 0.011), Paint(WOOD, 0x4a3826, 0.8), 10);
    k.stud(V(-0.05, way(5).1, way(5).2 - 0.002), V(0., way(5).1, way(5).2 - 0.001), (0.011, 0.011), Paint(WOOD, 0x4a3826, 0.8), 10);
    for t in [-1., 1.] {
        k.board(V(t * 0.158, 0.246, 0.), V(0.010, 0.034, 0.030), 0.003, zinc);
    }
}

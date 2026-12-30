//! The ground floor: lobby, security office, cafe, stairs and the corridor behind them: what it looks like.
//!
//! Money built this and nobody has looked after it since. So the stone is real, the steel is
//! scratched where bags and shoes touch it, and whatever broke was taped up instead of repaired.
use super::*;
use carpenter::{metal, plain, steel, Bench};
use fittings::{skin::*, Builder, Paint};
use office_kit::{between, desk, laid, socket, tone, trodden, BLACK, DULL, RUBBER, STEEL};

/// Painted sheet metal of machines.
const HOUSING: Paint = metal(0x3a4045, 0.75);
/// The dark stone on the walls, the lighter one on the reception.
const STONE: Paint = Paint(MARBLE, 0x4d4843, 0.32);
const PALE: Paint = Paint(MARBLE, 0x6d675f, 0.3);
const BRONZE: Paint = steel(0x6a5842, 0.5);
const WALNUT: Paint = Paint(WOOD, 0x3c2f26, 3.6);

pub fn draws(b: &mut Builder, _l: &Level, s: &Block) -> bool {
    let V(x, y, z) = s.p;
    if s.kind == Kind::Marble && (s.top() - FLOOR[0]).abs() < 0.01 && s.h.1 > 0.1 && x.abs() < 18.2 && z < -33. {
        paving(b, s);
        return true;
    }
    if !(0.2..4.7).contains(&y) || x.abs() > 18.2 || !(-70.2..-33.8).contains(&z) {
        return false;
    }
    let size = s.h * 2.;
    match s.kind {
        Kind::Machine if z > -39. && x.abs() < 3. => gate(b, s),
        Kind::Machine if z > -39. && x < 0. => arch(b, s),
        Kind::Machine if z > -39. && size.1 > 1. => scanner(b, s),
        Kind::Machine if z > -39. => rollers(b, s),
        Kind::Desk if (-44.6..-43.).contains(&z) && x.abs() < 3. => reception(b, s),
        Kind::Marble if size.0 > 0.5 && size.2 > 0.5 && size.1 > 2. => column(b, s),
        Kind::Marble if size.0.min(size.2) > 0.4 && size.1 < 1.3 => plinth(b, s),
        // The light box is a thing (see `lobby` in plan_lobby.rs), here are only its rods.
        Kind::Fitting if y > 2. && size.0 > 5. => rods(b, s),
        Kind::Fitting if z < -61. && size.1 > 2. => teller(b, s),
        Kind::Marble if size.0.min(size.2) < 0.04 => slabs(b, s),
        // The bar on the shut wings, see `wing`.
        Kind::Rail if size.1 < 0.1 => {}
        Kind::Rail if size.1 < 1. => belt(b, s),
        Kind::Rail if z > -46. && y < 1.5 => barrier(b, s),
        Kind::Planter => trough(b, s),
        Kind::Seat if size.0 > 1.9 && x > 9. => row(b, s),
        Kind::Seat if size.0.max(size.2) > 1.9 => stone_bench(b, s),
        Kind::Desk if size.1 < 0.5 => low_table(b, s),
        Kind::Desk if (-46. ..-45.).contains(&z) => lectern(b, s),
        Kind::Desk if x > 9. && z < -46. && size.2 > 3. => counter(b, s),
        Kind::Desk if x > 9. && z < -46. => cafe_table(b, s),
        Kind::Desk if x < -9. && (1.4..1.6).contains(&size.0) => desk(&mut Bench::new(b, s.p - Y * s.h.1, 0.), size, Paint(WOOD, 0x4a3a2c, 3.6), 0),
        Kind::Tile if size.0.min(size.2) < 0.04 => wainscot(b, s),
        Kind::Desk if x < -9. && size.0 > 2. => desk(&mut Bench::new(b, s.p - Y * s.h.1, 0.), size, Paint(WOOD, 0x3a322c, 3.7), 0b01),
        Kind::Desk if x < -9. => {
            // Two old desks in a row, facing the window.
            for e in [-1., 1.] {
                let foot = s.p - Y * s.h.1 + Z * (e * s.h.2 * 0.5);
                desk(&mut Bench::new(b, foot, 90.), V(size.2 * 0.5 - 0.01, size.1, size.0), Paint(WOOD, 0x46382c, 3.7), if e < 0. { 0b10 } else { 0b01 });
            }
        }
        Kind::Rack if x < -9. && z < -56. => armoury(b, s),
        Kind::Rack if x < -16. => cabinets(b, s),
        Kind::Rack if z < -62. && x.abs() < 6. => linen(b, s),
        _ => return false,
    }
    true
}

pub fn build(b: &mut Builder, _l: &Level) {
    inlay(b);
    loose_belt(b);
    stolen_kiosk(b);
    landing(b);
    cups(b);
    numbers(b);
    memorial(b);
    small_lamps(b);
    sockets(b);
    bumpers(b);
}

/// Where they hang under the shelf of the reception, along its front.
const LIGHT_BARS: [f32; 2] = [-1.28, 1.32];

/// Darker bands in the stone lead from the doors to the reception. Middles, along x and z.
const BANDS: (&[f32], &[f32]) = (&[-13.5, -4.5, 4.5, 13.5], &[-36., -40.5, -45., -49.5, -54., -58.5]);
const BAND: f32 = 0.24;
/// How far east and west the stone goes in the north corridor. The slabs on its wall end there too.
const END: f32 = 12.;

/// The floor. Visitors walk on stone that has lost its polish where everybody walks. Where they
/// never come it ends, and something cheap begins.
fn paving(b: &mut Builder, s: &Block) {
    const WAYS: [(V, V); 9] = [
        // Through the lanes of the gates and to the reception, and around it on both sides.
        (V(-1., 0., -34.), V(-0.9, 0., -42.4)), (V(1., 0., -34.), V(0.4, 0., -42.4)),
        (V(-0.8, 0., -39.4), V(-4.4, 0., -46.)), (V(0.8, 0., -39.4), V(4.4, 0., -46.)),
        (V(-4.4, 0., -46.), V(-4.6, 0., -60.)), (V(4.4, 0., -46.), V(4.6, 0., -60.)),
        // To the seats, to the guards, and to the coffee.
        (V(-3., 0., -41.5), V(-12., 0., -45.5)), (V(3., 0., -41.5), V(13., 0., -45.5)),
        (V(-16., 0., -60.), V(16., 0., -60.)),
    ];
    let edges = |list: &[f32]| list.iter().flat_map(|m| [m - BAND * 0.5, m + BAND * 0.5]).collect::<Vec<_>>();
    let (mut along, mut across) = (edges(BANDS.0), edges(BANDS.1));
    along.extend([-END, -9., -4., 6., 9., END, 14.]);
    across.extend([-62., -58., -46.]);
    let on = |list: &[f32], v: f32| list.iter().any(|m| (v - m).abs() < BAND * 0.5);
    laid(b, s, 1.5, (&along, &across), &|m, p| {
        let worn = trodden(&WAYS, 1.9, p);
        let luck = chance(((m.0 / 1.5).floor() as i32 * 131 + (m.2 / 1.5).floor() as i32 * 17 + 7000) as u32);
        let inner = m.2 < -46. && m.2 > -58.;
        if inner && m.0 > 9. {
            // Small tiles in the cafe, brown from everything that was spilled.
            return Paint(MOSAIC, between(0x57534a, 0x4a463e, luck), 0.75);
        }
        if inner && m.0 < -9. {
            return tone(plain(0x3d4346, 0.66), 0.95 + 0.1 * luck);
        }
        if m.2 < -62. && m.0 < 14. {
            // Tiles for the lockers, painted concrete for whatever is stored or unloaded.
            let wash = m.0 > -4. && m.0 < 6.;
            return if wash { Paint(MOSAIC, 0x676d69, 0.7) } else { Paint(CONCRETE, 0x4e4f4b, 0.85) };
        }
        if m.2 < -58. && (m.0.abs() > END || m.2 < -62.) {
            return tone(plain(between(0x4a4b45, 0x55544b, worn), 0.6 + 0.12 * worn), 0.95 + 0.1 * luck);
        }
        if on(BANDS.0, m.0) || on(BANDS.1, m.2) {
            return Paint(MARBLE, 0x25272a, 0.62 + 0.22 * worn);
        }
        // Now and then a slab was replaced, never by the same stone.
        let stone = if luck > 0.965 { 0x5a5750 } else { between(0x45474c, 0x504e4a, worn) };
        Paint(MARBLE, stone, 0.62 + 0.3 * worn + if luck > 0.965 { 0.2 } else { 0. })
    });
}

/// Lids over sockets for the cleaners, and strips of steel where the stone ends at a door.
fn inlay(b: &mut Builder) {
    let y = FLOOR[0];
    for (x, z) in [(-7.5, -42.), (7.5, -37.5), (3., -48.)] {
        let mut k = Bench::new(b, V(x, y, z), 0.);
        k.board(V(0., 0.0015, 0.), V(0.26, 0.003, 0.26), 0., DULL);
        k.board(V(0., 0.002, 0.), V(0.236, 0.004, 0.236), 0., BLACK);
        k.board(V(0., 0.0028, 0.), V(0.23, 0.0052, 0.23), 0.0016, STEEL);
        k.board(V(0., 0.0056, 0.085), V(0.07, 0.001, 0.022), 0., BLACK);
    }
    Bench::new(b, V(13., y, -46.), 0.).board(V(0., 0.002, 0.), V(3., 0.004, 0.08), 0.0016, DULL);
    for x in [-END, END] {
        Bench::new(b, V(x, y, -59.95), 0.).board(V(0., 0.002, 0.), V(0.08, 0.004, 3.84), 0.0016, DULL);
    }
}

/// One pedestal of the turnstiles: steel with round ends, a band of dark glass with the eyes
/// that watch the lane, and a lid of black glass.
fn gate(b: &mut Builder, s: &Block) {
    // The last one has been dead for a while. Somebody has opened it and given up.
    let dead = s.p.0 > 2.;
    let (wide, tall, long) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let reach = long * 0.5 - wide * 0.5;
    let r = wide * 0.5 - 0.012;
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    // Foot, scuffed band, body and lid: each a board between two half circles.
    for (low, high, r, paint) in [
        (0., 0.014, r + 0.022, DULL),
        (0.014, 0.12, r - 0.012, RUBBER),
        (0.12, tall - 0.052, r, STEEL),
        (tall - 0.052, tall - 0.03, r - 0.014, RUBBER),
        (tall - 0.03, tall, r + 0.012, BLACK),
    ] {
        k.board(V(0., (low + high) * 0.5, 0.), V(r * 2., high - low, reach * 2.), 0.0015, paint);
        for e in [-1., 1.] {
            // Only as far inwards as the next layer leaves it open. The lid needs its middle.
            let inner = if high < tall { r - 0.06 } else { 0. };
            k.lathe(V(0., low, e * reach), &[(r, 0.), (r, high - low - 0.002), (r - 0.002, high - low), (inner, high - low)], paint, 28);
        }
    }
    // A ring at both ends where the round part is screwed on.
    for h in [0.135, tall - 0.066] {
        for e in [-1., 1.] {
            k.lathe(V(0., h, e * reach), &[(r, -0.007), (r + 0.0025, -0.005), (r + 0.0025, 0.005), (r, 0.007)], DULL, 28);
        }
    }
    let (low, high) = (0.63, tall - 0.075);
    for side in [-1., 1.] {
        // The band of glass in its frame, and behind it two rows of eyes. Most of them sleep.
        k.board(V(side * r, (low + high) * 0.5, 0.), V(0.007, high - low + 0.018, reach * 2. - 0.02), 0.002, DULL);
        k.board(V(side * (r + 0.001), (low + high) * 0.5, 0.), V(0.007, high - low, reach * 2. - 0.04), 0.0015, BLACK);
        for (i, h) in (0..16).flat_map(|i| [(i, low + 0.07), (i, high - 0.06)]) {
            let v = (i as f32 - 7.5) * (reach * 2. - 0.16) / 15.;
            if (v - 0.03).abs() < 0.05 {
                continue;
            }
            let awake = !dead && k.dice(i * 3 + (h * 50.) as i32) > 0.86;
            k.board(V(side * (r + 0.0052), h, v), V(0.002, 0.016, 0.016), 0.0008, if awake { Paint(GLOW, 0x5a1310, 1.) } else { plain(0x26292b, 0.45) });
        }
        // Doors for the technician, a hair proud of the body, each with its lock and hinges.
        for v in [-0.37, 0.37] {
            if dead && side < 0. && v > 0. {
                continue;
            }
            k.board(V(side * r, 0.375, v), V(0.005, 0.44, 0.52), 0.002, STEEL);
            k.drum(V(side * r, 0.5, v + 0.2), V(side * (r + 0.006), 0.5, v + 0.2), (0.009, 0.008), DULL, 10);
            for h in [0.22, 0.53] {
                k.board(V(side * (r + 0.001), h, v - 0.255), V(0.008, 0.05, 0.012), 0.002, DULL);
            }
            // Slots for air.
            for i in 0..5 {
                k.board(V(side * (r + 0.002), 0.205 + i as f32 * 0.018, v + 0.06), V(0.003, 0.007, 0.2), 0.0008, BLACK);
            }
        }
        // The strip of light under the lid, on the sides where a lane still works.
        let lane = s.p.0 + side * 0.85;
        if lane.abs() < 2.5 && lane < 1. {
            k.board(V(side * (r - 0.007), tall - 0.041, 0.), V(0.006, 0.009, reach * 2. - 0.06), 0.001, Paint(GLOW, 0x6f9a8a, 1.));
        }
    }
    // The wings. The glass itself is a solid of the level, because it can break.
    for side in [-1., 1.] {
        let lane = s.p.0 + side * 0.85;
        if lane.abs() > 2.5 {
            continue;
        }
        k.board(V(side * r, 0.6, 0.03), V(0.004, 0.86, 0.03), 0.001, BLACK);
        let shut = lane > 1.;
        for h in [0.3, 0.86] {
            k.board(V(side * (r + 0.022), h, 0.03), V(0.06, 0.05, 0.034), 0.004, DULL);
        }
        let yaw = if !shut { -90. } else if side > 0. { 0. } else { 180. };
        let mut t = k.part(V(side * 0.185, 0., 0.03), yaw, 0.);
        wing(&mut t, if shut { 0.61 } else { 0.58 });
    }
    // A reader at both ends, tilted towards whoever comes, and arrows in the lid.
    for e in [-1., 1.] {
        let mut t = k.part(V(0., tall, e * (reach - 0.06)), if e < 0. { 180. } else { 0. }, -14.);
        t.board(V(0., 0.012, 0.), V(0.13, 0.034, 0.17), 0.006, RUBBER);
        t.board(V(0., 0.03, 0.), V(0.112, 0.004, 0.15), 0.002, BLACK);
        if !dead {
            t.ring(V(0., 0.033, 0.01), (X, Z), 0.034, 0.0022, Paint(GLOW, 0x1f5c58, 1.));
            t.board(V(0., 0.033, -0.055), V(0.05, 0.002, 0.012), 0.001, Paint(GLOW, 0x2c7a74, 1.));
        }
        // A window in the round end says whether the lane on its right is open.
        let mut t = k.part(V(0., 0.8, e * (reach + r)), if e < 0. { 180. } else { 0. }, 0.);
        t.board(V(0., 0., -0.004), V(0.082, 0.13, 0.014), 0.004, BLACK);
        let shut = s.p.0 > 0.;
        let paint = if dead { plain(0x1a1c1d, 0.4) } else { Paint(GLOW, if shut { 0x9a1f14 } else { 0x1f9a58 }, 1.) };
        for (a, z) in if shut { &[((-0.02, -0.02), (0.02, 0.02)), ((-0.02, 0.02), (0.02, -0.02))][..] } else { &[((0., -0.03), (0., 0.03)), ((-0.018, -0.008), (0., -0.03)), ((0.018, -0.008), (0., -0.03))] } {
            let (p, q) = (V(a.0, a.1, 0.0035), V(z.0, z.1, 0.0035));
            let along = q - p;
            let across = V(-along.1, along.0, 0.).unit() * 0.0055;
            t.sheet(p - across * 0.5, along, across, paint);
        }
    }
    for i in 0..4 {
        for side in [-1., 1.] {
            let v = 0.36 - i as f32 * 0.085;
            let paint = if dead { plain(0x1c2022, 0.5) } else { Paint(GLOW, [0x0b3a22, 0x125c36, 0x1a7f4b, 0x23a562][i], 1.) };
            let mut t = k.part(V(side * 0.024, tall + 0.001, v), side * 45., 0.);
            t.board(O, V(0.07, 0.002, 0.012), 0.0008, paint);
        }
    }
    if dead {
        // Its insides: a frame, a motor, a board with relays, and the wires that were pulled out.
        k.board(V(-r + 0.004, 0.375, 0.37), V(0.004, 0.44, 0.52), 0.001, BLACK);
        k.board(V(-r - 0.002, 0.42, 0.46), V(0.02, 0.2, 0.16), 0.003, plain(0x1f3a2a, 0.7));
        k.drum(V(-r - 0.03, 0.29, 0.24), V(-r + 0.03, 0.29, 0.24), (0.05, 0.05), DULL, 18);
        for i in 0..7 {
            let (t, d) = (k.dice(i), k.dice(i + 20));
            let paint = plain([0x5c1d1a, 0x18365c, 0x1b1b1d, 0x5c4c16, 0x1b1b1d, 0x24482a, 0x46474a][i as usize], 0.8);
            k.cable(V(-r - 0.004, 0.4 + 0.1 * t, 0.4 + 0.1 * d), V(-r - 0.05 - 0.09 * d, 0.04 + 0.2 * t, 0.34 + 0.2 * t), -0.05, 0.0035, paint);
        }
        // The door it belongs to leans against the next post.
        let mut t = k.part(V(-r - 0.09, 0.002, 0.5), -90., 8.);
        t.board(V(0., 0.22, 0.), V(0.52, 0.44, 0.005), 0.002, STEEL);
        t.board(V(0.2, 0.36, 0.004), V(0.02, 0.02, 0.006), 0.002, DULL);
    }
}
/// A flat frame of steel around one pane, turning on a post. It points along `u`.
fn wing(k: &mut Bench, long: f32) {
    k.rod(V(0., 0.16, 0.), V(0., 1.43, 0.), 0.017, STEEL);
    k.lathe(V(0., 1.43, 0.), &[(0.017, 0.), (0.014, 0.006), (0., 0.008)], STEEL, 14);
    for (h, high) in [(1.411, 0.022), (0.186, 0.032)] {
        k.board(V(long * 0.5, h, 0.), V(long, high, 0.024), 0.005, STEEL);
    }
    k.board(V(long + 0.006, 0.798, 0.), V(0.014, 1.25, 0.022), 0.004, RUBBER);
    for h in [0.33, 1.27] {
        k.board(V(0.035, h, 0.), V(0.07, 0.07, 0.034), 0.006, DULL);
    }
}

/// What the light box over the gates hangs from. The rod at its loose end is bent.
fn rods(b: &mut Builder, s: &Block) {
    let mut k = Bench::new(b, V(s.p.0, s.p.1, s.p.2), 0.);
    let high = FLOOR[0] + 4.3 - s.p.1;
    for (u, foot, slip) in [(-2.465, 0.19, 0.), (-1.065, 0.19, 0.), (-0.7, 0.19, 0.), (0.7, 0.19, 0.), (1.065, 0.18, 0.), (2.44, 0.11, 0.06)] {
        k.rod(V(u, foot, 0.), V(u + slip, high, 0.), 0.006, DULL);
        k.lathe(V(u + slip, high - 0.012, 0.), &[(0.03, 0.), (0.03, 0.012)], DULL, 12);
    }
    k.cable(V(-2.3, 0.17, 0.02), V(-2.46, high, 0.05), 0.05, 0.007, RUBBER);
}

/// A block of the same stone under the bust of the founder, with a plate of bronze.
fn plinth(b: &mut Builder, s: &Block) {
    let (wide, tall) = (s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    k.board(V(0., 0.05, 0.), V(wide, 0.1, wide), 0.004, PALE);
    k.board(V(0., 0.106, 0.), V(wide - 0.05, 0.012, wide - 0.05), 0.002, BLACK);
    k.board(V(0., (0.112 + tall - 0.05) * 0.5, 0.), V(wide - 0.04, tall - 0.162, wide - 0.04), 0.005, STONE);
    k.board(V(0., tall - 0.025, 0.), V(wide, 0.05, wide), 0.006, PALE);
    k.board(V(0., 0.8, wide * 0.5 - 0.02), V(0.24, 0.1, 0.006), 0.002, BRONZE);
    for u in [-0.105, 0.105] {
        k.drum(V(u, 0.8, wide * 0.5 - 0.018), V(u, 0.8, wide * 0.5 - 0.013), (0.006, 0.005), DULL, 8);
    }
}

/// There were three machines to report to. Of the last one only the foot is left, and the
/// wires that somebody has cut.
fn stolen_kiosk(b: &mut Builder) {
    let mut k = Bench::new(b, V(10.5, FLOOR[0], -38.75), 5.);
    k.board(V(0., 0.007, 0.), V(0.46, 0.014, 0.4), 0.004, DULL);
    for u in [-0.19, 0.19] {
        for v in [-0.16, 0.16] {
            k.drum(V(u, 0.014, v), V(u, 0.023, v), (0.012, 0.011), STEEL, 6);
        }
    }
    k.board(V(0., 0.02, -0.06), V(0.3, 0.012, 0.11), 0.003, RUBBER);
    for i in 0..4 {
        let (t, d) = (k.dice(i), k.dice(i + 9));
        let end = V(-0.16 + 0.1 * i as f32, 0.05 + 0.16 * t, 0.1 * d - 0.02);
        k.cable(V(-0.03 + 0.02 * i as f32, 0.02, -0.06), end, -0.06, 0.0045, plain([0x17181a, 0x5c1d1a, 0x18365c, 0x17181a][i as usize], 0.8));
    }
}

/// The arch that looks for metal: two flat posts and a head, all with round edges.
fn arch(b: &mut Builder, s: &Block) {
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let shell = plain(0x3b4044, 0.75);
    if wide > 0.5 {
        k.board(V(0., tall * 0.5, 0.), V(wide, tall, deep), 0.03, shell);
        for f in [-1., 1.] {
            let mut t = k.part(V(0., tall * 0.5, f * deep * 0.5), if f < 0. { 180. } else { 0. }, 0.);
            t.board(V(0., 0., 0.002), V(0.62, 0.13, 0.006), 0.003, BLACK);
            // How much metal: a row of small lamps, green to red.
            for i in 0..12 {
                let on = i < 3;
                let paint = match i {
                    0..=5 if on => Paint(GLOW, 0x1f9a50, 1.),
                    0..=5 => plain(0x10271a, 0.5),
                    6..=8 => plain(0x2b260f, 0.5),
                    _ => plain(0x2c1210, 0.5),
                };
                t.board(V(-0.1 + i as f32 * 0.028, 0.01, 0.006), V(0.02, 0.03, 0.004), 0.001, paint);
            }
            t.board(V(-0.22, 0.01, 0.006), V(0.07, 0.05, 0.004), 0.001, Paint(GLOW, 0x1a7f4b, 1.));
        }
        // The mains lead goes up into the ceiling, taped to a duct on its way.
        k.cable(V(-0.4, tall, 0.1), V(-0.52, tall + 0.9, 0.3), 0.06, 0.006, RUBBER);
        return;
    }
    k.board(V(0., 0.008, 0.), V(wide + 0.05, 0.016, deep + 0.06), 0.003, DULL);
    k.board(V(0., (tall + 0.02) * 0.5, 0.), V(wide, tall - 0.02, deep), 0.028, shell);
    // Kicked by everybody who came through, so there is a strip of steel.
    k.board(V(0., 0.14, 0.), V(wide + 0.006, 0.2, deep - 0.07), 0.003, STEEL);
    // The sensors: a seam down the middle of the inner side, and a row of small windows.
    let inner = if s.p.0 < -4.95 { 1. } else { -1. };
    for v in [-0.17, 0.17] {
        k.board(V(inner * wide * 0.5, 1.16, v), V(0.003, 1.72, 0.012), 0.001, RUBBER);
    }
    for i in 0..8 {
        k.board(V(inner * wide * 0.5, 0.42 + i as f32 * 0.21, 0.), V(0.004, 0.05, 0.022), 0.0015, if i == 5 { Paint(GLOW, 0x7a1d16, 1.) } else { BLACK });
    }
}

/// The machine that looks into bags: a housing with a tunnel, a hood at each end, curtains of
/// lead rubber in it.
fn scanner(b: &mut Builder, s: &Block) {
    let (wide, tall, long) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let shell = plain(0x77766c, 0.75);
    let dark = plain(0x24282b, 0.9);
    // It stands on castors.
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            let (x, z) = (u * (wide * 0.5 - 0.1), v * (long * 0.5 - 0.12));
            k.drum(V(x - 0.018, 0.045, z), V(x + 0.018, 0.045, z), (0.045, 0.045), RUBBER, 16);
            k.board(V(x, 0.075, z), V(0.05, 0.05, 0.06), 0.006, DULL);
        }
    }
    // The base: three doors on each side, each with a lock, and the ribs of a fan.
    k.board(V(0., 0.34, 0.), V(wide - 0.06, 0.46, long - 0.06), 0.012, dark);
    for side in [-1., 1.] {
        for i in 0..3 {
            let v = (i as f32 - 1.) * (long - 0.1) / 3.;
            k.board(V(side * (wide * 0.5 - 0.028), 0.34, v), V(0.012, 0.42, (long - 0.1) / 3. - 0.012), 0.003, shell);
            k.drum(V(side * (wide * 0.5 - 0.024), 0.5, v + 0.17), V(side * (wide * 0.5 - 0.014), 0.5, v + 0.17), (0.01, 0.009), DULL, 10);
        }
        for i in 0..9 {
            k.board(V(side * (wide * 0.5 - 0.022), 0.2 + i as f32 * 0.024, 0.5), V(0.008, 0.011, 0.34), 0.002, BLACK);
        }
    }
    // The housing around the tunnel: two cheeks, a floor and a roof, with a gap all around.
    let (hole, low, high) = (0.6, 0.72, 1.12);
    let cheek = (wide - hole) * 0.5;
    k.board(V(0., 0.58, 0.), V(wide - 0.04, 0.03, long - 0.04), 0.002, BLACK);
    for side in [-1., 1.] {
        k.board(V(side * (hole + cheek) * 0.5, (0.6 + tall) * 0.5, 0.), V(cheek, tall - 0.6, long - 0.24), 0.02, shell);
        k.board(V(side * (wide * 0.5 - 0.001), 0.78, 0.), V(0.006, 0.09, long - 0.3), 0.002, plain(0x1f3440, 0.7));
        k.board(V(side * (wide * 0.5 - 0.001), 1., 0.18), V(0.005, 0.26, 0.005), 0.001, BLACK);
    }
    k.board(V(0., (0.6 + low) * 0.5, 0.), V(hole + 0.03, low - 0.6, long - 0.02), 0.006, dark);
    k.board(V(0., (high + tall) * 0.5, 0.), V(hole + 0.06, tall - high, long - 0.244), 0.02, shell);
    // Darkness inside, and in front of it the strips of lead rubber.
    k.board(V(0., (low + high) * 0.5, 0.), V(hole + 0.01, high - low, long - 0.34), 0.002, BLACK);
    for f in [-1., 1.] {
        // The hood: a collar that is lower than the housing, with a yellow edge.
        for side in [-1., 1.] {
            k.board(V(side * (hole * 0.5 + 0.03), (low + high) * 0.5 + 0.01, f * (long * 0.5 - 0.06)), V(0.05, high - low + 0.05, 0.13), 0.01, dark);
        }
        k.board(V(0., high + 0.03, f * (long * 0.5 - 0.06)), V(hole + 0.11, 0.05, 0.13), 0.01, dark);
        k.board(V(0., high + 0.03, f * (long * 0.5 + 0.004)), V(hole + 0.05, 0.018, 0.004), 0.001, plain(0x8a6a1c, 0.8));
        for i in 0..7 {
            let u = (i as f32 - 3.) * hole / 7.;
            let lean = (k.dice(i * 3 + f as i32) - 0.5) * 11.;
            let mut t = k.part(V(u, high, f * (long * 0.5 - 0.075 - 0.012 * (i % 2) as f32)), 0., lean);
            t.board(V(0., -0.19, 0.), V(hole / 7. + 0.008, 0.38, 0.004), 0.0015, RUBBER);
        }
        // The belt comes out below them.
        k.board(V(0., low + 0.012, f * (long * 0.5 - 0.1)), V(hole - 0.08, 0.018, 0.24), 0.006, RUBBER);
    }
    // The side of the operator: a slanted panel with keys, and a stop button.
    let mut t = k.part(V(wide * 0.5 - 0.02, tall, -0.2), 90., 0.);
    t.board(V(0., 0.018, -0.15), V(0.5, 0.036, 0.22), 0.008, dark);
    for i in 0..18 {
        let (u, v) = ((i % 6) as f32 * 0.036 - 0.2, (i / 6) as f32 * 0.036 - 0.19);
        t.board(V(u, 0.04, v), V(0.027, 0.012, 0.027), 0.004, plain([0x7d7f7c, 0x7d7f7c, 0x6b3a22, 0x2d4f36][(i * 7 % 4) as usize], 0.7));
    }
    t.lathe(V(0.17, 0.036, -0.15), &[(0.034, 0.), (0.034, 0.012), (0.014, 0.014), (0.014, 0.026), (0.024, 0.03), (0.024, 0.042), (0.016, 0.048), (0., 0.048)], plain(0x7c1512, 0.6), 20);
    // An amber lamp that turned while the tube was on.
    k.lathe(V(-0.3, tall, -0.6), &[(0.05, 0.), (0.05, 0.02), (0.042, 0.022), (0.042, 0.1), (0.03, 0.118), (0., 0.122)], plain(0x6b3c0c, 0.35), 20);
    // Mains lead to the socket in the floor.
    k.cable(V(-wide * 0.5 + 0.03, 0.2, 0.5), V(-wide * 0.5 - 0.35, 0.012, 0.75), 0.02, 0.007, RUBBER);
    k.board(V(-wide * 0.5 - 0.42, 0.008, 0.8), V(0.16, 0.016, 0.16), 0.003, BRONZE);
}

/// The tables before and behind it, with rollers, and the trays for keys and belts.
fn rollers(b: &mut Builder, s: &Block) {
    let (wide, tall, long) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    for u in [-1., 1.] {
        k.board(V(u * (wide * 0.5 - 0.02), tall - 0.045, 0.), V(0.04, 0.09, long), 0.004, DULL);
        for v in [-1., 1.] {
            k.board(V(u * (wide * 0.5 - 0.03), (tall - 0.09) * 0.5, v * (long * 0.5 - 0.07)), V(0.045, tall - 0.09, 0.045), 0.004, HOUSING);
            k.lathe(V(u * (wide * 0.5 - 0.03), 0., v * (long * 0.5 - 0.07)), &[(0.034, 0.), (0.034, 0.012), (0.012, 0.02), (0.012, 0.04)], RUBBER, 14);
        }
        k.board(V(u * (wide * 0.5 - 0.03), 0.2, 0.), V(0.025, 0.035, long - 0.14), 0.003, HOUSING);
    }
    let n = (long / 0.075) as i32;
    for i in 0..n {
        let v = (i as f32 + 0.5) / n as f32 * long - long * 0.5;
        k.drum(V(-wide * 0.5 + 0.03, tall - 0.03, v), V(wide * 0.5 - 0.03, tall - 0.03, v), (0.026, 0.026), STEEL, 14);
    }
    // Trays: a stack of them where one arrives, a single one at the other end.
    let first = s.p.2 > -37.;
    let grey = plain(0x34383a, 0.9);
    for i in 0..if first { 4 } else { 1 } {
        let turn = (k.dice(i + 3) - 0.5) * 9. + if first { 0. } else { 14. };
        let mut t = k.part(V(0., tall + i as f32 * 0.032, if first { 0.18 } else { 0.02 }), turn, 0.);
        t.board(V(0., 0.006, 0.), V(0.4, 0.008, 0.3), 0.003, grey);
        for e in [-1., 1.] {
            t.board(V(e * 0.205, 0.05, 0.), V(0.008, 0.09, 0.32), 0.0035, grey);
            t.board(V(0., 0.05, e * 0.155), V(0.41, 0.09, 0.008), 0.0035, grey);
            t.board(V(e * 0.213, 0.093, 0.), V(0.026, 0.008, 0.336), 0.0035, grey);
            t.board(V(0., 0.093, e * 0.163), V(0.43, 0.008, 0.026), 0.0035, grey);
        }
        if !first {
            // Somebody's belt was never fetched.
            t.ring(V(-0.06, 0.018, 0.02), (X, Z), 0.05, 0.009, plain(0x2a1a10, 0.8));
            t.board(V(0.07, 0.016, -0.03), V(0.05, 0.01, 0.034), 0.002, BRONZE);
        }
    }
}

/// The reception. The high part is what visitors see: slabs of stone on a dark plinth under a
/// polished shelf. The low part is where somebody works.
fn reception(b: &mut Builder, s: &Block) {
    let (tall, size) = (s.h.1 * 2., s.h * 2.);
    let foot = s.p - Y * s.h.1;
    let dark = plain(0x1b1d1f, 0.9);
    if tall < 0.9 {
        let mut k = Bench::new(b, foot, 180.);
        let (long, deep) = (size.0, size.2);
        k.board(V(0., tall - 0.016, 0.), V(long, 0.032, deep), 0.005, Paint(WOOD, 0x3b2f27, 0.6));
        for u in [-2.2, -1.05, 1.05, 2.2] {
            // Four drawers each, one of them never quite shut.
            k.board(V(u, (tall - 0.032) * 0.5, -0.02), V(0.44, tall - 0.034, deep - 0.08), 0.004, dark);
            for i in 0..4 {
                let out = if k.dice(i + (u * 10.) as i32) > 0.82 { 0.05 } else { 0. };
                let h = 0.12 + i as f32 * 0.165;
                k.board(V(u, h, deep * 0.5 - 0.055 + out), V(0.42, 0.156, 0.018), 0.003, plain(0x2a2d30, 0.8));
                k.board(V(u, h + 0.045, deep * 0.5 - 0.042 + out), V(0.13, 0.012, 0.012), 0.004, DULL);
            }
        }
        return;
    }
    // Turned so that the front looks at the visitors: south, or out to the sides.
    let turn = if size.0 > size.2 { 0. } else { 90. * s.p.0.signum() };
    let (long, deep) = (size.0.max(size.2), size.0.min(size.2));
    let mut k = Bench::new(b, foot, turn);
    k.board(V(0., 0.05, -0.03), V(long - 0.04, 0.1, deep - 0.1), 0.003, BLACK);
    k.board(V(0., (0.1 + tall - 0.09) * 0.5, -0.018), V(long - 0.004, tall - 0.19, deep - 0.04), 0.004, dark);
    if long > 3. {
        // The ends of the front are closed with the same wood.
        for e in [-1., 1.] {
            k.board(V(e * (long * 0.5 - 0.004), (tall + 0.02) * 0.5, 0.), V(0.012, tall - 0.18, deep - 0.01), 0.003, WALNUT);
        }
    }
    // Staves of walnut, each a finger away from the next. Two are missing where luggage hits them.
    let n = (long / 0.052).round();
    let staves = tall - 0.21;
    for i in 0..n as i32 {
        if k.dice(i * 5 + 1) > 0.975 {
            continue;
        }
        let u = (i as f32 + 0.5) / n * long - long * 0.5;
        k.board(V(u, 0.1 + staves * 0.5, deep * 0.5 - 0.014), V(0.038, staves, 0.028), 0.004, WALNUT);
    }
    k.board(V(0., 0.05, deep * 0.5 - 0.055), V(long - 0.06, 0.1, 0.01), 0.001, DULL);
    // A strip of bronze below the shelf. The light sits behind it, see plan_lobby.rs.
    k.board(V(0., tall - 0.072, deep * 0.5 - 0.03), V(long - 0.02, 0.05, 0.02), 0.003, BRONZE);
    k.board(V(0., tall - 0.02, 0.012), V(long + 0.03, 0.04, deep + 0.05), 0.007, Paint(MARBLE, 0x2b2d30, 0.22));
    // Two bars of light on the side of the staff, for their hands and their keys.
    if long > 3. {
        for u in LIGHT_BARS {
            k.board(V(u, tall - 0.056, -deep * 0.5 - 0.02), V(1.24, 0.032, 0.045), 0.004, DULL);
            k.board(V(u, tall - 0.074, -deep * 0.5 - 0.022), V(1.18, 0.006, 0.026), 0., Paint(GLOW, 0xc79a66, 1.));
            k.cable(V(u + 0.6, tall - 0.055, -deep * 0.5 - 0.01), V(u + 0.78, tall - 0.34, -deep * 0.5 + 0.004), 0.03, 0.003, RUBBER);
        }
    }
}

/// A column: stone all around, a shoe of steel, and a gap where each course ends.
fn column(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.slab(low, high, Paint(MARBLE, STONE.1, 0.5));
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let (w, d) = (s.h.0 * 2., s.h.2 * 2.);
    k.board(V(0., 0.11, 0.), V(w + 0.02, 0.22, d + 0.02), 0.004, STEEL);
    k.board(V(0., 0.006, 0.), V(w + 0.05, 0.012, d + 0.05), 0.003, DULL);
    for h in [1.2, 2.7] {
        k.board(V(0., h, 0.), V(w + 0.004, 0.012, d + 0.004), 0.001, BLACK);
    }
    // Corners of steel up to the height of a trolley.
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            k.board(V(u * (w * 0.5 - 0.016), 0.71, v * d * 0.5), V(0.04, 0.96, 0.006), 0.002, DULL);
            k.board(V(u * w * 0.5, 0.71, v * (d * 0.5 - 0.016)), V(0.006, 0.96, 0.04), 0.002, DULL);
        }
    }
}

/// Stone in front of a wall, cut into slabs of a metre and a half that never came from the same
/// block. One is missing.
fn slabs(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let along = if s.h.0 > s.h.2 { X } else { Z };
    let out = if along == X { if s.p.2 > -35. { Z * -1. } else { Z } } else { X * -s.p.0.signum() };
    let out = if along == Z && s.p.0.abs() < 9.1 { out * -1. } else { out };
    let (from, to) = (low.dot(along), high.dot(along));
    let face = s.p.dot(out) + s.h.dot(out).abs();
    let cuts = |a: f32, b: f32| {
        let mut out = vec![a];
        let mut at = (a / 1.5).floor() * 1.5 + 1.5;
        while at < b - 0.02 {
            if at > a + 0.02 {
                out.push(at);
            }
            at += 1.5;
        }
        out.push(b);
        out
    };
    b.solids_for_light.push(bake::Solid::new(low, high, STONE));
    let (columns, rows) = (cuts(from, to), cuts(low.1, high.1));
    for c in columns.windows(2) {
        for r in rows.windows(2) {
            let (u, h) = ((c[0] + c[1]) * 0.5, (r[0] + r[1]) * 0.5);
            let (wide, tall) = (c[1] - c[0] - 0.005, r[1] - r[0] - 0.005);
            if wide < 0.01 || tall < 0.01 {
                continue;
            }
            let base = r[0] < FLOOR[0] + 0.01;
            let mid = along * u + Y * h + out * (face * 1. - 0.012);
            let foot = V(if along == X { u } else { mid.0 }, r[0], if along == X { mid.2 } else { u });
            let turn = out.0.atan2(out.2).to_degrees();
            let mut k = Bench::new(b, foot, turn);
            // Slabs from different blocks differ in tone.
            let t = 0.86 + 0.26 * k.dice(3);
            let tone = |c: u32| {
                let f = |s: u32| (((c >> s & 255) as f32 * t) as u32).min(255) << s;
                f(16) | f(8) | f(0)
            };
            let skirt = if base { 0.13 } else { 0. };
            k.board(V(0., (tall + skirt) * 0.5, 0.), V(wide, tall - skirt, 0.024), 0.0025, Paint(MARBLE, tone(STONE.1), STONE.2));
            if base {
                k.board(V(0., 0.064, 0.004), V(wide + 0.004, 0.126, 0.018), 0.002, DULL);
            }
        }
    }
}

/// Tiles on the lower part of a wall, under a ledge of wood that has seen many elbows.
fn wainscot(b: &mut Builder, s: &Block) {
    let (tall, thick) = (s.h.1 * 2., s.h.0.min(s.h.2) * 2.);
    let turn = if s.h.0 > s.h.2 { if s.p.2 > -52. { 180. } else { 0. } } else if s.p.0 > 13. { -90. } else { 90. };
    let long = s.h.0.max(s.h.2) * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, turn);
    k.board(V(0., tall * 0.5, 0.), V(long, tall, thick), 0.001, Paint(TILES, 0x434d42, 3.42));
    if s.p.1 + s.h.1 > FLOOR[0] + 1.45 {
        k.board(V(0., tall - 0.014, 0.016), V(long, 0.03, thick + 0.034), 0.006, WALNUT);
        k.board(V(0., tall - 0.055, 0.004), V(long, 0.05, thick + 0.004), 0.002, WALNUT);
    }
    if s.p.1 - s.h.1 < FLOOR[0] + 0.02 {
        k.board(V(0., 0.055, 0.005), V(long, 0.11, thick + 0.008), 0.003, DULL);
    }
}

/// The landing around the core: a frame of steel on struts. Its light sits in a channel, a
/// strip of short pieces between clips, and some of the pieces are dead.
fn landing(b: &mut Builder) {
    let mut k = Bench::new(b, V(0., 3.2, -52.), 0.);
    let dark = metal(0x23282c, 0.7);
    for side in 0..4 {
        let mut t = k.part(O, side as f32 * 90., 0.);
        t.board(V(0., -0.02, 2.215), V(4.47, 0.06, 0.03), 0.004, DULL);
        t.board(V(0., -0.1, 2.23), V(4.52, 0.026, 0.09), 0.004, dark);
        t.board(V(0., -0.208, 2.225), V(4.5, 0.036, 0.075), 0.004, dark);
        t.board(V(0., -0.275, 2.215), V(4.47, 0.09, 0.03), 0.004, DULL);
        for i in 0..9 {
            t.board(V((i as f32 - 4.) * 0.555, -0.15, 2.238), V(0.045, 0.09, 0.05), 0.004, dark);
        }
        for i in 0..8 {
            if t.dice(i * 5 + side * 31) > 0.72 {
                t.board(V((i as f32 - 3.5) * 0.555, -0.15, 2.232), V(0.5, 0.056, 0.024), 0.004, plain(0x30393a, 0.5));
            }
        }
        // Joists below, a strut from the core to each, and one to every corner.
        t.board(V(0., -0.35, 1.4), V(0.07, 0.1, 1.55), 0.004, DULL);
        t.rod(V(0., -1.02, 0.66), V(0., -0.4, 1.7), 0.024, DULL);
        t.board(V(0., -1.02, 0.665), V(0.14, 0.2, 0.03), 0.006, dark);
        for u in [-1.1, 1.1] {
            t.board(V(u, -0.335, 1.42), V(0.05, 0.07, 1.5), 0.004, dark);
        }
        let mut t = k.part(O, side as f32 * 90. + 45., 0.);
        t.board(V(0., -0.35, 1.8), V(0.07, 0.1, 2.3), 0.004, DULL);
    }
    k.ring(V(0., -1.02, 0.), (X, Z), 0.665, 0.03, DULL);
}

/// A shelf behind the counter of the cafe: cups in rows, and what goes into them.
fn cups(b: &mut Builder) {
    let mut k = Bench::new(b, V(17.82, FLOOR[0] + 1.62, -55.75), -90.);
    for h in [0., 0.27] {
        k.board(V(0., h, 0.09), V(1.9, 0.022, 0.18), 0.004, WALNUT);
        for u in [-0.8, 0., 0.8] {
            k.board(V(u, h - 0.05, 0.07), V(0.02, 0.09, 0.12), 0.003, BRONZE);
        }
    }
    for i in 0..13 {
        let (d, u) = (k.dice(i), -0.86 + i as f32 * 0.098);
        if d > 0.88 {
            continue;
        }
        let china = plain([0x8d877a, 0x7a7468, 0x5a2f28, 0x8d877a][(d * 40.) as usize % 4], 0.3);
        k.lathe(V(u, 0.011, 0.07 + 0.05 * d), &[(0.022, 0.), (0.03, 0.012), (0.036, 0.05), (0.038, 0.082), (0.035, 0.082), (0.032, 0.05), (0., 0.02)], china, 14);
    }
    for i in 0..9 {
        let (d, u) = (k.dice(i + 40), -0.84 + i as f32 * 0.2);
        let glass = plain([0x1d2f1e, 0x3a2412, 0x2a2c2e, 0x4a3418][(d * 17.) as usize % 4], 0.25);
        let (r, tall) = (0.034 + 0.012 * d, 0.17 + 0.07 * k.dice(i + 60));
        k.lathe(V(u + 0.05 * d, 0.281, 0.08), &[(r - 0.004, 0.), (r, 0.006), (r, tall * 0.62), (0.013, tall * 0.8), (0.013, tall), (0.016, tall + 0.002), (0.016, tall + 0.016), (0., tall + 0.018)], glass, 14);
    }
}

/// Two posts and the belt between them that tells a queue where to stand.
fn belt(b: &mut Builder, s: &Block) {
    let long = s.h.0.max(s.h.2) * 2.;
    let mut k = Bench::new(b, s.p - Y * s.h.1, if s.h.0 > s.h.2 { 0. } else { 90. });
    for e in [-1., 1.] {
        post(&mut k, V(e * long * 0.5, 0., 0.));
    }
    strap(&mut k, V(-long * 0.5, 0.88, 0.), V(long * 0.5, 0.88, 0.), 0.05);
}
fn post(k: &mut Bench, at: V) {
    k.lathe(at, &[(0.165, 0.), (0.17, 0.008), (0.16, 0.02), (0.05, 0.034), (0.034, 0.045), (0.026, 0.05), (0.026, 0.84), (0.032, 0.845), (0.032, 0.925), (0.028, 0.935), (0., 0.938)], STEEL, 22);
}
fn strap(k: &mut Bench, a: V, z: V, sag: f32) {
    const N: i32 = 8;
    let at = |i: i32| {
        let t = i as f32 / N as f32;
        a.mix(z, t) - Y * (sag * 4. * t * (1. - t))
    };
    for i in 0..N {
        k.sheet(at(i) - Y * 0.024, at(i + 1) - at(i), Y * 0.048, plain(0x2a1216, 1.));
    }
}
/// Steel posts with a rail and thin rods, bolted to the floor on both sides of the gates.
fn barrier(b: &mut Builder, s: &Block) {
    let (long, tall) = (s.h.0.max(s.h.2) * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, if s.h.0 > s.h.2 { 0. } else { 90. });
    let n = (long / 1.1).ceil();
    for i in 0..=n as i32 {
        let u = (i as f32 / n - 0.5) * (long - 0.05);
        k.lathe(V(u, 0., 0.), &[(0.055, 0.), (0.055, 0.008), (0.024, 0.012), (0.021, 0.02), (0.021, tall - 0.03)], STEEL, 18);
        for a in [-1., 1.] {
            k.drum(V(u + a * 0.038, 0.008, 0.), V(u + a * 0.038, 0.014, 0.), (0.007, 0.006), DULL, 6);
        }
    }
    k.rod(V(-long * 0.5, tall - 0.02, 0.), V(long * 0.5, tall - 0.02, 0.), 0.024, STEEL);
    for i in 0..5 {
        k.rod(V(-long * 0.5, 0.16 + i as f32 * 0.16, 0.), V(long * 0.5, 0.16 + i as f32 * 0.16, 0.), 0.006, STEEL);
    }
}
/// The belt that came after the last post has lost its other end. It hangs from the head of the
/// post, twists once and lies on the floor where people come in, folded over by somebody's foot.
fn loose_belt(b: &mut Builder) {
    let mut k = Bench::new(b, V(-3.3, FLOOR[0], -41.5), 0.);
    // Middle of the cloth, and the direction across it: upright where it leaves the post.
    let mut line: Vec<(V, V)> = Vec::new();
    for i in 0..=6 {
        let a = i as f32 / 6. * std::f32::consts::FRAC_PI_2;
        line.push((V(-0.032 - 0.07 * a.sin(), 0.88 - 0.07 * (1. - a.cos()), 0.), V(0., a.cos(), a.sin())));
    }
    for i in 1..=8 {
        let t = i as f32 / 8.;
        line.push((V(-0.102 - 0.035 * (t * 3.).sin(), 0.81 - 0.78 * t, 0.03 * t * t), Z));
    }
    // On the floor it goes south in low waves.
    let lie = |line: &mut Vec<(V, V)>, from: V, way: V, long: f32, high: f32, seed: f32| {
        let n = (long / 0.07).ceil() as i32;
        let across = V(-way.2, 0., way.0);
        for i in 1..=n {
            let u = long * i as f32 / n as f32;
            let wave = 0.009 * (1. - (u * 23. + seed).cos()) * (1. - u / long);
            line.push((from + way * u + across * (0.03 * (u * 5. + seed).sin()) + Y * (high + wave), across));
        }
    };
    let foot = V(-0.11, 0., 0.035);
    let (one, two) = (V(-0.5, 0., 0.87).unit(), V(0.83, 0., 0.56).unit());
    lie(&mut line, foot, one, 0.72, 0.003, 0.4);
    let cloth = plain(0x2a1216, 1.);
    let lay = |k: &mut Bench, line: &[(V, V)]| {
        for w in line.windows(2) {
            k.sheet(w[0].0 - w[0].1 * 0.024, w[1].0 - w[0].0, w[0].1 * 0.048, cloth);
        }
    };
    lay(&mut k, &line);
    // The fold: the rest of it lies on top and goes another way.
    let bend = line.last().unwrap().0 - Y * 0.003;
    let mut rest = vec![(bend + Y * 0.006 - two * 0.024, V(-two.2, 0., two.0))];
    lie(&mut rest, bend - two * 0.024, two, 0.52, 0.004, 2.);
    lay(&mut k, &rest);
    let tip = rest.last().unwrap().0;
    let yaw = two.0.atan2(two.2).to_degrees();
    k.part(tip + two * 0.008 + Y * 0.004, yaw, 0.).board(O, V(0.056, 0.012, 0.018), 0.003, DULL);
}

/// A trough of folded steel for plants, with a dark gap where it meets the floor.
pub(super) fn trough(b: &mut Builder, s: &Block) {
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    k.board(V(0., 0.03, 0.), V(wide - 0.12, 0.06, deep - 0.12), 0.002, BLACK);
    let shell = metal(0x3f3a34, 0.7);
    for e in [-1., 1.] {
        k.board(V(0., 0.05 + (tall - 0.05) * 0.5, e * (deep * 0.5 - 0.015)), V(wide, tall - 0.05, 0.03), 0.006, shell);
        k.board(V(e * (wide * 0.5 - 0.015), 0.05 + (tall - 0.05) * 0.5, 0.), V(0.03, tall - 0.05, deep - 0.05), 0.006, shell);
        // The rim is folded inwards.
        k.board(V(0., tall - 0.008, e * (deep * 0.5 - 0.045)), V(wide - 0.02, 0.012, 0.08), 0.004, shell);
        k.board(V(e * (wide * 0.5 - 0.045), tall - 0.008, 0.), V(0.08, 0.012, deep - 0.02), 0.004, shell);
    }
    k.board(V(0., tall - 0.1, 0.), V(wide - 0.05, 0.06, deep - 0.05), 0.01, Paint(CARPET, 0x231a12, 4.));
}

/// Four seats of pressed steel on one beam, as in every waiting room where nobody shall sleep.
fn row(b: &mut Builder, s: &Block) {
    let (long, tall) = (s.h.0 * 2., s.h.1 * 2.);
    // They look north, at the board with the numbers.
    let mut k = Bench::new(b, s.p - Y * s.h.1, 180.);
    let frame = metal(0x2c3034, 0.7);
    k.board(V(0., tall - 0.12, -0.02), V(long - 0.1, 0.06, 0.08), 0.008, frame);
    for e in [-1., 1.] {
        let u = e * (long * 0.5 - 0.36);
        k.board(V(u, (tall - 0.12) * 0.5, -0.02), V(0.05, tall - 0.14, 0.06), 0.008, frame);
        k.board(V(u, 0.02, 0.), V(0.05, 0.04, 0.56), 0.012, frame);
        for v in [-0.25, 0.25] {
            k.drum(V(u, 0., v), V(u, 0.012, v), (0.022, 0.018), RUBBER, 12);
        }
    }
    let n = 4;
    let each = long / n as f32;
    for i in 0..n {
        let u = (i as f32 - 1.5) * each;
        // A shell: the seat, the bend, the back, each a plate of its own.
        let sheet = metal(if i == 2 { 0x596066 } else { 0x4a5157 }, 0.55);
        for (at, pitch, size) in [
            (V(u, tall - 0.035, 0.05), 5., V(0.5, 0.014, 0.4)),
            (V(u, tall - 0.022, 0.245), -28., V(0.5, 0.014, 0.05)),
            (V(u, tall + 0.0, -0.16), 48., V(0.5, 0.014, 0.09)),
        ] {
            let mut t = k.part(at, 0., pitch);
            t.board(O, size, 0.006, sheet);
        }
        let mut t = k.part(V(u, tall + 0.03, -0.19), 0., 13.);
        t.board(V(0., 0.19, 0.), V(0.5, 0.4, 0.014), 0.006, sheet);
        // Holes in the back, in rows.
        for a in 0..5 {
            for c in 0..5 {
                t.board(V((a as f32 - 2.) * 0.075, 0.09 + c as f32 * 0.052, 0.0075), V(0.03, 0.012, 0.0015), 0.0005, BLACK);
            }
        }
        if i > 0 {
            // An arm rest between two seats, so that nobody lies down.
            let x = u - each * 0.5;
            k.board(V(x, tall + 0.09, 0.02), V(0.03, 0.2, 0.035), 0.008, frame);
            k.board(V(x, tall + 0.2, 0.03), V(0.045, 0.025, 0.3), 0.01, RUBBER);
        }
    }
}

/// The low table between the sofas: a slab of black glass on a frame of flat steel.
pub(super) fn low_table(b: &mut Builder, s: &Block) {
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    k.board(V(0., tall - 0.008, 0.), V(wide, 0.016, deep), 0.004, BLACK);
    for e in [-1., 1.] {
        let u = e * (wide * 0.5 - 0.12);
        for v in [-1., 1.] {
            k.board(V(u, (tall - 0.016) * 0.5, v * (deep * 0.5 - 0.05)), V(0.05, tall - 0.018, 0.012), 0.003, STEEL);
        }
        k.board(V(u, tall - 0.024, 0.), V(0.05, 0.012, deep - 0.08), 0.003, STEEL);
        k.board(V(u, 0.008, 0.), V(0.05, 0.014, deep - 0.08), 0.003, STEEL);
    }
    k.board(V(0., 0.12, 0.), V(wide - 0.28, 0.012, deep - 0.14), 0.003, BLACK);
}

/// A bench by the core. Two are slabs of stone on blocks of the same stone, polished by those
/// who sat there. The stone of the two others broke, and boards had to do: on steel, with
/// rails across them, so that nobody lies down.
fn stone_bench(b: &mut Builder, s: &Block) {
    let along = s.h.0 > s.h.2;
    let (long, tall, deep) = (s.h.0.max(s.h.2) * 2., s.h.1 * 2., s.h.0.min(s.h.2) * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, if along { 0. } else { 90. });
    let block = Paint(MARBLE, 0x45413c, 0.5);
    let under = if along { 0.075 } else { 0.1 };
    for e in [-1., 1.] {
        k.board(V(e * (long * 0.5 - 0.32), (tall - under) * 0.5, 0.), V(0.3, tall - under, deep - 0.12), 0.006, block);
        k.board(V(e * (long * 0.5 - 0.32), 0.01, 0.), V(0.32, 0.02, deep - 0.1), 0.002, BLACK);
    }
    if !along {
        k.board(V(0., tall - 0.05, 0.), V(long, 0.1, deep), 0.012, PALE);
        // Where the slab was lifted in, and where every cleaner's trolley hits it.
        k.board(V(long * 0.5 - 0.03, tall - 0.012, deep * 0.5 - 0.035), V(0.066, 0.03, 0.076), 0.012, block);
        return;
    }
    let steel = metal(0x23272a, 0.65);
    for e in [-1., 1.] {
        k.board(V(0., tall - 0.055, e * (deep * 0.5 - 0.1)), V(long - 0.1, 0.034, 0.04), 0.003, steel);
    }
    const SLATS: i32 = 5;
    let wide = (deep - 0.014 * (SLATS - 1) as f32) / SLATS as f32;
    for i in 0..SLATS {
        // The one that is missing has been missing since the autumn.
        if i == 1 && s.p.2 < -52. {
            continue;
        }
        let z = (i as f32 - (SLATS - 1) as f32 * 0.5) * (wide + 0.014);
        let off = (k.dice(i * 3) - 0.5) * 0.012;
        let tint = between(0x33271c, 0x4a3b2c, k.dice(i * 7 + 1));
        k.board(V(off, tall - 0.019, z), V(long, 0.038, wide), 0.005, Paint(WOOD, tint, 3.7));
        for e in [-1., 1.] {
            let x = e * (long * 0.5 - 0.32);
            k.drum(V(x, tall - 0.002, z), V(x, tall + 0.0015, z), (0.009, 0.009), DULL, 8);
        }
    }
    for x in [-0.42, 0.42] {
        let reach = deep * 0.5 - 0.05;
        k.cable(V(x, tall - 0.01, -reach), V(x, tall + 0.16, -reach + 0.03), 0., 0.013, DULL);
        k.cable(V(x, tall + 0.16, -reach + 0.03), V(x, tall + 0.16, reach - 0.03), -0.012, 0.013, DULL);
        k.cable(V(x, tall + 0.16, reach - 0.03), V(x, tall - 0.01, reach), 0., 0.013, DULL);
    }
}

/// A desk to stand at: a slanted board, a shelf below it, pens on chains.
fn lectern(b: &mut Builder, s: &Block) {
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    for u in [-1., 1.] {
        k.board(V(u * (wide * 0.5 - 0.02), (tall - 0.03) * 0.5, -0.02), V(0.035, tall - 0.03, deep - 0.08), 0.004, WALNUT);
    }
    k.board(V(0., tall - 0.015, 0.), V(wide, 0.03, deep), 0.006, PALE);
    k.board(V(0., tall - 0.26, -0.02), V(wide - 0.05, 0.02, deep - 0.1), 0.003, WALNUT);
    k.board(V(0., (tall - 0.3) * 0.5 + 0.02, -deep * 0.5 + 0.03), V(wide - 0.05, tall - 0.3, 0.014), 0.002, WALNUT);
    for (i, u) in [-0.36_f32, 0.05].into_iter().enumerate() {
        k.lathe(V(u, tall, 0.13), &[(0.016, 0.), (0.016, 0.006), (0.006, 0.012), (0.006, 0.02)], DULL, 12);
        // One pen is gone. Its chain hangs down over the edge.
        if i == 0 {
            k.cable(V(u, tall + 0.014, 0.13), V(u + 0.13, tall + 0.004, 0.17), -0.004, 0.0016, STEEL);
            k.rod(V(u + 0.13, tall + 0.005, 0.17), V(u + 0.25, tall + 0.005, 0.12), 0.004, BLACK);
        } else {
            k.cable(V(u, tall + 0.014, 0.13), V(u + 0.02, tall - 0.24, deep * 0.5 + 0.006), -0.03, 0.0016, STEEL);
        }
    }
}

/// Whose turn it is. Numbers of light behind a dark pane, as they hang in every office where
/// people wait, and a roll of tickets below them.
fn numbers(b: &mut Builder) {
    if !looks::signs() {
        let mut k = Bench::new(b, V(15.75, FLOOR[0] + 2.2, -45.87), 0.);
        k.board(V(0., 0.2, 0.05), V(1.12, 0.4, 0.1), 0.01, plain(0x1b1d20, 0.7));
        k.board(V(0., 0.2, 0.101), V(1.04, 0.32, 0.004), 0.002, BLACK);
        b.letters(V(15.29, FLOOR[0] + 2.53, -45.762), X, "0114", 0.036, 0xb03a1c);
    }
    let mut k = Bench::new(b, V(14.15, FLOOR[0], -45.6), 0.);
    k.lathe(O, &[(0.15, 0.), (0.15, 0.012), (0.03, 0.022), (0.022, 0.03), (0.022, 1.05)], DULL, 20);
    k.board(V(0., 1.15, 0.), V(0.17, 0.24, 0.11), 0.02, plain(0x5e1a16, 0.6));
    k.board(V(0., 1.1, 0.056), V(0.07, 0.02, 0.006), 0.002, BLACK);
    k.sheet(V(-0.028, 1.1, 0.06), V(0.056, 0., 0.), V(0.004, -0.075, 0.012), plain(0xb9b3a2, 1.));
}

/// A machine that gives people their memories back. The real one is a model (tools/shape_hall.py),
/// this is what a copy without the packed files sees: a front, a slope with keys, a dark screen.
fn teller(b: &mut Builder, s: &Block) {
    if looks::signs() {
        return;
    }
    let mut k = Bench::new(b, s.p - Y * s.h.1 - Z * s.h.2, 0.);
    let shell = metal(0x30353a, 0.6);
    k.board(V(0., 0.36, 0.055), V(0.6, 0.72, 0.11), 0.006, shell);
    k.board(V(0., 1.45, 0.06), V(0.6, 1.46, 0.12), 0.004, shell);
    k.board(V(0., 1.515, 0.121), V(0.38, 0.29, 0.006), 0.002, BLACK);
    k.board(V(0., 1.03, 0.2), V(0.58, 0.05, 0.2), 0.01, DULL);
    k.board(V(0., 2.09, 0.165), V(0.7, 0.135, 0.33), 0.008, shell);
    for e in [-1., 1.] {
        k.board(V(e * 0.324, 1.55, 0.19), V(0.01, 0.9, 0.3), 0.004, BLACK);
    }
}

/// The names of the donors and the candles at the core, for a copy without the packed files:
/// three boards of bronze, and wax on the floor.
fn memorial(b: &mut Builder) {
    if looks::signs() {
        return;
    }
    let mut k = Bench::new(b, V(5.4, FLOOR[0], -61.87), 0.);
    for x in [-1.62, 0., 1.62] {
        k.board(V(x, 1.36, 0.015), V(1.57, 1.57, 0.03), 0.004, BRONZE);
        for row in 0..11 {
            k.board(V(x, 0.7 + row as f32 * 0.132, 0.032), V(1.42, 0.05, 0.004), 0.001, steel(0x4a3f30, 0.6));
        }
    }
    let mut k = Bench::new(b, V(0., FLOOR[0], -51.2), 0.);
    for (i, (x, z, tall)) in [(-0.34, 0.06, 0.16), (-0.2, 0.0, 0.24), (-0.1, 0.1, 0.09), (0.18, 0.05, 0.12), (0.34, 0.12, 0.18), (0.46, 0.02, 0.07)].into_iter().enumerate() {
        k.drum(V(x, 0., z), V(x, tall, z), (0.034, 0.031), plain(0x8a7f66, 0.5), 12);
        if i != 2 {
            k.drum(V(x, tall + 0.008, z), V(x, tall + 0.034, z), (0.006, 0.0015), Paint(GLOW, 0xffc070, 1.), 6);
        }
    }
}

/// Planks along the walls of the service wings, at the height where trolleys hit them. The first
/// ones were rubber. When those had been torn off somebody screwed on what lay in the cellar.
fn bumpers(b: &mut Builder) {
    let y = FLOOR[0];
    // A point on the wall, which way the wall looks, and from where to where along it.
    let walls: [(V, f32, f32, f32); 8] = [
        (V(0., y, -58.1), 180., 9.1, 15.4), (V(0., y, -58.1), 180., 16.6, 17.8), (V(0., y, -58.1), 180., -15.4, -9.1), (V(0., y, -58.1), 180., -17.8, -16.6),
        (V(0., y, -61.9), 0., -14.05, -12.05), (V(0., y, -61.9), 0., 12.05, 13.9), (V(17.85, y, 0.), -90., -65.8, -58.2), (V(14.1, y, 0.), 90., -65.8, -62.1),
    ];
    for (n, (at, turn, from, to)) in walls.into_iter().enumerate() {
        let along = if turn == 0. || turn == 180. { X } else { Z };
        let (mid, long) = ((from + to) * 0.5, to - from);
        let mut k = Bench::new(b, at + along * mid, turn);
        let count = (long / 2.4).ceil();
        let wide = long / count;
        for i in 0..count as i32 {
            let u = -long * 0.5 + wide * (i as f32 + 0.5);
            let luck = k.dice(n as i32 * 7 + i);
            // Under each plank the old strip of glue, and the plugs of the rubber.
            k.board(V(u, 0.36, 0.001), V(wide, 0.17, 0.002), 0., plain(0x2a2b28, 1.1));
            if luck > 0.86 {
                continue;
            }
            let wood = Paint(WOOD, between(0x35302a, 0x4b443a, k.dice(n as i32 * 7 + i + 50)), 3.3);
            // Some have come away from the wall below.
            let mut p = k.part(V(u, 0.36, 0.0165), 0., if luck < 0.2 { -4. } else { 0. });
            p.board(O, V(wide - 0.012, 0.145, 0.028), 0.004, wood);
            for e in [-0.5_f32, 0., 0.5] {
                for h in [-0.036, 0.036] {
                    p.drum(V(e * (wide - 0.24), h, 0.0135), V(e * (wide - 0.24), h, 0.0155), (0.008, 0.007), DULL, 8);
                }
            }
        }
    }
}

/// The handrails of the back stairs from one storey (`y`) to the next. A steel tube goes round
/// the wall between the flights without an end, and into the wall where it has to stop: an open
/// end would catch the sleeve of whoever runs. At the very bottom and the very top it meets the
/// floor instead.
pub fn handrails(b: &mut Builder, (y, next): (f32, f32), first: bool, last: bool) {
    const WEST: f32 = -17.85;
    const EAST: f32 = -12.15;
    const HIGH: f32 = 0.98;
    let (tube, dark) = (steel(0x666d72, 0.42), metal(0x3c444b, 0.7));
    let half = (y + next) * 0.5;
    let (a, h, c) = (y + HIGH, half + HIGH, next + HIGH);
    let mut k = Bench::new(b, O, 0.);
    // Round the wall in the middle: up on its west side, back on its east side.
    let (w, e) = (-15.16, -14.84);
    let mut inner = vec![if first { V(w, y, -63.82) } else { V(-15., a, -63.82) }, V(w, a, -63.82), V(w, a, -64.), V(w, h, -67.5), V(w, h, -67.7)];
    inner.extend([V(e, h, -67.7), V(e, h, -67.5), V(e, c, -64.), V(e, c, -63.82), if last { V(e, next, -63.82) } else { V(-15., c, -63.82) }]);
    k.rail(&inner, 0.15, 0.021, tube);
    for (there, p) in [(first, V(w, y, -63.82)), (last, V(e, next, -63.82))] {
        if there {
            k.drum(p, p + Y * 0.008, (0.05, 0.048), dark, 16);
        }
    }
    for (wall, x, low, high, from, dir) in [(WEST, WEST + 0.08, a, h, -64., -1.), (EAST, EAST - 0.08, h, c, -67.5, 1.)] {
        let (p, q) = (from - dir * 0.28, from + dir * 3.78);
        k.rail(&[V(wall, low, p), V(x, low, p), V(x, low, from), V(x, high, from + dir * 3.5), V(x, high, q), V(wall, high, q)], 0.05, 0.021, tube);
        for at in [V(wall, low, p), V(wall, high, q)] {
            k.drum(at, at + X * (x - wall).signum() * 0.007, (0.042, 0.040), dark, 14);
        }
    }
    // Brackets: a bent rod below the tube, on a round plate.
    for (x, wall, low, from, dir) in [(w, -15.08, a, -64., -1.), (WEST + 0.08, WEST, a, -64., -1.), (e, -14.92, h, -67.5, 1.), (EAST - 0.08, EAST, h, -67.5, 1.)] {
        for i in [0.7, 3.6, 6.5, 9.4] {
            let p = V(x, low + (h - a) * 0.1 * i, from + dir * 0.35 * i);
            // The wall in the middle ends at the floor of the highest storey.
            if last && dir > 0. && p.1 > next && x == e {
                continue;
            }
            let at = V(wall, p.1 - 0.075, p.2);
            k.drum(p - Y * 0.018, V(x, at.1, p.2), (0.008, 0.008), dark, 6);
            k.drum(V(x, at.1, p.2), at, (0.008, 0.008), dark, 6);
            k.drum(at, at + X * (x - wall).signum() * 0.006, (0.03, 0.028), dark, 10);
        }
    }
}

/// An open shelf for the clothes of the guards: four bent posts, five boards, a cross behind.
/// The clothes are models.
fn linen(b: &mut Builder, s: &Block) {
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let post = metal(0x3c4648, 0.75);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.board(V(x * (wide * 0.5 - 0.02), tall * 0.5, z * (deep * 0.5 - 0.004)), V(0.04, tall, 0.008), 0.001, post);
            k.board(V(x * (wide * 0.5 - 0.004), tall * 0.5, z * (deep * 0.5 - 0.022)), V(0.008, tall, 0.036), 0.001, post);
            k.board(V(x * (wide * 0.5 - 0.022), 0.006, z * (deep * 0.5 - 0.022)), V(0.06, 0.012, 0.06), 0.002, DULL);
        }
    }
    for y in [0.12, 0.6, 1.08, 1.56, tall - 0.07] {
        k.board(V(0., y + 0.012, 0.), V(wide - 0.03, 0.02, deep - 0.03), 0.002, DULL);
        k.board(V(0., y - 0.008, deep * 0.5 - 0.013), V(wide - 0.05, 0.045, 0.012), 0.002, post);
    }
    for e in [-1., 1.] {
        let (a, z) = (V(-e * (wide * 0.5 - 0.03), 0.2, -deep * 0.5 + 0.012), V(e * (wide * 0.5 - 0.03), tall - 0.2, -deep * 0.5 + 0.012));
        k.rod(a, z, 0.006, DULL);
    }
}

/// The counter of the cafe: tiles in front, a steel top that has been wiped ten thousand times,
/// a case for cakes, a rail for trays.
fn counter(b: &mut Builder, s: &Block) {
    let (deep, tall, long) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    // Customers stand in the west.
    let mut k = Bench::new(b, s.p - Y * s.h.1, -90.);
    k.board(V(0., 0.05, -0.03), V(long - 0.04, 0.1, deep - 0.1), 0.003, BLACK);
    k.board(V(0., (0.1 + tall - 0.05) * 0.5, -0.01), V(long, tall - 0.15, deep - 0.04), 0.004, Paint(TILES, 0x4c5a54, 3.5));
    k.board(V(0., tall - 0.025, 0.), V(long + 0.03, 0.05, deep + 0.04), 0.006, STEEL);
    // A rail in front, bent where somebody leaned on it.
    for i in 0..5 {
        let u = (i as f32 - 2.) * (long - 0.3) * 0.25;
        k.rod(V(u, tall - 0.2, deep * 0.5 - 0.03), V(u, tall - 0.2, deep * 0.5 + 0.09), 0.009, DULL);
    }
    k.rod(V(-long * 0.5 + 0.1, tall - 0.2, deep * 0.5 + 0.09), V(long * 0.5 - 0.1, tall - 0.2, deep * 0.5 + 0.09), 0.014, STEEL);
    k.rod(V(-long * 0.5 + 0.1, 0.2, deep * 0.5 + 0.07), V(long * 0.5 - 0.1, 0.2, deep * 0.5 + 0.07), 0.018, BRONZE);
}

/// A table for two on a foot of cast iron.
fn cafe_table(b: &mut Builder, s: &Block) {
    let (wide, tall) = (s.h.0 * 2., s.h.1 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 3.);
    let iron = metal(0x24272a, 0.8);
    k.board(V(0., tall - 0.014, 0.), V(wide * 0.86, 0.028, wide * 0.86), 0.006, Paint(WOOD, 0x3f2b1f, 3.55));
    k.board(V(0., tall - 0.016, 0.), V(wide * 0.86 + 0.008, 0.02, wide * 0.86 + 0.008), 0.004, DULL);
    k.lathe(O, &[(0.05, 0.05), (0.06, 0.07), (0.036, 0.1), (0.032, 0.14), (0.032, tall - 0.12), (0.05, tall - 0.08), (0.05, tall - 0.03)], iron, 20);
    for i in 0..4 {
        let mut t = k.part(O, 45. + i as f32 * 90., 0.);
        t.board(V(0., 0.045, 0.16), V(0.05, 0.03, 0.3), 0.008, iron);
        t.lathe(V(0., 0., 0.3), &[(0.028, 0.), (0.03, 0.01), (0.03, 0.05), (0.02, 0.062), (0., 0.064)], iron, 12);
        t.board(V(0., tall - 0.04, 0.12), V(0.03, 0.014, 0.24), 0.003, iron);
    }
}

/// The weapons of this storey behind a grid of steel. One rack is empty.
fn armoury(b: &mut Builder, s: &Block) {
    let (wide, tall, deep) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 0.);
    let frame = metal(0x33383c, 0.8);
    k.board(V(0., 0.05, 0.), V(wide, 0.1, deep), 0.004, frame);
    k.board(V(0., tall - 0.02, 0.), V(wide, 0.04, deep), 0.004, frame);
    k.board(V(0., tall * 0.5, -deep * 0.5 + 0.01), V(wide - 0.02, tall - 0.1, 0.012), 0.002, metal(0x23282b, 0.9));
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            k.board(V(u * (wide * 0.5 - 0.02), tall * 0.5, v * (deep * 0.5 - 0.02)), V(0.04, tall - 0.04, 0.04), 0.003, frame);
        }
    }
    k.board(V(0., tall * 0.5, deep * 0.5 - 0.02), V(0.05, tall - 0.12, 0.035), 0.003, frame);
    // The grid: front and sides.
    let wire = metal(0x565d60, 0.7);
    let n = (wide / 0.062) as i32;
    for i in 1..n {
        let u = i as f32 / n as f32 * wide - wide * 0.5;
        k.drum(V(u, 0.1, deep * 0.5 - 0.02), V(u, tall - 0.04, deep * 0.5 - 0.02), (0.0028, 0.0028), wire, 5);
    }
    let rows = (tall / 0.062) as i32;
    for i in 2..rows {
        let h = i as f32 / rows as f32 * tall;
        k.drum(V(-wide * 0.5 + 0.02, h, deep * 0.5 - 0.016), V(wide * 0.5 - 0.02, h, deep * 0.5 - 0.016), (0.0028, 0.0028), wire, 5);
        for u in [-1., 1.] {
            let x = u * (wide * 0.5 - 0.02);
            k.drum(V(x, h, -deep * 0.5 + 0.02), V(x, h, deep * 0.5 - 0.02), (0.0028, 0.0028), wire, 5);
        }
    }
    // Two locks on two hasps. The rules ask for two people.
    for h in [0.95, 1.12] {
        k.board(V(0.05, h, deep * 0.5 + 0.002), V(0.11, 0.035, 0.008), 0.002, STEEL);
        k.board(V(0.05, h - 0.045, deep * 0.5 + 0.014), V(0.045, 0.05, 0.02), 0.006, BRONZE);
        k.ring(V(0.05, h - 0.014, deep * 0.5 + 0.014), (X, Y), 0.015, 0.004, STEEL);
    }
    // Rifles upright in a comb of wood, and boxes above them.
    k.board(V(0., 0.62, 0.02), V(wide - 0.14, 0.05, 0.1), 0.006, Paint(WOOD, 0x33271d, 3.8));
    k.board(V(0., 0.16, 0.04), V(wide - 0.14, 0.03, 0.26), 0.004, Paint(WOOD, 0x33271d, 3.8));
    k.board(V(0., 1.5, -0.2), V(wide - 0.08, 0.02, 0.34), 0.003, frame);
    for i in 0..7 {
        if i == 4 {
            continue;
        }
        let mut t = k.part(V((i as f32 - 3.) * 0.2, 0.18, 0.06), 90. + (k.dice(i) - 0.5) * 8., 0.);
        rifle(&mut t);
    }
    for i in 0..5 {
        let mut t = k.part(V((i as f32 - 2.) * 0.27, 1.51, -0.2), (k.dice(i + 9) - 0.5) * 10., 0.);
        t.board(V(0., 0.07, 0.), V(0.22, 0.14, 0.3), 0.005, [metal(0x3c4433, 0.8), metal(0x3c4433, 0.8), plain(0x54472f, 1.)][(i % 3) as usize]);
        t.board(V(0., 0.07, 0.152), V(0.1, 0.05, 0.002), 0.0005, plain(0x8f8871, 1.));
    }
}
/// A carbine standing on its butt, barrel up. Its side looks to the front.
fn rifle(k: &mut Bench) {
    let (black, grip) = (metal(0x1b1e20, 0.7), plain(0x17191b, 0.9));
    k.board(V(0., 0.13, 0.), V(0.035, 0.26, 0.09), 0.01, grip);
    k.board(V(0., 0.4, 0.015), V(0.045, 0.3, 0.07), 0.006, black);
    k.board(V(0., 0.36, 0.095), V(0.026, 0.05, 0.13), 0.008, grip);
    k.board(V(0., 0.5, 0.11), V(0.024, 0.07, 0.17), 0.005, black);
    k.board(V(0., 0.67, 0.012), V(0.045, 0.26, 0.055), 0.01, grip);
    k.rod(V(0., 0.78, 0.012), V(0., 1.02, 0.012), 0.009, black);
    k.rod(V(0., 1., 0.012), V(0., 1.07, 0.012), 0.013, black);
    k.board(V(0., 0.45, -0.045), V(0.03, 0.14, 0.03), 0.006, black);
}

/// Two cabinets with the machines that record what the cameras see. Lamps show through the
/// holes of the doors, and one door does not close any more because of the cables.
fn cabinets(b: &mut Builder, s: &Block) {
    let (deep, tall, long) = (s.h.0 * 2., s.h.1 * 2., s.h.2 * 2.);
    let mut k = Bench::new(b, s.p - Y * s.h.1, 90.);
    let shell = metal(0x24282b, 0.75);
    let each = long * 0.5;
    for i in 0..2 {
        let u = (i as f32 - 0.5) * each;
        k.board(V(u, 0.04, 0.), V(each - 0.04, 0.08, deep - 0.06), 0.003, BLACK);
        for e in [-1., 1.] {
            k.board(V(u + e * (each * 0.5 - 0.014), tall * 0.5 + 0.03, 0.), V(0.026, tall - 0.08, deep), 0.004, shell);
        }
        k.board(V(u, tall - 0.015, 0.), V(each - 0.004, 0.03, deep), 0.004, shell);
        k.board(V(u, tall * 0.5, -0.1), V(each - 0.07, tall - 0.14, deep - 0.3), 0.002, Paint(LEDS, 0x8dff9a, 1.));
        for h in 0..5 {
            k.board(V(u, 0.34 + h as f32 * 0.42, deep * 0.5 - 0.24), V(each - 0.07, 0.012, 0.012), 0.002, DULL);
        }
        let open = i == 1;
        let mut t = k.part(V(u - each * 0.5 + 0.02, 0.09, deep * 0.5 - 0.012), if open { -24. } else { 0. }, 0.);
        let w = each - 0.045;
        for (x, y, a, c) in [(0.03, tall * 0.5 - 0.06, 0.06, tall - 0.14), (w - 0.03, tall * 0.5 - 0.06, 0.06, tall - 0.14)] {
            t.board(V(x, y, 0.), V(a, c, 0.018), 0.003, shell);
        }
        for h in 0..9 {
            t.board(V(w * 0.5, 0.03 + h as f32 * (tall - 0.2) / 8., 0.), V(w - 0.1, 0.035, 0.016), 0.003, shell);
        }
        t.board(V(w - 0.035, tall * 0.5 - 0.06, 0.018), V(0.022, 0.13, 0.02), 0.005, STEEL);
        if open {
            for c in 0..6 {
                let (p, q) = (k.dice(c), k.dice(c + 11));
                k.cable(V(u - 0.2 + p * 0.3, 1.5 - q * 0.8, deep * 0.5 - 0.23), V(u + 0.1 + q * 0.24, 0.05 + 0.4 * p, deep * 0.5 + 0.03), 0.1 + 0.1 * p, 0.005, plain([0x1b2f4a, 0x4a4b20, 0x17181a][c as usize % 3], 0.8));
            }
        }
    }
    for i in 0..5 {
        let u = -0.5 + i as f32 * 0.24;
        k.rod(V(u, tall, -0.3), V(u * 0.7, tall + 0.92, -0.32), 0.014, RUBBER);
    }
}

/// Sockets and switches, where an electrician would put them.
fn sockets(b: &mut Builder) {
    let y = FLOOR[0];
    for (x, z, turn, h) in [
        (-9.6, -45.87, 0., 0.32), (-15.4, -45.87, 0., 0.32), (-10.95, -45.87, 0., 1.12), (11.2, -45.87, 0., 1.12), (17.2, -45.87, 0., 0.32), (-17.82, -36.4, 90., 0.32),
        (17.82, -37.4, -90., 0.32), (-13.2, -46.1, 180., 1.12), (-9.1, -48.9, -90., 0.32), (9.1, -46.9, 90., 1.12), (11.2, -57.9, 0., 1.2), (-10.9, -57.9, 0., 0.32),
    ] {
        socket(&mut Bench::new(b, V(x, y + h, z), turn), h > 0.8);
    }
}

/// Two lamps that need a housing: a bar over the directory, a tube in the cage.
fn small_lamps(b: &mut Builder) {
    let y = FLOOR[0];
    let mut k = Bench::new(b, V(-6.6, y + 2.42, -39.6), 0.);
    for u in [-0.2, 0.2] {
        k.rod(V(u, 0.05, 0.), V(u, 0.05, 0.2), 0.008, BRONZE);
    }
    k.board(V(0., 0.05, 0.21), V(0.56, 0.036, 0.05), 0.012, BRONZE);
    k.board(V(0., 0.03, 0.21), V(0.5, 0.008, 0.03), 0.002, Paint(GLOW, 0xffd9a8, 1.));
    let mut k = Bench::new(b, V(-10., y + 2.13, -57.4), 0.);
    k.board(V(0., 0.02, 0.2), V(1.1, 0.03, 0.05), 0.005, DULL);
    k.drum(V(-0.5, -0.006, 0.2), V(0.5, -0.006, 0.2), (0.012, 0.012), Paint(GLOW, 0xd6e8f0, 1.), 10);
}

//! Meridian station: a tiled platform, a flooded track, two dark tunnels and a kiosk.
//!
//! Built like the stations that were dug open from above two hundred years ago: columns, girders
//! from wall to wall, flat vaults between them, and tiles up to where nobody can reach. The last
//! train came forty years ago. Water has done the rest, and the people who sleep here now.
//!
//! The carriage is in look_carriage.rs, what the people have built in look_camp.rs.
use super::ironwork::*;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::{shelter, Paint};
use level::plans::under::{AWNING, BORE, COLUMN, COLUMNS, EDGE, FLOOD, KIOSK, RAIL, SIGN, TRACKBED, TUNNEL, TUNNEL_LAMP, YOKE};
use mesh::{cross, emit};

const FLOOR: f32 = level::UNDER;
/// The four walls of the hall, on the inside.
const WEST: f32 = -37.8;
const EAST: f32 = -19.2;
const NORTH: f32 = -29.8;
const SOUTH: f32 = 0.3;
/// Where the vaults begin, and how thick the girders are that carry them.
const SPRING: f32 = -1.46;
const GIRDER: (f32, f32) = (0.4, 0.52);
/// Top of the rails.
pub const HEAD: f32 = FLOOR - 0.76;

/// Glazed tiles: once white, and the green of a bottle.
const CREAM: Tone = (0x8d8570, 0.2);
const BOTTLE: Tone = (0x1c3329, 0.17);
const STONE: Paint = Paint(CONCRETE, 0x2f2d29, 0.8);

pub fn build(b: &mut Builder) {
    vaults(b);
    for z in COLUMNS {
        column(b, z);
    }
    west_wall(b);
    end_walls(b);
    east_wall(b);
    platform(b);
    coping(b);
    track(b);
    for z in [-27., -2.] {
        broken_edge(b, z);
    }
    tunnels(b);
    yoke(b);
    stairs(b);
    kiosk(b);
    ticket_machines(b);
    signals(b);
    sign(b);
    small_lamps(b);
}

/// The colour of a row of tiles on the walls, counted from the floor.
fn wall_rows(row: i32) -> Tone {
    match row {
        0..=3 | 25 | 31 => BOTTLE,
        _ => CREAM,
    }
}

// ------------------------------------------------------------------- overhead

fn vaults(b: &mut Builder) {
    let mut lines = vec![NORTH];
    lines.extend(COLUMNS);
    lines.push(SOUTH);
    for (i, w) in lines.windows(2).enumerate() {
        // Whitewash, black with the soot of a hundred years and brown where water comes through.
        let tint = [0x55504a, 0x4c4842, 0x575149, 0x4a4640, 0x534e46][i];
        barrel(b, V(WEST, SPRING, w[0]), X * (EAST - WEST), Z * (w[1] - w[0]), 0.42, 10, Paint(CONCRETE, tint, 1.05));
    }
    let paint = Paint(PLATE, 0x2e2822, 1.1);
    let (wide, tall) = GIRDER;
    let mid = SPRING - 0.12 + tall * 0.5;
    for z in COLUMNS {
        profile(b, V(WEST, mid, z), V(EAST, mid, z), Y, GIRDER, paint);
        // Plates and rivets where its parts meet.
        let was = std::mem::replace(&mut b.fine, true);
        for x in [-34.6, -29.2, -26.2, -22.] {
            for s in [-1., 1.] {
                let p = V(x, mid, z + s * 0.012);
                cluster(b, p - V(0.4, tall * 0.5, 0.05), p + V(0.4, tall * 0.5, 0.05), PLATE, |batch| {
                    block(batch, p, [X * 0.32, Y * (tall * 0.5 - 0.06), Z * 0.01], (0x332c25, 1.));
                    for u in [-0.26, -0.13, 0.13, 0.26] {
                        for h in [-0.14, 0., 0.14] {
                            bolt(batch, p + V(u, h, s * 0.01), Z * s, 0.018, (0x3a322a, 0.95));
                        }
                    }
                });
            }
        }
        for s in [-1., 1.] {
            let y = mid - tall * 0.5;
            let (a, q) = (V(WEST + 0.2, y, z + s * (wide * 0.5 - 0.05)), V(EAST - 0.2, y, z + s * (wide * 0.5 - 0.05)));
            for k in 0..3 {
                let (a, q) = (a.mix(q, k as f32 / 3.), a.mix(q, (k + 1) as f32 / 3.));
                cluster(b, a - V(0., 0.02, 0.02), q + V(0., 0.02, 0.02), PLATE, |batch| bolts(batch, a, q, 0.42, Y * -1., 0.017, (0x3a322a, 0.95)));
            }
        }
        b.fine = was;
    }
}

/// A column: a core of concrete, tiles up to where a hand reaches, and a head that spreads the
/// weight of the girder.
fn column(b: &mut Builder, z: f32) {
    let c = V(COLUMN, FLOOR, z);
    let half = 0.385;
    b.slab(c - V(half, 0., half), c + V(half, 4.1, half), Paint(CONCRETE, 0x4d4840, 1.));
    let seed = (z * -3.) as i32;
    let r = |i: i32| chance((seed * 71 + i * 13) as u32);
    for (k, (out, along)) in [(X, Z), (X * -1., Z), (Z, X), (Z * -1., X)].into_iter().enumerate() {
        let k = k as i32;
        let foot = c + out * (half + 0.001) + Y * 0.14;
        // The corners get knocked first.
        let gone = [(0.77 * r(k), 0.3 + 1.6 * r(k + 9), 0.10 + 0.14 * r(k + 20)), (0.02 + 0.74 * (k % 2) as f32, 0.2 + 0.9 * r(k + 30), 0.12)];
        glazed(b, (foot - along * half, foot + along * half), out, 30, &gone, &|row| match row {
            0..=2 | 24 | 29 => BOTTLE,
            _ => CREAM,
        });
    }
    // Rounded tiles on the corners, a plinth, a moulding above the tiles and the head.
    for (s, t) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        let p = c + V(s * (half - 0.002), 0.14, t * (half - 0.002));
        cluster(b, p, p + Y * 2.3, PLASTER, |batch| {
            for i in 0..15 {
                if r(i * 7 + (s * 2. + t) as i32 + 40) < 0.13 {
                    continue;
                }
                let y = i as f32 * 0.153;
                rod(batch, p + Y * (y + 0.002), p + Y * (y + 0.151), 0.021, (if i == 0 || i == 14 { BOTTLE.0 } else { 0x857d69 }, 3.24), 10);
            }
        });
    }
    let mut k = Bench::new(b, c, 0.);
    k.board(Y * 0.07, V(0.9, 0.14, 0.9), 0.012, STONE);
    k.board(Y * 2.475, V(0.86, 0.07, 0.86), 0.015, Paint(CONCRETE, 0x4d4840, 0.9));
    k.board(Y * 4.18, V(0.98, 0.14, 0.98), 0.02, Paint(CONCRETE, 0x4a453e, 1.));
    k.board(Y * 4.33, V(1.2, 0.18, 1.2), 0.02, Paint(CONCRETE, 0x46413a, 1.));
}

// ---------------------------------------------------------------------- walls

/// What finishes a tiled wall: a foot of dark stone and a ledge full of dust.
fn dressed(b: &mut Builder, a: V, z: V, out: V, tall: f32) {
    let (low, high) = (V(a.0.min(z.0), 0., a.2.min(z.2)), V(a.0.max(z.0), 0., a.2.max(z.2)));
    let grown = |d: f32, y0: f32, y1: f32| {
        let o = out * d;
        (V(low.0 + o.0.min(0.), a.1 + y0, low.2 + o.2.min(0.)), V(high.0 + o.0.max(0.), a.1 + y1, high.2 + o.2.max(0.)))
    };
    let (p, q) = grown(0.03, 0., 0.13);
    b.slab(p, q, STONE);
    let (p, q) = grown(0.07, tall, tall + 0.06);
    b.slab(p, q, Paint(CONCRETE, 0x534d43, 0.95));
}

fn west_wall(b: &mut Builder) {
    let rows = 32;
    // The kiosk hides a piece of it.
    for (from, to) in [(NORTH, KIOSK.0 .2), (KIOSK.1 .2, SOUTH)] {
        let a = V(WEST, FLOOR + 0.13, from);
        let gone = if from < -25. {
            vec![(1.1, 1.0, 0.5), (4.6, 1.7, 0.34), (6.9, 0.3, 0.3)]
        } else {
            vec![(2.1, 1.75, 0.42), (6.6, 0.35, 0.36), (9.3, 1.5, 0.24), (12.6, 0.8, 0.55), (17.4, 1.9, 0.5), (18.5, 0.4, 0.28)]
        };
        glazed(b, (a, V(WEST, a.1, to)), X, rows, &gone, &wall_rows);
        dressed(b, V(WEST, FLOOR, from), V(WEST, FLOOR, to), X, 2.53);
    }
    // Pilasters below the ends of the girders.
    for z in COLUMNS {
        b.slab(V(WEST, FLOOR, z - 0.3), V(WEST + 0.12, SPRING - 0.34, z + 0.3), Paint(CONCRETE, 0x464139, 1.));
        let mut k = Bench::new(b, V(WEST, 0., z), 90.);
        k.board(V(0., SPRING - 0.24, 0.15), V(0.74, 0.22, 0.3), 0.02, Paint(CONCRETE, 0x46413a, 1.));
        k.board(V(0., FLOOR + 0.07, 0.07), V(0.66, 0.14, 0.16), 0.01, STONE);
    }
}

fn end_walls(b: &mut Builder) {
    let y = FLOOR + 0.13;
    // North: left and right of the door to the corridor.
    glazed(b, (V(WEST, y, NORTH), V(-26.95, y, NORTH)), Z, 32, &[(2.3, 0.5, 0.4), (6.2, 1.9, 0.45), (9.6, 0.7, 0.3)], &wall_rows);
    glazed(b, (V(-25.05, y, NORTH), V(-24.02, y, NORTH)), Z, 32, &[(0.7, 1.1, 0.25)], &wall_rows);
    dressed(b, V(WEST, FLOOR, NORTH), V(-26.95, FLOOR, NORTH), Z, 2.53);
    dressed(b, V(-25.05, FLOOR, NORTH), V(-24.02, FLOOR, NORTH), Z, 2.53);
    // A steel frame around the door, painted often.
    let iron = Paint(PLATE, 0x3a3f36, 0.9);
    for x in [-26.87, -25.13] {
        b.slab(V(x - 0.08, FLOOR, NORTH), V(x + 0.08, FLOOR + 2.58, NORTH + 0.05), iron);
    }
    b.slab(V(-26.95, FLOOR + 2.5, NORTH), V(-25.05, FLOOR + 2.66, NORTH + 0.05), iron);
    // South: next to the stairs.
    glazed(b, (V(WEST, y, SOUTH), V(-28.02, y, SOUTH)), Z * -1., 32, &[(1.4, 0.6, 0.35), (4.9, 1.8, 0.5), (8.7, 0.9, 0.35)], &wall_rows);
    dressed(b, V(WEST, FLOOR, SOUTH), V(-28.02, FLOOR, SOUTH), Z * -1., 2.53);
    b.slab(V(-28.14, FLOOR, SOUTH - 0.02), V(-28., SPRING, SOUTH + 0.2), Paint(CONCRETE, 0x4a453d, 1.));
}

/// Across the track: tiles that nobody has touched since the trains stopped, and below them
/// everything that water leaves behind.
fn east_wall(b: &mut Builder) {
    let y = FLOOR + 0.42;
    let (a, z) = (V(EAST, y, NORTH), V(EAST, y, SOUTH));
    let gone = [(2.2, 1.2, 0.45), (5.4, 0.2, 0.6), (13.5, 1.6, 0.8), (21., 0.5, 0.5), (24.6, 1.7, 0.42), (27.8, 0.3, 0.35)];
    glazed_by(b, (a, z), X * -1., 29, &gone, &|row, u| {
        let (tint, gloss) = if matches!(row, 0..=2 | 28) { BOTTLE } else { CREAM };
        // Every train pushed its dust out of the tunnels: black and dull beside both mouths.
        let near = 1. - u.min((z - a).len() - u) / 4.2;
        let soot = (near * 1.25 + 0.5 * (rubbed(u * 1.4, row as f32 * 0.12, 5.) - 0.5)).clamp(0., 1.);
        let mix = |s: u32| (((tint >> s) & 255) as f32 * (1. - 0.74 * soot)) as u32;
        (mix(16) << 16 | mix(8) << 8 | mix(0), gloss + (0.62 - gloss) * soot)
    });
    b.slab(V(EAST - 0.06, y + 2.2, NORTH), V(EAST, y + 2.27, SOUTH), Paint(CONCRETE, 0x4a443b, 0.95));
    for (h0, h1, rag, lift, paint) in [
        (TRACKBED, FLOOD + 0.10, 0.06, 0.005, Paint(CONCRETE, 0x171c13, 0.25)),
        (TRACKBED, FLOOD + 0.34, 0.12, 0.004, Paint(CONCRETE, 0x2a2b20, 0.5)),
        (TRACKBED, y, 0.0, 0.003, Paint(CONCRETE, 0x3f3b33, 1.)),
        (FLOOD + 0.42, FLOOD + 0.435, 0.01, 0.005, Paint(CONCRETE, 0x67614f, 1.1)),
        (FLOOD + 0.58, FLOOD + 0.60, 0.014, 0.005, Paint(CONCRETE, 0x5a5444, 1.1)),
    ] {
        for i in 0..5 {
            let (p, q) = (a.2 + (z.2 - a.2) * i as f32 / 5., a.2 + (z.2 - a.2) * (i + 1) as f32 / 5.);
            band(b, (V(EAST, 0., p), V(EAST, 0., q)), X * -1., (h0, h1), rag, lift, paint);
        }
    }
    // The cables of the line, on brackets, with a few that have come loose.
    let was = std::mem::replace(&mut b.fine, true);
    let n = 19;
    for i in 0..=n {
        let p = V(EAST, FLOOR - 0.12, NORTH + 0.2 + (SOUTH - NORTH - 0.4) * i as f32 / n as f32);
        cluster(b, p - V(0.16, 0.36, 0.03), p + V(0., 0.36, 0.03), PLATE, |batch| {
            crate_of(batch, p - V(0.02, 0.34, 0.02), p + V(0., 0.34, 0.02), (0x3b3229, 1.));
            for k in 0..4 {
                let q = p - Y * (0.28 - 0.18 * k as f32);
                crate_of(batch, q - V(0.13, 0.008, 0.018), q + V(0., 0.008, 0.018), (0x3b3229, 1.));
            }
        });
        if i == n {
            break;
        }
        let next = V(EAST, p.1, NORTH + 0.2 + (SOUTH - NORTH - 0.4) * (i + 1) as f32 / n as f32);
        for k in 0..4 {
            let luck = chance((i * 7 + k * 3) as u32);
            let d = V(-0.07 - 0.03 * (k % 2) as f32, -0.255 + 0.18 * k as f32, 0.);
            let sag = if luck < 0.06 { 0.3 } else { 0.03 + 0.03 * luck };
            cables(b, p + d, next + d, sag, if k == 1 { 2 } else { 1 }, 0.022 + 0.006 * (k % 3) as f32, [0x16161a, 0x1b1a17, 0x2a1814, 0x141619][k as usize]);
        }
    }
    b.fine = was;
}

// ------------------------------------------------------------------ the floor

fn platform(b: &mut Builder) {
    let y = FLOOR;
    // A dark border along the walls, and bands across from every pilaster to the edge.
    let dark = Paint(MOSAIC, 0x272b27, 0.75);
    b.slab(V(WEST, y, NORTH), V(WEST + 0.32, y + 0.003, SOUTH), dark);
    b.slab(V(WEST + 0.32, y, NORTH), V(EDGE - 1.2, y + 0.003, NORTH + 0.32), dark);
    b.slab(V(WEST + 0.32, y, SOUTH - 0.32), V(-28.1, y + 0.003, SOUTH), dark);
    for z in COLUMNS {
        b.slab(V(WEST + 0.32, y, z - 0.42), V(EDGE - 1.2, y + 0.003, z + 0.42), dark);
        for s in [-1., 1.] {
            // Brass strips on either side of it.
            b.slab(V(WEST + 0.32, y, z + s * 0.43 - 0.006), V(EDGE - 1.2, y + 0.0045, z + s * 0.43 + 0.006), Paint(PLATE, 0x5a4c2c, 0.6));
        }
    }
    b.slab(V(EDGE - 1.2, y, NORTH), V(EDGE - 0.98, y + 0.003, SOUTH), dark);
    // Studs along the edge for those who cannot see it. Yellow once.
    let mut z = NORTH;
    let mut i = 0;
    while z < SOUTH - 0.1 {
        let r = chance(i * 13 + 5);
        let next = (z + 0.6).min(SOUTH);
        let tint = if r < 0.12 { 0x3d3a33 } else { 0x6b5a1e };
        if r > 0.05 {
            b.slab(V(EDGE - 0.96, y, z + 0.004), V(EDGE - 0.56, y + 0.004 + 0.004 * r, next - 0.004), Paint(TREAD, tint, 0.8 + 0.3 * r));
        }
        z = next;
        i += 1;
    }
    // Where the floor has come up and somebody has put cement into the holes.
    for (x, z, rx, rz, seed) in [(-33.6, -14.6, 0.9, 0.6, 3), (-28.6, -21.2, 0.7, 1.0, 5), (-29.3, -4.2, 0.8, 0.55, 8), (-26.4, -26.2, 0.6, 0.8, 11)] {
        filled(b, Kind::Tile, V(x, y + 0.0004, z), (rx, rz), seed);
    }
    // It drips from the vaults, always in the same places. The floor sinks a little there.
    for (x, z, rx, rz, seed) in [(-29.0, -9.3, 1.05, 1.5, 21), (-27.2, -16.2, 0.8, 1.35, 22), (-33.2, -16.4, 0.7, 0.9, 25), (-28.7, -25.6, 1.3, 0.8, 23), (-30.1, -1.6, 0.9, 0.6, 24)] {
        spill(b, Kind::Tile, V(x, y + 0.003, z), (rx, rz), seed, 0x565a50, 1.);
    }
    // Gullies.
    for (x, z) in [(-28.7, -9.8), (-28.5, -25.1), (-33.2, -2.9)] {
        b.slab(V(x - 0.17, y, z - 0.17), V(x + 0.17, y + 0.004, z + 0.17), Paint(PLASTER, 0x0b0b0a, 4.));
        grating(b, [x - 0.17, x + 0.17, z - 0.17, z + 0.17], y + 0.009, false, 0x3a352d);
    }
}

/// The stones along the edge. Every one has settled in its own way.
fn coping(b: &mut Builder) {
    let long = 1.254;
    for i in 0..24 {
        let z = NORTH + long * i as f32;
        let mid = z + long * 0.5;
        // Two places where the edge has gone, see `broken_edge`.
        if (mid + 27.).abs() < 0.9 || (mid + 2.).abs() < 0.9 {
            continue;
        }
        let r = |k: i32| chance((i * 17 + k * 5 + 300) as u32);
        let mut k = Bench::new(b, V(EDGE - 0.26, FLOOR + 0.004 * r(0), mid), 0.6 * (r(1) - 0.5));
        k.board(Y * -0.12, V(0.52, 0.24, long - 0.012), 0.022, Paint(CONCRETE, [0x5a554b, 0x524d44, 0x4c4840][(r(2) * 2.99) as usize], 0.85));
    }
    floor_line(b, V(EDGE - 0.37, FLOOR + 0.005, NORTH + 1.8), V(EDGE - 0.37, FLOOR + 0.005, SOUTH - 0.2), 0.09, 0.42, 0x857a5c);
    // Below them the wall of the platform, black from brake dust, then green from the water.
    let x = EDGE - 0.4;
    b.solids_for_light.push(bake::Solid::new(V(x - 0.2, TRACKBED, NORTH), V(x - 0.02, FLOOR - 0.24, SOUTH), STONE));
    for i in 0..5 {
        let (p, q) = (NORTH + (SOUTH - NORTH) * i as f32 / 5., NORTH + (SOUTH - NORTH) * (i + 1) as f32 / 5.);
        band(b, (V(x, 0., p), V(x, 0., q)), X, (TRACKBED, FLOOR - 0.24), 0., 0., Paint(CONCRETE, 0x34302a, 1.));
        band(b, (V(x, 0., p), V(x, 0., q)), X, (TRACKBED, FLOOD + 0.2), 0.1, 0.004, Paint(CONCRETE, 0x1d2117, 0.35));
    }
}

/// Where a piece of the edge lies on the track. One can climb up there, see plan_under.rs.
fn broken_edge(b: &mut Builder, z: f32) {
    let r = |k: i32| chance((z * -13.) as u32 + k as u32 * 7);
    // The steps themselves: slabs of the edge, one on top of the other.
    for i in 0..3 {
        let x = EDGE + 1.05 - 0.35 * i as f32;
        let top = TRACKBED + 0.275 * (i + 1) as f32;
        let mut k = Bench::new(b, V(x - 0.24, top, z + 0.1 * (r(i) - 0.5)), 5. * (r(i + 5) - 0.5));
        k.board(Y * -0.12, V(0.52, 0.24, 1.7 + 0.35 * r(i + 9)), 0.03, Paint(CONCRETE, [0x48433a, 0x4f4a40, 0x565045][i as usize], 1.));
    }
    let heap = V(EDGE + 0.45, TRACKBED, z);
    cluster(b, heap - V(0.8, 0., 1.3), heap + V(0.8, 1., 1.3), CONCRETE, |batch| {
        for i in 0..26 {
            let (a, t) = (r(i * 3 + 20) * TAU_, r(i * 3 + 21));
            let size = 0.05 + 0.13 * r(i * 3 + 22) * (1. - 0.5 * t);
            let p = heap + V(0.55 * t * a.cos() + 0.15, 0.10 + 0.25 * (1. - t) * r(i + 60), 1.25 * (0.4 + 0.6 * t) * a.sin());
            let (u, v) = (V(a.cos(), 0.35 * r(i + 80), a.sin()).unit(), V(0., 1., 0.));
            let w = cross(u, v).unit();
            block(batch, p, [u * size, cross(w, u) * (size * 0.6), w * (size * 0.8)], ([0x4a453b, 0x3c382f, 0x544e42][i as usize % 3], 1.));
        }
    });
    // The iron that was in it.
    let was = std::mem::replace(&mut b.fine, true);
    let edge = V(EDGE - 0.42, FLOOR - 0.13, z);
    cluster(b, edge - V(0.1, 0.3, 0.9), edge + V(0.7, 0.2, 0.9), PLATE, |batch| {
        for i in 0..7 {
            let p = edge + Z * (-0.75 + 0.25 * i as f32);
            let line = curve(&[p, p + V(0.22 + 0.1 * r(i + 100), 0.01, 0.05 * r(i + 101)), p + V(0.42 + 0.2 * r(i + 102), -0.25 + 0.35 * r(i + 103), 0.12 * (r(i + 104) - 0.5))], 0.08);
            tube_along(batch, &line, 0.007, (0x4a2d1c, 1.), 5, false);
        }
    });
    b.fine = was;
    b.slab(V(EDGE - 0.52, FLOOR - 0.24, z - 0.95), V(EDGE - 0.4, FLOOR - 0.012, z + 0.95), Paint(CONCRETE, 0x3f3a31, 1.));
}
const TAU_: f32 = std::f32::consts::TAU;

// ------------------------------------------------------------------ the track

/// How high the gravel lies. The water has carried it to the sides, and out of the tunnels.
fn gravel(x: f32, z: f32) -> f32 {
    let side = ((x - RAIL).abs() - 0.9).clamp(0., 1.3) / 1.3;
    let ends = ((z + 25.5).min(0.) * -0.35).max((z + 4.).max(0.) * 0.35).min(1.);
    let rough = folds(x * 2.2, z * 1.7, 4.) * 0.05 + folds(x * 6.1, z * 5.3, 9.) * 0.022;
    TRACKBED + 0.055 + 0.10 * side * side + 0.10 * ends + rough
}

fn track(b: &mut Builder) {
    let (z0, z1) = TUNNEL;
    let (x0, x1) = (EDGE - 0.4, BORE.1);
    b.solids_for_light.push(bake::Solid::new(V(x0, TRACKBED - 0.3, z0), V(x1, TRACKBED, z1), Paint(CONCRETE, 0x2c2923, 1.)));
    // Gravel.
    let pieces = ((z1 - z0) / 3.3).ceil() as i32;
    let step = (z1 - z0) / pieces as f32;
    for i in 0..pieces {
        let from = z0 + step * i as f32;
        // Seen from above, so that the light is asked for above the water.
        cloth_flat(b, [x0, x1, from, from + step], (14, 9), Paint(CONCRETE, 0x37322a, 1.));
        let was = std::mem::replace(&mut b.fine, true);
        let mid = V((x0 + x1) * 0.5, TRACKBED + 0.15, from + step * 0.5);
        for part in 0..2 {
            let from = from + step * 0.5 * part as f32;
            cluster(b, V(x0, TRACKBED, from), V(x1, mid.1 + 0.2, from + step * 0.5), CONCRETE, |batch| {
                for k in 0..170 {
                    let r = |j: i32| chance((i * 1733 + part * 811 + k * 29 + j * 7) as u32);
                    let (x, z) = (x0 + (x1 - x0) * r(0), from + step * 0.5 * r(1));
                    let y = gravel(x, z);
                    // Whatever is below the water is not worth a stone.
                    if y < FLOOD - 0.03 {
                        continue;
                    }
                    stone(batch, V(x, y, z), 0.022 + 0.034 * r(2) * r(3), r(4) * TAU_, [0x4a443a, 0x39342c, 0x575043, 0x2f2b25][(r(5) * 3.99) as usize]);
                }
            });
        }
        b.fine = was;
    }
    // Sleepers. None of them lies as it did, so some show and some do not.
    let n = ((z1 - 3. - z0) / 0.65) as i32;
    for part in 0..(n + 5) / 6 {
        let list: Vec<i32> = (part * 6..(part * 6 + 6).min(n)).collect();
        let at = |i: i32| z0 + 0.3 + 0.65 * i as f32;
        let (p, q) = (V(RAIL - 1.3, TRACKBED, at(list[0]) - 0.15), V(RAIL + 1.3, FLOOD + 0.05, at(list[list.len() - 1]) + 0.15));
        cluster(b, p, q, WOOD, |batch| {
            for &i in &list {
                let r = |j: i32| chance((i * 37 + j * 11 + 900) as u32);
                let mid = V(RAIL + 0.05 * (r(0) - 0.5), FLOOD - 0.07 + 0.035 * (r(1) - 0.4), at(i) + 0.05 * (r(2) - 0.5));
                let along = V(1., 0.022 * (r(3) - 0.5), 0.05 * (r(4) - 0.5)).unit();
                let side = cross(along, Y).unit();
                block(batch, mid, [along * 1.25, cross(side, along) * 0.08, side * 0.125], ([0x2b2219, 0x332a20, 0x241d16][(r(5) * 2.99) as usize], 3.8));
            }
        });
    }
    // Rails: a foot, a web and a head, red with rust, and plates that hold them.
    let laid = 3.4;
    let m = ((z1 - 3. - z0) / laid).ceil() as i32;
    for i in 0..m {
        let (p, q) = (z0 + laid * i as f32, (z0 + laid * (i + 1) as f32).min(z1 - 2.6));
        for s in [-1., 1.] {
            let x = RAIL + s * 0.7525;
            cluster(b, V(x - 0.07, HEAD - 0.15, p), V(x + 0.07, HEAD, q), PLATE, |batch| {
                crate_of(batch, V(x - 0.07, HEAD - 0.15, p), V(x + 0.07, HEAD - 0.137, q), (0x4a2e1d, 1.));
                crate_of(batch, V(x - 0.009, HEAD - 0.14, p), V(x + 0.009, HEAD - 0.035, q), (0x3d2718, 1.));
                crate_of(batch, V(x - 0.035, HEAD - 0.038, p), V(x + 0.035, HEAD, q), (0x5c4634, 0.55));
            });
            let was = std::mem::replace(&mut b.fine, true);
            cluster(b, V(x - 0.13, HEAD - 0.17, p), V(x + 0.13, HEAD - 0.1, q), PLATE, |batch| {
                for k in 0..5 {
                    let z = p + 0.3 + 0.65 * k as f32;
                    crate_of(batch, V(x - 0.13, HEAD - 0.16, z - 0.07), V(x + 0.13, HEAD - 0.145, z + 0.07), (0x3d2719, 1.));
                    for t in [-1., 1.] {
                        bolt(batch, V(x + t * 0.095, HEAD - 0.145, z), Y, 0.02, (0x45301f, 1.));
                    }
                }
                // Two bars with four bolts where one rail ends.
                for t in [-1., 1.] {
                    let c = V(x + t * 0.018, HEAD - 0.085, q);
                    crate_of(batch, c - V(0.008, 0.035, 0.3), c + V(0.008, 0.035, 0.3), (0x46301f, 1.));
                }
            });
            b.fine = was;
        }
    }
    // The rail with the current runs along the far side below a wooden cover.
    let x = RAIL + 1.42;
    for i in 0..m {
        let (p, q) = (z0 + laid * i as f32, (z0 + laid * (i + 1) as f32).min(z1 - 2.6));
        cluster(b, V(x - 0.14, FLOOD - 0.1, p), V(x + 0.14, HEAD + 0.2, q), WOOD, |batch| {
            block(batch, V(x, HEAD + 0.17, (p + q) * 0.5), [X * 0.13, Y * 0.018, Z * ((q - p) * 0.5 - 0.01)], (0x554a2e, 3.9));
        });
        cluster(b, V(x - 0.1, FLOOD - 0.1, p), V(x + 0.1, HEAD + 0.15, q), PLATE, |batch| {
            crate_of(batch, V(x - 0.035, HEAD + 0.02, p), V(x + 0.035, HEAD + 0.09, q), (0x4d3c2c, 0.6));
            for z in [p + 0.5, p + 2.2] {
                rod(batch, V(x + 0.11, TRACKBED, z), V(x + 0.11, HEAD + 0.15, z), 0.016, (0x3b2a1e, 1.), 6);
                rod(batch, V(x, TRACKBED, z), V(x, HEAD + 0.02, z), 0.04, (0x4d463a, 0.6), 8);
            }
        });
    }
}

/// One stone of the gravel: a lump with a flat side up.
fn stone(batch: &mut geometry::Batch, p: V, r: f32, turn: f32, tint: u32) {
    batch.color(tint, 1.);
    let at = |k: i32, w: f32| p + V((turn + k as f32 * TAU_ / 4.).cos(), 0., (turn + k as f32 * TAU_ / 4.).sin()) * (r * w * (0.8 + 0.35 * ((k * 7) % 4) as f32 / 3.));
    let top = p + Y * (r * 0.85);
    for k in 0..4 {
        let (a, z) = (at(k, 1.15), at(k + 1, 1.15));
        let (c, d) = (at(k + 1, 0.6) + Y * (r * 0.8), at(k, 0.6) + Y * (r * 0.8));
        let n = ((a + z) * 0.5 - p + Y * (r * 0.7)).unit();
        [a, z, c, d].into_iter().for_each(|q| emit(batch, q, n));
    }
    let _ = top;
    [at(0, 0.6), at(1, 0.6), at(2, 0.6), at(3, 0.6)].into_iter().for_each(|q| emit(batch, q + Y * (r * 0.8), Y));
}

/// The gravel as a surface of `n` by `m` pieces.
fn cloth_flat(b: &mut Builder, [x0, x1, z0, z1]: [f32; 4], (n, m): (usize, usize), paint: Paint) {
    let mid = V((x0 + x1) * 0.5, FLOOD + 0.2, (z0 + z1) * 0.5);
    let shade = shelter(mid);
    let cell = b.cell(mid, V(x0, TRACKBED - 0.05, z0), V(x1, FLOOD + 0.25, z1));
    let first = cell.batch.count();
    cell.batch.tex(paint.0, shade, 0.);
    cell.batch.color(paint.1, paint.2);
    let at = |i: usize, j: usize| {
        let (x, z) = (x0 + (x1 - x0) * i as f32 / n as f32, z0 + (z1 - z0) * j as f32 / m as f32);
        V(x, gravel(x, z), z)
    };
    let normal = |p: V| {
        const E: f32 = 0.08;
        V(gravel(p.0 - E, p.2) - gravel(p.0 + E, p.2), 2. * E, gravel(p.0, p.2 - E) - gravel(p.0, p.2 + E)).unit()
    };
    for i in 0..n {
        for j in 0..m {
            for (i, j) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                let p = at(i, j);
                emit(&mut cell.batch, p, normal(p));
            }
        }
    }
    let shape = bake::Shape::Flat { p: V(x0, FLOOD + 0.12, z0), u: X * (x1 - x0), v: Z * (z1 - z0), n: Y, step: bake::spacing(shade) };
    cell.patches.push(bake::Patch { first, count: cell.batch.count() - first, shape });
}

// ---------------------------------------------------------------- the tunnels

/// Where the round part of a tunnel begins, and how high it is.
const BOW: (f32, f32) = (FLOOR + 1.12, 2.28);

fn tunnels(b: &mut Builder) {
    let (x0, x1) = BORE;
    let (spring, rise) = BOW;
    let r = (x1 - x0) * 0.5;
    let c = (x0 + x1) * 0.5;
    let dark = Paint(CONCRETE, 0x38342e, 1.05);
    let roof = |z0: f32, z1: f32| bake::Solid::new(V(x0 - 0.3, -2.45, z0), V(x1, -2.05, z1), dark);
    for (z0, z1, face) in [(TUNNEL.0, NORTH, NORTH), (SOUTH, TUNNEL.1, SOUTH)] {
        let out = if face == NORTH { Z } else { Z * -1. };
        b.solids_for_light.push(roof(z0, z1));
        // The end, and the corners between the round and the square.
        let end = if face == NORTH { (z0 - 0.4, z0) } else { (z1, z1 + 0.4) };
        b.solids_for_light.push(bake::Solid::new(V(x0 - 0.3, TRACKBED, end.0), V(x1, -2., end.1), dark));
        barrel(b, V(x0, spring, z0), Z * (z1 - z0), X * (x1 - x0), rise, 14, dark);
        // Rings of iron that hold it, with the bolts of every segment.
        let count = ((z1 - z0) / 0.8) as i32;
        for i in 0..=count {
            let z = z0 + 0.12 + (z1 - z0 - 0.3) * i as f32 / count as f32;
            let at = |k: i32, w: f32| {
                let a = std::f32::consts::PI * k as f32 / 14.;
                V(c - a.cos() * r * w, spring + a.sin() * rise * w, z)
            };
            cluster(b, V(x0, spring, z - 0.07), V(x1, spring + rise, z + 0.07), PLATE, |batch| {
                for k in 0..14 {
                    let (p, q) = (at(k, 0.975), at(k + 1, 0.975));
                    let n = (V(c, spring, z) - (p + q) * 0.5).unit();
                    block(batch, (p + q) * 0.5, [(q - p) * 0.505, n * 0.055, Z * 0.045], (0x322a22, 1.));
                    if k % 2 == 0 {
                        bolt(batch, p + n * 0.055, n, 0.02, (0x3d3025, 1.));
                    }
                }
                for (x, s) in [(x0, 1.), (x1, -1.)] {
                    crate_of(batch, V(x.min(x + s * 0.11), TRACKBED, z - 0.045), V(x.max(x + s * 0.11), spring, z + 0.045), (0x322a22, 1.));
                }
            });
        }
        // Cables along both sides.
        let was = std::mem::replace(&mut b.fine, true);
        for i in 0..count / 2 {
            let (p, q) = (z0 + (z1 - z0) * 2. * i as f32 / count as f32, z0 + (z1 - z0) * 2. * (i + 1) as f32 / count as f32);
            for (k, y) in [-0.62, -0.44, -0.26, 0.05].into_iter().enumerate() {
                let d = 0.045 * chance((i * 5 + k as i32) as u32);
                cables(b, V(x1 - 0.14, spring + y, p), V(x1 - 0.14, spring + y, q), 0.02 + d, 1, 0.024, [0x17171a, 0x1d1a16, 0x261713, 0x141518][k]);
                if k < 2 {
                    cables(b, V(x0 + 0.14, spring + y + 0.4, p), V(x0 + 0.14, spring + y + 0.4, q), 0.03 + d, 1, 0.03, 0x18181a);
                }
            }
        }
        b.fine = was;
        // The portal: a ring of stones around the mouth, and the wall above it.
        let z = face + out.2 * 0.02;
        cluster(b, V(x0 - 0.2, spring, z - 0.06), V(x1, spring + rise + 0.4, z + 0.06), CONCRETE, |batch| {
            for k in 0..17 {
                let a = |k: f32| std::f32::consts::PI * k / 17.;
                let (from, to) = (a(k as f32 + 0.02), a(k as f32 + 0.98));
                let mid = (from + to) * 0.5;
                let dir = V(-mid.cos(), mid.sin() * rise / r, 0.);
                let across = V(mid.sin(), mid.cos(), 0.);
                let deep = if k == 8 { 0.26 } else { 0.19 };
                block(batch, V(c, spring, z) + dir * (r + deep - 0.02), [dir * deep, across * (r * (to - from) * 0.5 + 0.02), Z * 0.05], ([0x4f4a41, 0x47423a, 0x565046][k as usize % 3], 1.));
            }
        });
        let mid = V(c, spring + rise * 0.8, face + out.2 * 0.2);
        let shade = shelter(mid);
        let cell = b.cell(mid, V(x0 - 0.2, spring, face - 0.05), V(x1, -2.5, face + 0.05));
        let first = cell.batch.count();
        cell.batch.tex(BRICK, shade, 0.);
        cell.batch.color(0x4a3c34, 1.);
        for k in 0..14 {
            let at = |k: i32| {
                let a = std::f32::consts::PI * k as f32 / 14.;
                V(c - a.cos() * r, spring + a.sin() * rise, face)
            };
            let (p, q) = (at(k), at(k + 1));
            let top = -2.5;
            let (p, q) = (if k == 0 { V(x0 - 0.2, p.1, p.2) } else { p }, q);
            [p, q, V(q.0, top, q.2), V(p.0, top, p.2)].into_iter().for_each(|w| emit(&mut cell.batch, w, out));
        }
        let shape = bake::Shape::Flat { p: V(x0 - 0.2, spring, face) + out * 0.02, u: X * (x1 - x0 + 0.2), v: Y * (-2.5 - spring), n: out, step: bake::spacing(shade) };
        cell.patches.push(bake::Patch { first, count: cell.batch.count() - first, shape });
    }
    floodgate(b);
    collapse(b);
}

/// The north tunnel ends at a gate that was shut when the river came in further up the line.
fn floodgate(b: &mut Builder) {
    let z = TUNNEL.0;
    let (x0, x1) = BORE;
    let paint = Paint(PLATE, 0x33362d, 1.);
    b.slab(V(x0, TRACKBED, z), V(x1, -2.45, z + 0.06), paint);
    let c = (0x3b3f34, 1.);
    cluster(b, V(x0, TRACKBED, z), V(x1, -2.5, z + 0.24), PLATE, |batch| {
        for i in 0..5 {
            let y = TRACKBED + 0.45 + 0.85 * i as f32;
            crate_of(batch, V(x0, y - 0.06, z + 0.06), V(x1, y + 0.06, z + 0.2), c);
            crate_of(batch, V(x0, y - 0.07, z + 0.2), V(x1, y - 0.055, z + 0.23), c);
            crate_of(batch, V(x0, y + 0.055, z + 0.2), V(x1, y + 0.07, z + 0.23), c);
        }
        for i in 0..4 {
            let x = x0 + 0.5 + 1.2 * i as f32;
            crate_of(batch, V(x - 0.05, TRACKBED, z + 0.06), V(x + 0.05, -2.5, z + 0.17), c);
        }
        for i in 0..14 {
            for x in [x0 + 0.12, x1 - 0.12] {
                bolt(batch, V(x, TRACKBED + 0.3 + 0.32 * i as f32, z + 0.06), Z, 0.028, (0x45392b, 1.));
            }
        }
        handwheel(batch, V((x0 + x1) * 0.5, FLOOR + 0.55, z + 0.24), Z, 0.34, (0x5d2117, 0.9));
    });
    band(b, (V(x0, 0., z + 0.062), V(x1, 0., z + 0.062)), Z, (TRACKBED, FLOOD + 0.35), 0.12, 0.002, Paint(CONCRETE, 0x23251a, 0.5));
}

/// In the south the roof has come down, long ago and quietly. Earth, bricks and pieces of the
/// vault have slid towards the station until nothing slid any more, and close the whole tunnel.
fn collapse(b: &mut Builder) {
    let (x0, x1) = BORE;
    let c = (x0 + x1) * 0.5;
    let r = |k: i32| chance(k as u32 * 23 + 7);
    let foot = 8.9;
    let slope = V(0., 4.6, TUNNEL.1 - 0.1 - foot);
    let out = V(0., slope.2, -slope.1).unit();
    // The slope at `x`, from its foot (0) to the vault (1). Highest a little west of the middle.
    let hill = |x: f32, t: f32| {
        let side = (x - c + 0.4) / (x1 - x0);
        let tall = (0.74 * t + 0.26 * t * t) * (1. - 0.55 * side * side * (1. - t));
        let rough = (rubbed(x * 1.3, foot + 5. * t, 3.) - 0.5) * 0.62 + (rubbed(x * 4., foot + 14. * t, 8.) - 0.5) * 0.2;
        V(x, TRACKBED - 0.04 + slope.1 * tall, foot + slope.2 * t) + out * (rough * (t * 9.).min(1.))
    };
    relief(b, (V(x0, TRACKBED, foot), X * (x1 - x0), slope), out, CONCRETE, |batch| {
        let (n, m) = (22, 24);
        let at = |i: i32, k: i32| {
            let shove = if i % n == 0 || k % m == 0 { 0. } else { 0.09 };
            let (u, t) = (r(i * 31 + k * 7 + 900) - 0.5, r(i * 13 + k * 41 + 400) - 0.5);
            hill(x0 + (x1 - x0) * (i as f32 / n as f32) + shove * u, (k as f32 + shove * 8. * t) / m as f32)
        };
        for i in 0..n {
            for k in 0..m {
                let quad = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
                let face = cross(quad[2] - quad[0], quad[1] - quad[0]).unit();
                let face = if face.dot(out) < 0. { face * -1. } else { face };
                let wet = rubbed(quad[0].0 * 0.8, quad[0].2 * 0.8, 21.);
                batch.color([0x272119, 0x2e271e, 0x201c17, 0x322a21][(r(i * 5 + k * 17) * 3.99) as usize], if wet > 0.6 { 0.45 } else { 1.1 });
                quad.into_iter().for_each(|w| emit(batch, w, face));
            }
        }
    });
    // Bricks and lumps, half sunk in. The large ones have rolled furthest.
    for part in 0..6 {
        let t0 = part as f32 / 6.;
        let (p, q) = (hill(c, t0), hill(c, t0 + 1. / 6.));
        cluster(b, V(x0, p.1 - 0.3, p.2 - 0.3), V(x1, q.1 + 0.4, q.2 + 0.3), if part % 2 == 0 { CONCRETE } else { BRICK }, |batch| {
            for i in 0..26 {
                let k = part * 100 + i * 5 + 1000;
                let t = t0 + r(k) / 6. - if part == 0 { 0.06 * r(k + 9) } else { 0. };
                let p = hill(x0 + 0.12 + (x1 - x0 - 0.24) * r(k + 1), t.max(0.));
                let a = r(k + 3) * TAU_;
                let u = V(a.cos(), 0.9 * (r(k + 4) - 0.5), a.sin()).unit();
                let w = cross(u, out).unit();
                let big = r(k + 6) * r(k + 7);
                let s = (0.05 + 0.3 * big * big) * (1.15 - 0.5 * t0);
                let c = [0x2a2620, 0x302b24, 0x221f1b, 0x32231b][(r(k + 8) * 3.99) as usize];
                block(batch, p + out * (s * 0.12), [u * s, cross(w, u) * (s * 0.52), w * (s * 0.72)], (c, 1.1));
            }
        });
    }
    // Plates of the vault with the iron still in them.
    for (i, (x, t, turn, lean, (long, wide))) in [(-22.7, 0.27, 0.5, 0.25, (0.95, 0.6)), (-20.35, 0.42, -0.7, 0.75, (0.8, 0.55)), (-21.9, 0.72, 1.9, -0.2, (1.05, 0.5))].into_iter().enumerate() {
        let p = hill(x, t) + out * 0.12;
        let flat = V(f32::cos(turn), 0., f32::sin(turn));
        let u = (flat + out * lean).unit();
        let w = cross(u, out).unit();
        let n = cross(w, u).unit();
        let fat = V(1.2, 1.2, 1.2);
        cluster(b, p - fat, p + fat, CONCRETE, |batch| {
            block(batch, p, [u * long, n * 0.1, w * wide], (0x35312a, 1.1));
            block(batch, p + u * (long * 0.97) + w * (wide * 0.3), [u * 0.16, n * 0.085, w * (wide * 0.45)], (0x302c26, 1.1));
            block(batch, p + w * (wide * 0.96) - u * (long * 0.2), [u * (long * 0.4), n * 0.08, w * 0.12], (0x2c2822, 1.1));
        });
        trifles(b, p - fat, p + fat, PLATE, |batch| {
            for k in 0..5 {
                let j = i as i32 * 40 + k * 3 + 700;
                let a = p + u * (long * 0.95) + w * (wide * (k as f32 / 2.5 - 0.8)) + n * (0.05 * (r(j) - 0.5));
                let mid = a + u * (0.18 + 0.3 * r(j + 1));
                let end = mid + (u + n * (1.4 * r(j + 2) - 0.2) + w * (r(j) - 0.5)).unit() * (0.1 + 0.3 * r(j + 2));
                tube_along(batch, &[a, mid, end], 0.008, (0x4a2a18, 1.), 5, false);
            }
        });
    }
    // Two iron rings that came with it, and a rail that it has lifted.
    cluster(b, V(x0, TRACKBED, 9.), V(x1, -3., 10.8), PLATE, |batch| {
        for (p, q) in [(V(-23.5, -7.0, 9.3), V(-21.5, -4.5, 11.0)), (V(-20., -7.0, 9.0), V(-20.9, -4.1, 11.3)), (V(-23.2, -5.9, 10.2), V(-19.5, -5.5, 10.35))] {
            bar(batch, p, q, X, (0.1, 0.12), (0x3a2a1e, 1.));
        }
    });
}

// ----------------------------------------------------------------- the stairs

/// The girder over the platform would end in the air above the stairs. This one, from wall to
/// wall, takes its end: two plates with bolts, and a stone below either side.
fn yoke(b: &mut Builder) {
    let (low, high) = YOKE;
    let mid = (low + high) * 0.5;
    let paint = Paint(PLATE, 0x4a332c, 1.1); // as the ones that fittings.rs draws
    profile(b, V(low.0, mid.1, mid.2), V(high.0, mid.1, mid.2), Y, (0.4, 0.34), paint);
    let mut k = Bench::new(b, V(0., low.1, mid.2), 0.);
    for (x, s) in [(-28., 1.), (-25., -1.)] {
        k.board(V(x + s * 0.13, -0.09, 0.), V(0.3, 0.18, 0.46), 0.02, Paint(CONCRETE, 0x46413a, 1.));
        k.board(V(x + s * 0.09, -0.25, 0.), V(0.2, 0.16, 0.38), 0.02, Paint(CONCRETE, 0x46413a, 1.));
    }
    let iron = (0x3f2c25, 1.);
    cluster(b, V(-28., low.1, low.2 - 0.12), V(-25., high.1, high.2), PLATE, |batch| {
        // Stiffeners between the flanges, every half metre and at both ends of the joint.
        for i in 0..=6 {
            let x = -27.9 + 2.8 * i as f32 / 6.;
            for s in [-1., 1.] {
                crate_of(batch, V(x - 0.006, low.1 + 0.016, mid.2 + s * 0.1 - 0.09), V(x + 0.006, high.1 - 0.016, mid.2 + s * 0.1 + 0.09), iron);
            }
        }
        for s in [-1., 1.] {
            let x = -26.6 + s * 0.04;
            crate_of(batch, V(x - 0.007, low.1 + 0.04, low.2 - 0.1), V(x + 0.007, high.1 - 0.04, mid.2), iron);
            for i in 0..3 {
                bolt(batch, V(x + s * 0.007, low.1 + 0.08 + 0.09 * i as f32, low.2 - 0.05), X * s, 0.014, (0x54463a, 0.9));
            }
        }
        bolts(batch, V(-27.8, low.1, mid.2 - 0.15), V(-25.2, low.1, mid.2 - 0.15), 0.26, Y * -1., 0.013, iron);
        bolts(batch, V(-27.8, low.1, mid.2 + 0.15), V(-25.2, low.1, mid.2 + 0.15), 0.26, Y * -1., 0.013, iron);
    });
}

/// The way down from the alley.
fn stairs(b: &mut Builder) {
    // Handrails on both sides: pipes on brackets, worn bright on top.
    for (x, s) in [(-28., 1.), (-25., -1.)] {
        let p = |t: f32| V(x + s * 0.09, FLOOR + 0.92 + 6. * t, 0.55 + 12. * t);
        for part in 0..4 {
            let (a, z) = (p(part as f32 / 4.), p((part + 1) as f32 / 4.));
            cluster(b, V(a.0 - 0.09, a.1 - 0.1, a.2), V(a.0 + 0.09, z.1, z.2), PLATE, |batch| {
                rod(batch, a, z, 0.021, (0x6a6252, 0.55), 10);
                for k in 0..2 {
                    let q = a.mix(z, 0.25 + 0.5 * k as f32);
                    rod(batch, q - Y * 0.012, q - Y * 0.07 - X * (s * 0.02), 0.008, (0x3c352c, 1.), 6);
                    rod(batch, q - Y * 0.07 - X * (s * 0.02), q - Y * 0.07 - X * (s * 0.09), 0.008, (0x3c352c, 1.), 6);
                    rod(batch, q - Y * 0.07 - X * (s * 0.083), q - Y * 0.07 - X * (s * 0.09), 0.03, (0x3c352c, 1.), 8);
                }
            });
        }
    }
    // Iron on the edges of the steps, where it has not been kicked off.
    let was = std::mem::replace(&mut b.fine, true);
    for part in 0..4 {
        let z = 0.5 + 3. * part as f32;
        let y = FLOOR + 1.5 * part as f32;
        cluster(b, V(-27.95, y, z), V(-25.05, y + 1.6, z + 3.), TREAD, |batch| {
            for i in 0..6 {
                let r = chance((part * 6 + i) as u32 * 31 + 2);
                if r < 0.12 {
                    continue;
                }
                let (top, front) = (y + 0.25 * (i + 1) as f32, z + 0.5 * i as f32);
                let left = if r > 0.88 { -26.9 } else { -27.9 };
                crate_of(batch, V(left, top - 0.03, front - 0.003), V(-25.1, top + 0.004, front + 0.055), (0x453f36, 0.8));
            }
        });
    }
    b.fine = was;
}

// ------------------------------------------------- the kiosk and its neighbours

const PANEL: Paint = plain(0x2b3a33, 0.75);

/// Newspapers and tobacco, until there were none. One half is shut, in the other somebody sells
/// soup.
fn kiosk(b: &mut Builder) {
    // The side is set back a little, so that bills can stick to it.
    let (low, high) = (KIOSK.0, KIOSK.1 - X * 0.03);
    b.slab(low, V(high.0, high.1, high.2 - 0.06), Paint(PLATE, 0x2b3029, 0.95));
    // The front: a plinth, posts, a rail for the shutters. The shutters are things (clutter.rs).
    let mut k = Bench::new(b, V((low.0 + high.0) * 0.5, FLOOR, high.2 - 0.05), 0.);
    k.board(V(0., 0.09, 0.02), V(2.3, 0.18, 0.12), 0.01, STONE);
    for u in [-1.12, 0., 1.12] {
        k.board(V(u, 1.25, 0.03), V(0.07, 2.3, 0.1), 0.012, PANEL);
    }
    // The side that looks to the counter: panels, a shelf that is left, and a calendar's ghost.
    let mut k = Bench::new(b, V(high.0, FLOOR, (low.2 + high.2) * 0.5), 90.);
    for u in [-0.78, 0., 0.78] {
        k.board(V(u, 1.22, 0.008), V(0.74, 2.3, 0.03), 0.008, plain(0x232d27, 0.85));
    }
    // The roof: a frame, a fascia board with the ghosts of letters, and corrugated sheet on it.
    // For whoever walks into it the board in front belongs to the roof. The sheet is thinner.
    let (a, z) = (V(AWNING.0 .0, AWNING.1 .1 - 0.1, AWNING.0 .2), AWNING.1);
    let mid = (a + z) * 0.5;
    b.solids_for_light.push(bake::Solid::new(a, z, PANEL));
    b.slab(V(a.0, z.1 - 0.02, a.2 + 0.02), V(z.0 - 0.02, z.1, z.2 - 0.02), Paint(RIBBED, 0x3f3a31, 1.));
    let mut k = Bench::new(b, V(mid.0, a.1, z.2), 0.);
    let wide = z.0 - a.0;
    k.board(V(0., -0.02, -0.02), V(wide, 0.28, 0.035), 0.008, plain(0x24332c, 0.7));
    k.board(V(0., 0.13, 0.), V(wide + 0.03, 0.03, 0.06), 0.008, plain(0x3b2f22, 0.9));
    k.board(V(0., -0.17, 0.), V(wide + 0.03, 0.03, 0.05), 0.008, plain(0x3b2f22, 0.9));
    let mut k = Bench::new(b, V(z.0, a.1, mid.2), 90.);
    let deep = z.2 - a.2;
    k.board(V(0., -0.02, -0.02), V(deep, 0.28, 0.035), 0.008, plain(0x24332c, 0.75));
    k.board(V(0., 0.13, 0.), V(deep, 0.03, 0.06), 0.008, plain(0x3b2f22, 0.9));
    for x in [-37.2, -36., -34.8, -33.6, -32.6] {
        b.slab(V(x - 0.025, a.1 - 0.05, a.2 + 0.03), V(x + 0.025, z.1 - 0.02, z.2 - 0.04), Paint(WOOD, 0x3a2d20, 1.));
    }
    for (x, z) in [(-32.4, -18.8), (-32.4, -22.5), (-35.4, -22.5)] {
        b.slab(V(x - 0.035, FLOOR, z - 0.035), V(x + 0.035, a.1, z + 0.035), Paint(PLATE, 0x39352c, 0.9));
        b.slab(V(x - 0.09, FLOOR, z - 0.09), V(x + 0.09, FLOOR + 0.012, z + 0.09), Paint(PLATE, 0x39352c, 0.9));
    }
    counter(b);
}

/// The counter: boards from three different floors, a sheet of zinc on top.
fn counter(b: &mut Builder) {
    let (x0, x1, z0, z1) = (-35.3, -32.7, -20.6, -19.4);
    b.solids_for_light.push(bake::Solid::new(V(x0 + 0.05, FLOOR, z0 + 0.05), V(x1 - 0.05, FLOOR + 1.02, z1 - 0.05), PANEL));
    let mut k = Bench::new(b, V((x0 + x1) * 0.5, FLOOR, (z0 + z1) * 0.5), 0.);
    let n = 17;
    for i in 0..n {
        let u = -1.3 + 2.6 * (i as f32 + 0.5) / n as f32;
        let r = k.dice(i);
        let tint = [0x3b2c1f, 0x46382a, 0x2f3a33, 0x33261b][(r * 3.99) as usize];
        for s in [-1., 1.] {
            k.board(V(u, 0.51, s * (0.565 + 0.006 * r)), V(2.6 / n as f32 - 0.006, 1.0 - 0.03 * r, 0.022), 0.003, Paint(WOOD, tint, 0.95));
        }
    }
    for s in [-1., 1.] {
        for i in 0..7 {
            let r = k.dice(i + 40);
            k.board(V(s * 1.285, 0.51, -0.5 + 1.0 * i as f32 / 6.), V(0.022, 1.0 - 0.03 * r, 0.158), 0.003, Paint(WOOD, [0x3b2c1f, 0x46382a, 0x2f3a33][(r * 2.99) as usize], 0.95));
        }
    }
    k.board(V(0., 1.055, 0.), V(2.68, 0.04, 1.26), 0.008, Paint(WOOD, 0x35291d, 0.8));
    k.board(V(0., 1.083, 0.), V(2.7, 0.012, 1.28), 0.004, metal(0x6a675e, 0.5));
}

/// Two machines that took money for journeys. One of them has been opened with a crowbar.
fn ticket_machines(b: &mut Builder) {
    for (i, z) in [-14.55, -13.45].into_iter().enumerate() {
        let broken = i == 0;
        let foot = V(-37.38, FLOOR, z);
        let body = plain(if broken { 0x3b4a4e } else { 0x44565a }, 0.55);
        let trim = metal(0x55534c, 0.6);
        let mut k = Bench::new(b, foot, 90.);
        k.board(V(0., 0.05, 0.), V(0.96, 0.1, 0.72), 0.01, plain(0x1a1917, 0.9));
        k.board(V(0., 0.55, -0.02), V(0.98, 0.9, 0.74), 0.02, body);
        k.board(V(0., 1.5, -0.04), V(0.98, 0.98, 0.7), 0.02, body);
        // A band with a light in it that says what this is. It has been dark for a long time.
        k.board(V(0., 1.88, 0.32), V(0.9, 0.17, 0.05), 0.012, plain(0x8a8468, 0.35));
        // The screen leans back a little, behind scratched glass.
        let mut p = k.part(V(-0.13, 1.46, 0.315), 0., 6.);
        p.board(O, V(0.58, 0.44, 0.035), 0.012, plain(0x141413, 0.5));
        p.board(V(0., 0., 0.012), V(0.5, 0.37, 0.018), 0.004, plain(0x0a0c0d, 0.12));
        // Coins, notes, the key pad, and the tray where the ticket fell.
        k.board(V(0.32, 1.56, 0.318), V(0.2, 0.26, 0.02), 0.006, trim);
        k.board(V(0.32, 1.62, 0.33), V(0.1, 0.012, 0.012), 0.002, plain(0x0c0c0c, 0.8));
        k.board(V(0.32, 1.52, 0.33), V(0.075, 0.05, 0.02), 0.006, plain(0x1e1d1b, 0.6));
        k.board(V(0.32, 1.28, 0.32), V(0.2, 0.2, 0.02), 0.006, trim);
        for (x, y) in (0..12).map(|i| (i % 3, i / 3)) {
            k.board(V(0.268 + 0.052 * x as f32, 1.35 - 0.045 * y as f32, 0.334), V(0.036, 0.032, 0.012), 0.004, plain(0x4b483f, 0.5));
        }
        k.board(V(0., 0.98, 0.35), V(0.92, 0.035, 0.09), 0.012, trim);
        if broken {
            // The lower door hangs open, and somebody has pulled out what was worth something.
            k.board(V(0., 0.56, 0.348), V(0.82, 0.72, 0.012), 0.003, plain(0x0b0b0a, 0.9));
            let mut d = k.part(V(-0.42, 0.56, 0.36), 68., 0.);
            d.board(V(0.41, 0., 0.), V(0.8, 0.72, 0.03), 0.008, body);
            for (a, z, c) in [(V(-0.1, 0.8, 0.34), V(0.06, 0.3, 0.42), 0x5a1d17), (V(0.05, 0.78, 0.34), V(0.2, 0.22, 0.44), 0x1d2c3a), (V(0.15, 0.8, 0.34), V(0.11, 0.16, 0.47), 0x55481d), (V(0.2, 0.7, 0.34), V(0.26, 0.42, 0.4), 0x191919)] {
                k.cable(a, z, 0.08, 0.006, plain(c, 0.8));
            }
        } else {
            k.board(V(0., 0.56, 0.35), V(0.86, 0.76, 0.016), 0.006, body);
            k.board(V(0., 0.7, 0.36), V(0.44, 0.17, 0.02), 0.012, trim);
            k.board(V(0., 0.695, 0.368), V(0.36, 0.11, 0.012), 0.004, plain(0x090909, 0.9));
            k.board(V(0.36, 0.45, 0.362), V(0.03, 0.1, 0.012), 0.004, trim);
        }
    }
}

/// Signals beside the mouths of both tunnels. The one in the south still says stop.
fn signals(b: &mut Builder) {
    for (p, out, lit) in [(V(-19.45, -3.75, NORTH + 1.1), Z, false), (V(-19.6, -4.6, 3.2), Z * -1., true)] {
        let side = cross(Y, out);
        let fat = side.abs() * 0.16 + Y * 0.42 + out.abs() * 0.24;
        cluster(b, p - fat, p + fat, PLATE, |batch| {
            block(batch, p, [side * 0.13, Y * 0.36, out * 0.07], (0x1a1a18, 0.9));
            block(batch, p + X * 0.15 - out * 0.02, [X * 0.14, Y * 0.03, out * 0.03], (0x3a332a, 1.));
            for h in [-0.18, 0.16] {
                // A hood over every lens.
                let q = p + Y * h + out * 0.07;
                for k in 0..9 {
                    let at = |k: i32| {
                        let a = std::f32::consts::PI * (k as f32 / 9. * 1.3 - 0.15);
                        side * (a.cos() * 0.095) + Y * (a.sin() * 0.095)
                    };
                    let (a, z) = (at(k), at(k + 1));
                    let n = (a + z).unit();
                    batch.color(0x1d1d1b, 0.9);
                    [q + a, q + z, q + z + out * 0.15, q + a + out * 0.15].into_iter().for_each(|w| emit(batch, w, n));
                    [q + a * 0.94, q + z * 0.94, q + z * 0.94 + out * 0.15, q + a * 0.94 + out * 0.15].into_iter().for_each(|w| emit(batch, w, n * -1.));
                }
            }
        });
        for (h, on, dead) in [(-0.18, 0xff2a1c, 0x2a0b08), (0.16, 0x2cff7a, 0x0a1e12)] {
            let q = p + Y * h + out * 0.075;
            let live = lit && h < 0.;
            let skin = if live { GLOW } else { PLASTER };
            cluster(b, q - V(0.09, 0.09, 0.09), q + V(0.09, 0.09, 0.09), skin, |batch| disc(batch, q, out, 0.078, (if live { on } else { dead }, if live { 1. } else { 3.12 }), 16));
        }
    }
}

/// The name of the station in a tin box with a light in it, hung from the girder that everybody
/// sees first who comes down the stairs. The two faces are things (clutter.rs).
fn sign(b: &mut Builder) {
    let (low, high) = SIGN;
    let mid = (low + high) * 0.5;
    let half = (high - low) * 0.5;
    b.slab(low, high, plain(0x17191a, 0.6));
    let mut k = Bench::new(b, mid, 0.);
    for s in [-1., 1.] {
        // A frame around either face.
        for h in [-1., 1.] {
            k.board(V(0., h * (half.1 - 0.008), s * (half.2 + 0.008)), V(half.0 * 2. + 0.02, 0.03, 0.03), 0.005, metal(0x3a3a34, 0.7));
            k.board(V(h * (half.0 + 0.002), 0., s * (half.2 + 0.008)), V(0.03, half.1 * 2., 0.03), 0.005, metal(0x3a3a34, 0.7));
        }
        // Two rods to the girder, and the cable that feeds it.
        let u = s * (half.0 - 0.35);
        k.rod(V(u, half.1, 0.), V(u, half.1 + 0.8, 0.), 0.011, metal(0x3a3a34, 0.8));
        k.board(V(u, half.1 + 0.006, 0.), V(0.09, 0.012, 0.09), 0.003, metal(0x3a3a34, 0.8));
    }
    k.cable(V(half.0 - 0.32, half.1, 0.05), V(half.0 - 0.3, half.1 + 0.8, 0.06), 0.03, 0.006, plain(0x121211, 0.8));
}

/// What the small lamps of plan_under.rs sit in.
fn small_lamps(b: &mut Builder) {
    // A red one behind the carriage that nobody ever found the switch of, and one on the stairs.
    for (p, glow) in [(V(EAST - 0.01, -2., -15.), 0xff2c18), (V(-25.01, FLOOR + 3.3, 3.95), 0xffa858)] {
        bulkhead(b, p, X * -1., glow);
        let was = std::mem::replace(&mut b.fine, true);
        pipe(b, &[p + Y * 0.18 - X * 0.012, p - X * 0.012 + Y * 0.9], 0.011, 0.1, metal(IRON, 1.));
        b.fine = was;
    }
    // One that has burnt in the north tunnel since the trains stopped. The vault leans over there,
    // so it stands on a bracket, and its cable comes up from the others.
    let p = V(-19.4, TUNNEL_LAMP.1, TUNNEL_LAMP.2);
    bulkhead(b, p, X * -1., 0xffa858);
    cluster(b, p - V(0.02, 0.16, 0.1), p + V(0.2, 0.16, 0.1), PLATE, |batch| {
        for h in [-0.1, 0.1] {
            crate_of(batch, p + V(-0.004, h - 0.02, -0.06), p + V(0.16, h + 0.02, 0.06), (0x33291f, 1.));
        }
    });
    let was = std::mem::replace(&mut b.fine, true);
    pipe(b, &[p - Y * 0.13 - X * 0.012, p + V(0., -0.3, 0.01), p + V(0.06, -0.72, 0.05)], 0.011, 0.1, metal(IRON, 1.));
    b.fine = was;
}

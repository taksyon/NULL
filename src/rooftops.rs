//! The low roofs next to the deck, and what machines and people have left up there.
//!
//! Whoever leans on a railing of the market or of the west alley looks down on them. In the
//! west, families who cannot pay for a flat have built huts between the water tanks. In the
//! east a substation hums that feeds half the district. Both carry a mast for the power lines
//! that hang across the street. Nobody can get there (`outskirts::yards`).
use super::cityglow::Shine;
use super::skyline::{
    chance, cloth, dish, dress, lattice, pot, tank, truss, walls, work_lamp, Mason, Mirrored, Skin, Wall, BLACK, BRICK, CONCRETE, DARK,
    HOTEL, MACHINES, PLASTER, PLATE, RIBBED, RUST, STEEL,
};
use super::*;
use crate::outskirts::{self, DEPTHS};

/// Tops of the two masts, where the lines are tied (city.rs).
pub(super) const WEST_MAST: V = V(-52.8, 21., 9.);
pub(super) const EAST_MAST: V = V(53., 20., 10.);
/// Walking height of both roofs.
const Y0: f32 = -14.;

const TAR: Skin = Skin(CONCRETE, 0x34363a, 1.);
const KERB: Skin = Skin(CONCRETE, 0x6c6e70, 0.5);
const TIN: Skin = Skin(PLATE, 0x8b8f90, 0.4);

pub(super) fn yards(m: &mut Mason) {
    let [west, east] = outskirts::yards();
    shell(m, west, HOTEL, 71);
    shell(m, east, MACHINES, 83);
    let first = m.shines.len();
    village(m, west);
    substation(m, east);
    for (p, color, light) in floods() {
        flood(m, p, color, light);
    }
    // Every lamp up here is seen twice: the second time upside down in the wet felt.
    let area = |lamp: V| if lamp.0 < 0. { [west.0 .0, west.1 .0, west.0 .2, west.1 .2] } else { [east.0 .0, east.1 .0, east.0 .2, east.1 .2] };
    m.wet = m.shines[first..].iter().map(|s| Mirrored { lamp: s.p, light: s.light * 0.5, ground: Y0, area: area(s.p) }).collect();
}
/// Floodlights: where they hang, their colour, and how strong they are. traffic.rs gives each
/// a glow in the rain.
pub(super) fn floods() -> [(V, u32, f32); 5] {
    let [(w, _), (e, _)] = outskirts::yards();
    [
        // On the masts, one lamp to each side.
        (V(WEST_MAST.0 + 1.5, Y0 + 9.4, WEST_MAST.2 + 2.2), 0xffa04a, 84.),
        (V(WEST_MAST.0 - 1.3, Y0 + 7.6, WEST_MAST.2 - 1.6), 0xffa04a, 40.),
        (V(EAST_MAST.0 - 1.4, Y0 + 9.0, EAST_MAST.2 + 1.2), 0xd6e8f0, 46.),
        // Over the transformers, and at the stairs of the western house.
        (V(e.0 + 14.5, Y0 + 5.4, e.2 + 12.4), 0xffb25c, 34.),
        (V(w.0 + 5.8, Y0 + 3.6, w.2 + 22.8), 0xffb877, 15.),
    ]
}
/// A lamp in a round shade that shines straight down.
fn flood(m: &mut Mason, p: V, color: u32, light: f32) {
    m.pipe(p + Y * 0.42, p + Y * 0.12, 0.09, 0.30, 12, DARK);
    m.pipe(p + Y * 0.12, p, 0.30, 0.34, 12, DARK);
    m.disc(p + Y * 0.02, X, Z, 0.30, 12, BLACK);
    m.lantern(p, 0.17, 0.07, color, 2.4);
    m.rod(p + Y * 0.42, p + Y * 0.8, 0.03, STEEL);
    m.shines.push(Shine { p: p - Y * 0.3, light: lamps::linear(color) * light, wide: 0.9, out: Y * -1., halo: 0. });
}

/// Where steam comes out of the machines up here: place, size of a puff, how high it gets.
/// traffic.rs draws it.
pub(super) fn vents() -> Vec<(V, f32, f32)> {
    let [(w, _), (e, _)] = outskirts::yards();
    let west = |x: f32, y: f32, z: f32| V(w.0 + x, Y0 + y, w.2 + z);
    let east = |x: f32, y: f32, z: f32| V(e.0 + x, Y0 + y, e.2 + z);
    vec![
        (west(8.7, 2.3, 2.2), 0.75, 4.),
        (west(15.4, 2.3, 5.4), 0.65, 3.4),
        (west(17.4, 1.5, 12.4), 0.45, 3.),
        (west(17.6, 2.7, 16.4), 0.28, 2.2),
        (east(19.4, 8.5, 23.4), 1.3, 9.),
        (east(21., 7.6, 23.4), 1.2, 8.),
        (east(3., 2.3, 3.), 0.6, 3.4),
        (east(6., 2.3, 14.6), 0.6, 3.4),
    ]
}

/// The house below, its roof of felt and the wall around it.
fn shell(m: &mut Mason, (low, high): (V, V), style: usize, seed: i32) {
    m.fine = false;
    for (k, w) in walls(low, high).into_iter().enumerate() {
        for u in [0., w.wide - 0.7] {
            w.slab(m, (u, low.1, -0.2), (u + 0.7, high.1 - 0.04, 0.2), Skin(CONCRETE, 0x5b5e63, 0.));
        }
        let bay = m.front(&w, (0.7, w.wide - 0.7), (DEPTHS, high.1 - 0.9), 0., style, seed + k as i32, 0xe6e2da, 1.6);
        dress(m, &w, (0.7, w.wide - 0.7), (-38., high.1 - 0.9), style, bay, seed + k as i32);
        m.fine = false;
        w.slab(m, (0., high.1 - 0.9, -0.3), (w.wide, high.1, 0.12), Skin(CONCRETE, 0x64666a, 0.));
        // The parapet: some sheets of its cover have blown off.
        w.slab(m, (0., high.1, -0.34), (w.wide, high.1 + 0.78, 0.), Skin(BRICK, 0x7c655a, 0.));
        m.top = 0.35;
        let n = (w.wide / 2.4) as i32;
        for i in 0..n {
            let (a, z) = (w.wide * i as f32 / n as f32, w.wide * (i + 1) as f32 / n as f32);
            if chance(seed * 7 + k as i32 * 31 + i) > 0.12 {
                w.slab(m, (a + 0.01, high.1 + 0.78, -0.40), (z - 0.01, high.1 + 0.83, 0.06), Skin(PLATE, 0x6a7074, 0.7));
            }
        }
        m.top = 0.;
        // Gutters that spill over the edge.
        for i in 0..2 {
            let u = w.wide * (0.25 + 0.5 * i as f32);
            w.slab(m, (u - 0.12, high.1 + 0.02, -0.4), (u + 0.12, high.1 + 0.18, 0.24), RUST);
        }
    }
    // Felt in sheets, glued over each other.
    m.top = 1.25;
    m.block(V(low.0, high.1 - 0.2, low.2), V(high.0, high.1, high.2), TAR);
    m.top = 0.;
}

/// A shed: lowest corner and size, material of the walls. Its roof slopes to the east.
fn hut(m: &mut Mason, p: V, size: V, skin: Skin, roof: u32, seed: i32) {
    m.block(p, p + size, skin);
    // Sheets of the roof, each laid down a little differently, and what holds them down.
    let n = (size.2 / 0.9).ceil() as i32;
    for i in 0..n {
        let r = |k: i32| chance(seed * 97 + i * 13 + k);
        let z = p.2 - 0.2 + (size.2 + 0.3) * i as f32 / n as f32;
        let (a, b) = (V(p.0 - 0.25 - 0.2 * r(0), p.1 + size.1 + 0.32, z), V(p.0 + size.0 + 0.3 + 0.3 * r(1), p.1 + size.1 + 0.02, z));
        let along = b - a;
        let wide = Z * (1.0 + 0.1 * r(2)) + Y * (0.03 * r(3));
        let up = cross(wide, along).unit();
        let tint = [roof, 0x59574f, 0x5a463a][(r(4) * r(4) * 2.99) as usize];
        m.top = 0.3;
        m.sheet(a, along, wide, up, Skin(RIBBED, tint, 0.3));
        m.top = 0.;
        m.sheet(a - Y * 0.02, wide, along, up * -1., Skin(RIBBED, 0x3c3c3a, 0.));
    }
    m.fine = true;
    for k in 0..3 {
        let r = |j: i32| chance(seed * 101 + k * 7 + j);
        let at = p + V(size.0 * (0.2 + 0.6 * r(0)), size.1 + 0.30 - 0.2 * r(0), size.2 * (0.15 + 0.3 * k as f32 + 0.1 * r(1)));
        if k == 1 {
            tyre(m, at);
        } else {
            m.block(at - V(0.14, 0.02, 0.1), at + V(0.14, 0.12, 0.1), Skin(BRICK, 0x9a7a6a, 0.));
        }
    }
    m.fine = false;
}
/// An old tyre lying flat.
fn tyre(m: &mut Mason, p: V) {
    m.pipe(p, p + Y * 0.18, 0.30, 0.30, 12, Skin(PLATE, 0x15161a, 0.));
    m.disc(p + Y * 0.185, X, Z * -1., 0.17, 10, Skin(PLATE, 0x050506, 0.));
}
/// A window with light behind a cloth, and the light it throws on the ground.
fn window(m: &mut Mason, w: &Wall, u: f32, y: f32, (wide, tall): (f32, f32), color: u32, power: f32) {
    w.slab(m, (u - 0.06, y - 0.06, 0.), (u + wide + 0.06, y + tall + 0.06, 0.03), Skin(PLASTER, 0x6e675a, 0.));
    m.cloth_light(w.at(u, y, 0.035), w.right * wide, Y * tall, w.out, color, power);
    m.shines.push(Shine { p: w.at(u + wide * 0.5, y + tall * 0.4, 0.5), light: lamps::linear(color) * (power * 7.), wide: 0.5, out: w.out, halo: 0. });
    m.fine = true;
    for k in 1..2 {
        w.slab(m, (u + wide * k as f32 / 2. - 0.02, y, 0.035), (u + wide * k as f32 / 2. + 0.02, y + tall, 0.05), Skin(PLASTER, 0x5e584c, 0.));
    }
    w.slab(m, (u, y + tall * 0.55, 0.035), (u + wide, y + tall * 0.55 + 0.035, 0.05), Skin(PLASTER, 0x5e584c, 0.));
    m.fine = false;
}
/// Bulbs on a wire.
fn bulbs(m: &mut Mason, a: V, z: V, sag: f32, count: i32, seed: i32) {
    m.cable(a, z, sag, 0.012);
    for k in 1..count {
        let t = k as f32 / count as f32;
        let p = a + (z - a) * t - Y * (sag * 4. * t * (1. - t) + 0.10);
        m.pipe(p + Y * 0.10, p + Y * 0.03, 0.022, 0.03, 5, BLACK);
        if chance(seed * 3 + k) > 0.18 {
            m.lantern(p, 0.038, 0.045, 0xffb45c, 1.5);
            m.shines.push(Shine { p: p - Y * 0.1, light: V(1.25, 0.60, 0.18), wide: 0.25, out: O, halo: 0. });
        }
    }
}
/// A drum, standing.
fn drum(m: &mut Mason, p: V, tint: u32) {
    m.pipe(p, p + Y * 0.88, 0.29, 0.29, 12, Skin(PLATE, tint, 0.));
    for y in [0.28, 0.58, 0.86] {
        m.pipe(p + Y * y, p + Y * (y + 0.03), 0.305, 0.305, 12, Skin(PLATE, tint, 0.));
    }
    m.disc(p + Y * 0.905, X, Z * -1., 0.27, 12, Skin(PLATE, 0x0c0f12, 0.));
}
/// A plastic chair of the kind that is everywhere.
fn chair(m: &mut Mason, p: V, turn: f32, tint: u32) {
    let (s, c) = turn.sin_cos();
    let (right, ahead) = (V(c, 0., s), V(-s, 0., c));
    let at = |x: f32, y: f32, z: f32| p + right * x + Y * y + ahead * z;
    let skin = Skin(PLASTER, tint, 0.);
    for (x, z) in [(-0.21, -0.2), (0.21, -0.2), (-0.21, 0.2), (0.21, 0.2)] {
        m.pipe(at(x, 0., z * 1.15), at(x * 0.9, 0.43, z), 0.02, 0.025, 4, skin);
    }
    m.sheet(at(-0.23, 0.44, 0.24), right * 0.46, ahead * -0.46, Y, skin);
    m.sheet(at(-0.23, 0.42, -0.22), right * 0.46, ahead * 0.46, Y * -1., skin);
    for s in [1., -1.] {
        m.sheet(at(-0.22 * s, 0.44, -0.23), right * (0.44 * s), Y * 0.46 - ahead * 0.09, ahead * s, skin);
    }
}
/// A mushroom that lets air out of the house below.
fn vent(m: &mut Mason, p: V, r: f32, tall: f32) {
    m.pipe(p, p + Y * tall, r * 0.62, r * 0.62, 10, TIN);
    m.pipe(p + Y * tall, p + Y * (tall + r * 0.5), r, r, 12, TIN);
    m.pipe(p + Y * (tall + r * 0.5), p + Y * (tall + r * 0.95), r, r * 0.25, 12, TIN);
    m.pipe(p, p + Y * 0.12, r * 1.1, r * 0.8, 10, TAR);
}
/// A machine as large as a car that breathes for a whole house, with two fans on top.
fn chiller(m: &mut Mason, p: V, seed: i32) {
    let r = |k: i32| chance(seed * 113 + k);
    let (long, wide, tall) = (3.2, 1.5, 1.5);
    let tint = [0x777b78, 0x6c7064, 0x7c7468][(r(0) * 2.99) as usize];
    for (x, z) in [(-1.4, -0.6), (1.4, -0.6), (-1.4, 0.6), (1.4, 0.6)] {
        m.block(p + V(x - 0.08, 0., z - 0.08), p + V(x + 0.08, 0.35, z + 0.08), DARK);
    }
    m.top = 0.2;
    m.block(p + V(-long * 0.5, 0.35, -wide * 0.5), p + V(long * 0.5, 0.35 + tall, wide * 0.5), Skin(PLATE, tint, 0.5));
    m.top = 0.;
    for s in [-0.78, 0.78] {
        let at = p + V(s, 0.35 + tall, 0.);
        m.pipe(at, at + Y * 0.22, 0.62, 0.62, 16, Skin(PLATE, 0x5a5e5c, 0.));
        m.disc(at + Y * 0.225, X, Z * -1., 0.56, 16, BLACK);
        m.fine = true;
        for k in -2..=2 {
            let d = k as f32 * 0.2;
            let half = (0.56f32 * 0.56 - d * d).sqrt();
            m.block(at + V(-half, 0.23, d - 0.012), at + V(half, 0.25, d + 0.012), TIN);
        }
        m.fine = false;
    }
    for z in [-1., 1.] {
        for k in 0..5 {
            let y = 0.55 + k as f32 * 0.24;
            m.block(p + V(-long * 0.44, y, z * (wide * 0.5 + 0.015)), p + V(long * 0.44, y + 0.13, z * wide * 0.5), Skin(PLATE, 0x24282a, 0.));
        }
    }
    m.rod(p + V(long * 0.5 + 0.2, 0., 0.3), p + V(long * 0.5 + 0.2, 1.1, 0.3), 0.06, RUST);
    m.rod(p + V(long * 0.5 + 0.2, 1.1, 0.3), p + V(long * 0.5, 1.1, 0.3), 0.06, RUST);
}
/// A square duct on feet. `a` and `z` are the middles of its ends.
fn duct(m: &mut Mason, a: V, z: V, r: f32) {
    let d = (z - a).unit();
    let side = V(d.2, 0., d.0).abs() * r;
    m.top = 0.3;
    m.block(a - side - Y * r, z + side + Y * r, Skin(RIBBED, 0x70747a, 0.4));
    m.top = 0.;
    let n = ((z - a).len() / 1.6) as i32;
    for i in 0..=n {
        let p = a + d * ((z - a).len() * i as f32 / n as f32);
        let half = d.abs() * 0.03;
        m.block(p - side * 1.06 - Y * (r * 1.06) - half, p + side * 1.06 + Y * (r * 1.06) + half, Skin(PLATE, 0x5a5e62, 0.));
        if i % 2 == 0 {
            m.block(V(p.0, Y0, p.2) - side * 0.8 - half, V(p.0, p.1 - r, p.2) + side * 0.8 + half, DARK);
        }
    }
}
/// A television aerial: a pole with a comb on it.
fn aerial(m: &mut Mason, p: V, tall: f32, turn: f32) {
    let (s, c) = turn.sin_cos();
    let (ahead, side) = (V(s, 0., c), V(c, 0., -s));
    let top = p + Y * tall;
    m.pipe(p, top, 0.025, 0.018, 5, STEEL);
    m.pipe(top - ahead * 0.7, top + ahead * 0.7, 0.012, 0.012, 4, STEEL);
    for k in 0..7 {
        let q = top + ahead * (0.65 - 0.21 * k as f32);
        m.pipe(q - side * (0.18 + 0.045 * k as f32), q + side * (0.18 + 0.045 * k as f32), 0.007, 0.007, 4, STEEL);
    }
}
/// Birds asleep on whatever is high up.
fn pigeon(m: &mut Mason, p: V, seed: i32) {
    let turn = chance(seed) * 6.28;
    let ahead = V(turn.sin(), 0., turn.cos());
    let skin = Skin(PLASTER, [0x4a4e56, 0x3a3e46, 0x6a6560][(chance(seed + 1) * 2.99) as usize], 0.);
    m.pipe(p + Y * 0.07 - ahead * 0.17, p + Y * 0.13 + ahead * 0.07, 0.02, 0.075, 6, skin);
    m.pipe(p + Y * 0.12 + ahead * 0.05, p + Y * 0.23 + ahead * 0.09, 0.07, 0.035, 6, skin);
}
/// Planks, pallets and whatever else nobody carries down again.
fn pallet(m: &mut Mason, p: V, layers: i32, seed: i32) {
    let wood = Skin(PLASTER, 0x7d6748, 0.);
    for j in 0..layers {
        let y = 0.14 * j as f32;
        let off = V(0.1 * chance(seed + j), 0., 0.1 * chance(seed + j + 9));
        for k in 0..5 {
            m.block(p + off + V(k as f32 * 0.25, y + 0.10, 0.), p + off + V(k as f32 * 0.25 + 0.14, y + 0.125, 0.8), wood);
        }
        for k in 0..3 {
            m.block(p + off + V(0., y, k as f32 * 0.35), p + off + V(1.14, y + 0.10, k as f32 * 0.35 + 0.09), wood);
        }
    }
}

/// The western roof, where people live.
fn village(m: &mut Mason, (low, high): (V, V)) {
    let at = |x: f32, z: f32| V(low.0 + x, Y0, low.2 + z);
    let (wide, long) = (high.0 - low.0, high.2 - low.2);
    // The house on top of the stairs, with a lamp over its door.
    let p = at(1., 20.5);
    m.top = 0.4;
    m.block(p, p + V(4.4, 3., 5.), Skin(PLASTER, 0x8a8478, 0.6));
    m.top = 0.;
    m.block(p + V(-0.15, 3., -0.15), p + V(4.55, 3.2, 5.15), KERB);
    let w = walls(p, p + V(4.4, 3., 5.))[0];
    w.slab(m, (1.7, Y0, 0.), (2.7, Y0 + 2.1, 0.03), Skin(PLATE, 0x4b5a58, 0.));
    w.slab(m, (1.6, Y0, 0.), (2.8, Y0 + 2.2, 0.015), Skin(PLATE, 0x33393a, 0.));
    work_lamp(m, &w, 2.2, Y0 + 2.5, 0xffc27a);
    aerial(m, p + V(0.6, 3.2, 1.), 2.6, 0.7);
    aerial(m, p + V(3.6, 3.2, 4.2), 1.8, 2.4);
    // Water for the whole house.
    tank(m, at(4., 14.5), 1.5, 3.2);
    tank(m, at(4., 9.8), 1.5, 3.2);
    m.rod(at(4., 14.5) + Y * 0.3, at(4., 9.8) + Y * 0.3, 0.07, RUST);
    m.rod(at(5., 9.8) + Y * 0.3, at(11., 9.8) + Y * 0.3, 0.05, RUST);

    // The huts stand where the wind from the avenue does not reach. Their doors face the deck.
    let a = at(15.8, 14.6);
    hut(m, a, V(3.8, 2.3, 4.4), Skin(RIBBED, 0x6d7a72, 0.), 0x6b4d3c, 1);
    let e = walls(a, a + V(3.8, 2.3, 4.4))[0];
    window(m, &e, 0.7, Y0 + 0.95, (1.1, 0.85), 0xffa552, 0.50);
    e.slab(m, (2.5, Y0, 0.), (3.4, Y0 + 1.95, 0.04), Skin(PLASTER, 0x5a4636, 0.));
    m.lantern(e.at(2.1, Y0 + 2.0, 0.22), 0.05, 0.06, 0xffc070, 1.6);
    m.shines.push(Shine { p: e.at(2.1, Y0 + 1.9, 0.5), light: V(3.8, 1.9, 0.64), wide: 0.4, out: O, halo: 0. });
    let b = at(15.2, 20.4);
    hut(m, b, V(3., 2.1, 3.4), Skin(PLASTER, 0x74706a, 0.), 0x3f5a78, 2);
    let e = walls(b, b + V(3., 2.1, 3.4))[0];
    window(m, &e, 1.6, Y0 + 0.9, (0.9, 0.7), 0x9ad8c8, 0.30);
    e.slab(m, (0.3, Y0, 0.), (1.15, Y0 + 1.85, 0.04), Skin(RIBBED, 0x4a5652, 0.));
    let c = at(9.6, 21.2);
    hut(m, c, V(3.2, 2.2, 3.6), Skin(RIBBED, 0x77685a, 0.), 0x5c5f5a, 3);
    let e = walls(c, c + V(3.2, 2.2, 3.6))[3];
    window(m, &e, 0.9, Y0 + 0.9, (1.2, 0.8), 0xff8a6a, 0.36);
    aerial(m, a + V(0.4, 2.5, 0.4), 2.9, 1.2);
    dish(m, &walls(a, a + V(3.8, 2.3, 4.4))[2], 0.6, Y0 + 2.5, 0.3);

    // The yard between them: a table, chairs, washing, plants in whatever holds earth.
    let mast = V(WEST_MAST.0, Y0, WEST_MAST.2);
    bulbs(m, a + V(3.9, 2.2, 0.1), at(22.6, 9.4) + Y * 2.7, 0.35, 8, 5);
    bulbs(m, a + V(3.9, 2.2, 4.2), at(22.9, 24.4) + Y * 2.5, 0.35, 8, 9);
    for q in [at(22.6, 9.4), at(22.9, 24.4)] {
        m.pipe(q, q + Y * 2.8, 0.04, 0.03, 5, STEEL);
    }
    m.fine = true;
    let t = at(21.3, 17.4);
    m.block(t + V(-0.5, 0.70, -0.4), t + V(0.5, 0.74, 0.4), Skin(PLASTER, 0x7c6a50, 0.6));
    for (x, z) in [(-0.44, -0.34), (0.44, -0.34), (-0.44, 0.34), (0.44, 0.34)] {
        m.rod(t + V(x, 0., z), t + V(x, 0.7, z), 0.02, STEEL);
    }
    for (x, z, turn, tint) in [(-0.9, 0.1, 1.6, 0xb0aca0), (0.95, -0.2, 4.6, 0x7a2f2a), (0.1, 0.95, 3.3, 0xb0aca0), (1.4, 5.4, 2.2, 0x35516b)] {
        chair(m, t + V(x, 0., z), turn, tint);
    }
    for (i, z) in [1.2, 2.6, 3.9].into_iter().enumerate() {
        // Three lines from hut to hut.
        let (p, q) = (b + V(3.05, 1.95, 0.2) + V(0., 0., z - 1.2), at(22.8, 21.8 + i as f32 * 1.0) + Y * 1.9);
        m.cable(p, q, 0.12, 0.006);
        for k in 1..6 {
            if chance(i as i32 * 9 + k) > 0.3 {
                let s = k as f32 / 6.;
                let at = p + (q - p) * s - Y * (0.48 * s * (1. - s));
                cloth(m, at, (q - p).unit(), 0.36 + 0.3 * chance(k + 40), 0.5 + 0.55 * chance(k * 3 + i as i32), 40 + i as i32 * 7 + k);
            }
        }
    }
    for k in 0..7 {
        // Foam boxes with vegetables along the parapet.
        let q = at(22.5, 10.6 + k as f32 * 0.72 + if k > 3 { 1.1 } else { 0. });
        m.block(q - V(0.2, 0., 0.3), q + V(0.2, 0.26, 0.3), Skin(PLASTER, 0xb8b6ac, 0.));
        m.block(q - V(0.16, -0.2, 0.26), q + V(0.16, 0.262, 0.26), Skin(PLASTER, 0x2c231a, 0.));
        for j in 0..2 {
            pot(m, q + V(0., 0.1, -0.13 + 0.26 * j as f32), 60 + k * 2 + j);
        }
    }
    for (x, z, tint) in [(19.9, 13.7, 0x2f5170), (20.5, 13.5, 0x2f5170), (14.8, 19.7, 0x6a4a34), (12.6, 20.2, 0x37424a)] {
        drum(m, at(x, z), tint);
    }
    tyre(m, at(13.9, 19.2));
    tyre(m, at(13.9, 19.2) + Y * 0.18);
    pallet(m, at(12.2, 17.2), 4, 3);
    // A mattress against the wall, planks, a ladder.
    m.sheet(at(15.7, 16.) + Y * 0.02, Z * 1.9, V(0.18, 0.95, 0.), V(-0.95, 0.18, 0.).unit(), Skin(PLASTER, 0x8a8272, 0.));
    for k in 0..4 {
        m.block(at(9., 17.6 + k as f32 * 0.24), at(12.0 + 0.4 * chance(k), 17.75 + k as f32 * 0.24) + Y * 0.05, Skin(PLASTER, 0x7d6748, 0.4));
    }
    for s in [0., 0.4] {
        m.rod(a + V(-0.6, 0., 1. + s), a + V(-0.02, 2.7, 1. + s), 0.025, TIN);
    }
    for k in 1..8 {
        let q = a + V(-0.6 + 0.58 * k as f32 / 8., 2.7 * k as f32 / 8., 1.);
        m.rod(q, q + Z * 0.4, 0.015, TIN);
    }
    m.fine = false;

    // The other half belongs to the machines.
    for (k, (x, z)) in [(9.5, 2.2), (9.5, 5.4), (14.6, 2.2), (14.6, 5.4), (19.6, 2.6)].into_iter().enumerate() {
        chiller(m, at(x, z), k as i32);
    }
    duct(m, at(12., 0.9) + Y * 0.9, at(12., 13.) + Y * 0.9, 0.36);
    duct(m, at(12., 13.) + Y * 0.9, at(6.2, 13.) + Y * 0.9, 0.36);
    m.block(at(5., 12.4), at(6.4, 13.6) + Y * 1.6, Skin(RIBBED, 0x6a6e72, 0.4));
    skylight(m, at(2., 1.6), V(4.2, 0., 5.), 0x9fc6a8);
    for k in 0..9 {
        let r = |j: i32| chance(700 + k * 7 + j);
        let q = at(2. + r(0) * (wide - 4.), 7.4 + r(1) * 5.);
        if r(2) > 0.45 {
            vent(m, q, 0.18 + 0.16 * r(3), 0.5 + 0.8 * r(4));
        } else {
            m.pipe(q, q + Y * (1.2 + 1.4 * r(3)), 0.055, 0.055, 6, RUST);
            m.pipe(q + Y * (1.25 + 1.4 * r(3)), q + Y * (1.45 + 1.4 * r(3)), 0.12, 0.03, 7, RUST);
        }
    }
    mast_on(m, mast, WEST_MAST.1);
    // Where the mains come down from the bridge there is a pump house.
    let q = at(wide - 7.4, long - 14.2);
    m.block(q, q + V(1.6, 1.3, 1.2), Skin(PLATE, 0x5d6a5f, 0.5));
    for k in 0..14 {
        let z = low.2 + 0.6 + (long - 1.) * chance(900 + k);
        pigeon(m, V(high.0 - 0.17, Y0 + 0.84, z), k);
    }
}

/// A gable of wired glass, with the work light of the floor below in it.
fn skylight(m: &mut Mason, p: V, size: V, color: u32) {
    let (w, l) = (size.0, size.2);
    m.block(p, p + V(w, 0.4, l), KERB);
    let ridge = 1.25;
    for s in [0., 1.] {
        let foot = p + V(w * s, 0.4, 0.);
        let slope = V(w * (0.5 - s), ridge, 0.);
        let n = V(ridge * (s * 2. - 1.), w * 0.5, 0.).unit();
        let (u, v) = if s > 0. { (Z * l, slope) } else { (slope, Z * l) };
        m.glass_light(foot, u, v, n, color, 0.10);
        let bars = (l / 0.7) as i32;
        for k in 0..=bars {
            let q = foot + Z * (l * k as f32 / bars as f32);
            m.pipe(q, q + slope, 0.025, 0.025, 4, DARK);
        }
        m.pipe(foot + slope * 0.5, foot + slope * 0.5 + Z * l, 0.02, 0.02, 4, DARK);
    }
    m.rod(p + V(w * 0.5, 0.42 + ridge, 0.), p + V(w * 0.5, 0.42 + ridge, l), 0.05, DARK);
    m.shines.push(Shine { p: p + V(w * 0.5, 2.6, l * 0.5), light: lamps::linear(color) * 2.2, wide: 2., out: O, halo: 0. });
}

/// A lattice mast with three arms for lines.
fn mast_on(m: &mut Mason, foot: V, top: f32) {
    m.block(foot - V(1.7, 0., 1.7), foot + V(1.7, 0.35, 1.7), KERB);
    lattice(m, foot + Y * 0.35, top - foot.1 - 0.35, 1.25, 0.30, &[(1., 2.6), (5., 2.2), (9., 2.2)]);
    m.beacon(V(foot.0, top, foot.2), 0.1, 0.16, 0.21, 0.4);
    m.beacon(V(foot.0, foot.1 + (top - foot.1) * 0.55 - 0.1, foot.2 + 0.8), 0.05, 0.12, 0.21, 0.4);
}

/// A stack of porcelain discs that keeps the current where it belongs.
fn insulator(m: &mut Mason, p: V, tall: f32) {
    m.pipe(p, p + Y * tall, 0.05, 0.04, 6, Skin(PLATE, 0x5a4a40, 0.));
    let n = (tall / 0.16) as i32;
    for k in 0..n {
        let y = 0.08 + 0.16 * k as f32;
        m.pipe(p + Y * y, p + Y * (y + 0.06), 0.15, 0.07, 9, Skin(PLASTER, 0x7a5a4c, 0.));
    }
}
/// A transformer: a steel tank full of oil, with ribs to cool it.
fn transformer(m: &mut Mason, p: V, seed: i32) {
    let tint = [0x6f7a74, 0x757a72, 0x66706e][seed as usize % 3];
    let skin = Skin(PLATE, tint, 0.4);
    m.block(p - V(2.1, 0., 1.6), p + V(2.1, 0.3, 1.6), KERB);
    m.top = 0.2;
    m.block(p + V(-1.4, 0.4, -0.85), p + V(1.4, 2.5, 0.85), skin);
    m.top = 0.;
    for s in [-1., 1.] {
        for k in 0..12 {
            let x = -1.25 + 2.5 * k as f32 / 11.;
            m.block(p + V(x - 0.03, 0.6, s * 0.85), p + V(x + 0.03, 2.2, s * 1.32), skin);
        }
        m.rod(p + V(-1.3, 2.12, s * 1.1), p + V(1.3, 2.12, s * 1.1), 0.06, skin);
        m.rod(p + V(-1.3, 0.68, s * 1.1), p + V(1.3, 0.68, s * 1.1), 0.06, skin);
    }
    m.rod(p + V(-1.1, 3.15, -0.5), p + V(0.9, 3.15, -0.5), 0.27, skin);
    for x in [-0.8, 0.6] {
        m.rod(p + V(x, 2.5, -0.5), p + V(x, 2.95, -0.5), 0.05, skin);
    }
    for k in 0..3 {
        insulator(m, p + V(-0.8 + 0.8 * k as f32, 2.5, 0.35), 0.95);
    }
    // Its number, and a yellow sign that says what everybody knows.
    m.block(p + V(1.4, 1.5, -0.2), p + V(1.415, 1.86, 0.16), Skin(PLASTER, 0xb08a28, 0.));
}

/// The eastern roof: a substation.
fn substation(m: &mut Mason, (low, high): (V, V)) {
    let at = |x: f32, z: f32| V(low.0 + x, Y0, low.2 + z);
    let mast = V(EAST_MAST.0, Y0, EAST_MAST.2);
    mast_on(m, mast, EAST_MAST.1);
    // Transformers behind each other, bus bars over them on two portals.
    let mut tops = Vec::new();
    for (k, z) in [4.2, 9.6, 15.].into_iter().enumerate() {
        let p = at(14.4, z);
        transformer(m, p, k as i32);
        tops.push(p + V(0., 3.45, 0.35));
    }
    for x in [11., 18.] {
        for z in [1.2, 18.4] {
            lattice(m, at(x, z), 6.4, 0.28, 0.28, &[]);
        }
        truss(m, at(x, 1.2) + Y * 5.8, at(x, 18.4) + Y * 5.8, Y * 0.6, 0.045, STEEL);
        for k in 0..3 {
            let p = at(x, 3.4 + 5.4 * k as f32);
            insulator(m, p + Y * 4.9, 0.85);
            for j in 0..3 {
                let from = tops[k] + X * (-0.8 + 0.8 * j as f32);
                m.cable(from, p + V(0., 4.9, -0.5 + 0.5 * j as f32), 0.12, 0.02);
            }
        }
    }
    for k in 0..3 {
        m.cable(at(11., 3.4 + 5.4 * k as f32) + Y * 5., mast + Y * (13. + k as f32), 0.6, 0.022);
    }
    // The hut of whoever watches the needles.
    let p = at(2.4, 19.4);
    m.top = 0.3;
    m.block(p, p + V(6., 2.7, 3.6), Skin(CONCRETE, 0x7a7c7a, 0.7));
    m.top = 0.;
    m.block(p + V(-0.2, 2.7, -0.2), p + V(6.2, 2.86, 3.8), KERB);
    let sides = walls(p, p + V(6., 2.7, 3.6));
    // Facing west, to the deck.
    window(m, &sides[1], 1.6, Y0 + 1., (1.5, 0.95), 0xbfe0d2, 0.42);
    sides[3].slab(m, (0.5, Y0, 0.), (1.45, Y0 + 2.1, 0.03), Skin(PLATE, 0x7a5a24, 0.));
    work_lamp(m, &sides[3], 0.97, Y0 + 2.45, 0xffa040);
    work_lamp(m, &sides[1], 0.6, Y0 + 2.4, 0xffa040);
    chiller(m, p + V(3.4, 2.86, 1.8), 21);
    // A fence, with the wire on top cut in two places.
    for (a, d, long) in [(at(9.2, 0.6), Z, 20.), (at(9.2, 20.6), X, 14.)] {
        let n = (long / 2.5) as i32;
        for k in 0..=n {
            let q = a + d * (long * k as f32 / n as f32);
            m.rod(q, q + Y * 2.2, 0.035, STEEL);
            m.rod(q + Y * 2.2, q + Y * 2.5 - X * 0.2, 0.02, STEEL);
        }
        m.fine = true;
        for h in 0..9 {
            let y = 0.25 * h as f32 + 0.15;
            m.pipe(a + Y * y, a + d * long + Y * y, 0.006, 0.006, 4, STEEL);
        }
        m.fine = false;
    }
    // Exhausts of the generators below: three pipes as thick as a person is tall.
    for (k, x) in [19.4, 21., 22.6].into_iter().enumerate() {
        let q = at(x, 23.4);
        let tall = 8.4 - 0.9 * k as f32;
        m.pipe(q, q + Y * tall, 0.55, 0.55, 14, RUST);
        for y in [0.1, 3., 6., tall - 0.25] {
            m.pipe(q + Y * y, q + Y * (y + 0.12), 0.62, 0.62, 14, DARK);
        }
        m.disc(q + Y * (tall + 0.005), X, Z * -1., 0.5, 12, BLACK);
    }
    duct(m, at(4.6, 1.6) + Y * 0.7, at(4.6, 16.) + Y * 0.7, 0.30);
    for (x, z) in [(2.2, 3.), (2.2, 7.4), (6.8, 14.6)] {
        chiller(m, at(x, z), x as i32 + z as i32);
    }
    tank(m, at(21.6, 6.), 1.4, 3.);
    for k in 0..7 {
        let r = |j: i32| chance(800 + k * 7 + j);
        vent(m, at(1. + r(0) * 7.4, 8.6 + r(1) * 7.6), 0.16 + 0.15 * r(2), 0.45 + 0.6 * r(3));
    }
    m.fine = true;
    // Drums of cable, pallets, barrels.
    for (x, z, r) in [(6.6, 11.2, 0.75), (7.4, 9.6, 0.6)] {
        let q = at(x, z) + Y * r;
        for s in [-0.4, 0.4] {
            m.pipe(q + Z * (s - 0.03), q + Z * (s + 0.03), r, r, 16, Skin(PLASTER, 0x7d6748, 0.));
        }
        m.pipe(q - Z * 0.4, q + Z * 0.4, r * 0.62, r * 0.62, 14, BLACK);
    }
    pallet(m, at(1.2, 12.4), 5, 8);
    for (x, z, tint) in [(1.2, 14.8, 0x6a4a34), (1.9, 15., 0x3a4a56), (8.6, 21.4, 0x8a6a24)] {
        drum(m, at(x, z), tint);
    }
    for k in 0..12 {
        let z = low.2 + 0.6 + (high.2 - low.2 - 1.) * chance(950 + k);
        pigeon(m, V(low.0 + 0.17, Y0 + 0.84, z), 50 + k);
    }
    m.fine = false;
}

//! What stands in the back rooms of the laboratories and the archive: vessels that keep things
//! cold, medicine behind glass, screens for the last bit of dignity, and shelves with glasses
//! that nobody ever came back for.
//!
//! gear.rs says where each piece stands and what of it is solid, parts.rs has the small parts.
use super::parts::*;
use super::*;
use level::plans::gear::{Gear, Unit, UNITS};
use std::f32::consts::{PI, TAU};

pub fn build(b: &mut Builder) {
    for unit in UNITS {
        piece(b, unit);
    }
}
/// One of them, if it is described in this file.
pub fn piece(b: &mut Builder, unit: &Unit) {
    let k = &mut bench(b, unit);
    match unit.what {
        Gear::Cryo(linked) => cryo(k, linked),
        Gear::Jars(side) => jars(k, side),
        Gear::Cupboard => cupboard(k),
        Gear::Preptable => preptable(k),
        Gear::Screen => screen(k),
        _ => {}
    }
    k.b.fine = false;
}

/// A vessel for what has to stay at minus 196 degrees: two walls with nothing in between, a
/// plug as thick as an arm, and ice wherever the cold gets out. `linked` if a hose leads to the
/// next one, 1.4 m to the right.
fn cryo(k: &mut Bench, linked: bool) {
    let steel = metal(0x9ba2a3, 0.56);
    let r = 0.452;
    for i in 0..4 {
        let a = 0.785 + i as f32 * TAU / 4.;
        let turn = k.dice(i + 60) * 300.;
        k.castor(V(a.cos() * 0.36, 0., a.sin() * 0.36), 0.05, turn);
    }
    k.lathe(V(0., 0.10, 0.), &[(0.36, 0.), (r - 0.02, 0.004), (r + 0.006, 0.02), (r + 0.006, 0.05), (r - 0.02, 0.06)], IRON, 36);
    // The shell, with two beads rolled into it so that it does not dent.
    let bead = |h: f32| [(r, h - 0.022), (r + 0.007, h - 0.012), (r + 0.007, h + 0.012), (r, h + 0.022)];
    let mut shell = vec![(r - 0.02, 0.05), (r, 0.075)];
    shell.extend(bead(0.36));
    shell.extend(bead(0.86));
    // The shoulder in small steps, or a lamp would be reflected with a hard edge.
    shell.extend((0..=9).map(|i| {
        let a = i as f32 / 9. * PI * 0.5;
        (r - 0.17 * (1. - a.cos()), 1.00 + 0.15 * a.sin())
    }));
    shell.extend([(0.255, 1.158), (0.255, 1.20)]);
    k.lathe(V(0., 0.10, 0.), &shell, steel, 40);
    // Ice around the neck, thicker on the side where the lid does not close.
    k.loft(plain(0xb4bec1, 0.95), (28, 5), (7, 5), 0., &|s, t| {
        let a = -s * TAU;
        let lump = 0.012 * (a * 5. + 1.).sin() + 0.009 * (a * 11.).sin() + 0.02 * (a * 0.5 + 0.6).sin().abs();
        let q = t * PI * 0.5;
        let wide = 0.262 + (0.075 + lump) * q.cos();
        V(a.cos() * wide, 1.262 + (0.018 + lump * 0.7) * q.sin() - 0.012 * (1. - t), a.sin() * wide)
    });
    // The lid: a white hat with a plug below, a bar to lift it and a spring that does it for one.
    let mut lid = k.part(V(0., 1.292, -0.24), 0., -2.2);
    let hat = V(0., 0., 0.24);
    lid.lathe(hat, &[(0.27, 0.), (0.30, 0.006), (0.306, 0.02), (0.306, 0.055), (0.294, 0.072), (0.20, 0.086), (0., 0.09)], plain(0x8f938e, 0.5), 36);
    lid.lathe(hat, &[(0.308, 0.028), (0.311, 0.031), (0.311, 0.036), (0.308, 0.039)], RUBBER, 36);
    lid.bar(hat + V(-0.11, 0.086, 0.12), hat + V(0.11, 0.086, 0.12), Y * 0.05, 0.010, CHROME);
    lid.block(hat + V(0., 0.045, 0.310), V(0.05, 0.05, 0.018), BRUSHED);
    lid.stick(MEMO.cell(2, 2, 2), hat + V(-0.09, 0.0885, -0.05), (V(0.97, 0., 0.24) * 0.10, V(0.24, -0.02, -0.97) * 0.10), 0xc9b878, 1.);
    for s in [-1., 1.] {
        k.block(V(s * 0.07, 1.27, -0.30), V(0.022, 0.09, 0.05), ZINC);
    }
    k.pin(V(-0.07, 1.30, -0.305), V(0.07, 1.30, -0.305), 0.008, CHROME);
    k.pin(V(0.13, 1.18, -0.36), V(0.13, 1.33, -0.20), 0.009, BRUSHED);
    // Its panel on a post, turned to whoever comes to look.
    k.pin(V(0.30, 1.14, -0.27), V(0.30, 1.56, -0.27), 0.013, IRON);
    let mut p = k.part(V(0.30, 1.60, -0.25), 6., -14.);
    p.board(V(0., 0., 0.), V(0.27, 0.185, 0.075), 0.008, plain(0x7d807b, 0.55));
    p.print(TANK, V(0., 0., 0.0382), (0.256, 0.1664));
    k.b.fine = true;
    k.hose(&[V(0.30, 1.53, -0.28), V(0.33, 1.44, -0.33), V(0.36, 1.28, -0.33), V(0.40, 1.06, -0.30), V(0.42, 0.60, -0.28), V(0.40, 0.14, -0.27)], 0.006, RUBBER);
    // A tube that shows how much is left, along the front.
    let g = |h: f32, out: f32| {
        let a = 0.42f32;
        V(-a.sin() * (r + out), h, a.cos() * (r + out))
    };
    k.pin(g(0.30, 0.035), g(1.02, 0.035), 0.009, plain(0x6f8a86, 0.12));
    for h in [0.29, 1.03] {
        k.pin(g(h, -0.01), g(h, 0.036), 0.012, metal(0x8f7c4e, 0.45));
        k.drum(g(h - 0.02, 0.035), g(h + 0.02, 0.035), (0.014, 0.014), metal(0x8f7c4e, 0.45), 10);
    }
    k.b.fine = false;
    k.wrap(TANK_LABEL, V(0., 0.60, 0.), r + 0.0012, (0., 0.23), (-14.5, 14.5), 5);
    // The valve on its shoulder. Safety valve to the left, filling to the right, all white.
    let brass = metal(0x8f7c4e, 0.45);
    let v = V(-0.26, 1.235, -0.20);
    k.pin(V(v.0, 1.15, v.2), v + Y * 0.10, 0.016, brass);
    k.drum(v + Y * 0.02, v + Y * 0.06, (0.030, 0.030), brass, 10);
    k.pin(v + V(0., 0.05, 0.), v + V(-0.07, 0.05, 0.02), 0.011, brass);
    k.drum(v + V(-0.07, 0.035, 0.02), v + V(-0.07, 0.12, 0.02), (0.017, 0.012), metal(0x7a2a20, 0.5), 10);
    k.hoop(v + Y * 0.115, (X, Z), 0.036, 0.006, plain(0x24507e, 0.6));
    let f = V(0.08, 1.235, -0.335);
    k.pin(V(f.0, 1.13, f.2), f, 0.018, brass);
    if linked {
        // Braided steel to the neighbour, with a sleeve of ice at both ends.
        let far = V(1.4 - 0.26, 1.285, -0.20);
        let way = [f, f + V(0.05, 0.11, 0.01), V(0.42, 1.33, -0.30), V(0.70, 1.20, -0.27), V(0.98, 1.26, -0.22), far + V(-0.05, 0.05, 0.), far];
        k.hose(&way, 0.020, metal(0x868c8e, 0.55));
        ice(k, f + V(0.03, 0.05, 0.01), V(0.30, 1.345, -0.31), 0.036);
        ice(k, V(0.99, 1.27, -0.22), far + V(-0.02, 0.05, 0.), 0.032);
    } else {
        k.hose(&[f, f + V(-0.02, 0.12, -0.02), f + V(-0.10, 0.17, -0.09), f + V(-0.16, 0.02, -0.14), V(-0.10, 0.60, -0.50), V(-0.12, 0.12, -0.52), V(-0.30, 0.025, -0.56), V(-0.52, 0.022, -0.55)], 0.018, metal(0x868c8e, 0.55));
        ice(k, f + V(-0.01, 0.05, -0.01), f + V(-0.11, 0.14, -0.10), 0.034);
    }
}
/// A crust of frost around a pipe from `a` to `b`.
fn ice(k: &mut Bench, a: V, b: V, r: f32) {
    let along = (b - a).unit();
    let side = cross(along, if along.1.abs() < 0.9 { Y } else { X }).unit();
    let up = cross(along, side);
    k.loft(plain(0xb9c3c6, 1.0), (8, 10), (4, 5), 0., &|s, t| {
        let q = -t * TAU;
        let end = (1. - (2. * s - 1.).powi(6)).max(0.).sqrt();
        let lump = 1. + 0.22 * (q * 3. + s * 9.).sin() + 0.14 * (q * 5. - s * 17.).sin();
        a + (b - a) * s + (side * q.cos() + up * q.sin()) * (r * lump * end.max(0.12))
    });
}

/// How long the shelves of the unclaimed are, how high, and how deep.
const SHELF: V = V(3.0, 1.88, 0.66);
/// Glasses in frames of steel, on both sides. In each of them is an evening, a name or a face,
/// kept in salt water with a little current in its foot. Most have gone out.
fn jars(k: &mut Bench, side: u8) {
    let (w, h, d) = (SHELF.0, SHELF.1, SHELF.2);
    let frame = plain(0x39423f, 0.7);
    let steel = metal(0x5d6468, 0.62);
    let bays = 3;
    let bay = (w - 0.04) / bays as f32;
    for i in 0..=bays {
        let x = -w * 0.5 + 0.02 + bay * i as f32;
        for s in [-1., 1.] {
            // Posts with a row of holes, bent from sheet steel.
            k.blocks(prints::SMOOTH, &[
                (V(x, h * 0.5, s * (d * 0.5 - 0.004)), V(0.040, h, 0.006), frame.1, frame.2),
                (V(x + if i == bays { 0.017 } else { -0.017 }, h * 0.5, s * (d * 0.5 - 0.022)), V(0.006, h, 0.036), frame.1, frame.2),
                (V(x, 0.004, s * (d * 0.5 - 0.03)), V(0.07, 0.008, 0.07), frame.1, frame.2),
            ]);
            k.b.fine = true;
            let holes: Vec<(V, V, u32, f32)> = (0..23).map(|j| (V(x, 0.06 + 0.08 * j as f32, s * (d * 0.5 - 0.0008)), V(0.009, 0.018, 0.001), 0x060707, 1.)).collect();
            k.blocks(prints::SMOOTH, &holes);
            k.b.fine = false;
        }
    }
    // Wire in the middle, so that nobody on the other side can reach through.
    k.mesh(V(-w * 0.5 + 0.03, 0.10, 0.), (w - 0.06, h - 0.12), plain(0x2a3032, 0.8));
    let rows = [0.085, 0.435, 0.785, 1.135, 1.485];
    for (row, y) in rows.into_iter().chain([h - 0.02]).enumerate() {
        // Sheets sag under what they carry.
        k.board(V(0., y - 0.010, 0.), V(w - 0.01, 0.020, d - 0.016), 0.003, steel);
        for s in [-1., 1.] {
            k.block(V(0., y - 0.022, s * (d * 0.5 - 0.006)), V(w - 0.012, 0.044, 0.008), frame);
        }
        if row == 5 {
            break;
        }
        for s in [-1., 1.] {
            for i in 0..bays {
                shelf(k, V(-w * 0.5 + 0.02 + bay * (i as f32 + 0.5), y, s * (d * 0.5 - 0.105)), s, bay, row as i32 * 40 + i * 7 + if s > 0. { 900 } else { 0 } + side as i32 * 3000);
            }
        }
    }
    // Above both sides hangs the word for all of them.
    for s in [-1., 1.] {
        let mut p = k.part(V(0., h + 0.075, s * (d * 0.5 - 0.03)), if s > 0. { 0. } else { 180. }, 0.);
        p.board(O, V(0.86, 0.146, 0.010), 0.003, frame);
        p.print(UNCLAIMED, V(0., 0., 0.0058), (0.84, 0.1365));
        for u in [-0.36, 0.36] {
            p.block(V(u, -0.05, -0.012), V(0.022, 0.12, 0.010), ZINC);
        }
    }
    // The end of the row says which years.
    for s in [-1., 1.] {
        let out = s * (w * 0.5 + 0.0012);
        k.mesh(V(0., 0., 0.), (0.01, 0.01), frame);
        k.board(V(s * (w * 0.5 - 0.004), 1.30, 0.), V(0.006, 0.34, 0.30), 0.002, frame);
        k.stick(AISLES.cell((side as usize * 2 + (s > 0.) as usize) % 4, 4, 1), V(out, 1.33, 0.), (Z * (-s * 0.24), Y * 0.24), 0xc4c2b6, 1.);
    }
}
/// One bay of one shelf: seven glasses if nobody took any.
fn shelf(k: &mut Bench, mid: V, s: f32, bay: f32, seed: i32) {
    const SIDES: usize = 10;
    let r = |i: i32, n: i32| chance((seed * 31 + i * 7 + n * 1013 + 77) as u32);
    let mut stand: Vec<(V, f32, Option<(u32, f32)>, bool)> = Vec::new();
    for i in 0..7 {
        if r(i, 0) > 0.90 {
            continue; // somebody did come back
        }
        let x = mid.0 - bay * 0.5 + bay * (i as f32 + 0.5) / 7. + 0.018 * (r(i, 1) - 0.5);
        let z = mid.2 + s * 0.026 * (r(i, 2) - 0.6);
        // Two of five still glow. Blue is what all of them become. The warm ones came in last.
        let light = match r(i, 3) {
            a if a < 0.52 => None,
            a if a < 0.90 => Some(([0x2c7c98, 0x357f8c, 0x2a6486][(r(i, 4) * 2.99) as usize], 0.35 + 0.65 * r(i, 5))),
            a if a < 0.97 => Some((0x9a5a1c, 0.4 + 0.5 * r(i, 5))),
            _ => Some((0x8a3048, 0.5 + 0.4 * r(i, 5))),
        };
        stand.push((V(x, mid.1, z), 0.042 + 0.002 * r(i, 6), light, r(i, 7) > 0.93));
    }
    if stand.is_empty() {
        return;
    }
    let world: Vec<(V, f32, Option<(u32, f32)>, bool)> = stand.iter().map(|&(p, r, l, o)| (k.at(p.0, p.1, p.2), r, l, o)).collect();
    let reach = (k.way(bay, 0., 0.)).abs() + (k.way(0., 0., 0.12)).abs() + Y * 0.27;
    let c = k.at(mid.0, mid.1 + 0.135, mid.2);
    // Feet of black resin with a ring of steel, and lids.
    k.b.round(c, reach, prints::SMOOTH, |batch| {
        for &(p, r, _, open) in &world {
            batch.color(0x121416, 0.45);
            stick(batch, p, p + Y * 0.030, (r + 0.006, r + 0.004), SIDES, false, true);
            batch.color(0x6d7478, 2.45);
            stick(batch, p + Y * 0.030, p + Y * 0.036, (r + 0.004, r + 0.002), SIDES, false, false);
            if !open {
                stick(batch, p + Y * 0.214, p + Y * 0.236, (r + 0.004, r + 0.004), SIDES, true, true);
                batch.color(0x17191b, 0.5);
                stick(batch, p + Y * 0.236, p + Y * 0.250, (0.017, 0.014), 8, false, true);
            }
        }
    });
    // What is in them: a stem with a slip of silicon at its end, seen as a shadow.
    k.b.round(c, reach, prints::SMOOTH, |batch| {
        batch.color(0x0a0c0d, 0.8);
        for (i, &(p, ..)) in world.iter().enumerate() {
            let lean = V(0.012 * (chance((seed + i as i32) as u32) - 0.5), 0.13, 0.);
            stick(batch, p + Y * 0.03, p + lean, (0.0045, 0.0035), 5, false, false);
            stick(batch, p + lean, p + lean + Y * 0.034, (0.013, 0.011), 6, true, true);
        }
    });
    // The light starts at the foot and does not get far.
    if world.iter().any(|j| j.2.is_some()) {
        k.b.round(c, reach, GLOW, |batch| {
            for &(p, r, light, _) in &world {
                let Some((tint, much)) = light else { continue };
                let dim = |t: f32| {
                    let part = |n: u32| (((tint >> n & 255) as f32 * t) as u32) << n;
                    part(16) | part(8) | part(0)
                };
                // Three rings, each darker than the one below.
                let steps = [(0.036, 0.95), (0.058, 0.62), (0.105, 0.30), (0.05 + 0.15 * much, 0.13)];
                for w in 0..3 {
                    let ((h0, a), (h1, b)) = (steps[w], steps[w + 1]);
                    if h1 <= h0 {
                        continue;
                    }
                    for n in 0..SIDES {
                        let out = |n: usize| {
                            let q = (n % SIDES) as f32 * TAU / SIDES as f32;
                            V(q.cos(), 0., q.sin())
                        };
                        for (n, h, t) in [(n, h0, a), (n, h1, b), (n + 1, h1, b), (n + 1, h0, a)] {
                            batch.color(dim(t * (0.5 + 0.5 * much)), 1.);
                            emit(batch, p + out(n) * (r - 0.004) + Y * h, out(n));
                        }
                    }
                }
                let top = steps[3].0.max(steps[2].0);
                batch.color(dim(0.34), 1.);
                stick(batch, p + Y * (top - 0.0015), p + Y * top, (r - 0.004, r - 0.004), SIDES, false, true);
            }
        });
    }
    for (p, r, ..) in &stand {
        k.blown(*p, &[(*r, 0.032), (*r, 0.216)], SIDES);
    }
    // Labels, written by hand and by many.
    k.b.fine = true;
    for (i, (p, r, ..)) in stand.iter().enumerate() {
        let cell = (seed as usize * 3 + i * 5) % 16;
        let turn = if s > 0. { 0. } else { 180. } + 34. * (chance((seed + i as i32 * 3 + 5) as u32) - 0.5);
        k.wrap(NAMES.cell(cell, 8, 2), *p, r + 0.0008, (0.128, 0.150), (turn - 40., turn + 40.), 3);
    }
    let wide = 0.11;
    for i in 0..2 {
        let u = mid.0 + bay * (i as f32 - 0.5) * 0.5;
        let cell = (seed as usize + i * 7) % 16;
        k.stick(TAPES.cell(cell % 8, 1, 8), V(u, mid.1 - 0.022, mid.2 + s * 0.1036), (X * (s * wide), Y * 0.026), 0xb8b2a0, 1.);
    }
    k.b.fine = false;
}

/// Medicine behind glass. The lock was broken so often that they gave up on it.
fn cupboard(k: &mut Bench) {
    let (w, h, d) = (1.20, 1.98, 0.46);
    let case = plain(0x858a85, 0.5);
    let (low, high) = (0.70, 1.90);
    for s in [-1., 1.] {
        k.board(V(s * (w * 0.5 - 0.012), h * 0.5 + 0.03, 0.), V(0.024, h - 0.06, d - 0.02), 0.004, case);
        for z in [-1., 1.] {
            k.block(V(s * (w * 0.5 - 0.04), 0.03, z * (d * 0.5 - 0.05)), V(0.04, 0.06, 0.04), IRON);
        }
    }
    k.board(V(0., h - 0.02, 0.), V(w, 0.04, d), 0.006, case);
    k.board(V(0., 0.075, 0.), V(w - 0.04, 0.03, d - 0.03), 0.003, case);
    k.board(V(0., h * 0.5, -d * 0.5 + 0.02), V(w - 0.04, h - 0.10, 0.012), 0.003, plain(0x6d726e, 0.6));
    k.board(V(0., low - 0.03, 0.), V(w - 0.045, 0.024, d - 0.03), 0.003, case);
    let shelves = [low, 1.10, 1.50];
    k.b.fine = true;
    for y in shelves.into_iter().skip(1) {
        k.block(V(0., y - 0.006, 0.), V(w - 0.05, 0.012, d - 0.08), metal(0x868c8e, 0.5));
    }
    // Packets in stacks and rows, brown bottles, dressings. Whoever took one never tidied up.
    for (row, y) in shelves.into_iter().enumerate() {
        let mut x = -w * 0.5 + 0.06;
        let mut i = 0;
        while x < w * 0.5 - 0.10 {
            let n = row as i32 * 40 + i;
            let (a, b, c) = (k.dice(n + 100), k.dice(n + 200), k.dice(n + 300));
            if a < 0.62 {
                let size = V(0.075 + 0.035 * b, 0.075 + 0.030 * c, 0.05);
                let stack = 1 + (c * 2.9) as i32;
                let deep = 0.09 - 0.10 * b;
                for j in 0..stack {
                    packet(k, V(x + size.0 * 0.5, y + size.1 * (j as f32 + 0.5), deep + 0.012 * k.dice(n + j * 9 + 400)), size, 7. * (k.dice(n + j * 11 + 500) - 0.5), (n * 7 + (j > 1) as i32) as usize);
                }
                x += size.0 + 0.008 + 0.05 * (a * 9.).fract().powi(3);
            } else if a < 0.86 {
                for j in 0..2 {
                    let p = V(x + 0.05, y, 0.10 - 0.13 * j as f32);
                    k.bottle(p, (n * 5 + j) as usize);
                }
                x += 0.108;
            } else {
                x += 0.12;
            }
            i += 1;
        }
    }
    k.b.fine = false;
    // Two doors of glass, one of them never quite shut. Two of steel below.
    for (s, ajar) in [(-1.0f32, 0.), (1., 11.)] {
        let wide = w * 0.5 - 0.016;
        let mut q = k.part(V(s * (w * 0.5 - 0.012), 0., d * 0.5 - 0.006), if s < 0. { ajar } else { -ajar }, 0.);
        let u = -s * wide * 0.5;
        let frame = |x: f32, y: f32, a: f32, b: f32| (V(u + x, y, 0.), V(a, b, 0.020), case.1, case.2);
        q.blocks(prints::SMOOTH, &[
            frame(-wide * 0.5 + 0.022, (low + high) * 0.5, 0.044, high - low),
            frame(wide * 0.5 - 0.022, (low + high) * 0.5, 0.044, high - low),
            frame(0., low + 0.022, wide - 0.088, 0.044),
            frame(0., high - 0.022, wide - 0.088, 0.044),
        ]);
        q.pane(V(u - wide * 0.5 + 0.044, low + 0.044, 0.002), (wide - 0.088, high - low - 0.088));
        let inner = -s * (wide - 0.022);
        q.block(V(inner, 1.28, 0.018), V(0.018, 0.10, 0.018), BRUSHED);
        let mut q = k.part(V(s * (w * 0.5 - 0.012), 0., d * 0.5 - 0.006), 0., 0.);
        q.board(V(u, 0.375, 0.), V(wide, 0.56, 0.020), 0.003, case);
        q.block(V(inner, 0.56, 0.018), V(0.018, 0.10, 0.018), BRUSHED);
        if s > 0. {
            q.print(SIGN_BIO, V(u, 0.42, 0.0104), (0.13, 0.13));
        } else {
            q.print(GRILLE, V(u, 0.20, 0.0104), (0.30, 0.14));
        }
    }
    k.stick(MEMO.cell(3, 2, 2), V(-0.17, 1.62, d * 0.5 + 0.0062), (V(0.998, 0.06, 0.) * 0.10, V(-0.06, 0.998, 0.) * 0.10), 0xc9b878, 1.);
    // On top of it: what did not fit in.
    for (u, z, n, yaw) in [(-0.36, 0.02, 3, 8.), (-0.18, -0.03, 9, -14.), (0.36, 0., 12, 21.)] {
        packet(k, V(u, h + 0.055, z), V(0.16, 0.11, 0.12), yaw, n);
    }
}
/// A carton with its name on the front and on both sides.
fn packet(k: &mut Bench, mid: V, size: V, yaw: f32, which: usize) {
    let mut q = k.part(mid, yaw, 0.);
    q.block(O, size, plain([0x9a9b95, 0x8f989a, 0x9a9587, 0x889599, 0x978d88, 0x9a9b95, 0x8e948b, 0x989891][which % 8], 0.75));
    q.print(PACKETS.cell(which % 16, 8, 2), V(0., 0., size.2 * 0.5 + 0.0008), (size.0, size.1));
}

/// A table of steel where the trolleys are loaded for the night.
fn preptable(k: &mut Bench) {
    let (w, d, h) = (1.9, 0.75, 0.90);
    let steel = metal(0x858c8f, 0.42);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.pin(V(x * (w * 0.5 - 0.05), 0.02, z * (d * 0.5 - 0.05)), V(x * (w * 0.5 - 0.05), h - 0.04, z * (d * 0.5 - 0.05)), 0.019, steel);
            k.drum(V(x * (w * 0.5 - 0.05), 0., z * (d * 0.5 - 0.05)), V(x * (w * 0.5 - 0.05), 0.03, z * (d * 0.5 - 0.05)), (0.026, 0.021), RUBBER, 12);
        }
    }
    k.board(V(0., h - 0.02, 0.), V(w, 0.04, d), 0.010, steel);
    k.board(V(0., 0.24, 0.), V(w - 0.08, 0.022, d - 0.08), 0.006, steel);
    k.board(V(0., h + 0.045, -d * 0.5 + 0.008), V(w, 0.09, 0.014), 0.004, steel);
    // Below: cartons, one of them open, and a canister.
    for (u, z, size, yaw, n) in [(-0.62, 0.02, V(0.42, 0.30, 0.34), 5., 1), (-0.17, -0.06, V(0.36, 0.24, 0.30), -8., 6), (-0.15, -0.05, V(0.30, 0.18, 0.26), 11., 10)] {
        let y = if n == 10 { 0.251 + 0.24 + 0.09 } else { 0.251 + size.1 * 0.5 };
        let mut q = k.part(V(u, y, z), yaw, 0.);
        q.board(O, size, 0.004, plain(0x6e5a42, 1.));
        q.block(V(0., size.1 * 0.5 + 0.0006, 0.), V(0.05, 0.001, size.2), plain(0x86755a, 0.5));
        q.print(PACKETS.cell(n, 8, 2), V(0.06, 0.02, size.2 * 0.5 + 0.0006), (0.12, 0.12));
    }
    for (i, u) in [0.30, 0.46, 0.66].into_iter().enumerate() {
        k.lathe(V(u, 0.251, 0.05 - 0.06 * i as f32), &[(0.062, 0.), (0.070, 0.012), (0.070, 0.20), (0.055, 0.235), (0.022, 0.25), (0.022, 0.285), (0.03, 0.286), (0.03, 0.31), (0., 0.312)], plain([0x7b8387, 0x84643a, 0x7b8387][i], 0.4), 16);
    }
    // On top: trays with what goes round tonight, and somebody's list.
    k.b.fine = true;
    for (i, u) in [-0.66, -0.24].into_iter().enumerate() {
        let mut t = k.part(V(u, h, 0.06), [4., -7.][i], 0.);
        t.blocks(prints::SMOOTH, &[
            (V(0., 0.004, 0.), V(0.36, 0.006, 0.25), 0x868c8e, 2.4),
            (V(0., 0.014, 0.125), V(0.36, 0.026, 0.004), 0x868c8e, 2.4),
            (V(0., 0.014, -0.125), V(0.36, 0.026, 0.004), 0x868c8e, 2.4),
            (V(0.18, 0.014, 0.), V(0.004, 0.026, 0.25), 0x868c8e, 2.4),
            (V(-0.18, 0.014, 0.), V(0.004, 0.026, 0.25), 0x868c8e, 2.4),
        ]);
        t.vials(V(-0.08, 0.008, 0.02), (6, 5), 3., i == 0);
        for j in 0..5 {
            // Little cups of paper, each with somebody's sleep in it.
            t.lathe(V(0.04 + 0.05 * (j % 3) as f32, 0.008, -0.07 + 0.055 * (j / 3) as f32), &[(0.014, 0.), (0.019, 0.032)], plain(0x9a988c, 0.9), 10);
        }
    }
    packet(k, V(0.20, h + 0.05, -0.18), V(0.13, 0.10, 0.09), 12., 0);
    packet(k, V(0.35, h + 0.05, -0.20), V(0.13, 0.10, 0.09), -5., 0);
    packet(k, V(0.21, h + 0.15, -0.19), V(0.13, 0.10, 0.09), 24., 0);
    k.bottle(V(0.56, h, -0.16), 2);
    k.bottle(V(0.67, h, -0.20), 7);
    k.stick(ROTA, V(0.44, h + 0.0012, 0.12), (V(0.98, 0., 0.17) * 0.21, V(0.17, 0., -0.98) * 0.297), 0xb4b0a2, 1.);
    k.pin(V(0.40, h + 0.006, 0.19), V(0.51, h + 0.006, 0.10), 0.0045, plain(0x1c2a44, 0.4));
    k.b.fine = false;
}

/// A screen on wheels. The cloth hangs from rings and has been washed too often.
fn screen(k: &mut Bench) {
    let (w, h) = (2.2, 2.06);
    let tube = metal(0x868d90, 0.45);
    for s in [-1., 1.] {
        let x = s * (w * 0.5 - 0.02);
        k.pin(V(x, 0.10, 0.), V(x, h, 0.), 0.014, tube);
        k.pin(V(x, 0.10, -0.25), V(x, 0.10, 0.25), 0.014, tube);
        for z in [-0.24, 0.24] {
            let turn = k.dice((x * 10. + z * 33.) as i32) * 300.;
            k.castor(V(x, 0., z), 0.036, turn);
        }
        // The corner is bent, not welded.
        k.hose(&[V(x, h - 0.02, 0.), V(x - s * 0.012, h + 0.028, 0.), V(x - s * 0.06, h + 0.04, 0.)], 0.014, tube);
    }
    k.pin(V(-w * 0.5 + 0.06, h + 0.04, 0.), V(w * 0.5 - 0.06, h + 0.04, 0.), 0.014, tube);
    k.pin(V(-w * 0.5 + 0.02, 0.24, 0.), V(w * 0.5 - 0.02, 0.24, 0.), 0.008, tube);
    // One end is drawn back a hand's breadth.
    let phase = k.dice(3) * 6.;
    let gap = 0.05 + 0.22 * k.dice(5);
    let (x0, x1) = if k.dice(6) < 0.5 { (-w * 0.5 + 0.05, w * 0.5 - gap) } else { (-w * 0.5 + gap, w * 0.5 - 0.05) };
    let wide = x1 - x0;
    let rings = 13;
    let folds = 17.;
    let shape = |s: f32, t: f32| {
        let a = s * folds * TAU + phase + 1.5 * (s * 6.1 + phase).sin() + 0.9 * (s * 14.3).sin();
        let b = s * folds * 0.55 * TAU + phase * 1.7 + 1.8 * (s * 4.3 + phase * 2.).sin();
        let q = (t * 1.2).min(1.).powf(0.8);
        let fold = (a.sin() + 0.25 * (a * 2. + 0.7).sin()) * (1. - q) + (b.sin() + 0.30 * (b * 2. + phase).sin() + 0.2 * (a * 1.1).sin()) * q;
        let deep = 0.013 + 0.012 * q + 0.008 * (s * 6.3 + phase).sin();
        let out = fold * deep + 0.014 * q * (s * 5.4 + phase + t).sin();
        let sag = 0.024 * (1. - (s * (rings - 1) as f32 * PI).cos().abs()) * (1. - t).powi(5);
        let hem = 0.014 * (s * 8.7 + phase).sin() * t;
        V(-(x0 + wide * s) - 0.010 * a.cos() * (1. - q) - 0.014 * b.cos() * q, h + 0.012 - sag - (h - 0.32) * t + hem, out)
    };
    let tint = [0x68736c, 0x616e6e, 0x6e7268][(k.dice(9) * 3.) as usize % 3];
    k.loft(cloth(tint), (104, 8), (13, 4), 0.003, &shape);
    k.b.fine = true;
    for i in 0..rings {
        let u = -(x0 + wide * i as f32 / (rings - 1) as f32);
        k.hoop(V(u, h + 0.030, 0.), (Y, Z), 0.022, 0.002, tube);
    }
    k.b.fine = false;
}

/// Servers in any other room of the house: the same fronts in a cabinet of any size. Seen from
/// the side where there is room to stand.
pub fn servers(b: &mut Builder, l: &Level, low: V, high: V) {
    let size = high - low;
    let long_x = size.0 >= size.2;
    let mid = V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5);
    // Quarter turns of the front, as in gear.rs.
    let ways = if long_x { [0u8, 2] } else { [1, 3] };
    let free = |turn: u8| {
        let out = [Z, X, Z * -1., X * -1.][turn as usize];
        let from = mid + Y * 1.2 + out * ((if long_x { size.2 } else { size.0 }) * 0.5 + 0.02);
        !l.w.iter().any(|s| s.kind != Kind::Glass && s.ray(from, out) < 0.45)
    };
    let (w, d, h) = if long_x { (size.0, size.2, size.1) } else { (size.2, size.0, size.1) };
    let n = (w / 0.62).round().max(1.);
    let each = w / n;
    let case = plain(0x1b1e20, 0.62);
    for (side, turn) in ways.into_iter().enumerate() {
        let what = Gear::Row(n as u8, 1);
        let unit = Unit { what, at: mid, turn };
        let k = &mut bench(b, &unit);
        if side == 0 {
            k.hulk(V(0., h * 0.5, 0.), V(w - 0.05, h - 0.08, d - 0.20), plain(0x090a0b, 0.9));
            k.board(V(0., h - 0.02, 0.), V(w, 0.04, d), 0.004, case);
            k.board(V(0., 0.05, 0.), V(w - 0.02, 0.10, d - 0.03), 0.004, case);
            for s in [-1., 1.] {
                k.board(V(s * (w * 0.5 - 0.012), h * 0.5, 0.), V(0.024, h - 0.06, d - 0.01), 0.004, case);
            }
        }
        if !free(turn) {
            continue;
        }
        let f = d * 0.5 - 0.075;
        let units = ((h - 0.18) / 0.04445) as i32;
        for i in 0..n as i32 {
            let u = -w * 0.5 + each * (i as f32 + 0.5);
            let wide = (each - 0.09).min(0.48);
            for s in [-1., 1.] {
                k.blocks(prints::SMOOTH, &[
                    (V(u + s * (each * 0.5 - 0.014), h * 0.5, d * 0.5 - 0.020), V(0.028, h - 0.10, 0.034), case.1, case.2),
                    (V(u + s * (wide * 0.5 + 0.010), h * 0.5, f - 0.006), V(0.026, h - 0.14, 0.010), 0x4a5054, 2.5),
                ]);
            }
            let stock: [(Print, i32); 9] = [(SERVER_A, 1), (SERVER_B, 1), (STORE_12, 2), (SERVER_C, 1), (BLANK, 1), (SWITCH, 1), (SERVER_HOT, 2), (PATCH, 1), (STORE_24, 2)];
            let (mut at, mut j) = (0, 0);
            while at < units {
                let luck = k.dice(i * 71 + j * 13 + side as i32 * 500);
                let (print, tall) = if at == 0 { (UPS, 2) } else { stock[(luck * 8.99) as usize] };
                let tall = tall.min(units - at);
                let print = if tall == 1 && print.shape() < 9. { BLANK } else { print };
                if k.dice(i * 37 + j * 5 + 900) > 0.07 {
                    k.stick(print, V(u, 0.12 + 0.04445 * (at as f32 + tall as f32 * 0.5), f + 0.003 * luck), (X * wide, Y * (0.04445 * tall as f32 - 0.001)), 0xffffff, 1.);
                }
                at += tall;
                j += 1;
            }
            // Doors of perforated steel, as far as they are still there.
            if k.dice(i * 3 + 7) < 0.62 {
                let ajar = if k.dice(i * 5 + 3) > 0.75 { 14. } else { 0. };
                let mut q = k.part(V(u - each * 0.5 + 0.012, 0.11, d * 0.5 - 0.004), ajar, 0.);
                let (a, c) = (each - 0.024, h - 0.16);
                q.blocks(prints::SMOOTH, &[
                    (V(0.013, c * 0.5, 0.), V(0.026, c, 0.014), case.1, case.2),
                    (V(a - 0.013, c * 0.5, 0.), V(0.026, c, 0.014), case.1, case.2),
                    (V(a * 0.5, 0.013, 0.), V(a - 0.052, 0.026, 0.014), case.1, case.2),
                    (V(a * 0.5, c - 0.013, 0.), V(a - 0.052, 0.026, 0.014), case.1, case.2),
                ]);
                q.mesh(V(0.026, 0.026, 0.), (a - 0.052, c - 0.052), plain(0x23282b, 0.8));
                q.block(V(a - 0.014, c * 0.52, 0.012), V(0.016, 0.14, 0.012), BRUSHED);
            }
        }
    }
}

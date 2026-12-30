//! Machines that hum in corners of the tower, containers in the streets, the pod, the candles.
//!
//! These stand on storeys that belong to other files, but they are built with the same tools as
//! everything below the street. fittings.rs asks for them.
use super::ironwork::*;
use super::works::digits;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use mesh::emit;
use std::f32::consts::TAU;

const NUT: Tone = (0x3b3832, 0.8);

/// A case of sheet metal in which something runs: a fan, a pump, a heat exchanger. Nobody who
/// walks past knows what it does. `low` and `high` are the corners of its box.
pub fn unit(b: &mut Builder, low: V, high: V) {
    let size = high - low;
    let mid = (low + high) * 0.5;
    let seed = (low.0 * 7. + low.1 * 3. + low.2 * 13.) as i32;
    let luck = |i: i32| chance((seed * 29 + i * 7) as u32);
    let tint = [0x474f49, 0x504f45, 0x424a4e, 0x4a463d][(luck(0) * 3.99) as usize];
    // What one sees through the gaps, and the frame it stands on.
    b.slab(low + V(0.035, 0.09, 0.035), high - V(0.035, 0.03, 0.035), Paint(PLATE, 0x0d0d0c, 1.2));
    b.slab(low + V(0.02, 0., 0.02), V(high.0 - 0.02, low.1 + 0.085, high.2 - 0.02), Paint(PLATE, 0x23211d, 1.));
    let rows: &[(f32, f32)] = if size.1 > 1.9 { &[(0., 0.62), (0.62, 1.)] } else { &[(0., 1.)] };
    let (h0, h1) = (0.095, size.1 - 0.035);
    for (side, (turn, wide, deep)) in [(0., size.0, size.2), (180., size.0, size.2), (90., size.2, size.0), (-90., size.2, size.0)].into_iter().enumerate() {
        let mut k = Bench::new(b, V(mid.0, low.1, mid.2), turn);
        let n = (wide / 0.8).round().max(1.);
        let pw = wide / n;
        let face = deep * 0.5;
        for i in 0..n as i32 {
            for (row, &(a, z)) in rows.iter().enumerate() {
                let r = |j: i32| chance((seed * 17 + side as i32 * 131 + i * 37 + row as i32 * 19 + j * 5) as u32);
                let (lo, hi) = (h0 + (h1 - h0) * a, h0 + (h1 - h0) * z);
                let (u, h, tall) = (-wide * 0.5 + pw * (i as f32 + 0.5), (lo + hi) * 0.5, hi - lo);
                // One of ten comes from another machine.
                let own = if r(0) < 0.1 { 0x5a5548 } else { tint };
                k.board(V(u, h, face - 0.013), V(pw - 0.007, tall - 0.007, 0.024), 0.005, plain(own, 0.52 + 0.24 * r(1)));
                let was = std::mem::replace(&mut k.b.fine, true);
                panel(&mut k, V(u, h, face - 0.001), (pw - 0.007, tall - 0.007), own, (i + side as i32 * 2 + row as i32 * 3 + seed.rem_euclid(3)) % 4, seed + i * 7 + side as i32);
                k.b.fine = was;
            }
        }
        // Rust comes up from the floor.
        let (a, z) = (k.at(-wide * 0.5 + 0.01, 0., face), k.at(wide * 0.5 - 0.01, 0., face));
        let out = k.way(0., 0., 1.);
        band(k.b, (a, z), out, (low.1 + 0.1, low.1 + 0.12), 0.05, 0.0012, Paint(PLATE, 0x33231a, 1.));
    }
    b.slab(V(low.0 - 0.006, high.1 - 0.033, low.2 - 0.006), V(high.0 + 0.006, high.1 - 0.002, high.2 + 0.006), Paint(PLATE, 0x34342f, 0.8));
    if size.0.min(size.2) < 0.9 {
        return;
    }
    // Fans on top, behind bars.
    let along = if size.0 > size.2 { X } else { Z };
    let n = (size.dot(along) / 1.5).round().max(1.) as i32;
    let r = (size.0.min(size.2) * 0.36).min(0.55);
    for i in 0..n {
        let p = V(mid.0, high.1 - 0.002, mid.2) + along * (size.dot(along) * ((i as f32 + 0.5) / n as f32 - 0.5));
        let ax = Axle::new(p, Y);
        let fat = V(r + 0.08, 0., r + 0.08);
        relief(b, (p - fat + Y * 0.001, X * (2. * fat.0), Z * (2. * fat.2)), Y, PLASTER, |batch| disc(batch, p + Y * 0.004, Y, r, (0x060605, 3.9), 26));
        cluster(b, p - fat, p + fat + Y * 0.12, PLATE, |batch| {
            ax.lathe(batch, &[(0., r + 0.06), (0.012, r + 0.06), (0.02, r + 0.02), (0.09, r + 0.01), (0.09, r - 0.008), (0.004, r - 0.008)], (0., 360.), 30, (0x35342e, 0.9));
            for j in 0..6 {
                let deg = 60. * j as f32 + 90. * luck(40 + i);
                batch.color(0x2e2d28, 0.9);
                let side = (Y + ax.out(deg + 90.) * 0.4).unit();
                for q in [ax.at(0.02, 0.05, deg), ax.at(0.012, r * 0.95, deg - 4.), ax.at(0.055, r * 0.95, deg + 38.), ax.at(0.045, 0.05, deg + 60.)] {
                    emit(batch, q, side);
                }
            }
            ax.lathe(batch, &[(0., 0.07), (0.055, 0.066), (0.066, 0.04), (0.067, 0.)], (0., 360.), 14, (0x3a3933, 0.8));
        });
        trifles(b, p - fat, p + fat + Y * 0.12, PLATE, |batch| {
            for j in 1..5 {
                ring(batch, p + Y * 0.094, (X, Z), r * j as f32 / 5., 0.0035, (0x55534a, 0.7), (26, 5));
            }
            for j in 0..4 {
                let d = ax.out(45. * j as f32 + 20.) * r;
                rod(batch, p + Y * 0.099 - d, p + Y * 0.099 + d, 0.004, (0x55534a, 0.7), 5);
            }
        });
    }
}

/// What is on one panel of a case: 0 slots, 1 nothing but screws, 2 a door, 3 instruments.
/// `mid` is the middle of the panel on its face.
fn panel(k: &mut Bench, mid: V, (wide, tall): (f32, f32), tint: u32, kind: i32, seed: i32) {
    let luck = |i: i32| chance((seed * 13 + i * 3) as u32);
    let (p, right, out) = (k.at(mid.0, mid.1, mid.2), k.way(1., 0., 0.), k.way(0., 0., 1.));
    let corner = p - right * (wide * 0.5) - Y * (tall * 0.5);
    relief(k.b, (corner, right * wide, Y * tall), out, PLATE, |batch| {
        for (u, h) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.), (-1., 0.), (1., 0.)] {
            // Now and then somebody has saved himself a screw.
            if luck((u * 3. + h) as i32 + 20) > 0.12 {
                bolt(batch, p + right * (u * (wide * 0.5 - 0.022)) + Y * (h * (tall * 0.5 - 0.022)), out, 0.0065, NUT);
            }
        }
        if kind == 0 {
            let n = ((tall * 0.62) / 0.036) as i32;
            for i in 0..n {
                let q = p + Y * (0.036 * (i as f32 - (n - 1) as f32 * 0.5));
                block(batch, q, [right * (wide * 0.5 - 0.07), Y * 0.007, out * 0.0008], (0x080807, 1.3));
                block(batch, q + Y * 0.0115 + out * 0.005, [right * (wide * 0.5 - 0.065), Y * 0.005 + out * 0.006, out * 0.0012 - Y * 0.001], (tint, 0.7));
            }
        }
    });
    match kind {
        1 => {
            // Nothing but a number, and what has run down it since somebody wrote that.
            let number = 3 + seed.rem_euclid(47);
            relief(k.b, (corner, right * wide, Y * tall), out, PLASTER, |batch| {
                let h = 0.11;
                // One of them carries it for the whole machine.
                if seed.rem_euclid(3) == 0 {
                    digits(batch, p + right * (-wide * 0.5 + 0.12) + Y * (tall * 0.5 - 0.21) + out * 0.0012, right, number, h, (0x7c7868, 3.8));
                }
                for i in 0..5 {
                    let u = (luck(60 + i) - 0.5) * (wide - 0.06);
                    let (w, long) = (0.006 + 0.016 * luck(70 + i), tall * (0.12 + 0.5 * luck(80 + i) * luck(90 + i)));
                    let top = p + right * u + Y * (tall * 0.5 - 0.004) + out * 0.0009;
                    for f in [1., 0.5] {
                        batch.color(if f == 1. { 0x3c3a31 } else { 0x2c2820 }, 3.7);
                        batch.normal(out.0, out.1, out.2);
                        let lift = out * (0.0004 * (2. - f));
                        for q in [top - right * w * f, top - right * (w * 0.4 * f) - Y * long, top + right * (w * 0.5 * f) - Y * (long * 0.97), top + right * w * f] {
                            emit(batch, q + lift, out);
                        }
                    }
                }
            });
        }
        2 => {
            // Two hinges, two locks for a square key, and a handle that has been painted over.
            for h in [-0.36, 0.36] {
                let (a, z) = (k.at(mid.0 - wide * 0.5 + 0.012, mid.1 + tall * h - 0.05, mid.2 + 0.007), k.at(mid.0 - wide * 0.5 + 0.012, mid.1 + tall * h + 0.05, mid.2 + 0.007));
                let (p, q) = around(a, z, 0.012);
                cluster(k.b, p, q, PLATE, |batch| rod(batch, a, z, 0.009, (0x2b2a26, 0.7), 8));
                let l = V(mid.0 + wide * 0.5 - 0.05, mid.1 + tall * h, mid.2);
                k.drum(l, l + Z * 0.008, (0.016, 0.015), metal(0x55534a, 0.5), 12);
            }
            k.board(V(mid.0 + wide * 0.5 - 0.05, mid.1, mid.2 + 0.014), V(0.024, 0.13, 0.028), 0.009, metal(0x23221f, 0.6));
        }
        3 => {
            let (u, h) = (mid.0, mid.1 + tall * 0.24);
            k.board(V(u, h, mid.2 + 0.004), V((wide - 0.12).min(0.42), 0.2, 0.01), 0.004, plain(0x1b1b19, 0.55));
            let on = k.at(u - 0.09, h + 0.015, mid.2 + 0.008);
            gauge(k.b, on, out, 0.052, 0.25 + 0.5 * luck(1));
            for i in 0..3 {
                let lit = [0x56c878, 0xffa640, 0xff5a34][i as usize];
                let live = i == 0 || luck(30 + i) < 0.25;
                let q = V(u + 0.03 + 0.045 * i as f32, h + 0.04, mid.2 + 0.009);
                k.drum(q, q + Z * 0.006, (0.012, 0.011), metal(0x2a2824, 0.6), 12);
                k.drum(q + Z * 0.004, q + Z * 0.012, (0.0075, 0.005), if live { Paint(GLOW, lit, 1.) } else { plain(0x2a2118, 0.4) }, 10);
            }
            k.drum(V(u + 0.075, h - 0.035, mid.2 + 0.009), V(u + 0.075, h - 0.035, mid.2 + 0.022), (0.019, 0.016), plain(0x141413, 0.5), 14);
            k.board(V(u + 0.075, h - 0.035, mid.2 + 0.026), V(0.007, 0.032, 0.01), 0.003, plain(0x77736a, 0.5));
            // The type plate, and the slip of whoever was here last.
            k.board(V(u, mid.1 - tall * 0.06, mid.2 + 0.0015), V(0.13, 0.07, 0.003), 0.001, metal(0x8a877c, 0.5));
            let slip = k.at(u + 0.1, mid.1 - tall * 0.2, mid.2 + 0.0015);
            relief(k.b, (slip - right * 0.05 - Y * 0.05, right * 0.1, Y * 0.1), out, PLASTER, |batch| {
                block(batch, slip, [right * 0.036 + Y * 0.003, Y * 0.05, out * 0.0004], (0x8f8a72, 3.9));
                for i in 0..5 {
                    block(batch, slip + Y * (0.032 - 0.014 * i as f32) + out * 0.0005, [right * (0.026 - 0.008 * luck(50 + i)), Y * 0.0014, out * 0.0002], (0x26231d, 3.9));
                }
            });
        }
        _ => {}
    }
}

/// A container in the street: folded sheet between posts, castings at its corners, a door with
/// four rods. It has crossed an ocean once, and has not been moved since.
pub fn container(b: &mut Builder, low: V, high: V) {
    let size = high - low;
    let mid = (low + high) * 0.5;
    let seed = (low.0 * 3. + low.2) as i32;
    let tint = [0x47302a, 0x283b3f, 0x413d2a, 0x303843][(chance(seed as u32) * 3.99) as usize];
    let coat = (tint, 0.72);
    let long = if size.0 > size.2 { X } else { Z };
    let post = 0.09;
    b.slab(low + V(0.06, 0.05, 0.06), high - V(0.06, 0.05, 0.06), Paint(PLATE, tint, 1.));
    let frame = Paint(PLATE, tint, 0.8);
    for (e, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for s in [0., 1.] {
            for t in [0., 1.] {
                let p = low + u * ((size.dot(u) - post) * s) + v * ((size.dot(v) - post) * t);
                b.slab(p, p + e * size.dot(e) + (u + v) * post, frame);
            }
        }
    }
    for x in [low.0, high.0 - 0.15] {
        for y in [low.1, high.1 - 0.1] {
            for z in [low.2, high.2 - 0.15] {
                // The castings a crane holds on to. Each has a hole on every side.
                let (a, e) = (V(x - 0.004, y - 0.002, z - 0.004), V(x + 0.154, y + 0.103, z + 0.154));
                b.slab(a, e, Paint(PLATE, 0x2f2c27, 1.));
                let m = (a + e) * 0.5;
                trifles(b, a, e, PLATE, |batch| {
                    for out in [X, X * -1., Z, Z * -1.] {
                        let q = m + V(out.0 * 0.0795, 0., out.2 * 0.0795);
                        let side = V(out.2, 0., -out.0);
                        block(batch, q, [side * 0.045, Y * 0.026, out * 0.0006], (0x050505, 1.4));
                    }
                });
            }
        }
    }
    for (turn, wide, deep) in [(0., size.0, size.2), (180., size.0, size.2), (90., size.2, size.0), (-90., size.2, size.0)] {
        let mut k = Bench::new(b, V(mid.0, low.1, mid.2), turn);
        let face = deep * 0.5;
        let (right, out) = (k.way(1., 0., 0.), k.way(0., 0., 1.));
        let end = right.dot(long).abs() < 0.5;
        let (w, h0, h1) = (wide - 2. * post, post, size.1 - post);
        let door = end && (turn == 0. || turn == 90.);
        if !door {
            // Folded like cardboard, so that thin sheet carries thirty tons.
            let n = (w / 0.26).round().max(1.);
            let pitch = w / n;
            let parts = (w / 1.4).ceil() as i32;
            for part in 0..parts {
                let (i0, i1) = ((n as i32 * part) / parts, (n as i32 * (part + 1)) / parts);
                let p = k.at(-w * 0.5 + pitch * i0 as f32, h0, face - 0.03);
                relief(k.b, (p, right * (pitch * (i1 - i0) as f32), Y * (h1 - h0)), out, PLATE, |batch| {
                    batch.color(coat.0, coat.1);
                    for i in 0..i1 - i0 {
                        let line = [(0., 0.), (0.28, 0.), (0.42, -0.034), (0.86, -0.034), (1., 0.)];
                        for s in line.windows(2) {
                            let at = |(u, d): (f32, f32), h: f32| p + right * (pitch * (i as f32 + u)) + out * d + Y * h;
                            let way = at(s[1], 0.) - at(s[0], 0.);
                            let n = (out * way.dot(right) - right * way.dot(out)).unit();
                            for q in [at(s[0], 0.), at(s[1], 0.), at(s[1], h1 - h0), at(s[0], h1 - h0)] {
                                emit(batch, q, n);
                            }
                        }
                    }
                });
            }
            let q = k.at(w * 0.5 - 0.42, size.1 - 0.42, face - 0.0285);
            relief(k.b, (q - right * 0.4 - Y * 0.1, right * 0.8, Y * 0.2), out, PLASTER, |batch| digits(batch, q, right, 417200 + seed.rem_euclid(97) * 31, 0.13, (0x77756a, 3.95)));
        } else {
            for s in [-1., 1.] {
                let u = s * w * 0.25;
                k.board(V(u, (h0 + h1) * 0.5, face - 0.036), V(w * 0.5 - 0.012, h1 - h0 - 0.012, 0.03), 0.006, plain(tint, 0.7));
                for h in [0.18, 0.4, 0.62, 0.84] {
                    k.board(V(u, h0 + (h1 - h0) * h, face - 0.02), V(w * 0.5 - 0.1, 0.09, 0.02), 0.008, plain(tint, 0.76));
                }
                for v in [0.3, 0.78] {
                    let r = V(s * w * v * 0.5, 0., face + 0.012);
                    k.drum(r + Y * (h0 - 0.03), r + Y * (h1 + 0.03), (0.013, 0.013), metal(0x55524a, 0.7), 9);
                    k.b.fine = true;
                    for h in [h0 + 0.02, h0 + 0.42, (h0 + h1) * 0.5 + 0.2, h1 - 0.02] {
                        k.board(r + V(0., h, -0.012), V(0.06, 0.05, 0.034), 0.005, metal(0x37342d, 0.8));
                    }
                    // The handle of each rod lies in its catch, one has a seal.
                    k.board(r + V(-s * 0.1, 0.92, 0.012), V(0.24, 0.026, 0.014), 0.004, metal(0x4a473e, 0.7));
                    k.board(r + V(-s * 0.2, 0.92, 0.002), V(0.03, 0.08, 0.03), 0.004, metal(0x37342d, 0.8));
                    k.b.fine = false;
                }
                k.b.fine = true;
                for h in [0.14, 0.38, 0.64, 0.88] {
                    let q = V(s * (w * 0.5 + 0.01), h0 + (h1 - h0) * h, face + 0.004);
                    k.board(q, V(0.07, 0.09, 0.022), 0.005, metal(0x37342d, 0.8));
                }
                k.b.fine = false;
            }
            k.board(V(0., (h0 + h1) * 0.5, face - 0.024), V(0.012, h1 - h0 - 0.02, 0.01), 0.002, plain(0x0b0b0a, 0.9));
        }
        // Rust, from the lower rail upwards and from every weld down.
        let (a, z) = (k.at(-wide * 0.5 + 0.02, 0., face), k.at(wide * 0.5 - 0.02, 0., face));
        band(k.b, (a, z), out, (low.1 + 0.02, low.1 + 0.06), 0.06, 0.0012, Paint(PLATE, 0x3c2416, 1.));
    }
}

/// The pod the Retriever sleeps in. The solids are in level.rs: a back, two sides and a roof.
/// Lamps so that the staff can see from far away whether it is at home.
pub fn pod(b: &mut Builder) {
    let foot = hunter::KENNEL;
    let mut k = Bench::new(b, foot, 0.);
    let (steel, worn) = (plain(0x3e4038, 0.55), metal(0x6b685c, 0.4));
    // The mouth: a frame as thick as an arm, polished where it is touched by claws every day.
    for s in [-1., 1.] {
        k.board(V(s * 0.51, 1.25, 0.372), V(0.15, 2.5, 0.09), 0.02, steel);
        k.board(V(s * 0.442, 1.05, 0.362), V(0.012, 1.3, 0.06), 0.003, worn);
    }
    k.board(V(0., 2.44, 0.372), V(1.1, 0.16, 0.1), 0.02, steel);
    k.board(V(0., 0.03, 0.36), V(0.9, 0.05, 0.1), 0.01, worn);
    // Two tubes on each side, in a housing with a socket at both ends. One is dead, one is dying.
    for (n, (s, h)) in [(-1., 0.62), (-1., 1.72), (1., 0.62), (1., 1.72)].into_iter().enumerate() {
        let u = s * 0.51;
        k.board(V(u, h, 0.4185), V(0.07, 1.02, 0.006), 0.002, plain(0x0f100d, 0.5));
        k.b.fine = true;
        for e in [-1., 1.] {
            k.board(V(u, h + e * 0.485, 0.434), V(0.036, 0.045, 0.034), 0.006, plain(0x1b1b18, 0.5));
        }
        let paint = match n {
            2 => plain(0x3f4034, 0.25),
            3 => Paint(GLOW, 0x8fb83c, 2.4),
            _ => Paint(GLOW, 0xa6d448, 1.),
        };
        k.drum(V(u, h - 0.465, 0.436), V(u, h + 0.465, 0.436), (0.0115, 0.0115), paint, 10);
        // Black ends, as old tubes have them.
        for e in [-1., 1.] {
            k.drum(V(u, h + e * 0.44, 0.436), V(u, h + e * 0.47, 0.436), (0.0122, 0.0122), plain(0x15150f, 0.4), 10);
        }
        // Wire in front of it, because it swings its arms when it wakes up.
        for i in 0..6 {
            let y = h - 0.4 + 0.16 * i as f32;
            let line = curve(&[k.at(u - 0.032, y, 0.42), k.at(u - 0.032, y, 0.462), k.at(u + 0.032, y, 0.462), k.at(u + 0.032, y, 0.42)], 0.014);
            let (p, q) = around(line[0], line[line.len() - 1] + Z * 0.05, 0.01);
            cluster(k.b, p, q, PLATE, |batch| tube_along(batch, &line, 0.0028, (0x6b685c, 0.6), 5, false));
        }
        k.b.fine = false;
    }
    // Padding in rolls. It leans against them for days.
    for i in 0..7 {
        let h = 0.36 + 0.27 * i as f32;
        k.cushion(V(0., h, -0.375), V(0.84, 0.27, 0.13), Paint(LEATHER, [0x2c2a20, 0x26251d, 0x302c20][i as usize % 3], 0.75));
    }
    // Clamps for the shoulders and the hips: an arm, a pad, and a hose that moves it.
    for s in [-1., 1.] {
        for (h, reach) in [(1.46, 0.13), (0.86, 0.1)] {
            k.board(V(s * 0.43, h, -0.08), V(0.04, 0.16, 0.2), 0.01, metal(0x35332c, 0.6));
            let mut arm = k.part(V(s * 0.41, h, 0.02), s * 24., 0.);
            arm.board(V(-s * reach * 0.5, 0., 0.), V(reach, 0.07, 0.05), 0.012, metal(0x55524a, 0.5));
            arm.board(V(-s * reach, 0., -0.015), V(0.035, 0.12, 0.13), 0.016, plain(0x141412, 0.6));
            arm.b.fine = true;
            arm.drum(V(-s * 0.01, -0.05, 0.), V(-s * 0.01, 0.05, 0.), (0.022, 0.022), metal(0x6b685c, 0.4), 12);
            arm.b.fine = false;
            k.b.fine = true;
            let line = [k.at(s * 0.43, h + 0.07, -0.12), k.at(s * 0.4, h + 0.2, -0.16), k.at(s * 0.4, 2.1, -0.2), k.at(s * 0.3, 2.36, -0.22)];
            pipe(k.b, &line, 0.011, 0.06, plain(0x151513, 0.6));
            k.b.fine = false;
        }
    }
    // Above: a box with its number, a bundle of hoses into the ceiling, and one that was cut.
    k.board(V(0., 2.68, -0.05), V(1.08, 0.34, 0.68), 0.025, steel);
    k.board(V(0., 2.69, 0.293), V(0.94, 0.21, 0.012), 0.004, plain(0x0a0b08, 0.3));
    k.b.fine = true;
    for (u, h) in [(-0.5, 2.8), (0.5, 2.8), (-0.5, 2.56), (0.5, 2.56)] {
        k.drum(V(u, h, 0.288), V(u, h, 0.297), (0.013, 0.011), metal(0x6b685c, 0.5), 8);
    }
    for i in 0..9 {
        let u = -0.4 + 0.1 * i as f32;
        k.board(V(u, 2.44, 0.4235), V(0.02, 0.02, 0.006), 0.002, metal(0x6b685c, 0.5));
    }
    k.b.fine = false;
    let at = |u: f32, h: f32, v: f32| foot + V(u, h, v);
    b.letters(at(-0.36, 2.735, 0.302), X, "RETRIEVER 04", 0.0103, 0x93bf3c);
    for (n, (u, v, r, tint)) in [(-0.34, -0.2, 0.035, 0x33342c), (-0.25, -0.12, 0.024, 0x4a2a1a), (-0.16, -0.24, 0.028, 0x1c1c1a), (0.2, -0.18, 0.04, 0x2b2c27), (0.31, -0.1, 0.022, 0x5a4a1c)].into_iter().enumerate() {
        let lean = 0.12 * (n as f32 - 2.);
        pipe(b, &[at(u, 2.8, v), at(u, 3.15 + 0.06 * n as f32, v), at(u + lean, 3.6 + 0.05 * n as f32, v - 0.12), at(u + lean, 4.6, v - 0.12)], r, 0.2, plain(tint, 0.65));
        cluster(b, at(u - 0.06, 2.84, v - 0.06), at(u + 0.06, 2.95, v + 0.06), PLATE, |batch| flange(batch, at(u, 2.88, v), Y, r, (0x4a473e, 0.7)));
    }
    let was = std::mem::replace(&mut b.fine, true);
    pipe(b, &[at(0.44, 2.8, 0.1), at(0.44, 3.02, 0.12), at(0.52, 3.05, 0.2), at(0.6, 2.7, 0.24), at(0.59, 2.42, 0.22)], 0.012, 0.08, plain(0x171715, 0.6));
    cluster(b, at(0.55, 2.34, 0.18), at(0.63, 2.44, 0.26), PLATE, |batch| {
        for (i, tint) in [0x8a5a2c, 0x7a2018, 0x1f3f6a].into_iter().enumerate() {
            rod(batch, at(0.59, 2.42, 0.22), at(0.585 + 0.012 * i as f32, 2.385, 0.215 + 0.006 * i as f32), 0.0022, (tint, 0.6), 5);
        }
    });
    b.fine = was;
    // What drips off it.
    let y = 0.0012;
    blot(b, at(0.05, y, 0.02), (0.3, 0.26), 77, Paint(TILES, 0x23241c, 0.2));
    b.slab(at(-0.26, 0.002, -0.2), at(0.26, 0.007, 0.2), Paint(PLATE, 0x2c2a25, 0.8));
    trifles(b, at(-0.26, 0., -0.2), at(0.26, 0.02, 0.2), PLATE, |batch| {
        block(batch, at(0., 0.0075, 0.), [X * 0.24, Y * 0.0005, Z * 0.18], (0x060605, 1.3));
        for i in 0..13 {
            block(batch, at(-0.222 + 0.037 * i as f32, 0.0095, 0.), [X * 0.005, Y * 0.002, Z * 0.18], (0x5b584d, 0.6));
        }
    });
}

/// Grave lights in coloured jars, in front of the people who keep watch (crowd.rs). What shines
/// is the flame and the wax around it. Further down the glass is only as bright as the wax lets
/// it be, and in the oldest there is not much wax left.
pub fn vigil(b: &mut Builder) {
    for i in 0..26 {
        // A loose heap: close together in the middle, a few strays outside.
        let luck = |j: i32| chance((i * 31 + j * 7 + 90) as u32);
        let (turn, out) = (luck(0) * TAU, luck(1));
        let foot = crowd::VIGIL + V(turn.cos() * out * 1.25, 0.004, turn.sin() * out * 0.42 + 0.1);
        let (r, h) = (0.031 + 0.012 * luck(2), 0.1 + 0.08 * luck(3));
        let glow = [0xff5a1e, 0xff7a2c, 0xc42a18, 0xffa24a][i as usize % 4];
        let lit = i % 6 != 5;
        let shade = |tint: u32, t: f32| {
            let one = |s: u32| ((((tint >> s) & 255) as f32 * t).min(255.) as u32) << s;
            one(16) | one(8) | one(0)
        };
        let level = 0.35 + 0.4 * luck(4);
        let ax = Axle::new(foot, Y);
        let fat = V(r * 1.3, 0., r * 1.3);
        if lit {
            // The jar, darker with every finger below the flame.
            b.round(foot + Y * (h * 0.5), V(r * 2.4, h, r * 2.4), FLARE, |batch| {
                const ROWS: usize = 9;
                let bright = |t: f32| 0.05 + 0.62 * (-((t - level) * 3.2).powi(2)).exp() * if t > level { 1. } else { 0.8 };
                for j in 0..ROWS {
                    for i in 0..12 {
                        let deg = |i: usize| i as f32 * 30.;
                        for (j, i) in [(j, i), (j, i + 1), (j + 1, i + 1), (j + 1, i)] {
                            let t = j as f32 / ROWS as f32;
                            batch.color(shade(glow, bright(t)), 1.);
                            emit(batch, ax.at(h * t, r * (0.94 + 0.06 * t), deg(i)), ax.out(deg(i)));
                        }
                    }
                }
                // The flame: a drop, white where it is hottest.
                let p = h * level + 0.006;
                for (w, t, tint) in [(0.0075, 0.034, shade(0xff9a3c, 0.9)), (0.004, 0.022, 0xffe2b0)] {
                    ax.lathe(batch, &[(p, w * 0.3), (p + t * 0.25, w), (p + t * 0.6, w * 0.7), (p + t, 0.0004)], (0., 360.), 8, (tint, 1.));
                }
            });
        } else {
            cluster(b, foot - fat, foot + fat + Y * h, PLASTER, |batch| {
                ax.lathe(batch, &[(0., r * 0.94), (h * 0.96, r)], (0., 360.), 12, (shade(glow, 0.16), 3.15));
                disc(batch, foot + Y * (h * 0.3), Y, r * 0.9, (0x4a3a28, 3.6), 12);
            });
        }
        // A rim of tin, on some a lid with a hole.
        cluster(b, foot - fat, foot + fat + Y * (h + 0.03), PLATE, |batch| {
            let top = if luck(5) < 0.5 { vec![(h - 0.004, r * 1.05), (h + 0.01, r * 1.05), (h + 0.022, r * 0.55)] } else { vec![(h - 0.006, r * 1.04), (h + 0.003, r * 1.06), (h + 0.003, r * 0.97)] };
            ax.lathe(batch, &top, (0., 360.), 14, (0x5f4a26, 0.5));
        });
    }
    // Wax that ran over, long ago.
    for (i, (x, z, r)) in [(-0.3, 0.12, 0.06), (0.24, 0.2, 0.08), (0.62, 0.02, 0.04)].into_iter().enumerate() {
        blot(b, crowd::VIGIL + V(x, 0.002, z), (r, r * 0.7), 700 + i as i32, plain(0x3a231d, 0.4));
    }
}

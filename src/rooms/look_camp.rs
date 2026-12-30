//! The camp on the platform: a tent, beds on pallets, washing, and light from what can be found.
//!
//! Nothing here was bought for its purpose. Two doors and a sheet of roofing make a wall, a
//! tarpaulin catches the drips, and the only thing that is new is what a child has drawn. The
//! furniture comes from clutter.rs, this file adds what no collection has.
use super::ironwork::*;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use level::plans::under::{COLUMN, DOORS, PALLETS, TENT, TENT_LAMP};
use mesh::{cross, emit};

const FLOOR: f32 = level::UNDER;
const WEST: f32 = -37.8;
/// The ropes that everything hangs from: along the columns, and from there to the wall.
const LINES: [(V, V); 2] = [(V(COLUMN - 0.42, FLOOR + 2.68, -11.6), V(COLUMN - 0.42, FLOOR + 2.7, -6.4)), (V(COLUMN - 0.42, FLOOR + 2.66, -6.2), V(WEST + 0.14, FLOOR + 2.74, -6.24))];

pub fn build(b: &mut Builder) {
    tent(b);
    pallets(b);
    tarpaulin(b);
    doors(b);
    washing(b);
    bulbs(b);
}

// ------------------------------------------------------------------- the tent

/// A tent for two in which three sleep. A lamp inside shines through the cloth, so the cloth is
/// drawn as something that glows, brightest where the lamp is near.
fn tent(b: &mut Builder) {
    let (low, high) = TENT;
    let mid = V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5);
    let (rx, rz, tall) = ((high.0 - low.0) * 0.5, (high.2 - low.2) * 0.5, high.1 - low.1 - 0.02);
    // `t` runs around it from the entrance in the east, `w` from the ground to the top.
    let skin = |t: f32, w: f32| {
        let a = t * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        // More of a box than an egg at the ground, and slack between the poles.
        let square = 1. / (s.abs().powf(3.2) + c.abs().powf(3.2)).powf(1. / 3.2);
        let square = 1. + (square - 1.) * (1. - w);
        let slack = 1. - 0.045 * (4. * a).sin().powi(2) * (w * 3.14).sin() + 0.012 * folds(t * 40., w * 7., 3.);
        let r = (w * 1.5708).cos().powf(0.62) * square * slack;
        mid + V(c * rx * r, tall * (w * 1.5708).sin().powf(0.9), s * rz * r)
    };
    // How much of the lamp comes through at `p`, and what the cloth is dyed like there.
    let tint = |p: V, seam: f32, patch: bool, inside: bool| {
        let d = (p - TENT_LAMP).len();
        let near = 0.005 + 0.12 * (-(d * d) * 2.1).exp();
        let near = near * seam * if inside { 1.7 } else { 1. };
        let dye = if patch { V(0.8, 0.55, 0.24) } else { V(1., 0.40, 0.11) };
        let c = |k: f32| ((near * k).clamp(0., 1.).powf(1. / 2.2) * 255.) as u32;
        c(dye.0) << 16 | c(dye.1) << 8 | c(dye.2)
    };
    // The entrance: a gap that is wide at the ground and closes before the top. The cloth goes
    // from one side of it all the way around to the other.
    let edge = |w: f32| if w < 0.76 { 0.088 * (1. - (w / 0.76).powi(3)) } else { 0. };
    let skin = |t: f32, w: f32| skin(edge(w) + t * (1. - 2. * edge(w)), w);
    let gores = 8;
    let cuts = [0., 0.05, 0.28, 0.5, 0.72, 0.95];
    let mut around: Vec<(f32, f32)> = (0..gores)
        .flat_map(|g| cuts.iter().map(move |c| ((g as f32 + c) / gores as f32, if *c == 0. || *c == 0.95 { 0.55 } else { 1. })))
        .collect();
    around.push((1., 0.55));
    const UP: usize = 11;
    cluster(b, low, high, GLOW, |batch| {
        for w in around.windows(2) {
            let ((t0, s0), (t1, s1)) = (w[0], w[1]);
            for j in 0..UP {
                let (w0, w1) = (j as f32 / UP as f32, (j + 1) as f32 / UP as f32);
                let m = (t0 + t1) * 0.5;
                // A square of an old shirt where it was torn.
                let patch = (0.60..0.655).contains(&m) && (3..6).contains(&j) || (0.16..0.2).contains(&m) && (2..4).contains(&j);
                for inside in [false, true] {
                    for (t, w, s) in [(t0, w0, s0), (t1, w0, s1), (t1, w1, s1), (t0, w1, s0)] {
                        let p = skin(t, w);
                        let away = (p - mid - Y * 0.3).unit();
                        let hem = if j == 0 && w == 0. { 0.4 } else { 1. };
                        batch.color(tint(p, s * hem, patch, inside), 1.);
                        emit(batch, p + away * if inside { -0.004 } else { 0.004 }, away * if inside { -1. } else { 1. });
                    }
                }
            }
        }
    });
    // Poles, a flap that is rolled up and tied, guy lines to whatever is heavy.
    let was = std::mem::replace(&mut b.fine, true);
    cluster(b, low - V(0.3, 0., 0.3), high + V(0.3, 0.05, 0.3), PLASTER, |batch| {
        for g in [0.125, 0.375] {
            let line: Vec<V> = (0..=20)
                .map(|k| {
                    let k = k as f32 / 10. - 1.;
                    let (t, w) = if k < 0. { (g, 1. + k) } else { (g + 0.5, 1. - k) };
                    let p = skin(t, w.clamp(0., 1.));
                    p + (p - mid - Y * 0.3).unit() * 0.012
                })
                .collect();
            tube_along(batch, &line, 0.006, (0x16160f, 3.6), 6, false);
        }
        let flap: Vec<V> = (0..=8).map(|k| {
            let w = 0.02 + 0.68 * k as f32 / 8.;
            skin(0.012, w) + X * 0.03
        }).collect();
        tube_along(batch, &flap, 0.032, (0x4a2f18, 4.), 8, true);
        for (t, w, foot) in [(0.13, 0.55, V(-35.12, 0., -1.92)), (0.87, 0.55, V(-35.18, 0., -4.32)), (0.5, 0.6, V(WEST + 0.03, 0.5, -3.1))] {
            rod(batch, skin(t, w), V(foot.0, FLOOR + foot.1 + 0.06, foot.2), 0.0035, (0x5a5444, 4.), 4);
        }
        for (x, z) in [(-35.12, -1.92), (-35.18, -4.32)] {
            block(batch, V(x, FLOOR + 0.035, z), [V(0.1, 0., 0.03), Y * 0.035, V(-0.015, 0., 0.05)], (0x4a2c20, 4.));
        }
    });
    b.fine = was;
    // What one sees through the entrance.
    let mut k = Bench::new(b, mid, 90.);
    k.board(V(0., 0.012, 0.), V(1.5, 0.02, 1.62), 0.004, plain(0x39403a, 0.9));
    k.cushion(V(0.32, 0.1, -0.1), V(0.62, 0.16, 1.35), plain(0x4d3a30, 1.35));
    k.cushion(V(-0.34, 0.09, -0.15), V(0.56, 0.14, 1.25), plain(0x38434a, 1.35));
    k.cushion(V(0.3, 0.2, -0.62), V(0.44, 0.13, 0.28), plain(0x7a725e, 1.35));
    // The light only leaves through the entrance.
    let paint = plain(0x3a2a18, 1.);
    let mut wall = |a: V, z: V| b.solids_for_light.push(bake::Solid::new(a, z, paint));
    wall(V(low.0, low.1, low.2 - 0.03), V(high.0 - 0.1, high.1 - 0.15, low.2 + 0.02));
    wall(V(low.0, low.1, high.2 - 0.02), V(high.0 - 0.1, high.1 - 0.15, high.2 + 0.03));
    wall(V(low.0 - 0.03, low.1, low.2), V(low.0 + 0.02, high.1 - 0.15, high.2));
    wall(V(low.0, high.1 - 0.2, low.2), V(high.0 - 0.2, high.1 - 0.15, high.2));
    wall(V(high.0 - 0.14, low.1, low.2), V(high.0 - 0.1, high.1 - 0.15, mid.2 - 0.36));
    wall(V(high.0 - 0.14, low.1, mid.2 + 0.36), V(high.0 - 0.1, high.1 - 0.15, high.2));
}

// ------------------------------------------------------------ beds and a roof

/// Two pallets, two more on top of them. The mattress is a thing (clutter.rs).
fn pallets(b: &mut Builder) {
    let (low, high) = PALLETS;
    let (wide, long) = (high.0 - low.0, (high.2 - low.2) * 0.5);
    b.solids_for_light.push(bake::Solid::new(low + V(0.06, 0., 0.06), high - V(0.06, 0.03, 0.06), Paint(WOOD, 0x3a2d20, 1.)));
    for n in 0..4 {
        let seed = n * 31 + 640;
        let r = |i: i32| chance((seed + i * 7) as u32);
        let at = V(low.0 + wide * 0.5 + 0.05 * (r(0) - 0.5), low.1 + 0.145 * (n / 2) as f32, low.2 + long * ((n % 2) as f32 + 0.5) + 0.03 * (r(1) - 0.5));
        // One board is missing, somebody was cold.
        pallet(b, at, 3. * (r(2) - 0.5), (wide, long - 0.024), seed, if n == 3 { 5 } else { -1 });
    }
}

/// It drips here. So there is a roof, and a bucket where the roof drips.
fn tarpaulin(b: &mut Builder) {
    let (z0, z1) = (-11.3, -7.1);
    let (back, front) = (V(WEST + 0.08, FLOOR + 2.42, 0.), V(-35.25, FLOOR + 2.0, 0.));
    // It hangs from five places in front and five at the wall, and sags between them.
    let at = |t: f32, w: f32| {
        let z = z0 + (z1 - z0) * t;
        let bow = (t * 4. * std::f32::consts::PI).sin().abs();
        let p = back.mix(front, w);
        let belly = 0.17 * (w * std::f32::consts::PI).sin() * (0.5 + 0.5 * (t * std::f32::consts::PI).sin());
        let hem = 0.09 * bow * (w * w * w + 0.3 * (1. - w).powi(3));
        V(p.0 + 0.03 * folds(t * 9., w * 3., 1.), p.1 - belly - hem + 0.018 * folds(t * 13., w * 5., 6.), z + 0.02 * folds(w * 6., t * 4., 2.))
    };
    cloth(b, (24, 10), plain(0x2c3a3a, 0.5), true, at);
    // Its front edge hangs down a hand's width.
    cloth(b, (24, 2), plain(0x31403f, 0.55), true, |t, w| at(t, 1.) + V(0.012 * folds(t * 30., 0., 4.) + 0.01, -0.16 * w * (0.7 + 0.3 * folds(t * 11., 2., 8.)), 0.));
    // It keeps the light away from the bed as well.
    for i in 0..3 {
        let x = |k: i32| back.0 + (front.0 - back.0) * k as f32 / 3.;
        let y = back.1 + (front.1 - back.1) * (i as f32 + 0.5) / 3. - 0.02;
        b.solids_for_light.push(bake::Solid::new(V(x(i), y, z0), V(x(i + 1), y + 0.02, z1), plain(0x2c3a3a, 0.5)));
    }
    let was = std::mem::replace(&mut b.fine, true);
    let rope = 0x6b6450;
    // From its corners to the column, the pilaster and the wall.
    for (a, z) in [(at(0., 1.), V(COLUMN - 0.4, FLOOR + 2.3, -11.75)), (at(1., 1.), V(COLUMN - 0.4, FLOOR + 2.34, -6.3)), (at(0.5, 1.), V(COLUMN - 0.42, FLOOR + 2.69, -9.))] {
        cables(b, a, z, 0.05, 1, 0.004, rope);
    }
    cluster(b, V(WEST, FLOOR + 2.2, z0), V(-35.1, FLOOR + 2.6, z1), PLATE, |batch| {
        for k in 0..5 {
            let t = k as f32 / 4.;
            for (w, out) in [(0., X), (1., X)] {
                let p = at(t, w);
                ring(batch, p + X * 0.01, (Y, Z), 0.014, 0.004, (BRASS, 0.6), (10, 4));
                let _ = out;
            }
            bolt(batch, V(WEST, back.1 + 0.02, z0 + (z1 - z0) * t), X, 0.012, (BARE, 0.8));
        }
    });
    b.fine = was;
}

/// A wall against the draught: two doors from two different flats and a sheet from a roof.
fn doors(b: &mut Builder) {
    let (low, high) = DOORS;
    let z = (low.2 + high.2) * 0.5;
    b.solids_for_light.push(bake::Solid::new(low, high - V(0., 0.05, 0.), plain(0x3a352a, 1.)));
    for (i, (x, tint, inner)) in [(low.0 + 0.45, 0x565240, 0x4a4636), (low.0 + 1.34, 0x2e3d3a, 0x263330)].into_iter().enumerate() {
        let mut k = Bench::new(b, V(x, FLOOR, z), if i == 0 { 1.6 } else { -2.2 });
        let mut d = k.part(O, 0., if i == 0 { 1.2 } else { -1. });
        d.board(V(0., 0.985, 0.), V(0.86, 1.97, 0.036), 0.004, plain(tint, 0.75));
        for s in [-1., 1.] {
            // Panels: a frame that stands out, and the field in it.
            for (y, tall) in [(0.48, 0.62), (1.42, 0.86)] {
                for u in [-0.19, 0.19] {
                    d.board(V(u, y, s * 0.017), V(0.31, tall, 0.012), 0.004, plain(inner, 0.85));
                    d.board(V(u, y, s * 0.021), V(0.23, tall - 0.08, 0.012), 0.005, plain(tint, 0.75));
                }
            }
            if i == 0 {
                d.board(V(0.36, 1.02, s * 0.022), V(0.045, 0.2, 0.008), 0.003, metal(0x6a5c39, 0.5));
                d.rod(V(0.36, 1.05, s * 0.02), V(0.36, 1.05, s * 0.065), 0.008, metal(0x6a5c39, 0.45));
                d.rod(V(0.36, 1.05, s * 0.06), V(0.25, 1.05, s * 0.06), 0.009, metal(0x6a5c39, 0.4));
            } else {
                // The hole where the lock was.
                d.board(V(-0.37, 1.02, s * 0.0185), V(0.05, 0.1, 0.002), 0.001, plain(0x080807, 1.));
            }
        }
        for h in [0.24, 1.0, 1.76] {
            d.board(V(if i == 0 { -0.43 } else { 0.43 }, h, 0.), V(0.012, 0.1, 0.05), 0.003, metal(0x5a5448, 0.7));
        }
    }
    // Corrugated iron, cut with whatever was at hand.
    let (x0, x1) = (low.0 + 1.72, high.0);
    cloth(b, (28, 1), Paint(PLATE, 0x5a4230, 1.05), true, |t, w| V(x0 + (x1 - x0) * t, FLOOR + 0.02 + (1.78 + 0.05 * folds(t * 9., 0., 5.)) * w, z + 0.045 + 0.011 * (t * 28. * 1.5708).sin()));
    // Wire that keeps it together, and a blanket over the top.
    let was = std::mem::replace(&mut b.fine, true);
    cluster(b, low - V(0., 0., 0.1), high + V(0., 0.1, 0.1), PLATE, |batch| {
        for (x, h) in [(low.0 + 0.9, 0.5), (low.0 + 0.9, 1.6), (low.0 + 1.76, 1.3), (low.0 + 1.76, 0.4)] {
            ring(batch, V(x, FLOOR + h, z + 0.01), (X, Z), 0.05, 0.0025, (0x55504a, 0.8), (12, 4));
        }
    });
    b.fine = was;
    let top = FLOOR + 1.985;
    cloth(b, (10, 12), plain(0x43382f, 1.1), true, |t, w| {
        let x = low.0 + 0.62 + 0.95 * t + 0.02 * folds(w * 5., t * 3., 1.);
        // Up on one side, over the edge, and down on the other.
        let s = w * 1.15 - 0.5;
        let over = 0.035;
        if s.abs() < over { V(x, top + 0.012, z + s) } else { V(x, top + 0.01 - (s.abs() - over) * (1. + 0.05 * folds(t * 7., 0., 2.)), z + s.signum() * (over + 0.02 + 0.014 * folds(t * 14., w * 2., 7.))) }
    });
}

// ----------------------------------------------------------------- the washing

/// Clothes on a line. They end above everybody's eyes, so that they hide nobody.
fn washing(b: &mut Builder) {
    for (n, (a, z)) in LINES.into_iter().enumerate() {
        let sag = 0.14;
        let on = |t: f32| a.mix(z, t) - Y * (sag * 4. * t * (1. - t));
        let was = std::mem::replace(&mut b.fine, true);
        cables(b, a, z, sag, 1, 0.004, 0x77705c);
        b.fine = was;
        let list: &[(f32, u8, u32)] = if n == 0 {
            &[(0.13, 0, 0x5c5a50), (0.32, 1, 0x3b444a), (0.46, 2, 0x4d3029), (0.62, 0, 0x6b6552), (0.76, 3, 0x59503a), (0.88, 2, 0x353a33)]
        } else {
            &[(0.2, 3, 0x4a4c4a), (0.36, 1, 0x5e4b38), (0.62, 0, 0x4f473c)]
        };
        for (i, &(t, what, tint)) in list.iter().enumerate() {
            let way = (z - a).unit();
            let r = |k: i32| chance((n as i32 * 100 + i as i32 * 17 + k * 5 + 77) as u32);
            let p = on(t);
            let paint = plain(tint, 1.05);
            let side = cross(Y, way).unit();
            let seed = r(0) * 20.;
            // A cloth over the line, `wide` along it, that falls `tall` in front and a bit behind.
            let drape = |b: &mut Builder, off: f32, front: f32, wide: f32, tall: f32, taper: f32| {
                cloth(b, ((wide * 20.) as usize + 2, 9), paint, true, |u, w| {
                    let along = (u - 0.5) * wide * (1. - taper * w);
                    let wave = 0.03 * w * folds(u * 7., w * 1.5, seed) + 0.018 * (u * 11. + seed).sin() * w;
                    p + way * (off + along) + side * (front * w.min(0.2) * 5. + wave) - Y * (tall * w * (1. + 0.02 * folds(u * 5., 0., seed + 3.)) - 0.02 * (u * 3.14).sin() * (1. - w))
                });
            };
            let mut pegs = vec![-0.18, 0.18];
            match what {
                // A sheet or a towel.
                0 => {
                    drape(b, 0., 0.006, 0.86, 0.78, 0.);
                    pegs = vec![-0.4, 0., 0.4];
                }
                // A shirt, upside down as one hangs it, with its arms.
                1 => {
                    drape(b, 0., 0.006, 0.52, 0.7, -0.05);
                    for s in [-1., 1.] {
                        cloth(b, (3, 6), paint, true, |u, w| {
                            p + way * (s * (0.27 + 0.05 * w + 0.13 * (u - 0.5) * (1. - 0.3 * w))) + side * (-0.03 + 0.03 * w * folds(w * 3., u, seed + s)) - Y * (0.5 + 0.03 * u - 0.5 * (1. - w) + 0.09 * w)
                        });
                    }
                }
                // Something small, for somebody small.
                2 => {
                    drape(b, 0., 0.006, 0.3, 0.36, 0.1);
                    for s in [-1., 1.] {
                        cloth(b, (2, 3), paint, true, |u, w| p + way * (s * 0.08 + 0.11 * (u - 0.5)) + side * (0.03 * folds(u * 7. - 3.5, w * 1.5, seed)) - Y * (0.34 + 0.2 * w + 0.01 * u));
                    }
                    pegs = vec![-0.12, 0.12];
                }
                // Trousers over the line.
                _ => {
                    drape(b, 0., 0.03, 0.36, 0.62, 0.05);
                    drape(b, 0.05, -0.05, 0.34, 0.5, 0.08);
                }
            }
            let was = std::mem::replace(&mut b.fine, true);
            cluster(b, p - V(0.45, 0.1, 0.45), p + V(0.45, 0.1, 0.45), WOOD, |batch| {
                for u in pegs {
                    let q = on(t + u / (z - a).len()) + side * 0.002;
                    block(batch, q - Y * 0.012, [way * 0.005, Y * 0.036, side * 0.009], (0x7a6547, 3.9));
                }
            });
            b.fine = was;
        }
    }
}

// ------------------------------------------------------------ light and water

/// Five bulbs from a fairground on one cable, along the edge of the tarpaulin.
fn bulbs(b: &mut Builder) {
    let points = [V(COLUMN - 0.42, FLOOR + 2.55, -11.65), V(-35.2, FLOOR + 2.02, -11.0), V(-35.2, FLOOR + 1.98, -9.2), V(-35.2, FLOOR + 2.0, -7.3), V(WEST + 0.14, FLOOR + 2.3, -6.12)];
    let was = std::mem::replace(&mut b.fine, true);
    for w in points.windows(2) {
        cables(b, w[0], w[1], 0.1, 1, 0.005, 0x121211);
    }
    b.fine = was;
    for (i, p) in level::plans::under::BULBS.into_iter().enumerate() {
        let dead = i == 1;
        bare_bulb(b, p, p + Y * 0.1, if dead { 0 } else { 0xffb45e }, 0.022);
    }
}

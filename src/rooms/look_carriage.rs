//! The last train: a carriage that stopped at the station forty years ago and has rusted since.
//!
//! Steel with flutes below the windows, a band of paint that was once the colour of the line,
//! hard seats in two colours, poles worn bright by a million hands. Its front looks south, where
//! somebody has leant a ladder against it. One tube of its lighting still tries.
use super::ironwork::*;
use super::station::HEAD;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use level::plans::under::{CAR, RAIL, TRACKBED};
use mesh::{cross, emit};

/// Floor, sill and head of the windows, top of the walls inside.
const FLOOR: f32 = CAR.0 .1 + 0.2;
const SILL: f32 = FLOOR + 0.9;
const LINTEL: f32 = SILL + 1.1;
const CEILING: f32 = CAR.1 .1 - 0.2;
/// Where the side turns into the roof.
const EAVES: f32 = CAR.1 .1 - 0.36;
const DOORS: [f32; 2] = [-18., -10.];
const SOUTH: f32 = CAR.1 .2;
const NORTH: f32 = CAR.0 .2;

const STEEL: Paint = Paint(PLATE, 0x57534a, 0.62);
const BAND: Paint = plain(0x213f45, 0.5);
const RUBBER: Tone = (0x0e0e0d, 3.7);
const FRAME: Tone = (0x6b6759, 0.5);
const LINING: Paint = plain(0x6b6450, 0.5);

pub fn build(b: &mut Builder) {
    for s in [-1., 1.] {
        side(b, s);
    }
    roof(b);
    front(b);
    rear(b);
    inside(b);
    seats(b);
    below(b);
}

/// Lying ribs in the steel, from `z0` to `z1`.
fn flutes(b: &mut Builder, x: f32, s: f32, (z0, z1): (f32, f32), (y0, y1): (f32, f32)) {
    let n = ((y1 - y0) / 0.062).round() as i32;
    let tall = (y1 - y0) / n as f32;
    let out = X * s;
    relief(b, (V(x, y0, z0), Z * (z1 - z0), Y * (y1 - y0)), out, PLATE, |batch| {
        batch.color(0x5f5b51, 0.42);
        for i in 0..n {
            let y = y0 + tall * i as f32;
            // Half a round, in four strips.
            let at = |k: i32| {
                let a = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / 4.);
                let n = (out * a.sin() - Y * (a.cos() * 0.9)).unit();
                (V(x, y + tall * (0.5 - 0.5 * a.cos()), 0.) + out * (0.012 * a.sin()), n)
            };
            for k in 0..4 {
                let ((p, m), (q, o)) = (at(k), at(k + 1));
                for (w, z, n) in [(p, z0, m), (p, z1, m), (q, z1, o), (q, z0, o)] {
                    emit(batch, V(w.0, w.1, z), n);
                }
            }
        }
    });
}

/// The frame of a window: metal around it, rubber inside, and corners that are not square.
/// `long` runs along the wall.
fn window(b: &mut Builder, low: V, long: V, tall: f32, out: V, bars: &[f32]) {
    relief(b, (low, long, Y * tall), out, PLATE, |batch| {
        let way = long.unit();
        let wide = long.len();
        let post = |batch: &mut geometry::Batch, u: f32, half: f32, y0: f32, y1: f32, d: f32, c: Tone| {
            block(batch, low + way * u + Y * ((y0 + y1) * 0.5) + out * (d * 0.5), [way * half, Y * ((y1 - y0) * 0.5), out * (d * 0.5)], c);
        };
        for u in [0., wide] {
            post(batch, u, 0.03, -0.03, tall + 0.03, 0.02, FRAME);
        }
        for u in bars {
            post(batch, *u, 0.022, 0., tall, 0.016, FRAME);
        }
        for y in [0., tall] {
            post(batch, wide * 0.5, wide * 0.5 + 0.03, y - 0.03, y + 0.03, 0.02, FRAME);
        }
        // The upper part can be tilted open, if one still finds the handle.
        post(batch, wide * 0.5, wide * 0.5, tall * 0.74 - 0.014, tall * 0.74 + 0.014, 0.014, FRAME);
        let mut fields: Vec<f32> = vec![0.03];
        for u in bars {
            fields.extend([*u - 0.022, *u + 0.022]);
        }
        fields.push(wide - 0.03);
        batch.color(RUBBER.0, 0.9);
        for f in fields.chunks(2) {
            for (u, su) in [(f[0], 1.), (f[1], -1.)] {
                for (y, sy) in [(0.03, 1.), (tall - 0.03, -1.)] {
                    // A quarter of a circle is what is left out of the corner.
                    let r = 0.075;
                    let c = low + way * u + Y * y + out * 0.008;
                    for k in 0..4 {
                        let a = |k: i32| {
                            let a = std::f32::consts::FRAC_PI_2 * k as f32 / 4.;
                            c + way * (su * r * (1. - a.cos())) + Y * (sy * r * (1. - a.sin()))
                        };
                        [c, a(k), a(k + 1), c].into_iter().for_each(|q| emit(batch, q, out));
                    }
                }
            }
        }
    });
}

fn side(b: &mut Builder, s: f32) {
    let out = X * s;
    let x = if s < 0. { CAR.0 .0 } else { CAR.1 .0 };
    let inner = x - s * 0.1;
    let foot = CAR.0 .1;
    let wall = |b: &mut Builder, z0: f32, z1: f32, y0: f32, y1: f32| b.slab(V(x.min(inner), y0, z0), V(x.max(inner), y1, z1), STEEL);
    for (z0, z1) in [(NORTH, -18.8), (-17.2, -16.), (-12., -10.8), (-9.2, SOUTH)] {
        wall(b, z0, z1, foot, EAVES);
    }
    wall(b, -16., -12., foot, SILL);
    wall(b, -16., -12., LINTEL, EAVES);
    for z in DOORS {
        wall(b, z - 0.8, z + 0.8, FLOOR + 2.1, EAVES);
        wall(b, z - 0.8, z + 0.8, foot, FLOOR);
    }
    // Flutes below the windows and a few above, the coloured band between them.
    for (z0, z1) in [(NORTH, -18.86), (-17.14, -10.86), (-9.14, SOUTH - 0.1)] {
        flutes(b, x, s, (z0, z1), (foot + 0.02, SILL - 0.17));
        let (p, q) = (V(x, SILL - 0.16, z0), V(x + s * 0.004, SILL - 0.035, z1));
        relief(b, (p, Z * (z1 - z0), Y * 0.125), out, BAND.0, |batch| {
            crate_of(batch, V(p.0.min(q.0), p.1, z0), V(p.0.max(q.0), q.1, z1), (BAND.1, BAND.2));
        });
    }
    // Windows. Behind the small ones at both ends somebody has painted the glass black.
    window(b, V(x, SILL, -16.), Z * 4., 1.1, out, &[1.333, 2.667]);
    window(b, V(inner, SILL, -16.), Z * 4., 1.1, out * -1., &[1.333, 2.667]);
    for (z0, long) in [(-20.55, 1.3), (-8.75, 1.2)] {
        for (at, out) in [(x, out), (inner, out * -1.)] {
            relief(b, (V(at, SILL, z0), Z * long, Y * 1.1), out, PLASTER, |batch| {
                let p = V(at, SILL, z0) + out * 0.003;
                batch.color(0x090b0c, 3.1);
                [p, p + Z * long, p + Z * long + Y * 1.1, p + Y * 1.1].into_iter().for_each(|q| emit(batch, q, out));
            });
            window(b, V(at, SILL, z0), Z * long, 1.1, out, &[]);
        }
    }
    // The leaves of the doors have gone into the wall and left their edges showing, each as far as it
    // got. Rubber on them, a post on either side, a step of ribbed steel.
    for (i, z) in DOORS.into_iter().enumerate() {
        let r = |k: i32| chance((i as i32 * 31 + k * 7 + if s < 0. { 3 } else { 90 }) as u32);
        let mut k = Bench::new(b, V(x - s * 0.05, FLOOR, z), 90. * s);
        for t in [-1., 1.] {
            let stuck = 0.05 + 0.2 * r(t as i32 + 1) * r(t as i32 + 4);
            k.board(V(t * (0.8 - stuck * 0.5), 1.05, 0.), V(stuck, 2.08, 0.034), 0.006, Paint(PLATE, 0x625d50, 0.55));
            k.board(V(t * (0.8 - stuck), 1.05, 0.), V(0.03, 2.08, 0.03), 0.012, plain(0x0e0e0d, 0.8));
            k.board(V(t * 0.815, 1.06, 0.055), V(0.05, 2.18, 0.02), 0.006, metal(0x6b6759, 0.5));
            k.board(V(t * 0.815, 1.06, -0.055), V(0.05, 2.18, 0.02), 0.006, metal(0x6b6759, 0.5));
        }
        k.board(V(0., 2.12, 0.055), V(1.68, 0.05, 0.03), 0.008, metal(0x6b6759, 0.5));
        k.board(V(0., -0.012, 0.03), V(1.58, 0.03, 0.14), 0.004, Paint(TREAD, 0x5a5242, 0.7));
        // The orange eye that blinked before they shut.
        k.board(V(0.62, 2.21, 0.058), V(0.1, 0.05, 0.03), 0.01, plain(0x5a2c0c, 0.3));
        k.board(V(0., 2.215, -0.06), V(1.5, 0.12, 0.02), 0.006, plain(0x1d1d1b, 0.7));
    }
    // Where the sheet meets the frame: a rail along the eaves and a row of rivets.
    let was = std::mem::replace(&mut b.fine, true);
    for part in 0..4 {
        let z0 = NORTH + 3.5 * part as f32;
        cluster(b, V(x - 0.03, foot, z0), V(x + 0.03, EAVES, z0 + 3.5), PLATE, |batch| {
            let y = EAVES - 0.045;
            bolts(batch, V(x, y, z0 + 0.06), V(x, y, z0 + 3.44), 0.13, out, 0.009, (0x55503f, 0.8));
            crate_of(batch, V(x.min(x + s * 0.02), y - 0.05, z0), V(x.max(x + s * 0.02), y - 0.03, z0 + 3.5), (0x4d493f, 0.8));
        });
    }
    b.fine = was;
}

fn roof(b: &mut Builder) {
    let (low, high) = CAR;
    let r = high.1 - EAVES;
    let paint = Paint(PLATE, 0x3f3b33, 0.95);
    b.slab(V(low.0 + r, high.1 - 0.03, NORTH), V(high.0 - r, high.1, SOUTH), paint);
    for s in [-1., 1.] {
        let x = if s < 0. { low.0 + r } else { high.0 - r };
        for part in 0..4 {
            let z0 = NORTH + 3.5 * part as f32;
            let n = (X * s + Y).unit();
            relief(b, (V(x + s * r, EAVES, z0), Z * 3.5, V(-s * r, r, 0.)), n, PLATE, |batch| {
                batch.color(0x4b473d, 0.7);
                let at = |k: i32| {
                    let a = std::f32::consts::FRAC_PI_2 * k as f32 / 6.;
                    let d = X * (s * a.cos()) + Y * a.sin();
                    (V(x, EAVES, 0.) + d * r, d)
                };
                for k in 0..6 {
                    let ((p, m), (q, o)) = (at(k), at(k + 1));
                    for (w, z, n) in [(p, z0, m), (p, z0 + 3.5, m), (q, z0 + 3.5, o), (q, z0, o)] {
                        emit(batch, V(w.0, w.1, z), n);
                    }
                }
            });
        }
    }
    b.solids_for_light.push(bake::Solid::new(V(low.0 + 0.1, CEILING, NORTH), V(high.0 - 0.1, high.1 - 0.05, SOUTH), paint));
    // Ribs across, and the hump of the ventilation.
    let mut k = Bench::new(b, V(RAIL, high.1, (NORTH + SOUTH) * 0.5), 0.);
    for i in 0..9 {
        k.board(V(0., 0.008, -6.4 + 1.6 * i as f32), V(2.4, 0.02, 0.05), 0.006, paint);
    }
    for z in [-4.4, 3.2] {
        k.board(V(0., 0.07, z), V(1.5, 0.16, 1.9), 0.05, Paint(PLATE, 0x37342d, 1.));
        for i in 0..7 {
            k.board(V(0., 0.155, z - 0.6 + 0.2 * i as f32), V(1.1, 0.012, 0.07), 0.004, plain(0x12110f, 0.9));
        }
    }
}

/// The face of the train. It was yellow, so that people on the track would see it.
fn front(b: &mut Builder) {
    let (x0, x1) = (CAR.0 .0, CAR.1 .0);
    let foot = CAR.0 .1;
    let yellow = plain(0x6b571d, 0.62);
    let z = SOUTH;
    let wall = |b: &mut Builder, xa: f32, xb: f32, y0: f32, y1: f32, paint: Paint| b.slab(V(xa, y0, z - 0.1), V(xb, y1, z), paint);
    wall(b, x0 + 0.1, x1 - 0.1, foot, FLOOR + 0.95, yellow);
    wall(b, x0 + 0.1, x1 - 0.1, FLOOR + 2., CEILING + 0.16, STEEL);
    for (a, e) in [(x0 + 0.1, -23.5), (-22.6, -21.8), (-20.9, x1 - 0.1)] {
        wall(b, a, e, FLOOR + 0.95, FLOOR + 2., STEEL);
    }
    for x in [-23.5, -21.8] {
        window(b, V(x, FLOOR + 0.95, z), X * 0.9, 1.05, Z, &[]);
        window(b, V(x, FLOOR + 0.95, z - 0.1), X * 0.9, 1.05, Z * -1., &[]);
    }
    // Rounded corners.
    for (x, a) in [(x0 + 0.1, 90.), (x1 - 0.1, 0.)] {
        let post = Axle::new(V(x, foot, z - 0.1), Y);
        let _ = a;
        cluster(b, V(x - 0.13, foot, z - 0.22), V(x + 0.13, EAVES, z + 0.03), PLATE, |batch| post.lathe(batch, &[(0., 0.12), (EAVES - foot, 0.12)], (0., 360.), 20, (0x5a553f, 0.6)));
    }
    let mut k = Bench::new(b, V(RAIL, FLOOR, z), 0.);
    // The door in the middle, for people who have to walk through the tunnel.
    k.board(V(0., 1.02, 0.012), V(0.66, 2.0, 0.03), 0.012, yellow);
    k.board(V(0., 1.5, 0.026), V(0.42, 0.62, 0.012), 0.004, plain(0x090b0c, 0.12));
    k.rod(V(0.25, 0.85, 0.05), V(0.25, 1.1, 0.05), 0.012, Paint(PLATE, 0x35322b, 0.9));
    // Where it went, in a window of its own.
    k.board(V(0., 2.2, 0.01), V(1.5, 0.24, 0.03), 0.01, plain(0x141412, 0.6));
    // Two lamps on each side: glass eyes, one of them put out.
    for u in [-1.12, 1.12] {
        k.board(V(u, 0.5, 0.012), V(0.56, 0.27, 0.035), 0.03, metal(0x4c4940, 0.6));
        for d in [-0.13, 0.13] {
            let q = V(u + d, 0.5, 0.03);
            k.drum(q, q + Z * 0.03, (0.105, 0.1), metal(0x7a766b, 0.35), 20);
            k.drum(q + Z * 0.028, q + Z * 0.034, (0.085, 0.082), if u > 0. && d > 0. { plain(0x0a0a0a, 0.8) } else if d * u > 0. { plain(0x8f8b7c, 0.08) } else { plain(0x3d0e09, 0.12) }, 18);
        }
    }
    // Ribs that keep two trains from climbing onto each other, a skirt, the coupler and its hoses.
    for h in [-0.02, 0.07, 0.16] {
        k.board(V(0., h - 0.12, 0.05), V(2.9, 0.035, 0.12), 0.01, metal(0x4c473c, 0.8));
    }
    k.board(V(0., -0.42, -0.02), V(2.9, 0.36, 0.05), 0.02, Paint(PLATE, 0x3a362c, 0.95));
    k.board(V(0., -0.34, 0.2), V(0.26, 0.24, 0.46), 0.03, Paint(PLATE, 0x3a2f25, 0.9));
    k.board(V(0., -0.34, 0.46), V(0.4, 0.32, 0.12), 0.03, Paint(PLATE, 0x43362a, 0.85));
    k.drum(V(-0.08, -0.34, 0.52), V(-0.08, -0.34, 0.58), (0.055, 0.03), metal(0x5a4a38, 0.7), 14);
    for (u, c) in [(-0.42, 0x4a1b14), (0.42, 0x1a2530), (0.55, 0x161616)] {
        k.cable(V(u, -0.2, 0.03), V(u * 0.6, -0.52, 0.42), 0.12, 0.018, plain(c, 0.8));
    }
    for u in [-0.85, 0.85] {
        k.rod(V(u, 0.93, 0.05), V(u * 0.62, 1.55, 0.045), 0.008, plain(0x141413, 0.6));
    }
}

/// The other end was joined to the next carriage. What is left is the rubber passage between
/// them.
fn rear(b: &mut Builder) {
    let z = NORTH;
    let (x0, x1) = (CAR.0 .0, CAR.1 .0);
    let foot = CAR.0 .1;
    let (a, e, top) = (RAIL - 0.55, RAIL + 0.55, FLOOR + 2.1);
    b.slab(V(x0 + 0.1, foot, z), V(a, CEILING + 0.16, z + 0.1), STEEL);
    b.slab(V(e, foot, z), V(x1 - 0.1, CEILING + 0.16, z + 0.1), STEEL);
    b.slab(V(a, top, z), V(e, CEILING + 0.16, z + 0.1), STEEL);
    let was = std::mem::replace(&mut b.fine, false);
    cluster(b, V(a - 0.2, foot, z - 0.62), V(e + 0.2, top + 0.2, z), LEATHER, |batch| {
        for i in 0..9 {
            let (d, c) = (0.02 + 0.062 * i as f32, if i % 2 == 0 { (0x161615, 0.9) } else { (0x0b0b0a, 1.) });
            let (g, hang) = (if i % 2 == 0 { 0.13 } else { 0.06 }, 0.004 * (i * i) as f32);
            // Torn on one side, so it hangs.
            let lower = if i > 5 { 0.5 + 0.2 * (i - 5) as f32 } else { 0. };
            crate_of(batch, V(a - g, foot + 0.05, z - d - 0.04), V(a - 0.01, top - hang, z - d), c);
            crate_of(batch, V(e + 0.01, foot + 0.05 + lower, z - d - 0.04), V(e + g, top - hang * 1.6, z - d), c);
            block(batch, V(RAIL, top + g * 0.5 - hang * 1.3, z - d - 0.02), [V(0.55 + g, -hang * 0.3, 0.), Y * (g * 0.5), Z * 0.02], c);
        }
    });
    b.fine = was;
    let mut k = Bench::new(b, V(RAIL, FLOOR, z), 180.);
    k.board(V(0., -0.03, 0.3), V(1.0, 0.03, 0.56), 0.006, Paint(TREAD, 0x4a4235, 0.8));
    k.board(V(0., -0.34, 0.25), V(0.26, 0.24, 0.5), 0.03, Paint(PLATE, 0x3a2f25, 0.9));
    // A chain, so that nobody steps into nothing.
    chain(b, V(a, FLOOR + 0.98, z - 0.02), V(e, FLOOR + 0.94, z - 0.02), 0.045, 0x5a5346);
}

fn inside(b: &mut Builder) {
    let (x0, x1) = (CAR.0 .0 + 0.1, CAR.1 .0 - 0.1);
    let (z0, z1) = (NORTH + 0.1, SOUTH - 0.1);
    // Floor: grey rubber, worn through to the glue where everybody stood, ribbed plates at the doors.
    b.slab(V(x0, FLOOR - 0.02, z0), V(x1, FLOOR, z1), plain(0x24241f, 0.55));
    for z in DOORS {
        b.slab(V(x0, FLOOR, z - 0.8), V(x1, FLOOR + 0.003, z + 0.8), Paint(TREAD, 0x3b372d, 0.75));
    }
    for (z, rx, rz, seed) in [(-13.8, 0.34, 2.4, 71), (-19.6, 0.4, 0.9, 72), (-8.6, 0.6, 0.6, 73)] {
        blot(b, V(RAIL, FLOOR + 0.001, z), (rx, rz), seed, plain(0x37332a, 0.8));
    }
    // The rain gets in through the roof. Around the water the rubber is damp.
    blot(b, V(-22.9, FLOOR + 0.004, -11.3), (0.56, 0.9), 75, plain(0x1d1d19, 0.34));
    blot(b, V(-22.9, FLOOR + 0.005, -11.3), (0.44, 0.74), 75, plain(0x191a17, 0.13));
    // Lining of the walls, in pieces with a strip over every joint.
    for (x, out) in [(x0, X), (x1, X * -1.)] {
        let field = |b: &mut Builder, z0: f32, z1: f32, y0: f32, y1: f32, paint: Paint| {
            relief(b, (V(x, y0, z0), Z * (z1 - z0), Y * (y1 - y0)), out, paint.0, |batch| {
                batch.color(paint.1, paint.2);
                let p = V(x, y0, z0) + out * 0.004;
                [p, p + Z * (z1 - z0), p + Z * (z1 - z0) + Y * (y1 - y0), p + Y * (y1 - y0)].into_iter().for_each(|q| emit(batch, q, out));
            });
        };
        for (a, e) in [(z0, -18.85), (-17.15, -10.85), (-9.15, z1)] {
            field(b, a, e, FLOOR, SILL - 0.04, LINING);
            field(b, a, e, LINTEL + 0.04, CEILING, LINING);
            field(b, a, e, FLOOR, FLOOR + 0.12, plain(0x1c1b18, 0.7));
        }
        field(b, -17.15, -16.04, SILL - 0.04, LINTEL + 0.04, LINING);
        field(b, -11.96, -10.85, SILL - 0.04, LINTEL + 0.04, LINING);
        for z in [-17.12, -16.06, -11.94, -10.88] {
            relief(b, (V(x, FLOOR, z - 0.02), Z * 0.04, Y * (CEILING - FLOOR)), out, PLATE, |batch| {
                let p = V(x, FLOOR, z);
                block(batch, p + Y * 1.2 + out * 0.006, [Z * 0.016, Y * 1.2, out * 0.004], FRAME);
            });
        }
        // Frames for the advertisements above the windows, sloping towards the reader.
        let s = out.0;
        for i in 0..5 {
            let z = -15.75 + 0.92 * i as f32;
            relief(b, (V(x + s * 0.02, LINTEL + 0.08, z), Z * 0.88, Y * 0.26), out, PLASTER, |batch| {
                let c = V(x + s * 0.045, LINTEL + 0.2, z + 0.44);
                let lean = (Y + out * 0.35).unit();
                block(batch, c, [Z * 0.44, lean * 0.13, cross(Z, lean) * 0.006], (0x2a2926, 3.6));
                if chance(i as u32 * 5 + if s > 0. { 3 } else { 40 }) > 0.35 {
                    let tint = [0x7a7257, 0x5a3a30, 0x3a4a48, 0x6b6242][(i as usize + if s > 0. { 1 } else { 0 }) % 4];
                    let face = cross(Z, lean) * if cross(Z, lean).dot(out) > 0. { 1. } else { -1. };
                    batch.color(tint, 3.8);
                    let q = c + face * 0.008;
                    [q - Z * 0.4 - lean * 0.1, q + Z * 0.4 - lean * 0.1, q + Z * 0.4 + lean * 0.1, q - Z * 0.4 + lean * 0.1].into_iter().for_each(|w| emit(batch, w, face));
                }
            });
        }
    }
    // Ceiling: panels, a trough on either side of the middle with tubes behind milky covers.
    b.slab(V(x0, CEILING - 0.004, z0), V(x1, CEILING, z1), plain(0x57523f, 0.7));
    let mut k = Bench::new(b, V(RAIL, CEILING, (z0 + z1) * 0.5), 0.);
    for u in [-0.62, 0.62] {
        for i in 0..7 {
            let z = -5.7 + 1.9 * i as f32;
            // Some covers are gone. Behind them are the sockets.
            let there = chance((i * 3 + if u > 0. { 1 } else { 20 }) as u32) > 0.3;
            k.board(V(u, -0.02, z), V(0.26, 0.04, 1.8), 0.006, metal(0x4a473d, 0.8));
            if there {
                k.board(V(u, -0.045, z), V(0.2, 0.03, 1.74), 0.012, plain(0x8a836c, 0.35));
            } else {
                for t in [-0.84, 0.84] {
                    k.board(V(u, -0.06, z + t), V(0.05, 0.05, 0.03), 0.006, plain(0x6b6657, 0.6));
                }
            }
        }
    }
    // The one tube that tries. A lamp of the level stands for it, with the same loose contact.
    let q = V(RAIL + 0.62, CEILING - 0.085, -12.0);
    cluster(b, q - Z * 0.8, q + Z * 0.8, GLOW, |batch| rod(batch, q - Z * 0.8, q + Z * 0.8, 0.017, (0xcfe6da, 2.37), 10));
    // Rails under the ceiling with straps, and poles.
    for u in [-0.72, 0.72] {
        let x = RAIL + u;
        for part in 0..3 {
            let (p, q) = (z0 + 0.4 + 4.3 * part as f32, z0 + 0.4 + 4.3 * (part + 1) as f32);
            cluster(b, V(x - 0.03, CEILING - 0.4, p), V(x + 0.03, CEILING, q), PLATE, |batch| {
                rod(batch, V(x, CEILING - 0.27, p), V(x, CEILING - 0.27, q), 0.017, (0x8a8578, 0.3), 10);
                for t in [0.12, 0.5, 0.88] {
                    let z = p + (q - p) * t;
                    rod(batch, V(x, CEILING - 0.27, z), V(x, CEILING, z), 0.011, (0x7a766a, 0.4), 8);
                }
            });
        }
        let was = std::mem::replace(&mut b.fine, true);
        for i in 0..12 {
            let r = |j: i32| chance((i * 9 + j + if u > 0. { 400 } else { 0 }) as u32);
            if r(0) < 0.4 {
                continue;
            }
            let z = -16.6 + 0.5 * i as f32 + 0.1 * r(1);
            let p = V(x, CEILING - 0.285, z);
            // A strap and a triangle, every one hanging a little differently.
            let lean = V(0.1 * (r(2) - 0.5), -1., 0.16 * (r(3) - 0.5)).unit();
            cluster(b, p - V(0.08, 0.34, 0.1), p + V(0.08, 0.02, 0.1), PLASTER, |batch| {
                bar(batch, p, p + lean * 0.17, Z, (0.028, 0.004), (0x191816, 3.7));
                let top = p + lean * 0.17;
                let (l, m) = (top + lean * 0.14 - Z * 0.075, top + lean * 0.14 + Z * 0.075);
                for (a, e) in [(top, l), (l, m), (m, top)] {
                    rod(batch, a, e, 0.0075, (0x6b6552, 3.4), 6);
                }
            });
        }
        b.fine = was;
    }
    for (u, z) in [(-0.72, -17.0), (0.72, -17.0), (-0.72, -11.0), (0.72, -11.0), (-0.72, -19.0), (0.72, -9.0)] {
        let p = V(RAIL + u, FLOOR, z);
        cluster(b, p, p + Y * (CEILING - FLOOR), PLATE, |batch| {
            rod(batch, p, p + Y * (CEILING - FLOOR), 0.019, (0x948f82, 0.24), 12);
            for (y, h) in [(0., 0.02), (CEILING - FLOOR - 0.02, 0.02)] {
                rod(batch, p + Y * y, p + Y * (y + h), 0.045, (0x5c584d, 0.6), 12);
            }
        });
    }
    // The desk of the driver.
    let mut k = Bench::new(b, V(RAIL, FLOOR, SOUTH - 0.31), 180.);
    k.board(V(0., 0.4, 0.), V(2.94, 0.8, 0.38), 0.02, plain(0x37413c, 0.7));
    let mut t = k.part(V(0., 0.82, 0.), 0., 14.);
    t.board(O, V(2.94, 0.05, 0.42), 0.02, plain(0x1f211e, 0.6));
    for i in 0..9 {
        let u = -1.15 + 0.17 * i as f32;
        t.drum(V(u, 0.02, 0.1), V(u, 0.045, 0.1), (0.017, 0.013), plain([0x6e1f16, 0x2c4a2f, 0x6b6552, 0x141412][i as usize % 4], 0.35), 10);
    }
    for u in [0.45, 0.7, 0.95] {
        t.drum(V(u, 0.02, -0.03), V(u, 0.035, -0.03), (0.075, 0.07), metal(0x5c584d, 0.5), 18);
        t.drum(V(u, 0.034, -0.03), V(u, 0.037, -0.03), (0.062, 0.062), plain(0x8a836c, 0.2), 18);
    }
    t.drum(V(0.1, 0.02, 0.05), V(0.1, 0.06, 0.05), (0.05, 0.045), metal(0x4d493f, 0.6), 14);
    t.rod(V(0.1, 0.05, 0.05), V(0.16, 0.24, 0.1), 0.012, metal(0x8a8578, 0.3));
    t.drum(V(0.155, 0.225, 0.096), V(0.17, 0.27, 0.107), (0.024, 0.02), plain(0x4a1510, 0.4), 12);
}

/// Hard shells, orange and blue, screwed to a box with a heater in it.
fn seats(b: &mut Builder) {
    let shell = |b: &mut Builder, foot: V, turn: f32, count: i32, seed: u32| {
        let wide = 0.533 * count as f32;
        let mut k = Bench::new(b, foot, turn);
        k.board(V(0., 0.19, -0.05), V(wide - 0.02, 0.38, 0.42), 0.012, plain(0x3b392f, 0.7));
        for i in 0..(count * 3) {
            k.board(V(-wide * 0.5 + 0.177 * (i as f32 + 0.5), 0.17, 0.162), V(0.12, 0.2, 0.006), 0.002, plain(0x11110f, 0.9));
        }
        for i in 0..count {
            let r = chance(seed + i as u32 * 7);
            let u = (i as f32 - (count - 1) as f32 * 0.5) * 0.533;
            // One has been taken away by somebody who needed a chair.
            if r < 0.14 {
                for (x, z) in [(-0.12, -0.1), (0.12, -0.1), (-0.12, 0.1), (0.12, 0.1)] {
                    k.drum(V(u + x, 0.38, z), V(u + x, 0.4, z), (0.013, 0.012), metal(0x5c4a35, 0.9), 8);
                }
                continue;
            }
            let paint = plain(if (i + seed as i32) % 3 == 0 { 0x1f3a44 } else { 0x6e3416 }, 0.42);
            let mut p = k.part(V(u, 0.425, 0.03), 0., -5.);
            p.board(O, V(0.5, 0.035, 0.46), 0.017, paint);
            for s in [-1., 1.] {
                p.board(V(s * 0.235, 0.03, -0.02), V(0.035, 0.05, 0.4), 0.016, paint);
            }
            p.board(V(0., -0.012, 0.225), V(0.48, 0.045, 0.03), 0.014, paint);
            let mut p = k.part(V(u, 0.71, -0.24), 0., -11.);
            p.board(O, V(0.5, 0.52, 0.032), 0.016, paint);
            for s in [-1., 1.] {
                p.board(V(s * 0.235, -0.02, 0.025), V(0.035, 0.44, 0.04), 0.016, paint);
            }
            p.board(V(0., 0.25, 0.008), V(0.48, 0.035, 0.045), 0.016, paint);
        }
    };
    for (i, z) in [-16.35, -14., -11.65].into_iter().enumerate() {
        shell(b, V(-21.08, FLOOR, z), -90., 3, 11 + i as u32 * 40);
    }
    shell(b, V(-23.34, FLOOR, -14.), 90., 6, 211);
}

/// Wheels, frames and boxes below the floor.
fn below(b: &mut Builder) {
    let iron = (0x2a251e, 1.);
    let hub = HEAD + 0.33;
    for z in [-18.3, -9.6] {
        cluster(b, V(RAIL - 1.1, TRACKBED, z - 1.4), V(RAIL + 1.1, CAR.0 .1, z + 1.4), PLATE, |batch| {
            for s in [-1., 1.] {
                let x = RAIL + s * 0.98;
                crate_of(batch, V(x - 0.05, hub - 0.02, z - 1.35), V(x + 0.05, hub + 0.13, z + 1.35), iron);
                for d in [-0.95, 0.95] {
                    let w = Axle::new(V(RAIL + s * 0.7525, hub, z + d), X * s);
                    w.lathe(batch, &[(-0.10, 0.12), (-0.09, 0.36), (-0.065, 0.365), (-0.06, 0.33), (0.06, 0.32), (0.065, 0.27), (0.03, 0.24), (0.04, 0.12), (0.17, 0.1), (0.17, 0.)], (0., 360.), 28, (0x3c2c20, 0.75));
                    crate_of(batch, V(x - 0.09, hub - 0.14, z + d - 0.16), V(x + 0.09, hub + 0.12, z + d + 0.16), (0x302a22, 1.));
                }
                for k in 0..7 {
                    let y = hub - 0.1 + 0.035 * k as f32;
                    rod(batch, V(x, y, z), V(x, y + 0.02, z), 0.09, (0x3a332a, 0.9), 12);
                }
            }
            for d in [-0.95, 0.95] {
                rod(batch, V(RAIL - 0.7, hub, z + d), V(RAIL + 0.7, hub, z + d), 0.07, iron, 10);
            }
        });
    }
    // Batteries, a compressor, resistors: what hangs there is black and has doors.
    for (x0, x1, z0, z1) in [(-23.6, -22.7, -16.2, -14.4), (-23.55, -22.75, -14., -12.8), (-21.6, -20.8, -16., -13.4), (-21.7, -20.8, -12.9, -11.8)] {
        b.slab(V(x0, TRACKBED + 0.32, z0), V(x1, CAR.0 .1, z1), Paint(PLATE, 0x26221c, 1.));
    }
    // A skirt along both sides hides most of it.
    for s in [-1., 1.] {
        let x = if s < 0. { CAR.0 .0 + 0.03 } else { CAR.1 .0 - 0.03 };
        for (z0, z1) in [(NORTH + 0.1, -18.9), (-17.1, -10.9), (-9.1, SOUTH - 0.1)] {
            b.slab(V(x - 0.012, CAR.0 .1 - 0.2, z0), V(x + 0.012, CAR.0 .1 + 0.03, z1), Paint(PLATE, 0x3a362d, 0.9));
        }
    }
}

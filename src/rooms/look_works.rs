//! The maintenance corridor as one sees it: pipes, cables, lockers, drums and a blocked channel.
//!
//! Nobody has designed this corridor. A pipe was needed, so there is a pipe, on a bracket that
//! somebody bent from what was lying around, and the next one went below it. Everything heavy
//! that nobody wanted to carry any further still stands where it was put down.
use super::ironwork::*;
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use level::plans::under::works::{BOARDS, CHANNEL, DRUM, LOCKERS, MOTOR, PIPES, STOP, TABLE, WHEEL};
use mesh::{cross, emit};
use std::f32::consts::{PI, TAU};

const FLOOR: f32 = level::UNDER;
/// The faces of the walls: west, east, north, south, the short wall behind the bend, and the
/// wall of the generator hall.
const WEST: f32 = -27.85;
const EAST: f32 = -24.15;
const NORTH: f32 = -43.85;
const SOUTH: f32 = -30.2;
const BEND: f32 = -40.15;
const HALL: f32 = -18.2;
const NUT: Tone = (0x4a3c2c, 0.9);
const RUBBER: Tone = (0x141312, 3.62);

pub fn build(b: &mut Builder) {
    walls(b);
    floor(b);
    pipes(b);
    cable_ladder(b);
    let (low, high) = LOCKERS;
    lockers(b, V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5), 0., 5, 21, 3);
    super::service::helmet(b, V(low.0 + 0.3, high.1 + 0.002, -43.55), 30., 0x7d7a6d);
    reel(b);
    table(b);
    stop(b);
    super::hall::rails(b, STOP.1 .0 + 0.02, -18.);
    spare_motor(b);
    flywheel(b);
    pipe_store(b);
    boards(b);
    extractor(b, V(-20.9, FLOOR + 2.42, NORTH), Z);
}

/// Oil paint up to the shoulder, a dark line where it ends, what the mop has left above the
/// floor, and a kerb of mortar in the corner. `a` to `z` runs along the wall.
pub fn coat(b: &mut Builder, (a, z): (V, V), out: V, skin: f32, tint: u32, tall: f32) {
    band(b, (a, z), out, (FLOOR, FLOOR + tall), 0.01, 0.003, Paint(skin, tint, 0.72));
    band(b, (a, z), out, (FLOOR + tall - 0.012, FLOOR + tall + 0.03), 0.008, 0.0042, Paint(skin, 0x161714, 0.85));
    band(b, (a, z), out, (FLOOR, FLOOR + 0.13), 0.1, 0.0056, Paint(skin, 0x13110e, 0.85));
    let (low, high) = (V(a.0.min(z.0), FLOOR, a.2.min(z.2)), V(a.0.max(z.0), FLOOR, a.2.max(z.2)));
    let d = out * 0.045;
    b.slab(V(low.0.min(low.0 + d.0), FLOOR, low.2.min(low.2 + d.2)), V(high.0.max(high.0 + d.0), FLOOR + 0.07, high.2.max(high.2 + d.2)), Paint(CONCRETE, 0x3a3833, 0.95));
}

/// Where the paint has come off: a ragged patch of the wall behind it, with a pale rim of filler.
pub fn flaked(b: &mut Builder, p: V, out: V, (w, h): (f32, f32), seed: i32, wall: Paint) {
    let side = cross(Y, out);
    let luck = |i: i32| chance((seed * 53 + i * 11) as u32);
    const N: usize = 44;
    let edge: Vec<f32> = (0..N)
        .map(|i| {
            let a = i as f32 * TAU / N as f32;
            let wave = |k: f32, j: i32| (a * k + luck(j) * TAU).sin();
            0.8 + 0.2 * wave(2., 1) + 0.14 * wave(3., 2) + 0.1 * wave(7., 3) + 0.07 * wave(13., 4) + 0.05 * (luck(20 + i as i32) - 0.5)
        })
        .collect();
    for (grow, lift, paint) in [(1.0, 0.0062, Paint(skin_of(wall.0), 0x4f4a3e, 1.1)), (0.93, 0.0074, wall)] {
        let at = |i: usize| {
            let a = (i % N) as f32 * TAU / N as f32;
            // The rim is not equally wide everywhere.
            let r = edge[i % N] - if grow < 1. { 0.03 + 0.05 * luck(80 + (i % N) as i32 / 3) } else { 0. };
            p + side * (a.cos() * w * r) + Y * (a.sin() * h * r) + out * lift
        };
        relief(b, (p - side * w - Y * h, side * (2. * w), Y * (2. * h)), out, paint.0, |batch| {
            batch.color(paint.1, paint.2);
            for i in (0..N).step_by(2) {
                [p + out * lift, at(i), at(i + 1), at(i + 2)].into_iter().for_each(|q| emit(batch, q, out));
            }
        });
    }
}
fn skin_of(wall: f32) -> f32 {
    if wall == BRICK {
        PLASTER
    } else {
        wall
    }
}

fn walls(b: &mut Builder) {
    let green = 0x2f3a33;
    for (a, z, out, skin) in [
        (V(WEST, 0., NORTH), V(WEST, 0., SOUTH), X, BRICK),
        (V(EAST, 0., BEND), V(EAST, 0., SOUTH), X * -1., BRICK),
        (V(WEST, 0., NORTH), V(HALL, 0., NORTH), Z, BRICK),
        (V(EAST, 0., BEND), V(HALL, 0., BEND), Z * -1., BRICK),
        (V(WEST, 0., SOUTH), V(-27., 0., SOUTH), Z * -1., BRICK),
        (V(-25., 0., SOUTH), V(EAST, 0., SOUTH), Z * -1., BRICK),
        (V(HALL, 0., NORTH), V(HALL, 0., -42.95), X * -1., CONCRETE),
        (V(HALL, 0., -41.05), V(HALL, 0., BEND), X * -1., CONCRETE),
    ] {
        coat(b, (a, z), out, skin, green, 1.34);
    }
    let brick = Paint(BRICK, 0x55443a, 1.);
    for (i, (p, out, w, h)) in [
        (V(WEST, FLOOR + 0.62, -31.35), X, 0.34, 0.5), (V(WEST, FLOOR + 1.02, -40.95), X, 0.3, 0.22), (V(WEST, FLOOR + 0.4, -43.3), X, 0.42, 0.34),
        (V(EAST, FLOOR + 0.95, -32.1), X * -1., 0.5, 0.3), (V(EAST, FLOOR + 0.5, -36.4), X * -1., 0.4, 0.42), (V(EAST, FLOOR + 1.1, -34.3), X * -1., 0.24, 0.18),
        (V(-23.4, FLOOR + 0.86, NORTH), Z, 0.46, 0.3), (V(-18.5, FLOOR + 0.5, NORTH), Z, 0.2, 0.4), (V(-20.0, FLOOR + 0.92, BEND), Z * -1., 0.5, 0.26), (V(-18.7, FLOOR + 0.42, BEND), Z * -1., 0.32, 0.3),
        (V(-23.75, FLOOR + 0.7, BEND), Z * -1., 0.26, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        flaked(b, p, out, (w, h), 7 + i as i32, brick);
    }
}

fn floor(b: &mut Builder) {
    let y = FLOOR;
    let [north, east] = CHANNEL;
    grating(b, north, y, true, 0x4a4236);
    grating(b, east, y, false, 0x4a4236);
    // What runs in the channel. Where it is blocked the water stands right below the bars.
    let black = Paint(CONCRETE, 0x0b0b09, 0.06);
    b.slab(V(north[0], y - 0.262, north[2]), V(north[1], y - 0.2, north[3]), black);
    b.slab(V(east[0], y - 0.262, east[2]), V(east[1], y - 0.2, east[3]), black);
    b.slab(V(north[0] + 0.01, y - 0.2, -37.4), V(north[1] - 0.01, y - 0.05, -33.6), black);
    let joint = 0x14120f;
    for z in [-33.0, -36.6, -40.2] {
        floor_line(b, V(WEST + 0.05, y, z), V(north[0] - 0.01, y, z), 0.02, 0.03, joint);
        floor_line(b, V(north[1] + 0.01, y, z), V(EAST - 0.05, y, z), 0.02, 0.03, joint);
    }
    for x in [-24.15, -21.1] {
        floor_line(b, V(x, y, NORTH + 0.05), V(x, y, east[2] - 0.01), 0.02, 0.03, joint);
    }
    // Water, and the oil of whatever was pushed through here.
    for (i, (x, z, rx, rz)) in [(-24.98, -35.75, 0.42, 1.7), (-26.98, -34.9, 0.4, 1.1), (-26.98, -31.5, 0.38, 0.7), (-20.4, -43.0, 0.9, 0.3), (-25.0, -31.6, 0.34, 0.5)].into_iter().enumerate() {
        spill(b, Kind::Concrete, V(x, y, z), (rx, rz), 231 + i as i32, 0x4b4840, 1.);
    }
    for (i, (x, z, rx, rz)) in [(-24.95, -32.0, 0.3, 0.22), (-27.0, -40.9, 0.28, 0.24), (-22.6, -42.75, 0.6, 0.2), (-21.5, -42.3, 0.4, 0.3)].into_iter().enumerate() {
        oil(b, V(x, y, z), (rx, rz), 251 + i as i32, i < 2);
    }
}

/// Three pipes, one below the other: steam in a coat of tin, sea water in rust, and a thin one.
fn pipes(b: &mut Builder) {
    let coat = Paint(PLATE, 0x5d584d, 0.8);
    let z1 = NORTH + 0.42;
    lagged(b, &[V(WEST + 0.39, -2.75, SOUTH), V(WEST + 0.39, -2.75, z1), V(-19.5, -2.75, z1), V(-19.5, -1., z1)], 0.2, 0.42, coat);
    // They throw their shadow on the wall, that is half of what one sees of them.
    b.solids_for_light.push(bake::Solid::new(V(WEST + 0.24, -2.9, z1), V(WEST + 0.54, -2.6, SOUTH), coat));
    b.solids_for_light.push(bake::Solid::new(V(WEST + 0.4, -2.9, z1 - 0.15), V(-19.4, -2.6, z1 + 0.15), coat));
    let rust = Paint(PLATE, 0x57382a, 0.95);
    let (x2, z2, down) = (WEST + 0.23, NORTH + 0.23, -22.73);
    pipe(b, &[V(x2, -3.2, SOUTH), V(x2, -3.2, z2), V(down, -3.2, z2), V(down, FLOOR, z2)], 0.09, 0.26, rust);
    b.solids_for_light.push(bake::Solid::new(V(x2 - 0.06, -3.26, z2), V(x2 + 0.06, -3.14, SOUTH), rust));
    let (x3, z3) = (WEST + 0.17, NORTH + 0.15);
    pipe(b, &[V(x3, -3.44, SOUTH), V(x3, -3.44, z3), V(-26.98, -3.44, z3), V(-26.98, FLOOR, z3)], 0.05, 0.16, Paint(PLATE, 0x35463b, 0.8));
    for z in [-32.45, -35.9, -39.6] {
        cluster(b, V(x2 - 0.2, -3.4, z - 0.08), V(x2 + 0.2, -3., z + 0.08), PLATE, |batch| flange(batch, V(x2, -3.2, z), Z, 0.09, (0x4e3527, 1.)));
    }
    for x in [-25.2, -23.9] {
        cluster(b, V(x - 0.08, -3.4, z2 - 0.2), V(x + 0.08, -3., z2 + 0.2), PLATE, |batch| flange(batch, V(x, -3.2, z2), X, 0.09, (0x4e3527, 1.)));
    }
    // The valve that everybody knows, because it is the only one that can be reached.
    let p = V(down, FLOOR + 1.12, z2);
    cluster(b, p - V(0.2, 0.25, 0.2), p + V(0.2, 0.25, 0.42), PLATE, |batch| {
        valve(batch, p, Y, Z, 0.09, (0x4c4236, 0.95), OXIDE);
        flange(batch, p + Y * 0.62, Y, 0.09, (0x4e3527, 1.));
    });
    gauge(b, V(down + 0.02, FLOOR + 1.98, z2 + 0.13), Z, 0.06, 0.38);
    // Brackets of angle iron. The strap over the thick one was once a barrel hoop.
    let iron: Tone = (0x443a2e, 1.);
    let mut bracket = |at: V, out: V| {
        let along = cross(Y, out).abs();
        let fat = along * 0.06;
        cluster(b, V(at.0, -3.62, at.2) - fat, V(at.0, -2.4, at.2) + fat + out * 0.62, PLATE, |batch| {
            let on = |d: f32, y: f32| V(at.0, y, at.2) + out * d;
            bar(batch, on(0.014, -3.62), on(0.014, -2.42), along, (0.06, 0.012), iron);
            for (d, y) in [(0.6, -2.972), (0.34, -3.306), (0.24, -3.505)] {
                bar(batch, on(0., y), on(d, y), along, (0.045, 0.008), iron);
                bar(batch, on(0., y - 0.022), on(d, y - 0.022), along, (0.006, 0.044), iron);
            }
            bar(batch, on(0.02, -3.28), on(0.5, -2.98), along, (0.03, 0.008), iron);
            for (d, r, y) in [(0.39, 0.212, -2.75), (0.23, 0.096, -3.2)] {
                let hoop: Vec<V> = (0..=8).map(|i| {
                    let a = PI * i as f32 / 8.;
                    on(d, y) + out * (a.cos() * r) + Y * (a.sin() * r)
                }).collect();
                let hoop: Vec<V> = std::iter::once(on(d + r, y - r)).chain(hoop).chain([on(d - r, y - r)]).collect();
                tube_along(batch, &hoop, 0.006, iron, 5, false);
            }
            for y in [-2.5, -3.1, -3.56] {
                bolt(batch, on(0.02, y), out, 0.014, NUT);
            }
        });
    };
    for z in [-30.9, -33.6, -36.2, -38.3, -40.6, -42.7] {
        bracket(V(WEST, 0., z), X);
    }
    for x in [-26.1, -24.3, -21.9, -20.4] {
        bracket(V(x, 0., NORTH), Z);
    }
}

/// The cables run on the other side, on a ladder of steel. Some have been added without a clip.
fn cable_ladder(b: &mut Builder) {
    let y = -2.74;
    let (x0, x1) = (EAST - 0.4, EAST - 0.05);
    let (z0, z1) = (BEND - 0.4, BEND - 0.05);
    let iron: Tone = (0x514c42, 0.9);
    let mut run = |a: V, z: V, wide: V, seed: i32| {
        let (long, way) = ((z - a).len(), (z - a).unit());
        let parts = (long / 3.4).ceil() as i32;
        for part in 0..parts {
            let (p, q) = (a.mix(z, part as f32 / parts as f32), a.mix(z, (part + 1) as f32 / parts as f32));
            let (low, high) = (V(p.0.min(q.0), y - 0.05, p.2.min(q.2)), V((p + wide).0.max(q.0), y + 0.06, (p + wide).2.max(q.2)));
            cluster(b, low, high, PLATE, |batch| {
                for d in [0., 1.] {
                    bar(batch, p + wide * d, q + wide * d, Y, (0.09, 0.014), iron);
                }
                let n = (long / parts as f32 / 0.3) as i32;
                for i in 0..n {
                    let m = p.mix(q, (i as f32 + 0.5) / n as f32) - Y * 0.034;
                    bar(batch, m, m + wide, way, (0.035, 0.012), iron);
                }
            });
            cluster(b, low, high, PLASTER, |batch| {
                for (k, (r, tint)) in [(0.025, 0x171615), (0.03, 0x1b1a19), (0.021, 0x35201a), (0.028, 0x141414), (0.019, 0x2b3230)].into_iter().enumerate() {
                    let line: Vec<V> = (0..=8)
                        .map(|i| {
                            let t = (part as f32 + i as f32 / 8.) / parts as f32;
                            a.mix(z, t) + wide * (0.14 + 0.18 * k as f32 + 0.045 * folds(t * long * 1.1, k as f32 * 2., seed as f32)) + Y * (r - 0.028)
                        })
                        .collect();
                    tube_along(batch, &line, r, (tint, 3.7), 7, false);
                }
            });
        }
    };
    run(V(x0, y, SOUTH), V(x0, y, z0), X * (x1 - x0), 3);
    run(V(x0, y, z0), V(HALL, y, z0), Z * (z1 - z0), 5);
    // Hangers below it.
    let hang = |b: &mut Builder, at: V, out: V| {
        let along = cross(Y, out).abs();
        cluster(b, at - along * 0.04 - Y * 0.34, at + along * 0.04 + out * 0.46, PLATE, |batch| {
            bar(batch, at - Y * 0.34 + out * 0.01, at + out * 0.01, along, (0.05, 0.012), iron);
            bar(batch, at - Y * 0.06, at - Y * 0.06 + out * 0.45, along, (0.045, 0.01), iron);
            bar(batch, at - Y * 0.32 + out * 0.01, at - Y * 0.065 + out * 0.4, along, (0.03, 0.01), iron);
            bolt(batch, at - Y * 0.26 + out * 0.016, out, 0.013, NUT);
        });
    };
    for z in [-31.1, -33.3, -35.6, -37.8, -39.7] {
        hang(b, V(EAST, y, z), X * -1.);
    }
    for x in [-23.3, -21.2, -19.1] {
        hang(b, V(x, y, BEND), Z * -1.);
    }
    // Loops that were left for later, and a bundle that goes down to the box beside the trolley.
    cables(b, V(x0 + 0.03, y - 0.03, -36.9), V(x0 + 0.05, y - 0.03, -38.7), 0.34, 2, 0.012, 0x171615);
    cables(b, V(x0 + 0.02, y - 0.03, -33.0), V(x0 + 0.03, y - 0.03, -34.6), 0.2, 1, 0.016, 0x1c1a18);
    cables(b, V(-22.6, y - 0.03, z0 + 0.03), V(-20.4, y - 0.03, z0 + 0.03), 0.28, 2, 0.011, 0x2a1c17);
}

/// Numbers punched into tin, `h` high. `p` is their middle.
pub fn digits(batch: &mut Batch, p: V, right: V, n: i32, h: f32, c: Tone) {
    const SHAPES: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
    let (w, t) = (h * 0.5, h * 0.15);
    let list = n.to_string();
    let out = cross(right, Y);
    for (k, d) in list.bytes().enumerate() {
        let q = p + right * ((k as f32 - (list.len() - 1) as f32 * 0.5) * h * 0.78);
        // The seven strokes, in the usual order: top, two on the right, bottom, two on the left, middle.
        let (l, r, top, mid, low) = (-w * 0.5, w * 0.5, h * 0.5, 0., -h * 0.5);
        let strokes = [((l, top), (r, top)), ((r, top), (r, mid)), ((r, mid), (r, low)), ((l, low), (r, low)), ((l, low), (l, mid)), ((l, mid), (l, top)), ((l, mid), (r, mid))];
        for (i, ((u0, h0), (u1, h1))) in strokes.into_iter().enumerate() {
            if SHAPES[(d - b'0') as usize] >> i & 1 == 1 {
                let (a, z) = (q + right * u0 + Y * h0, q + right * u1 + Y * h1);
                let way = (z - a).unit();
                bar(batch, a - way * (t * 0.5), z + way * (t * 0.5), cross(out, way), (t, 0.0006), c);
            }
        }
    }
}

/// `n` lockers side by side, each 40 cm wide. `foot` is the middle of them all and `open` the one
/// that does not shut any more. `first` is the number on the first door.
pub fn lockers(b: &mut Builder, foot: V, turn: f32, n: i32, first: i32, open: i32) {
    let mut k = Bench::new(b, foot, turn);
    let long = n as f32 * 0.4;
    let (right, out) = (k.way(1., 0., 0.), k.way(0., 0., 1.));
    k.board(V(0., 0.045, -0.012), V(long - 0.02, 0.09, 0.42), 0.003, Paint(PLATE, 0x171613, 1.));
    for i in 0..n {
        let luck = |k: &Bench, j: i32| k.dice(i * 23 + j);
        let u = -long * 0.5 + 0.4 * (i as f32 + 0.5);
        let tint = [0x414b46, 0x3d4746, 0x464a40, 0x37454b][(luck(&k, 0) * 3.99) as usize];
        let shell = plain(tint, 0.62);
        if i == open {
            for s in [-1., 1.] {
                k.board(V(u + s * 0.192, 1.02, -0.012), V(0.012, 1.86, 0.46), 0.002, shell);
            }
            k.board(V(u, 1.02, -0.236), V(0.39, 1.86, 0.01), 0.002, plain(tint, 0.8));
            for (h, d) in [(0.1, 0.46), (1.945, 0.46), (1.6, 0.42)] {
                k.board(V(u, h, -0.012), V(0.39, 0.014, d), 0.002, shell);
            }
            k.b.fine = true;
            // What somebody who is not coming back has left: a jacket, a tin, a picture on the door.
            k.board(V(u - 0.09, 1.66, -0.06), V(0.12, 0.1, 0.12), 0.006, plain(0x5a2a1c, 0.6));
            k.board(V(u + 0.08, 1.63, -0.08), V(0.15, 0.045, 0.22), 0.004, dull(0x6b6552));
            k.rod(V(u - 0.18, 1.52, -0.05), V(u + 0.18, 1.52, -0.05), 0.007, metal(BARE, 0.5));
            let hook = k.at(u, 1.5, -0.05);
            k.b.fine = false;
            coat_on_hook(k.b, hook, right, out, 0.94, 0x3b3226, i as f32 + 3.);
        } else {
            k.board(V(u, 1.02, -0.012), V(0.396, 1.86, 0.46), 0.006, shell);
        }
        let yaw = if i == open { -108. } else { (luck(&k, 3) - 0.4).max(0.) * -4. };
        let coat = plain(tint, 0.52 + 0.25 * luck(&k, 1));
        let mut door = k.part(V(u - 0.186, 0., 0.222), yaw, 0.);
        door.board(V(0.186, 1.02, 0.008), V(0.37, 1.8, 0.016), 0.004, coat);
        door.b.fine = true;
        let (p, dr, dout) = (door.at(0., 0.12, 0.0165), door.way(1., 0., 0.), door.way(0., 0., 1.));
        relief(door.b, (p, dr * 0.372, Y * 1.8), dout, PLATE, |batch| {
            // Slots above and below, a sunken handle.
            for (h, count) in [(1.5, 6), (0.14, 5)] {
                for j in 0..count {
                    let q = p + dr * 0.186 + Y * (h + 0.034 * j as f32);
                    block(batch, q, [dr * 0.095, Y * 0.0045, dout * 0.0008], (0x090908, 1.3));
                    block(batch, q + Y * 0.0085 + dout * 0.003, [dr * 0.1, Y * 0.0035 + dout * 0.0035, dout * 0.0012 - Y * 0.0008], (tint, 0.7));
                }
            }
            block(batch, p + dr * 0.318 + Y * 0.93, [dr * 0.024, Y * 0.075, dout * 0.0008], (0x0c0c0b, 1.2));
            block(batch, p + dr * 0.318 + Y * 0.93 + dout * 0.005, [dr * 0.008, Y * 0.055, dout * 0.005], (0x7d7a70, 0.5));
        });
        // The number, and under most of them a strip of tape with a name.
        let plate = p + dr * 0.186 + Y * 1.375 + dout * 0.002;
        relief(door.b, (plate - dr * 0.05 - Y * 0.03, dr * 0.1, Y * 0.06), dout, PLASTER, |batch| {
            block(batch, plate, [dr * 0.042, Y * 0.021, dout * 0.0015], (0x8d8a7e, 3.5));
            digits(batch, plate + dout * 0.0022, dr, first + i, 0.024, (0x14130f, 3.8));
        });
        if luck(&door, 5) < 0.75 {
            let q = p + dr * (0.186 + 0.02 * (luck(&door, 6) - 0.5)) + Y * 1.3 + dout * 0.0015;
            relief(door.b, (q - dr * 0.07 - Y * 0.02, dr * 0.14, Y * 0.04), dout, PLASTER, |batch| {
                let lean = dr + Y * (0.08 * (chance(first as u32 * 7 + i as u32) - 0.5));
                block(batch, q, [lean * 0.062, Y * 0.0105, dout * 0.0006], (0x9a9379, 3.9));
                for j in 0..7 {
                    let r = chance(first as u32 * 31 + (i * 9 + j) as u32);
                    let w = q + lean * (-0.045 + 0.0135 * j as f32) + dout * 0.0009;
                    bar(batch, w - Y * (0.005 * r), w + Y * 0.005 + lean * (0.006 * (r - 0.5)), dr, (0.0022, 0.0004), (0x1a2030, 3.9));
                }
            });
        }
        // Not everybody trusts everybody.
        if i != open && luck(&door, 7) < 0.7 {
            let q = p + dr * 0.318 + Y * 0.83 + dout * 0.016;
            cluster(door.b, q - V(0.04, 0.05, 0.04), q + V(0.04, 0.06, 0.04), PLATE, |batch| {
                block(batch, q, [dr * 0.021, Y * 0.018, dout * 0.009], if i % 3 == 0 { (0x6f5a2e, 0.5) } else { (0x4b4a46, 0.6) });
                let bow: Vec<V> = (0..=6).map(|j| {
                    let a = PI * j as f32 / 6.;
                    q + dr * (0.013 * a.cos()) + Y * (0.018 + 0.026 * a.sin())
                }).collect();
                tube_along(batch, &bow, 0.0034, (0x8a877c, 0.35), 5, false);
            });
        }
        // Stickers and a photograph.
        if luck(&door, 9) < 0.4 {
            let r = |j: i32| chance((first * 5 + i * 13 + j) as u32);
            let q = p + dr * (0.1 + 0.16 * r(1)) + Y * (0.62 + 0.3 * r(2)) + dout * 0.0012;
            let lean = (dr + Y * (0.4 * (r(3) - 0.5))).unit();
            relief(door.b, (q - dr * 0.05 - Y * 0.05, dr * 0.1, Y * 0.1), dout, PLASTER, |batch| {
                let c = [0x6b2a20, 0x7a6a34, 0x2c4a52, 0x8b8674][(r(4) * 3.99) as usize];
                block(batch, q, [lean * 0.036, cross(dout, lean) * (0.024 + 0.02 * r(5)), dout * 0.0005], (c, 3.7));
                block(batch, q + dout * 0.0006, [lean * 0.022, cross(dout, lean) * 0.008, dout * 0.0004], (0x15140f, 3.8));
            });
        }
        door.b.fine = false;
        for h in [0.4, 1.66] {
            let (a, z) = (door.at(0., h - 0.045, 0.012), door.at(0., h + 0.045, 0.012));
            trifles(door.b, a - V(0.012, 0., 0.012), z + V(0.012, 0., 0.012), PLATE, |batch| rod(batch, a, z, 0.0065, (0x55524a, 0.6), 7));
        }
    }
    // Rust climbs up from the floor, where it was mopped every night for thirty years.
    let (a, z) = (k.at(-long * 0.5, 0., 0.242), k.at(long * 0.5, 0., 0.242));
    band(k.b, (a, z), out, (FLOOR + 0.1, FLOOR + 0.15), 0.06, 0.0005, Paint(PLATE, 0x3c2416, 1.));
}

/// A jacket on a hook, seen from the front: a body and two sleeves, flat as cloth hangs. `tall`
/// is its length.
pub fn coat_on_hook(b: &mut Builder, hook: V, right: V, out: V, tall: f32, tint: u32, seed: f32) {
    let paint = plain(tint, 1.05);
    let top = hook - Y * 0.05;
    hose(b, paint, right, out, seed, |w| (top - Y * (tall * w), 0.055 + 0.13 * (w * 9.).min(1.).sqrt() + 0.02 * w, 0.045 + 0.035 * (w * 3.).min(1.)));
    for s in [-1., 1.] {
        hose(b, paint, right, out, seed + 5. + s, |w| (top + right * (s * (0.155 + 0.06 * w)) - Y * (0.06 + tall * 0.72 * w) + out * 0.012, 0.055 - 0.012 * w, 0.05 - 0.01 * w));
    }
}
/// Cloth that hangs like a flattened hose: a sleeve, the leg of a trouser, a back. `line` gives
/// for 0 (its top) to 1 (its end) the middle, half its width and half its thickness. Only the
/// side towards `out` is drawn.
pub fn hose(b: &mut Builder, paint: Paint, right: V, out: V, seed: f32, line: impl Fn(f32) -> (V, f32, f32)) {
    cloth(b, (10, 12), paint, false, |t, w| {
        let a = (0.5 - t) * PI;
        let (p, wide, thick) = line(w);
        // Folds run down, and get deeper towards the hem.
        let fold = 0.011 * (0.5 + w) * (a * 5. + seed * 2.1 + 1.3 * folds(w * 2.5, 0., seed)).sin() + 0.012 * folds(t * 4., w * 6., seed + 9.);
        p + right * (a.sin() * wide) + out * (a.cos() * (thick + fold) + 0.002)
    });
}

/// The drum with the cable that is still needed. It stands on its edge, with a wedge against it.
fn reel(b: &mut Builder) {
    let (low, high) = DRUM;
    let (mid, half, r) = ((low + high) * 0.5, (high.0 - low.0) * 0.5, 0.645);
    wheel_of_boards(b, mid, X, half, (r, 0.34), 0);
    b.solids_for_light.push(bake::Solid::new(V(low.0, low.1, mid.2 - r * 0.62), V(high.0, low.1 + r * 1.62, mid.2 + r * 0.62), Paint(WOOD, 0x3a2d20, 1.)));
    b.solids_for_light.push(bake::Solid::new(V(low.0, low.1 + r * 0.35, mid.2 - r * 0.95), V(high.0, low.1 + r * 1.35, mid.2 + r * 0.95), Paint(WOOD, 0x3a2d20, 1.)));
    // The end of the cable: over the edge, onto the floor, and in two loops in front of it.
    let from = V(mid.0 - 0.1, low.1 + r + 0.44, mid.2 + 0.05);
    let mut line = vec![from, V(mid.0 - 0.14, low.1 + r + 0.12, mid.2 + 0.52), V(mid.0 - 0.2, low.1 + 0.16, mid.2 + 0.74)];
    for i in 0..=26 {
        let a = 0.6 + i as f32 * 0.5;
        let r = 0.23 + 0.03 * folds(a, 0., 2.);
        line.push(V(mid.0 - 0.62 + r * a.cos() * 1.1, low.1 + 0.022 + 0.0016 * i as f32, mid.2 + 0.52 + r * a.sin()));
    }
    let was = std::mem::replace(&mut b.fine, true);
    cluster(b, V(low.0 - 0.7, low.1, mid.2 - 0.1), V(high.0, low.1 + 1.2, mid.2 + 0.9), PLASTER, |batch| tube_along(batch, &curve(&line, 0.07), 0.0165, RUBBER, 8, false));
    b.fine = was;
    for s in [-1., 1.] {
        let mut k = Bench::new(b, V(low.0 + 0.1, low.1, mid.2 + s * 0.3), if s > 0. { 90. } else { -90. });
        let mut wedge = k.part(V(0., 0.03, 0.), 0., -24.);
        wedge.board(O, V(0.2, 0.05, 0.1), 0.004, Paint(WOOD, 0x4a3a29, 1.));
    }
}
/// The one that has become a table. The rings on it are from cups.
fn table(b: &mut Builder) {
    let (low, high) = TABLE;
    let mid = (low + high) * 0.5;
    wheel_of_boards(b, mid, Y, (high.1 - low.1) * 0.5, (0.45, 0.2), 1);
    b.solids_for_light.push(bake::Solid::new(V(mid.0 - 0.4, high.1 - 0.05, mid.2 - 0.36), V(mid.0 + 0.4, high.1 - 0.01, mid.2 + 0.36), Paint(WOOD, 0x3a2d20, 1.)));
    let top = high.1 + 0.0016;
    trifles(b, V(low.0, top - 0.01, low.2), V(high.0, top + 0.01, high.2), PLASTER, |batch| {
        for (x, z, r) in [(0.24, 0.12, 0.04), (0.2, 0.19, 0.041), (0.3, -0.02, 0.038), (-0.12, 0.3, 0.04)] {
            ring(batch, V(mid.0 + x, top - 0.0012, mid.2 + z), (X, Z), r, 0.0022, (0x17110b, 3.5), (22, 4));
        }
    });
}
/// Two round shields of boards and a core between them. `mid` is its middle, `half` half its
/// width along the axle `dir`, `r` the radius of the shields and of what is wound around the core.
/// `kind` 0 still has its cable.
fn wheel_of_boards(b: &mut Builder, mid: V, dir: V, half: f32, (r, core): (f32, f32), kind: i32) {
    let ax = Axle::new(mid - dir * half, dir);
    let (a, z) = (mid - dir * half, mid + dir * half);
    let across = V(1. - dir.0.abs(), 1. - dir.1.abs(), 1. - dir.2.abs());
    let t = 0.045;
    let grain = if dir.1 > 0.9 { Z } else { Y };
    let side = cross(dir, grain);
    for (s0, face, out) in [(0., a, dir * -1.), (half * 2. - t, z, dir)] {
        ax.shell(b, &[(s0, 0.), (s0, r), (s0 + t, r), (s0 + t, 0.)], (0., 360.), 40, Paint(WOOD, 0x43352a, 1.));
        relief(b, (face - side * r - grain * r, side * (2. * r), grain * (2. * r)), out, PLASTER, |batch| {
            // The joints between the boards.
            for i in -4..=4 {
                let d = 0.137 * i as f32 * r / 0.64 + 0.01;
                let l = (r * r - d * d).max(0.).sqrt() - 0.004;
                block(batch, face + side * d + out * 0.0006, [side * 0.0022, grain * l, out * 0.0006], (0x0d0a07, 3.9));
            }
            // Nails in two circles, and what was once stencilled on it.
            for i in 0..18 {
                let deg = i as f32 * 20. + 4.;
                bolt(batch, face + ax.out(deg) * (r * 0.9), out, 0.007, (0x2c2118, 3.7));
                if i % 2 == 0 {
                    bolt(batch, face + ax.out(deg) * (core * 0.9), out, 0.009, (0x2c2118, 3.7));
                }
            }
        });
        relief(b, (face - side * 0.12 - grain * 0.12, side * 0.24, grain * 0.24), out, PLATE, |batch| {
            disc(batch, face + out * 0.004, out, 0.105, (0x4a4036, 0.9), 20);
            disc(batch, face + out * 0.0056, out, 0.042, (0x070605, 1.3), 14);
            for i in 0..4 {
                bolt(batch, face + ax.out(45. + 90. * i as f32) * 0.078 + out * 0.004, out, 0.014, NUT);
            }
        });
    }
    let (low, high) = (a - across * (core * 1.05), z + across * (core * 1.05));
    if kind == 0 {
        // One turn beside the other.
        let (from, to) = (t + 0.012, half * 2. - t - 0.012);
        let turns = ((to - from) / 0.036) as i32;
        let mut line = Vec::new();
        for i in 0..turns {
            let s = from + (to - from) * i as f32 / turns as f32;
            let w = (to - from) / turns as f32;
            line.extend([(s, core - 0.012), (s + w * 0.25, core + 0.004), (s + w * 0.75, core + 0.004)]);
        }
        line.push((to, core - 0.012));
        cluster(b, low, high, PLASTER, |batch| ax.lathe(batch, &line, (0., 360.), 30, RUBBER));
    } else {
        cluster(b, low, high, WOOD, |batch| ax.lathe(batch, &[(t, core), (half * 2. - t, core)], (0., 360.), 18, (0x3a2d22, 4.)));
        cluster(b, low, high, PLATE, |batch| {
            for i in 0..4 {
                let d = ax.out(45. + 90. * i as f32) * (core + 0.02);
                rod(batch, a + d, z + d, 0.009, (0x4a3626, 1.), 6);
            }
        });
    }
}

/// Where the rails end: two posts, a beam with what is left of its stripes, and an old tyre.
fn stop(b: &mut Builder) {
    let (low, high) = STOP;
    let mid = (low + high) * 0.5;
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 90.);
    let long = high.2 - low.2;
    let wood = |t: u32| Paint(WOOD, t, 1.);
    for u in [-0.31, 0.31] {
        k.board(V(u, 0.24, -0.08), V(0.14, 0.48, 0.14), 0.008, wood(0x3a2d22));
        let mut brace = k.part(V(u, 0.06, -0.12), 0., 0.);
        brace.board(V(0., 0.02, 0.), V(0.12, 0.1, 0.22), 0.006, wood(0x33281e));
    }
    k.board(V(0., 0.5, 0.08), V(long, 0.2, 0.18), 0.014, wood(0x46362a));
    let (p, right, out) = (k.at(-long * 0.5, 0.4, 0.1705), k.way(1., 0., 0.), k.way(0., 0., 1.));
    relief(k.b, (p, right * long, Y * 0.2), out, PLASTER, |batch| {
        for i in 0..6 {
            let u = 0.02 + 0.165 * i as f32;
            batch.color(if i % 2 == 0 { 0x6e1f16 } else { 0x8d897a }, 3.8);
            let top = 0.186 - 0.03 * chance(90 + i as u32);
            for (u, h) in [(u, 0.016), (u + 0.12, 0.016), (u + 0.165, top), (u + 0.045, top)] {
                emit(batch, p + right * u.min(long - 0.01) + Y * h + out * 0.0015, out);
            }
        }
    });
    k.b.fine = true;
    for u in [-0.31, 0.31] {
        let (a, z) = (k.at(u, 0.5, 0.168), k.at(u, 0.5, 0.186));
        cluster(k.b, a - V(0.04, 0.04, 0.04), z + V(0.04, 0.04, 0.04), PLATE, |batch| bolt(batch, a, out, 0.03, NUT));
    }
    k.b.fine = false;
}

/// A motor that waits on its pallet for a bearing. The bearing was ordered in spring.
fn spare_motor(b: &mut Builder) {
    let (low, high) = MOTOR;
    let foot = V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5);
    pallet(b, foot, 2., (1.32, 0.82), 77, 3);
    let s = Stand::new(foot + Y * 0.145, 184.);
    let up = 0.4;
    motor(b, s, (-0.5, 0.42), up, 0.33, 0x3f4a41);
    // The bare end of the shaft, wrapped in greasy cloth.
    let (a, z) = (s.at(-0.72, up, 0.), s.at(-0.5, up, 0.));
    cluster(b, a - V(0.08, 0.08, 0.08), z + V(0.08, 0.08, 0.08), PLATE, |batch| rod(batch, a, z, 0.045, (0x6d6a60, 0.35), 14));
    cluster(b, a - V(0.08, 0.08, 0.08), z + V(0.08, 0.08, 0.08), CARPET, |batch| {
        for i in 0..3 {
            let p = a.mix(z, 0.14 + 0.2 * i as f32);
            rod(batch, p, p + (z - a).unit() * 0.05, 0.056 + 0.004 * (i % 2) as f32, (0x4a4030, 4.), 9);
        }
    });
    // Two straps hold it.
    let was = std::mem::replace(&mut b.fine, true);
    for u in [-0.26, 0.2] {
        let line: Vec<V> = (0..=12).map(|i| {
            let a = PI * i as f32 / 12.;
            s.at(u, up + 0.36 * a.sin(), 0.36 * a.cos())
        }).collect();
        let line: Vec<V> = std::iter::once(s.at(u, 0.0, 0.4)).chain(line).chain([s.at(u, 0.0, -0.4)]).collect();
        cluster(b, foot - V(0.6, 0., 0.42), foot + V(0.6, 0.95, 0.42), PLASTER, |batch| {
            for w in line.windows(2) {
                bar(batch, w[0], w[1], s.way(1., 0., 0.), (0.035, 0.003), (0x4a3c1c, 3.9));
            }
        });
    }
    b.fine = was;
}

/// The wheel that belongs on it. Two people carried it this far.
fn flywheel(b: &mut Builder) {
    let (low, high) = WHEEL;
    let r = 0.485;
    let dir = V(0., 0.22, -1.).unit();
    let p = V((low.0 + high.0) * 0.5, low.1 + r * 0.985, high.2 - 0.2);
    let ax = Axle::new(p, dir);
    let c: Tone = (0x4b3a2d, 0.95);
    let fat = V(r, r, 0.2);
    cluster(b, p - fat, p + fat, PLATE, |batch| {
        ax.lathe(batch, &[(-0.045, r - 0.075), (-0.045, r), (0.045, r), (0.045, r - 0.075), (-0.045, r - 0.075)], (0., 360.), 44, c);
        ax.lathe(batch, &[(-0.07, 0.035), (-0.07, 0.085), (0.07, 0.085), (0.07, 0.035), (-0.07, 0.035)], (0., 360.), 22, c);
        for i in 0..6 {
            let deg = 20. + 60. * i as f32;
            let (a, z) = (ax.at(0., 0.08, deg), ax.at(0., r - 0.07, deg));
            bar(batch, a, z, dir, (0.04, 0.05), c);
        }
        for i in 0..6 {
            bolt(batch, ax.at(0.07, 0.062, 60. * i as f32), dir, 0.01, (BARE, 0.6));
        }
    });
    b.solids_for_light.push(bake::Solid::new(p - V(r * 0.9, r * 0.7, 0.05), p + V(r * 0.9, r * 0.7, 0.04), Paint(PLATE, c.0, 1.)));
}

/// Pipes and rods on arms at the wall, sorted by somebody who has retired.
fn pipe_store(b: &mut Builder) {
    let (low, high) = PIPES;
    let iron: Tone = (0x4a4236, 0.95);
    let posts = [low.0 + 0.2, (low.0 + high.0) * 0.5, high.0 - 0.2];
    for x in posts {
        cluster(b, V(x - 0.04, FLOOR + 0.02, NORTH), V(x + 0.04, FLOOR + 1.8, NORTH + 0.44), PLATE, |batch| {
            crate_of(batch, V(x - 0.03, FLOOR + 0.01, NORTH + 0.002), V(x + 0.03, FLOOR + 1.8, NORTH + 0.05), iron);
            for h in [0.42, 0.88, 1.32, 1.7] {
                let (a, z) = (V(x, FLOOR + h, NORTH + 0.04), V(x, FLOOR + h + 0.025, NORTH + 0.4));
                bar(batch, a, z, X, (0.035, 0.04), iron);
                bar(batch, z, z + Y * 0.06, X, (0.035, 0.02), iron);
            }
        });
    }
    let mut n = 0;
    for (h, count) in [(0.42, 3), (0.88, 6), (1.32, 5), (1.7, 7)] {
        let mut d = 0.075;
        for i in 0..count {
            n += 1;
            let luck = |j: i32| chance((n * 17 + j * 5 + 300) as u32);
            let r = if h < 0.5 { 0.05 + 0.012 * luck(0) } else { 0.014 + 0.02 * luck(0) };
            if d + r > 0.375 {
                break;
            }
            let z = NORTH + d + r;
            let y = FLOOR + h + 0.022 + 0.07 * (d + r) + r;
            let (x0, x1) = (low.0 + 0.02 + 0.16 * luck(1), high.0 - 0.02 - 0.75 * luck(2) * luck(3));
            let tint = [0x57382a, 0x4a4236, 0x6a6458, 0x3f4a41, 0x5a3b28][(luck(4) * 4.99) as usize];
            cluster(b, V(x0, y - r, z - r), V(x1, y + r, z + r), PLATE, |batch| {
                rod(batch, V(x0, y, z), V(x1, y, z), r, (tint, 0.8 + 0.2 * luck(5)), 12);
                // They are hollow.
                disc(batch, V(x1 + 0.0015, y, z), X, r * 0.76, (0x060505, 1.4), 12);
                disc(batch, V(x0 - 0.0015, y, z), X * -1., r * 0.76, (0x060505, 1.4), 12);
            });
            d += r * 2.06 + 0.012 * luck(6) * (i % 2) as f32;
        }
    }
}

/// Boards to keep one's feet dry. They have been wet for so long that they are black below.
fn boards(b: &mut Builder) {
    let (low, high) = BOARDS;
    let (wide, long) = (high.0 - low.0, (high.2 - low.2) / 3.);
    for n in 0..3 {
        let luck = |j: i32| chance((n * 41 + j * 3 + 500) as u32);
        let foot = V((low.0 + high.0) * 0.5 + 0.05 * (luck(0) - 0.5), low.1, low.2 + long * (n as f32 + 0.5));
        let mut k = Bench::new(b, foot, 3.4 * (luck(1) - 0.5));
        let d = long * 0.5 - 0.012;
        for u in [-0.16, 0.16] {
            k.board(V(u, 0.018, 0.), V(0.05, 0.036, d * 2.), 0.003, Paint(WOOD, 0x1a140e, 0.5));
        }
        for i in 0..9 {
            // One has been stepped through.
            if n == 1 && i == 6 {
                continue;
            }
            let v = -d + 0.045 + (d * 2. - 0.09) * i as f32 / 8.;
            let mut slat = k.part(V(0.012 * (luck(10 + i) - 0.5), 0.047, v), 3. * (luck(20 + i) - 0.5), 0.);
            slat.board(O, V(wide - 0.06, 0.022, 0.092), 0.004, Paint(WOOD, [0x3a2e22, 0x43362a, 0x2f261c, 0x3e3428][(luck(30 + i) * 3.99) as usize], 0.75));
        }
    }
}

/// A fan in the wall behind bars. It has not turned for years, but the dirt around it shows
/// which way it blew.
pub fn extractor(b: &mut Builder, p: V, out: V) {
    let ax = Axle::new(p, out);
    let (r, side) = (0.3, cross(Y, out));
    let fat = side.abs() * (r + 0.08) + Y * (r + 0.08);
    relief(b, (p - side * r - Y * r, side * (2. * r), Y * (2. * r)), out, PLASTER, |batch| disc(batch, p + out * 0.006, out, r, (0x050504, 3.9), 30));
    cluster(b, p - fat, p + fat + out * 0.14, PLATE, |batch| {
        ax.lathe(batch, &[(0., r + 0.055), (0.025, r + 0.055), (0.03, r + 0.02), (0.12, r + 0.012), (0.12, r - 0.004), (0.004, r - 0.004)], (0., 360.), 34, (0x47433a, 0.95));
        for i in 0..5 {
            // Blades, each a flat piece with a twist.
            let deg = 72. * i as f32 + 14.;
            batch.color(0x3a362d, 0.9);
            let n = (out + ax.out(deg + 90.) * 0.5).unit();
            for q in [ax.at(0.03, 0.05, deg), ax.at(0.02, r * 0.94, deg - 6.), ax.at(0.075, r * 0.94, deg + 44.), ax.at(0.06, 0.05, deg + 70.)] {
                emit(batch, q, n);
            }
        }
        ax.lathe(batch, &[(0., 0.065), (0.07, 0.062), (0.09, 0.04), (0.092, 0.)], (0., 360.), 16, (0x3a362d, 0.9));
        for i in 0..4 {
            bolt(batch, ax.at(0.026, r + 0.04, 45. + 90. * i as f32), out, 0.012, NUT);
        }
    });
    trifles(b, p - fat, p + fat + out * 0.14, PLATE, |batch| {
        for i in 1..4 {
            ring(batch, p + out * 0.124, (side, Y), r * i as f32 / 4., 0.003, (0x5b564b, 0.8), (26, 5));
        }
        for i in 0..4 {
            let d = ax.out(45. * i as f32) * r;
            rod(batch, p + out * 0.128 - d, p + out * 0.128 + d, 0.0035, (0x5b564b, 0.8), 5);
        }
    });
}

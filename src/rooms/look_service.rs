//! The changing room, the goods lift and the old kennels as one sees them.
//!
//! Three rooms that only the staff knows. What they do here one can read from what is worn: the
//! bench in front of the lockers, the wall behind the trough, the floor in front of the lift. And
//! next to the lift, behind bars, a bed that is too short for a person.
use super::ironwork::*;
use super::works::{coat, digits, flaked, hose, lockers};
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::skin::*;
use fittings::Paint;
use level::plans::under::works::{BARS, BENCH, BIN, CAGE, CHANGE, CHUTE, COT, GATE, LOAD, TROUGH, TRUCK};
use mesh::emit;
use std::f32::consts::{PI, TAU};

const FLOOR: f32 = level::UNDER;
const NUT: Tone = (0x4a3c2c, 0.9);
const RUBBER: Tone = (0x141312, 3.62);
/// The faces of the walls of the changing room and of the room in front of the lift.
const WEST: [f32; 4] = [-17.85, -12.15, -61.9, -56.2];
const EAST: [f32; 4] = [12.15, 17.85, -69.85, -52.15];
/// The wall of the lift shaft, beside which the kennel was squeezed in.
const SHAFT: f32 = 13.9;

pub fn build(b: &mut Builder) {
    walls(b);
    ceiling(b);
    let (low, high) = CHANGE;
    lockers(b, V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5), 90., 8, 40, 5);
    bench(b);
    trough(b);
    hooks(b);
    time_clock(b);
    kennel(b);
    chute(b);
    container(b);
    load(b);
    lift_front(b);
    floors(b);
}

fn walls(b: &mut Builder) {
    let [x0, x1, z0, z1] = WEST;
    let green = 0x3b433a;
    for (a, z, out) in [
        (V(x0, 0., z0), V(x0, 0., z1), X), (V(x1, 0., z0), V(x1, 0., z1), X * -1.),
        (V(x0, 0., z0), V(-15.95, 0., z0), Z), (V(-14.05, 0., z0), V(x1, 0., z0), Z),
        (V(x0, 0., z1), V(-15.95, 0., z1), Z * -1.), (V(-14.05, 0., z1), V(x1, 0., z1), Z * -1.),
    ] {
        coat(b, (a, z), out, CONCRETE, green, 1.56);
    }
    let [x0, x1, z0, z1] = EAST;
    let ochre = 0x46402f;
    for (a, z, out) in [
        (V(x0, 0., z0), V(x0, 0., -55.), X), (V(x0, 0., -53.), V(x0, 0., z1), X), (V(x1, 0., -65.85), V(x1, 0., z1), X * -1.),
        (V(x0, 0., z1), V(x1, 0., z1), Z * -1.), (V(x0, 0., z0), V(SHAFT, 0., z0), Z),
    ] {
        coat(b, (a, z), out, CONCRETE, ochre, 1.42);
    }
    let wall = Paint(CONCRETE, 0x48443a, 1.);
    for (i, (p, out, w, h)) in [
        (V(-12.15, FLOOR + 0.5, -61.5), X * -1., 0.24, 0.4), (V(-14.0, FLOOR + 0.7, -56.2), Z * -1., 0.2, 0.36), (V(-17.85, FLOOR + 1.0, -56.75), X, 0.3, 0.3), (V(-12.7, FLOOR + 1.2, -61.9), Z, 0.36, 0.24),
        (V(12.15, FLOOR + 0.9, -57.3), X, 0.5, 0.34), (V(12.15, FLOOR + 0.5, -64.6), X, 0.5, 0.36), (V(17.85, FLOOR + 1.1, -62.9), X * -1., 0.44, 0.24), (V(17.85, FLOOR + 0.7, -59.9), X * -1., 0.4, 0.4),
        (V(14.4, FLOOR + 0.8, -52.15), Z * -1., 0.4, 0.3), (V(12.6, FLOOR + 0.8, -69.85), Z, 0.36, 0.4),
    ]
    .into_iter()
    .enumerate()
    {
        flaked(b, p, out, (w, h), 60 + i as i32, wall);
    }
    // Along the way to the lift: beams against trolleys. Every one of them has been hit.
    for (x, out, list) in [
        (x0, X, &[(-65.4, -63.0), (-62.96, -60.6), (-60.55, -58.1), (-58.05, -55.7)][..]),
        (x1, X * -1., &[(-65.4, -62.9), (-62.86, -60.5), (-60.46, -57.9), (-57.86, -55.9), (-53.7, -52.3)][..]),
    ] {
        for (i, &(a, z)) in list.iter().enumerate() {
            for h in [0.36, 0.92] {
                let luck = |j: i32| chance((x * 7.) as i32 as u32 + (i as i32 * 11 + j + (h * 10.) as i32) as u32);
                // Two are missing, their bolts are still there.
                let gone = luck(0) < 0.12;
                let (m, long) = ((a + z) * 0.5, z - a);
                if !gone {
                    let mut k = Bench::new(b, V(x, FLOOR + h, m) + out * 0.032, if out.0 > 0. { 90. } else { -90. });
                    let mut beam = k.part(O, 0.7 * (luck(1) - 0.5), 0.);
                    beam.board(O, V(long, 0.17, 0.055), 0.01, Paint(WOOD, [0x3a2c20, 0x44342a, 0x302519][(luck(2) * 2.99) as usize], 0.9));
                }
                let d = if gone { 0.012 } else { 0.06 };
                let (p, q) = (V(x, FLOOR + h - 0.05, a) + out * d, V(x, FLOOR + h + 0.05, z) + out * (d + 0.02));
                trifles(b, V(p.0.min(q.0), p.1, p.2), V(p.0.max(q.0), q.1, q.2), PLATE, |batch| {
                    for t in [0.06, 0.36, 0.64, 0.94] {
                        bolt(batch, V(x, FLOOR + h, a + long * t) + out * d, out, 0.017, NUT);
                    }
                });
            }
        }
    }
}

/// What comes from the hall and goes on: along the ceiling, on hangers.
fn ceiling(b: &mut Builder) {
    let [x0, x1, z0, z1] = WEST;
    let (coat, rust) = (Paint(PLATE, 0x5d584d, 0.8), Paint(PLATE, 0x57382a, 0.95));
    lagged(b, &[V(x0 + 0.42, -1.3, z1), V(x0 + 0.42, -1.3, z0)], 0.15, 0.3, coat);
    // This one ends above the trough.
    pipe(b, &[V(x0 + 0.3, -1.74, z1), V(x0 + 0.3, -1.74, z0 + 0.2), V(x1 - 0.2, -1.74, z0 + 0.2), V(x1 - 0.2, -1.74, -60.6), V(x1 - 0.2, FLOOR + 1.14, -60.6)], 0.035, 0.12, rust);
    let [x0, _, z0, z1] = EAST;
    lagged(b, &[V(x0 + 0.34, -1.55, z1), V(x0 + 0.34, -1.55, z0)], 0.17, 0.3, coat);
    pipe(b, &[V(x0 + 0.24, -1.95, z1), V(x0 + 0.24, -1.95, z0)], 0.07, 0.2, rust);
    pipe(b, &[V(x0 + 0.17, -2.2, z1), V(x0 + 0.17, -2.2, -56.2), V(x0 + 0.17, FLOOR + 1.5, -56.2)], 0.035, 0.12, Paint(PLATE, 0x5a1f16, 0.8));
    b.solids_for_light.push(bake::Solid::new(V(x0 + 0.22, -1.68, z0), V(x0 + 0.46, -1.42, z1), coat));
    let iron: Tone = (0x443a2e, 1.);
    let mut hanger = |p: V, r: f32, top: f32| {
        cluster(b, p - V(r + 0.03, r + 0.03, 0.03), V(p.0 + r + 0.03, top, p.2 + 0.03), PLATE, |batch| {
            let hoop: Vec<V> = (0..=14).map(|i| {
                let a = -PI * 0.5 + TAU * i as f32 / 14.;
                p + X * (a.cos() * (r + 0.012)) + Y * (a.sin() * (r + 0.012))
            }).collect();
            for w in hoop.windows(2) {
                bar(batch, w[0], w[1], Z, (0.03, 0.005), iron);
            }
            rod(batch, p + Y * (r + 0.01), V(p.0, top, p.2), 0.007, iron, 6);
        });
    };
    for z in [-57.2, -59.3, -61.2] {
        hanger(V(-17.43, -1.3, z), 0.15, -0.1);
    }
    for z in [-53.2, -55.6, -58., -60.4, -62.8, -65.2, -67.6, -69.4] {
        hanger(V(x0 + 0.34, -1.55, z), 0.17, -0.1);
    }
    for z in [-54.4, -58.7, -63.4, -68.2] {
        cluster(b, V(x0 + 0.1, -2.1, z - 0.1), V(x0 + 0.4, -1.8, z + 0.1), PLATE, |batch| flange(batch, V(x0 + 0.24, -1.95, z), Z, 0.07, (0x4e3527, 1.)));
    }
}

// --------------------------------------------------------------- changing room

/// Four slats on three irons. Where people sit there is no paint left.
fn bench(b: &mut Builder) {
    let (low, high) = BENCH;
    let long = high.2 - low.2;
    let mut k = Bench::new(b, V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5), 90.);
    for i in 0..4 {
        let v = -0.132 + 0.088 * i as f32;
        k.board(V(0.008 * (k.dice(i) - 0.5), 0.443, v), V(long, 0.032, 0.074), 0.007, Paint(WOOD, [0x54432f, 0x4a3b2a, 0x5a4833, 0x453727][i as usize], 0.7));
    }
    let iron = metal(0x3d3a33, 0.8);
    for u in [-1.02, 0., 1.02] {
        for v in [-0.14, 0.14] {
            k.board(V(u, 0.21, v), V(0.035, 0.42, 0.035), 0.003, iron);
        }
        k.board(V(u, 0.418, 0.), V(0.035, 0.02, 0.33), 0.002, iron);
        k.board(V(u, 0.12, 0.), V(0.025, 0.025, 0.28), 0.002, iron);
        k.b.fine = true;
        let (p, up) = (k.at(u, 0.4595, 0.), Y);
        relief(k.b, (p - V(0.18, 0., 0.02), X * 0.36, Z * 0.04), up, PLATE, |batch| {
            for v in [-0.132, -0.044, 0.044, 0.132] {
                bolt(batch, p + X * v, up, 0.008, (BARE, 0.6));
            }
        });
        k.b.fine = false;
    }
    k.board(V(0., 0.135, 0.), V(long - 0.3, 0.02, 0.05), 0.003, iron);
}

/// Everybody washes here at once: a trough of steel, four taps, and tiles behind them.
fn trough(b: &mut Builder) {
    let (low, high) = TROUGH;
    let (x1, long) = (WEST[1], high.2 - low.2);
    let foot = V((low.0 + high.0) * 0.5, low.1, (low.2 + high.2) * 0.5);
    glazed(b, (V(x1, FLOOR + 0.84, low.2 - 0.14), V(x1, FLOOR + 0.84, high.2 + 0.2)), X * -1., 14, &[(0.1, 0.2, 0.16), (1.75, 0.94, 0.2), (2.4, 0.1, 0.14)], &|row| match row {
        13 => (0x24352e, 0.18),
        12 => (0x7d7a66, 0.24),
        _ => (0x8a8570, 0.2),
    });
    let mut k = Bench::new(b, foot, -90.);
    let (steel, wet) = (metal(0x6b6c66, 0.42), metal(0x3c3e3a, 0.12));
    let d = (high.0 - low.0) * 0.5;
    k.board(V(0., 0.68, d - 0.012), V(long, 0.38, 0.02), 0.006, steel);
    k.board(V(0., 0.7, 0.012 - d), V(long, 0.42, 0.02), 0.004, steel);
    for s in [-1., 1.] {
        k.board(V(s * (long * 0.5 - 0.01), 0.68, 0.), V(0.02, 0.38, d * 2. - 0.03), 0.004, steel);
    }
    // Its bottom falls towards the drain.
    let mut floor = k.part(V(0., 0.545, 0.), 0., 2.);
    floor.board(O, V(long - 0.03, 0.02, d * 2. - 0.04), 0.002, wet);
    k.drum(V(-long * 0.5, 0.875, d - 0.012), V(long * 0.5, 0.875, d - 0.012), (0.014, 0.014), steel, 10);
    let iron = metal(0x504d45, 0.7);
    for u in [-long * 0.5 + 0.12, 0., long * 0.5 - 0.12] {
        for v in [-d + 0.06, d - 0.08] {
            k.board(V(u, 0.255, v), V(0.04, 0.51, 0.04), 0.004, iron);
            k.board(V(u, 0.008, v), V(0.09, 0.016, 0.09), 0.003, iron);
        }
        k.board(V(u, 0.5, 0.), V(0.04, 0.04, d * 2. - 0.08), 0.003, iron);
    }
    let (right, out) = (k.way(1., 0., 0.), k.way(0., 0., 1.));
    let at = |u: f32, h: f32, v: f32| foot + right * u + Y * h + out * v;
    // The pipe on the wall and its taps. The third one has dripped since anybody can remember.
    let (h, v) = (1.14, -d + 0.075);
    let brass: Tone = (0x6d5c36, 0.4);
    let (p, q) = around(at(-1.0, h, v), at(1.0, h, v + 0.25), 0.05);
    cluster(b, p, q, PLATE, |batch| {
        rod(batch, at(-0.95, h, v), at(0.98, h, v), 0.017, (0x57382a, 0.8), 10);
        for u in [-0.72, -0.24, 0.24, 0.72] {
            let spout = curve(&[at(u, h, v), at(u, h, v + 0.07), at(u, h + 0.03, v + 0.1), at(u, h + 0.03, v + 0.2), at(u, h - 0.045, v + 0.2)], 0.028);
            tube_along(batch, &spout, 0.0105, brass, 9, false);
            rod(batch, at(u, h, v + 0.05), at(u, h, v + 0.085), 0.018, brass, 10);
            rod(batch, at(u, h + 0.01, v + 0.066), at(u, h + 0.062, v + 0.066), 0.007, brass, 8);
            let turn = 0.6 + u * 3.;
            for a in [turn, turn + PI * 0.5] {
                let w = right * (a.cos() * 0.032) + out * (a.sin() * 0.032);
                rod(batch, at(u, h + 0.06, v + 0.066) - w, at(u, h + 0.06, v + 0.066) + w, 0.0055, brass, 7);
            }
        }
        for u in [-0.9, 0., 0.9] {
            bar(batch, at(u, h, v - 0.06), at(u, h, v), Y, (0.03, 0.012), (0x57382a, 0.9));
        }
        // The drain: down, around the bend that keeps the smell where it belongs, and into the wall.
        let bend = curve(&[at(0.3, 0.54, 0.), at(0.3, 0.2, 0.), at(0.3, 0.2, -0.1), at(0.3, 0.32, -0.1), at(0.3, 0.32, -0.3)], 0.045);
        tube_along(batch, &bend, 0.026, (0x6b6c66, 0.5), 12, false);
        rod(batch, at(0.3, 0.44, 0.), at(0.3, 0.47, 0.), 0.036, (0x6b6c66, 0.5), 12);
    });
    let was = std::mem::replace(&mut b.fine, true);
    let mut k = Bench::new(b, foot, -90.);
    // A mirror of polished steel, blind in the middle. Soap, a brush, a rag over the edge.
    for u in [-0.5, 0.42] {
        k.board(V(u, 1.62, 0.014 - d), V(0.44, 0.34, 0.012), 0.004, metal(0x77756c, 0.6));
        k.board(V(u, 1.62, 0.021 - d), V(0.4, 0.3, 0.004), 0.002, plain(0x5c605c, 0.3));
        for (du, dh) in [(-0.2, 0.15), (0.2, 0.15), (-0.2, -0.15), (0.2, -0.15)] {
            k.drum(V(u + du, 1.62 + dh, 0.018 - d), V(u + du, 1.62 + dh, 0.027 - d), (0.009, 0.007), metal(BARE, 0.5), 8);
        }
    }
    k.board(V(0.02, 0.905, d - 0.03), V(0.085, 0.028, 0.055), 0.012, plain(0x7f7a63, 0.5));
    k.board(V(-0.32, 0.9, d - 0.026), V(0.15, 0.022, 0.05), 0.006, Paint(WOOD, 0x6a5238, 0.8));
    k.b.fine = was;
    let rag = at(0.78, 0.892, d - 0.012);
    cloth(b, (8, 12), plain(0x4b4a40, 1.05), true, |t, w| {
        let s = (w - 0.45) * 0.62;
        let over = if s < 0. { V(0., s.max(-0.3), 0.) - out * 0.02 } else { V(0., -s, 0.) + out * 0.02 };
        rag + right * ((t - 0.5) * 0.3) + over + out * (0.012 * folds(t * 9., w * 3., 4.) * s.abs() * 4.) + Y * 0.004
    });
}

/// Hooks for what is too dirty for the lockers, and above them the helmets.
fn hooks(b: &mut Builder) {
    let z = WEST[2];
    let (x0, x1) = (-17.05, -15.95);
    let mid = (x0 + x1) * 0.5;
    let mut k = Bench::new(b, V(mid, FLOOR, z), 0.);
    k.board(V(0., 1.84, 0.012), V(x1 - x0, 0.11, 0.022), 0.004, Paint(WOOD, 0x43362a, 0.9));
    k.board(V(0., 2.06, 0.15), V(x1 - x0 + 0.06, 0.024, 0.3), 0.004, Paint(WOOD, 0x4a3b2c, 0.9));
    for u in [-0.45, 0.45] {
        k.board(V(u, 1.98, 0.014), V(0.03, 0.14, 0.022), 0.002, metal(0x3d3a33, 0.8));
        k.board(V(u, 2.04, 0.13), V(0.03, 0.014, 0.25), 0.002, metal(0x3d3a33, 0.8));
    }
    let hook = |u: f32| V(mid + u, FLOOR + 1.84, z + 0.024);
    cluster(b, V(x0, FLOOR + 1.76, z), V(x1, FLOOR + 1.9, z + 0.12), PLATE, |batch| {
        for u in [-0.42, -0.14, 0.14, 0.42] {
            let p = hook(u);
            let line = curve(&[p + Y * 0.03, p + Z * 0.01, p - Y * 0.045 + Z * 0.012, p - Y * 0.05 + Z * 0.055, p - Y * 0.012 + Z * 0.065], 0.02);
            tube_along(batch, &line, 0.0048, (0x5a564b, 0.6), 6, false);
        }
    });
    // Three people are at home. The fourth hook has a name, but nobody uses it.
    overall(b, hook(-0.42) + Z * 0.02, 0x2c3440, 2., true);
    overall(b, hook(-0.14) + Z * 0.045, 0x5e3a1c, 5., true);
    overall(b, hook(0.42) + Z * 0.02, 0x37392e, 9., false);
    for (u, tint, turn) in [(-0.38, 0x8a7018, 20.), (-0.02, 0x7d7a6d, -35.), (0.36, 0x6a2a18, 8.)] {
        helmet(b, V(mid + u, FLOOR + 2.073, z + 0.16), turn, tint);
    }
}
/// Overalls on a hook by their collar: a back, two sleeves, two legs, and strips that shine in
/// the light of a lamp. `p` is the hook.
fn overall(b: &mut Builder, p: V, tint: u32, seed: f32, strips: bool) {
    let (right, out) = (X, Z);
    let cloth_ = plain(tint, 1.05);
    let top = p - Y * 0.06;
    let body = |w: f32| {
        let wide = 0.05 + 0.13 * (w * 10.).min(1.).sqrt() - 0.022 * (1. - ((w - 0.62) * 4.).powi(2)).max(0.) + 0.012 * w;
        (top - Y * (0.74 * w) + right * (0.015 * folds(w * 3., 0., seed)), wide, 0.04 + 0.032 * (w * 3.).min(1.))
    };
    let leg = |s: f32| move |w: f32| (top - Y * (0.68 + 0.74 * w) + right * (s * (0.082 + 0.014 * w) + 0.018 * folds(w * 3., s, seed + 4.)) + Z * 0.004, 0.09 - 0.012 * w, 0.055 - 0.012 * w);
    let arm = |s: f32| move |w: f32| (top + right * (s * (0.148 + 0.062 * w - 0.02 * w * w)) - Y * (0.05 + 0.6 * w) + Z * 0.02, 0.054 - 0.01 * w, 0.046 - 0.008 * w);
    hose(b, cloth_, right, out, seed, body);
    for s in [-1., 1.] {
        hose(b, cloth_, right, out, seed + 3. * s, leg(s));
        hose(b, cloth_, right, out, seed + 7. + s, arm(s));
    }
    if strips {
        // The same shapes once more, only a hand high and a finger in front.
        let grey = plain(0x7c7b70, 0.35);
        let mut strip = |line: &dyn Fn(f32) -> (V, f32, f32), w: f32, high: f32, seed: f32| {
            hose(b, grey, right, out, seed, |t| {
                let (p, wide, thick) = line(w + high * t);
                (p, wide + 0.004, thick + 0.012)
            });
        };
        strip(&body, 0.42, 0.07, seed);
        for s in [-1., 1.] {
            strip(&leg(s), 0.62, 0.07, seed + 3. * s);
            strip(&arm(s), 0.6, 0.08, seed + 7. + s);
        }
    }
}
/// A helmet: a shell with a ridge and a peak.
pub fn helmet(b: &mut Builder, p: V, turn: f32, tint: u32) {
    let s = Stand::new(p, turn);
    let c: Tone = (tint, 3.42);
    let fat = V(0.18, 0., 0.18);
    trifles(b, p - fat, p + fat + Y * 0.17, PLASTER, |batch| {
        batch.color(c.0, c.1);
        const N: usize = 20;
        // An egg that is longer than wide. Rows from the rim to the top.
        let at = |i: usize, j: usize| {
            let (a, h) = ((i % N) as f32 * TAU / N as f32, j as f32 / 6. * PI * 0.5);
            let r = h.cos();
            s.at(a.sin() * 0.105 * r, 0.012 + 0.135 * h.sin(), a.cos() * 0.13 * r)
        };
        let middle = s.at(0., 0.03, 0.);
        for j in 0..6 {
            for i in 0..N {
                for q in [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)] {
                    emit(batch, q, (q - middle).unit());
                }
            }
        }
        // The brim, wide in front.
        for i in 0..N {
            let rim = |i: usize| {
                let a = (i % N) as f32 * TAU / N as f32;
                let far = 0.014 + 0.045 * a.cos().max(0.).powi(2);
                s.at(a.sin() * (0.105 + 0.014), 0.012 - 0.1 * (far - 0.014), a.cos() * (0.13 + far))
            };
            for up in [1., -1.] {
                [at(i, 0), at(i + 1, 0), rim(i + 1), rim(i)].into_iter().for_each(|q| emit(batch, q + Y * (0.0015 * up), Y * up));
            }
        }
        for u in [-0.022, 0., 0.022] {
            let line: Vec<V> = (0..=8).map(|i| {
                let a = PI * (0.16 + 0.68 * i as f32 / 8.);
                s.at(u, 0.012 + 0.137 * a.sin(), -0.132 * a.cos())
            }).collect();
            tube_along(batch, &line, 0.005, c, 6, false);
        }
    });
}

/// The clock that everybody fears a little: a dial, a slot, a lever.
fn time_clock(b: &mut Builder) {
    let foot = V(-16.4, FLOOR, WEST[3]);
    let mut k = Bench::new(b, foot, 180.);
    let green = plain(0x2c3a35, 0.5);
    k.board(V(0., 1.4, 0.1), V(0.3, 0.42, 0.2), 0.02, green);
    k.board(V(0., 1.21, 0.13), V(0.32, 0.05, 0.25), 0.012, metal(0x3d3a33, 0.7));
    k.b.fine = true;
    k.board(V(0., 1.27, 0.212), V(0.16, 0.05, 0.03), 0.006, metal(0x77736a, 0.4));
    k.board(V(0., 1.272, 0.229), V(0.12, 0.008, 0.003), 0.001, plain(0x050505, 0.9));
    let (p, out) = (k.at(0., 1.47, 0.2), k.way(0., 0., 1.));
    let mut lever = k.part(V(-0.17, 1.33, 0.1), 0., -20.);
    lever.rod(O, V(0., 0.15, 0.), 0.007, metal(BARE, 0.4));
    lever.drum(V(0., 0.145, 0.), V(0., 0.185, 0.), (0.014, 0.012), plain(0x151413, 0.4), 12);
    k.b.fine = false;
    gauge(b, p, out, 0.095, 0.62);
    let was = std::mem::replace(&mut b.fine, true);
    pipe(b, &[V(-16.4, FLOOR + 1.6, WEST[3] - 0.06), V(-16.4, FLOOR + 2.9, WEST[3] - 0.03)], 0.01, 0.02, plain(0x1c1b19, 0.8));
    b.fine = was;
}

// ---------------------------------------------------------------- the kennel

/// Upright bars from `a` to `z`, from the height `low` to `top`.
fn bars(b: &mut Builder, a: V, z: V, (low, top): (f32, f32), gap: f32, r: f32, c: Tone) {
    let n = ((z - a).len() / gap).round().max(1.) as i32;
    for group in 0..=n / 4 {
        let list: Vec<V> = (group * 4..(group * 4 + 4).min(n + 1)).map(|i| a.mix(z, i as f32 / n as f32)).collect();
        let (Some(&p), Some(&q)) = (list.first(), list.last()) else { continue };
        let fat = V(r, 0., r);
        cluster(b, V(p.0.min(q.0), FLOOR + low, p.2.min(q.2)) - fat, V(p.0.max(q.0), FLOOR + top, p.2.max(q.2)) + fat, PLATE, |batch| {
            for q in &list {
                rod(batch, V(q.0, FLOOR + low, q.2), V(q.0, FLOOR + top, q.2), r, c, 8);
            }
        });
        for q in &list {
            b.solids_for_light.push(bake::Solid::new(V(q.0 - r, FLOOR + low, q.2 - r), V(q.0 + r, FLOOR + top, q.2 + r), Paint(PLATE, c.0, 1.)));
        }
    }
}

/// Before the Retrievers there were dogs. Their kennel is still here, and one of the machines
/// sleeps in it when the pod upstairs is being cleaned. Nobody knows why it wants to.
fn kennel(b: &mut Builder) {
    let iron: Tone = (0x4a4138, 0.85);
    let worn: Tone = (0x6b675d, 0.42);
    let (low, high) = BARS;
    let z = (low.2 + high.2) * 0.5;
    let tall = high.1 - low.1;
    bars(b, V(low.0 + 0.07, 0., z), V(high.0 - 0.05, 0., z), (0.02, tall), 0.105, 0.012, iron);
    // Above the gate.
    bars(b, V(high.0 + 0.1, 0., z), V(SHAFT - 0.06, 0., z), (2.2, tall), 0.105, 0.012, iron);
    cluster(b, V(low.0, FLOOR, z - 0.03), V(SHAFT, FLOOR + tall + 0.05, z + 0.03), PLATE, |batch| {
        for h in [0.1, 1.16] {
            crate_of(batch, V(low.0, FLOOR + h - 0.025, z - 0.007), V(high.0, FLOOR + h + 0.025, z + 0.007), iron);
        }
        for h in [2.2, tall] {
            crate_of(batch, V(low.0, FLOOR + h - 0.03, z - 0.02), V(SHAFT, FLOOR + h + 0.03, z + 0.02), iron);
        }
        crate_of(batch, V(high.0 - 0.035, FLOOR, z - 0.025), V(high.0 + 0.015, FLOOR + tall, z + 0.025), iron);
        crate_of(batch, V(SHAFT - 0.05, FLOOR, z - 0.025), V(SHAFT - 0.002, FLOOR + tall, z + 0.025), iron);
        // The bolt goes in here.
        crate_of(batch, V(high.0 - 0.05, FLOOR + 1.02, z + 0.026), V(high.0 + 0.02, FLOOR + 1.14, z + 0.034), worn);
    });
    // The gate stands open, against the wall of the shaft.
    let (low, high) = GATE;
    let x = (low.0 + high.0) * 0.5;
    let (z0, z1) = (low.2, high.2 - 0.03);
    let (h0, h1) = (low.1 - FLOOR + 0.03, high.1 - FLOOR);
    bars(b, V(x, 0., z0 + 0.1), V(x, 0., z1 - 0.1), (h0, h1), 0.105, 0.012, iron);
    cluster(b, V(x - 0.03, low.1, z0), V(x + 0.03, high.1, z1), PLATE, |batch| {
        for z in [z0 + 0.02, z1 - 0.02] {
            crate_of(batch, V(x - 0.02, FLOOR + h0, z - 0.02), V(x + 0.02, FLOOR + h1, z + 0.02), iron);
        }
        for h in [h0 + 0.02, 1.08, h1 - 0.02] {
            crate_of(batch, V(x - 0.021, FLOOR + h - 0.02, z0), V(x + 0.021, FLOOR + h + 0.02, z1), iron);
        }
        // The lock, polished by forty years of gloves, and its bolt.
        crate_of(batch, V(x - 0.035, FLOOR + 0.98, z0 + 0.02), V(x + 0.035, FLOOR + 1.18, z0 + 0.17), iron);
        rod(batch, V(x - 0.045, FLOOR + 1.08, z0 - 0.03), V(x - 0.045, FLOOR + 1.08, z0 + 0.26), 0.011, worn, 9);
        rod(batch, V(x - 0.045, FLOOR + 1.08, z0 + 0.2), V(x - 0.12, FLOOR + 1.05, z0 + 0.2), 0.009, worn, 8);
        for h in [0.35, 1.85] {
            rod(batch, V(x, FLOOR + h - 0.06, z1 + 0.012), V(x, FLOOR + h + 0.06, z1 + 0.012), 0.017, iron, 10);
        }
    });
    // Bars above as well. Some of them could jump.
    let (low, high) = CAGE;
    let y = low.1 + 0.03;
    let n = ((high.0 - low.0) / 0.125) as i32;
    for part in 0..4 {
        let (z0, z1) = (low.2 + (high.2 - low.2) * part as f32 / 4., low.2 + (high.2 - low.2) * (part + 1) as f32 / 4.);
        cluster(b, V(low.0, y - 0.03, z0), V(high.0, y + 0.03, z1), PLATE, |batch| {
            for i in 0..n {
                let x = low.0 + 0.06 + (high.0 - low.0 - 0.12) * i as f32 / (n - 1) as f32;
                rod(batch, V(x, y, z0), V(x, y, z1), 0.012, iron, 7);
            }
            crate_of(batch, V(low.0, y - 0.035, z0 + 0.4), V(high.0, y - 0.012, z0 + 0.45), iron);
        });
    }
    // The bed: boards on a frame, gnawed at the edge, and a blanket that was somebody's coat.
    let (low, high) = COT;
    let mid = (low + high) * 0.5;
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 0.);
    let (long, wide) = (high.0 - low.0, high.2 - low.2);
    for i in 0..6 {
        let v = -wide * 0.5 + wide * (i as f32 + 0.5) / 6.;
        k.board(V(0.01 * (k.dice(i) - 0.5), 0.265, v), V(long, 0.03, wide / 6. - 0.008), 0.006, Paint(WOOD, [0x43362a, 0x3a2e23, 0x4a3b2c][i as usize % 3], 0.85));
    }
    for u in [-long * 0.5 + 0.08, 0., long * 0.5 - 0.08] {
        k.board(V(u, 0.125, 0.), V(0.07, 0.25, wide - 0.06), 0.006, Paint(WOOD, 0x32271d, 1.));
    }
    let p = V(mid.0 - 0.18, high.1, mid.2 + 0.02);
    cloth(b, (34, 18), plain(0x463822, 1.05), false, |t, w| {
        // Pushed into a nest: high at its rim, low where she lay.
        let (u, v) = (1. - 2. * t, 2. * w - 1.);
        // A square of cloth whose corners have been pulled in.
        let pull = 1. - 0.24 * u * u * v * v;
        let r = (u * u + v * v).sqrt() * pull;
        let heap = 0.15 * (-((r - 0.62) * 4.4).powi(2)).exp() * (1. + 0.6 * folds(u * 2.6, v * 2.6, 5.));
        let edge = 1. - (r / 1.12).min(1.).powi(4);
        let small = 0.022 * folds(u * 5., v * 5., 3.) + 0.012 * folds(u * 13., v * 11., 7.);
        p + V(u * pull * (0.5 + 0.03 * folds(v * 3., 0., 1.)), (heap + small + 0.02).max(0.004) * edge + 0.004, v * pull * (0.36 + 0.03 * folds(u * 3., 0., 2.)))
    });
    // Two bowls, a ring in the wall and the chain that is still fixed to it.
    let steel: Tone = (0x7a7a74, 0.3);
    for (x, z, tilt) in [(12.42, -66.72, 0.), (12.66, -67.02, 0.9)] {
        let p = V(x, FLOOR + 0.004 + 0.06 * tilt, z);
        let ax = Axle::new(p, V(0.6 * tilt, 1., 0.35 * tilt).unit());
        cluster(b, p - V(0.15, 0.02, 0.15), p + V(0.15, 0.12, 0.15), PLATE, |batch| {
            ax.lathe(batch, &[(0., 0.), (0., 0.125), (0.012, 0.128), (0.07, 0.098), (0.076, 0.1), (0.076, 0.092), (0.066, 0.09), (0.02, 0.066), (0.016, 0.)], (0., 360.), 28, steel);
        });
        spill(b, Kind::Concrete, V(x, FLOOR, z), (0.17, 0.15), (x * 90.) as i32, 0x3f3b33, 1.);
    }
    let nail = V(12.62, FLOOR + 0.86, EAST[2]);
    cluster(b, nail - V(0.08, 0.1, 0.), nail + V(0.08, 0.08, 0.08), PLATE, |batch| {
        block(batch, nail + Z * 0.006, [X * 0.05, Y * 0.05, Z * 0.006], iron);
        ring(batch, nail + Z * 0.03 - Y * 0.035, (X, Y), 0.04, 0.007, worn, (18, 7));
        for (u, h) in [(-0.035, 0.035), (0.035, 0.035), (-0.035, -0.035), (0.035, -0.035)] {
            bolt(batch, nail + V(u, h, 0.012), Z, 0.009, NUT);
        }
    });
    let line = [nail + V(0., -0.07, 0.03), V(12.6, high.1 + 0.03, -69.6), V(12.5, high.1 + 0.02, -69.05), V(12.48, FLOOR + 0.12, -68.86), V(12.6, FLOOR + 0.015, -68.62), V(13.0, FLOOR + 0.015, -68.5)];
    for w in line.windows(2) {
        chain(b, w[0], w[1], 0.042, 0x5d5a50);
    }
    // At its end a collar. It is still closed.
    let p = V(13.08, FLOOR + 0.022, -68.45);
    cluster(b, p - V(0.12, 0.03, 0.12), p + V(0.12, 0.05, 0.12), LEATHER, |batch| {
        for i in 0..22 {
            let at = |i: i32| {
                let a = i as f32 * TAU / 22.;
                p + V(a.cos() * 0.085, 0.004, a.sin() * 0.07)
            };
            bar(batch, at(i), at(i + 1), Y, (0.036, 0.005), (0x2e2017, 0.7));
        }
    });
}

// ----------------------------------------------------- rubbish, goods, a truck

/// A shaft of sheet metal from the ceiling. It has been thrown at for sixty years.
fn chute(b: &mut Builder) {
    let (low, high) = CHUTE;
    let mid = (low + high) * 0.5;
    let half = (high - low) * 0.5;
    let sheet = Paint(PLATE, 0x4d4a40, 0.8);
    let foot = V(mid.0, low.1, mid.2);
    let tall = high.1 - low.1;
    let mut k = Bench::new(b, foot, -90.);
    let (w, d) = (half.2 * 2., half.0 * 2.);
    let parts = 3;
    let first = 0.42;
    for i in 0..parts {
        let (h0, h1) = (first + (tall - first) * i as f32 / parts as f32, first + (tall - first) * (i + 1) as f32 / parts as f32);
        k.board(V(0., (h0 + h1) * 0.5, 0.), V(w - 0.06, h1 - h0, d - 0.06), 0.006, sheet);
        // Flanges where the pieces meet.
        k.board(V(0., h0 + 0.012, 0.), V(w + 0.03, 0.05, d + 0.03), 0.004, metal(0x3f3a31, 0.9));
        k.b.fine = true;
        for (a, z, out) in [(k.at(-w * 0.5, h0 + 0.012, d * 0.5 + 0.0155), k.at(w * 0.5, h0 + 0.012, d * 0.5 + 0.0155), k.way(0., 0., 1.)), (k.at(w * 0.5 + 0.0155, h0 + 0.012, -d * 0.5), k.at(w * 0.5 + 0.0155, h0 + 0.012, d * 0.5), k.way(1., 0., 0.))] {
            let (p, q) = (V(a.0.min(z.0), a.1, a.2.min(z.2)), V(a.0.max(z.0), z.1, a.2.max(z.2)));
            cluster(k.b, p - V(0.02, 0.02, 0.02), q + V(0.02, 0.02, 0.02), PLATE, |batch| bolts(batch, a, z, 0.12, out, 0.011, NUT));
        }
        k.b.fine = false;
    }
    // Its mouth gets narrow, and a skirt of rubber hangs from it in strips.
    for (s, u) in [(1., true), (-1., true), (1., false), (-1., false)] {
        let (yaw, off, wide) = if u { (if s > 0. { 0. } else { 180. }, d * 0.5 - 0.03, w) } else { (90. * s, w * 0.5 - 0.03, d) };
        let mut side = k.part(V(0., first, 0.), yaw, 0.);
        let mut flap = side.part(V(0., 0., off), 0., -9.);
        flap.board(V(0., -0.13, 0.), V(wide - 0.08, 0.27, 0.008), 0.002, metal(0x453f35, 0.85));
        for i in 0..5 {
            let r = chance(700 + i * 7 + (s * 3.) as i32 as u32 + u as u32 * 31);
            let u = (i as f32 - 2.) * (wide - 0.12) / 5.;
            let mut strip = flap.part(V(u, -0.25, 0.006), 3. * (r - 0.5), 4. * r);
            let tall = 0.2 + 0.12 * r;
            strip.board(V(0., -tall * 0.5, 0.), V((wide - 0.12) / 5. - 0.012, tall, 0.007), 0.002, plain(0x131211, 0.65));
        }
    }
    // Through this door one could look what is stuck. It is held shut with wire.
    k.board(V(0., 1.55, d * 0.5 - 0.022), V(0.46, 0.5, 0.02), 0.005, metal(0x3d4238, 0.8));
    k.b.fine = true;
    k.board(V(0.2, 1.55, d * 0.5 + 0.004), V(0.03, 0.14, 0.03), 0.008, metal(BARE, 0.6));
    for h in [1.38, 1.72] {
        k.rod(V(-0.23, h - 0.04, d * 0.5 - 0.006), V(-0.23, h + 0.04, d * 0.5 - 0.006), 0.009, metal(0x55524a, 0.7));
    }
    k.b.fine = false;
    let (a, z) = (k.at(-w * 0.5 + 0.035, 0., d * 0.5 - 0.03), k.at(w * 0.5 - 0.035, 0., d * 0.5 - 0.03));
    let out = k.way(0., 0., 1.);
    // What ran down on the outside.
    band(b, (a, z), out, (low.1 + first + 0.03, low.1 + first + 0.5), 0.55, 0.002, Paint(PLATE, 0x2a241a, 0.7));
}

/// The container below it: steel, dented, on four wheels of which three turn.
fn container(b: &mut Builder) {
    let (low, high) = BIN;
    let mid = (low + high) * 0.5;
    let (long, deep) = (high.2 - low.2, high.0 - low.0);
    b.solids_for_light.push(bake::Solid::new(low + V(0.05, 0.2, 0.05), high - V(0.05, 0.06, 0.05), Paint(PLATE, 0x2c3833, 1.)));
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), -90.);
    let tint = 0x2d3a34;
    let coat = plain(tint, 0.66);
    let (h0, h1) = (0.2, 1.17);
    // Its four sides lean out a little.
    for (yaw, off, wide) in [(0., deep * 0.5, long), (180., deep * 0.5, long), (90., long * 0.5, deep), (-90., long * 0.5, deep)] {
        let mut side = k.part(V(0., h0, 0.), yaw, 0.);
        let mut wall = side.part(V(0., 0., off - 0.1), 0., -4.);
        wall.board(V(0., (h1 - h0) * 0.5, 0.), V(wide - 0.1, h1 - h0, 0.02), 0.004, coat);
        // Ribs pressed into the sheet, and a rim that carries the whole thing when it is lifted.
        for i in 0..4 {
            let u = (i as f32 - 1.5) * (wide - 0.3) / 4.;
            wall.board(V(u, 0.44, 0.016), V(0.07, 0.72, 0.024), 0.011, coat);
        }
        wall.board(V(0., h1 - h0 - 0.02, 0.02), V(wide, 0.06, 0.06), 0.012, metal(0x3a4640, 0.6));
        wall.b.fine = true;
        let (p, right, out) = (wall.at(-wide * 0.5 + 0.06, 0.02, 0.0115), wall.way(1., 0., 0.), wall.way(0., 0., 1.));
        band(wall.b, (p, p + right * (wide - 0.12)), out, (p.1, p.1 + 0.07), 0.08, 0.0012, Paint(PLATE, 0x3c2416, 1.));
        wall.b.fine = false;
    }
    k.board(V(0., h0 + 0.01, 0.), V(long - 0.2, 0.04, deep - 0.2), 0.004, coat);
    // Trunnions for the lorry, handles for the people.
    for s in [-1., 1.] {
        k.drum(V(s * (long * 0.5 - 0.03), 0.86, 0.), V(s * (long * 0.5 + 0.05), 0.86, 0.), (0.028, 0.028), metal(0x55524a, 0.6), 12);
        k.b.fine = true;
        let (a, z) = (k.at(s * (long * 0.5 - 0.02), 1.02, -0.42), k.at(s * (long * 0.5 - 0.02), 1.02, 0.42));
        let out = k.way(s, 0., 0.);
        let line = curve(&[a, a + out * 0.055, z + out * 0.055, z], 0.03);
        let (p, q) = (V(a.0.min(z.0), a.1 - 0.02, a.2.min(z.2)) - out.abs() * 0.07, V(a.0.max(z.0), a.1 + 0.02, a.2.max(z.2)) + out.abs() * 0.07);
        cluster(k.b, p, q, PLATE, |batch| tube_along(batch, &line, 0.011, (0x5a564b, 0.5), 8, false));
        k.b.fine = false;
    }
    for (i, (u, v)) in [(-0.62, -0.46), (0.62, -0.46), (-0.62, 0.46), (0.62, 0.46)].into_iter().enumerate() {
        let mut caster = k.part(V(u, 0.09, v), [20., -65., 110., 8.][i], 0.);
        caster.drum(V(-0.024, 0., 0.), V(0.024, 0., 0.), (0.088, 0.088), plain(0x171614, 0.7), 18);
        caster.drum(V(-0.03, 0., 0.), V(0.03, 0., 0.), (0.04, 0.036), metal(0x55524a, 0.7), 12);
        for s in [-1., 1.] {
            caster.board(V(s * 0.04, 0.05, 0.02), V(0.008, 0.14, 0.06), 0.002, metal(0x4a463c, 0.7));
        }
        caster.board(V(0., 0.118, 0.02), V(0.1, 0.012, 0.1), 0.002, metal(0x4a463c, 0.7));
    }
    // Full to the brim, and what is on top has already been there for a while.
    let top = high.1 - 0.05;
    cloth(b, (30, 24), plain(0x1a1917, 0.6), false, |t, w| {
        let (u, v) = (0.5 - t, w - 0.5);
        let edge = (1. - (2. * u).powi(6)) * (1. - (2. * v).powi(6));
        V(mid.0 - v * (deep - 0.16), top - 0.02 + 0.1 * edge * (0.7 + 0.8 * folds(u * 9., v * 7., 3.) + 0.45 * folds(u * 23., v * 19., 8.)), mid.2 - u * (long - 0.16))
    });
}

/// Drums on a pallet, lifted, and then the shift was over.
fn load(b: &mut Builder) {
    let (low, high) = LOAD;
    let foot = V((low.0 + high.0) * 0.5, low.1 + 0.085, (low.2 + high.2) * 0.5);
    pallet(b, foot, 0., (high.0 - low.0, high.2 - low.2), 123, -1);
    b.solids_for_light.push(bake::Solid::new(low + V(0.05, 0.09, 0.05), high - V(0.05, 0.02, 0.05), Paint(WOOD, 0x3a2d20, 1.)));
    let (low, high) = TRUCK;
    let mid = (low + high) * 0.5;
    let mut k = Bench::new(b, V(mid.0, low.1, low.2), 0.);
    let red = plain(0x5e2217, 0.55);
    for u in [-0.19, 0.19] {
        k.board(V(u, 0.06, -0.56), V(0.16, 0.05, 1.16), 0.012, red);
        for v in [-0.98, -0.88] {
            k.drum(V(u - 0.05, 0.04, v), V(u + 0.05, 0.04, v), (0.038, 0.038), plain(0x4a3a1c, 0.6), 14);
        }
    }
    k.board(V(0., 0.12, 0.06), V(0.54, 0.16, 0.14), 0.02, red);
    let mut top = k.part(V(0., 0.2, 0.05), 0., 12.);
    top.board(V(0., 0.08, 0.), V(0.34, 0.2, 0.05), 0.014, red);
    k.drum(V(0., 0.08, 0.17), V(0., 0.36, 0.17), (0.048, 0.044), metal(0x4a4841, 0.6), 16);
    k.drum(V(0., 0.34, 0.17), V(0., 0.42, 0.17), (0.022, 0.022), metal(0x8a877c, 0.25), 12);
    for u in [-0.05, 0.05] {
        k.drum(V(u - 0.024, 0.088, 0.2), V(u + 0.024, 0.088, 0.2), (0.088, 0.088), plain(0x171614, 0.6), 20);
        k.drum(V(u - 0.027, 0.088, 0.2), V(u + 0.027, 0.088, 0.2), (0.034, 0.034), metal(0x6b6860, 0.5), 12);
    }
    // The bar to pull it by, with a loop for the hand, a little askew.
    let mut pole = k.part(V(0., 0.3, 0.2), 9., -13.);
    pole.rod(V(0., 0., 0.), V(0., 0.72, 0.), 0.017, metal(0x3b3a36, 0.55));
    let (p, right) = (pole.at(0., 0.72, 0.), pole.way(1., 0., 0.));
    let up = pole.way(0., 1., 0.);
    cluster(pole.b, p - V(0.15, 0.04, 0.15), p + V(0.15, 0.26, 0.15), PLASTER, |batch| {
        let line = curve(&[p, p + up * 0.06 - right * 0.11, p + up * 0.17 - right * 0.11, p + up * 0.2, p + up * 0.17 + right * 0.11, p + up * 0.06 + right * 0.11, p], 0.03);
        tube_along(batch, &line, 0.013, RUBBER, 9, false);
        rod(batch, p + up * 0.05, p + up * 0.15 + right * 0.03, 0.006, (0x8a877c, 3.3), 6);
    });
}

/// The front of the shaft: plates on ribs, a strip that is hit by every trolley, and the number
/// of the storey, for those who have been carrying things since six.
fn lift_front(b: &mut Builder) {
    let z = -65.9;
    let (iron, plate) = (Paint(PLATE, 0x3b372f, 0.85), Paint(PLATE, 0x57534a, 0.6));
    for x in [14.1, 15.02, 16.98, 17.78] {
        profile(b, V(x, FLOOR, z + 0.045), V(x, -0.1, z + 0.045), Z, (0.09, 0.09), iron);
    }
    for (x0, x1) in [(14.15, 14.97), (17.03, 17.73)] {
        b.slab(V(x0, FLOOR + 0.02, z), V(x1, FLOOR + 0.5, z + 0.006), plate);
        for h in [2.05, 3.2, 4.3] {
            b.slab(V(x0, FLOOR + h, z), V(x1, FLOOR + h + 0.07, z + 0.02), iron);
        }
        trifles(b, V(x0, FLOOR, z), V(x1, FLOOR + 0.5, z + 0.02), PLATE, |batch| {
            for h in [0.06, 0.46] {
                bolts(batch, V(x0 + 0.05, FLOOR + h, z + 0.006), V(x1 - 0.05, FLOOR + h, z + 0.006), 0.17, Z, 0.009, (0x4a463c, 0.7));
            }
        });
    }
    // Below the street one counts downwards.
    let p = V(14.6, FLOOR + 1.62, z + 0.0015);
    relief(b, (p - X * 0.36 - Y * 0.3, X * 0.72, Y * 0.6), Z, PLASTER, |batch| {
        digits(batch, p + X * 0.13, X, 1, 0.46, (0xa38428, 3.95));
        block(batch, p - X * 0.12, [X * 0.09, Y * 0.034, Z * 0.0003], (0xa38428, 3.95));
    });
}

fn floors(b: &mut Builder) {
    let y = FLOOR;
    let joint = 0x14120f;
    let ([x0, x1, z0, z1], [e0, e1, _, e3]) = (WEST, EAST);
    for (a, z) in [
        (V(x0 + 0.05, y, -59.05), V(x1 - 0.05, y, -59.05)), (V(-15., y, z0 + 0.05), V(-15., y, z1 - 0.05)),
        (V(e0 + 0.05, y, -56.4), V(e1 - 0.05, y, -56.4)), (V(e0 + 0.05, y, -60.9), V(e1 - 0.05, y, -60.9)), (V(e0 + 0.05, y, -65.05), V(e1 - 0.05, y, -65.05)), (V(15., y, -65.), V(15., y, e3 - 0.05)),
    ] {
        floor_line(b, a, z, 0.02, 0.03, joint);
    }
    // Where the water goes: in front of the trough, before the lift, and in the kennel.
    for (x, z, r) in [(-13.45, -60.35, 0.15), (15.9, -57.6, 0.2), (13.0, -67.75, 0.16)] {
        gully(b, V(x, y, z), r);
    }
    for (i, (x, z, rx, rz)) in [(-13.2, -59.7, 0.42, 0.62), (-14.0, -61.0, 0.4, 0.3), (15.7, -58.3, 0.8, 0.6), (16.2, -53.6, 0.55, 0.4), (12.75, -67.35, 0.3, 0.24), (13.1, -64.9, 0.5, 0.4)].into_iter().enumerate() {
        spill(b, Kind::Concrete, V(x, y, z), (rx, rz), 331 + i as i32, 0x4b4840, 1.);
    }
    // Something from the container that one would rather not name.
    for (i, (x, z, rx, rz)) in [(16.2, -54.9, 0.4, 0.55), (17.0, -60.35, 0.35, 0.22), (14.6, -54.6, 0.35, 0.28), (15.2, -60.4, 0.5, 0.36)].into_iter().enumerate() {
        oil(b, V(x, y, z), (rx, rz), 361 + i as i32, i == 0);
    }
    // The way to the lift, once marked.
    let yellow = 0x8d7424;
    floor_line(b, V(14.05, y, -64.6), V(14.05, y, -56.6), 0.08, 0.42, yellow);
    floor_line(b, V(16.3, y, -64.6), V(16.3, y, -62.6), 0.08, 0.4, yellow);
    // A mat of rubber in front of the trough, with holes in rows.
    let (low, high) = TROUGH;
    let (a, z) = (V(low.0 - 0.72, y, low.2 + 0.7), V(low.0 - 0.06, y + 0.012, high.2 - 0.1));
    b.slab(a, z, plain(0x161513, 0.7));
    let was = std::mem::replace(&mut b.fine, true);
    relief(b, (V(a.0, z.1, a.2), X * (z.0 - a.0), Z * (z.2 - a.2)), Y, PLASTER, |batch| {
        let (n, m) = (((z.0 - a.0) / 0.07) as i32, ((z.2 - a.2) / 0.07) as i32);
        for i in 0..n {
            for j in 0..m {
                let p = V(a.0 + 0.035 + 0.07 * i as f32, z.1 + 0.0008, a.2 + 0.04 + 0.07 * j as f32);
                disc(batch, p, Y, 0.017, (0x4a463c, 3.7), 8);
            }
        }
    });
    b.fine = was;
}

/// A small grating over a hole in the floor. The hole is only painted, but it is black.
fn gully(b: &mut Builder, p: V, r: f32) {
    b.slab(p - V(r + 0.03, 0., r + 0.03), p + V(r + 0.03, 0.003, r + 0.03), Paint(PLATE, 0x3f382d, 0.9));
    let was = std::mem::replace(&mut b.fine, true);
    relief(b, (p + V(-r, 0.003, -r), X * (2. * r), Z * (2. * r)), Y, PLATE, |batch| {
        block(batch, p + Y * 0.0035, [X * r, Y * 0.0006, Z * r], (0x070605, 1.3));
        let n = (r * 2. / 0.034) as i32;
        for i in 0..n {
            let x = -r + 2. * r * (i as f32 + 0.5) / n as f32;
            block(batch, p + V(x, 0.006, 0.), [X * 0.0045, Y * 0.002, Z * r], (0x55503f, 0.8));
        }
        block(batch, p + Y * 0.006, [X * r, Y * 0.0022, Z * 0.006], (0x55503f, 0.8));
    });
    b.fine = was;
}

//! What is above everybody's heads on the third floor: beams of concrete that carry the garden,
//! the pipes and cables that were screwed to them later, and a sheet that catches a leak.
//!
//! A smooth ceiling in the dark looks like a cloudy sky. What makes it a ceiling are lines that
//! run away from the eye, and edges that catch a little light from below. The mould for the
//! beams was one and the same for the whole storey, so they are 1.2 m apart everywhere, and the
//! nozzles of sprinkle.rs, which hang 3.6 m apart, are always in the middle between two of them.
use super::parts::*;
use super::*;
use mesh::cross;

/// Where the ceiling is, and how far the beams hang down. Below them there is still enough air
/// for somebody who crouches on a duct.
const TOP: f32 = level::FLOOR[4] - 0.4;
const DEEP: f32 = 0.26;
const LOW: f32 = TOP - DEEP;
/// Distance between two beams, and where the first one is.
const APART: f32 = 1.2;
const FIRST: f32 = -17.3;
/// Shorter beams across, which keep the long ones from bending.
const ACROSS: [f32; 5] = [-38., -42., -49.8, -53.4, -66.6];
/// Grey concrete below eighty years of dust.
const CAST: Paint = Paint(CONCRETE, 0x4d5356, 1.);

pub fn build(b: &mut Builder, l: &Level) {
    let mut k = Bench::new(b, O, 0.);
    for (a, z) in beams(l) {
        beam(&mut k, a, z, (0.15, 0.21, DEEP));
    }
    // Around the hole in the middle of the tower the floor ends on stronger ones.
    let (x, north, south, half) = (6., -46., -58., 0.12);
    for s in [-1., 1.] {
        beam(&mut k, V(s * (x + half), TOP, south), V(s * (x + half), TOP, north), (0.21, 0.24, 0.31));
    }
    for z in [north + half, south - half] {
        beam(&mut k, V(-x - 2. * half, TOP, z), V(x + 2. * half, TOP, z), (0.21, 0.24, 0.31));
    }
    hall(&mut k);
    // Along the corridor, past the room of the core, and in front of the network.
    let (grey, dull) = (metal(0x71787c, 0.55), plain(0x4a3320, 0.6));
    pipes(&mut k, (-17.8, 13.8), -58.72, &[(0.0125, grey), (0.016, grey), (0.0125, dull)]);
    pipes(&mut k, (9.15, 17.8), -47.2, &[(0.0125, grey), (0.0125, grey)]);
    pipes(&mut k, (-17.8, -9.15), -48.2, &[(0.016, grey), (0.0125, dull), (0.0125, grey)]);
    festoon(&mut k, (-16.1, 13.9), -59.32, 0.011, 0x16181a, 40);
    snakes(&mut k);
    riser(&mut k);
    // It hears smoke before anybody smells it.
    for (i, z) in [(6, -36.9), (15, -36.7), (24, -37.0), (3, -43.1), (20, -43.0), (27, -43.2), (4, -52.0), (22, -48.4), (27, -56.4), (9, -60.4), (18, -60.4), (12, -68.0), (17, -64.0), (28, -63.0)] {
        detector(&mut k, V(FIRST + APART * i as f32, LOW, z));
    }
    sheet(&mut k, V(15.75, 18.32, -64.0), (1.9, 1.7), V(16.08, 15.36, -64.2));
    k.b.fine = false;
    parts::soil(b, l, STAINS);
}

const UP: V = Y;
/// Water came through, more than once, and left its salt and rust.
const STAINS: &[Mark] = &[
    (MARK_SPILL, V(15.72, 19.2, -64.1), UP, (1.7, 2.1), 30., 0x10130f, 0.35),
    (MARK_SPILL, V(15.60, 19.2, -63.5), UP, (1.1, 1.3), 200., 0x6e6f64, 0.95),
    (MARK_SPILL, V(-10.7, 19.2, -37.2), UP, (1.5, 1.3), 10., 0x33241a, 0.9),
    (MARK_SPILL, V(-4.75, 19.2, -43.1), UP, (1.2, 1.9), 95., 0x5f6058, 0.95),
    (MARK_SPILL, V(8.5, 19.2, -36.4), UP, (1.6, 1.2), 160., 0x33241a, 0.9),
    (MARK_SPILL, V(-7.1, 19.2, -60.6), UP, (1.3, 1.6), 60., 0x5f6058, 0.95),
    (MARK_SPILL, V(-13.1, 19.2, -51.9), UP, (1.4, 1.8), 75., 0x33241a, 0.9),
];

/// The large room with the servers.
fn hall(k: &mut Bench) {
    let (grey, dull) = (metal(0x71787c, 0.55), plain(0x4a3320, 0.6));
    pipes(k, (-17.8, 17.8), -37.35, &[(0.0125, grey), (0.016, grey), (0.0125, grey), (0.010, dull), (0.016, grey)]);
    // To each row of cabinets one of them turns down, out of a box.
    for (i, x) in [-15.05, -11.4, -8.1, 7.95, 11.6, 14.95].into_iter().enumerate() {
        let (y, z) = (LOW - 0.055, -37.29 - 0.03 * (i % 3) as f32);
        k.b.fine = true;
        k.board(V(x, y, -37.35), V(0.20, 0.075, 0.34), 0.004, plain(0x4a5254, 0.65));
        k.board(V(x, y - 0.0395, -37.35), V(0.17, 0.004, 0.30), 0.001, plain(0x555d5f, 0.6));
        k.b.fine = false;
        k.hose(&[V(x, y - 0.03, z), V(x, y - 0.4, z), V(x + 0.01, 18.3, z), V(x, 17.38, z + 0.02)], 0.0135, if i % 2 == 0 { grey } else { plain(0x17191b, 0.7) });
    }
    gas(k, -41.15);
    festoon(k, (-17.3, 17.5), -43.78, 0.017, 0x141618, 0);
    festoon(k, (-17.3, 3.1), -43.86, 0.011, 0x24405c, 60);
}

/// Pipes with wires in them, side by side below the beams: from where to where, and how thick
/// and in which paint each of them is. Every second beam holds them.
fn pipes(k: &mut Bench, (from, to): (f32, f32), z: f32, list: &[(f32, Paint)]) {
    let wide = 0.055 * list.len() as f32;
    let place = |i: usize| z - wide * 0.5 + 0.0275 + 0.055 * i as f32;
    let parts = ((to - from) / 3.6).ceil();
    for (i, &(r, paint)) in list.iter().enumerate() {
        let y = LOW - 0.024 - r;
        for j in 0..parts as i32 {
            let x = |t: i32| from + (to - from) * t as f32 / parts;
            k.pin(V(x(j), y, place(i)), V(x(j + 1), y, place(i)), r, paint);
            // They come in lengths, and the joints are never in one line.
            k.b.fine = true;
            let joint = x(j) + 0.4 + 0.5 * i as f32;
            k.cuff(V(joint, y, place(i)), V(joint + 0.06, y, place(i)), r + 0.0025, ZINC);
            k.b.fine = false;
        }
    }
    for i in (0..30).step_by(2) {
        let x = FIRST + APART * i as f32;
        if x > from && x < to {
            k.block(V(x, LOW - 0.012, z), V(0.041, 0.024, wide + 0.06), ZINC);
            k.b.fine = true;
            let clips: Vec<(V, V, u32, f32)> = list.iter().enumerate().map(|(i, q)| (V(x, LOW - 0.026 - q.0 * 2., place(i)), V(0.018, 0.004, q.0 * 2. + 0.022), 0x7d8488, 2.55)).collect();
            k.blocks(prints::SMOOTH, &clips);
            k.b.fine = false;
        }
    }
}

/// Fire is put out with gas here, because water would cost more than the fire. Whoever is still
/// inside has ten seconds.
fn gas(k: &mut Bench, z: f32) {
    let red = plain(0x5c1712, 0.55);
    let (r, y) = (0.030, LOW - 0.055);
    for j in 0..10 {
        let x = -17.85 + 3.57 * j as f32;
        k.pin(V(x, y, z), V(x + 3.57, y, z), r, red);
        k.cuff(V(x + 0.02, y, z), V(x + 0.13, y, z), r + 0.007, plain(0x471410, 0.6));
    }
    for i in (1..30).step_by(3) {
        let x = FIRST + APART * i as f32;
        k.hoop(V(x, y, z), (Y, Z), r + 0.005, 0.0035, ZINC);
        k.pin(V(x, y + r, z), V(x, LOW, z), 0.005, ZINC);
    }
    for x in [-15.5, -10.7, -5.9, 5.0, 9.8, 14.6] {
        k.b.fine = true;
        k.pin(V(x, y, z), V(x, y - 0.15, z), 0.014, red);
        k.drum(V(x, y - 0.15, z), V(x, y - 0.185, z), (0.021, 0.026), metal(0x9a7d3c, 0.4), 10);
        k.drum(V(x, y - 0.190, z), V(x, y - 0.198, z), (0.034, 0.030), metal(0x9a7d3c, 0.4), 14);
        k.b.fine = false;
    }
}

/// A cable from hook to hook that somebody was in a hurry with. One hook is missing.
fn festoon(k: &mut Bench, (from, to): (f32, f32), z: f32, r: f32, tint: u32, dice: i32) {
    let first = ((from - FIRST) / APART).ceil() as i32;
    let count = ((to - FIRST) / APART).floor() as i32 - first;
    let gone = 2 + (k.dice(dice) * (count - 4) as f32) as i32;
    let hook = |i: i32| V(FIRST + APART * (first + i) as f32, LOW - 0.03 - r, z);
    let mut i = 0;
    while i < count {
        let next = if i + 1 == gone { i + 2 } else { i + 1 };
        let (a, c) = (hook(i), hook(next));
        let sag = 0.05 + 0.13 * k.dice(dice + 3 + i) + 0.26 * (next - i - 1) as f32;
        let low = |t: f32| a.mix(c, t) - Y * (sag * 4. * t * (1. - t));
        k.b.fine = true;
        k.hose(&[a, low(0.2), low(0.5), low(0.8), c], r, plain(tint, 0.75));
        k.hoop(a + Y * 0.012, (Y, Z), r + 0.012, 0.0025, ZINC);
        k.b.fine = false;
        i = next;
    }
}

/// The thickest cables of the tower. They leave the wall of plugs, cross the ceiling of the
/// network room in slings, and come down behind the cabinets on the other side.
fn snakes(k: &mut Bench) {
    for (i, (r, tint)) in [(0.036, 0x131517), (0.027, 0x15181a), (0.031, 0x20364c), (0.022, 0x4f471c), (0.034, 0x121416), (0.024, 0x16191b)].into_iter().enumerate() {
        let (f, d) = (i as f32, |n: i32| k.dice(900 + i as i32 * 10 + n) - 0.5);
        let x = -10.98 + 0.075 * f;
        let sag = 0.09 * d(0);
        let line = [
            V(-11.5, 18.05, -46.40 - 0.05 * f), V(-10.95 + 0.03 * f, 18.08, -46.46 - 0.05 * f), V(x + 0.10, 18.42 + 0.10 * d(1), -46.95 - 0.05 * f), V(x + 0.03, 18.98, -47.9 + 0.3 * d(2)),
            V(x, 19.14 + 0.02 * (i % 2) as f32, -49.8), V(x + 0.10 * d(3), 18.93 + sag, -51.6), V(x, 19.14 + 0.02 * (i % 2) as f32, -53.4), V(x + 0.10 * d(4), 18.90 - sag, -55.1),
            V(x - 0.05, 18.72, -56.45), V(x - 0.10, 18.1, -57.02), V(x - 0.14, 17.36, -57.12),
        ];
        k.hose(&line, r, plain(tint, 0.8));
    }
    // The slings are belts of cloth. They were meant for a day.
    let mid = -10.98 + 0.075 * 2.5;
    for z in [-49.8, -53.4] {
        for s in [-0.03, 0.03] {
            let z = z + s;
            k.hose(&[V(mid - 0.30, LOW, z), V(mid - 0.27, 19.18, z), V(mid - 0.16, 19.085, z), V(mid + 0.16, 19.085, z), V(mid + 0.27, 19.18, z), V(mid + 0.30, LOW, z)], 0.006, plain(0x6d5a20, 1.2));
        }
    }
}

/// Cables from storey to storey, on a ladder on the wall: out of the raised floor, up through
/// the ceiling, and some of them to the desk of the night watch.
fn riser(k: &mut Bench) {
    let (x, z, floor) = (-17.85, -48.25, level::FLOOR[3]);
    let steel = metal(0x565e62, 0.7);
    k.b.busy.push(Block { p: V(x, floor + 2.3, z), h: V(0.2, 2.3, 0.42), kind: Kind::City });
    for s in [-0.27, 0.27] {
        k.board(V(x + 0.035, floor + 2.3, z + s), V(0.05, 4.6, 0.02), 0.002, steel);
    }
    let rungs: Vec<(V, V, u32, f32)> = (0..15).map(|i| (V(x + 0.045, floor + 0.2 + 0.3 * i as f32, z), V(0.018, 0.03, 0.54), steel.1, steel.2)).collect();
    k.blocks(prints::SMOOTH, &rungs);
    // From the other side of the tower nobody sees more than the ladder.
    k.b.fine = true;
    for i in 0..13 {
        let [thick, phase, deep] = [0, 1, 2].map(|n| k.dice(700 + i * 10 + n));
        let r = 0.008 + 0.011 * thick;
        let side = |y: f32| z - 0.215 + 0.036 * i as f32 + 0.012 * (y * 1.7 + 6. * phase).sin();
        let out = x + 0.056 + r + 0.030 * (i % 3) as f32 * deep;
        let paint = plain([0x141618, 0x15171a, 0x24405c, 0x141618, 0x5c5220, 0x17191b, 0x6a2a20][i as usize % 7], 0.8);
        // Three of them leave the ladder and run to the desk.
        let to_desk = i < 3;
        let end = if to_desk { floor + 0.75 + 0.16 * i as f32 } else { floor - 0.02 };
        let up: Vec<V> = (0..=6).map(|j| end + (TOP - end) * j as f32 / 6.).map(|y| V(out, y, side(y))).collect();
        k.hose(&up, r, paint);
        if to_desk {
            let y = end - floor;
            k.hose(&[V(out, end, side(end)), V(out + 0.02, end - 0.16, side(end) - 0.10), V(out + 0.03, floor + y * 0.62, z - 0.72), V(out + 0.02, floor + y * 0.60 - 0.05, z - 1.3), V(out + 0.10, floor + 0.42, z - 1.95)], r, paint);
        }
    }
    for (i, y) in [0.62f32, 1.27, 1.95, 2.55, 3.21, 3.9].into_iter().enumerate() {
        k.board(V(x + 0.112, floor + y, z + 0.02 * (i % 3) as f32), V(0.010, 0.020, 0.47), 0.001, plain(0x101112, 0.9));
    }
    k.b.fine = false;
    // Where they go through the ceiling, red putty keeps the fire out of the next storey.
    k.board(V(x + 0.10, TOP - 0.03, z), V(0.22, 0.06, 0.62), 0.012, plain(0x4a2119, 1.2));
    k.board(V(x + 0.10, floor + 0.006, z), V(0.20, 0.012, 0.62), 0.003, plain(0x151719, 1.));
}

/// A white box that waits for smoke, with a red eye.
fn detector(k: &mut Bench, p: V) {
    let shell = plain(0x9b9c94, 0.55);
    k.b.fine = true;
    k.drum(p, p - Y * 0.012, (0.058, 0.058), shell, 16);
    k.drum(p - Y * 0.012, p - Y * 0.046, (0.050, 0.038), shell, 16);
    k.drum(p - Y * 0.024, p - Y * 0.032, (0.0476, 0.0436), BLACK, 16);
    k.led(p + V(0.030, -0.045, 0.012), 0.005, 0xff2a18);
    k.b.fine = false;
}

/// Nobody has found the leak, so somebody tied a sheet of plastic below it, with a hose at its
/// lowest point. `tub` is where the hose ends.
fn sheet(k: &mut Bench, mid: V, (w, d): (f32, f32), tub: V) {
    let film = plain(0x8b948d, 0.17);
    // The deepest point is not in the middle.
    let (p, q, deep) = (0.62, 0.42, 0.46);
    let shape = move |s: f32, t: f32| {
        // From the funnel through this point to the hem: how much of that way it is, and where
        // on the hem one arrives.
        let (x, z) = (s - p, t - q);
        let reach = |d: f32, from: f32| if d.abs() < 1e-4 { 1e4 } else { (if d > 0. { 1. - from } else { -from }) / d };
        let k = reach(x, p).min(reach(z, q));
        let (g, u) = ((1. / k).min(1.), (p + x * k, q + z * k));
        // The four corners carry everything. Between them the hem hangs down, and folds run from
        // each corner to the funnel, more and finer ones the closer they are to the corner.
        let slack = (4. * u.0 * (1. - u.0)).max(4. * u.1 * (1. - u.1)).clamp(0., 1.);
        let a = z.atan2(x);
        let folds = 0.030 * (a * 11. + 0.7).sin() * slack + 0.016 * (a * 26.).sin() * (1. - slack);
        let y = -0.20 * slack * g * g - deep * (1. - g).powf(1.35) + folds * 4. * g * (1.08 - g);
        // What hangs down in the middle of a hem is also pulled inwards.
        let pull = 1. - 0.09 * slack * g * g;
        mid + V((p - 0.5 + x * pull) * w, y, (q - 0.5 + z * pull) * d)
    };
    k.loft(film, (26, 24), (3, 3), 0.0015, &shape);
    // A hem with eyes of brass, and four cords to the beams.
    k.b.fine = true;
    let corners = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)];
    for (i, (s, t)) in corners.into_iter().enumerate() {
        let c = shape(s, t);
        let away = V((s - 0.5) * 0.9, LOW + 0.1 - c.1, (t - 0.5) * (0.5 + 0.3 * i as f32));
        k.pin(c, c + away, 0.003, plain(0x24507e, 0.9));
        k.hoop(shape(s * 0.96 + 0.02, t * 0.96 + 0.02) - Y * 0.003, (X, Z), 0.014, 0.004, metal(0x9a7d3c, 0.4));
        let (e, f) = corners[(i + 1) % 4];
        let rim: Vec<V> = (0..=8).map(|j| j as f32 / 8.).map(|j| shape(s + (e - s) * j, t + (f - t) * j)).collect();
        k.hose(&rim, 0.005, plain(0x7d867f, 0.3));
    }
    k.b.fine = false;
    let low = shape(p, q);
    k.drum(low + Y * 0.02, low - Y * 0.07, (0.055, 0.016), plain(0x24507e, 0.5), 12);
    k.cuff(low - Y * 0.055, low - Y * 0.075, 0.021, BRUSHED);
    k.hose(&[low - Y * 0.05, low - V(-0.01, 0.5, 0.02), low - V(0.05, 1.3, -0.04), V(tub.0 - 0.10, tub.1 + 0.62, tub.2 + 0.10), V(tub.0 - 0.02, tub.1 + 0.30, tub.2 + 0.02), tub], 0.0125, plain(0x77898a, 0.15));
}

/// Is there a floor above this point that rests on beams?
fn carried(l: &Level, x: f32, z: f32) -> bool {
    l.w.iter().any(|s| (s.p.1 - s.h.1 - TOP).abs() < 0.02 && s.h.1 < 0.3 && (x - s.p.0).abs() < s.h.0 && (z - s.p.2).abs() < s.h.2)
}
/// Every beam of the storey, by the two ends of its upper side. They stop where the stairs, the
/// lift and the hole in the middle are.
fn beams(l: &Level) -> Vec<(V, V)> {
    const STEP: f32 = 0.1;
    let mut out = Vec::new();
    let mut row = |from: V, way: V, long: f32| {
        let side = cross(Y, way) * 0.1;
        let mut start = None;
        for i in 0..=(long / STEP) as i32 + 1 {
            let p = from + way * (i as f32 * STEP);
            let good = i as f32 * STEP <= long && [-1., 1.].iter().all(|s| carried(l, p.0 + side.0 * s, p.2 + side.2 * s));
            match (good, start) {
                (true, None) => start = Some(p),
                (false, Some(a)) => {
                    let z = p - way * STEP;
                    if (z - a).len() > 0.5 {
                        out.push((a, z));
                    }
                    start = None;
                }
                _ => {}
            }
        }
    };
    for i in 0..30 {
        row(V(FIRST + APART * i as f32, TOP, -69.85), Z, 35.7);
    }
    for z in ACROSS {
        row(V(-17.85, TOP, z), X, 35.7);
    }
    out
}

/// A beam between the ends `a` and `z` of its upper side: how wide it is below and above, and
/// how deep. It is wider above, or it would never have come out of its mould, and its lower
/// edges are cut off, because sharp ones break.
fn beam(k: &mut Bench, a: V, z: V, (foot, head, deep): (f32, f32, f32)) {
    const CUT: f32 = 0.018;
    let way = (z - a).unit();
    let side = cross(Y, way);
    let half = [(head * 0.5, 0.), (foot * 0.5, CUT - deep), (foot * 0.5 - CUT, -deep)];
    let line: Vec<V> = half.iter().map(|q| side * -q.0 + Y * q.1).chain(half.iter().rev().map(|q| side * q.0 + Y * q.1)).collect();
    // In parts, because each of them gets the light of the place it is in.
    let parts = ((z - a).len() / 2.4).ceil();
    for i in 0..parts as i32 {
        let at = |t: f32| a.mix(z, (i as f32 + t) / parts);
        for pair in line.windows(2) {
            k.loft(CAST, (1, 1), (1, 1), 0., &|s, t| at(t) + pair[0].mix(pair[1], s));
        }
        let (p, q) = (at(0.) - side * (foot * 0.5) - Y * deep, at(1.) + side * (foot * 0.5));
        k.b.solids_for_light.push(bake::Solid::new(least(p, q), most(p, q), CAST));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_beam_hides_a_sprinkler() {
        let l = level();
        let all = beams(l);
        assert!(all.len() > 30);
        for head in sprinkle::heads().iter().filter(|h| (h.p.1 - TOP).abs() < 0.1) {
            for (a, z) in &all {
                let t = ((head.p - *a).dot((*z - *a).unit()) / (*z - *a).len()).clamp(0., 1.);
                let far = (head.p - a.mix(*z, t)).flat().len();
                assert!(far > 0.18, "{:?} is inside the beam from {a:?} to {z:?}", head.p);
            }
        }
    }
    #[test]
    fn stains_on_the_ceiling_lie_on_something() {
        let wrong = parts::loose(level(), STAINS);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    #[test]
    fn a_whole_ceiling_costs_less_than_one_scanner_and_a_half() {
        // It is in every picture of the storey, so it has to be cheap.
        let mut b = Builder::default();
        build(&mut b, level());
        let far = b.cells.iter().filter(|c| c.0.1 < fittings::FINE - 1);
        let far = far.map(|c| c.1.batch.count() as usize / 2).sum::<usize>();
        assert!((3_000..26_000).contains(&far), "{far}");
    }
    #[test]
    fn beams_stay_clear_of_whoever_crawls_on_a_duct() {
        let l = level();
        let crawls = |s: &&Block| s.kind == Kind::Duct && (s.top() - level::FLOOR[3]) > 1. && s.top() < TOP;
        let highest = l.w.iter().filter(crawls).map(|s| s.top()).fold(0., f32::max);
        // Eyes are 1.06 m above whatever one crouches on.
        assert!(highest > 17. && LOW - highest > 1.06 + 0.15, "{highest}");
    }
}

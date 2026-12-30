//! Things that stand in more than one storey of an office tower: desks, cloth walls, sockets.
//!
//! All of it is built on the bench of carpenter.rs. A function gets a [`Bench`] that already
//! stands in the right place, so it does not know about the level.
use super::*;
use carpenter::{metal, plain, steel, Bench};
use fittings::{skin::*, Builder, Paint};

/// Brushed steel, and the same where nobody wipes it.
pub(super) const STEEL: Paint = steel(0x777c80, 0.55);
pub(super) const DULL: Paint = steel(0x4c5256, 0.75);
/// Black glass and polished plastic.
pub(super) const BLACK: Paint = plain(0x0c0e10, 0.3);
pub(super) const RUBBER: Paint = plain(0x131415, 1.15);

/// Lays a floor on a solid of the level. Its sides and its underside look as usual. Its top is
/// made of pieces of `step` metres, and `paint` says what each corner of a piece looks like:
/// the first place it gets is the middle of the piece, the second one the corner. So tiles
/// differ from each other, and a worn path can still run across them. `seams` are more cuts
/// along x and along z, where one floor ends and another begins.
pub(super) fn laid(b: &mut Builder, s: &Block, step: f32, seams: (&[f32], &[f32]), paint: &dyn Fn(V, V) -> Paint) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let (size, y) = (high - low, high.1);
    b.solids_for_light.push(bake::Solid::new(low, high, paint(s.p, s.p)));
    for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for side in [-1., 1.] {
            if n == Y && side > 0. {
                continue;
            }
            let from = low + n * if side > 0. { size.dot(n) } else { 0. };
            b.face(from, u * size.dot(u), v * size.dot(v), n * side, &|shade, at| fittings::structure(s.kind, n * side, at, shade));
        }
    }
    let cuts = |from: f32, to: f32, step: f32, more: &[f32]| {
        let mut out = vec![from, to];
        out.extend(more.iter().copied().filter(|m| *m > from && *m < to));
        out.extend(((from / step).floor() as i32 + 1..).map(|i| i as f32 * step).take_while(|m| *m < to));
        out.sort_by(f32::total_cmp);
        out.dedup_by(|a, b| *a - *b < 0.004);
        out
    };
    // The pieces of three by three metres share one rectangle of the lightmap.
    const FIELD: f32 = 3.;
    for x in cuts(low.0, high.0, FIELD, &[]).windows(2) {
        for z in cuts(low.2, high.2, FIELD, &[]).windows(2) {
            let (at, end) = (V(x[0], y, z[0]), V(x[1], y, z[1]));
            let mid = (at + end) * 0.5;
            let shade = fittings::shelter(mid + Y * 0.3);
            let cell = b.cell(mid + Y * 0.01, at, end);
            let batch = &mut cell.batch;
            let first = batch.count();
            batch.normal(0., 1., 0.);
            for a in cuts(x[0], x[1], step, seams.0).windows(2) {
                for c in cuts(z[0], z[1], step, seams.1).windows(2) {
                    let middle = V((a[0] + a[1]) * 0.5, y, (c[0] + c[1]) * 0.5);
                    for corner in [V(a[0], y, c[0]), V(a[0], y, c[1]), V(a[1], y, c[1]), V(a[1], y, c[0])] {
                        let Paint(skin, tint, gloss) = paint(middle, corner);
                        batch.tex(skin, shade, 0.);
                        batch.color(tint, gloss);
                        batch.vertex(corner);
                    }
                }
            }
            let (u, v) = (V(0., 0., end.2 - at.2), V(end.0 - at.0, 0., 0.));
            let shape = bake::Shape::Flat { p: at, u, v, n: Y, step: bake::spacing(shade) };
            let count = batch.count() - first;
            cell.patches.push(bake::Patch { first, count, shape });
        }
    }
}
/// How far a place on the floor lies on one of these ways: 1 in the middle, 0 at `wide` metres.
pub(super) fn trodden(ways: &[(V, V)], wide: f32, p: V) -> f32 {
    let far = ways.iter().map(|(a, z)| {
        let way = *z - *a;
        let t = ((p - *a).flat().dot(way) / way.dot(way)).clamp(0., 1.);
        (p - *a - way * t).flat().len()
    });
    (1. - far.fold(99., f32::min) / wide).max(0.)
}
/// A colour between two others.
pub(super) fn between(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| ((a >> s & 255) as f32 * (1. - t) + (b >> s & 255) as f32 * t) as u32;
    f(16) << 16 | f(8) << 8 | f(0)
}

/// A desk on steel legs. The front, where somebody sits, is `v` > 0. `drawers` says at which
/// ends there are some: bit 0 on the left, bit 1 on the right.
pub(super) fn desk(k: &mut Bench, size: V, top: Paint, drawers: u32) {
    let V(long, tall, deep) = size;
    let frame = metal(0x2b2f33, 0.75);
    k.board(V(0., tall - 0.014, 0.), V(long, 0.028, deep), 0.004, top);
    for e in [-1., 1.] {
        let u = e * (long * 0.5 - 0.05);
        for v in [-1., 1.] {
            k.board(V(u, (tall - 0.03) * 0.5, v * (deep * 0.5 - 0.06)), V(0.045, tall - 0.03, 0.045), 0.005, frame);
            k.drum(V(u, 0., v * (deep * 0.5 - 0.06)), V(u, 0.012, v * (deep * 0.5 - 0.06)), (0.026, 0.02), RUBBER, 12);
        }
        k.board(V(u, 0.1, 0.), V(0.03, 0.04, deep - 0.16), 0.004, frame);
        k.board(V(u, tall - 0.05, 0.), V(0.04, 0.04, deep - 0.14), 0.004, frame);
        if drawers >> (e > 0.) as u32 & 1 == 1 {
            let u = e * (long * 0.5 - 0.31);
            k.board(V(u, tall * 0.5 - 0.02, -0.01), V(0.42, tall - 0.12, deep - 0.12), 0.004, metal(0x3b4145, 0.8));
            for i in 0..3 {
                let h = 0.17 + i as f32 * 0.2;
                let out = if k.dice(i + 4) > 0.8 { 0.07 } else { 0. };
                k.board(V(u, h, deep * 0.5 - 0.064 + out), V(0.41, 0.192, 0.016), 0.003, metal(0x444b50, 0.75));
                k.board(V(u, h + 0.05, deep * 0.5 - 0.048 + out), V(0.12, 0.014, 0.014), 0.004, DULL);
            }
        }
    }
    // A sheet against looks from the front, and a tray below it for the cables.
    k.board(V(0., tall - 0.23, -deep * 0.5 + 0.06), V(long - 0.14, 0.36, 0.012), 0.002, frame);
    k.board(V(0., tall - 0.09, -deep * 0.5 + 0.16), V(long * 0.6, 0.05, 0.12), 0.004, frame);
    k.cable(V(long * 0.2, tall - 0.08, -deep * 0.5 + 0.2), V(long * 0.36, 0.012, -deep * 0.5 + 0.02), 0.12, 0.005, RUBBER);
}

/// A double socket, or two switches, on the wall behind the bench.
pub(super) fn socket(k: &mut Bench, switch: bool) {
    let shell = plain(0x8b877b, 0.7);
    k.board(V(0., 0., 0.006), V(0.15, 0.085, 0.012), 0.003, shell);
    for u in [-0.036, 0.036] {
        if switch {
            let mut t = k.part(V(u, 0., 0.013), 0., if u > 0. { 5. } else { -5. });
            t.board(O, V(0.055, 0.06, 0.008), 0.002, shell);
        } else {
            k.board(V(u, 0., 0.0125), V(0.05, 0.05, 0.002), 0.001, plain(0x5c5950, 0.7));
            for h in [-0.01, 0.01] {
                k.board(V(u + h, 0., 0.0138), V(0.005, 0.012, 0.001), 0.0004, BLACK);
            }
        }
    }
}

/// Cloth that has been on a wall for twenty years.
pub(super) const fn cloth(tint: u32) -> Paint {
    Paint(CARPET, tint, 4.)
}
/// The same paint, a little lighter or darker.
pub(super) fn tone(Paint(skin, c, gloss): Paint, by: f32) -> Paint {
    let f = |s: u32| (((c >> s & 255) as f32 * by) as u32).min(255) << s;
    Paint(skin, f(16) | f(8) | f(0), gloss)
}

/// A wall of cloth between two desks: fields in a steel frame, a channel for cables along the
/// foot, and feet across, or it would fall over.
pub(super) fn partition(k: &mut Bench, long: f32, tall: f32, fabric: Paint, feet: bool) {
    let (deep, frame) = (0.054, metal(0x5b5f60, 0.7));
    let n = (long / 1.25).round().max(1.);
    let wide = long / n;
    for i in 0..=n as i32 {
        let u = (-long * 0.5 + wide * i as f32).clamp(-long * 0.5 + 0.015, long * 0.5 - 0.015);
        k.board(V(u, tall * 0.5 + 0.01, 0.), V(0.03, tall - 0.03, deep), 0.006, frame);
        if feet && (i == 0 || i == n as i32) {
            k.board(V(u, 0.014, 0.), V(0.045, 0.028, 0.4), 0.008, frame);
        }
    }
    k.board(V(0., tall - 0.012, 0.), V(long, 0.024, deep + 0.004), 0.007, frame);
    k.board(V(0., 0.13, 0.), V(long - 0.02, 0.15, deep - 0.002), 0.004, metal(0x33373a, 0.8));
    for i in 0..n as i32 {
        let u = -long * 0.5 + wide * (i as f32 + 0.5);
        for (j, (low, high)) in [(0.21, 0.7), (0.706, tall - 0.026)].into_iter().enumerate() {
            // Some fields have been replaced, by whatever cloth was in stock that year.
            let luck = k.dice(i * 2 + j as i32);
            let cover = if luck > 0.86 { cloth(0x5d4a3c) } else { tone(fabric, 0.9 + 0.16 * luck) };
            k.board(V(u, (low + high) * 0.5, 0.), V(wide - 0.032, high - low, deep - 0.012), 0.008, cover);
        }
        // Sockets in the channel, on both sides.
        for (s, yaw) in [(1., 0.), (-1., 180.)] {
            let mut t = k.part(V(u + 0.2 * s, 0.13, s * (deep * 0.5 - 0.001)), yaw, 0.);
            socket(&mut t, false);
        }
    }
}

/// Upright filing cabinets side by side. `open` names a drawer that stands open: which
/// cabinet, which drawer from below, and how far.
pub(super) fn files(k: &mut Bench, (long, tall, deep): (f32, f32, f32), drawers: i32, tints: &[u32], open: &[(i32, i32, f32)]) {
    let n = (long / if drawers > 3 { 0.47 } else { 0.9 }).round().max(1.);
    let wide = long / n;
    let each = (tall - 0.09) / drawers as f32;
    for i in 0..n as i32 {
        let u = wide * (i as f32 - (n - 1.) * 0.5);
        let shell = metal(tints[i as usize % tints.len()], 0.85);
        k.board(V(u, 0.03, -0.012), V(wide - 0.05, 0.06, deep - 0.07), 0.002, BLACK);
        k.board(V(u, 0.05 + (tall - 0.05) * 0.5, -0.011), V(wide - 0.005, tall - 0.05, deep - 0.022), 0.005, shell);
        // The lock, for all drawers together.
        k.drum(V(u + wide * 0.5 - 0.045, tall - 0.03, deep * 0.5 - 0.024), V(u + wide * 0.5 - 0.045, tall - 0.03, deep * 0.5 - 0.014), (0.009, 0.008), DULL, 10);
        for j in 0..drawers {
            let luck = k.dice(i * 9 + j);
            let out = open.iter().find(|o| (o.0, o.1) == (i, j)).map_or(if luck > 0.88 { 0.018 } else { 0. }, |o| o.2);
            let h = 0.06 + each * (j as f32 + 0.5);
            let v = deep * 0.5 - 0.01 + out;
            k.board(V(u, h, v), V(wide - 0.034, each - 0.014, 0.02), 0.004, tone(shell, 0.97 + 0.08 * luck));
            // A lip to pull at, a frame with a card in it.
            k.board(V(u, h + each * 0.32, v + 0.013), V(0.13, 0.012, 0.016), 0.004, DULL);
            k.board(V(u, h + each * 0.32 - 0.013, v + 0.0098), V(0.12, 0.016, 0.002), 0.001, BLACK);
            k.board(V(u, h + each * 0.06, v + 0.0105), V(0.088, 0.05, 0.003), 0.001, DULL);
            k.board(V(u, h + each * 0.06, v + 0.0125), V(0.076, 0.038, 0.0014), 0.0005, plain(0x9a927c, 1.));
            k.board(V(u - 0.006, h + each * 0.06, v + 0.0135), V(0.04 + 0.02 * luck, 0.007, 0.0008), 0.0003, plain(0x24262c, 1.));
            if out > 0.1 {
                // Folders hang in it one behind the other, with their tabs up.
                let (high, inner) = (each * 0.72, wide - 0.07);
                for e in [-1., 1.] {
                    k.board(V(u + e * (inner * 0.5 + 0.004), h - 0.02, v - out * 0.5), V(0.006, high, out), 0.001, tone(shell, 0.8));
                }
                k.board(V(u, h - 0.02 - high * 0.5, v - out * 0.5), V(inner, 0.004, out), 0.001, BLACK);
                let count = (out / 0.026) as i32;
                for f in 0..count {
                    let r = k.dice(f * 3 + 50);
                    let back = v - 0.022 - f as f32 * 0.026;
                    let tint = [0x8a7a56, 0x7d7050, 0x8a7a56, 0x5c6a5a, 0x8c8268][(r * 4.99) as usize];
                    let mut t = k.part(V(u, h - 0.03, back), 0., -4. + 9. * r);
                    t.board(O, V(inner - 0.02, high * (0.86 + 0.12 * r), 0.006), 0.001, plain(tint, 1.1));
                    t.board(V(-inner * 0.35 + inner * 0.7 * (f % 5) as f32 / 4., high * 0.5 + 0.012, 0.), V(0.06, 0.02, 0.003), 0.001, plain(0xa39c86, 1.));
                }
            }
        }
    }
}

/// Panels in front of a raw wall between two heights, about 1.2 metres wide each, with steel
/// strips over the joints. Here and there one was replaced by whatever was at hand.
pub(super) fn panels(k: &mut Bench, (from, to): (f32, f32), (low, high): (f32, f32), paint: Paint, thick: f32) {
    let n = ((to - from) / 1.2).round().max(1.);
    let wide = (to - from) / n;
    let (mid, tall) = ((low + high) * 0.5, high - low);
    for i in 0..n as i32 {
        let u = from + wide * (i as f32 + 0.5);
        let luck = k.dice(i * 3 + (mid * 40.) as i32);
        if luck > 0.92 && tall > 1. && wide > 0.9 {
            // Raw plasterboard, screwed on after some leak and never painted.
            let raw = plain(0x7d7a70, 1.3);
            k.board(V(u, mid, thick * 0.3), V(wide - 0.012, tall - 0.012, thick * 0.6), 0.002, raw);
            for (e, h) in (0..12).map(|i| ([-0.44, 0., 0.44][i % 3], (i / 3) as f32 / 3. - 0.5)) {
                k.board(V(u + wide * e, mid + h * (tall - 0.12), thick * 0.6), V(0.03, 0.026, 0.0012), 0.0005, tone(raw, 1.16));
            }
            k.board(V(u + 0.1, mid, thick * 0.6), V(0.09, tall - 0.012, 0.001), 0.0004, tone(raw, 1.22));
            continue;
        }
        k.board(V(u, mid, thick * 0.5), V(wide - 0.007, tall - 0.005, thick), 0.003, tone(paint, 0.92 + 0.14 * luck));
    }
    for i in 0..=n as i32 {
        k.board(V(from + wide * i as f32, mid, thick), V(0.02, tall, 0.008), 0.003, DULL);
    }
}

/// Plastic channel along a wall for power and data, with sockets every now and then.
pub(super) fn trunking(k: &mut Bench, from: f32, to: f32, h: f32) {
    let shell = plain(0x7f7b6e, 0.8);
    let mid = (from + to) * 0.5;
    k.board(V(mid, h, 0.03), V(to - from, 0.12, 0.06), 0.004, shell);
    for e in [-0.026, 0.026] {
        k.board(V(mid, h + e, 0.0602), V(to - from, 0.0025, 0.001), 0.0004, BLACK);
    }
    let n = ((to - from) / 1.6).round().max(1.);
    for i in 0..n as i32 {
        let u = from + (to - from) * (i as f32 + 0.5) / n;
        k.board(V(u + 0.55, h, 0.0302), V(0.012, 0.123, 0.062), 0.003, tone(shell, 0.9));
        let mut t = k.part(V(u, h, 0.06), 0., 0.);
        socket(&mut t, false);
        // Something is plugged in, and hangs.
        if k.dice(i + 9) > 0.45 {
            k.board(V(u + 0.036, h, 0.088), V(0.03, 0.036, 0.03), 0.006, BLACK);
            k.cable(V(u + 0.036, h - 0.01, 0.1), V(u + 0.12 + 0.2 * k.dice(i), 0.012, 0.12), 0.04, 0.0045, RUBBER);
        }
    }
}

/// Upright blinds in a window: a rail at height `top`, strips of stiff cloth `tall` metres
/// long. Most are pushed to one side (`side`). The others hang as somebody left them: turned,
/// askew, or gone.
pub(super) fn louvres(k: &mut Bench, wide: f32, top: f32, tall: f32, side: f32) {
    let paint = plain(0x857f6c, 1.1);
    k.board(V(0., top + 0.02, 0.), V(wide, 0.04, 0.05), 0.004, plain(0x8f8b7e, 0.8));
    let n = (wide / 0.085) as i32;
    let pushed = (n as f32 * 0.42) as i32;
    let edge = wide * 0.5 - 0.04;
    for i in 0..n {
        let luck = k.dice(i * 5 + 3);
        let (u, turn) = if i < pushed {
            (edge - i as f32 * 0.021, 84. + 10. * luck)
        } else if luck > 0.6 {
            continue;
        } else {
            let t = (i - pushed) as f32 / (n - pushed) as f32;
            (edge - pushed as f32 * 0.021 - 0.06 - t * (wide - 0.16 - pushed as f32 * 0.021), 62. + 50. * luck)
        };
        // One in ten has jumped out of its hook and hangs by a corner.
        let askew = if i > pushed && k.dice(i + 400) > 0.88 { 3.5 } else { 0. };
        let paint = tone(paint, 0.86 + 0.2 * k.dice(i + 90));
        let mut t = k.part(V(side * u, top, 0.), turn, 0.);
        let lean = V((askew as f32).to_radians().tan() * tall, 0., 0.);
        let len = tall - 0.004 * (i % 3) as f32;
        for (a, z) in [(-0.0445, 0.), (0., 0.0445)] {
            let bend = |u: f32| if u == 0. { 0.005 } else { -0.003 };
            let foot = V(a, -len, bend(a)) + lean;
            t.sheet(foot, V(z - a, 0., bend(z) - bend(a)), V(0., len, 0.) - lean, paint);
        }
    }
}

/// The long low heater below a window, warm air from a slot on top.
pub(super) fn convector(k: &mut Bench, long: f32) {
    let shell = metal(0x5f605a, 0.85);
    k.board(V(0., 0.25, 0.075), V(long, 0.32, 0.14), 0.008, shell);
    k.board(V(0., 0.05, 0.06), V(long - 0.1, 0.08, 0.09), 0.003, BLACK);
    k.board(V(0., 0.4105, 0.078), V(long - 0.08, 0.002, 0.09), 0.0005, BLACK);
    for i in 0..5 {
        k.board(V(0., 0.413, 0.042 + i as f32 * 0.018), V(long - 0.08, 0.004, 0.006), 0.001, DULL);
    }
    let n = (long / 1.1).round();
    for i in 1..n as i32 {
        k.board(V(-long * 0.5 + long * i as f32 / n, 0.25, 0.1452), V(0.003, 0.315, 0.001), 0.0003, BLACK);
    }
    k.drum(V(long * 0.5, 0.2, 0.07), V(long * 0.5 + 0.05, 0.2, 0.07), (0.022, 0.019), plain(0x8d8a80, 0.7), 12);
}

/// Water for everybody: a bottle upside down on a plastic box. It is still half full.
pub(super) fn dispenser(k: &mut Bench) {
    let shell = plain(0x83827a, 0.6);
    k.board(V(0., 0.48, 0.), V(0.31, 0.94, 0.31), 0.02, shell);
    k.board(V(0., 0.02, 0.), V(0.28, 0.04, 0.28), 0.004, BLACK);
    k.board(V(0., 0.74, 0.152), V(0.24, 0.25, 0.012), 0.006, plain(0x1b1e21, 0.6));
    k.board(V(0., 0.628, 0.19), V(0.22, 0.018, 0.09), 0.005, plain(0x1b1e21, 0.7));
    for (u, c) in [(-0.055, 0x6e1f1c), (0.055, 0x23405c)] {
        k.board(V(u, 0.8, 0.178), V(0.03, 0.045, 0.045), 0.008, BLACK);
        k.board(V(u, 0.832, 0.19), V(0.026, 0.012, 0.05), 0.005, plain(c, 0.5));
        k.drum(V(u, 0.745, 0.19), V(u, 0.78, 0.19), (0.008, 0.01), BLACK, 10);
    }
    k.lathe(V(0., 0.95, 0.), &[(0.12, 0.), (0.125, 0.025), (0.09, 0.045), (0.05, 0.05)], shell, 24);
    let water = plain(0x27414c, 0.18);
    k.lathe(V(0., 1., 0.), &[(0.045, 0.), (0.05, 0.03), (0.125, 0.09), (0.135, 0.12), (0.13, 0.15), (0.135, 0.18), (0.135, 0.235)], water, 28);
    // Above the water the bottle is empty, and lighter.
    k.lathe(V(0., 1.235, 0.), &[(0.135, 0.), (0.13, 0.03), (0.135, 0.06), (0.135, 0.1), (0.115, 0.135), (0., 0.142)], plain(0x55676c, 0.2), 28);
    // Paper cups in a tube, one on the floor.
    k.drum(V(0.185, 0.42, 0.06), V(0.185, 0.9, 0.06), (0.038, 0.038), plain(0x4a5256, 0.4), 16);
    k.drum(V(0.185, 0.36, 0.06), V(0.185, 0.43, 0.06), (0.026, 0.036), plain(0x9c988c, 0.9), 14);
    k.drum(V(-0.05, 0.03, 0.33), V(0.02, 0.034, 0.36), (0.026, 0.035), plain(0x9c988c, 0.9), 14);
}

/// What one tile of a suspended ceiling has become.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tile {
    Whole,
    /// Water came through, and dried.
    Stained,
    /// One edge has dropped out of the grid.
    Loose,
    Gone,
}

/// The side of a tile, and of the grid it lies in.
pub(super) const TILE: f32 = 0.6;

/// A suspended ceiling: light tiles in a grid of thin steel, `y` high. `fate` says what has
/// become of the tile with its middle at a point.
pub(super) fn ceiling(b: &mut Builder, (x0, x1): (f32, f32), (z0, z1): (f32, f32), y: f32, fate: &dyn Fn(V) -> Tile) {
    // Five by five tiles share one rectangle of the lightmap.
    const FIELD: f32 = TILE * 5.;
    let (tile, steel) = (0xc2bca9, 0x5f5e58);
    let mix = |a: u32, b: u32, t: f32| {
        let f = |s: u32| ((a >> s & 255) as f32 * (1. - t) + (b >> s & 255) as f32 * t) as u32;
        f(16) << 16 | f(8) << 8 | f(0)
    };
    let mut at = V(x0, y, z0);
    while at.2 < z1 - 0.05 {
        while at.0 < x1 - 0.05 {
            let size = V((x1 - at.0).min(FIELD), 0., (z1 - at.2).min(FIELD));
            let mid = at + size * 0.5;
            let shade = fittings::shelter(mid - Y * 0.3);
            let cell = b.cell(mid, at - Y * 0.2, at + size);
            let batch = &mut cell.batch;
            let first = batch.count();
            batch.normal(0., -1., 0.);
            let (nx, nz) = ((size.0 / TILE).ceil() as i32, (size.2 / TILE).ceil() as i32);
            for i in 0..nx {
                for j in 0..nz {
                    let p = at + V(i as f32 * TILE, 0., j as f32 * TILE);
                    let q = V((p.0 + TILE).min(x1), y, (p.2 + TILE).min(z1));
                    let c = (p + q) * 0.5;
                    let luck = chance((c.0 * 37. + c.2 * 91.).abs() as u32 * 7 + 5);
                    let base = mix(tile, 0x8a836d, luck * 0.6);
                    batch.tex(PLASTER, shade, 0.);
                    match fate(c) {
                        Tile::Gone => {}
                        Tile::Stained => {
                            // The stain has a dark rim where the water stopped.
                            const N: i32 = 6;
                            let heart = V(p.0 + TILE * (0.3 + 0.4 * luck), 0., p.2 + TILE * 0.45);
                            let paint = |q: V| {
                                let d = (q - heart).flat();
                                let r = d.len() / TILE + 0.05 * (d.0 * 23.).sin() + 0.04 * (d.2 * 31.).cos();
                                let t = if r < 0.42 { 0.35 + r } else { (1. - (r - 0.42) * 7.).max(0.) * 0.9 };
                                mix(base, 0x3d2c17, t)
                            };
                            let s = (q - p) * (1. / N as f32);
                            for a in 0..N {
                                for e in 0..N {
                                    for (u, v) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                                        let o = p + V((a + u) as f32 * s.0, 0., (e + v) as f32 * s.2);
                                        batch.color(paint(o), 4.1);
                                        batch.vertex(o);
                                    }
                                }
                            }
                        }
                        what => {
                            // Nobody lays them quite flat.
                            let drop = if what == Tile::Loose { 0.16 } else { 0.006 * luck };
                            batch.color(base, 4.1);
                            batch.quad(p - Y * drop, V(q.0 - p.0, 0., 0.), V(0., drop, q.2 - p.2));
                            if what == Tile::Loose {
                                // Its edge, white where it broke.
                                batch.color(0x8c8878, 4.1);
                                batch.quad(p - Y * drop, V(q.0 - p.0, 0., 0.), V(0., 0.018, 0.));
                            }
                        }
                    }
                }
            }
            batch.tex(PLATE, shade, 0.);
            batch.color(steel, 3.9);
            for i in 0..=nx {
                let x = (at.0 + i as f32 * TILE).min(x1);
                batch.quad(V(x - 0.012, y - 0.007, at.2), V(0.024, 0., 0.), V(0., 0., size.2));
            }
            for j in 0..=nz {
                let z = (at.2 + j as f32 * TILE).min(z1);
                batch.quad(V(at.0, y - 0.0075, z - 0.012), V(size.0, 0., 0.), V(0., 0., 0.024));
            }
            let count = batch.count() - first;
            let shape = bake::Shape::Flat { p: at, u: V(size.0, 0., 0.), v: V(0., 0., size.2), n: Y * -1., step: bake::spacing(shade) };
            cell.patches.push(bake::Patch { first, count, shape });
            at.0 += FIELD;
        }
        at = V(x0, y, at.2 + FIELD);
    }
}

/// An outlet for air in the place of a tile: frames one inside the other, black with dust.
pub(super) fn diffuser(k: &mut Bench) {
    let sheet = metal(0x6d6c64, 0.85);
    for i in 0..4 {
        let (r, h) = (0.28 - 0.07 * i as f32, -0.012 + 0.006 * i as f32);
        for (u, v, wide, deep) in [(0., r, r * 2., 0.022), (0., -r, r * 2., 0.022), (r, 0., 0.022, r * 2.), (-r, 0., 0.022, r * 2.)] {
            k.board(V(u, h, v), V(wide + 0.02, 0.01, deep), 0.003, sheet);
        }
    }
    k.board(V(0., 0.016, 0.), V(0.58, 0.004, 0.58), 0.001, BLACK);
}

/// An office copier, white once: drawers for paper, a dark slot where the copies come out, the
/// scanner with its feeder on top, a tower that staples on its right.
pub(super) fn copier(k: &mut Bench) {
    let (shell, gray) = (plain(0x77756a, 0.75), plain(0x35393c, 0.7));
    let side = k.dice(1);
    // Every other one has given up. Somebody has opened it, found nothing and left it like that.
    let stuck = k.dice(2) > 0.5;
    for (u, v) in [(-0.36, -0.26), (0.26, -0.26), (-0.36, 0.24), (0.26, 0.24)] {
        k.drum(V(u - 0.012, 0.022, v), V(u + 0.012, 0.022, v), (0.022, 0.022), RUBBER, 12);
    }
    k.board(V(-0.05, 0.33, -0.02), V(0.735, 0.575, 0.6), 0.008, shell);
    // Four drawers. The lowest was never pushed in to the end again.
    for (i, (h, tall)) in [(0.12, 0.13), (0.255, 0.13), (0.39, 0.13), (0.535, 0.145)].into_iter().enumerate() {
        if i == 3 && stuck {
            jammed(k, h, tall, tone(shell, 1.04));
            continue;
        }
        let out = if i == 0 { 0.012 + 0.05 * side } else { 0. };
        k.board(V(-0.05, h, 0.29 + out), V(0.7, tall - 0.007, 0.03), 0.006, tone(shell, 1.04));
        k.board(V(-0.05, h + tall * 0.22, 0.3055 + out), V(0.2, 0.026, 0.002), 0.001, BLACK);
        k.board(V(-0.05, h + tall * 0.34, 0.309 + out), V(0.21, 0.01, 0.012), 0.004, tone(shell, 1.04));
        k.board(V(0.22, h, 0.3056 + out), V(0.05, 0.028, 0.0012), 0.0004, plain(0xa39d8a, 1.));
        k.board(V(0.263, h, 0.3056 + out), V(0.008, 0.05, 0.0012), 0.0004, gray);
    }
    // The slot: walls around a dark hole, a few copies nobody came for.
    k.board(V(-0.05, 0.745, -0.25), V(0.73, 0.26, 0.14), 0.004, gray);
    k.board(V(-0.395, 0.745, 0.02), V(0.045, 0.26, 0.55), 0.008, shell);
    k.board(V(0.285, 0.745, 0.02), V(0.065, 0.26, 0.55), 0.008, shell);
    k.board(V(-0.06, 0.632, 0.04), V(0.62, 0.012, 0.5), 0.003, gray);
    for i in 0..5 {
        let yaw = 9. * (k.dice(i + 20) - 0.5);
        let at = V(-0.1 + 0.02 * k.dice(i), 0.641 + i as f32 * 0.0022, 0.05 + 0.05 * k.dice(i + 9));
        k.part(at, yaw, 0.).board(O, V(0.297, 0.0016, 0.21), 0.0005, plain(0xa39f92, 1.));
    }
    // Scanner, feeder with its own little tray, hinges.
    k.board(V(-0.05, 0.915, -0.01), V(0.755, 0.085, 0.64), 0.012, shell);
    k.board(V(-0.05, 0.962, -0.03), V(0.72, 0.012, 0.56), 0.003, gray);
    if stuck {
        // The glass one lays things on, and the white cloth that presses them flat.
        k.board(V(-0.05, 0.9685, -0.03), V(0.5, 0.002, 0.34), 0.0006, BLACK);
        k.board(V(-0.05, 0.9695, -0.215), V(0.5, 0.003, 0.03), 0.001, plain(0x8d8a7e, 0.9));
    }
    let mut lid = k.part(V(-0.05, 0.968, -0.31), 0., if stuck { 52. } else if side > 0.5 { 3. } else { 0. });
    if stuck {
        lid.board(V(0., 0.002, 0.28), V(0.52, 0.006, 0.36), 0.002, plain(0x99958a, 1.));
    }
    lid.board(V(0., 0.03, 0.29), V(0.72, 0.05, 0.55), 0.014, shell);
    lid.board(V(-0.19, 0.085, 0.27), V(0.32, 0.07, 0.46), 0.022, shell);
    lid.board(V(-0.19, 0.1, 0.505), V(0.28, 0.03, 0.004), 0.001, gray);
    lid.board(V(0.15, 0.097, 0.27), V(0.3, 0.008, 0.34), 0.003, gray);
    lid.board(V(0.1, 0.105, 0.27), V(0.27, 0.006, 0.21), 0.001, plain(0xa39f92, 1.));
    // The panel leans towards whoever is waiting: a screen, keys, the green one.
    let mut t = k.part(V(-0.05, 0.93, 0.33), 0., 32.);
    t.board(V(0., 0.01, 0.), V(0.62, 0.15, 0.026), 0.008, gray);
    t.board(V(-0.13, 0.014, 0.0136), V(0.21, 0.105, 0.002), 0.001, Paint(SCREEN, 0x9fb7a8, 1.));
    for i in 0..12 {
        t.board(V(0.05 + (i % 3) as f32 * 0.027, 0.05 - (i / 3) as f32 * 0.025, 0.0145), V(0.02, 0.017, 0.005), 0.002, plain(0x8f8c82, 0.8));
    }
    t.drum(V(0.215, -0.015, 0.012), V(0.215, -0.015, 0.018), (0.02, 0.018), plain(0x2c5c3a, 0.5), 16);
    t.board(V(0.215, 0.045, 0.0135), V(0.012, 0.005, 0.002), 0.0006, Paint(GLOW, 0xff8a2a, 1.));
    // The tower on the right, with two trays and what was stapled last.
    k.board(V(0.46, 0.51, -0.02), V(0.27, 0.86, 0.5), 0.01, gray);
    k.board(V(0.46, 0.946, -0.02), V(0.25, 0.014, 0.46), 0.005, tone(gray, 1.2));
    k.board(V(0.46, 0.3, 0.2315), V(0.22, 0.36, 0.004), 0.0015, tone(gray, 1.15));
    for (i, h) in [0.44, 0.72].into_iter().enumerate() {
        let mut t = k.part(V(0.59, h, -0.02), 90., -72.);
        t.board(V(0., 0.13, 0.), V(0.4, 0.27, 0.012), 0.005, gray);
        for j in 0..3 + i as i32 * 3 {
            let slip = 0.012 * (j as f32 - 2.) * side;
            t.board(V(slip, 0.13 + 0.004 * j as f32, -0.0085 - 0.0022 * j as f32), V(0.297, 0.21, 0.0016), 0.0005, plain(0xa39f92, 1.));
        }
        k.board(V(0.596, h + 0.06, -0.02), V(0.004, 0.05, 0.36), 0.001, BLACK);
    }
    k.cable(V(0.2, 0.2, -0.32), V(0.36, 0.01, -0.45), 0.05, 0.006, RUBBER);
    k.cable(V(0.36, 0.01, -0.45), V(0.7, 0.01, -0.6), 0.002, 0.006, RUBBER);
}

/// The front of a copier that hangs open: four bottles of powder, the rollers behind them, the
/// green lever that never helps, and the sheet it has eaten.
fn jammed(k: &mut Bench, h: f32, tall: f32, cover: Paint) {
    k.board(V(-0.05, h, 0.2815), V(0.69, tall - 0.012, 0.003), 0.001, BLACK);
    for (i, tint) in [0x1b1c1e, 0x6a5a26, 0x5c2c38, 0x2b4a56].into_iter().enumerate() {
        let u = -0.32 + i as f32 * 0.088;
        k.drum(V(u, h + 0.012, 0.283), V(u, h + 0.012, 0.299), (0.037, 0.034), plain(0x24272a, 0.6), 18);
        k.drum(V(u, h + 0.012, 0.299), V(u, h + 0.012, 0.303), (0.022, 0.019), plain(tint, 0.6), 14);
        k.board(V(u, h + 0.012, 0.3045), V(0.03, 0.006, 0.004), 0.0015, plain(tint, 0.6));
    }
    k.board(V(0.1, h + 0.018, 0.29), V(0.13, 0.075, 0.014), 0.004, plain(0x2b2f31, 0.6));
    k.drum(V(0.045, h - 0.045, 0.291), V(0.27, h - 0.045, 0.291), (0.009, 0.009), STEEL, 10);
    k.part(V(0.215, h + 0.012, 0.293), 0., -18.).board(V(0., 0.02, 0.), V(0.022, 0.075, 0.012), 0.005, plain(0x2c5c3a, 0.6));
    // Folded like a fan, with a corner that somebody has torn off.
    for i in 0..5 {
        let (a, b) = (0.283 + 0.011 * i as f32, if i % 2 == 0 { 0.02 } else { -0.016 });
        k.sheet(V(0.03 + 0.004 * i as f32, h - 0.052 - 0.002 * i as f32 - b * 0.5, a), V(0.17, 0.002, 0.004), V(0., b, 0.011), plain(0xa39f92, 1.));
    }
    // The cover hangs from its lower edge.
    let mut t = k.part(V(-0.05, h - tall * 0.5 + 0.004, 0.3), 0., -101.);
    t.board(V(0., tall * 0.5, 0.), V(0.7, tall - 0.007, 0.024), 0.006, cover);
    t.board(V(0., tall * 0.5, -0.013), V(0.62, tall - 0.04, 0.003), 0.001, plain(0x4b4d4b, 0.8));
    t.board(V(0.18, tall * 0.55, -0.0155), V(0.2, tall - 0.08, 0.002), 0.0005, plain(0xa39d8a, 1.));
}

/// The end of a rolling shelf: a steel plate where trolleys hit it, a lock, and the wheel that
/// moves four tonnes of paper with one hand. The card with what is in it is a thing.
pub(super) fn shelf_end(k: &mut Bench, deep: f32) {
    k.board(V(0., 0.35, 0.002), V(deep - 0.03, 0.42, 0.004), 0.0015, DULL);
    k.drum(V(0., 1.08, 0.), V(0., 1.08, 0.07), (0.04, 0.034), DULL, 20);
    let spin = k.dice(3) * 2.;
    for a in 0..3 {
        let (s, c) = (a as f32 * 2.094 + spin).sin_cos();
        k.rod(V(0., 1.08, 0.056), V(c * 0.19, 1.08 + s * 0.19, 0.056), 0.0115, STEEL);
        k.drum(V(c * 0.19, 1.08 + s * 0.19, 0.045), V(c * 0.19, 1.08 + s * 0.19, 0.15), (0.017, 0.021), BLACK, 16);
    }
    k.drum(V(0.16, 1.34, 0.), V(0.16, 1.34, 0.022), (0.016, 0.014), plain(0x6e1f1c, 0.5), 12);
}

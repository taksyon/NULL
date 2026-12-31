//! Draws the shock waves of shock.rs: the front of an Impulse, the fire and smoke
//! of an explosion, and the dust both of them push along the ground. With the full
//! picture quality the front of an Impulse is bent space instead: gravity.glsl.
use super::*;
use fittings::skin;
use plumes::Puff;
use shock::{swell, Blow, Wave, BOOM, PULSE, PUSH};

/// Runs fast at first and slows down: 0 at the start, 1 at the end.
fn ease(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}
/// Two directions square to `d` and to each other.
fn sides(d: V) -> (V, V) {
    let u = armor::cross(d, if d.1.abs() > 0.9 { X } else { Y }).unit();
    (u, armor::cross(u, d))
}
/// How far an Impulse has come after `age` seconds, in metres.
fn way(w: &Wave) -> f32 {
    let t = ease(w.age / 0.42);
    8.5 * if w.kind == Blow::Pull { 1. - t } else { t }
}

/// A band of soft light bent around a circle: middle, two directions, radius, width.
/// It is broken up into pieces that jump about whenever `torn` changes, which is what
/// an Impulse does to the air.
fn ring(b: &mut Batch, eye: V, mid: V, (u, v): (V, V), r: f32, wide: f32, color: u32, alpha: f32, torn: f32) {
    const N: usize = 48;
    b.tex(skin::FLARE, 3., 0.);
    let dir = |i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / N as f32).sin_cos();
        u * c + v * s
    };
    // The band turns its flat side to the eye. Neighbours share their edges.
    let edge = |i: usize| {
        let along = armor::cross(armor::cross(u, v), dir(i));
        armor::cross(along, (mid + dir(i) * r - eye).unit()).unit() * wide
    };
    let seed = (torn * 97.) as i32;
    for i in 0..N {
        // Pieces of three segments each are there or not, and out of line.
        let part = (i / 3) as i32 * 13 + seed * 31;
        if rand(part) < 0.42 {
            continue;
        }
        let fade = 0.35 + 0.9 * rand(part + 5);
        let out = r * (0.94 + 0.12 * rand(part + 7));
        // Thin right in front of the eye.
        let near = ((mid + dir(i) * out - eye).len() - 0.7) / 3.2;
        b.color(color, alpha * fade * near.clamp(0., 1.));
        for (k, side) in [(i, -1.), (i + 1, -1.), (i + 1, 1.), (i, 1.)] {
            b.normal(0., side, 0.);
            b.vertex(mid + dir(k) * out + edge(k) * side);
        }
    }
}

thread_local!(static BENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Tell this file whether lens.frag will bend the finished picture (gravity.glsl).
/// Without it, Impulse is made of rings and streaks in the air.
pub(super) fn bent(yes: bool) {
    BENT.set(yes);
}

/// Everything that shines.
pub(super) fn draw(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    for w in &g.waves {
        if camera.away(w.p) > 80. || !camera.sees(w.p + w.d * 4., 9.) {
            continue;
        }
        match w.kind {
            Blow::Fire => {
                fireball(w, g.clock, camera, b);
                continue;
            }
            Blow::Pulse => {
                sparks(g, w, camera, b);
                continue;
            }
            Blow::Thud => continue,
            Blow::Push | Blow::Pull => {}
        }
        if BENT.get() {
            continue;
        }
        // The front of the wave is a piece of a sphere: rings one inside another,
        // the outer ones a little behind.
        let t = w.age / 0.42;
        if t >= 1. {
            continue;
        }
        let (far, axes) = (way(w), sides(w.d));
        // Every thirtieth of a second it is torn differently.
        // With LIGHTNING / SOFT it stays as it is.
        let torn = if lamps::calm() { 1. } else { 1. + (w.age * 30.).floor() };
        for (n, (angle, share)) in [(0.20f32, 0.45), (0.38, 0.7), (0.60, 1.)].into_iter().enumerate() {
            let (s, c) = angle.sin_cos();
            // Not on top of the eye that sent it.
            let near = ((far - 0.8) / 1.5).clamp(0., 1.);
            let alpha = 0.34 * share * (1. - t).powf(1.6) * near;
            let (mid, r) = (w.p + w.d * (far * c), far * s);
            ring(b, camera.eye, mid, axes, r, 0.04 + 0.030 * far, 0x4fe9e0, alpha, torn + n as f32 * 0.37);
            ring(b, camera.eye, mid, axes, r, 0.008 + 0.0026 * far, 0xc8fffa, alpha * 1.9, torn + n as f32 * 0.37);
        }
        // The bright edge of the ball itself, a whole circle that faces the eye.
        let mid = w.p + w.d * far;
        let round = sides((mid - camera.eye).unit());
        let near = ((far - 0.8) / 1.5).clamp(0., 1.) * (1. - t).powf(0.7);
        let r = 0.25 + 0.6 * ease(w.age / 0.3);
        const PARTS: usize = 40;
        let edge = |i: usize| {
            let (s, c) = (i as f32 * std::f32::consts::TAU / PARTS as f32).sin_cos();
            mid + (round.0 * c + round.1 * s) * r
        };
        for i in 0..PARTS {
            for (wide, color, alpha) in [(0.06 + 0.012 * far, 0x2fa8a4, 0.5), (0.010 + 0.003 * far, 0xe8fffc, 1.3)] {
                // streak() draws a little too long. Here that would show as beads.
                let (from, to) = (edge(i), edge(i + 1));
                let less = (to - from).unit() * (wide * 0.3).min((to - from).len() * 0.45);
                streak(b, camera.eye, from + less, to - less, wide, color, alpha * near);
            }
        }
        // Streaks around the line of the aim, drawn out by the speed.
        for i in 0..22 {
            let r = |j: i32| rand(i * 23 + j + (w.p.0 * 31.) as i32);
            let (s, c) = (r(0) * std::f32::consts::TAU).sin_cos();
            let out = (axes.0 * c + axes.1 * s) * (0.25 + 0.42 * r(1));
            let (head, tail) = (far * (0.75 + 0.3 * r(2)), far * (0.35 + 0.3 * r(3)));
            let at = |x: f32| w.p + w.d * x + out * x.max(0.4);
            let near = ((tail - 0.6) / 1.2).clamp(0., 1.);
            let color = [0x4fe9e0, 0xc8fffa, 0xff5fc0][i as usize % 3];
            streak(b, camera.eye, at(tail), at(head), 0.006 + 0.0035 * far, color, 0.55 * (1. - t).powf(1.4) * near);
        }
    }
}

/// One soft picture facing the camera, turned by `turn` radians.
fn sprite(b: &mut Batch, camera: &hall::Camera, at: V, size: f32, turn: f32, form: f32, color: u32, alpha: f32) {
    b.tex(skin::FLARE, form, 0.);
    b.color(color, alpha);
    let up = armor::cross(camera.right, camera.forward);
    let (s, c) = turn.sin_cos();
    for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        b.normal(x, y, 0.);
        b.vertex(at + camera.right * ((x * c - y * s) * size) + up * ((x * s + y * c) * size));
    }
}

/// Half a second of fire, white in the middle at first. With LIGHTNING / SOFT the white is
/// missing, and the glow around it comes and goes instead of starting at its brightest.
fn fireball(w: &Wave, clock: f32, camera: &hall::Camera, b: &mut Batch) {
    let (t, calm) = (w.age, lamps::calm());
    if calm {
        sprite(b, camera, w.p, 4., 0., 3., 0xc86a30, 0.16 * swell(t / 0.6));
    } else if t < 0.18 {
        let a = 1. - t / 0.18;
        sprite(b, camera, w.p, 5.2, 0., 3., 0xffb066, 0.50 * a);
        sprite(b, camera, w.p, 2.0, 0., 3., 0xfff2d8, 1.1 * a);
    }
    for i in 0..34 {
        let r = |j: i32| rand(i * 17 + j + (w.p.0 * 31.) as i32) - 0.5;
        let life = t / (0.34 + 0.36 * (r(0) + 0.5));
        if life >= 1. {
            continue;
        }
        let out = V(r(1), r(2) * 0.8 + 0.22, r(3)).unit() * (1.9 * ease(life) * (0.35 + 0.9 * (r(4) + 0.5)));
        let at = w.p + out + Y * (0.9 * life * life);
        let size = 0.34 + 0.50 * ease(life);
        let color = if life < 0.2 && !calm { 0xffdc9c } else if life < 0.45 { 0xff8a30 } else if life < 0.7 { 0xd8480f } else { 0x7a1c08 };
        // Alive at the edges, like the other fires, and no two the same way up.
        let flicker = if calm { 0.6 * (life / 0.3).min(1.) } else { 0.85 + 0.15 * (clock * 40. + i as f32).sin() };
        let form = if i % 3 == 0 { 3. } else { 2. };
        sprite(b, camera, at, size, r(5) * 6., form, color, 0.42 * (1. - life).powf(0.7) * flicker);
    }
}

/// An electromagnetic pulse: a cold flash, and lightning that feels its way to
/// whatever is near. With LIGHTNING / SOFT there is no flash, and the bolts keep the way they
/// found first while they light up and fade.
fn sparks(g: &Game, w: &Wave, camera: &hall::Camera, b: &mut Batch) {
    let t = w.age / PULSE;
    let calm = lamps::calm();
    let fade = if calm { 0.35 * swell(t) } else { (1. - t).powi(2) };
    if calm {
        sprite(b, camera, w.p, 2., 0., 3., 0x3a70b0, 0.2 * swell(t));
    } else if w.age < 0.14 {
        let a = 1. - w.age / 0.14;
        sprite(b, camera, w.p, 2.6, 0., 3., 0x5aa8ff, 0.8 * a);
        sprite(b, camera, w.p, 0.7, 0., 3., 0xe8f4ff, 1.4 * a);
    }
    // Every twenty-fifth of a second the bolts find new ways.
    let beat = if calm { 0 } else { (w.age * 25.) as i32 };
    for i in 0..11 {
        let r = |j: i32| rand(i * 37 + j * 5 + beat * 101 + (w.p.2 * 13.) as i32) - 0.5;
        if r(0) + 0.5 < 0.25 + if calm { 0.2 } else { 0.6 * t } {
            continue;
        }
        let d = V(r(1), r(2) * 0.8, r(3)).unit();
        let far = g.w.iter().map(|s| s.ray(w.p, d)).fold(3.2, f32::min);
        const STEPS: i32 = 9;
        let (u, v) = sides(d);
        let mut from = w.p;
        for k in 1..=STEPS {
            let share = k as f32 / STEPS as f32;
            // Loose in the middle, held at both ends.
            let loose = 0.42 * (share * (1. - share) * 4.).sqrt() * far * 0.3;
            let to = w.p + d * (far * share) + u * (r(10 + k) * loose * 2.) + v * (r(30 + k) * loose * 2.);
            streak(b, camera.eye, from, to, 0.055, 0x4f9cff, 0.55 * fade);
            streak(b, camera.eye, from, to, 0.014, 0xf0f8ff, 1.6 * fade);
            from = to;
        }
        // Where it hits, it burns for a moment.
        if far < 3.2 {
            sprite(b, camera, from - d * 0.05, 0.16, 0., 3., 0xbfe0ff, 1.2 * fade);
        }
    }
}
/// A soft line between two points, a little longer than needed so that bends close.
fn streak(b: &mut Batch, eye: V, from: V, to: V, wide: f32, color: u32, alpha: f32) {
    let along = to - from;
    let edge = armor::cross(along, from - eye).unit() * wide;
    let more = along.unit() * (wide * 0.3);
    b.tex(skin::FLARE, 3., 0.);
    b.color(color, alpha);
    for (at, side) in [(from - more, -1.), (to + more, -1.), (to + more, 1.), (from - more, 1.)] {
        b.normal(0., side, 0.);
        b.vertex(at + edge * side);
    }
}

/// Dust and smoke. They are drawn with the steam, from far to near.
pub(super) fn dust(g: &Game, camera: &hall::Camera, puffs: &mut Vec<Puff>) {
    for (k, w) in g.waves.iter().enumerate() {
        if camera.away(w.p) > 60. || w.kind == Blow::Pulse {
            continue;
        }
        let light = lamps::at(g, w.p + w.d * 2.);
        // The floor below, for what crawls along it.
        let deep = g.w.iter().map(|s| s.ray(w.p, V(0.01, -1., 0.01).unit())).fold(4., f32::min);
        let floor = w.p.1 - deep;
        let mut puff = |at: V, size: f32, cover: f32, seed: f32, dark: f32| {
            // Smoke right above a fresh explosion is lit by it from below.
            let ember = if w.kind == Blow::Fire { (1. - w.age / 1.1).max(0.).powi(2) * (1. - (at - w.p).len() / 3.6).max(0.) } else { 0. };
            let light = lamps::scatter(g, &light, at) * dark + V(0.85, 0.30, 0.07) * (ember * 0.55);
            puffs.push(Puff { p: at, size, cover, seed, light });
        };
        if w.d != O {
            if deep >= 4. {
                continue;
            }
            // Blown along the ground inside the cone.
            let (ahead, a) = (w.d.flat().unit(), w.age / PUSH);
            let side = V(-ahead.2, 0., ahead.0);
            for i in 0..22 {
                let r = |j: i32| rand(k as i32 * 131 + i * 19 + j) - 0.5;
                let far = way(w) * (0.35 + 0.75 * (r(0) + 0.5));
                let at = V(w.p.0, floor, w.p.2) + ahead * (0.8 + far) + side * (r(1) * far * 1.25) + Y * (0.12 + (0.25 + 0.5 * (r(2) + 0.5)) * a);
                // Never a wall of dust right in front of the eyes.
                let near = (((at - camera.eye).len() - 1.) / 2.5).clamp(0., 1.);
                let cover = 0.30 * (a * 14.).min(1.) * (1. - a).powf(1.3) * near;
                puff(at, 0.22 + 0.75 * ease(a), cover, r(3) + 0.5, 0.8);
            }
            // Grit on the ground forgets its weight as the wave passes over it. It rises,
            // hangs there for a moment, and then remembers.
            for i in 0..90 {
                let r = |j: i32| rand(k as i32 * 71 + i * 37 + j) - 0.5;
                let far = 1.2 + 6.8 * (r(0) + 0.5);
                let passed = w.age - if w.kind == Blow::Pull { 0.06 + 0.03 * (8. - far) } else { 0.08 + far / 25. };
                if passed <= 0. {
                    continue;
                }
                let high = 0.12 + 1.3 * (r(2) + 0.5).powi(2);
                let drift = if w.kind == Blow::Pull { -1.6 } else { 0.7 } * ease(passed / 0.5);
                let drop = (w.age - 0.56 - 0.08 * (r(3) + 0.5)).max(0.);
                let up = high * ease(passed / 0.30) - 11. * drop * drop;
                if up < 0. {
                    continue;
                }
                let at = V(w.p.0, floor + 0.02 + up, w.p.2) + ahead * (far + drift) + side * (r(1) * (0.8 + far * 0.9));
                puff(at, 0.007 + 0.016 * (r(4) + 0.5).powi(3), 0.8 * (1. - a * a), r(3) + 0.5, 1.5);
            }
            continue;
        }
        // Black smoke that climbs, and dust in a ring.
        let a = w.age / BOOM;
        let fire = w.kind == Blow::Fire;
        for i in 0..if fire { 20 } else { 0 } {
            let r = |j: i32| rand(k as i32 * 57 + i * 23 + j) - 0.5;
            // A column that is widest near the bottom.
            let up = r(0) + 0.5;
            let (s, c) = ((r(1) + 0.5) * std::f32::consts::TAU).sin_cos();
            let out = (r(2) + 0.5).sqrt() * (0.5 + 1.5 * ease(a)) * (1.1 - 0.7 * up);
            let at = w.p + V(c, 0., s) * out + Y * (ease(a) * (0.7 + 3.4 * up) - 0.2);
            let cover = 0.66 * ((w.age - 0.08) * 6.).clamp(0., 1.) * (1. - a).powf(1.2);
            puff(at, 0.55 + 1.15 * ease(a), cover, r(3) + 0.5, 0.42);
        }
        for i in 0..18 {
            let r = |j: i32| rand(k as i32 * 91 + i * 29 + j) - 0.5;
            let (s, c) = (i as f32 * std::f32::consts::TAU / 18. + r(0) * 0.3).sin_cos();
            let t = (w.age / 0.9).min(1.);
            // High enough that the floor does not cut through the picture.
            let size = 0.3 + 0.8 * ease(t);
            let at = V(w.p.0, floor + 0.05 + 0.75 * size, w.p.2) + V(c, 0., s) * (4.6 * ease(t));
            puff(at, size, 0.34 * (1. - t).powf(1.2), r(1) + 0.5, 0.7);
        }
        // Something heavy that came down (loads.rs) stirs up all the dust there is, and
        // it takes its time to settle.
        for i in 0..if w.kind == Blow::Thud { 40 } else { 0 } {
            let r = |j: i32| rand(k as i32 * 43 + i * 31 + j) - 0.5;
            let (s, c) = ((r(0) + 0.5) * std::f32::consts::TAU).sin_cos();
            let far = r(1) + 0.5;
            let out = V(c, 0., s) * ((0.2 + 2.1 * far) * ease(w.age * 1.6));
            let up = (0.15 + (1.9 - 1.3 * far) * (r(2) + 0.5)) * ease(w.age * 0.9);
            let cover = 0.8 * (w.age * 9.).min(1.) * (1. - a).powf(1.6);
            // Pale dust, brighter than the floor it comes from.
            let size = 0.4 + 0.95 * ease(a);
            puff(V(w.p.0, floor, w.p.2) + out + Y * up.max(size * 0.75), size, cover, r(3) + 0.5, 2.1);
        }
    }
}

//! What the two arcade machines show: the picture of MOTH, dot by dot, on a tube with a dark mask.
use super::*;
use cabinet::{GLASS, HALF, STICK, TAKEN};
use fittings::skin::{GLOW, PLASTER, PLATE};
use moth::{Moth, INKS, TALL, WIDE};

/// One screen that looks north. Dots of the same colour next to each other become one piece.
fn screen(batch: &mut Batch, mid: V, m: &Moth, near: bool) {
    let dots = m.picture();
    let (w, h) = (2. * HALF.0 / WIDE as f32, 2. * HALF.1 / TALL as f32);
    // Whoever stands in front of it looks south, so that left is in the east.
    let p = |x: f32, y: f32, z: f32| V(mid.0 + HALF.0 - x * w, mid.1 + HALF.1 - y * h, mid.2 - z);
    // The lamps of the hall shine brighter than a tube, and the camera would bleach its colours.
    let dim = |ink: u32| {
        let part = |k: u32| (ink >> (8 * k) & 255) as f32;
        let most = part(0).max(part(1)).max(part(2));
        (0..3).fold(0, |all, k| all | (((most - (most - part(k)) * 1.5).max(0.) * 0.60) as u32) << (8 * k))
    };
    let quad = |batch: &mut Batch, (x, y): (f32, f32), (r, b): (f32, f32), z: f32, ink: u32| {
        batch.tex(GLOW, 1., 0.);
        batch.color(dim(ink), 1.);
        for c in [p(x, b, z), p(r, b, z), p(r, y, z), p(x, y, z)] {
            emit(batch, c, Z * -1.);
        }
    };
    // The dark rim covers the whole pane, up to its frame.
    quad(batch, (-0.5, -2.2), (WIDE as f32 + 0.5, TALL as f32 + 2.2), 0., INKS[0]);
    // Between two lines a tube stays dark. From farther away that would only shimmer.
    let line = if near { 0.84 } else { 1. };
    for (y, row) in dots.chunks(WIDE).enumerate() {
        let mut x = 0;
        while x < WIDE {
            let end = (x..WIDE).find(|&i| row[i] != row[x]).unwrap_or(WIDE);
            if row[x] != 0 {
                quad(batch, (x as f32, y as f32), (end as f32, y as f32 + line), 0.002, INKS[row[x] as usize]);
            }
            x = end;
        }
    }
}

/// What the box of light above a machine advertises, in dark foil. It stays there without power.
fn title(batch: &mut Batch, mid: V) {
    const DOT: f32 = 0.030;
    let (dots, wide) = moth::dots("MOTH");
    batch.tex(PLASTER, 1., 0.);
    batch.color(0x0a1a22, 1.);
    for (x, y) in dots {
        let left = mid.0 + (wide as f32 * 0.5 - x as f32) * DOT;
        let top = 1.725 + (2.5 - y as f32) * DOT;
        let z = mid.2 - 0.125;
        for (a, b) in [(0., 1.), (1., 1.), (1., 0.), (0., 0.)] {
            emit(batch, V(left - a * DOT, top - b * DOT, z), Z * -1.);
        }
    }
}

/// Both screens, if anybody is close enough to see them.
pub fn show(batch: &mut Batch, g: &Game, eye: V) -> bool {
    let far = (eye - GLASS).len();
    if far > 30. || eye.2 > GLASS.2 {
        return false;
    }
    title(batch, GLASS);
    title(batch, TAKEN);
    if !g.live(Circuit::Street) {
        return true;
    }
    let m = &g.cabinet.moth;
    screen(batch, GLASS, m, far < 1.4);
    // Next to it somebody has long since reached a later night. That one only has to look alike.
    screen(batch, TAKEN, &other(g), false);
    // The stick for the left hand follows it.
    if far < 5. {
        let (x, y) = g.cabinet.stick;
        let top = STICK + Y * 0.1 - X * (0.034 * x) - Z * (0.034 * y);
        let up = (top - STICK).unit();
        batch.tex(PLATE, 1., 0.);
        tube(batch, STICK, top, 0.007, 0.007, 0x8a8a84, 10);
        batch.tex(PLASTER, 1., 0.);
        tube(batch, top - up * 0.018, top + up * 0.017, 0.020, 0.018, 0x2060b0, 14);
    }
    true
}
/// The game of the other player, who never stops. Nothing depends on it, so it is made up from
/// the time.
fn other(g: &Game) -> Moth {
    let t = g.clock.rem_euclid(3600.);
    let mut m = Moth { demo: false, scene: moth::Scene::Night, t: 9., clock: t, night: 7, safe: 0., lives: 1, ..Moth::default() };
    let leg = (t / 2.6) as u32;
    let k = (t / 2.6).fract();
    let place = |n: u32| moth::LAMPS[(n.wrapping_mul(7) % 6) as usize];
    let (a, b) = (place(leg), place(leg + 1));
    let go = ((k - 0.35) / 0.65).clamp(0., 1.);
    let go = go * go * (3. - 2. * go);
    m.p = V(a.0 + (b.0 - a.0) * go + (t * 9.).sin(), a.1 + (b.1 - a.1) * go + (t * 7.).sin() * 2. + 3., 0.);
    m.left = b.0 < a.0;
    m.lamp = if k < 0.35 { leg.wrapping_mul(7) % 6 } else { (leg + 1).wrapping_mul(7) % 6 } as usize;
    m.light = if k < 0.35 { 1. - k / 0.35 } else { 1. };
    m.score = 2350 + leg % 400 * 73;
    m.warmth = 0.55 + 0.3 * (t * 0.7).sin();
    m.bats = (0..4)
        .map(|i| {
            let s = t * (0.35 + 0.06 * i as f32) + i as f32 * 1.7;
            moth::Bat { p: V(48. + 46. * s.sin(), 30. + 18. * (s * 1.6 + i as f32).cos(), 0.), v: O, flap: t + i as f32 * 0.3 }
        })
        .collect();
    m
}

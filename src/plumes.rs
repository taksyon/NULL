//! Draws the steam of steam.rs, the iron it comes out of, and the fires of hearth.rs.
//!
//! A plume is a string of soft puffs. Each one is born at the opening, drifts, grows
//! and thins out; where it is follows from its age alone, so nothing has to be
//! remembered between two pictures. The lamps around colour every puff by itself:
//! a column next to a neon sign is pink on one side.
use super::*;
use fittings::{skin, Builder};

/// Seconds a puff lives above a grate, and in the jet of a valve.
const RISE: f32 = 4.2;
const JET: f32 = 2.1;
/// Steam further away than this is not worth drawing.
const FAR: f32 = 70.;

pub(super) struct Puff {
    pub p: V,
    pub size: f32,
    /// How much of what is behind it disappears.
    pub cover: f32,
    pub seed: f32,
    pub light: V,
}

/// A streak of fine water: a puff pulled long along the way it flies, and thin across.
/// It turns about its own length towards the lens, as a thread does. For the spray of a
/// slide (wake.rs), which is a flat sheet along the way and no ball.
pub(super) struct Streak {
    pub p: V,
    /// Half its length, with the direction.
    pub along: V,
    /// Half its thickness.
    pub wide: f32,
    pub cover: f32,
    pub seed: f32,
    pub light: V,
}

/// All the steam in view, from far to near. Uses the shader of hall.rs.
pub(super) fn draw(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    let mut puffs: Vec<Puff> = Vec::new();
    for (k, p) in steam::GRATES.iter().enumerate() {
        let mid = *p + Y * 1.5;
        let far = camera.away(mid);
        if far > FAR || !camera.sees(mid, 2.4) {
            continue;
        }
        let light = lamps::at(g, mid);
        const N: i32 = 22;
        for i in 0..N {
            let t = g.clock / RISE + i as f32 / N as f32 + k as f32 * 0.37;
            // A new puff each time round, never the same one twice.
            let r = |j: i32| rand(k as i32 * 577 + i * 13 + (t.floor() as i32 % 512) * 7 + j);
            let a = t.fract();
            // The wind of the night takes hold of it higher up.
            let wind = V(0.55, 0., -0.35) * (a * a * 1.3);
            let sway = V(r(0) - 0.5, 0., r(1) - 0.5) * (0.42 + 0.5 * a);
            let at = *p + Y * (0.1 + 3.4 * a.powf(0.85)) + wind + sway;
            let cover = 0.52 * (a * 9.).min(1.) * (1. - a).powf(1.1);
            puffs.push(Puff { p: at, size: 0.38 + 0.80 * a, cover, seed: r(2), light: lamps::scatter(g, &light, at) });
        }
    }
    for (k, ((p, out), left)) in steam::VALVES.iter().zip(&g.steam).enumerate() {
        let age = steam::age(*left);
        let mid = *p + *out * 1.7;
        if *left <= 0. || !(0. ..steam::BLOW + JET).contains(&age) || !camera.sees(mid, 3.5) || camera.away(mid) > FAR {
            continue;
        }
        let light = lamps::at(g, mid);
        let side = V(-out.2, 0., out.0);
        const N: i32 = 46;
        for i in 0..N {
            let t = age / JET + i as f32 / N as f32;
            let r = |j: i32| rand(k as i32 * 911 + i * 17 + t.floor() as i32 * 5 + j) - 0.5;
            let a = t.fract();
            // Only what left the pipe while it was blowing.
            let born = age - a * JET;
            if !(0. ..steam::BLOW).contains(&born) {
                continue;
            }
            // Fast at first, then it hangs in the room and rises.
            let way = 3.1 * (1. - (1. - a).powf(2.6)) * (0.75 + 0.5 * (r(0) + 0.5));
            let spread = 0.12 + 2.3 * a.sqrt() * a;
            let at = *p + *out * way + side * (r(1) * spread) + Y * (r(2) * spread * 0.8 + 0.9 * a * a);
            let cover = 0.62 * (a * 9.).min(1.) * (1. - a).powf(0.8);
            puffs.push(Puff { p: at, size: 0.16 + 1.15 * a.powf(0.7), cover, seed: r(3) + 0.5, light: lamps::scatter(g, &light, at) });
        }
    }
    // Joints that nobody has tightened, and a pot on the stove. Thin enough to see through.
    for (k, (p, out, long)) in level::westside::LEAKS.iter().chain(&level::plans::under::LEAKS).enumerate() {
        let mid = *p + *out * (long * 0.5);
        if camera.away(mid) > 24. || !camera.sees(mid, 1.2) {
            continue;
        }
        let light = lamps::at(g, mid);
        const N: i32 = 14;
        for i in 0..N {
            let t = g.clock / 1.7 + i as f32 / N as f32 + k as f32 * 0.29;
            let r = |j: i32| rand(k as i32 * 733 + i * 19 + (t.floor() as i32 % 512) * 5 + j);
            let a = t.fract();
            // Quick at the crack, then it loses its way and rises.
            let way = long * (1. - (1. - a).powf(2.2));
            let sway = V(r(0) - 0.5, r(1) - 0.5, r(3) - 0.5) * (0.5 * a * long);
            let at = *p + *out * way + sway + Y * (0.35 * a * a * long);
            // The pressure comes and goes.
            let surge = 0.7 + 0.3 * (g.clock * 0.9 + k as f32 * 2.1).sin();
            let cover = 0.34 * surge * (a * 10.).min(1.) * (1. - a).powf(1.2);
            puffs.push(Puff { p: at, size: (0.05 + 0.42 * a) * long.min(1.), cover, seed: r(2), light: lamps::scatter(g, &light, at) });
        }
    }
    for (k, p) in hearth::HEARTHS.iter().enumerate() {
        let from = *p + Y * (hearth::RIM + 0.35);
        if camera.away(from) > FAR || !camera.sees(from + Y, 2.2) {
            continue;
        }
        // A cold drum smokes more than a burning one, for as long as it is hot.
        let hot = g.burning(k);
        let light = lamps::at(g, from + Y * 0.8);
        const N: i32 = 12;
        for i in 0..N {
            let t = g.clock / 3.4 + i as f32 / N as f32 + k as f32 * 0.31;
            let r = |j: i32| rand(k as i32 * 391 + i * 29 + (t.floor() as i32 % 512) * 11 + j);
            let a = t.fract();
            let wind = V(0.55, 0., -0.35) * (a * a * 1.1);
            let sway = V(r(0) - 0.5, 0., r(1) - 0.5) * (0.16 + 0.5 * a);
            let at = from + Y * (2.5 * a.powf(0.85) - if hot { 0. } else { 0.4 }) + wind + sway;
            let cover = if hot { 0.30 } else { 0.62 } * (a * 7.).min(1.) * (1. - a).powf(1.2);
            // Smoke is darker than steam.
            let light = lamps::scatter(g, &light, at) * 0.42;
            puffs.push(Puff { p: at, size: 0.16 + 0.62 * a, cover, seed: r(2), light });
        }
    }
    blasts::dust(g, camera, &mut puffs);
    arclight::smoke(g, camera, &mut puffs);
    flames::haze(g, camera, &mut puffs);
    takedown(g, &mut puffs);
    splatter::mist(g, camera, &mut puffs);
    let mut streaks: Vec<Streak> = Vec::new();
    wake::mist(g, camera, &mut puffs, &mut streaks);
    splinters::dust(g, camera, &mut puffs);
    puffs.sort_by(|a, b| (b.p - camera.eye).len().total_cmp(&(a.p - camera.eye).len()));
    let up = armor::cross(camera.right, camera.forward);
    for q in &puffs {
        b.tex(skin::FLARE, 4., 0.);
        // Bright light would not fit into a byte as it is. Store it the way screens do.
        let byte = |x: f32| (x.clamp(0., 1.).powf(1. / 2.2) * 255.) as u32;
        b.color(byte(q.light.0) << 16 | byte(q.light.1) << 8 | byte(q.light.2), q.cover);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            b.normal(x, y, q.seed);
            b.vertex(q.p + camera.right * (x * q.size) + up * (y * q.size));
        }
    }
    // The streaks last: they lie low on the ground, in front of whatever steam is behind.
    streaks.sort_by(|a, b| (b.p - camera.eye).len().total_cmp(&(a.p - camera.eye).len()));
    for q in &streaks {
        let across = armor::cross(q.along, camera.eye - q.p);
        if across.len() < 1e-5 {
            continue;
        }
        let across = across.unit() * q.wide;
        b.tex(skin::FLARE, 4., 0.);
        let byte = |x: f32| (x.clamp(0., 1.).powf(1. / 2.2) * 255.) as u32;
        b.color(byte(q.light.0) << 16 | byte(q.light.1) << 8 | byte(q.light.2), q.cover);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            b.normal(x, y, q.seed);
            b.vertex(q.p + q.along * x + across * y);
        }
    }
}

/// When two bodies hit the floor in a drop assassination (finisher.rs), dust flies up from
/// under them. In the rain it is a breath of spray, and the drops are in stains.rs.
fn takedown(g: &Game, puffs: &mut Vec<Puff>) {
    let Some(f) = g.finish.filter(|f| f.blow != crate::finisher::Blow::Glance) else { return };
    if f.t < f.down() {
        return;
    }
    let wet = g.drenched(f.neck + Y * 0.3);
    let light = lamps::at(g, f.neck + Y * 0.3);
    let r = |i: i32, j: i32| rand(i * 37 + j * 1009 + f.victim as i32 * 7);
    let a = (f.t - f.down()) / if wet { 0.42 } else { 0.75 };
    if (0. ..1.).contains(&a) {
        for i in 0..18 {
            // Out along the floor from under the body, quick at first.
            let turn = (i as f32 + r(i, 7)) * std::f32::consts::TAU / 18.;
            let out = V(turn.cos(), 0., turn.sin());
            let far = 0.30 + (0.45 + 0.45 * r(i, 8)) * (1. - (1. - a).powi(3)) * (0.7 + 0.5 * f.hard);
            let p = V(f.neck.0, f.spot.1, f.neck.2) - f.ahead * 0.25 + out * far + Y * (0.07 + if wet { 0.9 * a * (1. - a) } else { 0.16 * a } * r(i, 9));
            let cover = if wet { 0.34 } else { 0.30 } * (a * 12.).min(1.) * (1. - a).powf(1.4) * f.weight;
            let light = lamps::scatter(g, &light, p) * if wet { 1.5 } else { 0.55 };
            puffs.push(Puff { p, size: 0.12 + 0.30 * a, cover, seed: r(i, 10), light });
        }
    }
}

/// The four signals of a car whose alarm sounds. The lens itself is drawn by garage.rs. This
/// is the glare around it, no wider than a hand, or a soft patch where a cover hangs over it.
pub(super) fn signals(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    for (i, m) in g.motors.iter().enumerate() {
        if !m.flash() {
            continue;
        }
        let (lights, covered) = motor::signals(i);
        for p in lights {
            let to = camera.eye - p;
            let far = to.len();
            // Nobody sees a lamp through the car it belongs to.
            let out = (p - motor::spot(i)).flat().unit().dot(to.flat().unit());
            if far > 90. || !camera.sees(p, 1.) || out < -0.35 {
                continue;
            }
            let strong = (out + 0.35).min(1.);
            let sizes: &[(f32, u32, f32)] = if covered {
                &[(0.20, 0xff7a14, 0.34)]
            } else {
                // Farther away the eye, or the camera, spreads it wider.
                &[(0.17, 0xff8a1c, 0.20), (0.055, 0xffb84e, 0.55)]
            };
            for &(size, color, alpha) in sizes {
                let size = size * (0.8 + far * 0.035);
                b.tex(skin::FLARE, 3., 0.);
                b.color(color, alpha * strong);
                for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    b.normal(x, y, 0.);
                    b.vertex(p + to.unit() * 0.10 + camera.right * (x * size) + Y * (y * size));
                }
            }
        }
    }
}

/// Tongues of flame above every burning drum, the glow inside, and sparks.
pub(super) fn flames(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    for (k, p) in hearth::HEARTHS.iter().enumerate() {
        let bed = *p + Y * hearth::RIM;
        let far = camera.away(bed);
        if !g.burning(k) || far > 90. || !camera.sees(bed, 1.6) {
            continue;
        }
        let mut sprite = |at: V, w: f32, h: f32, form: f32, color: u32, alpha: f32| {
            b.tex(skin::FLARE, form, 0.);
            b.color(color, alpha);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.normal(x, y, 0.);
                b.vertex(at + camera.right * (x * w) + Y * (y * h));
            }
        };
        // A soft light around it all: rain and smoke catching the glow.
        sprite(bed + Y * 0.25, 1.25, 1.1, 3., 0xff7a26, 0.10);
        for i in 0..18 {
            let r = |j: i32| rand(i * 11 + j + k as i32 * 71);
            let life = (g.clock * (0.9 + 0.8 * r(0)) + r(1)).fract();
            let (turn, out) = (r(2) * std::f32::consts::TAU, 0.17 * r(3).sqrt());
            // They lean together as they rise, and away with the wind.
            let lean = V(0.10, 0., -0.06) * (life * life);
            let at = bed + V(turn.cos(), 0., turn.sin()) * (out * (1. - 0.6 * life)) + lean + Y * (life * (0.30 + 0.34 * r(4)));
            let w = 0.155 * (1. - 0.6 * life);
            let color = if life < 0.25 { 0xffc470 } else if life < 0.6 { 0xff8428 } else { 0xb8300f };
            sprite(at, w, w * 1.75, 2., color, 0.62 * (1. - life) * (life * 8.).min(1.));
        }
        for i in 0..7 {
            let t = g.clock * 0.55 + i as f32 * 0.391;
            let r = |j: i32| rand(i * 23 + j + (t.floor() as i32 % 400) * 5 + k as i32 * 17);
            let a = t.fract();
            let drift = V(r(0) - 0.4, 0., r(1) - 0.6) * (0.9 * a);
            let wobble = camera.right * ((g.clock * 5. + i as f32).sin() * 0.05 * a);
            let at = bed + drift + wobble + Y * (0.2 + 1.9 * a);
            sprite(at, 0.011, 0.011, 3., 0xffa040, 1.6 * (1. - a));
        }
    }
}

const TIN: u32 = 0x4e4a43;
/// The roof of the camp at the end of the market: tin, tarpaulin and optimism.
pub(super) fn camp(b: &mut Builder) {
    use fittings::{Paint, skin::*};
    let (low, high) = hearth::ROOF;
    // Four posts that were something else before.
    for (x, z, tint) in [(low.0 + 0.1, low.2 + 0.1, 0x3c4147), (high.0 - 0.1, low.2 + 0.1, 0x57402c), (low.0 + 0.1, high.2 - 0.12, 0x57402c), (high.0 - 0.1, high.2 - 0.12, 0x3c4147)] {
        b.rod(V(x, 0., z), V(x, low.1, z), 0.038, PLATE, tint);
        b.brick(V(x, 0.02, z), V(0.2, 0.04, 0.2), Paint(PLATE, 0x2b2f33, 1.));
    }
    for z in [low.2 + 0.1, (low.2 + high.2) * 0.5, high.2 - 0.12] {
        b.slab(V(low.0, low.1 - 0.08, z - 0.03), V(high.0, low.1, z + 0.03), Paint(WOOD, 0x4a3826, 1.2));
    }
    // Sheets that overlap, each a little askew and from another roof.
    let wide = (high.0 - low.0) / 4.;
    for i in 0..4 {
        let x = low.0 + wide * i as f32;
        let r = |j: i32| rand(i * 7 + j + 900);
        let tint = [TIN, 0x5c3f2c, 0x3f4a4c, 0x55493a][i as usize];
        let lift = 0.022 * (i % 2) as f32;
        b.slab(
            V(x - 0.05, low.1 + lift, low.2 - 0.08 * r(0)),
            V(x + wide + 0.05, low.1 + lift + 0.02, high.2 + 0.05 + 0.28 * r(1)),
            Paint(RIBBED, tint, 1.1),
        );
    }
    // What keeps them from flying away.
    for (x, z, tint) in [(27.3, -69.0, 0x3a3835), (28.9, -70.8, 0x46423c), (29.6, -69.2, 0x3a3835)] {
        b.brick(V(x, high.1 + 0.07, z), V(0.36, 0.14, 0.2), Paint(CONCRETE, tint, 1.));
    }
    // A tarpaulin down the windy side, tied to the posts. It hangs in folds.
    let blue = 0x1d3448;
    let n = 44;
    let long = high.2 - low.2 - 0.3;
    b.round(V(high.0 - 0.02, 1.3, (low.2 + high.2) * 0.5), V(0.3, 2.4, long), LEATHER, |batch| {
        batch.color(blue, 1.);
        let at = |i: i32, y: f32| {
            let t = i as f32 / n as f32;
            // Deeper folds towards the loose end at the bottom.
            let fold = (t * 31.).sin() * 0.05 * (1.2 - y / low.1) + (t * 9.).sin() * 0.05 * (1. - y / low.1);
            V(high.0 - 0.03 + fold, y, low.2 + 0.12 + long * t)
        };
        for i in 0..n {
            for (y0, y1) in [(0.28, 1.0), (1.0, 1.7), (1.7, low.1)] {
                let c = [(i, y0), (i + 1, y0), (i + 1, y1), (i, y1)];
                for (side, order) in [(-1., [0, 1, 2, 3]), (1., [3, 2, 1, 0])] {
                    for k in order {
                        // Smooth folds: the slope between the neighbours on either side.
                        let (i, y) = c[k];
                        let slope = at(i + 1, y) - at(i - 1, y);
                        let out = V(slope.2, 0., -slope.0).unit() * side;
                        batch.normal(out.0, out.1, out.2);
                        // Two sides of one sheet, a little apart.
                        batch.vertex(at(i, y) + out * 0.006);
                    }
                }
            }
        }
    });
    // A string of bulbs that somebody hooked up to the gate.
    let (from, to) = (V(low.0 + 0.1, low.1 - 0.12, high.2 - 0.1), V(high.0 - 0.1, low.1 - 0.12, high.2 - 0.1));
    let mut last = from;
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let p = from + (to - from) * t - Y * (0.22 * (1. - (2. * t - 1.) * (2. * t - 1.)));
        b.rod(last, p, 0.006, PLATE, 0x15181b);
        if i < 8 {
            let c = [0xffb45a, 0xff5a4a, 0xffb45a, 0x4ad0c0][i as usize % 4];
            b.rod(p - Y * 0.02, p - Y * 0.075, 0.021, GLOW, c);
        }
        last = p;
    }
}

const IRON: u32 = 0x3a3d40;
const RUST: u32 = 0x5e4030;
/// The things steam comes out of. Part of the scenery.
pub(super) fn openings(b: &mut Builder) {
    use fittings::{Paint, skin::*};
    for p in steam::GRATES {
        // A cast ring with bars across, and a glow from far below.
        b.brick(p + Y * 0.006, V(0.74, 0.012, 0.74), Paint(PLATE, 0x0a0b0c, 1.));
        for s in [-1., 1.] {
            b.brick(p + V(s * 0.36, 0.014, 0.), V(0.06, 0.028, 0.78), Paint(PLATE, IRON, 0.8));
            b.brick(p + V(0., 0.014, s * 0.36), V(0.78, 0.028, 0.06), Paint(PLATE, IRON, 0.8));
        }
        for i in 0..8 {
            b.brick(p + V(-0.28 + i as f32 * 0.08, 0.016, 0.), V(0.028, 0.02, 0.68), Paint(PLATE, IRON, 0.8));
        }
        b.brick(p + Y * 0.013, V(0.60, 0.002, 0.03), Paint(GLOW, 0x5a2408, 1.));
    }
    for (p, out) in steam::VALVES {
        let side = V(-out.2, 0., out.0);
        // The pipe comes out of the ground, bends into the wall above the valve.
        let foot = V(p.0, p.1 - 1.2, p.2);
        let line = foot + out * 0.0;
        b.rod(line, p + Y * 0.75, 0.065, PLATE, RUST);
        b.rod(p + Y * 0.75, p + Y * 0.75 - out * 0.3, 0.065, PLATE, RUST);
        for y in [0.06, 0.72, 1.86] {
            b.rod(foot + Y * y, foot + Y * (y + 0.05), 0.095, PLATE, IRON);
        }
        // The stub with the wheel.
        b.rod(p, p + out * 0.16, 0.045, PLATE, IRON);
        let hub = p + out * 0.18;
        b.round(hub, V(0.4, 0.4, 0.4), PLATE, |batch| looks::under::ironwork::handwheel(batch, hub, out, 0.13, (0x8a1a14, 0.9)));
        // A gauge, a little brighter than it needs to be.
        let dial = p + Y * 0.34 + out * 0.075;
        b.rod(p + Y * 0.34, dial, 0.075, PLATE, 0x8b949d);
        b.rod(dial, dial + out * 0.004, 0.062, GLOW, 0x6a5a34);
        b.round(dial, V(0.2, 0.2, 0.2), PLATE, |batch| {
            district::ring(batch, dial + out * 0.007, side, Y, 0.064, 0.005, 0x4a4d50, 32);
            // A scale from the lower left to the lower right. Its end is red, and there it stands.
            let on = |turn: f32, r: f32| {
                let a = (1.25 - 1.5 * turn) * std::f32::consts::PI;
                dial + out * 0.0045 + (side * a.cos() + Y * a.sin()) * r
            };
            for k in 0..=30 {
                let t = k as f32 / 30.;
                let long = if k % 5 == 0 { 0.041 } else { 0.047 };
                tube(batch, on(t, long), on(t, 0.053), 0.0008, 0.0008, if k > 23 { 0x7a120c } else { 0x14120e }, 4);
            }
            tube(batch, on(0.86, -0.014) + out * 0.003, on(0.86, 0.048) + out * 0.003, 0.0026, 0.0007, 0x0c0b0a, 4);
            tube(batch, dial, dial + out * 0.010, 0.0065, 0.0050, 0x2a2826, 12);
        });
    }
}

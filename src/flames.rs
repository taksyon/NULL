//! Draws what blaze.rs and sprinkle.rs work out: flames, smoke, extinguisher powder,
//! water from the ceiling, the nozzles it comes from, and the marks all that leaves.
use super::*;
use fittings::{skin, Builder};
use plumes::Puff;

/// Nothing of this is drawn further away.
const FAR: f32 = 60.;

/// One tongue of flame, or with form 3 a soft glow: middle, half size.
fn sprite(b: &mut Batch, right: V, at: V, (w, h): (f32, f32), form: f32, color: u32, alpha: f32) {
    b.tex(skin::FLARE, form, 0.);
    b.color(color, alpha);
    // Corners tell the shader where on the flame a pixel is.
    for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        b.normal(x, y, 0.);
        b.vertex(at + right * (x * w) + Y * (y * h));
    }
}
/// White at the root, orange, and dark red where it ends.
fn heat(life: f32) -> u32 {
    match life {
        t if t < 0.22 => 0xffc878,
        t if t < 0.55 => 0xff8426,
        _ => 0xb4300f,
    }
}

/// The flame of a rag or a candle, this high, with its root at `at`.
pub(super) fn wick(b: &mut Batch, right: V, at: V, tall: f32, clock: f32) {
    sprite(b, right, at + Y * tall * 0.4, (tall * 1.5, tall * 1.5), 3., 0xff8a30, 0.16);
    for i in 0..9 {
        let r = |j: i32| rand(i * 17 + j);
        let life = (clock * (1.7 + r(0)) + r(1)).fract();
        let sway = right * ((clock * 7. + i as f32).sin() * 0.10 * tall * life) + right * ((r(2) - 0.5) * tall * 0.22);
        let w = tall * 0.26 * (1. - 0.62 * life);
        sprite(b, right, at + sway + Y * (tall * (0.12 + 0.8 * life)), (w, w * 1.7), 2., heat(life), 0.7 * (1. - life) * (life * 8.).min(1.));
    }
}

/// Everything that burns, except for the drums of hearth.rs.
pub(super) fn tongues(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    for (k, f) in g.fires.iter().enumerate() {
        let (mid, vigor) = (f.mid(), f.vigor());
        if (mid - camera.eye).len() > FAR || !camera.sees(mid, f.h.len() + 1.8) {
            continue;
        }
        // The more surface, the more flames. A flat puddle and a tall shelf both count.
        let top = f.h.0 * f.h.2 * 4.;
        let sides = (f.h.0 + f.h.2) * 4. * f.h.1 * 2.;
        let n = (12. + 16. * (top + sides * 0.4)).min(64.) as i32;
        let reach = 0.42 + 0.34 * (top + sides * 0.3).min(2.2);
        sprite(b, camera.right, mid + Y * (f.h.1 + 0.35), (f.h.0.max(f.h.2) + 1., f.h.1 + 1.), 3., 0xff7a26, 0.12 * vigor);
        for i in 0..n {
            let r = |j: i32| rand(i * 11 + j + k as i32 * 371);
            let life = (g.clock * (0.8 + 0.7 * r(0)) + r(1)).fract();
            // Most of them stand on top, the others lick up the sides.
            let (x, z) = (r(2) * 2. - 1., r(3) * 2. - 1.);
            let (x, y, z) = match r(4) {
                q if q < top / (top + sides * 0.4) => (x, 1., z),
                q if q > 0.5 => (x, r(5) * 2. - 1., z.signum()),
                _ => (x.signum(), r(5) * 2. - 1., z),
            };
            let root = mid + V(x * f.h.0 * 0.95, y * f.h.1, z * f.h.2 * 0.95);
            // They lean towards the middle as they rise, where the air goes up.
            let lean = (mid - root).flat() * (0.45 * life);
            let at = root + lean + Y * (life * reach * (0.7 + 0.9 * r(6)) * (0.35 + 0.65 * vigor));
            let w = (0.15 + 0.17 * reach) * (0.8 + 0.5 * r(7)) * (1. - 0.6 * life) * (0.4 + 0.6 * vigor);
            sprite(b, camera.right, at, (w, w * 1.8), 2., heat(life), 0.62 * (1. - life) * (life * 8.).min(1.));
        }
    }
    for q in g.bits.iter().filter(|q| q.lit > 0.) {
        if (q.p - camera.eye).len() < FAR {
            wick(b, camera.right, q.p + q.up * 0.13, 0.20, g.clock + q.p.0);
        }
    }
}

/// Smoke, powder and spray: everything soft. Sorted and drawn with the steam.
pub(super) fn haze(g: &Game, camera: &hall::Camera, puffs: &mut Vec<Puff>) {
    let near = |p: V, r: f32| (p - camera.eye).len() < FAR && camera.sees(p, r);
    // --- Smoke, up to the ceiling and along it ---
    for (k, f) in g.fires.iter().enumerate() {
        let from = f.mid() + Y * (f.h.1 + 0.4);
        if !near(from + Y, 3.5) {
            continue;
        }
        let light = lamps::at(g, from + Y * 0.6);
        // A room fills up. In the open it is just a column.
        let roof = f.roof - 0.4;
        let big = (f.h.0 * f.h.2 * 4.).min(2.).sqrt().max(0.5);
        const N: i32 = 20;
        for i in 0..N {
            let t = g.clock / 4.6 + i as f32 / N as f32 + k as f32 * 0.31;
            let r = |j: i32| rand(k as i32 * 391 + i * 29 + (t.floor() as i32 % 512) * 11 + j);
            let a = t.fract();
            // Only what was given off since it began to burn.
            if a * 4.6 > f.age {
                continue;
            }
            let up = 3.6 * a.powf(0.8);
            // What cannot rise any more spreads out below the ceiling.
            let over = (up - roof).max(0.);
            let turn = r(0) * std::f32::consts::TAU;
            let out = V(turn.cos(), 0., turn.sin()) * (0.12 * big + 0.35 * a + over * 1.1);
            let at = from + Y * up.min(roof + 0.1 * r(1)) + out;
            let cover = (0.60 * (a * 6.).min(1.) * (1. - a).powf(0.9)) * (0.3 + 0.7 * f.vigor());
            // Lit from below by its own fire at first, then by the room.
            let ember = (1. - a * 3.2).max(0.).powi(2) * f.vigor();
            let light = lamps::scatter(g, &light, at) * 0.30 + V(0.8, 0.27, 0.06) * (0.35 * ember);
            puffs.push(Puff { p: at, size: (0.24 + 1.0 * a) * big.max(0.7), cover, seed: r(2), light });
        }
    }
    // --- Extinguisher powder ---
    for (k, (p, left)) in g.mist.iter().enumerate() {
        if !near(*p, 3.4) {
            continue;
        }
        let age = blaze::DUST - left;
        let light = lamps::at(g, *p);
        // Between the floor and the ceiling.
        let (low, high) = (p.1 - below(&g.w, *p, 4.), p.1 + wall(&g.w, *p, Y).min(4.));
        const N: i32 = 44;
        for i in 0..N {
            let r = |j: i32| rand(k as i32 * 77 + i * 13 + j) - 0.5;
            // Bursts out at once, then hangs, and sinks a little. Thinner at the rim.
            let share = r(3) + 0.5;
            let out = V(r(0), r(1) * 0.75, r(2)).unit() * (blaze::DUST_REACH * share.sqrt());
            let grow = 1. - (-(age * 3.4)).exp();
            let drift = V((age * 0.5 + i as f32).sin(), 0., (age * 0.4 + i as f32 * 1.7).cos()) * 0.16;
            let size = (0.30 + 0.62 * grow) * (1.1 - 0.35 * share);
            let mut at = *p + out * grow + drift - Y * (0.05 * age);
            // Not into the floor, where a flat sheet would show its edge.
            at.1 = at.1.clamp(low + size * 0.72, (high - size * 0.6).max(low + size * 0.72));
            let cover = 0.52 * (age * 9.).min(1.) * (left / 5.).min(1.) * (1. - 0.45 * share);
            let light = lamps::scatter(g, &light, at) * 0.95;
            puffs.push(Puff { p: at, size, cover, seed: r(4) + 0.5, light });
        }
    }
    for (i, (p, _, age)) in g.powder.iter().enumerate() {
        if near(*p, 0.6) {
            let light = lamps::scatter(g, &lamps::at(g, *p), *p) * 1.3;
            puffs.push(Puff { p: *p, size: 0.07 + 0.42 * age, cover: 0.55 * (1. - age).powf(1.2), seed: rand(i as i32), light });
        }
    }
    // --- Spray around the feet of a sprinkler ---
    for (k, h) in running(g) {
        let foot = V(h.p.0, h.floor, h.p.2);
        if !near(foot + Y, 3.) {
            continue;
        }
        let light = lamps::at(g, foot + Y);
        for i in 0..12 {
            let t = g.clock / 1.9 + i as f32 / 12. + k as f32 * 0.17;
            let r = |j: i32| rand(k as i32 * 53 + i * 19 + (t.floor() as i32 % 512) * 7 + j);
            let a = t.fract();
            let (turn, out) = (r(0) * std::f32::consts::TAU, sprinkle::REACH * r(1).sqrt());
            let at = foot + V(turn.cos(), 0., turn.sin()) * out + Y * (0.12 + 0.45 * a);
            let cover = 0.16 * (a * 5.).min(1.) * (1. - a);
            puffs.push(Puff { p: at, size: 0.35 + 0.5 * a, cover, seed: r(2), light: lamps::scatter(g, &light, at) });
        }
    }
}

fn running(g: &Game) -> impl Iterator<Item = (usize, &'static sprinkle::Head)> + '_ {
    let open = g.bell > 0.;
    sprinkle::heads().iter().enumerate().filter(move |(k, _)| open && g.nozzles[*k].left > 0.)
}

/// Falling water: every drop is a short streak along the way it flies.
pub(super) fn water(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    for (k, h) in running(g) {
        let mid = V(h.p.0, (h.p.1 + h.floor) * 0.5, h.p.2);
        if (mid - camera.eye).len() > 45. || !camera.sees(mid, 3.6) {
            continue;
        }
        let light = lamps::scatter(g, &lamps::at(g, mid), mid);
        let byte = |x: f32| ((x * 2.6 + 0.02).clamp(0., 1.).powf(1. / 2.2) * 255.) as u32;
        let color = byte(light.0) << 16 | byte(light.1) << 8 | byte(light.2);
        // It starts slowly and dies away.
        let flow = (g.nozzles[k].left / 2.).min(1.) * (g.nozzles[k].soak * 3.).min(1.);
        let deep = h.p.1 - h.floor;
        for i in 0..(110. * flow) as i32 {
            let t = g.clock * 1.15 + i as f32 * 0.618;
            let r = |j: i32| rand(k as i32 * 31 + i * 7 + (t.floor() as i32 % 512) * 13 + j);
            let (turn, fast) = (r(0) * std::f32::consts::TAU, 0.35 + 2.7 * r(1).sqrt());
            let v = V(turn.cos() * fast, -1.2, turn.sin() * fast);
            // Seconds until it reaches the floor, from deep = 1.2 t + 4.9 t².
            let end = (-1.2 + (1.44f32 + 19.6 * deep).sqrt()) / 9.8;
            let s = t.fract() * end * 1.18;
            if s > end {
                // It has landed: a small crown.
                let foot = V(h.p.0 + v.0 * end, h.floor + 0.03, h.p.2 + v.2 * end);
                let a = (s - end) / (end * 0.18);
                sprite(b, camera.right, foot + Y * (0.03 * a), (0.035 + 0.05 * a, 0.018 + 0.02 * a), 3., color, 0.4 * (1. - a));
                continue;
            }
            let at = h.p + v * s - Y * (4.9 * s * s);
            let speed = v - Y * (9.8 * s);
            let along = speed.unit() * (0.012 * speed.len()).min(0.09);
            let edge = armor::cross(along, at - camera.eye).unit() * 0.0055;
            b.tex(skin::FLARE, 3., 0.);
            b.color(color, 0.75);
            for (p, side) in [(at - along, -1.), (at + along, -1.), (at + along, 1.), (at - along, 1.)] {
                b.normal(0., side * 0.9, 0.);
                b.vertex(p + edge * side);
            }
        }
    }
}

/// Most marks the shaders know at a time. Must match MARKS in lighting.glsl.
pub(super) const MARKS: usize = 16;
/// Marks on the scenery: middle and how far it fades out, half the size of what lies
/// inside, and how burnt (x), wet (y) and red-hot (z) it is.
pub(super) type Marks = [[[f32; 4]; MARKS]; 3];

/// The marks that matter most from here. An unused entry has no size and comes last.
pub(super) fn marks(g: &Game, eye: V) -> (Marks, usize) {
    let mut all: Vec<(f32, [[f32; 4]; 3])> = Vec::new();
    let mut add = |p: V, fade: f32, h: V, what: [f32; 4]| {
        let far = (p - eye).len() - h.len() - fade;
        if far < 70. {
            all.push((far, [[p.0, p.1, p.2, fade], [h.0, h.1, h.2, 0.], what]));
        }
    };
    for (p, r) in &g.scars {
        add(*p, r * 0.8, V(r * 0.2, 0.02, r * 0.2), [0.9, 0., 0., 0.]);
    }
    // Where the electric arc went in. Only the nearest few, there is little room here.
    let mut burns: Vec<&crate::arc::Burn> = g.burns.iter().collect();
    burns.sort_by(|a, b| (a.p - eye).len().total_cmp(&(b.p - eye).len()));
    for b in burns.into_iter().take(7) {
        add(b.p, 0.05 + 0.085 * b.deep, O, [0.35 + 0.60 * b.deep, 0., 0., 0.]);
    }
    for (f, &s) in blaze::fuels().iter().zip(&g.singe) {
        if s > 1. {
            add(f.p + Y * f.h.1, 0.55, f.h, [(s - 1.).min(1.).sqrt(), 0., 0., 0.]);
        }
    }
    for f in &g.fires {
        // Glowing underneath the flames.
        add(f.mid(), 0.3, f.h, [0., 0., f.vigor(), 0.]);
    }
    if g.nozzles.iter().any(|n| n.soak > 0.) {
        for (h, n) in sprinkle::heads().iter().zip(&g.nozzles).filter(|(_, n)| n.soak > 0.02) {
            add(V(h.p.0, h.floor, h.p.2), sprinkle::REACH * 1.05, O, [0., (n.soak * 1.6).min(1.), 0., 0.]);
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = [[[0.; 4]; MARKS]; 3];
    let n = all.len().min(MARKS);
    for (i, (_, m)) in all.into_iter().take(MARKS).enumerate() {
        for k in 0..3 {
            out[k][i] = m[k];
        }
    }
    (out, n)
}

/// The nozzles in the ceilings, and the red pipes that feed them. Part of the scenery.
pub(super) fn pipes(b: &mut Builder, l: &Level) {
    use fittings::{Paint, skin::PLATE};
    const RED: u32 = 0x5c1712;
    let heads = sprinkle::heads();
    for h in heads {
        let p = h.p;
        // A plate, a stub, and the frame around the glass bulb that heat breaks.
        b.rod(p, p - Y * 0.012, 0.045, PLATE, 0x8a8f94);
        b.rod(p - Y * 0.01, p - Y * 0.075, 0.017, PLATE, RED);
        for x in [-0.016, 0.016] {
            b.brick(p + V(x, -0.095, 0.), V(0.005, 0.045, 0.010), Paint(PLATE, 0x9a7d3c, 1.));
        }
        b.rod(p - Y * 0.078, p - Y * 0.112, 0.004, PLATE, 0xb02018);
        b.rod(p - Y * 0.116, p - Y * 0.121, 0.026, PLATE, 0x9a7d3c);
        // The pipe to the next one in the row, if nothing hangs in between. Offices and
        // homes hide theirs above the ceiling.
        if h.floor > 0.1 && h.floor < 14.5 || h.floor > 19. {
            continue;
        }
        let next = heads.iter().find(|q| (q.p - p - X * sprinkle::GRID).len() < 0.05);
        let Some(q) = next else { continue };
        let (from, to) = (p - Y * 0.045, q.p - Y * 0.045);
        let hull = Block { p: (from + to) * 0.5, h: V(sprinkle::GRID * 0.5, 0.035, 0.035), kind: Kind::City };
        let lamp = l.lamps.iter().any(|q| Block { p: q.p, h: V(0.75, 0.3, 0.3), kind: Kind::City }.overlaps(hull));
        if lamp || l.w.iter().any(|s| s.overlaps(hull)) {
            continue;
        }
        b.rod(from, to, 0.021, PLATE, RED);
        for t in [0.02, 0.5, 0.98] {
            let at = from + (to - from) * t;
            b.rod(at - X * 0.03, at + X * 0.03, 0.029, PLATE, 0x45110e);
        }
    }
}

//! What the loads of loads.rs look like: the rope or chain, what hangs on it, and the
//! pieces that are left when it has come down.
//!
//! Every model is built once around the point it hangs from, with everything below
//! that at negative heights. Hall::loads in hall.rs then moves it to where the load is
//! at that moment, and tilts it the way the cable leans.
use super::*;
use crate::loads::{Load, Rig, RIGS};
use fittings::{skin::*, Builder, Paint};
use mesh::{cross, tube};
use std::f32::consts::TAU;

const DARK: Paint = Paint(PLATE, 0x1c2025, 0.9);
const FRAME: Paint = Paint(PLATE, 0x3a4149, 0.9);
const BRASS: Paint = Paint(PLATE, 0x8a6a34, 0.45);
/// Planks that have been out in the rain for years.
const PLANK: Paint = Paint(WOOD, 0x5b4530, 1.);
const HAZARD: Paint = Paint(PLATE, 0xa9781c, 0.9);

/// The parts of one load.
pub(super) struct Gear {
    /// From the hook down to the load, and what is left of it when it was cut.
    pub rope: Mesh,
    pub stub: Mesh,
    /// The load, hanging from the middle of its top.
    pub body: Mesh,
    /// The magnet that stays on the chain when its load has dropped.
    pub magnet: Option<Mesh>,
    /// The pieces, on the floor around the middle.
    pub wreck: Mesh,
}
pub(super) unsafe fn gear(legacy: bool) -> Vec<Gear> {
    RIGS.iter()
        .map(|rig| {
            let build = |make: fn(&mut Kit), shade: f32| {
                Mesh::build(legacy, |b| make(&mut Kit { b, shade }))
            };
            // The cargo is out in the rain, the others hang indoors.
            let shade = if rig.what == Load::Cargo { 0. } else { 1. };
            let (body, wreck): (fn(&mut Kit), fn(&mut Kit)) = match rig.what {
                Load::Cargo => (cargo, broken_cargo),
                Load::Scrap => (scrap, broken_scrap),
                Load::Chandelier => (chandelier, broken_chandelier),
                Load::Vials => (vials, broken_vials),
            };
            Gear {
                rope: Mesh::build(legacy, |b| rope(&mut Kit { b, shade }, rig, rig.long - top(rig.what))),
                stub: Mesh::build(legacy, |b| {
                    let k = &mut Kit { b, shade };
                    rope(k, rig, 0.55);
                    // The strands have come apart.
                    for i in 0..5 {
                        let (s, c) = (i as f32 * 1.26).sin_cos();
                        k.rod(V(0., -0.55, 0.), V(s * 0.05, -0.68 - 0.03 * c, c * 0.05), 0.004, 0x4a5058, 5);
                    }
                }),
                body: build(body, shade),
                magnet: rig.magnet.map(|_| build(magnet, shade)),
                wreck: build(wreck, shade),
            }
        })
        .collect()
}
/// How far above the solid the slings of a load come together.
fn top(what: Load) -> f32 {
    match what {
        Load::Cargo => 0.85,
        Load::Vials => 0.5,
        Load::Scrap => 0.16,
        Load::Chandelier => 0.02,
    }
}

/// Lamps take their brightness from their colour alone, so mix both into one.
fn dimmed(Paint(skin, tint, gloss): Paint) -> Paint {
    if skin != GLOW {
        return Paint(skin, tint, gloss);
    }
    // The shader sees the colour raised to 2.2.
    let part = |shift: u32| (((tint >> shift) & 255) as f32 * gloss.powf(1. / 2.2)).min(255.) as u32;
    Paint(skin, part(16) << 16 | part(8) << 8 | part(0), 1.)
}

/// A few tools to put together a model from boxes, rods and tilted boards.
struct Kit<'a> {
    b: &'a mut Batch,
    /// 0 under the open sky, 1 indoors.
    shade: f32,
}
impl Kit<'_> {
    fn paint(&mut self, paint: Paint) {
        let Paint(skin, tint, gloss) = dimmed(paint);
        self.b.tex(skin, self.shade, 0.);
        self.b.color(tint, gloss);
    }
    fn brick(&mut self, mid: V, size: V, paint: Paint) {
        self.paint(paint);
        box_faces(self.b, mid, size);
    }
    /// A box from its lowest to its highest corner.
    fn slab(&mut self, low: V, high: V, paint: Paint) {
        self.brick((low + high) * 0.5, high - low, paint);
    }
    fn rod(&mut self, a: V, b: V, r: f32, tint: u32, n: usize) {
        self.b.tex(PLATE, self.shade, 0.);
        tube(self.b, a, b, r, r, tint, n);
    }
    /// The same in any skin, and it may end in a point.
    fn cone(&mut self, a: V, b: V, (r, end): (f32, f32), paint: Paint, n: usize) {
        let Paint(skin, tint, gloss) = dimmed(paint);
        self.b.tex(skin, self.shade, 0.);
        let first = self.b.count();
        tube(self.b, a, b, r, end, tint, n);
        self.b.gloss(first, gloss);
    }
    /// A box at any angle: its middle and three half edges.
    fn board(&mut self, mid: V, [a, b, c]: [V; 3], paint: Paint) {
        self.paint(paint);
        for (u, v, n) in [(a, b, c), (b, c, a), (c, a, b)] {
            let mut out = cross(u, v).unit();
            if out.dot(n) < 0. {
                out = out * -1.;
            }
            for s in [1., -1.] {
                self.b.normal(out.0 * s, out.1 * s, out.2 * s);
                self.b.quad(mid + n * s - u - v, u * 2., v * 2.);
            }
        }
    }
    /// A ring around `mid`, in the plane of `x` and `y`.
    fn ring(&mut self, mid: V, x: V, y: V, r: f32, thick: f32, tint: u32, n: i32) {
        let at = |k: i32| {
            let (s, c) = (k as f32 * TAU / n as f32).sin_cos();
            mid + x * (c * r) + y * (s * r)
        };
        for k in 0..n {
            self.rod(at(k), at(k + 1), thick, tint, 7);
        }
    }
    /// Stencilled words, `size` a seventh of their height, from the upper left corner.
    fn words(&mut self, p: V, right: V, s: &str, size: f32, paint: Paint) {
        let n = V(-right.2, 0., right.0);
        self.paint(paint);
        self.b.normal(n.0, n.1, n.2);
        glyphs(O, s, size, -size, |q, u, v| {
            self.b.quad(p + right * q.0 + Y * q.1, right * u.0, v);
        });
    }
    /// A wooden crate: planks between four posts, and a brace across the sides.
    fn crate_(&mut self, low: V, high: V, tint: u32) {
        let paint = Paint(WOOD, tint, 1.);
        let dark = Paint(WOOD, tint - 0x141210, 1.);
        let inset = V(0.022, 0.012, 0.022);
        self.slab(low + inset, high - inset, dark);
        let size = high - low;
        let rows = (size.1 / 0.13).round().max(3.) as i32;
        for (axis, side) in [(X, Z), (Z, X)] {
            for s in [0., 1.] {
                let out = low + side * (size.dot(side) * s) + side * (0.011 * (1. - 2. * s));
                for k in 0..rows {
                    let y = size.1 * (k as f32 + 0.5) / rows as f32;
                    let mid = out + axis * (size.dot(axis) * 0.5) + Y * y;
                    self.brick(mid, axis * size.dot(axis) + side * 0.022 + Y * (size.1 / rows as f32 - 0.012), paint);
                }
                // The frame on the outside.
                let far = out + side * (0.018 * (2. * s - 1.));
                for t in [0.045, size.dot(axis) - 0.045] {
                    self.brick(far + axis * t + Y * (size.1 * 0.5), axis * 0.085 + side * 0.018 + Y * size.1, paint);
                }
                for y in [0.05, size.1 - 0.05] {
                    self.brick(far + axis * (size.dot(axis) * 0.5) + Y * y, axis * (size.dot(axis) - 0.17) + side * 0.017 + Y * 0.08, paint);
                }
            }
        }
    }
}
/// Dice that always fall the same way: -0.5 to 0.5.
fn dice(seed: i32) -> impl Fn(i32) -> f32 {
    move |j| rand(seed * 53 + j * 7 + 11) - 0.5
}

/// Steel rope for the long ones, a chain for the short ones.
fn rope(k: &mut Kit, rig: &Rig, long: f32) {
    match rig.what {
        Load::Cargo | Load::Vials => {
            // Two strands that wind around each other, so it catches the light.
            let steps = (long / 0.16).ceil() as i32;
            let at = |i: i32, turn: f32| {
                let (s, c) = (i as f32 * 0.9 + turn).sin_cos();
                V(c * 0.009, -long * i as f32 / steps as f32, s * 0.009)
            };
            for i in 0..steps {
                for turn in [0., TAU * 0.5] {
                    k.rod(at(i, turn), at(i + 1, turn), 0.012, 0x59616a, 5);
                }
            }
        }
        _ => {
            let (tint, size) = if rig.what == Load::Chandelier { (0x7d6030, 0.055) } else { (0x3d4248, 0.075) };
            let links = (long / (size * 1.35)).round() as i32;
            for i in 0..links {
                let mid = Y * (-long * (i as f32 + 0.5) / links as f32);
                let side = if i % 2 == 0 { X } else { Z } * (size * 0.36);
                let tall = Y * (size * 0.62);
                let ends = [mid - tall + side, mid + tall + side, mid + tall - side, mid - tall - side];
                for j in 0..4 {
                    k.rod(ends[j], ends[(j + 1) % 4], size * 0.13, tint, 5);
                }
            }
        }
    }
}

// --- cargo ------------------------------------------------------------------

fn pallet(k: &mut Kit, y: f32) {
    for x in [-0.72, 0., 0.72] {
        k.slab(V(x - 0.06, y, -0.72), V(x + 0.06, y + 0.09, 0.72), PLANK);
    }
    for i in 0..7 {
        let z = -0.66 + i as f32 * 0.22;
        k.slab(V(-0.82, y + 0.09, z - 0.085), V(0.82, y + 0.115, z + 0.085), Paint(WOOD, if i % 3 == 1 { 0x4e3a28 } else { 0x63492f }, 1.));
    }
}
fn cargo(k: &mut Kit) {
    pallet(k, -1.4);
    let floor = -1.285;
    k.crate_(V(-0.78, floor, -0.70), V(-0.03, -0.50, 0.06), 0x6a5036);
    k.crate_(V(0.03, floor, -0.70), V(0.78, -0.32, -0.04), 0x5d4a35);
    // Two steel boxes, and a bundle in plastic sheet.
    for (low, high, tint) in [
        (V(-0.76, floor, 0.12), V(-0.10, -0.72, 0.70), 0x3f4a3e),
        (V(-0.70, -0.72, 0.16), V(-0.16, -0.36, 0.66), 0x4b3b30),
    ] {
        k.slab(low, high, Paint(PLATE, tint, 0.9));
        for y in [low.1 + 0.05, high.1 - 0.05] {
            k.slab(V(low.0 - 0.012, y - 0.02, low.2 - 0.012), V(high.0 + 0.012, y + 0.02, high.2 + 0.012), DARK);
        }
        k.brick(V((low.0 + high.0) * 0.5, high.1 - 0.12, high.2 + 0.012), V(0.12, 0.07, 0.03), FRAME);
    }
    k.slab(V(-0.02, floor, 0.02), V(0.76, -0.66, 0.70), Paint(PLASTER, 0x70767a, 3.5));
    k.slab(V(0.04, -0.66, 0.08), V(0.70, -0.40, 0.64), Paint(PLASTER, 0x868268, 3.9));
    k.crate_(V(-0.66, -0.50, -0.62), V(-0.10, -0.04, -0.06), 0x72573b);
    k.slab(V(0.12, -0.32, -0.62), V(0.70, -0.06, -0.14), Paint(PLASTER, 0x8a7a5c, 4.));
    let ink = Paint(PLATE, 0x15120e, 1.);
    k.words(V(-0.10, -0.80, -0.725), X * -1., "MNEMOS", 0.013, ink);
    k.words(V(0.72, -0.72, -0.725), X * -1., "FRAGILE", 0.013, ink);
    k.words(V(0.10, -0.86, 0.708), X, "CELLS X40", 0.010, ink);
    // The net: ropes over the top and down the sides, tied to the pallet.
    let rope = 0x5e5a44;
    let peak = [-0.02, -0.03, -0.30, -0.32];
    for i in 0..5 {
        let t = -0.62 + i as f32 * 0.31;
        let high = |a: f32, b: f32| if b < 0. { peak[(a > 0.) as usize] } else { peak[2 + (a > 0.) as usize] } + 0.015;
        let mut x = [V(t, -1.28, -0.75), V(t, high(t, -1.) - 0.06, -0.75), V(t, high(t, -1.), -0.60), V(t, high(t, 1.), 0.60), V(t, high(t, 1.) - 0.1, 0.735), V(t, -1.28, 0.735)];
        for w in x.windows(2) {
            k.rod(w[0], w[1], 0.011, rope, 5);
        }
        x = [V(-0.815, -1.28, t), V(-0.815, high(-1., t) - 0.06, t), V(-0.66, high(-1., t), t), V(0.66, high(1., t), t), V(0.815, high(1., t) - 0.06, t), V(0.815, -1.28, t)];
        for w in x.windows(2) {
            k.rod(w[0], w[1], 0.011, rope, 5);
        }
        for (a, b) in [(V(-0.815, 0., -0.75), V(0.815, 0., -0.75)), (V(-0.815, 0., 0.735), V(0.815, 0., 0.735)), (V(-0.815, 0., -0.75), V(-0.815, 0., 0.735)), (V(0.815, 0., -0.75), V(0.815, 0., 0.735))] {
            let y = Y * (-1.2 + i as f32 * 0.2);
            k.rod(a + y, b + y, 0.009, rope, 5);
        }
    }
    // Four slings up to the hook.
    let peak = V(0., top(Load::Cargo), 0.);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let foot = V(x * 0.80, -1.34, z * 0.70);
        let edge = V(x * 0.83, -0.16, z * 0.76);
        k.rod(foot, edge, 0.014, 0x4a5058, 6);
        k.rod(edge, peak - Y * 0.12, 0.014, 0x4a5058, 6);
        k.brick(foot, V(0.09, 0.09, 0.09), FRAME);
        // A marker light on every corner, as for anything that hangs over a street.
        k.brick(foot + V(x * 0.02, -0.02, z * 0.065), V(0.05, 0.03, 0.02), Paint(GLOW, 0xff9a30, 0.9));
    }
    k.ring(peak - Y * 0.07, X, Y, 0.075, 0.018, 0x8a8f94, 12);
    k.brick(peak + Y * 0.06, V(0.10, 0.14, 0.07), HAZARD);
}
/// Boards that lie where they fell.
fn litter_boards(k: &mut Kit, count: i32, wide: f32, tints: &[u32]) {
    for i in 0..count {
        let r = dice(i + 300);
        let (s, c) = (r(1) * TAU).sin_cos();
        let (t, u) = (r(2) * TAU).sin_cos();
        let out = (r(3) + 0.5).sqrt() * wide;
        let along = V(c, r(4) * 0.22, s).unit();
        let across = cross(along, Y).unit();
        let up = cross(across, along);
        let long = 0.16 + 0.32 * (r(5) + 0.5);
        let y = 0.03 + 0.20 * (1. - out / wide).max(0.) * (r(6) + 0.5) + along.1.abs() * long;
        k.board(V(t * out, y, u * out), [along * long, across * (0.035 + 0.04 * (r(7) + 0.5)), up * 0.011], Paint(WOOD, tints[i as usize % tints.len()], 1.));
    }
}
/// A rope that has fallen down in loops.
fn coil(k: &mut Kit, at: V, tint: u32, thick: f32) {
    let spot = |i: i32| {
        let t = i as f32 * 0.42;
        let r = 0.30 + 0.16 * (t * 0.37).sin() + t * 0.012;
        at + V((t * 1.03).cos() * r, 0.02 + 0.03 * (t * 1.9).sin().abs(), t.sin() * r * 1.2)
    };
    for i in 0..58 {
        k.rod(spot(i), spot(i + 1), thick, tint, 5);
    }
}
fn broken_cargo(k: &mut Kit) {
    litter_boards(k, 46, 1.35, &[0x6a5036, 0x5d4a35, 0x72573b, 0x4e3a28]);
    // Half the pallet is still in one piece.
    let (a, b) = (V(0.96, 0.10, 0.26), V(-0.26, 0.05, 0.96));
    let up = cross(b, a).unit();
    for i in 0..5 {
        let mid = V(-0.12, 0.12, -0.1) + b * (-0.44 + i as f32 * 0.22);
        k.board(mid, [a * 0.66, b * 0.08, up * 0.012], PLANK);
    }
    k.board(V(-0.12, 0.05, -0.1), [a * 0.05, b * 0.60, up * 0.045], PLANK);
    // One steel box survived, the other did not.
    let (u, v) = (V(0.86, 0.14, 0.48), V(-0.48, 0., 0.86));
    let w = cross(v, u).unit();
    k.board(V(0.45, 0.27, 0.3), [u * 0.33, v * 0.27, w * 0.2], Paint(PLATE, 0x3f4a3e, 0.9));
    k.board(V(0.45, 0.27, 0.3), [u * 0.34, v * 0.28, w * 0.03], DARK);
    k.board(V(-0.62, 0.10, 0.42), [V(0.3, 0.05, 0.1), V(-0.08, 0., 0.25), V(0., 0.05, 0.)], Paint(PLATE, 0x4b3b30, 0.9));
    k.board(V(-0.5, 0.12, -0.62), [V(0.24, 0.02, -0.12), V(0.12, 0., 0.24), V(0., 0.11, 0.)], Paint(PLASTER, 0x8a7a5c, 4.));
    k.board(V(0.75, 0.09, -0.55), [V(0.20, 0., 0.14), V(-0.12, 0.03, 0.2), V(0., 0.08, 0.)], Paint(PLASTER, 0x70767a, 3.5));
    coil(k, V(0.1, 0.12, -0.2), 0x59616a, 0.012);
    coil(k, V(-0.35, 0.05, 0.5), 0x5e5a44, 0.011);
}

// --- magnet and scrap -------------------------------------------------------

fn magnet(k: &mut Kit) {
    // Hangs from three short bars, with the wires spliced in from above.
    for i in 0..3 {
        let (s, c) = (i as f32 * TAU / 3.).sin_cos();
        k.rod(Y * 0.16, V(c * 0.34, -0.04, s * 0.34), 0.016, 0x3d4248, 6);
    }
    k.cone(Y * -0.02, Y * -0.10, (0.30, 0.44), Paint(PLATE, 0x343a41, 0.9), 24);
    k.cone(Y * -0.10, Y * -0.25, (0.50, 0.50), Paint(PLATE, 0x8c6418, 1.), 28);
    for i in 0..14 {
        // Black stripes on the yellow rim, most of them worn off.
        if i % 5 == 3 {
            continue;
        }
        let (s, c) = (i as f32 * TAU / 14.).sin_cos();
        let (out, side) = (V(c, 0., s), V(-s, 0., c));
        k.board(out * 0.496 - Y * 0.175, [side * 0.045 + Y * 0.02, Y * 0.062, out * 0.006], DARK);
    }
    k.cone(Y * -0.25, Y * -0.29, (0.47, 0.40), DARK, 24);
    k.ring(Y * -0.262, X, Z, 0.485, 0.012, 0x20252b, 24);
    // The lamp that says it is on.
    for i in 0..3 {
        let (s, c) = (i as f32 * TAU / 3. + 0.6).sin_cos();
        k.cone(V(c * 0.37, -0.09, s * 0.37), V(c * 0.37, -0.03, s * 0.37), (0.034, 0.030), FRAME, 8);
        k.cone(V(c * 0.37, -0.03, s * 0.37), V(c * 0.37, 0.01, s * 0.37), (0.026, 0.018), Paint(GLOW, 0xff7a20, 0.9), 8);
    }
    let wire = |i: i32| V(0.05 + 0.03 * (i as f32 * 1.3).sin(), i as f32 * 0.12, 0.05 + 0.02 * (i as f32 * 1.7).cos());
    for i in 0..13 {
        k.rod(wire(i), wire(i + 1), 0.011, 0x111315, 5);
    }
}
/// Bent sheet, pipes and plates, packed into a lump `r` metres wide between two heights.
fn junk(k: &mut Kit, count: i32, r: f32, high: f32, low: f32, seed: i32) {
    const RUST: [u32; 7] = [0x5a3a28, 0x6b4a34, 0x3a3f45, 0x2c2e30, 0x4d3328, 0x465058, 0x5e5648];
    for i in 0..count {
        let d = dice(i + seed);
        let tint = RUST[(i + seed) as usize % RUST.len()];
        let t = (i as f32 + 0.5) / count as f32;
        let y = high + (low - high) * t;
        // Widest in the upper half, ragged below.
        let wide = r * (1. - 0.55 * t * t);
        let (s, c) = (d(1) * TAU).sin_cos();
        let mid = V(c, 0., s) * (wide * 0.62 * (d(2) + 0.5).sqrt()) + Y * y;
        let a = V(d(3), d(4) * 0.7, d(5)).unit();
        let b = cross(a, V(d(6), d(7), d(8) + 0.1).unit()).unit();
        let n = cross(a, b);
        match i % 5 {
            // Pipes that stick out.
            0 => {
                let half = a * (0.24 + 0.2 * (d(9) + 0.5));
                k.cone(mid - half, mid + half, (0.028, 0.028), Paint(PLATE, tint, 1.1), 9);
            }
            // Crumpled sheet: two plates with a fold between them.
            1 | 2 => {
                let (u, v) = (0.16 + 0.1 * (d(9) + 0.5), 0.10 + 0.1 * (d(10) + 0.5));
                k.board(mid, [a * u, b * v, n * 0.006], Paint(if i % 2 == 0 { PLATE } else { RIBBED }, tint, 1.1));
                let fold = (b * 0.7 + n * 0.7).unit();
                k.board(mid + b * v + fold * (v * 0.6), [a * u, fold * (v * 0.6), cross(a, fold) * 0.006], Paint(PLATE, tint, 1.1));
            }
            // Blocks: motors, castings.
            3 => {
                let u = 0.09 + 0.08 * (d(9) + 0.5);
                k.board(mid, [a * u, b * (u * 0.8), n * (u * 0.7)], Paint(PLATE, tint, 1.));
                k.cone(mid + a * u, mid + a * (u + 0.06), (u * 0.5, u * 0.4), DARK, 10);
            }
            // A gear or a rim.
            _ => {
                let u = 0.10 + 0.07 * (d(9) + 0.5);
                k.cone(mid - n * 0.02, mid + n * 0.02, (u, u), Paint(PLATE, tint, 1.), 14);
                k.cone(mid - n * 0.03, mid + n * 0.03, (u * 0.3, u * 0.3), DARK, 8);
            }
        }
    }
}
fn scrap(k: &mut Kit) {
    junk(k, 64, 0.62, -0.31, -1.12, 40);
}
fn broken_scrap(k: &mut Kit) {
    junk(k, 40, 0.85, 0.30, 0.06, 140);
    junk(k, 34, 1.45, 0.07, 0.04, 240);
}

// --- the chandelier ---------------------------------------------------------

/// Radius and height of the three rings, and how many lights stand on each.
const HOOPS: [(f32, f32, i32); 3] = [(0.30, -0.18, 6), (0.56, -0.38, 11), (0.80, -0.60, 17)];

fn chandelier(k: &mut Kit) {
    k.cone(Y * 0.04, Y * -0.10, (0.05, 0.09), BRASS, 14);
    k.cone(Y * -0.10, Y * -0.62, (0.035, 0.05), BRASS, 12);
    k.cone(Y * -0.62, Y * -0.82, (0.07, 0.), BRASS, 12);
    for (n, (r, y, count)) in HOOPS.into_iter().enumerate() {
        k.ring(Y * y, X, Z, r, 0.016, BRASS.1, 30);
        k.ring(Y * (y - 0.045), X, Z, r - 0.012, 0.007, BRASS.1, 30);
        for i in 0..6 {
            let (s, c) = (i as f32 * TAU / 6. + n as f32 * 0.5).sin_cos();
            k.rod(Y * (y + 0.12), V(c * r, y, s * r), 0.009, BRASS.1, 6);
        }
        for i in 0..count {
            let (s, c) = (i as f32 * TAU / count as f32).sin_cos();
            let foot = V(c * r, y, s * r);
            // Not candles: vials, like everything else in this house.
            k.cone(foot, foot + Y * 0.045, (0.026, 0.019), BRASS, 8);
            let warm = [0xffd8a0, 0xffc987, 0xffe3bd][(i % 3) as usize];
            k.cone(foot + Y * 0.045, foot + Y * 0.15, (0.013, 0.011), Paint(GLOW, warm, 0.75), 7);
            k.cone(foot + Y * 0.15, foot + Y * 0.17, (0.013, 0.), BRASS, 7);
            // And cut glass below, between the lights.
            let (s, c) = ((i as f32 + 0.5) * TAU / count as f32).sin_cos();
            let drop = V(c * (r - 0.006), y - 0.05, s * (r - 0.006));
            let long = 0.07 + 0.05 * (i % 2) as f32;
            let cut = Paint(MARBLE, 0xc9d2d6, 0.12);
            k.cone(drop, drop - Y * (long * 0.4), (0.002, 0.013), cut, 6);
            k.cone(drop - Y * (long * 0.4), drop - Y * long, (0.013, 0.), cut, 6);
        }
    }
}
fn broken_chandelier(k: &mut Kit) {
    // The hoops lie on top of each other, none of them round any more.
    for (n, (r, _, count)) in HOOPS.into_iter().enumerate() {
        let tilt = [V(0.2, 0.26, 0.1), V(-0.1, 0.13, 0.22), V(0.12, 0.10, -0.1)][n];
        let (x, z) = ((X + Y * tilt.0 * 0.5).unit(), (Z * 0.86 + Y * tilt.2 * 0.4).unit());
        let mid = V(tilt.0, tilt.1 + 0.03, tilt.2);
        k.ring(mid, x, z, r, 0.016, BRASS.1, 26);
        for i in 0..count {
            let (s, c) = (i as f32 * TAU / count as f32).sin_cos();
            let at = mid + x * (c * r) + z * (s * r);
            if i % 3 != 0 {
                k.cone(at, at + V(0.03 * c, 0.10, 0.03 * s), (0.02, 0.012), BRASS, 7);
            }
        }
    }
    let lying = Y * 0.07;
    k.cone(V(-0.4, 0., -0.1) + lying, V(0.22, 0.05, 0.12) + lying, (0.05, 0.035), BRASS, 12);
    shards(k, 90, 1.5, 0xc9d2d6, None);
}
/// Splinters all over the floor, and between them, if `lit`, vials that still shine.
fn shards(k: &mut Kit, count: i32, wide: f32, tint: u32, lit: Option<[u32; 3]>) {
    for i in 0..count {
        let r = dice(i + 700);
        let (s, c) = (r(1) * TAU).sin_cos();
        let at = V(c, 0., s) * ((r(2) + 0.5).powf(0.7) * wide);
        let a = V(r(3), r(4) * 0.3, r(5)).unit() * (0.012 + 0.04 * (r(6) + 0.5));
        let b = cross(a, V(r(7) * 0.5, 1., 0.2)).unit() * (0.008 + 0.018 * (r(8) + 0.5));
        k.board(at + Y * 0.02, [a, b, Y * 0.003], Paint(MARBLE, tint, 0.12));
        if let (Some(colors), 0) = (lit, i % 4) {
            let along = V(r(9), 0., r(10)).unit() * 0.10;
            let at = V(-s, 0., c) * ((r(11) + 0.5).powf(0.6) * wide) + Y * 0.035;
            vial(k, at - along, at + along, colors[(i / 4) as usize % 3], if i % 8 == 0 { 0.5 } else { 0.12 });
        }
    }
}

// --- the cage of vials ------------------------------------------------------

/// The colours of what is in them.
const DREAMS: [u32; 3] = [0x4fd2e8, 0xe8a24f, 0xd8648a];

/// One of them, between two points.
fn vial(k: &mut Kit, a: V, b: V, color: u32, bright: f32) {
    let cap = (b - a) * 0.14;
    k.cone(a, a + cap, (0.034, 0.034), FRAME, 8);
    // The liquid stands somewhere between half and nearly full, brightest in the middle.
    let full = 0.45 + 0.4 * rand((a.0 * 911. + a.1 * 357. + a.2 * 577.) as i32);
    let (low, high) = (a + cap, b - cap);
    let top = low + (high - low) * full;
    let part = |t: f32| low + (top - low) * t;
    k.cone(part(0.), part(0.3), (0.021, 0.023), Paint(GLOW, color, bright * 0.35), 8);
    k.cone(part(0.3), part(0.8), (0.023, 0.023), Paint(GLOW, color, bright), 8);
    k.cone(part(0.8), top, (0.023, 0.022), Paint(GLOW, color, bright * 0.5), 8);
    // Clean glass above it, and two wires that hold the ends together.
    k.cone(top, high, (0.022, 0.022), Paint(MARBLE, 0x39464e, 0.1), 8);
    let side = cross(b - a, V(0.3, 0.5, 0.8)).unit() * 0.030;
    for s in [1., -1.] {
        k.rod(low + side * s, high + side * s, 0.003, 0x59616a, 4);
    }
    k.cone(b - cap, b, (0.034, 0.034), FRAME, 8);
}
fn vials(k: &mut Kit) {
    let (w, tall) = (0.77, 2.);
    // The frame.
    for x in [-w, w] {
        for z in [-w, w] {
            k.brick(V(x, -tall * 0.5, z), V(0.055, tall, 0.055), FRAME);
            // Slings.
            k.rod(V(x, 0., z), Y * (top(Load::Vials) - 0.1), 0.013, 0x4a5058, 6);
        }
        for y in [-0.03, -0.52, -1., -1.48, -1.97] {
            k.brick(V(x, y, 0.), V(0.05, 0.05, w * 2.), FRAME);
            k.brick(V(0., y, x), V(w * 2., 0.05, 0.05), FRAME);
        }
    }
    k.ring(Y * (top(Load::Vials) - 0.06), X, Y, 0.06, 0.016, 0x8a8f94, 12);
    k.brick(Y * -0.02, V(w * 2., 0.02, w * 2.), Paint(TREAD, 0x2c333b, 0.9));
    // Four racks. Not every place is taken, and not every light still works.
    for (n, y) in [-0.52f32, -1., -1.48, -1.97].into_iter().enumerate() {
        k.brick(Y * (y - 0.01), V(w * 2., 0.016, w * 2.), Paint(TREAD, 0x2c333b, 0.9));
        for i in 0..7 {
            for j in 0..7 {
                let r = dice(n as i32 * 100 + i * 7 + j);
                // Only the outer two rows can be seen.
                if (2..5).contains(&i) && (2..5).contains(&j) || r(1) < -0.38 {
                    continue;
                }
                let foot = V(-0.63 + i as f32 * 0.21 + r(2) * 0.03, y, -0.63 + j as f32 * 0.21 + r(3) * 0.03);
                let bright = if r(4) < -0.25 { 0.1 } else { 0.34 + 0.3 * (r(5) + 0.5) };
                let color = DREAMS[((r(6) + 0.5) * 2.99) as usize];
                vial(k, foot, foot + Y * (0.30 + 0.04 * r(7)), color, bright);
            }
        }
    }
    let ink = Paint(GLOW, 0xbfd6e0, 0.35);
    for (p, right) in [(V(-0.46, -1.93, 0.80), X), (V(0.46, -1.93, -0.80), X * -1.), (V(0.80, -1.93, 0.46), Z * -1.), (V(-0.80, -1.93, -0.46), Z)] {
        let n = V(-right.2, 0., right.0);
        k.board(p + right * 0.46 - Y * 0.05 - n * 0.012, [right * 0.52, Y * 0.085, n * 0.008], DARK);
        k.words(p, right, "THE FIRST HUNDRED", 0.009, ink);
    }
}
fn broken_vials(k: &mut Kit) {
    // The cage has folded to one side.
    let (x, z) = (V(0.92, 0., 0.38), V(-0.38, 0., 0.92));
    let lean = V(0.62, 0.22, 0.1);
    for i in [-1., 1.] {
        for j in [-1., 1.] {
            let foot = x * (i * 0.62) + z * (j * 0.62) + Y * 0.04;
            k.board(foot + lean * 0.6, [lean * 0.6, z * 0.028, cross(lean, z).unit() * 0.028], FRAME);
        }
        for (up, out) in [(Y * 0.04, 0.), (Y * 0.30, 0.9)] {
            let push = lean.flat() * out * 1.1;
            k.board(x * (i * 0.62) + up + push, [z * 0.66, x * 0.025, Y * 0.025], FRAME);
            k.board(z * (i * 0.62) + up + push, [x * 0.66, z * 0.025, Y * 0.025], FRAME);
        }
    }
    k.board(lean.flat() * 0.6 + Y * 0.17, [(x + Y * 0.12).unit() * 0.62, z * 0.62, Y * 0.008], Paint(TREAD, 0x2c333b, 0.9));
    shards(k, 170, 1.9, 0xa9c4cc, Some(DREAMS));
    coil(k, V(-0.3, 0.1, 0.2), 0x59616a, 0.012);
}

// --- what they hang from ----------------------------------------------------

/// The crane arm on the bridge and the plates in the ceilings. These never move, so
/// they are part of the scenery.
pub(super) fn mounts(b: &mut Builder) {
    for rig in &RIGS {
        let h = rig.hook;
        match rig.what {
            Load::Cargo => arm(b, h),
            Load::Scrap => {
                b.brick(h - Y * 0.03, V(0.46, 0.06, 0.46), DARK);
                b.brick(h - Y * 0.09, V(0.14, 0.10, 0.14), FRAME);
                // Its power comes along the ceiling.
                b.rod(h + V(0.2, -0.06, 0.), h + V(1.75, -0.06, 0.), 0.028, PLATE, 0x15181b);
            }
            Load::Chandelier => {
                b.rod(h, h - Y * 0.05, 0.20, PLATE, 0x7a5c2c);
                b.rod(h - Y * 0.05, h - Y * 0.11, 0.09, PLATE, 0x8a6a34);
            }
            Load::Vials => {
                // Below a crossing of the steel between the panes.
                b.brick(h - Y * 0.03, V(0.34, 0.06, 0.34), FRAME);
                b.rod(h - Y * 0.06, h - Y * 0.20, 0.045, PLATE, 0x59616a);
            }
        }
    }
}
fn arm(b: &mut Builder, h: V) {
    let (x, deck) = (h.0, 12.);
    let post = 1.3;
    b.brick(V(x, deck + 0.02, post), V(0.42, 0.04, 0.42), DARK);
    b.brick(V(x, deck + 0.95, post), V(0.16, 1.86, 0.16), HAZARD);
    for y in [0.32, 0.72, 1.12] {
        b.brick(V(x, deck + y, post), V(0.168, 0.12, 0.168), DARK);
    }
    // The boom, with a brace below it.
    let high = h.1 + 0.10;
    b.brick(V(x, high, (post + h.2) * 0.5 + 0.04), V(0.13, 0.16, h.2 - post + 0.42), HAZARD);
    b.rod(V(x, deck + 1.05, post + 0.06), V(x, high - 0.08, h.2 - 0.35), 0.03, PLATE, 0x3a4149);
    // A pulley at the end, and the winch on the post.
    b.rod(V(x - 0.05, h.1 + 0.02, h.2 - 0.09), V(x + 0.05, h.1 + 0.02, h.2 - 0.09), 0.09, PLATE, 0x20252b);
    b.rod(V(x - 0.20, deck + 0.95, post - 0.16), V(x + 0.20, deck + 0.95, post - 0.16), 0.10, PLATE, 0x59616a);
    for s in [-0.21, 0.21] {
        b.brick(V(x + s, deck + 0.95, post - 0.14), V(0.03, 0.30, 0.30), FRAME);
    }
    b.rod(V(x, deck + 1.04, post - 0.18), V(x, h.1 + 0.20, post - 0.10), 0.012, PLATE, 0x59616a);
    b.rod(V(x, h.1 + 0.20, post - 0.10), V(x, h.1 + 0.20, h.2 - 0.06), 0.012, PLATE, 0x59616a);
    // The floodlight, on a bracket under the edge of the platform.
    let lamp = crate::loads::FLOOD;
    b.brick(lamp + V(0.10, 0.20, 0.), V(0.04, 0.30, 0.06), FRAME);
    b.brick(lamp + V(0.0, 0.03, 0.04), V(0.10, 0.20, 0.34), DARK);
    b.brick(lamp + V(-0.056, 0.03, 0.04), V(0.012, 0.15, 0.28), Paint(GLOW, 0xffd2a0, 1.));
    // A small red light, so that nobody walks into it.
    b.brick(V(x, high + 0.10, h.2 + 0.18), V(0.05, 0.05, 0.05), Paint(GLOW, 0xff3018, 0.8));
}

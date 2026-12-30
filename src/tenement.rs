//! Lethe House and the crane, in detail. What is solid is in homes.rs; this file
//! adds shutters, windows, washing, cables, railings, lattice and neon.
//!
//! One rule helps the player: a flat that can be entered has a real door with a
//! lit number. All others are behind a steel shutter with a red seal on it.
use super::fittings::{skin::*, Builder, Paint};
use super::*;
use crate::clutter::Piece;
use crate::level::homes::{flats, Flat, BRIDGE, JIB, JIB_X, JIB_Z, LETHE, ROOF, WELL};

const FRAME: Paint = Paint(PLATE, 0x2a2f35, 1.);
const RUST: Paint = Paint(PLATE, 0x5a3d2c, 1.);
/// The crane was yellow once. Its rods count as matt paint: polished ones sparkle
/// when they are thinner than a pixel.
const YELLOW: u32 = 0x84642a;
/// The colour of the house: the sign on the roof and the numbers on the doors.
const TEAL: u32 = 0x3fd0c0;

fn chance(i: i32) -> f32 {
    ((i as f32 * 41.33).sin() * 6151.7).fract().abs()
}

pub(super) fn build(b: &mut Builder, l: &Level) {
    for f in flats() {
        front(b, f);
        outside(b, f);
    }
    facade(b);
    stairs(b);
    well(b);
    washing(b, l);
    bridge(b);
    roof(b);
    crane(b);
    books(b, l);
}

/// A flat coordinate system on a wall: `right` as seen from in front of it.
struct Face {
    p: V,
    out: V,
    right: V,
}
impl Face {
    fn new(p: V, out: V) -> Self {
        Self { p, out, right: V(out.2, 0., -out.0) }
    }
    fn at(&self, u: f32, y: f32, d: f32) -> V {
        self.p + self.right * u + Y * y + self.out * d
    }
    /// A box between two points given as (along the wall, height, distance).
    fn slab(&self, b: &mut Builder, a: (f32, f32, f32), z: (f32, f32, f32), paint: Paint) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2));
        b.slab(low, low + (q - p).abs(), paint);
    }
    /// Text with its middle at `u` and its upper edge at `y`.
    fn text(&self, b: &mut Builder, u: f32, y: f32, d: f32, s: &str, size: f32, color: u32) {
        if neon::find(s).is_none() {
            return signwriter::display(&mut self.bench(b, u, y), Z * d, s, size, color);
        }
        let wide = (s.len() as f32 * 6. - 1.) * size;
        b.letters(self.at(u - wide * 0.5, y, d), self.right, s, size, color);
    }
    /// The same with a brush.
    fn paint(&self, b: &mut Builder, u: f32, y: f32, s: &str, size: f32, tint: u32) {
        signwriter::write(&mut self.bench(b, u, y), Z * 0.012, s, size, tint, 0.5);
    }
    fn bench<'a>(&self, b: &'a mut Builder, u: f32, y: f32) -> carpenter::Bench<'a> {
        carpenter::Bench::new(b, self.at(u, y, 0.), self.out.0.atan2(self.out.2).to_degrees())
    }
}

/// The side of a flat that faces the gallery.
fn front(b: &mut Builder, f: Flat) {
    let seed = f.level as i32 * 40 + f.cell as i32;
    let w = Face::new(f.door() + f.out() * 0.1, f.out());
    // Frame around the doorway.
    for s in [-1f32, 1.] {
        w.slab(b, (s * 0.8, 0., 0.), (s * 0.92, 2.62, 0.06), FRAME);
    }
    w.slab(b, (-0.92, 2.5, 0.), (0.92, 2.64, 0.06), FRAME);
    let name = f.number();
    if f.open {
        // A lit number, and a bulb that is worth a step into the dark.
        w.slab(b, (-0.26, 2.7, 0.), (0.26, 2.94, 0.05), Paint(PLATE, 0x14181c, 1.));
        w.text(b, 0., 2.9, 0.055, &name, 0.022, TEAL);
    } else {
        // Rolled down and sealed.
        w.slab(b, (-0.8, 0.02, 0.), (0.8, 2.5, 0.025), Paint(RIBBED, [0x4a4f52, 0x54483f, 0x3f4a50][seed as usize % 3], 1.));
        w.slab(b, (-0.8, 0.02, 0.), (0.8, 0.12, 0.05), FRAME);
        w.slab(b, (-0.8, 1.2, 0.025), (0.8, 1.29, 0.032), Paint(PLASTER, 0x8c2226, 1.));
        w.slab(b, (-0.11, 1.12, 0.032), (0.11, 1.38, 0.04), Paint(PLASTER, 0x9a8f80, 1.));
        w.slab(b, (0.62, 1.42, 0.02), (0.68, 1.48, 0.05), Paint(GLOW, 0xc02a22, 1.));
        w.paint(b, 0., 2.9, &name, 0.026, 0x8a8a7c);
    }
    if let Some(p) = f.window() {
        let w = Face::new(p + f.out() * 0.1, f.out());
        for (y, t) in [(-0.72, 0.09), (0.65, 0.07)] {
            w.slab(b, (-0.84, y, 0.), (0.84, y + t, 0.09), FRAME);
        }
        for s in [-1f32, 1.] {
            w.slab(b, (s * 0.75, -0.65, 0.), (s * 0.84, 0.65, 0.06), FRAME);
        }
        if !f.open {
            w.slab(b, (-0.75, -0.65, 0.), (0.75, 0.65, 0.012), Paint(WINDOW, 0x07090b, 1.));
            for k in -3..=3 {
                b.rod(w.at(k as f32 * 0.22, -0.65, 0.05), w.at(k as f32 * 0.22, 0.65, 0.05), 0.01, PLATE, 0x3a332e);
            }
        }
    }
}

/// The side of a flat that faces the city. The east side has a tower next to it.
fn outside(b: &mut Builder, f: Flat) {
    let [x0, x1, z0, z1] = f.area();
    let (mid_x, mid_z, y) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5, f.floor() + 1.7);
    let (p, out) = match f.cell / 3 {
        0 => (V(LETHE[0] - 0.15, y, mid_z), X * -1.),
        2 => (V(mid_x, y, LETHE[2] - 0.15), Z * -1.),
        3 => (V(mid_x, y, LETHE[3] + 0.15), Z),
        _ => return,
    };
    let w = Face::new(p, out);
    let seed = f.level as i32 * 77 + f.cell as i32 * 5;
    // Sill and lintel, stained by decades of rain.
    w.slab(b, (-1.25, -0.87, 0.), (1.25, -0.75, 0.12), Paint(CONCRETE, 0x55554f, 1.));
    w.slab(b, (-1.2, 0.75, 0.), (1.2, 0.9, 0.05), Paint(CONCRETE, 0x4d4c48, 1.));
    for u in [-1.13, -0.04, 1.05] {
        w.slab(b, (u, -0.75, -0.02), (u + 0.08, 0.75, 0.03), FRAME);
    }
    if !f.open {
        // Half of the people behind these windows are still awake.
        let light = [0xc98a4a, 0x0b0d10, 0x9a6a3c, 0x0b0d10, 0x5f8f98, 0x14100c, 0xb87a48][(chance(seed) * 6.99) as usize];
        w.slab(b, (-1.1, -0.75, 0.), (1.1, 0.75, 0.012), Paint(WINDOW, light, 1.));
    }
    if chance(seed + 1) > 0.55 {
        // A box full of herbs on the sill.
        w.slab(b, (-0.9, -0.75, 0.02), (0.1, -0.58, 0.14), RUST);
        w.slab(b, (-0.85, -0.58, 0.03), (0.05, -0.42 + 0.08 * chance(seed + 2), 0.13), Paint(LEAF, 0x35502a, 1.));
    }
}

/// The outer walls as a whole: pipes, and a line of dirt below every ledge.
fn facade(b: &mut Builder) {
    let [x0, _, z0, z1] = LETHE;
    let west = x0 - 0.15;
    for (z, r, tint) in [(-41.2, 0.09, 0x4c3a30), (-33.6, 0.07, 0x3a3f45), (-28.7, 0.05, 0x5a4030), (-21.4, 0.09, 0x4c3a30), (-16.4, 0.06, 0x3a3f45), (-6.8, 0.1, 0x4c3a30)] {
        b.rod(V(west - r - 0.04, 0., z), V(west - r - 0.04, ROOF, z), r, PLATE, tint);
        for i in 0..9 {
            b.brick(V(west - r, 1.2 + 2.3 * i as f32, z), V(r * 2.6, 0.06, r * 2.8), FRAME);
        }
    }
    for x in [46.2, 53., 61.8] {
        for (z, s) in [(z0 - 0.15, -1.), (z1 + 0.15, 1.)] {
            b.rod(V(x, 0., z + s * 0.12), V(x, ROOF, z + s * 0.12), 0.08, PLATE, 0x4c3a30);
        }
    }
    // Piers between the windows.
    for z in [z0 + 0.3, -33.8, -16.2, z1 - 0.3] {
        b.slab(V(west - 0.1, 0., z - 0.3), V(west, ROOF - 0.4, z + 0.3), Paint(CONCRETE, 0x4a4a47, 1.));
    }
    // Above the gateway.
    let w = Face::new(V(west, 0., BRIDGE), X * -1.);
    w.slab(b, (-2.6, 3.7, 0.), (2.6, 4.55, 0.1), Paint(PLATE, 0x1c2126, 1.));
    if neon::find("LETHE GATE").is_some() {
        b.neon("LETHE GATE", w.at(0., 4.13, 0.105), w.right, 0.74, (TEAL, 0xe8a040));
    } else {
        w.text(b, 0., 4.42, 0.105, "LETHE HOUSE", 0.052, TEAL);
        w.text(b, 0., 3.96, 0.105, "RENT PAID IN CREDITS OR MEMORIES", 0.022, 0xc9a05a);
    }
    for s in [-1f32, 1.] {
        w.slab(b, (s * 2.3, 0., 0.), (s * 2.62, 3.7, 0.1), Paint(CONCRETE, 0x4e4f4e, 1.));
        w.slab(b, (s * 2.32, 0.1, 0.1), (s * 2.6, 1.2, 0.112), Paint(PLATE, 0x7a5a1e, 1.));
    }
    // Letter boxes on the wall of the gateway. Nobody has emptied them.
    let w = Face::new(V(46.35, 0., -22.15), Z * -1.);
    w.slab(b, (-1.6, 0.75, 0.), (1.6, 1.95, 0.02), FRAME);
    for i in 0..10 {
        for j in 0..4 {
            let (u, y) = (-1.52 + 0.305 * i as f32, 0.8 + 0.28 * j as f32);
            let tint = [0x5a5f60, 0x4c5052, 0x64594a][(chance(i * 7 + j) * 2.99) as usize];
            w.slab(b, (u, y, 0.02), (u + 0.28, y + 0.25, 0.14), Paint(PLATE, tint, 0.9));
            w.slab(b, (u + 0.05, y + 0.17, 0.14), (u + 0.23, y + 0.185, 0.143), Paint(PLATE, 0x0a0b0c, 1.));
            if chance(i * 13 + j * 5) > 0.7 {
                w.slab(b, (u + 0.06, y + 0.15, 0.13), (u + 0.21, y + 0.18, 0.2), Paint(PLASTER, 0xa8a294, 1.));
            }
        }
    }
}

/// Handrails and stringers for the four flights in the light well.
fn stairs(b: &mut Builder) {
    let [x0, x1, ..] = WELL;
    for i in 0..4 {
        let y = if i == 0 { 0. } else { FLOOR[i] };
        let east = i % 2 == 0;
        let (a, z) = if east { (x0, x1) } else { (x1, x0) };
        for side in if east { [-31.97, -30.63] } else { [-30.57, -29.33] } {
            let foot = V(a, y, side);
            let head = V(z, y + 5., side);
            for (h, r, tint) in [(1.05, 0.024, 0x6d747a), (0.55, 0.012, 0x4a5157), (-0.06, 0.06, 0x343a40)] {
                b.rod(foot + Y * h, head + Y * h, r, PLATE, tint);
            }
            for k in 0..=7 {
                let p = foot + (head - foot) * (k as f32 / 7.);
                b.rod(p, p + Y * 1.05, 0.016, PLATE, 0x4a5157);
            }
        }
        // The storey, painted next to where the stairs arrive.
        if i > 0 {
            let w = if east { Face::new(V(48.8, y, -31.9), X) } else { Face::new(V(59.2, y, -31.2), X * -1.) };
            w.paint(b, 0., 2.6, &format!("L{i}"), 0.1, 0x9a8a5e);
        }
    }
}

/// Signs, cables and pipes between the galleries.
fn well(b: &mut Builder) {
    let [x0, x1, z0, z1] = WELL;
    // Neon on the edges of the floors, facing the well.
    for (east, z, y, text, color) in [
        (false, -21.6, 4.98, "PAWN YOUR PAST", 0xe03a70),
        (true, -26., 9.98, "DREAMS BOUGHT", 0x38b8d8),
        (false, -21.8, 14.98, "NO REFUNDS", 0xd88a34),
        (true, -22.4, 19.98, "THINK OF THE RENT", 0xe03a70),
    ] {
        let w = if east { Face::new(V(x1, 0., z), X * -1.) } else { Face::new(V(x0, 0., z), X) };
        let wide = text.len() as f32 * 6. * 0.05;
        w.slab(b, (-wide * 0.5 - 0.1, y - 0.39, 0.), (wide * 0.5 + 0.1, y, 0.05), Paint(PLATE, 0x14171a, 1.));
        w.text(b, 0., y - 0.02, 0.055, text, 0.05, color);
    }
    // Shops at the bottom.
    let west = Face::new(V(48.8, 0., 0.), X);
    west.text(b, 31.2, 3.35, 0.02, "TENANT SERVICES", 0.036, 0xb8d8f0);
    west.text(b, 18.6, 3.35, 0.02, "NOODLES", 0.075, 0xe8803a);
    Face::new(V(59.2, 0., 0.), X * -1.).text(b, -24.6, 3.35, 0.02, "LAUNDRY 24H", 0.05, 0x58c8d8);
    // Rain pipes in the corners.
    for (x, z) in [(x0 + 0.13, z1 - 0.13), (x1 - 0.13, z1 - 0.13), (x1 - 0.13, -29.1)] {
        b.rod(V(x, 0., z), V(x, ROOF, z), 0.07, PLATE, 0x4c3a30);
    }
    // Cables from side to side, every one of them somebody's own idea.
    for k in 0..11 {
        let r = |n: i32| chance(k * 9 + n);
        let y = 3.6 + 15.8 * r(0);
        let (a, z) = if k % 3 == 0 {
            (V(x0 + 6.9 * r(1), y, z0 + 3.4), V(x0 + 6.9 * r(2), y + r(3), z1))
        } else {
            (V(x0, y, -28. + 9.5 * r(1)), V(x1, y + 0.8 * r(3), -28. + 9.5 * r(2)))
        };
        cable(b, a, z, 0.25 + 0.5 * r(4), 0.012 + 0.008 * r(5));
    }
    // Fairy lights around the first gallery. Somebody made an effort.
    for (a, z) in [(V(x0, 3.9, z1), V(x1, 3.9, -21.)), (V(x1, 3.9, z1), V(x0, 3.9, -23.4))] {
        bulbs(b, a, z, 0.55, 16);
    }
}

/// A cable that hangs in a curve, `sag` metres lower in the middle.
pub(super) fn cable(b: &mut Builder, a: V, z: V, sag: f32, r: f32) {
    let at = |t: f32| a + (z - a) * t - Y * (sag * 4. * t * (1. - t));
    for i in 0..8 {
        b.rod(at(i as f32 / 8.), at((i + 1) as f32 / 8.), r, PLATE, 0x15181c);
    }
}
pub(super) fn bulbs(b: &mut Builder, a: V, z: V, sag: f32, n: i32) {
    cable(b, a, z, sag, 0.008);
    for i in 1..n {
        let t = i as f32 / n as f32;
        let p = a + (z - a) * t - Y * (sag * 4. * t * (1. - t) + 0.05);
        let color = [0xe8a050, 0xd86a40, 0xe0b870, 0x57483a][(chance(i * 3 + n) * 3.99) as usize];
        b.brick(p, V(0.034, 0.05, 0.034), Paint(GLOW, color, 1.));
    }
}

/// Sheets and shirts on their lines. They hang in folds that widen downwards.
fn washing(b: &mut Builder, l: &Level) {
    for (i, s) in l.sheets.iter().enumerate().filter(|(_, s)| s.p.0 > LETHE[0]) {
        let i = i as i32;
        let tint = [0x9a968c, 0x6e3a38, 0x3c536a, 0x8c7848, 0x8a8f92, 0x4f5f4a, 0x7a6a78][(chance(i * 5) * 6.99) as usize];
        let (top, tall, wide) = (s.top(), s.h.1 * 2., s.h.0 * 2.);
        let left = s.p.0 - s.h.0;
        let folds = 28;
        // Place of the cloth, `u` across and `v` down.
        let at = |u: f32, v: f32| {
            let wave = (u * 21. + i as f32).sin() * 0.6 + (u * 9. + i as f32 * 2.).sin();
            let hem = (u * 7. + i as f32).sin() * 0.05 * v;
            V(left + wide * u, top - tall * v + hem, s.p.2 + wave * (0.012 + 0.05 * v))
        };
        b.round(s.p, V(wide, tall, 0.2), CARPET, |batch| {
            batch.color(tint, 1.);
            for k in 0..folds {
                for j in 0..3 {
                    let (u, w) = (k as f32 / folds as f32, (k + 1) as f32 / folds as f32);
                    let (v, y) = (j as f32 / 3., (j + 1) as f32 / 3.);
                    let c = [at(u, v), at(u, y), at(w, y), at(w, v)];
                    // Both sides, a finger apart. The slope of the cloth at each
                    // corner makes the folds look round.
                    for (side, order) in [(1., [0, 1, 2, 3]), (-1., [3, 2, 1, 0])] {
                        for q in order {
                            let (u, v) = ([u, u, w, w][q], [v, y, y, v][q]);
                            let across = at(u + 0.01, v) - at(u - 0.01, v);
                            let n = V(-across.2, 0., across.0).unit() * side;
                            batch.normal(n.0, n.1, n.2);
                            batch.vertex(c[q] + n * 0.006);
                        }
                    }
                }
            }
        });
        // Its line, from wall to wall or between the poles on the roof.
        let (a, z) = if top < ROOF { (WELL[0], WELL[1]) } else { (50.2, 56.2) };
        b.rod(V(a, top + 0.01, s.p.2), V(z, top + 0.01, s.p.2), 0.005, PLATE, 0x8a8a84);
        for t in [0.15, 0.85] {
            b.brick(V(left + wide * t, top + 0.01, s.p.2), V(0.015, 0.07, 0.03), Paint(WOOD, 0x8a6a48, 1.));
        }
    }
}

/// Washing machines in the laundry, and the stove of the noodle bar.
pub(super) fn appliance(b: &mut Builder, low: V, high: V) {
    let (mid, wash) = ((low + high) * 0.5, low.0 > 60.);
    let w = Face::new(V(if wash { low.0 } else { high.0 }, low.1, mid.2), if wash { X * -1. } else { X });
    let (half, tall) = ((high.2 - low.2) * 0.5, high.1 - low.1);
    if !wash {
        b.slab(low, high, Paint(PLATE, 0x4a4742, 1.));
        for i in 0..3 {
            let u = (i as f32 - 1.) * half * 0.64;
            w.slab(b, (u - 0.24, 0.1, 0.), (u + 0.24, tall - 0.25, 0.02), Paint(PLATE, 0x34322f, 1.));
            b.rod(w.at(u - 0.18, tall - 0.32, 0.05), w.at(u + 0.18, tall - 0.32, 0.05), 0.012, PLATE, 0x8a8a84);
            b.rod(w.at(u, tall - 0.12, 0.), w.at(u, tall - 0.12, 0.04), 0.025, PLATE, 0x121314);
            // A ring of blue flame under every pot.
            let p = V(mid.0, high.1, w.at(u, 0., 0.).2);
            b.round(p, V(0.5, 0.3, 0.5), GLOW, |batch| tube(batch, p, p + Y * 0.02, 0.11, 0.11, 0x2a58c8, 16));
            b.rod(p + Y * 0.04, p + Y * 0.3, 0.19, PLATE, 0x5a5650);
        }
        // Hood and its pipe.
        b.slab(V(low.0, low.1 + 1.95, low.2), V(high.0, low.1 + 2.3, high.2), Paint(PLATE, 0x57504a, 1.));
        b.rod(V(mid.0, low.1 + 2.3, mid.2), V(mid.0, low.1 + 4.5, mid.2), 0.14, PLATE, 0x57504a);
        return;
    }
    let seed = (mid.2 * 10.) as i32;
    let shell = [0x8c8d88, 0x7a8480, 0x8f8672][seed.rem_euclid(3) as usize];
    b.slab(low + V(0., 0.05, 0.01), high - V(0., 0., 0.01), Paint(PLASTER, shell, 0.8));
    w.slab(b, (0.06 - half, tall - 0.17, 0.), (half - 0.06, tall - 0.04, 0.012), Paint(PLATE, 0x2a2e30, 1.));
    w.slab(b, (half - 0.2, tall - 0.12, 0.012), (half - 0.1, tall - 0.09, 0.02), Paint(GLOW, [0x40c070, 0xc04030][(seed & 1) as usize], 1.));
    for u in [-0.22, -0.12] {
        b.rod(w.at(u, tall - 0.105, 0.), w.at(u, tall - 0.105, 0.035), 0.024, PLATE, 0x9a9c98);
    }
    // The round door: ring, glass, and something dark going round behind it.
    let eye = |d: f32| w.at(0., tall * 0.45, d);
    b.rod(eye(0.), eye(0.045), 0.25, PLATE, 0x9da1a0);
    b.rod(eye(0.03), eye(0.052), 0.19, PLATE, 0x0c1012);
    b.slab(eye(0.05) - V(0.006, 0.1, 0.13), eye(0.05) + V(0.006, -0.01, 0.12), Paint(CARPET, [0x6e3a38, 0x3c536a, 0x8c7848][seed.rem_euclid(3) as usize], 1.));
    w.slab(b, (0.21, tall * 0.45 - 0.05, 0.04), (0.27, tall * 0.45 + 0.05, 0.07), Paint(PLATE, 0x3a3f42, 1.));
}

/// Paper books on all wooden shelves. People still keep them, because nobody can
/// take back what is printed.
fn books(b: &mut Builder, l: &Level) {
    for (i, t) in l.things.iter().enumerate().filter(|(_, t)| t.item == Piece::Bookshelf) {
        let (s, c) = t.turn.sin_cos();
        let (right, out) = (V(c, 0., -s), V(s, 0., c));
        // Heights of the boards in the model.
        for (j, (y, room)) in [(0.11, 0.26), (0.39, 0.26), (0.67, 0.26), (0.96, 0.29), (1.28, 0.35), (1.66, 0.36)].into_iter().enumerate() {
            let r = |n: i32| chance(i as i32 * 31 + j as i32 * 97 + n);
            let (mut u, mut n) = (-0.58, 0);
            while u < 0.58 {
                n += 7;
                let wide = 0.02 + 0.035 * r(n);
                // Gaps, where one was lent to somebody who forgot.
                if r(n + 1) < 0.16 {
                    u += 0.06 + 0.3 * r(n + 2);
                    continue;
                }
                let (tall, deep) = (room * (0.62 + 0.33 * r(n + 3)), 0.13 + 0.05 * r(n + 4));
                let tint = [0x5a2f2a, 0x2f4a4e, 0x6a5a34, 0x3a3f52, 0x77705e, 0x3c4a32, 0x241f22][(r(n + 5) * 6.99) as usize];
                let p = t.p + right * (u + wide * 0.5) + Y * (y + tall * 0.5) + out * (0.02 + 0.06 * r(n + 6));
                // Upright, or fallen against the next one.
                let lean = if r(n + 7) > 0.88 { 0.16f32 } else { 0. };
                b.round(p, V(0.2, tall, 0.2), PLASTER, |batch| {
                    let (x, y) = (right * lean.cos() - Y * lean.sin(), Y * lean.cos() + right * lean.sin());
                    batch.color(tint, 0.9);
                    block(batch, p, x * (wide * 0.46), y * (tall * 0.5), out * (deep * 0.5));
                });
                u += wide + lean * tall;
            }
        }
    }
}
/// A box in any direction, from its middle and three half edges.
fn block(batch: &mut Batch, p: V, x: V, y: V, z: V) {
    for (a, u, v) in [(x, y, z), (y, z, x), (z, x, y)] {
        for s in [-1., 1.] {
            let n = (a * s).unit();
            batch.normal(n.0, n.1, n.2);
            batch.quad(p + a * s - u - v, u * 2., v * 2.);
        }
    }
}

/// Tin roof, posts and girders of the bridge to the market.
fn bridge(b: &mut Builder) {
    let edge = 2.16;
    b.slab(V(33.4, 3.1, BRIDGE - 2.3), V(43., 3.2, BRIDGE + 2.3), Paint(RIBBED, 0x4a4038, 1.));
    for s in [-1., 1.] {
        let z = BRIDGE + s * edge;
        for i in 0..4 {
            let x = 33.6 + 3.1 * i as f32;
            b.slab(V(x - 0.05, 0., z - 0.05), V(x + 0.05, 3.1, z + 0.05), FRAME);
            b.rod(V(x, 2.4, z), V(x, 3.1, z - s * 0.7), 0.03, PLATE, 0x343a40);
        }
        b.slab(V(33.4, 2.94, z - 0.05), V(43., 3.1, z + 0.05), FRAME);
        // Two chords below with braces between them.
        let (z, low) = (BRIDGE + s * 1.9, -2.5);
        b.rod(V(31., low, z), V(43.6, low, z), 0.12, PLATE, 0x3a3230);
        for i in 0..6 {
            let x = 31. + 2.1 * i as f32;
            b.rod(V(x, low, z), V(x + 1.05, -0.6, z), 0.07, PLATE, 0x3a3230);
            b.rod(V(x + 1.05, -0.6, z), V(x + 2.1, low, z), 0.07, PLATE, 0x3a3230);
        }
    }
    bulbs(b, V(33.4, 3., BRIDGE + 2.1), V(43., 3., BRIDGE - 2.1), 0.45, 18);
    // At the market end: a sign for people who have not been here before.
    for z in [BRIDGE - 2.35, BRIDGE + 2.35] {
        b.slab(V(31., 0., z - 0.12), V(31.24, 4.3, z + 0.12), Paint(PLATE, 0x343a41, 1.));
    }
    b.slab(V(31., 3.7, BRIDGE - 2.35), V(31.2, 4.3, BRIDGE + 2.35), Paint(PLATE, 0x1c2126, 1.));
    let w = Face::new(V(31., 0., BRIDGE), X * -1.);
    if neon::find("TO LETHE HOUSE").is_some() {
        b.neon("TO LETHE HOUSE", w.at(0., 4.0, 0.01), w.right, 0.52, (TEAL, 0xff6a3c));
    } else {
        w.text(b, 0., 4.2, 0.01, "TO LETHE HOUSE", 0.046, TEAL);
        w.text(b, 0., 3.82, 0.01, "TENANTS ONLY AFTER DARK", 0.02, 0xc85a3a);
    }
}

fn roof(b: &mut Builder) {
    // LETHE HOUSE, two metres tall, on a frame above the parapet. Two letters
    // have been dark for years.
    let (x, size) = (43.4, 0.3);
    let left = -34.4;
    let real = neon::find("LETHE HOUSE").is_some();
    if real {
        b.neon("LETHE HOUSE", V(x, 22.35, left + 9.8), Z, 1.9, (TEAL, TEAL)).fault = 0.;
    }
    for (i, c) in "LETHE HOUSE".chars().enumerate().filter(|_| !real) {
        let color = if matches!(i, 7 | 9) { 0x1a2a2a } else { TEAL };
        b.letters(V(x, 23.4, left + 6. * size * i as f32), Z, &c.to_string(), size, color);
    }
    for z in [-34.6, -30.9, -27.3, -20.2, -17.2, -14.6] {
        b.slab(V(x + 0.03, ROOF, z - 0.05), V(x + 0.13, 23.6, z + 0.05), FRAME);
        b.rod(V(x + 0.1, 22.8, z), V(x + 1.7, ROOF, z), 0.03, PLATE, 0x343a40);
    }
    for y in [21.2, 23.5] {
        b.slab(V(x + 0.03, y, -34.7), V(x + 0.09, y + 0.07, -14.5), FRAME);
    }
    // Poles for the washing, with lights along to the pigeon loft.
    for z in [-10.2, -13.] {
        for x in [50.2, 56.2] {
            b.rod(V(x, ROOF, z), V(x, 22.4, z), 0.035, PLATE, 0x5a5f62);
        }
    }
    bulbs(b, V(56.2, 22.4, -13.), V(59.7, 22.5, -11.), 0.25, 7);
    bulbs(b, V(50.2, 22.4, -13.), V(49.6, 21.9, -17.8), 0.25, 8);
    // Aerials.
    for (x, z, tall) in [(63.2, -41., 7.5), (62.3, -41.4, 5.), (44.6, -41.6, 6.2)] {
        b.rod(V(x, ROOF, z), V(x, ROOF + tall, z), 0.03, PLATE, 0x4a5157);
        for k in 0..4 {
            let (y, half) = (ROOF + tall - 0.4 - 0.5 * k as f32, 0.7 - 0.12 * k as f32);
            b.rod(V(x - half, y, z), V(x + half, y, z), 0.012, PLATE, 0x4a5157);
        }
        b.brick(V(x, ROOF + tall, z), V(0.08, 0.1, 0.08), Paint(GLOW, 0xd02a20, 1.));
    }
    // Bands around the tanks, and a ladder to each.
    for (x, z) in [(61.4, -38.8), (52.6, -39.)] {
        for y in [0.4, 1.25, 2.1] {
            let p = V(x, ROOF + 2.72 + y, z);
            b.round(p, V(2.5, 0.1, 2.5), PLATE, |batch| tube(batch, p - Y * 0.03, p + Y * 0.03, 1.225, 1.225, 0x33302c, 28));
        }
        for s in [-0.2, 0.2] {
            b.rod(V(x + s, ROOF, z + 1.65), V(x + s, ROOF + 3.6, z + 1.65), 0.018, PLATE, 0x5a5f62);
        }
        for k in 0..11 {
            let y = ROOF + 0.3 + 0.28 * k as f32;
            b.rod(V(x - 0.2, y, z + 1.65), V(x + 0.2, y, z + 1.65), 0.012, PLATE, 0x5a5f62);
        }
    }
    // The lid of the hatch above 3-03, leaning on a vent.
    b.slab(V(46.3, ROOF, -20.4), V(46.36, ROOF + 1.2, -19.1), RUST);
    for (a, z) in [(V(44.8, ROOF, -20.4), V(46.2, ROOF + 0.1, -20.3)), (V(44.8, ROOF, -19.1), V(46.2, ROOF + 0.1, -19.)), (V(44.8, ROOF, -20.4), V(44.9, ROOF + 0.1, -19.)), (V(46.1, ROOF, -20.4), V(46.2, ROOF + 0.1, -19.))] {
        b.slab(a, z, FRAME);
    }
}

fn crane(b: &mut Builder) {
    let (west, east, north, south, top) = (46.3, 47.9, -37.3, -35.7, 34.);
    // The mast: braces on all four sides.
    for (x, z) in [(west, north), (east, north), (west, south), (east, south)] {
        b.slab(V(x - 0.08, ROOF, z - 0.08), V(x + 0.08, top, z + 0.08), Paint(PLATE, YELLOW, 1.));
    }
    for k in 0..8 {
        let (y, up) = (ROOF + 1.75 * k as f32, 1.75);
        let flip = k % 2 == 0;
        for (a, z) in [
            (V(west, 0., north), V(east, 0., north)),
            (V(west, 0., south), V(east, 0., south)),
            (V(west, 0., north), V(west, 0., south)),
            (V(east, 0., north), V(east, 0., south)),
        ] {
            let (a, z) = if flip { (a, z) } else { (z, a) };
            b.rod(a + Y * y, z + Y * (y + up), 0.05, PLASTER, YELLOW);
            b.rod(a + Y * (y + up), z + Y * (y + up), 0.05, PLASTER, YELLOW);
        }
    }
    // The arm: a walkway on top, one chord below it. Behind the mast the same
    // again, shorter, with the counterweights.
    let deep = 1.5;
    for (from, to) in [(JIB_X[0], 46.3), (47.9, 55.6)] {
        let n = ((to - from) / 1.9_f32).round();
        let step = (to - from) / n;
        for k in 0..n as i32 {
            let (a, z) = (from + step * k as f32, from + step * (k + 1) as f32);
            let mid = V((a + z) * 0.5, JIB - deep, JIB_Z);
            for s in [-0.5, 0.5] {
                b.rod(V(a, JIB - 0.12, JIB_Z + s), mid, 0.05, PLASTER, YELLOW);
                b.rod(mid, V(z, JIB - 0.12, JIB_Z + s), 0.05, PLASTER, YELLOW);
                b.rod(V(a, JIB - 0.12, JIB_Z + s), V(z, JIB - 0.12, JIB_Z + s), 0.07, PLASTER, YELLOW);
            }
            if k > 0 {
                b.rod(mid - X * step, mid, 0.055, PLASTER, YELLOW);
            }
        }
    }
    b.slab(V(48.2, JIB - 0.1, JIB_Z - 0.5), V(55.6, JIB, JIB_Z + 0.5), Paint(TREAD, 0x4a4436, 1.));
    for k in 0..3 {
        let x = 53.7 + 0.63 * k as f32;
        b.slab(V(x, JIB - 2.2, -37.2), V(x + 0.58, JIB - 0.3, -35.8), Paint(CONCRETE, 0x53524d, 1.));
    }
    // Ropes instead of railings, on one side.
    for (h, r) in [(0.95, 0.01), (0.5, 0.008)] {
        b.rod(V(JIB_X[0], JIB + h, JIB_Z - 0.48), V(44.2, JIB + h, JIB_Z - 0.48), r, PLATE, 0x6a6a64);
    }
    for k in 0..=10 {
        let x = JIB_X[0] + (44.2 - JIB_X[0]) * k as f32 / 10.;
        b.rod(V(x, JIB, JIB_Z - 0.48), V(x, JIB + 0.97, JIB_Z - 0.48), 0.015, PLASTER, YELLOW);
    }
    // Stays from the top of the mast.
    let peak = V(47.1, top + 0.2, -36.5);
    for x in [23., 34., 55.] {
        for s in [-0.45, 0.45] {
            b.rod(peak, V(x, JIB, JIB_Z + s), 0.02, PLATE, 0x22262b);
        }
    }
    // The cab. Its light has been on since the job was stopped.
    b.slab(V(46.7, JIB - 0.1, -34.5), V(48.1, JIB + 0.5, -33.2), Paint(PLATE, YELLOW, 1.));
    b.slab(V(46.75, JIB + 0.5, -34.45), V(48.05, JIB + 1.7, -33.25), Paint(WINDOW, 0x6a5228, 1.));
    b.slab(V(46.65, JIB + 1.7, -34.55), V(48.15, JIB + 1.85, -33.15), Paint(PLATE, YELLOW, 1.));
    // The gallows that the hoist hangs from.
    for x in [24.2, 26.] {
        b.rod(V(x, JIB, JIB_Z - 0.45), V(x, JIB + 2.7, JIB_Z - 0.45), 0.05, PLASTER, YELLOW);
        b.rod(V(x, JIB + 2.7, JIB_Z), V(x, JIB + 2.7, -38.9), 0.05, PLASTER, YELLOW);
        b.rod(V(x, JIB + 0.2, JIB_Z - 0.45), V(x, JIB + 2.7, -37.6), 0.03, PLASTER, YELLOW);
    }
    b.rod(V(24.2, JIB + 2.7, -37.8), V(26., JIB + 2.7, -37.8), 0.06, PLASTER, YELLOW);
    // Warning lights for whatever flies by.
    for p in [V(JIB_X[0] + 0.1, JIB - 0.3, JIB_Z), V(47.1, top + 0.3, -36.5), V(55.5, JIB + 0.2, JIB_Z)] {
        b.brick(p, V(0.18, 0.18, 0.18), Paint(GLOW, 0xe0281c, 1.));
    }
}

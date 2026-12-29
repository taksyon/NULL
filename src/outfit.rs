//! What the furniture of backrooms.rs looks like.
//!
//! Every function here builds one piece from boxes, rods and tilted boards, in the
//! measures of that piece: `u` to the right along its front, `h` up and `v` out of
//! the front, all from the middle of its foot. `Bench` turns them into places in the
//! world, so a piece can stand any way round.
use super::*;
use crate::backrooms::{size, Unit, What, DECKS, UNITS};
use fittings::{skin::*, Builder, Paint};
use mesh::{cross, tube};

const DARK: Paint = Paint(PLATE, 0x1c2025, 0.9);
const FRAME: Paint = Paint(PLATE, 0x3a4149, 0.9);
const BLACK: Paint = Paint(CARPET, 0x08090a, 1.);
const STEEL: Paint = Paint(PLATE, 0x7b848c, 0.6);
/// Cardboard and paper in a building where nobody has aired for years.
const PAPER: Paint = plastic(0x9a927c, 1.);
/// Plastic, cardboard or cloth: the plaster of the walls without their joints and
/// their coat of paint. The 3 tells the shader (see hall.frag).
const fn plastic(tint: u32, gloss: f32) -> Paint {
    Paint(PLASTER, tint, gloss + 3.)
}

/// The piece that is being built.
struct Bench<'a> {
    b: &'a mut Builder,
    unit: &'a Unit,
}
impl Bench<'_> {
    fn at(&self, u: f32, h: f32, v: f32) -> V {
        self.unit.at(u, h, v)
    }
    /// The same for a direction.
    fn way(&self, u: f32, h: f32, v: f32) -> V {
        let (right, front) = self.unit.axes();
        right * u + Y * h + front * v
    }
    fn slab(&mut self, a: V, b: V, paint: Paint) {
        let (low, high) = self.unit.span(a, b);
        self.b.slab(low, high, paint);
    }
    fn brick(&mut self, mid: V, size: V, paint: Paint) {
        self.slab(mid - size * 0.5, mid + size * 0.5, paint);
    }
    fn rod(&mut self, a: V, b: V, r: f32, tint: u32) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        self.b.rod(p, q, r, PLATE, tint);
    }
    /// A cylinder of any skin, with `n` sides.
    fn drum(&mut self, a: V, b: V, (r, end): (f32, f32), skin: f32, tint: u32, n: usize) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        let size = (q - p).abs() + V(r, r, r) * 2.;
        self.b.round((p + q) * 0.5, size, skin, |batch| {
            let first = batch.count();
            tube(batch, p, q, r, end, tint, n);
            if skin == PLASTER {
                batch.gloss(first, plastic(0, 1.).2);
            }
        });
    }
    /// A box that stands at an angle: a corner and its three edges.
    fn board(&mut self, corner: V, edges: [V; 3], paint: Paint) {
        let p = self.at(corner.0, corner.1, corner.2);
        let [a, b, c] = edges.map(|e| self.way(e.0, e.1, e.2));
        let size = a.abs() + b.abs() + c.abs();
        self.b.round(p + (a + b + c) * 0.5, size, paint.0, |batch| {
            batch.color(paint.1, paint.2);
            for (u, v, n) in [(a, b, c), (b, c, a), (c, a, b)] {
                let mut out = cross(u, v).unit();
                if out.dot(n) < 0. {
                    out = out * -1.;
                }
                batch.normal(out.0, out.1, out.2);
                batch.quad(p + n, u, v);
                batch.normal(-out.0, -out.1, -out.2);
                batch.quad(p, u, v);
            }
        });
    }
    /// A ring in the plane of `x` and `y` around `mid`.
    fn ring(&mut self, mid: V, (x, y): (V, V), r: f32, thick: f32, tint: u32) {
        let (p, x, y) = (self.at(mid.0, mid.1, mid.2), self.way(x.0, x.1, x.2), self.way(y.0, y.1, y.2));
        self.b.round(p, V(r, r, r) * 2., PLATE, |batch| {
            let at = |k: i32| {
                let a = k as f32 * std::f32::consts::TAU / 18.;
                p + x * (a.cos() * r) + y * (a.sin() * r)
            };
            for k in 0..18 {
                tube(batch, at(k), at(k + 1), thick, thick, tint, 7);
            }
        });
    }
    /// Swivel castor below a corner.
    fn castor(&mut self, u: f32, v: f32, r: f32) {
        self.drum(V(u - 0.018, r, v), V(u + 0.018, r, v), (r, r), PLATE, 0x15171a, 12);
        self.brick(V(u, r * 1.9, v), V(0.03, r * 1.2, 0.03), STEEL);
    }
    /// Dice that always fall the same way for this piece and this number: 0 to 1.
    fn dice(&self) -> impl Fn(i32) -> f32 {
        let seed = self.unit.seed();
        move |i| rand(seed + i * 7)
    }
}

pub(super) fn build(b: &mut Builder) {
    for unit in UNITS {
        let mut k = Bench { b, unit };
        match unit.what {
            What::Racking { tall } => racking(&mut k, tall),
            What::Lockers => lockers(&mut k),
            What::Pump => pump(&mut k),
            What::Copier => copier(&mut k),
            What::Roller => roller(&mut k),
            What::Vault => vault(&mut k),
            What::Drape => drape(&mut k),
            What::Gurney => gurney(&mut k),
            What::Grow => grow(&mut k),
            What::Potting => potting(&mut k),
            What::Worktop => worktop(&mut k),
            What::Vending => vending(&mut k),
            What::Kitchen => kitchen(&mut k),
            What::Console => console(&mut k),
            What::Guncase => guncase(&mut k),
            What::Bunk => bunk(&mut k),
            What::Cylinders => cylinders(&mut k),
            What::Dewar => dewar(&mut k),
        }
        b.fine = false;
    }
}

/// Blue posts, orange beams, planks. The paint is off wherever a forklift was.
fn racking(k: &mut Bench, tall: bool) {
    let luck = k.dice();
    let s = size(k.unit.what);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let post = Paint(PLATE, 0x34608f, 1.);
    let beam = Paint(PLATE, 0xb05418, 1.);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.brick(V(x * (u - 0.045), s.1 * 0.5, z * (v - 0.04)), V(0.09, s.1, 0.07), post);
            k.brick(V(x * (u - 0.05), 0.006, z * (v - 0.05)), V(0.16, 0.012, 0.14), DARK);
        }
        // Lattice between the two posts of an end.
        let mut h = 0.18;
        while h + 0.5 < s.1 {
            k.rod(V(x * (u - 0.045), h, -v + 0.05), V(x * (u - 0.045), h + 0.5, v - 0.05), 0.014, 0x34608f);
            k.rod(V(x * (u - 0.045), h, -v + 0.05), V(x * (u - 0.045), h, v - 0.05), 0.014, 0x34608f);
            h += 0.62;
        }
    }
    for deck in &DECKS[..1 + tall as usize] {
        for z in [-1., 1.] {
            k.brick(V(0., deck - 0.085, z * (v - 0.035)), V(u * 2. - 0.1, 0.11, 0.05), beam);
        }
        let n = 7;
        let wide = (s.2 - 0.02) / n as f32;
        for i in 0..n {
            // Planks of slightly different age.
            let tint = [0x57452f, 0x4d3d2a, 0x5f4c36, 0x453726][(luck(i + *deck as i32 * 9) * 3.99) as usize];
            let z = -v + 0.01 + wide * (i as f32 + 0.5);
            k.brick(V(0., deck - 0.015, z), V(u * 2. - 0.02, 0.03, wide - 0.014), Paint(WOOD, tint, 1.1));
        }
        // The plate with the load it can carry, and a label for each place.
        k.b.fine = true;
        k.brick(V(-u + 0.3, deck - 0.085, v - 0.008), V(0.16, 0.08, 0.006), plastic(0xb5a03a, 1.));
        k.brick(V(0.5, deck - 0.085, v - 0.008), V(0.1, 0.06, 0.006), PAPER);
        k.brick(V(1.0, deck - 0.085, v - 0.008), V(0.1, 0.06, 0.006), PAPER);
        k.b.fine = false;
    }
}

/// Hollow steel lockers. A few are left open, with somebody's things inside.
fn lockers(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Lockers);
    let (u, v, n) = (s.0 * 0.5, s.2 * 0.5, 8);
    let wide = s.0 / n as f32;
    let hue = [0x5d7a80, 0x64806c, 0x7a7a6e][(luck(99) * 2.99) as usize];
    let body = Paint(PLATE, hue, 1.);
    k.slab(V(-u, 0., -v + 0.03), V(u, 0.1, v - 0.03), DARK);
    k.slab(V(-u, s.1 - 0.03, -v), V(u, s.1, v), body);
    k.slab(V(-u, 0.1, -0.01), V(u, s.1 - 0.03, 0.01), body);
    k.slab(V(-u, 0.1, -v + 0.02), V(u, 0.12, v - 0.02), body);
    for i in 0..=n {
        let x = (-u + wide * i as f32).clamp(-u + 0.01, u - 0.01);
        k.slab(V(x - 0.01, 0.1, -v + 0.015), V(x + 0.01, s.1 - 0.03, v - 0.015), body);
    }
    for side in [-1., 1.] {
        for i in 0..n {
            let r = |j: i32| luck(i * 13 + j + if side > 0. { 400 } else { 0 });
            let (open, tone, lost) = (r(1) > 0.84, r(2), r(3) > 0.9);
            let x = -u + wide * i as f32 + 0.012;
            let door = V(wide - 0.024, s.1 - 0.17, 0.018);
            let shade = |c: u32| {
                // Doors were replaced over the years.
                let f = 0.82 + 0.36 * tone;
                let one = |s: u32| ((((c >> s) & 255) as f32 * f) as u32).min(255) << s;
                one(16) | one(8) | one(0)
            };
            let paint = Paint(PLATE, shade(if lost { 0x8a5238 } else { hue }), 1.);
            // Turn the hinge so that the door swings out of this side.
            let angle: f32 = if open { 0.7 + 0.9 * r(4) } else { 0. };
            let (sin, cos) = angle.sin_cos();
            let along = V(cos, 0., side * sin);
            let out = V(-sin, 0., side * cos);
            let hinge = V(x, 0.12, side * (v - 0.016));
            k.board(hinge, [along * door.0, Y * door.1, out * door.2], paint);
            k.b.fine = true;
            // Slots to breathe through, a number and a handle.
            for h in [0.18, 0.215, 0.25, 1.42, 1.455, 1.49] {
                k.board(hinge + along * 0.08 + Y * h + out * 0.018, [along * (door.0 - 0.16), Y * 0.012, out * 0.002], BLACK);
            }
            k.board(hinge + along * (door.0 * 0.5 - 0.035) + Y * 1.57 + out * 0.018, [along * 0.07, Y * 0.035, out * 0.003], PAPER);
            k.board(hinge + along * (door.0 - 0.06) + Y * 0.86 + out * 0.018, [along * 0.02, Y * 0.12, out * 0.02], STEEL);
            if open {
                // A coat on a hook, and boots below.
                let c = [0x6b3f1c, 0x26303a, 0x4a4a42, 0x37291f][(r(5) * 3.99) as usize];
                let mid = x + door.0 * 0.5;
                k.board(V(mid - 0.12, 0.62, side * 0.12), [X * 0.24, Y * 0.86, Z * (side * 0.12)], Paint(CARPET, c, 1.));
                k.board(V(mid - 0.05, 1.48, side * 0.14), [X * 0.1, Y * 0.07, Z * (side * 0.05)], Paint(CARPET, c, 1.));
                k.slab(V(x, 1.6, 0.02 * side), V(x + door.0, 1.615, side * (v - 0.05)), body);
                for q in [-0.07, 0.04] {
                    k.board(V(mid + q, 0.12, side * 0.1), [X * 0.08, Y * 0.2, Z * (side * 0.1)], Paint(LEATHER, 0x1d1a17, 1.));
                    k.board(V(mid + q, 0.12, side * 0.2), [X * 0.08, Y * 0.08, Z * (side * 0.14)], Paint(LEATHER, 0x1d1a17, 1.));
                }
            } else if r(6) > 0.45 {
                // Padlock.
                k.board(hinge + along * (door.0 - 0.07) + Y * 0.8 + out * 0.018, [along * 0.035, Y * 0.04, out * 0.018], Paint(PLATE, 0x8a6c2c, 0.5));
            }
            k.b.fine = false;
        }
    }
}

fn flange(k: &mut Bench, at: V, along: V, r: f32, tint: u32) {
    k.drum(at - along * 0.025, at + along * 0.025, (r, r), PLATE, tint, 20);
}
/// Motor on the left, pump on the right, one pipe up and one out to the front.
fn pump(k: &mut Bench) {
    let s = size(What::Pump);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    k.slab(V(-u, 0., -v), V(u, 0.12, v), Paint(CONCRETE, 0x4c4a45, 1.));
    for z in [-0.24, 0.24] {
        k.brick(V(0., 0.19, z), V(s.0 - 0.2, 0.14, 0.09), DARK);
    }
    // The motor, with cooling fins around it.
    let green = 0x2f4a3c;
    k.drum(V(-1.02, 0.6, 0.), V(-0.12, 0.6, 0.), (0.27, 0.27), PLATE, green, 28);
    for i in 0..9 {
        let x = -0.9 + i as f32 * 0.085;
        k.drum(V(x, 0.6, 0.), V(x + 0.02, 0.6, 0.), (0.31, 0.31), PLATE, green, 28);
    }
    k.drum(V(-1.1, 0.6, 0.), V(-1.0, 0.6, 0.), (0.25, 0.3), PLATE, 0x23282d, 24);
    k.brick(V(-0.55, 0.92, 0.), V(0.3, 0.14, 0.24), Paint(PLATE, 0x3b4650, 0.9));
    for x in [-0.85, -0.3] {
        k.brick(V(x, 0.32, 0.), V(0.12, 0.16, 0.5), DARK);
    }
    // Guard over the shaft, in the yellow of all things that take fingers.
    k.brick(V(0.12, 0.56, 0.), V(0.42, 0.34, 0.32), Paint(PLATE, 0x927016, 1.));
    // The snail of the pump itself.
    k.drum(V(0.4, 0.58, 0.), V(0.7, 0.58, 0.), (0.36, 0.36), PLATE, 0x35506a, 30);
    k.drum(V(0.36, 0.58, 0.), V(0.42, 0.58, 0.), (0.2, 0.3), PLATE, 0x35506a, 24);
    k.brick(V(0.55, 0.22, 0.), V(0.3, 0.2, 0.4), DARK);
    // Pressure side: up to the ceiling, with a valve on the way.
    let pipe = 0x4b5661;
    let top = 4.35;
    k.drum(V(0.84, 0.58, 0.), V(0.68, 0.58, 0.), (0.13, 0.13), PLATE, pipe, 18);
    k.drum(V(0.84, 0.46, 0.), V(0.84, top, 0.), (0.12, 0.12), PLATE, pipe, 20);
    for h in [0.86, 1.34, 1.62, 3.0] {
        flange(k, V(0.84, h, 0.), Y, 0.18, 0x363d45);
    }
    k.drum(V(0.84, 1.36, 0.), V(0.84, 1.6, 0.), (0.16, 0.16), PLATE, 0x5a2a22, 18);
    k.rod(V(0.84, 1.48, 0.1), V(0.84, 1.48, 0.34), 0.018, 0x7b848c);
    k.ring(V(0.84, 1.48, 0.34), (X, Y), 0.15, 0.014, 0x7a2018);
    for (x, y) in [(0.15, 0.), (0., 0.15)] {
        k.rod(V(0.84 - x, 1.48 - y, 0.34), V(0.84 + x, 1.48 + y, 0.34), 0.009, 0x7a2018);
    }
    // Suction side: out to the front and down into the floor.
    k.drum(V(0.55, 0.42, 0.3), V(0.55, 0.42, v + 0.02), (0.1, 0.1), PLATE, pipe, 18);
    k.drum(V(0.55, 0.0, v - 0.08), V(0.55, 0.5, v - 0.08), (0.1, 0.1), PLATE, pipe, 18);
    flange(k, V(0.55, 0.14, v - 0.08), Y, 0.15, 0x363d45);
    k.b.fine = true;
    // Gauge, and a light that says it runs.
    k.drum(V(0.84, 1.1, 0.12), V(0.84, 1.1, 0.18), (0.075, 0.075), PLATE, 0x2b3036, 20);
    k.drum(V(0.84, 1.1, 0.178), V(0.84, 1.1, 0.184), (0.063, 0.063), PLASTER, 0xb9b6a8, 20);
    k.board(V(0.838, 1.095, 0.186), [V(0.045, 0.03, 0.), V(-0.004, 0.006, 0.), V(0., 0., 0.002)], Paint(PLATE, 0x9a1c14, 1.));
    k.brick(V(-0.55, 0.93, 0.122), V(0.05, 0.03, 0.01), Paint(GLOW, 0x6dff8a, 1.));
    k.b.fine = false;
}

/// Office copier, off-white once.
fn copier(k: &mut Bench) {
    let shell = plastic(0x77766c, 0.8);
    let gray = plastic(0x3c4146, 0.8);
    k.slab(V(-0.42, 0.04, -0.33), V(0.32, 0.62, 0.3), shell);
    k.slab(V(-0.42, 0., -0.3), V(0.32, 0.04, 0.27), BLACK);
    // Three drawers.
    for i in 0..3 {
        let h = 0.07 + 0.18 * i as f32;
        k.slab(V(-0.40, h, 0.3), V(0.30, h + 0.165, 0.318), shell);
        k.slab(V(-0.14, h + 0.115, 0.312), V(0.04, h + 0.145, 0.321), BLACK);
    }
    // The gap where the copies come out, still holding a few.
    k.slab(V(-0.42, 0.62, -0.33), V(-0.38, 0.86, 0.3), shell);
    k.slab(V(-0.42, 0.62, -0.33), V(0.32, 0.86, -0.28), gray);
    k.slab(V(0.24, 0.62, -0.33), V(0.32, 0.86, 0.3), shell);
    k.slab(V(-0.38, 0.62, -0.28), V(0.24, 0.635, 0.26), gray);
    k.slab(V(-0.3, 0.635, -0.2), V(0.08, 0.67, 0.12), PAPER);
    // Scanner with its lid.
    k.slab(V(-0.42, 0.86, -0.33), V(0.32, 0.98, 0.3), shell);
    k.slab(V(-0.41, 0.985, -0.32), V(0.31, 1.06, 0.27), gray);
    k.slab(V(-0.3, 1.06, -0.24), V(0.16, 1.1, 0.14), shell);
    // Finisher on the right with two trays.
    k.slab(V(0.32, 0.04, -0.28), V(0.6, 0.94, 0.24), gray);
    for h in [0.42, 0.7] {
        k.board(V(0.6, h, -0.22), [V(0.26, 0.07, 0.), V(0., 0., 0.4), V(0., 0.014, 0.)], gray);
        k.board(V(0.61, h + 0.018, -0.18), [V(0.2, 0.054, 0.), V(0., 0., 0.3), V(0., 0.02, 0.)], PAPER);
    }
    // Control panel, tilted towards whoever is waiting. It has been waiting longer.
    k.board(V(-0.3, 0.94, 0.3), [X * 0.46, V(0., 0.05, 0.16), V(0., 0.025, -0.01)], gray);
    k.board(V(-0.26, 0.973, 0.33), [X * 0.2, V(0., 0.035, 0.11), V(0., 0.004, -0.001)], Paint(SCREEN, 0xffb45a, 1.));
    k.brick(V(0.28, 0.92, 0.303), V(0.03, 0.03, 0.01), Paint(GLOW, 0xff8a2a, 1.));
}

/// One carriage of the paper archive: five boards of files on both sides, a wheel
/// at the end to push it along its rails.
fn roller(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Roller);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let paint = Paint(PLATE, 0x76857a, 1.);
    // Rails in the floor, longer than the carriage, so that neighbours share them.
    for x in [-1.05, 1.05] {
        k.brick(V(x, 0.006, 0.), V(0.07, 0.012, 1.7), Paint(PLATE, 0x5b6168, 0.5));
    }
    k.slab(V(-u, 0.02, -v + 0.03), V(u, 0.13, v - 0.03), DARK);
    for x in [-1., 1.] {
        k.slab(V(x * u, 0.1, -v), V(x * (u - 0.035), s.1, v), paint);
    }
    k.slab(V(-u, s.1 - 0.035, -v), V(u, s.1, v), paint);
    k.slab(V(-u + 0.03, 0.13, -0.015), V(u - 0.03, s.1 - 0.03, 0.015), BLACK);
    for i in 0..5 {
        let h = 0.13 + i as f32 * 0.342;
        k.slab(V(-u + 0.03, h - 0.02, -v + 0.01), V(u - 0.03, h, v - 0.01), paint);
        // What stands on it. From afar only the dark mass counts.
        for side in [-1., 1.] {
            let mut x = -u + 0.06;
            let mut j = 0;
            while x < u - 0.12 {
                let r = |n: i32| luck(j * 5 + n + i * 211 + if side > 0. { 3000 } else { 0 });
                let (wide, tall, gone) = (0.05 + 0.07 * r(0), 0.21 + 0.075 * r(1), r(2) > 0.88);
                let tint = [0x3b3026, 0x4a4436, 0x2a3336, 0x55503f, 0x35261f, 0x5f5a49][(r(3) * 5.99) as usize];
                let deep = 0.27 + 0.05 * r(4);
                if !gone {
                    let (a, z) = (0.03, 0.03 + deep);
                    k.slab(V(x, h, side * a), V(x + wide - 0.004, h + tall, side * z), plastic(tint, 1.));
                    if r(4) > 0.35 {
                        k.b.fine = true;
                        k.brick(V(x + wide * 0.5, h + tall * 0.62, side * (z + 0.001)), V(wide * 0.6, 0.05, 0.002), PAPER);
                        k.b.fine = false;
                    }
                }
                x += wide * if gone { 1.8 } else { 1. };
                j += 1;
            }
        }
    }
    // Hand wheel and label at the end that faces the door.
    let x = u + 0.05;
    k.rod(V(u, 1.02, 0.), V(x, 1.02, 0.), 0.022, 0x7b848c);
    k.ring(V(x, 1.02, 0.), (Z, Y), 0.17, 0.014, 0x22262a);
    for a in [0.5_f32, 2.6, 4.7] {
        k.rod(V(x, 1.02, 0.), V(x, 1.02 + a.sin() * 0.17, a.cos() * 0.17), 0.009, 0x7b848c);
        k.drum(V(x, 1.02 + a.sin() * 0.17, a.cos() * 0.17), V(x + 0.07, 1.02 + a.sin() * 0.17, a.cos() * 0.17), (0.016, 0.016), PLATE, 0x15171a, 10);
    }
    k.b.fine = true;
    k.brick(V(u + 0.002, 1.5, 0.), V(0.004, 0.16, 0.24), PAPER);
    for h in [1.53, 1.5, 1.47] {
        k.brick(V(u + 0.005, h, -0.02), V(0.002, 0.008, 0.14), BLACK);
    }
    k.b.fine = false;
}

/// Glass cylinders, each with an evening, a name or a face in it. Some have gone out.
fn vault(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Vault);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let frame = Paint(PLATE, 0x2a3139, 0.7);
    k.slab(V(-u, 0., -v), V(u, 0.12, v), frame);
    k.slab(V(-u, s.1 - 0.05, -v), V(u, s.1, v), frame);
    k.slab(V(-u + 0.02, 0.12, -0.02), V(u - 0.02, s.1 - 0.05, 0.02), DARK);
    for i in 0..=3 {
        let x = -u + 0.02 + (s.0 - 0.04) * i as f32 / 3.;
        k.slab(V(x - 0.02, 0.1, -v), V(x + 0.02, s.1 - 0.04, v), frame);
    }
    for row in 0..5 {
        let h = 0.12 + row as f32 * 0.335;
        if row > 0 {
            k.slab(V(-u, h - 0.025, -v + 0.01), V(u, h, v - 0.01), frame);
        }
        for side in [-1., 1.] {
            for i in 0..21 {
                let r = |n: i32| luck(i * 3 + n + row * 97 + if side > 0. { 5000 } else { 0 });
                let x = -u + 0.12 + (s.0 - 0.24) * i as f32 / 20.;
                if (i % 7 == 0 && i % 21 != 0) || r(0) > 0.94 {
                    continue; // a post, or somebody did come back
                }
                let z = side * (v - 0.1);
                let foot = V(x, h, z);
                // Two of three still hold something. Most are the blue of all that is
                // forgotten, a few are warm.
                let (skin, tint) = match r(1) {
                    a if a < 0.36 => (PLATE, 0x11181d),
                    a if a < 0.86 => (PLASMA, [0x2680a4, 0x3698b2, 0x1f5c7e][(r(2) * 2.99) as usize]),
                    a if a < 0.95 => (PLASMA, 0x9a4f14),
                    _ => (PLASMA, 0x8a2850),
                };
                // Nothing keeps for ever: every glass is filled to a different height.
                let level = if skin == PLASMA { 0.075 + 0.14 * r(2) } else { 0.03 };
                if skin == PLASMA {
                    k.drum(foot + Y * 0.03, foot + Y * level, (0.034, 0.034), skin, tint, 10);
                }
                k.drum(foot + Y * level, foot + Y * 0.23, (0.036, 0.036), PLATE, 0x1a252c, 10);
                k.drum(foot, foot + Y * 0.035, (0.045, 0.045), PLATE, 0x4c555e, 10);
                k.drum(foot + Y * 0.225, foot + Y * 0.262, (0.045, 0.03), PLATE, 0x4c555e, 10);
                k.b.fine = true;
                k.brick(V(x, h - 0.012, side * (v - 0.008)), V(0.07, 0.018, 0.004), PAPER);
                k.b.fine = false;
            }
        }
    }
    // The word over it, on both sides. Nobody has asked for these.
    let (right, _) = k.unit.axes();
    let wide = 9. * 6. * 0.012;
    let p = k.at(-wide * 0.5, s.1 + 0.115, v - 0.022);
    k.slab(V(-0.42, s.1, v - 0.06), V(0.42, s.1 + 0.15, v - 0.03), DARK);
    k.b.letters(p, right, "UNCLAIMED", 0.012, 0xffa03c);
}

/// A curtain on wheels. The cloth hangs in folds and does not reach the floor.
fn drape(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Drape);
    let u = s.0 * 0.5;
    let tint = 0x7d8f8a;
    for x in [-u, u] {
        k.rod(V(x, 0.1, 0.), V(x, s.1, 0.), 0.016, tint);
        k.rod(V(x, 0.1, -0.24), V(x, 0.1, 0.24), 0.014, tint);
        for z in [-0.24, 0.24] {
            k.castor(x, z, 0.035);
        }
    }
    k.rod(V(-u, s.1, 0.), V(u, s.1, 0.), 0.016, tint);
    let (n, wide) = (52, s.0 - 0.06);
    let (a, z) = (k.at(-u, 0.3, -0.05), k.at(u, s.1, 0.05));
    let phase = luck(1) * 6.;
    let at = |i: usize, low: f32| {
        let t = i as f32 / n as f32;
        // Deeper folds further down, and never quite even.
        let deep = (0.022 + 0.026 * low) * (1. + 0.4 * (t * 9. + phase).sin());
        let x = -u + 0.03 + wide * t;
        let fold = (t * 61. + phase + 0.8 * (t * 13.).sin()).sin() * deep;
        k.unit.at(x, s.1 - 0.05 - (s.1 - 0.35) * low + 0.012 * (t * 23.).sin() * low, fold)
    };
    let quads: Vec<[V; 4]> = (0..n).map(|i| [at(i, 0.), at(i + 1, 0.), at(i + 1, 1.), at(i, 1.)]).collect();
    k.b.round((a + z) * 0.5, (z - a).abs(), PLASTER, |batch| {
        for [p, q, r, s] in quads {
            let normal = cross(q - p, s - p).unit();
            // Two sheets, so that each side is lit by what is in front of it.
            for n in [normal, normal * -1.] {
                batch.color(0x748c84, 4.);
                batch.normal(n.0, n.1, n.2);
                for c in [p, q, r, s] {
                    batch.vertex(c + n * 0.003);
                }
            }
        }
    });
}

/// Hospital bed on wheels, with straps.
fn gurney(k: &mut Bench) {
    let s = size(What::Gurney);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.castor(x * (u - 0.16), z * (v - 0.08), 0.07);
            k.rod(V(x * (u - 0.16), 0.16, z * (v - 0.08)), V(-x * (u - 0.45), 0.56, z * (v - 0.1)), 0.016, 0x8a9299);
        }
    }
    for z in [-1., 1.] {
        k.rod(V(-u, 0.58, z * (v - 0.03)), V(u, 0.58, z * (v - 0.03)), 0.02, 0x8a9299);
        // The rail on this side is folded down, the other is up.
        let h = if z > 0. { 0.42 } else { 0.92 };
        for y in [h, h - 0.14] {
            k.rod(V(-0.5, y, z * v), V(0.6, y, z * v), 0.011, 0x8a9299);
        }
        for x in [-0.5, 0.05, 0.6] {
            k.rod(V(x, 0.56_f32.min(h), z * v), V(x, 0.56_f32.max(h), z * v), 0.01, 0x8a9299);
        }
    }
    k.slab(V(-u, 0.56, -v + 0.03), V(u, 0.6, v - 0.03), FRAME);
    // Mattress in two parts, the head end slightly raised.
    let hide = Paint(LEATHER, 0x3f5058, 0.9);
    k.slab(V(-u + 0.02, 0.6, -v + 0.05), V(0.35, 0.7, v - 0.05), hide);
    k.board(V(0.36, 0.6, -v + 0.05), [V(0.6, 0.16, 0.), Z * (s.2 - 0.1), V(-0.02, 0.1, 0.)], hide);
    k.board(V(0.62, 0.765, -0.2), [V(0.26, 0.07, 0.), Z * 0.4, V(-0.015, 0.06, 0.)], Paint(CARPET, 0x8d9088, 1.));
    // A sheet somebody pushed back, and the straps under it.
    k.board(V(-0.92, 0.702, -v + 0.01), [X * 0.62, Z * (s.2 - 0.02), Y * 0.02], Paint(CARPET, 0x7f8580, 1.));
    k.board(V(-0.32, 0.702, -v + 0.03), [V(0.14, 0.05, 0.03), Z * (s.2 - 0.08), Y * 0.03], Paint(CARPET, 0x868c86, 1.));
    for x in [-0.12, 0.22] {
        k.slab(V(x, 0.69, -v + 0.03), V(x + 0.06, 0.708, v - 0.03), Paint(LEATHER, 0x3a2a1e, 1.));
        k.brick(V(x + 0.03, 0.712, 0.1), V(0.075, 0.012, 0.06), STEEL);
    }
    // Drip stand at the head.
    let x = u - 0.02;
    k.rod(V(x, 0.58, v - 0.04), V(x, 1.75, v - 0.04), 0.011, 0x9aa2a8);
    k.rod(V(x - 0.1, 1.75, v - 0.04), V(x + 0.1, 1.75, v - 0.04), 0.008, 0x9aa2a8);
    k.brick(V(x - 0.09, 1.61, v - 0.04), V(0.1, 0.2, 0.035), Paint(LEATHER, 0x9aa08a, 0.5));
    k.rod(V(x - 0.09, 1.5, v - 0.04), V(x - 0.2, 0.8, 0.1), 0.004, 0x9aa08a);
}

/// Four boards of seedlings, each under its own violet tubes.
fn grow(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Grow);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.brick(V(x * (u - 0.02), s.1 * 0.5, z * (v - 0.02)), V(0.04, s.1, 0.04), FRAME);
        }
    }
    k.slab(V(-u, s.1 - 0.05, -v), V(u, s.1, v), FRAME);
    for row in 0..3 {
        let h = 0.2 + row as f32 * 0.56;
        k.slab(V(-u, h - 0.03, -v), V(u, h, v), FRAME);
        // Tray with a rim, full of soil.
        k.slab(V(-u + 0.05, h, -v + 0.03), V(u - 0.05, h + 0.09, v - 0.03), plastic(0x1b1e1c, 0.8));
        k.slab(V(-u + 0.07, h + 0.075, -v + 0.05), V(u - 0.07, h + 0.095, v - 0.05), Paint(CARPET, 0x1d140d, 1.));
        // Tubes under the board above.
        let up = h + 0.56 - 0.05 - if row == 2 { 0.02 } else { 0. };
        for z in [-0.14, 0.14] {
            k.brick(V(0., up, z), V(s.0 - 0.2, 0.022, 0.05), Paint(GLOW, 0xb469ff, 1.));
        }
        // Seedlings, taller on the lower boards.
        let tall = [0.3, 0.22, 0.13][row];
        for i in 0..26 {
            let r = |n: i32| luck(i * 9 + n + row as i32 * 131);
            let x = -u + 0.13 + (s.0 - 0.26) * (i / 2) as f32 / 12. + 0.05 * (r(0) - 0.5);
            let z = if i % 2 == 0 { -0.12 } else { 0.12 } + 0.06 * (r(1) - 0.5);
            let (foot, high) = (k.at(x, h + 0.09, z), tall * (0.6 + 0.6 * r(2)));
            let tint = [0x4d7a34, 0x5f8a3a, 0x3f6b3a, 0x6b7a34][(r(3) * 3.99) as usize];
            let turn = r(4) * 6.28;
            k.b.round(foot + Y * high * 0.5, V(high, high, high), LEAF, |batch| {
                batch.color(tint, 1.);
                // Five leaves in a rosette, each bent once.
                for j in 0..5 {
                    let a = turn + j as f32 * 1.257;
                    let out = V(a.cos(), 0., a.sin());
                    let side = V(-a.sin(), 0., a.cos()) * (high * 0.16);
                    let stem = foot + Y * (high * (0.35 + 0.13 * j as f32));
                    let elbow = stem + out * (high * 0.24) + Y * (high * 0.16);
                    let tip = stem + out * (high * 0.5) + Y * (high * 0.05);
                    let n = cross(side, elbow - stem).unit();
                    let n = if n.1 < 0. { n * -1. } else { n };
                    batch.normal(n.0, n.1, n.2);
                    for q in [stem - side * 0.2, stem + side * 0.2, elbow + side, elbow - side] {
                        batch.vertex(q);
                    }
                    for q in [elbow - side, elbow + side, tip + side * 0.1, tip - side * 0.1] {
                        batch.vertex(q);
                    }
                }
            });
        }
    }
    // Hose to the trays.
    k.rod(V(u + 0.02, 0.05, 0.), V(u + 0.02, 1.4, 0.), 0.012, 0x1d3a22);
}

fn potting(k: &mut Bench) {
    let s = size(What::Potting);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let wood = Paint(WOOD, 0x54412d, 1.1);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.brick(V(x * (u - 0.06), 0.42, z * (v - 0.06)), V(0.08, 0.84, 0.08), wood);
        }
    }
    for i in 0..5 {
        let z = -v + 0.07 + 0.14 * i as f32;
        k.brick(V(0., 0.87, z), V(s.0, 0.045, 0.132), wood);
        k.brick(V(0., 0.22, z), V(s.0 - 0.1, 0.03, 0.12), wood);
    }
    k.slab(V(-u, 0.89, -v), V(u, 1.1, -v + 0.025), wood);
    // A heap of soil with a trowel in it.
    for (x, z, r, h) in [(-0.35, 0., 0.26, 0.13), (-0.2, 0.08, 0.17, 0.08), (-0.5, 0.05, 0.16, 0.07)] {
        k.drum(V(x, 0.89, z), V(x, 0.89 + h, z), (r, r * 0.25), CARPET, 0x21170f, 14);
    }
    k.rod(V(-0.3, 0.99, 0.04), V(-0.18, 1.14, 0.1), 0.012, 0x6a4526);
    // Flower pots, stacked into each other, on the bench and below it.
    let clay = 0x7a4a30;
    for (x, h, n) in [(0.15, 0.893, 4), (0.36, 0.893, 2), (-0.6, 0.235, 5), (-0.36, 0.235, 3), (-0.1, 0.235, 4)] {
        for i in 0..n {
            let y = h + 0.05 * i as f32;
            k.drum(V(x, y, -0.12), V(x, y + 0.13, -0.12), (0.06, 0.082), PLASTER, clay, 16);
            k.drum(V(x, y + 0.125, -0.12), V(x, y + 0.155, -0.12), (0.092, 0.092), PLASTER, clay, 16);
        }
    }
}

fn worktop(k: &mut Bench) {
    let s = size(What::Worktop);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    k.slab(V(-u, 0.86, -v), V(u, 0.9, v), Paint(PLATE, 0x6a7178, 0.5));
    k.slab(V(-u + 0.05, 0.24, -v + 0.05), V(u - 0.05, 0.27, v - 0.05), FRAME);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.brick(V(x * (u - 0.05), 0.43, z * (v - 0.05)), V(0.06, 0.86, 0.06), FRAME);
        }
    }
    // A drawer, and a vice at the end.
    k.slab(V(-u + 0.12, 0.7, v - 0.1), V(-u + 0.62, 0.85, v - 0.01), Paint(PLATE, 0x5a3024, 1.));
    k.brick(V(-u + 0.37, 0.785, v - 0.002), V(0.14, 0.02, 0.02), STEEL);
    let x = u - 0.24;
    k.brick(V(x, 0.93, 0.18), V(0.16, 0.06, 0.2), Paint(PLATE, 0x2a4a5c, 0.9));
    for z in [0.13, 0.27] {
        k.brick(V(x, 1., z), V(0.17, 0.12, 0.035), Paint(PLATE, 0x2a4a5c, 0.9));
    }
    k.rod(V(x, 0.97, 0.27), V(x, 0.97, 0.4), 0.014, 0x8a9299);
    k.rod(V(x - 0.09, 0.97, 0.4), V(x + 0.09, 0.97, 0.4), 0.008, 0x8a9299);
    // Bins of screws under the table.
    for i in 0..4 {
        let c = [0x6d2f22, 0x2b4a63, 0x6d6325, 0x3b3f43][i];
        k.slab(V(-0.6 + 0.32 * i as f32, 0.27, -0.16), V(-0.34 + 0.32 * i as f32, 0.42, 0.18), plastic(c, 0.9));
    }
}

/// Vending machine: five rows of cans behind glass, lit from both sides.
fn vending(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Vending);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let kind = vending::brand(k.unit);
    let shell = Paint(PLATE, [0x5a1f1c, 0x1f3a4a][kind], 0.8);
    let glow = [0xffd9b0, 0xbfe8ff][kind];
    // The window is a real recess: back, sides, and the case around it.
    let (a, z) = (-u + 0.05, u - 0.27);
    k.slab(V(-u, 0.04, -v), V(u, s.1, -0.04), shell);
    k.slab(V(-u, 0.04, -0.04), V(a, s.1, v), shell);
    k.slab(V(z, 0.04, -0.04), V(u, s.1, v), shell);
    k.slab(V(a, 0.04, -0.04), V(z, 0.46, v), shell);
    k.slab(V(a, 1.6, -0.04), V(z, s.1, v), shell);
    k.slab(V(-u + 0.03, 0., -v + 0.03), V(u - 0.03, 0.04, v - 0.03), BLACK);
    k.slab(V(a, 0.46, -0.04), V(z, 1.6, -0.02), plastic(0x9aa0a0, 1.));
    for x in [a + 0.012, z - 0.012] {
        k.brick(V(x, 1.03, v - 0.07), V(0.018, 1.1, 0.03), Paint(GLOW, glow, 1.));
    }
    for row in 0..5 {
        let h = 0.5 + 0.218 * row as f32;
        k.slab(V(a, h - 0.012, -0.03), V(z, h, v - 0.1), FRAME);
        k.brick(V((a + z) * 0.5, h - 0.014, v - 0.095), V(z - a, 0.03, 0.006), PAPER);
        for i in 0..6 {
            let r = |n: i32| luck(i * 3 + n + row * 41);
            // Sold out in places.
            if r(0) > 0.86 {
                continue;
            }
            let tint = [0x8c2a22, 0x2c6a86, 0x7a7a2c, 0x5a3a78, 0x2f7050, 0xa06a2a][(r(1) * 5.99) as usize];
            let x = a + 0.075 + (z - a - 0.15) * i as f32 / 5.;
            for d in 0..3 {
                let q = V(x, h, 0.26 - 0.1 * d as f32);
                k.drum(q, q + Y * 0.135, (0.036, 0.036), PLATE, tint, 12);
            }
        }
    }
    // Where the can drops, the buttons, the display and the slot for the chip.
    k.slab(V(a + 0.06, 0.16, v - 0.002), V(z - 0.06, 0.36, v + 0.004), BLACK);
    k.board(V(a + 0.06, 0.19, v + 0.004), [X * (z - a - 0.12), V(0., 0.16, 0.012), Z * 0.006], DARK);
    let x = u - 0.135;
    k.brick(V(x, 1.4, v + 0.002), V(0.19, 0.12, 0.01), DARK);
    k.brick(V(x, 1.4, v + 0.006), V(0.16, 0.09, 0.006), Paint(SCREEN, 0xffb45a, 1.));
    for i in 0..12 {
        let q = V(x - 0.05 + 0.05 * (i % 3) as f32, 1.24 - 0.05 * (i / 3) as f32, v + 0.004);
        k.brick(q, V(0.036, 0.036, 0.012), STEEL);
    }
    k.brick(V(x, 0.96, v + 0.004), V(0.12, 0.06, 0.012), DARK);
    k.brick(V(x, 0.96, v + 0.009), V(0.07, 0.008, 0.006), Paint(GLOW, 0x6dff8a, 1.));
    // The brand, across the top.
    k.brick(V(0., 1.73, v + 0.004), V(0.84, 0.19, 0.012), DARK);
    let word = vending::BRANDS[kind];
    let (right, _) = k.unit.axes();
    let p = k.at(-(word.len() as f32 * 6. - 1.) * 0.0095, 1.763 + 0.0, v + 0.014);
    k.b.letters(p, right, word, 0.019, glow);
}

/// Counter with a sink, a fridge under it, and cupboards on the wall.
fn kitchen(k: &mut Bench) {
    let s = size(What::Kitchen);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let front = plastic(0x5d6258, 0.9);
    k.slab(V(-u, 0., -v), V(u, 0.1, v - 0.06), DARK);
    k.slab(V(-u, 0.1, -v), V(u, 0.87, v - 0.03), plastic(0x474b45, 1.));
    // The top, around a sink that is really hollow.
    let top = Paint(PLATE, 0x757c82, 0.45);
    let (a, z) = (-0.1, 0.42);
    k.slab(V(-u, 0.87, -v), V(a, s.1, v), top);
    k.slab(V(z, 0.87, -v), V(u, s.1, v), top);
    k.slab(V(a, 0.87, -v), V(z, s.1, -0.18), top);
    k.slab(V(a, 0.87, 0.2), V(z, s.1, v), top);
    k.slab(V(a, 0.871, -0.18), V(z, 0.874, 0.2), DARK);
    k.rod(V(0.16, s.1, -0.24), V(0.16, 1.14, -0.24), 0.013, 0xa0a8ae);
    k.rod(V(0.16, 1.14, -0.24), V(0.16, 1.12, -0.05), 0.012, 0xa0a8ae);
    k.rod(V(0.16, 1.13, -0.06), V(0.16, 1.07, -0.05), 0.012, 0xa0a8ae);
    for i in 0..4 {
        let x = -u + 0.6 * i as f32;
        // The last door is the fridge.
        let paint = if i == 3 { Paint(PLATE, 0x8b9196, 0.6) } else { front };
        k.slab(V(x + 0.01, 0.12, v - 0.03), V(x + 0.59, 0.85, v - 0.01), paint);
        k.brick(V(x + 0.52, 0.74, v - 0.002), V(0.02, 0.14, 0.02), STEEL);
    }
    // Wall cupboards. One door never closes.
    k.slab(V(-u, 1.5, -v), V(u, 2.15, -0.02), plastic(0x474b45, 1.));
    for i in 0..4 {
        let x = -u + 0.6 * i as f32;
        let (sin, cos) = if i == 1 { 0.5_f32.sin_cos() } else { (0., 1.) };
        k.board(V(x + 0.01, 1.51, -0.02), [V(cos, 0., sin) * 0.58, Y * 0.63, V(-sin, 0., cos) * 0.018], front);
    }
    // Light below the cupboards.
    k.brick(V(0., 1.49, -0.08), V(1.6, 0.02, 0.04), Paint(GLOW, 0xffd9a8, 1.));
}

/// Where Voss would sit out a siege: six pictures of a building he cannot leave.
fn console(k: &mut Bench) {
    let s = size(What::Console);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    k.slab(V(-u, 0.72, -v), V(u, s.1, v), Paint(PLATE, 0x2a3036, 0.5));
    for x in [-u, u - 0.06] {
        k.slab(V(x, 0., -v + 0.04), V(x + 0.06, 0.72, v - 0.06), DARK);
    }
    k.slab(V(-u + 0.06, 0.2, -v + 0.05), V(u - 0.06, 0.72, -v + 0.09), DARK);
    k.slab(V(0.5, 0.05, -0.2), V(1.05, 0.72, 0.3), FRAME);
    // Frame of the wall of screens.
    k.slab(V(-u, 0.95, -v), V(u, 2.05, -v + 0.06), DARK);
    for x in [-0.95, 0.95] {
        k.brick(V(x, 0.87, -v + 0.05), V(0.08, 0.2, 0.06), FRAME);
    }
    for i in 0..3 {
        for j in 0..2 {
            let mid = V((i as f32 - 1.) * 0.79, 1.23 + 0.53 * j as f32, -0.26);
            // The outer ones are turned inwards a little, the upper ones down.
            let (side, tip) = ((i as f32 - 1.) * -0.05, j as f32 * -0.05);
            let (wide, tall) = (V(0.74, 0., -side), V(0., 0.49, -tip));
            let out = V(0., 0., 0.045);
            let corner = mid - wide * 0.5 - tall * 0.5;
            k.board(corner, [wide, tall, out], DARK);
            let inset = corner + wide * 0.025 + tall * 0.035 + out;
            // One of them has lost its camera.
            let paint = if (i, j) == (2, 0) { Paint(GLOW, 0x141a20, 1.) } else { Paint(SCREEN, [0x79d8ff, 0x9affc4, 0xffc98a][(i + j) % 3], 1.) };
            k.board(inset, [wide * 0.95, tall * 0.93, V(0., 0., 0.004)], paint);
        }
    }
    // Keyboard, a microphone, and a red button under a cover.
    k.board(V(-0.35, 0.78, 0.08), [X * 0.52, V(0., 0.02, -0.17), Y * 0.02], plastic(0x15181b, 0.8));
    k.rod(V(0.42, 0.78, -0.05), V(0.36, 1.02, 0.1), 0.007, 0x2b3036);
    k.drum(V(0.36, 1.02, 0.1), V(0.34, 1.06, 0.15), (0.018, 0.02), PLATE, 0x15181b, 12);
    k.brick(V(0.62, 0.795, 0.12), V(0.1, 0.03, 0.1), Paint(PLATE, 0x8a7a20, 1.));
    k.drum(V(0.62, 0.81, 0.12), V(0.62, 0.83, 0.12), (0.03, 0.03), GLOW, 0xc0281c, 16);
}

/// Rifles in a row behind two bars.
fn guncase(k: &mut Bench) {
    let s = size(What::Guncase);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let case = Paint(PLATE, 0x2b3138, 0.8);
    k.slab(V(-u, 0., -v), V(u, s.1, -v + 0.03), case);
    k.slab(V(-u, 0., -v), V(-u + 0.03, s.1, v), case);
    k.slab(V(u - 0.03, 0., -v), V(u, s.1, v), case);
    k.slab(V(-u, s.1 - 0.04, -v), V(u, s.1, v), case);
    k.slab(V(-u, 0., -v), V(u, 0.42, v), case);
    for i in 0..3 {
        // Drawers for what goes into them.
        let x = -u + 0.05 + 0.375 * i as f32;
        k.slab(V(x, 0.06, v), V(x + 0.35, 0.38, v + 0.012), FRAME);
        k.brick(V(x + 0.175, 0.3, v + 0.02), V(0.12, 0.018, 0.016), STEEL);
    }
    for i in 0..6 {
        // One is missing.
        if i == 3 {
            continue;
        }
        let x = -0.44 + 0.176 * i as f32;
        let (gun, z) = (Paint(PLATE, 0x343a41, 0.5), -0.03);
        k.brick(V(x, 0.56, z), V(0.045, 0.28, 0.12), plastic(0x23211d, 0.8));
        k.brick(V(x, 0.86, z), V(0.05, 0.36, 0.09), gun);
        k.brick(V(x, 0.8, z + 0.09), V(0.03, 0.05, 0.16), gun);
        k.brick(V(x, 1.12, z), V(0.055, 0.24, 0.07), plastic(0x23211d, 0.8));
        k.rod(V(x, 1.2, z), V(x, 1.55, z), 0.013, 0x4a525a);
        k.brick(V(x, 0.98, z - 0.07), V(0.03, 0.18, 0.045), gun);
    }
    for h in [0.78, 1.36] {
        k.slab(V(-u + 0.03, h, v - 0.05), V(u - 0.03, h + 0.03, v - 0.025), STEEL);
    }
    k.brick(V(u - 0.1, 0.8, v - 0.01), V(0.09, 0.14, 0.05), DARK);
    k.brick(V(u - 0.1, 0.84, v + 0.017), V(0.04, 0.014, 0.004), Paint(FLARE, 0xff3a28, 1.));
}

fn bunk(k: &mut Bench) {
    let s = size(What::Bunk);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.brick(V(x * (u - 0.025), 0.85, z * (v - 0.025)), V(0.05, 1.7, 0.05), FRAME);
        }
        for h in [0.6, 1.66] {
            k.rod(V(x * (u - 0.025), h, -v + 0.03), V(x * (u - 0.025), h, v - 0.03), 0.014, 0x4b535b);
        }
    }
    for (h, tint) in [(0.3, 0x3c4136), (1.36, 0x37404a)] {
        k.slab(V(-u + 0.03, h - 0.04, -v + 0.01), V(u - 0.03, h, v - 0.01), FRAME);
        k.slab(V(-u + 0.05, h, -v + 0.03), V(u - 0.05, h + 0.13, v - 0.03), Paint(CARPET, 0x6d6c62, 1.));
        // Blanket folded tight, and a pillow.
        k.slab(V(-u + 0.04, h + 0.02, -v + 0.02), V(0.45, h + 0.15, v - 0.02), Paint(CARPET, tint, 1.));
        k.board(V(0.55, h + 0.13, -0.27), [V(0.36, 0.015, 0.), Z * 0.54, Y * 0.08], Paint(CARPET, 0x85847a, 1.));
    }
    // Ladder at the foot.
    for x in [-0.86, -0.56] {
        k.rod(V(x, 0.02, v + 0.02), V(x, 1.68, v + 0.02), 0.014, 0x4b535b);
    }
    for i in 0..5 {
        let h = 0.3 + 0.27 * i as f32;
        k.rod(V(-0.86, h, v + 0.02), V(-0.56, h, v + 0.02), 0.012, 0x4b535b);
    }
}

fn cylinders(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Cylinders);
    let v = s.2 * 0.5;
    k.slab(V(-0.55, 0., -v), V(0.55, 0.06, v), DARK);
    k.slab(V(-0.55, 0.95, -v), V(0.55, 1.03, -v + 0.03), FRAME);
    for x in [-0.53, 0.53] {
        k.brick(V(x, 0.6, -v + 0.03), V(0.05, 1.2, 0.05), FRAME);
    }
    for (i, (tint, band)) in [(0x3f5a46, 0x8a8a80), (0x6a2c22, 0x23282d), (0x4b525a, 0x8a7a20), (0x4b525a, 0x4a86a0)].into_iter().enumerate() {
        let x = -0.39 + 0.26 * i as f32;
        let tall = 1.26 + 0.05 * luck(i as i32);
        k.drum(V(x, 0.06, 0.02), V(x, tall - 0.12, 0.02), (0.115, 0.115), PLATE, tint, 22);
        k.drum(V(x, tall - 0.14, 0.02), V(x, tall, 0.02), (0.113, 0.045), PLATE, band, 22);
        k.drum(V(x, tall, 0.02), V(x, tall + 0.07, 0.02), (0.025, 0.02), PLATE, 0x8a7440, 10);
        k.rod(V(x - 0.045, tall + 0.075, 0.02), V(x + 0.045, tall + 0.075, 0.02), 0.012, 0x8a9299);
        k.brick(V(x, 0.8, 0.02 + 0.112), V(0.09, 0.12, 0.012), PAPER);
    }
    // The chain, slack in front of them.
    let mut last = V(-0.53, 1.0, 0.);
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let next = V(-0.53 + 1.06 * t, 1.0 - 0.09 * (t * 3.1416).sin(), 0.155 * (t * 3.1416).sin().max(0.).sqrt());
        k.rod(last, next, 0.008, 0x8a9299);
        last = next;
    }
}

/// A white tank with frost where the cold comes out.
fn dewar(k: &mut Bench) {
    let shell = 0x8b9294;
    for i in 0..4 {
        let a = 0.785 + i as f32 * 1.571;
        k.rod(V(a.cos() * 0.38, 0., a.sin() * 0.38), V(a.cos() * 0.38, 0.24, a.sin() * 0.38), 0.03, 0x4b535b);
    }
    k.drum(V(0., 0.18, 0.), V(0., 0.3, 0.), (0.3, 0.5), PLASTER, shell, 32);
    k.drum(V(0., 0.28, 0.), V(0., 1.42, 0.), (0.5, 0.5), PLASTER, shell, 32);
    k.drum(V(0., 1.4, 0.), V(0., 1.58, 0.), (0.5, 0.24), PLASTER, shell, 32);
    k.drum(V(0., 1.56, 0.), V(0., 1.66, 0.), (0.16, 0.14), PLATE, 0x4b535b, 20);
    // A band that says what is inside, and pipes with ice on them.
    k.drum(V(0., 1.0, 0.), V(0., 1.12, 0.), (0.505, 0.505), PLASTER, 0x25566e, 32);
    k.rod(V(0., 1.64, 0.), V(0., 1.78, 0.), 0.03, 0xb6c4ca);
    k.rod(V(0., 1.76, 0.), V(0.34, 1.76, 0.), 0.03, 0xb6c4ca);
    k.rod(V(0.34, 1.78, 0.), V(0.34, 1.5, 0.), 0.026, 0xb6c4ca);
    k.ring(V(0.14, 1.76, 0.1), (X, Y), 0.06, 0.008, 0x2f6a86);
    k.rod(V(0.14, 1.76, 0.), V(0.14, 1.76, 0.1), 0.008, 0x8a9299);
    k.brick(V(0., 0.72, 0.5), V(0.26, 0.34, 0.03), Paint(PLATE, 0x3a4149, 0.9));
    k.brick(V(0., 0.8, 0.517), V(0.16, 0.08, 0.004), Paint(SCREEN, 0x9adfff, 1.));
    k.brick(V(0.08, 0.66, 0.517), V(0.03, 0.03, 0.004), Paint(FLARE, 0x7de0ff, 1.));
}

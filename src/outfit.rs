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
            What::Copier => looks::copier(k.b, unit.at, unit.turn as f32 * 90.),
            What::Roller => roller(&mut k),
            What::Grow => grow(&mut k),
            What::Potting => potting(&mut k),
            What::Worktop => worktop(&mut k),
            // With the packed files it is a model (plan_lobby.rs), which only needs its shadow here.
            What::Vending if looks::vendors() => {
                let s = size(What::Vending) * 0.5;
                let (low, high) = unit.span(V(-s.0, 0., -s.2), V(s.0, s.1 * 2., s.2));
                k.b.solids_for_light.push(bake::Solid::new(low, high, DARK));
            }
            What::Vending => vending(&mut k),
            What::Kitchen => kitchen(&mut k),
            What::Console => console(&mut k),
            What::Guncase => guncase(&mut k),
            What::Bunk => bunk(&mut k),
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

/// One carriage of the paper archive: five boards of files on both sides, a wheel
/// at the end to push it along its rails.
fn roller(k: &mut Bench) {
    let luck = k.dice();
    let s = size(What::Roller);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let paint = plastic(0x5d675d, 0.75);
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
    // Hand wheel at the end that faces the door.
    let (right, _) = k.unit.axes();
    looks::shelf_end(k.b, k.unit.at + right * u, right.0.atan2(right.2).to_degrees(), s.2);
}

/// A young plant: a stem that leans a little, pairs of leaves crosswise one above the other, and
/// at the tip two that have only just opened. `luck` is how far the leaves hang.
fn seedling(batch: &mut Batch, foot: V, high: f32, lean: V, turn: f32, tint: u32, luck: f32) {
    let stem = |t: f32| foot + Y * (high * 0.86 * t) + lean * (t * t);
    let quad = |batch: &mut Batch, corners: [(V, V); 4]| {
        for (p, n) in corners {
            batch.normal(n.0, n.1, n.2);
            batch.vertex(p);
        }
    };
    batch.color(0x5a6b34, 1.);
    let round = |i: i32| {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        V(c, 0., s)
    };
    for k in 0..3 {
        let (a, b) = (k as f32 / 3., (k + 1) as f32 / 3.);
        let thick = |t: f32| (0.0012 + high * 0.014) * (1. - 0.6 * t);
        for i in 0..4 {
            let (n, m) = (round(i), round(i + 1));
            quad(batch, [(stem(a) + n * thick(a), n), (stem(b) + n * thick(b), n), (stem(b) + m * thick(b), m), (stem(a) + m * thick(a), m)]);
        }
    }
    batch.color(tint, 1.);
    for pair in 0..4 {
        let t = 0.30 + 0.233 * pair as f32;
        // The second pair from below is the largest.
        let long = high * [0.42, 0.50, 0.38, 0.17][pair];
        for side in 0..2 {
            let a = turn + pair as f32 * 1.45 + side as f32 * 3.05;
            let (out, across) = (V(a.cos(), 0., a.sin()), V(-a.sin(), 0., a.cos()));
            // Up first and then over, the old ones further than the young ones.
            let (rise, hang) = ([0.45, 0.55, 0.75, 1.3][pair], [1.0, 0.85, 0.6, 0.3][pair] * (0.7 + 0.6 * luck));
            let rib = |x: f32| stem(t) + out * (long * x) + Y * (long * (rise * x - hang * x * x));
            // Narrow where it begins, widest before the middle, pointed.
            let wide = |x: f32| if x < 0.18 { 0.012 } else { let u = (x - 0.18) / 0.82; (u * (1. - u)).max(0.).sqrt() * (1. - 0.45 * u) * 0.62 } * long;
            const PARTS: usize = 6;
            for k in 0..PARTS {
                let at = |k: usize| [0., 0.18, 0.28, 0.45, 0.64, 0.84, 1.][k];
                let (x, y) = (at(k), at(k + 1));
                let up = |x: f32| (Y - out * (rise - 2. * hang * x)).unit();
                for s in [1., -1.] {
                    // Both halves stand up a little from the rib.
                    let edge = |x: f32| rib(x) + across * (wide(x) * s) + up(x) * (wide(x) * 0.28);
                    let n = |x: f32| (up(x) - across * (0.28 * s)).unit();
                    quad(batch, [(rib(x), n(x)), (rib(y), n(y)), (edge(y), n(y)), (edge(x), n(x))]);
                }
            }
        }
    }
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
            let lean = V(r(5) - 0.5, 0., r(6) - 0.5) * (high * 0.3);
            k.b.round(foot + Y * high * 0.5, V(high, high, high), LEAF, |batch| seedling(batch, foot, high, lean, turn, tint, r(7)));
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

/// A bench of angle iron with a sheet of steel on top, which everybody has cut on. Two drawers, a
/// vice, a strip of sockets, and below it open bins with screws and what is left of a motor.
fn worktop(k: &mut Bench) {
    use carpenter::{metal, plain};
    let s = size(What::Worktop);
    let (u, v) = (s.0 * 0.5, s.2 * 0.5);
    let dice = k.dice();
    let front = k.way(0., 0., 1.);
    let t = &mut carpenter::Bench::new(k.b, k.unit.at(0., 0., 0.), front.0.atan2(front.2).to_degrees());
    let iron = metal(0x39424a, 1.);
    t.board(V(0., 0.868, 0.), V(s.0 - 0.02, 0.040, s.2 - 0.02), 0.004, Paint(WOOD, 0x5a4634, 1.));
    t.board(V(0., 0.8935, 0.), V(s.0, 0.013, s.2), 0.003, metal(0x686f74, 0.6));
    t.board(V(0., 0.870, v - 0.004), V(s.0, 0.046, 0.008), 0.003, metal(0x575e63, 0.75));
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let (at, out) = (V(x * (u - 0.045), 0., z * (v - 0.045)), V(-x * 0.020, 0., -z * 0.020));
            // Angle iron: two flat bars at right angles, on a foot that is screwed to the floor.
            t.board(at + V(0., 0.43, out.2 * -1.), V(0.046, 0.84, 0.006), 0.001, iron);
            t.board(at + V(-out.0, 0.43, 0.), V(0.006, 0.84, 0.046), 0.001, iron);
            t.board(at + V(out.0, 0.004, out.2), V(0.095, 0.008, 0.095), 0.002, metal(0x4a4038, 1.1));
        }
        t.rod(V(x * (u - 0.05), 0.30, -v + 0.05), V(x * (u - 0.05), 0.84, v - 0.05), 0.007, iron);
        t.board(V(x * (u - 0.045), 0.235, 0.), V(0.030, 0.034, s.2 - 0.10), 0.003, iron);
    }
    t.board(V(0., 0.825, -v + 0.03), V(s.0 - 0.12, 0.040, 0.030), 0.003, iron);
    // The shelf: four planks that have been standing in oil.
    for i in 0..4 {
        let z = -0.235 + 0.157 * i as f32;
        t.board(V(0.01 * (dice(i) - 0.5), 0.261, z), V(s.0 - 0.10, 0.018, 0.150), 0.003, Paint(WOOD, [0x4a3a2c, 0x564433, 0x3f3226, 0x503e2e][i as usize], 1.1));
    }
    // Drawers, one of which never closes.
    t.board(V(-u + 0.40, 0.745, v - 0.24), V(0.56, 0.190, 0.42), 0.004, metal(0x3b2620, 1.));
    for (i, y) in [0.790, 0.700].into_iter().enumerate() {
        let out = if i == 1 { 0.045 } else { 0.004 };
        t.board(V(-u + 0.40, y, v - 0.030 + out), V(0.535, 0.082, 0.018), 0.004, metal([0x5e3226, 0x553024][i], 0.95));
        t.board(V(-u + 0.40, y + 0.018, v - 0.012 + out), V(0.130, 0.010, 0.020), 0.003, metal(0x7c8288, 0.6));
        t.board(V(-u + 0.23, y - 0.006, v - 0.020 + out), V(0.070, 0.030, 0.002), 0.001, plain(0x8d8a7c, 0.8));
    }
    t.b.fine = true;
    // The vice: a foot, a fixed and a loose jaw with bare lips, a spindle, a bent lever.
    let blue = metal(0x27404f, 0.9);
    let x = u - 0.24;
    t.drum(V(x, 0.900, 0.17), V(x, 0.922, 0.17), (0.085, 0.080), blue, 18);
    t.board(V(x, 0.945, 0.20), V(0.066, 0.050, 0.250), 0.010, blue);
    for (z, deep) in [(0.120, 0.060), (0.285, 0.046)] {
        t.board(V(x, 1.000, z), V(0.150, 0.110, deep), 0.012, blue);
        let lip = if z < 0.2 { deep * 0.5 + 0.003 } else { -deep * 0.5 - 0.003 };
        t.board(V(x, 1.036, z + lip), V(0.146, 0.036, 0.008), 0.002, metal(0x868c90, 0.45));
    }
    t.board(V(x, 0.985, 0.055), V(0.085, 0.060, 0.080), 0.010, blue);
    t.rod(V(x, 0.968, 0.300), V(x, 0.968, 0.395), 0.013, metal(0x8a9299, 0.4));
    t.rod(V(x - 0.105, 0.940, 0.385), V(x + 0.085, 0.992, 0.385), 0.0068, metal(0x8a9299, 0.4));
    for (dx, y) in [(-0.108, 0.939), (0.088, 0.993)] {
        t.drum(V(x + dx - 0.008, y - 0.002, 0.385), V(x + dx + 0.008, y + 0.002, 0.385), (0.011, 0.011), metal(0x8a9299, 0.4), 10);
    }
    // Sockets along the back, and the cable that feeds them.
    t.board(V(-0.12, 0.918, -v + 0.045), V(0.46, 0.036, 0.050), 0.006, plain(0x84827a, 0.7));
    for i in 0..5 {
        let x = -0.29 + 0.085 * i as f32;
        t.drum(V(x, 0.9362, -v + 0.045), V(x, 0.9368, -v + 0.045), (0.019, 0.019), plain(0x191a1b, 0.6), 14);
    }
    t.cable(V(-0.35, 0.915, -v + 0.045), V(-u + 0.02, 0.86, -v + 0.03), 0.05, 0.005, plain(0x141517, 0.8));
    t.cable(V(-u + 0.02, 0.86, -v + 0.03), V(-u + 0.03, 0.01, -v + 0.05), 0.02, 0.005, plain(0x141517, 0.8));
    // Open bins on the shelf. Whoever took the last screw did not say so.
    for i in 0..5 {
        let (wide, deep, tall) = (0.205, 0.300, 0.135);
        let c = [0x64291f, 0x274156, 0x5c5620, 0x274156, 0x35393c][i as usize];
        let paint = plain(c, 0.85);
        let mid = V(-0.46 + 0.235 * i as f32, 0.271, 0.02 + 0.05 * dice(i + 20));
        let mut w = t.part(mid, (dice(i + 30) - 0.5) * 14., 0.);
        w.board(V(0., 0.004, 0.), V(wide, 0.006, deep), 0.002, paint);
        w.board(V(0., tall * 0.5, -deep * 0.5), V(wide, tall, 0.005), 0.002, paint);
        for s in [-1., 1.] {
            w.board(V(s * wide * 0.5, tall * 0.5, -deep * 0.10), V(0.005, tall, deep * 0.80), 0.002, paint);
            w.board(V(s * wide * 0.5, tall * 0.25, deep * 0.40), V(0.005, tall * 0.5, deep * 0.20), 0.002, paint);
        }
        w.board(V(0., tall * 0.25, deep * 0.5), V(wide, tall * 0.5, 0.005), 0.002, paint);
        w.board(V(0., tall * 0.25, deep * 0.5 + 0.0032), V(0.090, 0.034, 0.001), 0.0004, plain(0x8f8c7e, 0.8));
        for j in 0..[26, 18, 0, 22, 9][i as usize] {
            let r = |n: i32| dice(i * 50 + j * 5 + n);
            let at = V((r(0) - 0.5) * wide * 0.80, 0.014 + 0.050 * r(1) * (1. - 1.6 * (r(0) - 0.5).abs()), (r(2) - 0.5) * deep * 0.80);
            let way = V(r(3) - 0.5, (r(4) - 0.5) * 0.5, r(5) - 0.5).unit() * (0.010 + 0.014 * r(6));
            let steel = metal([0x74787a, 0x5d574b, 0x8a7a4a][(i % 3) as usize], 0.6);
            w.rod(at - way, at + way, 0.0035, steel);
            w.drum(at + way, at + way * 1.25, (0.0085, 0.0085), steel, 6);
        }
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


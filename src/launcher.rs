//! VECTOR, the launcher on the inside of the player's left wrist: its shape, its
//! moving parts and its lights.
//!
//! It is built like a machine: a steel saddle, two rods with a carriage that runs back
//! with every shot, an open magazine in which the next rounds lie side by side, and a
//! panel with four buttons, a selector, a switch under a red cover and a small display
//! with the real number of rounds.
//!
//! Everything is measured in millimetres and turned into metres at the end. The origin
//! is the wrist joint, +Z points to the hand, +Y away from the arm on the palm side and
//! +X to the thumb. The player reads the panel with -X to the right and +Z up.
//!
//! [`Shop`] is the workshop: it makes chamfered solids and then works out how much light
//! reaches every corner, so that gaps and pockets are dark without any extra light. The
//! shader metal.frag is told through the texture coordinates what a part is made of
//! ([`STEEL_FACE`] and its neighbours).
use super::*;
use std::f32::consts::TAU;
#[path = "claw.rs"]
pub(super) mod claw;

extern "C" {
    fn glScalef(x: f32, y: f32, z: f32);
}

/// What a part is made of. metal.frag reads the same numbers.
const STEEL_FACE: f32 = -2.;
const RUBBED: f32 = -3.;
const LAMP: f32 = -4.;
const PAINT: f32 = -5.;
const DULL: f32 = -6.;
/// Paint that shines a little by itself, on the tips of the rounds.
const TIP: f32 = -7.;
/// Fire and glow, added to the picture: brightest where one looks straight at it.
const FIRE: f32 = -8.;

const GUN: u32 = 0x343a41;
const MILLED: u32 = 0x4a525a;
const PIT: u32 = 0x0f1114;
const EDGE: u32 = 0x9aa5ab;
const SHINE: u32 = 0xaab4b9;
const BRASS: u32 = 0x8a7040;
const COPPER: u32 = 0xc4754a;
const CERAMIC: u32 = 0xc9c3b4;
const RUBBER: u32 = 0x15171a;
const YELLOW: u32 = 0xc08f22;
const COVER: u32 = 0xa8241c;
const ENGRAVED: u32 = 0x9ba0a0;

/// The middle of the port, in millimetres: in front of the wrist, over the heel of the hand.
pub(super) const PORT: V = V(0., 53., 13.5);
/// Height of the panel, and of the rounds in the magazine.
const PANEL: f32 = 57.;
const BED: f32 = 49.4;
/// From one round to the next.
const PITCH: f32 = 5.8;
/// How far the carriage runs back.
const TRAVEL: f32 = 23.;
/// Where the springs end, and the carriage begins when it rests.
const STOP: f32 = -66.;
const REST: f32 = -34.;
/// The rods left and right of the magazine: distance from the middle and height.
const ROD: (f32, f32) = (18.2, 57.2);
/// The selector and the switch, on the panel.
const DIAL: V = V(-13., PANEL, -88.);
const SWITCH: V = V(12.5, PANEL, -101.);
/// The hinge of its red cover, on the side of the thumb, where the open cover does not
/// hide the display, and how far it is open, in radians.
const LID: V = V(SWITCH.0 + 6., PANEL + 1.2, SWITCH.2 - 1.4);
const OPEN: f32 = -1.25;
/// The hinges of the two prongs of the ARC.
const HINGE: V = V(13.4, 53., 3.);
/// The middle of its coil, which lies across the launcher, and how often it is wound.
const COIL: V = V(0., 60.6, -11.);
const WINDINGS: usize = 9;

/// Solids farther away than this do not take any light.
const FAR: f32 = 13.;

const ONES: [V; 3] = [X, Y, Z];

/// One flat face.
struct Face {
    p: [V; 4],
    n: [V; 4],
    c: u32,
    made: f32,
}
/// A convex body, as planes. It keeps the light from its neighbours.
struct Solid {
    middle: V,
    reach: f32,
    planes: Vec<(V, f32)>,
}
impl Solid {
    /// How far a ray gets before it enters the body.
    fn ray(&self, from: V, way: V) -> Option<f32> {
        let (mut near, mut far) = (0f32, f32::MAX);
        for &(n, d) in &self.planes {
            let (toward, gap) = (n.dot(way), d - n.dot(from));
            if toward.abs() < 1e-6 {
                if gap < 0. {
                    return None;
                }
            } else if toward > 0. {
                far = far.min(gap / toward);
            } else {
                near = near.max(gap / toward);
            }
        }
        (near < far).then_some(near)
    }
}

/// Where faces and bodies are collected.
struct Shop {
    /// With faces fine enough to carry soft shadows. The copy on the whole body does
    /// without.
    fine: bool,
    /// Where new parts go: a point and three directions.
    seat: (V, [V; 3]),
    faces: Vec<Face>,
    solids: Vec<Solid>,
}

/// A rectangle around a point with its corners cut off.
fn plate(x: (f32, f32), z: (f32, f32), cut: f32) -> Vec<(f32, f32)> {
    if cut <= 0. {
        return vec![(x.0, z.0), (x.1, z.0), (x.1, z.1), (x.0, z.1)];
    }
    let c = cut.min((x.1 - x.0) * 0.45).min((z.1 - z.0) * 0.45);
    vec![
        (x.0 + c, z.0),
        (x.1 - c, z.0),
        (x.1, z.0 + c),
        (x.1, z.1 - c),
        (x.1 - c, z.1),
        (x.0 + c, z.1),
        (x.0, z.1 - c),
        (x.0, z.0 + c),
    ]
}
/// A regular outline with `n` corners.
fn ring(at: (f32, f32), r: f32, n: usize) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let (s, c) = ((i as f32 + 0.5) / n as f32 * TAU).sin_cos();
            (at.0 + r * s, at.1 + r * c)
        })
        .collect()
}
/// Move every side of a convex outline inwards.
fn inset(o: &[(f32, f32)], by: f32) -> Vec<(f32, f32)> {
    let n = o.len();
    let area: f32 = (0..n).map(|i| o[i].0 * o[(i + 1) % n].1 - o[(i + 1) % n].0 * o[i].1).sum();
    let side = |i: usize| {
        let (a, b) = (o[i % n], o[(i + 1) % n]);
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let l = x.hypot(y).max(1e-6) * area.signum();
        (-y / l, x / l)
    };
    (0..n)
        .map(|i| {
            let (a, b) = (side(i + n - 1), side(i));
            let k = by / (1. + a.0 * b.0 + a.1 * b.1).max(0.2);
            (o[i].0 + (a.0 + b.0) * k, o[i].1 + (a.1 + b.1) * k)
        })
        .collect()
}

/// The direction in which an outline is pulled up into a body.
#[derive(Clone, Copy)]
enum Pull {
    /// The outline is drawn on x and z, and rises along y.
    Up,
    /// Drawn on x and y, runs along z.
    Ahead,
    /// Drawn on z and y, runs along x.
    Across,
}

impl Shop {
    fn new(fine: bool) -> Self {
        Shop { fine, seat: (O, ONES), faces: Vec::new(), solids: Vec::new() }
    }
    fn way(&self, v: V) -> V {
        self.seat.1[0] * v.0 + self.seat.1[1] * v.1 + self.seat.1[2] * v.2
    }
    fn at(&self, v: V) -> V {
        self.seat.0 + self.way(v)
    }
    /// Build something in its own coordinates: moved to `to`, tipped by `tip` radians
    /// around the x axis.
    fn tipped(&mut self, to: V, tip: f32, make: impl FnOnce(&mut Self)) {
        let (s, c) = tip.sin_cos();
        let old = self.seat;
        self.seat = (self.at(to), [self.way(X), self.way(V(0., c, s)), self.way(V(0., -s, c))]);
        make(self);
        self.seat = old;
    }
    fn face(&mut self, p: [V; 4], n: V, c: u32, made: f32) {
        self.faces.push(Face { p: p.map(|p| self.at(p)), n: [self.way(n); 4], c, made });
    }
    /// A flat face with a grid of corners on it, if it is large.
    fn sheet(&mut self, p: [V; 4], n: V, c: u32, made: f32) {
        const CELL: f32 = 4.5;
        let long = |a: V, b: V| if self.fine { ((b - a).len() / CELL).ceil().clamp(1., 9.) as usize } else { 1 };
        let (i, j) = (long(p[0], p[1]).max(long(p[3], p[2])), long(p[1], p[2]).max(long(p[0], p[3])));
        let spot = |a: usize, b: usize| {
            let (u, v) = (a as f32 / i as f32, b as f32 / j as f32);
            p[0].mix(p[1], u).mix(p[3].mix(p[2], u), v)
        };
        for a in 0..i {
            for b in 0..j {
                self.face([spot(a, b), spot(a + 1, b), spot(a + 1, b + 1), spot(a, b + 1)], n, c, made);
            }
        }
    }
    /// A convex outline pulled along an axis from `low` to `high`. `cut` is the width of
    /// the chamfer around the lower and the upper end, which is rubbed bright.
    fn solid(&mut self, pull: Pull, outline: &[(f32, f32)], (low, high): (f32, f32), cut: (f32, f32), c: u32, made: f32) {
        let put = |(a, b): (f32, f32), h: f32| match pull {
            Pull::Up => V(a, h, b),
            Pull::Ahead => V(a, b, h),
            Pull::Across => V(h, b, a),
        };
        let axis = put((0., 0.), 1.);
        let n = outline.len();
        let small = [inset(outline, cut.0), inset(outline, cut.1)];
        let middle = outline.iter().fold((0., 0.), |m, p| (m.0 + p.0 / n as f32, m.1 + p.1 / n as f32));
        let heart = put(middle, (low + high) * 0.5);
        let rim = if made == STEEL_FACE { RUBBED } else { made };
        let glow = if made == STEEL_FACE { EDGE } else { c };
        let outward = |p: [V; 4]| {
            let n = armor::cross(p[2] - p[0], p[3] - p[1]).unit();
            if n.dot((p[0] + p[1] + p[2] + p[3]) * 0.25 - heart) < 0. { n * -1. } else { n }
        };
        let mut planes = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (outline[i], outline[j]);
            let wall = [put(a, low + cut.0), put(b, low + cut.0), put(b, high - cut.1), put(a, high - cut.1)];
            let out = outward(wall);
            planes.push((self.way(out), self.way(out).dot(self.at(wall[0]))));
            // Short sides are cut corners, which wear like every other edge.
            let corner = (a.0 - b.0).hypot(a.1 - b.1) < 1.7 && n == 8;
            self.sheet(wall, out, if corner { glow } else { c }, if corner { rim } else { made });
            for (end, cut, ring) in [(low, cut.0, &small[0]), (high, -cut.1, &small[1])] {
                if cut != 0. {
                    let q = [put(a, end + cut), put(b, end + cut), put(ring[j], end), put(ring[i], end)];
                    self.sheet(q, outward(q), glow, rim);
                }
            }
        }
        for (end, ring, out) in [(low, &small[0], axis * -1.), (high, &small[1], axis)] {
            planes.push((self.way(out), self.way(out).dot(self.at(put(middle, end)))));
            // Rings around the middle, so that a shadow can end between them.
            let wide = ring.iter().map(|p| (p.0 - middle.0).hypot(p.1 - middle.1)).fold(0., f32::max);
            let steps: &[f32] = if self.fine && wide > 9. { &[1., 0.8, 0.5, 0.] } else { &[1., 0.] };
            for pair in steps.windows(2) {
                let point = |i: usize, k: f32| {
                    let p = ring[i % n];
                    put((middle.0 + (p.0 - middle.0) * k, middle.1 + (p.1 - middle.1) * k), end)
                };
                for i in 0..n {
                    self.sheet([point(i, pair[0]), point(i + 1, pair[0]), point(i + 1, pair[1]), point(i, pair[1])], out, c, made);
                }
            }
        }
        let reach = outline.iter().map(|&p| (put(p, low) - heart).len()).fold(0., f32::max);
        self.solids.push(Solid { middle: self.at(heart), reach, planes });
    }
    /// A block with all edges cut.
    fn block(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), cut: f32, c: u32) {
        self.dull(x, y, z, cut, c, STEEL_FACE);
    }
    /// The same in paint, rubber or ceramic.
    fn dull(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), cut: f32, c: u32, made: f32) {
        // From far away nobody sees the finest edges.
        let cut = if self.fine || cut > 0.6 { cut } else { 0. };
        self.solid(Pull::Up, &plate(x, z, cut), y, (cut, cut), c, made);
    }
    /// A round bar.
    fn bar(&mut self, a: V, b: V, r: (f32, f32), c: u32, made: f32, sides: usize) {
        let sides = if self.fine { sides } else { 6 };
        let mut batch = Batch::default();
        prism(&mut batch, a, b, r.0, r.1, c, sides);
        let corners: Vec<_> = batch.corners().map(|(p, n, _)| (V(p[0], p[1], p[2]), V(n[0], n[1], n[2]))).collect();
        for q in corners.chunks_exact(4) {
            let (p, n) = ([q[0].0, q[1].0, q[2].0, q[3].0], [q[0].1, q[1].1, q[2].1, q[3].1]);
            if (p[0] - p[2]).len().max((p[1] - p[3]).len()) > 1e-5 {
                self.faces.push(Face { p: p.map(|p| self.at(p)), n: n.map(|n| self.way(n)), c, made });
            }
        }
        // A cone takes hardly any light from its neighbours.
        if r.1 < r.0 * 0.6 {
            return;
        }
        let d = (b - a).unit();
        let u = armor::cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
        let v = armor::cross(d, u);
        let r = r.0.max(r.1) * 0.95;
        let planes = [(u, r), (u * -1., r), (v, r), (v * -1., r), (d, (b - a).len()), (d * -1., 0.)]
            .map(|(n, far)| (self.way(n), self.way(n).dot(self.at(a)) + far))
            .to_vec();
        self.solids.push(Solid { middle: self.at((a + b) * 0.5), reach: (b - a).len() * 0.5 + r * 1.5, planes });
    }
    /// A hexagon head with a hole for the key.
    fn bolt(&mut self, at: V, r: f32) {
        if !self.fine {
            return;
        }
        self.solid(Pull::Up, &ring((at.0, at.2), r, 6), (at.1 - 0.4, at.1 + r * 0.55), (0., 0.25), MILLED, STEEL_FACE);
        self.decal(&ring((at.0, at.2), r * 0.5, 6), at.1 + r * 0.55 + 0.06, PIT, DULL);
    }
    /// Something flat on a surface that faces up: dirt, paint, a hole.
    fn decal(&mut self, o: &[(f32, f32)], y: f32, c: u32, made: f32) {
        for i in (1..o.len() - 1).step_by(2) {
            let k = [0, i, i + 1, (i + 2).min(o.len() - 1)];
            self.face(k.map(|k| V(o[k].0, y, o[k].1)), Y, c, made);
        }
    }
    /// Engraved words on a surface that faces up, read like the display. `up` is the
    /// direction of the upper edge of the letters.
    fn words(&mut self, at: V, s: &str, size: f32, up: V, c: u32) {
        if !self.fine {
            return;
        }
        let right = armor::cross(up, Y);
        let mut spots = Vec::new();
        glyphs(O, s, size, -size, |p, u, v| spots.push((p, u.0, v.1)));
        for (p, u, v) in spots {
            let q = at + right * p.0 + up * p.1;
            self.face([q, q + right * u, q + right * u + up * v, q + up * v], Y, c, DULL);
        }
    }
    /// How much light reaches a point: 1 in the open, 0 in a hole. Looks in a few
    /// directions for solids that are close.
    fn light(p: V, n: V, near: &[&Solid]) -> f32 {
        const WAYS: usize = 30;
        let from = p + n * 0.12;
        let (mut open, mut all) = (0., 0.);
        for i in 0..WAYS {
            // Evenly spread over the ball.
            let y = 1. - 2. * (i as f32 + 0.5) / WAYS as f32;
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            let way = V(s * (1. - y * y).sqrt(), y, c * (1. - y * y).sqrt());
            let slant = way.dot(n);
            if slant < 0.05 {
                continue;
            }
            let hit = near.iter().filter_map(|s| s.ray(from, way)).fold(FAR, f32::min);
            open += slant * (hit / FAR).sqrt();
            all += slant;
        }
        open / all
    }
    /// Hand over everything in metres, shaded by its own parts and by `others`. The copy
    /// on the body has the shade mixed into its colours.
    fn finish(&self, others: &[&Shop], b: &mut Batch) {
        let solids: Vec<&Solid> = self.solids.iter().chain(others.iter().flat_map(|o| &o.solids)).collect();
        let shade = |faces: &[Face]| -> Vec<[f32; 4]> {
            let one = |f: &Face| {
                let middle = f.p.iter().fold(O, |a, &p| a + p) * 0.25;
                let size = f.p.iter().map(|&p| (p - middle).len()).fold(0., f32::max);
                let near: Vec<&Solid> = solids.iter().filter(|s| (s.middle - middle).len() < s.reach + size + FAR).copied().collect();
                std::array::from_fn(|i| Self::light(f.p[i], f.n[i], &near))
            };
            faces.iter().map(one).collect()
        };
        // Many thousand rays: share them out, so that nobody has to wait for the game.
        let share = self.faces.len() / 8 + 1;
        let light: Vec<[f32; 4]> = std::thread::scope(|t| {
            let hands: Vec<_> = self.faces.chunks(share).map(|f| t.spawn(|| shade(f))).collect();
            hands.into_iter().zip(self.faces.chunks(share)).flat_map(|(h, f)| h.join().unwrap_or(vec![[1.; 4]; f.len()])).collect()
        });
        for (f, light) in self.faces.iter().zip(light) {
            for i in 0..4 {
                let (p, n) = (f.p[i], f.n[i]);
                if self.fine {
                    b.color(f.c, 1.);
                    b.tag([light[i], f.made, 0., 1.]);
                } else {
                    b.color(shaded(f.c, 0.35 + 0.65 * light[i]), 1.);
                }
                b.normal(n.0, n.1, n.2);
                b.vertex(p * 0.001);
            }
        }
        b.tag([0., 0., 0., 1.]);
    }
}
/// A colour with less light on it.
fn shaded(c: u32, k: f32) -> u32 {
    let part = |shift: u32| ((((c >> shift) & 255) as f32 * k).clamp(0., 255.) as u32) << shift;
    part(16) | part(8) | part(0)
}

/// The sleeve under the launcher keeps light from its lower edges.
fn arm(s: &mut Shop) {
    s.solid(Pull::Ahead, &[(-44., 0.), (34., 0.), (34., 20.), (24., 36.5), (-28., 36.5), (-44., 20.)], (-230., 14.), (0., 0.), 0, DULL);
}

/// Where the two clamps and the battery sit along the arm.
const PLACES: [f32; 3] = [-23., -103., -186.];

/// Everything that does not move, on the arm of the mesh in `file`.
fn housing(s: &mut Shop, file: &str) {
    saddle(s);
    muzzle(s);
    magazine(s);
    panel(s);
    tail(s);
    let arm = actor::sleeve::cuts(file, &PLACES);
    clamp(s, PLACES[0], &arm[0]);
    clamp(s, PLACES[1], &arm[1]);
    battery(s, arm[2].at(0.));
}

/// The sole on the sleeve, with a plate on each side that reaches around the arm.
fn saddle(s: &mut Shop) {
    s.solid(Pull::Up, &plate((-23., 23.), (-133., -9.), 6.), (36., 44.), (0., 1.2), GUN, STEEL_FACE);
    for k in [-1., 1.] {
        let x = if k > 0. { (21., 27.) } else { (-27., -21.) };
        s.solid(Pull::Up, &plate(x, (-66., -30.), 1.4), (33., 47.), (0., 1.2), MILLED, STEEL_FACE);
        // Milled slots in the plate: cooling for the magazine.
        for i in 0..5 {
            let z = -61. + i as f32 * 6.;
            s.dull(if k > 0. { (24.4, 27.15) } else { (-27.15, -24.4) }, (39., 44.6), (z, z + 2.6), 0.3, PIT, DULL);
        }
        s.solid(Pull::Up, &plate(if k > 0. { (20., 26.) } else { (-26., -20.) }, (-109., -72.), 1.4), (35., 46.), (0., 1.4), GUN, STEEL_FACE);
    }
}

/// The squared block at the front: port, vents and the lugs of the prongs.
fn muzzle(s: &mut Shop) {
    // The step from the saddle, and the collar.
    s.solid(Pull::Up, &plate((-20., 20.), (-20., -8.), 3.), (42., 50.), (0., 1.), GUN, STEEL_FACE);
    s.block((-10.6, 10.6), (44., 58.6), (-15., -7.), 1.1, MILLED);
    // The coil of the ARC in its cradle: ceramic at both ends, copper between.
    for x in [(-10.8, -9.2), (9.2, 10.8)] {
        s.dull(x, (57., 63.6), (-14.2, -7.8), 0.8, CERAMIC, DULL);
    }
    s.bar(COIL - X * 9.6, COIL + X * 9.6, (1.9, 1.9), PIT, DULL, 10);
    for i in 0..WINDINGS {
        let x = winding(i);
        s.bar(COIL + X * x, COIL + X * (x + 1.5), (2.6, 2.6), COPPER, RUBBED, 14);
    }
    s.block((-10.2, 10.2), (44.5, 59.), (-7.4, 6.5), 0.9, GUN);
    // Ribs over the vents. What lies between them glows after a shot.
    for i in 0..4 {
        let z = -5.6 + i as f32 * 3.1;
        s.block((-9.4, 9.4), (58.4, 61.4), (z, z + 1.6), 0.5, MILLED);
    }
    for x in [(-10.4, -8.6), (8.6, 10.4)] {
        s.block(x, (58.2, 61.4), (-6.4, 5.8), 0.4, GUN);
    }
    s.decal(&plate((-8.6, 8.6), (-6., 5.4), 0.), 59.08, PIT, DULL);
    // The brake: four bars around the port, stepped back at the top.
    let (y, z) = (PORT.1, (6., PORT.2));
    s.block((-8.6, 8.6), (y + 3., y + 6.4), z, 0.7, MILLED);
    s.block((-8.6, 8.6), (y - 6.4, y - 3.), z, 0.7, MILLED);
    for x in [(-8.6, -4.6), (4.6, 8.6)] {
        s.block(x, (y - 3.4, y + 3.4), z, 0.6, MILLED);
        s.dull((x.0 - 0.1, x.1 + 0.1), (y - 1.6, y + 1.6), (8.4, 11.), 0.3, PIT, DULL);
    }
    s.solid(Pull::Ahead, &plate((-4.7, 4.7), (y - 3.1, y + 3.1), 0.2), (5.9, 6.7), (0., 0.), PIT, DULL);
    // What is left of two yellow stripes.
    for x in [-5.6, 0.6] {
        s.decal(&[(x, 7.4), (x + 2.6, 7.4), (x + 5., 12.4), (x + 2.4, 12.4)], y + 6.46, YELLOW, PAINT);
    }
    // Ears that hold the front ends of the rods, and the lugs of the hinges.
    for k in [-1., 1.] {
        let side = |a: f32, b: f32| if k > 0. { (a, b) } else { (-b, -a) };
        s.block(side(15.4, 22.8), (44., 61.6), (-19.6, -15.), 1., MILLED);
        s.solid(Pull::Ahead, &ring((k * ROD.0, ROD.1), 2.7, 6), (-15.4, -13.4), (0., 0.4), SHINE, STEEL_FACE);
        for y in [(47.6, 49.4), (56.6, 58.4)] {
            s.solid(Pull::Up, &plate(side(9.8, 16.4), (HINGE.2 - 3.2, HINGE.2 + 3.2), 1.6), y, (0.3, 0.3), GUN, STEEL_FACE);
        }
        s.bolt(V(k * HINGE.0, 58.4, HINGE.2), 1.9);
        s.bolt(V(k * 16.6, 50., -11.4), 1.7);
    }
}

/// The open magazine: a pit between two channels in which the rods lie.
fn magazine(s: &mut Shop) {
    s.solid(Pull::Up, &plate((-15., 15.), (-66., -20.), 0.), (42., 45.6), (0., 0.), PIT, DULL);
    for k in [-1., 1.] {
        let side = |a: f32, b: f32| if k > 0. { (a, b) } else { (-b, -a) };
        s.block(side(14.8, 23.), (43., 53.6), (-67., -19.), 0.6, GUN);
        s.block(side(21.4, 24.4), (43., 58.4), (-67., -36.), 0.8, MILLED);
        s.bar(V(k * ROD.0, ROD.1, -68.), V(k * ROD.0, ROD.1, -15.), (1.35, 1.35), SHINE, RUBBED, 12);
        // Scale marks for the armourer.
        for i in 0..if s.fine { 6 } else { 0 } {
            let z = -62. + i as f32 * 4.;
            s.decal(&plate(side(22., if i % 2 == 0 { 24. } else { 23.2 }), (z, z + 0.5), 0.), 58.46, ENGRAVED, PAINT);
        }
    }
    // Grooves for five rounds. Those on the side of the little finger have been fired.
    for i in 0..6 {
        let x = (i as f32 - 2.5) * PITCH;
        s.block((x - 0.5, x + 0.5), (45., 48.2), (-65., -37.), 0.25, GUN);
    }
    for z in [-61., -41.] {
        s.block((-14.8, 14.8), (45., 46.6), (z, z + 2.2), 0.3, MILLED);
    }
    // The lip that keeps the rounds down.
    s.block((-15., 15.), (52.4, 53.7), (-59.5, -56.6), 0.35, SHINE);
    // Arrows on it: this way round.
    for x in [-PITCH, 0., PITCH, 2. * PITCH] {
        s.decal(&[(x - 1.2, -59.), (x + 1.2, -59.), (x, -57.), (x, -57.)], 53.76, PIT, DULL);
    }
    // The plate behind the port, with the dark mouth of the bore.
    s.block((-14.6, 14.6), (44., 53.4), (-21.6, -19.), 0.4, GUN);
}

/// The panel. Buttons, digits and the pointer are lights or move, see [`Launcher::draw`].
fn panel(s: &mut Shop) {
    // The deck slopes towards the magazine.
    let side = [(-111., 42.), (-111., PANEL - 2.), (-109., PANEL), (-69.2, PANEL), (-66., PANEL - 3.), (-66., 42.)];
    s.solid(Pull::Across, &side, (-23.4, 23.4), (1.4, 1.4), GUN, STEEL_FACE);
    // A frame around the buttons.
    s.block((-18.8, 18.8), (56.6, 58.2), (-79.6, -69.6), 0.5, MILLED);
    for i in 0..4 {
        let x = button(i);
        s.decal(&plate((x - 3.9, x + 3.9), (-78.5, -70.7), 0.5), 58.26, PIT, DULL);
        s.solid(Pull::Up, &plate((x - 3.4, x + 3.4), (-78., -71.2), 0.7), (57., 59.6), (0., 0.7), RUBBER, DULL);
    }
    // The hood of the display: higher at the far side, which keeps the rain off the glass.
    s.block((-2.6, 21.4), (56.6, 59.), (-95.2, -93.4), 0.4, MILLED);
    s.block((-2.6, 21.4), (56.6, 60.4), (-83., -81.2), 0.5, MILLED);
    s.block((-2.6, -0.8), (56.6, 59.6), (-95., -81.4), 0.4, MILLED);
    s.block((19.6, 21.4), (56.6, 59.6), (-95., -81.4), 0.4, MILLED);
    s.decal(&plate((-1., 19.8), (-93.6, -82.8), 0.), 57.3, PIT, DULL);
    // The ring around the selector with a mark for every round.
    s.solid(Pull::Up, &ring((DIAL.0, DIAL.2), 9., 16), (56.6, 57.7), (0., 0.4), MILLED, STEEL_FACE);
    for i in 0..AMMO.len() {
        let (a, b) = bearing(i as f32).sin_cos();
        s.decal(&ring((DIAL.0 - a * 7.6, DIAL.2 + b * 7.6), 0.7, 8), 57.78, ENGRAVED, DULL);
    }
    // The bed of the switch, with worn yellow and black around it.
    s.block((SWITCH.0 - 6.4, SWITCH.0 + 6.4), (56.6, 57.8), (SWITCH.2 - 8.2, SWITCH.2 + 5.4), 0.5, PIT);
    for i in 0..3 {
        let x = SWITCH.0 - 5.6 + i as f32 * 4.;
        s.decal(&[(x, SWITCH.2 - 7.4), (x + 1.8, SWITCH.2 - 7.4), (x + 3.2, SWITCH.2 - 5.), (x + 1.4, SWITCH.2 - 5.)], 57.86, YELLOW, PAINT);
    }
    s.bar(SWITCH + Y * 0.6, SWITCH + Y * 1.9, (2.5, 2.2), SHINE, STEEL_FACE, 12);
    // The status light sits in a steel ring.
    s.bar(V(-1., 56.6, -101.), V(-1., 58.4, -101.), (2.4, 2.1), MILLED, STEEL_FACE, 12);
    s.words(V(-5.2, 57.06, -98.), "V-02", 0.56, Z, ENGRAVED);
    s.words(V(-5.2, 57.06, -102.6), "ARC", 0.46, Z, YELLOW);
    s.words(V(-2.4, 57.06, -106.4), "WARNING", 0.46, Z, YELLOW);
    for (x, z) in [(-21., -72.), (21., -72.), (-21., -99.4), (20.8, -108.)] {
        s.bolt(V(x, PANEL, z), 1.6);
    }
    // The lever that locks the magazine lies along the side.
    s.block((-26.4, -23.2), (49., 52.4), (-96., -70.), 0.5, SHINE);
    s.solid(Pull::Across, &ring((-72., 50.7), 3.4, 8), (-27.2, -23.2), (0., 0.6), MILLED, STEEL_FACE);
    s.dull((-27.2, -22.6), (48.4, 54.4), (-99.5, -93.5), 0.7, COVER, PAINT);
}

/// The low end towards the elbow: cooling fins and the socket of the cable.
fn tail(s: &mut Shop) {
    s.solid(Pull::Up, &plate((-18., 18.), (-135., -110.), 5.), (42., 51.4), (0., 1.2), GUN, STEEL_FACE);
    for i in 0..5 {
        let z = -130. + i as f32 * 3.7;
        s.block((-8., 14.), (50., 55.4), (z, z + 1.9), 0.62, MILLED);
    }
    s.block((-15.4, -9.6), (49., 55.), (-133., -121.), 0.8, MILLED);
}

/// One steel clamp in four short pieces on each side, and the strap that closes it
/// under the arm. The one on the side of the thumb has the teeth of a ratchet.
fn clamp(s: &mut Shop, z: f32, arm: &actor::sleeve::Cut) {
    let spot = |a: f32, off: f32| V(a.sin(), a.cos(), 0.) * (arm.at(a) + off) + Z * z;
    let fine = s.fine;
    let mut piece = |a: f32, b: f32, thick: f32, wide: f32, c: u32, made: f32, cut: f32| {
        let (p, q) = (spot(a, 0.), spot(b, 0.));
        let (along, old) = ((q - p).unit(), s.seat);
        let out = V(-along.1, along.0, 0.);
        let out = if out.dot(p + q) < 0. { out * -1. } else { out };
        s.seat = (p, [along, out, Z]);
        let long = (q - p).len();
        s.solid(Pull::Up, &plate((-0.2, long + 0.2), (-wide * 0.5, wide * 0.5), cut), (-1.5, thick), (0., cut.min(0.7)), c, made);
        s.seat = old;
    };
    for k in [-1., 1.] {
        for i in 0..4 {
            let a = 0.50 + i as f32 * 0.40;
            piece(k * (a + 0.03), k * (a + 0.37), 1.9, 9.6, if i % 2 == 0 { MILLED } else { GUN }, STEEL_FACE, 0.6);
            if k > 0. && (1..3).contains(&i) {
                for t in 0..if fine { 5 } else { 0 } {
                    let b = a + 0.06 + t as f32 * 0.058;
                    piece(b, b + 0.026, 2.9, 5., SHINE, STEEL_FACE, 0.2);
                }
            }
        }
        // Buckle and strap.
        piece(k * 2.08, k * 2.28, 2.6, 11.4, GUN, STEEL_FACE, 0.8);
    }
    for i in 0..12 {
        let a = 2.26 + i as f32 * 0.1475;
        piece(a, a + 0.15, 1.5, 8., RUBBER, DULL, 0.);
    }
    // Pins of the hinges, and the pawl on the teeth.
    for k in [-1., 1.] {
        for i in 1..4 {
            let p = spot(k * (0.50 + i as f32 * 0.40), 0.6);
            s.bar(p - Z * 5.2, p + Z * 5.2, (1.5, 1.5), SHINE, STEEL_FACE, 8);
        }
    }
}

/// The flat battery up the forearm and the armoured cable to it.
fn battery(s: &mut Shop, top: f32) {
    s.tipped(V(0., top + 1., PLACES[2]), 0.07, |s| {
        s.solid(Pull::Up, &plate((-17., 17.), (-20., 20.), 5.), (-6., 6.6), (0., 1.4), GUN, STEEL_FACE);
        s.block((-13., 13.), (6., 8.2), (-15., 9.), 0.8, MILLED);
        for i in 0..4 {
            let z = -12. + i as f32 * 4.6;
            s.dull((-10., 4.), (7.6, 8.35), (z, z + 1.8), 0.2, PIT, DULL);
        }
        s.words(V(-5.6, 8.27, -3.), "24V", 0.5, Z, YELLOW);
        for (x, z) in [(-13., 16.), (13., 16.), (-13., -17.), (13., -17.)] {
            s.bolt(V(x, 6.6, z), 1.6);
        }
    });
    // Rings of steel over the cable.
    let path = |t: f32| V(-12.5 + 9. * (t * TAU * 0.5).sin(), 52.4 + (top - 49.) * t + 5. * (t * TAU * 0.5).sin(), -132. - 36. * t);
    let steps = if s.fine { 26 } else { 9 };
    for i in 0..steps {
        let (a, b) = (path(i as f32 / steps as f32), path((i + 1) as f32 / steps as f32));
        let r = if i % 2 == 0 { 2.2 } else { 1.8 };
        s.bar(a, b, (r, r), if i % 2 == 0 { MILLED } else { GUN }, STEEL_FACE, 8);
    }
}

/// The carriage, resting at the front of its rods.
fn carriage(s: &mut Shop) {
    let (from, to) = (REST, REST + 13.);
    for k in [-1., 1.] {
        let side = |a: f32, b: f32| if k > 0. { (a, b) } else { (-b, -a) };
        s.block(side(14.4, 21.2), (53.9, 61.), (from, to), 0.9, GUN);
        for i in 0..4 {
            let z = from + 1.8 + i as f32 * 2.7;
            s.block(side(13.4, 20.4), (60.6, 62.4), (z, z + 1.3), 0.3, MILLED);
        }
    }
    // The bridge, higher in the middle, where the firing pin sits.
    s.solid(Pull::Ahead, &[(-15., 55.), (15., 55.), (15., 59.4), (8., 63.4), (-8., 63.4), (-15., 59.4)], (from + 0.6, to - 0.6), (0.7, 0.7), MILLED, STEEL_FACE);
    s.block((-3., 3.), (62.8, 65.), (from + 1.6, to - 1.8), 0.6, SHINE);
    for x in [-7.4, 4.4] {
        s.decal(&[(x, from + 2.), (x + 1.5, from + 2.), (x + 3., from + 11.), (x + 1.5, from + 11.)], 63.46, YELLOW, PAINT);
    }
    // An arrow on the pin: this way to load.
    s.decal(&[(-1.5, from + 5.), (1.5, from + 5.), (0., from + 2.6), (0., from + 2.6)], 65.06, PIT, DULL);
    s.decal(&plate((-0.5, 0.5), (from + 5., from + 8.6), 0.), 65.06, PIT, DULL);
    // The handle to pull it back by hand.
    s.block((-26.6, -20.4), (55.4, 58.8), (from + 3., from + 9.), 0.7, SHINE);
}

/// A spring from 0 to 1 along z, wound around the origin.
fn spring(s: &mut Shop) {
    const TURNS: f32 = 8.;
    let steps = if s.fine { 88 } else { 40 };
    let point = |i: usize, a: f32| {
        let t = i as f32 / steps as f32;
        let (sin, cos) = (t * TURNS * TAU).sin_cos();
        let out = V(sin, cos, 0.);
        let (u, v) = a.sin_cos();
        // The wire is squeezed along z, because the whole thing is stretched later.
        (out * (2.75 + 0.5 * u) + Z * (t + 0.5 * v / 30.), out * u + Z * v)
    };
    for i in 0..steps {
        for j in 0..5 {
            let (a, b) = (j as f32 / 5. * TAU, (j + 1) as f32 / 5. * TAU);
            let q = [point(i, a), point(i, b), point(i + 1, b), point(i + 1, a)];
            s.faces.push(Face { p: q.map(|q| q.0), n: q.map(|q| q.1), c: SHINE, made: RUBBED });
        }
    }
}

/// One round, lying at the origin with its tip towards the hand.
fn round(s: &mut Shop, c: u32) {
    let sides = 14;
    s.bar(V(0., 0., -63.6), V(0., 0., -62.), (2.6, 2.6), SHINE, STEEL_FACE, sides);
    s.bar(V(0., 0., -62.4), V(0., 0., -46.), (2.3, 2.3), BRASS, STEEL_FACE, sides);
    s.bar(V(0., 0., -46.4), V(0., 0., -44.), (2.6, 2.6), GUN, STEEL_FACE, sides);
    s.bar(V(0., 0., -44.2), V(0., 0., -40.), (2.35, 2.2), c, TIP, sides);
    s.bar(V(0., 0., -40.4), V(0., 0., -36.4), (2.15, 0.7), c, TIP, sides);
}

/// What is left of a round after the shot: the hot case, black at its mouth. The origin is
/// its middle.
fn case(s: &mut Shop) {
    s.bar(V(0., 0., -8.8), V(0., 0., -7.2), (2.6, 2.6), SHINE, STEEL_FACE, 14);
    s.bar(V(0., 0., -7.6), V(0., 0., 8.6), (2.3, 2.3), 0xd8a24a, TIP, 14);
    s.bar(V(0., 0., 8.5), V(0., 0., 8.8), (2., 2.), PIT, DULL, 14);
}

/// The knob of the selector around its own axis. The pointer looks to +Z.
fn knob(s: &mut Shop) {
    s.solid(Pull::Up, &ring((0., 0.), 5.6, 12), (0.4, 2.4), (0., 0.5), GUN, STEEL_FACE);
    s.solid(Pull::Up, &[(-1.9, -5.2), (1.9, -5.2), (1.9, 3.6), (0., 6.2), (-1.9, 3.6)], (2., 5.6), (0., 0.6), MILLED, STEEL_FACE);
    s.decal(&[(-0.6, 0.4), (0.6, 0.4), (0.6, 3.6), (0., 4.6), (-0.6, 3.6)], 5.68, 0xe6e2d6, PAINT);
}

/// The red cover of the switch, open, around its hinge.
fn cover(s: &mut Shop) {
    s.dull((-5.6, 5.6), (3., 4.2), (0., 12.6), 0.5, COVER, PAINT);
    for x in [(-5.6, -4.4), (4.4, 5.6)] {
        s.dull(x, (-0.4, 3.4), (0., 12.), 0.3, COVER, PAINT);
    }
    s.dull((-5.6, 5.6), (0.4, 3.6), (11.4, 12.6), 0.3, COVER, PAINT);
    s.bar(V(-6.2, 1.2, 0.8), V(6.2, 1.2, 0.8), (1.1, 1.1), SHINE, STEEL_FACE, 8);
}

/// The lever of the switch, standing on its ball.
fn toggle(s: &mut Shop) {
    s.bar(O, Y * 6.2, (0.8, 1.35), SHINE, RUBBED, 10);
    s.bar(Y * 5.8, Y * 7.6, (1.5, 1.2), SHINE, RUBBED, 10);
}

/// One prong of the ARC around its hinge, pointing ahead: ceramic discs, then copper.
fn prong(s: &mut Shop) {
    s.solid(Pull::Up, &ring((0., 0.), 2.9, 8), (-3.3, 3.3), (0.4, 0.4), MILLED, STEEL_FACE);
    s.block((-1.5, 1.5), (-1.9, 1.9), (0., 5.), 0.4, GUN);
    for i in 0..3 {
        let z = 4.4 + i as f32 * 2.;
        s.bar(Z * z, Z * (z + 1.5), (2.7, 2.4), CERAMIC, DULL, 12);
    }
    s.bar(Z * 4.4, Z * 11.4, (1.7, 1.7), CERAMIC, DULL, 10);
    s.solid(Pull::Up, &[(-1.5, 10.6), (1.5, 10.6), (1.5, 16.), (0.3, 20.6), (-0.3, 20.6), (-1.5, 16.)], (-1.3, 1.3), (0.4, 0.4), COPPER, RUBBED);
}

/// The middle of the coil, in metres.
pub(super) fn coil() -> V {
    COIL * 0.001
}
/// Where one winding of the coil begins, along x.
fn winding(i: usize) -> f32 {
    -9. + 18. / WINDINGS as f32 * i as f32 + 0.25
}
/// Where a button sits: number 0 on the left for the player.
fn button(i: usize) -> f32 {
    (1.5 - i as f32) * 8.8
}
/// The bearing of a round on the selector, clockwise from the hand.
fn bearing(round: f32) -> f32 {
    round / AMMO.len() as f32 * TAU
}
/// The letter of a round on the display.
fn letter(round: usize) -> char {
    match AMMO[round] {
        "SEDATIVE" => 'D',
        "SHOCK" => 'H',
        name if arcing(name) => 'C',
        name => name.chars().next().unwrap_or('-'),
    }
}
/// The dots of a letter, column by column. The S has wide openings here, or one takes it
/// for an eight at this size.
fn shape(letter: char) -> [u8; 5] {
    if letter == 'S' { [70, 73, 73, 73, 49] } else { glyph(letter as u8) }
}
/// How many rounds are to be seen in the magazine. The ARC burns a charge of up to 100
/// instead, from three cells of which one after the other runs dry.
fn lying(ammo: i32, charge: bool) -> i32 {
    if charge { (ammo.max(0) + 33) / 34 } else { ammo.max(0) }
}
/// Where a prong ends when it is out, in millimetres: `k` is 1 on the side of the thumb
/// and -1 on the other. Electricity leaves in the middle between the two.
pub(super) fn tip(k: f32) -> V {
    let (s, c) = (4f32).to_radians().sin_cos();
    HINGE + V((k - 1.) * HINGE.0 - k * s * 20.6, 0., c * 20.6)
}
/// Which way the lever of the switch lies, -1..1, while the selector is on its way at
/// `at`: to one side for even places and to the other for odd ones.
fn lever(at: f32) -> f32 {
    let way = (at.rem_euclid(2.) - 1.).abs() * 2. - 1.;
    (-way * 1.8).clamp(-1., 1.)
}
/// 0..1 with a gentle start and end.
fn smoothly(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
/// Whether this kind of round needs the two prongs.
fn arcing(name: &str) -> bool {
    name.starts_with("ARC")
}
impl Game {
    /// Whether the loaded round makes the launcher fold out its prongs.
    pub fn pronged(&self) -> bool {
        arcing(AMMO[self.round])
    }
}
/// Bars of a digit that are lit: top, right above, right below, bottom, left below, left
/// above, middle.
fn bars(c: char) -> [bool; 7] {
    let lit = match c {
        '0' => "abcdef",
        '1' => "bc",
        '2' => "abdeg",
        '3' => "abcdg",
        '4' => "bcfg",
        '5' => "acdfg",
        '6' => "acdefg",
        '7' => "abc",
        '8' => "abcdefg",
        '9' => "abcdfg",
        _ => "g",
    };
    std::array::from_fn(|i| lit.contains((b'a' + i as u8) as char))
}

/// How far back the carriage is `t` seconds after a shot, 0..1: thrown back at once,
/// pushed forward again by its springs, with a small bounce.
fn recoil(t: f32) -> f32 {
    match t {
        t if t < 0. => 0.,
        t if t < 0.035 => (t / 0.035).sqrt(),
        t if t < 0.07 => 1.,
        t if t < 0.21 => 1. - ((t - 0.07) / 0.14).powi(2),
        t if t < 0.29 => 0.07 * ((t - 0.21) / 0.08 * TAU * 0.5).sin(),
        _ => 0.,
    }
}
/// The same when another round is chosen: half as far and slower.
fn rack(t: f32) -> f32 {
    if (0. ..0.26).contains(&t) { 0.8 * (t / 0.26 * TAU * 0.5).sin().powf(0.6) } else { 0. }
}
/// How far a row of equal things has to be moved, -1..1, when it still has to go on by
/// `d` places. Whole places cannot be told apart.
fn place(d: f32) -> f32 {
    if d > 0. { d - (d.ceil() - 1.) } else if d < 0. { d - (d.floor() + 1.) } else { 0. }
}
/// Seconds since another round was chosen. `picked` counts down from 1.8.
fn chosen(g: &Game) -> f32 {
    if g.picked > 0. { (1.8 - g.picked).max(0.) } else { 99. }
}

/// Draw something at a place in millimetres.
unsafe fn at(p: V, draw: &dyn Fn()) {
    glPushMatrix();
    glTranslatef(p.0 * 0.001, p.1 * 0.001, p.2 * 0.001);
    draw();
    glPopMatrix();
}
/// Where the empty case is `t` seconds after a shot, in millimetres, and how far it has
/// turned, in degrees. It leaves when the carriage is at its end.
fn thrown(t: f32, down: V) -> Option<(V, f32)> {
    let t = t - 0.03;
    // Far out of the picture by then.
    if !(0. ..0.6).contains(&t) {
        return None;
    }
    let p = V(-6., BED + 9., -48.) + V(-560., 1500., -120.) * t + down * (4905. * t * t);
    Some((p, t * 1500.))
}

/// The launcher with everything that moves, ready to be drawn.
pub(super) struct Launcher {
    housing: Mesh,
    carriage: Mesh,
    spring: Mesh,
    knob: Mesh,
    cover: Mesh,
    toggle: Mesh,
    prong: Mesh,
    case: Mesh,
    rounds: [Mesh; AMMO.len()],
    flare: Mesh,
}

impl Launcher {
    pub(super) unsafe fn load(legacy: bool, colors: [u32; AMMO.len()]) -> Self {
        let part = |make: fn(&mut Shop)| {
            let mut s = Shop::new(true);
            make(&mut s);
            s
        };
        let mut below = part(arm);
        below.faces.clear();
        let mut body = Shop::new(true);
        housing(&mut body, "suit_arms.nac");
        let mesh = |s: &Shop, near: &[&Shop]| Mesh::build(legacy, |b| s.finish(near, b));
        Launcher {
            housing: mesh(&body, &[&below]),
            carriage: mesh(&part(carriage), &[&body]),
            spring: mesh(&part(spring), &[]),
            knob: mesh(&part(knob), &[]),
            cover: mesh(&part(cover), &[]),
            toggle: mesh(&part(toggle), &[]),
            prong: mesh(&part(prong), &[]),
            case: mesh(&part(case), &[]),
            rounds: colors.map(|c| {
                let mut s = Shop::new(true);
                round(&mut s, c);
                mesh(&s, &[])
            }),
            flare: Mesh::build(legacy, flare),
        }
    }

    /// Draw it at the place that is set, with the shader for metal. `calm` is for eyes
    /// that cannot take flashes. `down` is where things fall to, seen from the launcher.
    pub(super) unsafe fn draw(&self, g: &Game, down: V, lights: &mut geometry::Stream, legacy: bool, calm: bool) {
        self.housing.draw();
        // The ARC throws nothing back, the carriage only trembles in its current.
        let kick = if g.pronged() { 0.05 * g.arc.on * (g.clock * 70.).sin().abs() } else { recoil(g.poise.fired) };
        let back = kick.max(rack(chosen(g))).max(g.poise.open) * TRAVEL;
        at(Z * -back, &|| self.carriage.draw());
        for k in [-1., 1.] {
            at(V(k * ROD.0, ROD.1, STOP), &|| {
                glScalef(1., 1., REST - back - STOP);
                self.spring.draw()
            });
        }
        // The rounds move up by one place. The next ones lie on the side of the thumb.
        let left = lying(g.ammo[g.round], g.pronged());
        let step = place(g.poise.drum);
        for i in 0..4 {
            let x = i as f32 + step;
            if i < left && x < 3.1 {
                at(V(x * PITCH, BED, 0.), &|| self.rounds[g.round].draw());
            }
        }
        at(DIAL, &|| {
            glRotatef(-bearing(g.round as f32 - g.poise.dial).to_degrees(), 0., 1., 0.);
            self.knob.draw()
        });
        at(LID, &|| {
            glRotatef(-90., 0., 1., 0.);
            glRotatef(OPEN.to_degrees(), 1., 0., 0.);
            self.cover.draw()
        });
        // The lever lies to one side or the other, and changes over with every choice.
        let lean = lever(g.round as f32 - g.poise.dial);
        at(SWITCH + Y * 1.4, &|| {
            glRotatef(lean * 24., 1., 0., 0.);
            self.toggle.draw()
        });
        // The empty case of the last shot, thrown out over the side of the little finger.
        // The ARC has none.
        if let (Some((p, turn)), false) = (thrown(g.poise.fired, down), g.pronged()) {
            at(p, &|| {
                glRotatef(turn, 0.25, 1., 0.1);
                self.case.draw()
            });
        }
        self.shine(g, lights, legacy, calm);
    }

    /// Only its lights and the prongs: all that is seen to change on the body in the
    /// third person, except for [`heat`](Self::heat).
    pub(super) unsafe fn shine(&self, g: &Game, lights: &mut geometry::Stream, legacy: bool, calm: bool) {
        let out = smoothly(g.poise.prongs);
        for k in [-1., 1.] {
            at(V(k * HINGE.0, HINGE.1, HINGE.2), &|| {
                glRotatef(k * (180. - 184. * out), 0., 1., 0.);
                self.prong.draw()
            });
        }
        self.lights(g, &mut lights.batch, calm);
        lights.flush(legacy);
    }
    /// What is hot or full of current. It is added to the picture, on top of everything
    /// else that belongs to the player.
    pub(super) unsafe fn heat(&self, g: &Game, lights: &mut geometry::Stream, legacy: bool, calm: bool) {
        self.glow(g, &mut lights.batch, calm);
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        lights.flush(legacy);
        glDepthMask(1);
        glBlendFunc(770, 771);
        glDisable(3042);
    }

    /// Everything that glows.
    fn lights(&self, g: &Game, b: &mut Batch, calm: bool) {
        let c = ROUND_COLORS[g.round];
        let since = chosen(g);
        let lamp = |b: &mut Batch, x: (f32, f32), y: f32, z: (f32, f32), c: u32, power: f32| {
            b.color(c, 1.);
            b.tag([power, LAMP, 0., 1.]);
            b.normal(0., 1., 0.);
            for (x, z) in [(x.0, z.0), (x.1, z.0), (x.1, z.1), (x.0, z.1)] {
                b.vertex(V(x, y, z) * 0.001);
            }
        };
        // Buttons. The rounds are spread over them in turn. After a choice a light runs
        // along the row once.
        for i in 0..4 {
            let x = button(i);
            let run = if calm { 0. } else { (1. - (since / 0.075 - i as f32 - 0.5).abs()).max(0.) };
            let mine = i == g.round % 4;
            let power = run.max(if mine { 0.8 } else { 0.012 });
            lamp(b, (x - 2.6, x + 2.6), 59.66, (-77.2, -72.), c, power);
        }
        // The kind of round: a dark letter on a lit field, so that nobody takes the S of
        // the spikes for a five in front of the number.
        lamp(b, (13.9, 19.5), 57.5, (-93.1, -83.3), c, 0.62);
        for (i, column) in shape(letter(g.round)).into_iter().enumerate() {
            for j in (0..7).filter(|j| column & (1 << j) != 0) {
                // Read towards -X, written from the top down.
                let (x, z) = (18.9 - i as f32 * 0.88, -84.4 - j as f32 * 1.08);
                lamp(b, (x - 0.9, x), 57.6, (z - 1.1, z), PIT, 0.);
            }
        }
        // A half digit for a charge of a hundred, as on a meter, then tens and ones.
        let left = g.ammo[g.round].clamp(0, 199);
        for z in [(-91.7, -88.5), (-87.9, -84.7)] {
            lamp(b, (11.85, 12.9), 57.5, z, c, if left > 99 { 1. } else { 0.012 });
        }
        let (tens, ones) = ((left / 10 % 10) as u8, (left % 10) as u8);
        let digits = [(b'0' + tens) as char, (b'0' + ones) as char];
        for (i, d) in digits.into_iter().enumerate() {
            // The corner below on the left, for the player.
            let (x, z) = (10.5 - i as f32 * 5.8, -92.2);
            const W: f32 = 4.2;
            const H: f32 = 8.;
            const T: f32 = 1.05;
            let places = [
                ((0.7, W - 0.7), (H - T, H)),
                ((W - T, W), (H * 0.5 + 0.3, H - 0.5)),
                ((W - T, W), (0.5, H * 0.5 - 0.3)),
                ((0.7, W - 0.7), (0., T)),
                ((0., T), (0.5, H * 0.5 - 0.3)),
                ((0., T), (H * 0.5 + 0.3, H - 0.5)),
                ((0.7, W - 0.7), ((H - T) * 0.5, (H + T) * 0.5)),
            ];
            for (on, (u, v)) in bars(d).into_iter().zip(places) {
                lamp(b, (x - u.0, x - u.1), 57.5, (z + v.0, z + v.1), c, if on { 1. } else { 0.012 });
            }
        }
        // The mark of the loaded round on the selector.
        let (a, z) = bearing(g.round as f32).sin_cos();
        let (x, z) = (DIAL.0 - a * 7.6, DIAL.2 + z * 7.6);
        lamp(b, (x - 0.75, x + 0.75), 57.86, (z - 0.75, z + 0.75), c, 1.);
        // The status light: calm green, or red and blinking when nothing is left.
        let (c, power) = match left {
            0 if calm || (g.clock * 2.2).fract() < 0.5 => (RED, 1.),
            0 => (RED, 0.06),
            _ => (0x4fd07c, 0.22),
        };
        lamp(b, (-2.2, 0.2), 58.6, (-102.2, -99.8), c, power);
        b.tag([0., 0., 0., 1.]);
    }
    /// What glows with heat or current. It is added to the picture.
    fn glow(&self, g: &Game, b: &mut Batch, calm: bool) {
        // The coil of the ARC, in the colour of its light. It hums, and flares up when the
        // arc burns.
        let hum = if calm { 0. } else { 0.06 * (g.clock * 47.).sin() + 0.05 * (g.clock * 31.).sin() };
        let charge = g.poise.prongs * (0.5 + hum) + 0.9 * g.arc.on;
        if charge > 0.01 {
            b.color(ROUND_COLORS[g.round], 1.);
            b.tag([charge, FIRE, 0., 1.]);
            for i in 0..WINDINGS {
                let x = winding(i);
                let edge = |a: i32| (a as f32 * 0.4).sin_cos();
                for j in -4..4 {
                    for (x, (s, c)) in [(x + 0.1, edge(j)), (x + 1.4, edge(j)), (x + 1.4, edge(j + 1)), (x + 0.1, edge(j + 1))] {
                        b.normal(0., c, s);
                        b.vertex((COIL + V(x, c * 2.68, s * 2.68)) * 0.001);
                    }
                }
            }
        }
        // While the arc burns, the copper glows towards the tips.
        let bite = g.arc.on * smoothly(g.poise.prongs);
        if bite > 0.01 {
            b.color(ROUND_COLORS[g.round], 1.);
            b.normal(0., 1., 0.);
            for k in [-1., 1.] {
                let (foot, end) = (tip(k) - Z * 9.4, tip(k));
                for (p, power) in [(foot - X * 1.3, 0.), (foot + X * 1.3, 0.), (end + X * 0.4, 1.), (end - X * 0.4, 1.)] {
                    b.tag([bite * power, FIRE, 0., 1.]);
                    b.vertex((p + Y * 1.4) * 0.001);
                }
            }
        }
        // Hot gas between the ribs for a moment after a shot.
        let fresh = if g.pronged() { 0. } else { (1. - g.poise.fired / 0.4).max(0.) };
        let heat = fresh.powi(2) * if calm { 0.3 } else { 0.8 };
        if heat > 0. {
            b.color(0xff6a20, 1.);
            b.normal(0., 1., 0.);
            for z in [-5.8, -2., 1.7] {
                // Hottest in the middle, in front of the bore.
                for (x, k) in [(-8.4, 0.15), (0., 1.)] {
                    for (x, z, k) in [(x, z, k), (x + 8.4, z, 1.15 - k), (x + 8.4, z + 3.5, 1.15 - k), (x, z + 3.5, k)] {
                        b.tag([heat * k, FIRE, 0., 1.]);
                        b.vertex(V(x, 59.2, z) * 0.001);
                    }
                }
            }
        }
        b.tag([0., 0., 0., 1.]);
    }

    /// The flash in front of the port, `size` 0..1. Added to the picture.
    pub(super) unsafe fn flash(&self, size: f32) {
        glPushMatrix();
        glTranslatef(arsenal::MUZZLE.0, arsenal::MUZZLE.1, arsenal::MUZZLE.2);
        glScalef(size, size, size);
        self.flare.draw();
        glPopMatrix();
    }
}

/// The flash at the port: a flat tongue as wide as the port, and short ones to the sides
/// and upwards, where the brake lets the gas out. It is added to the picture, and fades
/// to nothing at its ends. The origin is the port.
fn flare(b: &mut Batch) {
    const SIDES: usize = 10;
    let mut tongue = |way: V, side: V, up: V, long: f32, c: u32, power: f32| {
        // Along the flame: how far, how wide, how bright.
        let rings = [(-0.02, 0.5, 1.), (0.12, 0.95, 0.9), (0.3, 1., 0.5), (0.6, 0.7, 0.16), (1., 0.15, 0.)];
        b.color(c, 1.);
        for w in rings.windows(2) {
            for i in 0..SIDES {
                for (r, i) in [(w[0], i), (w[0], i + 1), (w[1], i + 1), (w[1], i)] {
                    let (s, k) = (i as f32 / SIDES as f32 * TAU).sin_cos();
                    let out = side * (s * r.1) + up * (k * r.1);
                    let n = out.unit();
                    b.tag([r.2 * power, FIRE, 0., 1.]);
                    b.normal(n.0, n.1, n.2);
                    b.vertex((way * (long * r.0) + out) * 0.001);
                }
            }
        }
    };
    tongue(Z, X * 4., Y * 2.6, 50., 0xffe6c0, 1.6);
    tongue(Z, X * 10., Y * 6., 34., 0xff9a48, 0.9);
    tongue(V(0.16, 0.05, 0.98), X * 6., Y * 4., 40., 0xffa050, 0.7);
    for k in [-1., 1.] {
        tongue(V(k * 0.8, 0.14, 0.58), Z * 4.5, Y * 3.6, 26., 0xffa858, 0.9);
    }
}

/// The whole launcher in one piece, as it is worn on a body: at rest and without lights,
/// see [`Launcher::shine`].
pub(super) fn worn(b: &mut Batch) {
    let mut s = Shop::new(false);
    arm(&mut s);
    s.faces.clear();
    housing(&mut s, "suit.nac");
    carriage(&mut s);
    for i in 0..3 {
        s.seat = (V(i as f32 * PITCH, BED, 0.), ONES);
        round(&mut s, BRASS);
    }
    s.seat = (DIAL, ONES);
    knob(&mut s);
    s.seat = (O, ONES);
    s.seat = (LID, [Z, Y, X * -1.]);
    s.tipped(O, OPEN, cover);
    s.seat = (O, ONES);
    s.finish(&[], b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_round_has_its_own_letter() {
        let letters: std::collections::BTreeSet<char> = (0..AMMO.len()).map(letter).collect();
        assert_eq!(letters.len(), AMMO.len());
        assert!(letters.iter().all(|&c| shape(c) != [0; 5]), "a letter that cannot be written");
        let digits: std::collections::BTreeSet<_> = ('0'..='9').map(bars).collect();
        assert_eq!(digits.len(), 10, "two digits look the same");
    }

    #[test]
    fn it_is_small_enough_for_a_wrist() {
        let mut s = Shop::new(false);
        for part in [saddle, muzzle, magazine, panel, tail, carriage] {
            part(&mut s);
        }
        let all = |f: fn(V) -> f32| s.faces.iter().flat_map(|q| q.p).map(f).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
        let (x, y, z) = (all(|p| p.0), all(|p| p.1), all(|p| p.2));
        assert!(x.1 - x.0 <= 55., "{x:?}");
        assert!(y.1 <= 42. + 30., "{y:?}");
        assert!((120. ..=150.).contains(&(z.1 - z.0)), "{z:?}");
        assert!((z.1 - PORT.2).abs() < 0.1, "shots leave from the front end");
    }

    #[test]
    fn it_does_not_cost_too_much() {
        let faces = |fine: bool| {
            let mut s = Shop::new(fine);
            housing(&mut s, "suit_arms.nac");
            s.faces.len()
        };
        let (near, far) = (faces(true), faces(false));
        assert!((4_000..30_000).contains(&near) && far < 5_000, "{near} {far}");
    }

    #[test]
    fn equal_things_move_by_one_place() {
        // A row that still has to go on by one place starts there and ends at rest.
        assert_eq!((place(1.), place(0.), place(-1.)), (1., 0., -1.));
        assert!((place(1.4) - 0.4).abs() < 1e-5 && (place(-2.3) + 0.3).abs() < 1e-5);
    }

    #[test]
    fn choosing_a_round_moves_the_pointer_but_a_shot_does_not() {
        let mut g = Game::new();
        g.menu = false;
        g.cycle(1);
        assert_eq!((g.poise.dial, g.poise.drum), (1., 1.));
        assert!(g.sounds.contains(&Cue::Flick));
        for _ in 0..60 {
            g.tick(1. / 120., &[0; 512]);
        }
        assert!(g.poise.dial < 0.01);
        g.attack(false);
        assert_eq!((g.poise.dial < 0.01, g.poise.drum > 0.9), (true, true));
    }

    #[test]
    fn the_carriage_stays_open_over_an_empty_magazine() {
        let mut g = Game::new();
        g.menu = false;
        g.ammo[g.round] = 1;
        let hold = |g: &mut Game| (0..60).for_each(|_| g.tick(1. / 120., &[0; 512]));
        hold(&mut g);
        assert!(g.poise.open < 0.01);
        g.attack(false);
        hold(&mut g);
        assert!(g.ammo[g.round] == 0 && g.poise.open > 0.99);
        g.ammo[g.round] = 5;
        hold(&mut g);
        assert!(g.poise.open < 0.01, "fresh rounds close it");
    }

    #[test]
    fn the_cells_of_the_arc_run_dry_one_by_one() {
        assert_eq!([100, 69, 68, 34, 1, 0].map(|n| lying(n, true)), [3, 3, 2, 1, 1, 0]);
        assert_eq!((lying(2, false), lying(-1, false)), (2, 0));
        // Electricity leaves in the middle, in front of the port.
        let middle = (tip(1.) + tip(-1.)) * 0.5;
        assert!((middle - V(PORT.0, PORT.1, middle.2)).len() < 0.01 && middle.2 > PORT.2 + 5.);
    }

    #[test]
    fn the_lever_never_jumps() {
        assert_eq!((lever(0.), lever(1.), lever(2.), lever(-1.)), (-1., 1., -1., 1.));
        for i in 0..400 {
            let at = i as f32 * 0.01 - 2.;
            assert!((lever(at + 0.01) - lever(at)).abs() < 0.05);
        }
    }

    #[test]
    fn the_empty_case_flies_up_and_falls_away() {
        let down = Y * -1.;
        assert!(thrown(0., down).is_none() && thrown(99., down).is_none());
        let height = |t: f32| thrown(t, down).map_or(0., |p| p.0 .1);
        assert!(height(0.12) > BED + 40. && height(0.6) < BED - 300.);
    }

    #[test]
    fn the_carriage_comes_back_to_rest() {
        assert_eq!((recoil(0.), recoil(99.), rack(99.)), (0., 0., 0.));
        assert_eq!(recoil(0.05), 1.);
        // Before the next shot is possible, even with the faster cycle.
        assert!(recoil(0.28).abs() < 0.03);
        // It never leaves its rods and never jumps on the way forward.
        let mut last = 1.;
        for i in 0..100 {
            let t = 0.05 + i as f32 * 0.003;
            assert!((0. ..=1.).contains(&recoil(t)) && (recoil(t) - last).abs() < 0.07, "{t}");
            last = recoil(t);
        }
        assert!(STOP < REST - TRAVEL - 6., "the springs need room");
    }

    #[test]
    fn corners_are_darker_than_open_faces() {
        let mut s = Shop::new(true);
        s.block((-10., 10.), (0., 2.), (-10., 10.), 0., GUN);
        s.block((-10., 0.), (2., 12.), (-10., 10.), 0., GUN);
        let all: Vec<&Solid> = s.solids.iter().collect();
        let open = Shop::light(V(9., 2., 0.), Y, &all);
        let corner = Shop::light(V(0.3, 2., 0.), Y, &all);
        assert!(open > 0.8 && corner < open - 0.2, "{open} {corner}");
    }
}

//! Draws the arc of arc.rs: a channel of light from the launcher to its target.
//!
//! How it is made: a smooth curve leads from the launcher to the target. Around it runs
//! a crooked line, bent at many sizes at once like real lightning, calm near the launcher
//! and wilder near the target. It strikes 26 times a second, and in between it creeps.
//! Two or three thinner ones wind around it, short branches end in the air.
//!
//! All of it is cut into strokes, measured in pixels. A stroke covers a small rectangle,
//! and arc.frag works out how far each pixel is from the stroke's middle line. Strokes
//! do not add up where they overlap, the brighter one wins. So there are no knots
//! where two of them meet.
//!
//! The glow in the air around it is made of strokes of its own, and those do add up:
//! each one is the light that this piece of the line sends towards the eye. Together
//! they give exactly the light of the whole line, again without knots. It lies over
//! bright walls and dark gloves alike.
use super::*;
use crate::arc::Struck;
use hall::Camera;

extern "C" {
    fn glBlendEquation(mode: u32);
    fn glUniform1f(at: i32, value: f32);
}
/// Keep the brighter one of two values.
const MAX: u32 = 0x8008;
const ADD: u32 = 0x8006;

/// New lines per second, and points along one of them.
const STRIKES: f32 = 26.;
const POINTS: usize = 128;
/// The farthest the line strays from its curve, as a share of its length.
const STRAY: f32 = 0.06;
/// This much of the arc, measured from the eye, is drawn together with the hands.
const NEAR: f32 = 1.25;

/// One piece of a line on the picture. Both ends have a place in pixels and a depth.
#[derive(Clone, Copy)]
struct Stroke {
    ends: [[f32; 3]; 2],
    /// Half the thickness at both ends, in pixels, and the brightness.
    thick: [f32; 2],
    power: [f32; 2],
    /// Radius of the glow around it, for the strokes that are such a glow.
    halo: f32,
    /// 0: electric, 1: glowing metal.
    warm: f32,
}

/// Random number 0..1 that belongs to two others.
fn hash(a: i32, b: i32) -> f32 {
    let mut x = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77);
    x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ (x >> 12)).wrapping_mul(0x297a_2d39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}
fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The rhythm of the arc. With flashes switched off everything about it is slow.
#[derive(Clone, Copy)]
struct Beat {
    time: f32,
    calm: bool,
}
impl Beat {
    /// Which picture of a series is on at `rate` pictures a second, and how much of it is
    /// over.
    fn step(self, rate: f32) -> (i32, f32) {
        let t = self.time * if self.calm { (rate * 0.12).min(2.4) } else { rate };
        (t.floor() as i32, t.fract())
    }
    /// The same for something that stays for `long` pictures and began `shift` pictures
    /// earlier than the others: which one it is, and its strength. That is 1, or with
    /// flashes switched off it swells and fades, so that nothing appears at once.
    fn turn(self, rate: f32, shift: i32, long: i32) -> (i32, f32) {
        let (n, part) = self.step(rate);
        let n = n + shift;
        let age = (n.rem_euclid(long) as f32 + part) / long as f32;
        (n.div_euclid(long), if self.calm { (age * std::f32::consts::PI).sin() } else { 1. })
    }
    /// Random -1..1, number `i` of `seed`. It jumps `rate` times a second, or glides.
    fn random(self, seed: i32, i: i32, rate: f32, glide: bool) -> f32 {
        let (n, part) = self.step(rate);
        let at = |n: i32| hash(n.wrapping_mul(7919).wrapping_add(seed), i) * 2. - 1.;
        if glide || self.calm { at(n) + (at(n + 1) - at(n)) * soft(part) } else { at(n) }
    }
    /// Brightness that jumps with every strike: low..high.
    fn flicker(self, seed: i32, low: f32, high: f32) -> f32 {
        if self.calm { (low + high) * 0.5 } else { low + (high - low) * (self.random(seed, 0, STRIKES, false) * 0.5 + 0.5) }
    }
}

/// How bright the whole arc is at this moment, about 1. The light on the walls uses the
/// same number as the line.
pub(crate) fn flicker(time: f32, calm: bool) -> f32 {
    let beat = Beat { time, calm };
    beat.flicker(5, 0.72, 1.18) * beat.flicker(6, 0.85, 1.1)
}

/// The smooth curve the arc follows.
struct Guide {
    p: [V; 4],
    long: f32,
}
impl Guide {
    fn new(from: V, out: V, bow: V, to: V, beat: Beat) -> Self {
        let long = (to - from).len().max(0.02);
        let d = (to - from) * (1. / long);
        // Hot air rises and takes the middle along, until the arc finds a shorter way.
        let (_, part) = beat.step(2.1);
        let lift = if beat.calm { 0.2 } else { part.powf(0.7) - 0.25 };
        let rise = Y * (long * 0.028 * lift);
        let mid = (from + to) * 0.5;
        let lag = bow - mid;
        let lead = (long * 0.26).min(0.8);
        // Near the launcher it goes where the barrel points, but not too far aside.
        let way = (d * 2.4 + out).unit();
        Self { p: [from, from + way * lead, from + d * (long * 0.62) + lag * 1.33 + rise * 1.33, to], long }
    }
    fn at(&self, t: f32) -> V {
        let s = 1. - t;
        self.p[0] * (s * s * s) + self.p[1] * (3. * s * s * t) + self.p[2] * (3. * s * t * t) + self.p[3] * (t * t * t)
    }
}

/// A crooked line along a curve: its points, and how far along they are, 0..1.
struct Line {
    at: Vec<V>,
    way: Vec<f32>,
    /// Without the finest bends, for the glow around it.
    mild: Vec<V>,
}

/// How far along the curve point `u` (0..1) is. Points are close together near the
/// launcher, because that end is right in front of the eye.
fn spread_out(u: f32, long: f32) -> f32 {
    let ratio = (1. + long / 0.55).min(16.);
    (ratio.powf(u) - 1.) / (ratio - 1.)
}

/// Sideways offsets of a line, as shares of its length. `seed` tells lines apart.
fn crooked(seed: i32, beat: Beat, long: f32, keep: usize) -> Vec<(f32, f32)> {
    let mut out = vec![(0f32, 0f32); POINTS + 1];
    let ratio = (1. + long / 0.55).min(16.);
    for octave in 1..=keep {
        let nodes = 1 << octave;
        // Every step is half as wide and a little more than half as high.
        let high = 0.027 * 0.69f32.powi(octave as i32 - 1);
        let node = |i: usize, axis: i32| {
            let id = (i as i32) * 2 + axis + octave as i32 * 1000;
            match octave {
                // The big bends wander.
                1 | 2 => beat.random(seed, id, 5., true),
                // The channel stays hot for a few strikes, so the next one takes nearly the same way.
                3 | 4 => beat.random(seed, id, 8.7, false) * 0.75 + beat.random(seed + 1, id, STRIKES, false) * 0.35,
                _ => beat.random(seed, id, 8.7, false) * 0.45 + beat.random(seed + 2, id, STRIKES, false) * 0.65,
            }
        };
        let values: Vec<(f32, f32)> = (0..=nodes).map(|i| (node(i, 0), node(i, 1))).collect();
        for (i, o) in out.iter_mut().enumerate() {
            let x = (i * nodes) as f32 / POINTS as f32;
            let k = (x as usize).min(nodes - 1);
            let f = x - k as f32;
            let (a, b) = (values[k], values[k + 1]);
            // Pieces that are shorter bend less far. That keeps the angles alike.
            let u = i as f32 / POINTS as f32;
            let local = (ratio.powf(u) * ratio.ln() / (ratio - 1.)).min(2.2);
            let scale = high * (1. + (local - 1.) * (octave as f32 / 5.).min(1.));
            o.0 += (a.0 + (b.0 - a.0) * f) * scale;
            o.1 += (a.1 + (b.1 - a.1) * f) * scale;
        }
    }
    for (i, o) in out.iter_mut().enumerate() {
        let s = spread_out(i as f32 / POINTS as f32, long);
        // Both ends are where they are. In between: calm first, wild later.
        let open = (s * long / 0.12).min(1.) * ((1. - s) * long / 0.16).min(1.).powf(0.6);
        // Seen from behind, a long arc is a short line, and its bends must not tangle.
        let wild = (0.42 + 0.78 * s) * (4. / long.max(4.)).powf(0.4);
        let (x, y) = (o.0 * open * wild, o.1 * open * wild);
        let far = (x * x + y * y).sqrt();
        // Bends that would go too far flatten out. Close to the launcher that is soon.
        let most = STRAY.min(0.003 / long + 0.14 * s);
        let less = most * (far / most).tanh() / far.max(1e-6);
        *o = (x * less, y * less);
    }
    out
}
fn sides(d: V) -> (V, V) {
    let u = armor::cross(d, if d.1.abs() > 0.9 { X } else { Y }).unit();
    (u, armor::cross(u, d))
}
/// The line along a guide, as crooked as `bends` says.
fn trace(guide: &Guide, bends: &[(f32, f32)], mild: &[(f32, f32)]) -> Line {
    let (u, v) = sides((guide.p[3] - guide.p[0]).unit());
    let way: Vec<f32> = (0..=POINTS).map(|i| spread_out(i as f32 / POINTS as f32, guide.long)).collect();
    let put = |bends: &[(f32, f32)]| -> Vec<V> {
        way.iter().zip(bends).map(|(&s, o)| guide.at(s) + (u * o.0 + v * o.1) * guide.long).collect()
    };
    Line { at: put(bends), mild: put(mild), way }
}

/// Where the arc leaves the launcher, as the camera of the world would see it, and
/// which way the barrel points there.
#[derive(Clone, Copy)]
pub(super) struct Nozzle {
    pub at: V,
    pub out: V,
    /// The tips of the prongs, and the middle of the coil behind them.
    tips: [V; PRONGS],
    coil: V,
}
/// The two prongs of the launcher (launcher.rs). The arc begins in the middle between
/// their tips.
const PRONGS: usize = 2;
fn between() -> V {
    (launcher::tip(1.) + launcher::tip(-1.)) * 0.0005
}
/// The tips of the prongs in the world the hands are drawn in.
pub(super) fn tip(m: &[f32; 16]) -> V {
    let p = between();
    let row = |r: usize| m[r] * p.0 + m[4 + r] * p.1 + m[8 + r] * p.2 + m[12 + r];
    V(row(0), row(1), row(2))
}
impl Nozzle {
    /// From the launcher's matrix. The hands have a field of view of their own: `lens` is
    /// how much wider the world's is, 1 if the arm is drawn with the world.
    pub fn new(m: &[f32; 16], camera: &Camera, lens: f32) -> Self {
        let place = |p: V| {
            let row = |r: usize| m[r] * p.0 + m[4 + r] * p.1 + m[8 + r] * p.2 + m[12 + r];
            let to = V(row(0), row(1), row(2)) - camera.eye;
            let (x, y, z) = (to.dot(camera.right), to.dot(camera.up()), to.dot(camera.forward));
            camera.eye + camera.right * (x * lens) + camera.up() * (y * lens) + camera.forward * z
        };
        let front = between();
        let at = place(front);
        let tips = [1., -1.].map(|k| place(launcher::tip(k) * 0.001));
        Self { at, out: (place(front + Z * 0.1) - at).unit(), tips, coil: place(launcher::coil()) }
    }
}

/// All strokes of one picture.
#[derive(Default)]
pub(super) struct Strokes {
    all: Vec<Stroke>,
    /// The glow in the air.
    air: Vec<Stroke>,
}
/// What is needed to put a line on the picture.
struct Pen<'a> {
    camera: &'a Camera,
    up: V,
    size: (f32, f32),
    out: &'a mut Vec<Stroke>,
    air: &'a mut Vec<Stroke>,
}
/// How a line looks: half its thickness in metres, brightness, and the glow around it in
/// metres and strength.
#[derive(Clone, Copy)]
struct Ink {
    thick: f32,
    power: f32,
    halo: f32,
    haze: f32,
    warm: f32,
}
const PLAIN: Ink = Ink { thick: 0.002, power: 1., halo: 0.02, haze: 0., warm: 0. };

impl Pen<'_> {
    /// Pixels to the right and up, and the depth in metres.
    fn place(&self, p: V) -> [f32; 3] {
        let to = p - self.camera.eye;
        let z = to.dot(self.camera.forward);
        let deep = z.max(0.01);
        let x = to.dot(self.camera.right) / (deep * self.camera.wide);
        let y = to.dot(self.up) / (deep * self.camera.tall);
        [(x * 0.5 + 0.5) * self.size.0, (y * 0.5 + 0.5) * self.size.1, z]
    }
    /// Pixels in a metre at some depth.
    fn scale(&self, z: f32) -> f32 {
        self.size.1 * 0.5 / (self.camera.tall * z.max(0.05))
    }
    /// A piece of a line. `a` and `b` are shares of the ink's thickness and brightness.
    fn stroke(&mut self, from: V, to: V, a: (f32, f32), b: (f32, f32), ink: Ink) {
        const FRONT: f32 = 0.06;
        let (mut from, mut to) = (from, to);
        let deep = |p: V| (p - self.camera.eye).dot(self.camera.forward);
        let (za, zb) = (deep(from), deep(to));
        if za < FRONT && zb < FRONT {
            return;
        }
        // Cut off what is behind the eye.
        if za < FRONT {
            from = from.mix(to, (FRONT - za) / (zb - za));
        } else if zb < FRONT {
            to = to.mix(from, (FRONT - zb) / (za - zb));
        }
        let ends = [self.place(from), self.place(to)];
        let scale = [self.scale(ends[0][2]), self.scale(ends[1][2])];
        // A camera shows something this bright wider than it is, most of all from afar. So
        // the thickness shrinks more slowly with the distance than that of solid things.
        let wide = |k: usize| ink.thick * 24. * self.size.1.sqrt() * (scale[k] / self.size.1).sqrt();
        let mut thick = [a.0 * wide(0), b.0 * wide(1)];
        let mut power = [ink.power * a.1, ink.power * b.1];
        for k in 0..2 {
            // Never thinner than 1.2 pixels, or it falls apart into dots. Rather less bright.
            let thin = (thick[k] / 0.62).min(1.);
            power[k] *= thin.powf(0.35);
            thick[k] = thick[k].clamp(0.62, 14.);
        }
        let halo = (ink.halo * (scale[0] + scale[1]) * 0.5).clamp(5., self.size.1 * 0.16);
        let reach = if ink.haze > 0. { halo + 4. } else { thick[0].max(thick[1]) * 7. + 1. };
        let gone = |k: usize, most: f32| ends[0][k].max(ends[1][k]) < -reach || ends[0][k].min(ends[1][k]) > most + reach;
        if gone(0, self.size.0) || gone(1, self.size.1) {
            return;
        }
        if ink.haze > 0. {
            self.air.push(Stroke { ends, thick, power: [ink.haze * a.1, ink.haze * b.1], halo, warm: ink.warm });
        }
        if ink.power > 0. {
            self.out.push(Stroke { ends, thick, power, halo, warm: ink.warm });
        }
    }
    /// A round spot of light.
    fn spot(&mut self, p: V, ink: Ink) {
        // Towards the eye, so that the wall it sits on does not cut it in half.
        let to = self.camera.eye - p;
        let p = p + to.unit() * (ink.halo * 0.5).min(to.len() * 0.3);
        self.stroke(p, p, (1., 1.), (1., 1.), ink);
    }
    /// A whole line. `shade` gives thickness and brightness for a place along it, 0..1.
    /// Points that fall on top of each other in the picture are left out.
    fn line(&mut self, points: &[V], way: &[f32], ink: Ink, least: f32, shade: impl Fn(f32) -> (f32, f32)) {
        let Some(first) = points.first() else { return };
        let (mut from, mut at) = (*first, 0);
        let mut last = self.place(from);
        for i in 1..points.len() {
            let next = self.place(points[i]);
            let far = (next[0] - last[0]).hypot(next[1] - last[1]);
            if far < least && i + 1 < points.len() && next[2] > 0.06 {
                continue;
            }
            self.stroke(from, points[i], shade(way[at]), shade(way[i]), ink);
            (from, at, last) = (points[i], i, next);
        }
    }
    /// A short crooked arc between two points, bulging towards `out`.
    fn jump(&mut self, a: V, b: V, out: V, seed: i32, ink: Ink, end: f32) {
        self.hop(a, b, out, None, seed, ink, end)
    }
    /// The same along a level surface: it creeps over it and does not leave it. Gives back
    /// a place halfway, where a branch can begin.
    fn creep(&mut self, a: V, b: V, seed: i32, ink: Ink, end: f32) -> V {
        self.hop(a, b, O, Some(a.1), seed, ink, end);
        a.mix(b, 0.5)
    }
    #[allow(clippy::too_many_arguments)]
    fn hop(&mut self, a: V, b: V, out: V, level: Option<f32>, seed: i32, ink: Ink, end: f32) {
        const N: usize = 16;
        if ink.haze > 0. {
            // One glow for all of it is enough.
            self.stroke(a, b, (1., 1.), (1., end), Ink { power: 0., ..ink });
        }
        let long = (b - a).len();
        let (u, v) = sides((b - a).unit());
        let mut points = [O; N + 1];
        for (i, p) in points.iter_mut().enumerate() {
            let t = i as f32 / N as f32;
            let open = (t * (1. - t) * 4.).powf(0.7);
            let mut off = (0., 0.);
            for octave in 1..=4 {
                let x = t * (1 << octave) as f32;
                let k = x.floor();
                let r = |k: f32, axis: i32| hash(seed + axis, octave * 100 + k as i32) - 0.5;
                let high = 0.26 * 0.62f32.powi(octave);
                off.0 += (r(k, 0) + (r(k + 1., 0) - r(k, 0)) * (x - k)) * high;
                off.1 += (r(k, 50) + (r(k + 1., 50) - r(k, 50)) * (x - k)) * high;
            }
            *p = a.mix(b, t) + (u * off.0 + v * off.1) * (long * open) + out * (open * long * 0.16);
            p.1 = level.unwrap_or(p.1);
        }
        let way: Vec<f32> = (0..=N).map(|i| i as f32 / N as f32).collect();
        self.line(&points, &way, Ink { haze: 0., ..ink }, 1.5, |t| (1. - 0.55 * t, 1. + (end - 1.) * t));
    }
}

impl Strokes {
    /// Work out the arc for this picture.
    #[allow(clippy::too_many_arguments)]
    pub fn plan(&mut self, g: &Game, camera: &Camera, (w, h): (i32, i32), nozzle: Nozzle, calm: bool, limbs: &[Vec<shades::Rod>; 2]) {
        self.all.clear();
        self.air.clear();
        let mut pen = Pen { camera, up: camera.up(), size: (w as f32, h as f32), out: &mut self.all, air: &mut self.air };
        for s in &g.glints {
            // Drawn as long as they move during one picture of a film camera.
            let heat = (s.left * 3.).min(1.);
            let tail = s.p - s.v * 0.011;
            pen.stroke(tail, s.p, (0.5, 0.25 * heat), (1., heat), Ink { thick: 0.0016, power: 0.55, halo: 0.012, haze: 0., warm: 1. - 0.35 * heat });
        }
        // Burnt places glow for a while, in cracks that run away from the middle.
        for burn in g.burns.iter().filter(|b| b.hot > 0.03 && (b.p - camera.eye).len() < 18.) {
            let seed = (burn.p.0 * 911. + burn.p.1 * 577. + burn.p.2 * 313.) as i32;
            let (u, v) = sides(burn.n);
            let on = |angle: f32, far: f32| burn.p + burn.n * 0.004 + (u * angle.cos() + v * angle.sin()) * far;
            let heat = burn.hot * burn.hot;
            pen.spot(on(0., 0.), Ink { thick: 0.0022, power: 0.10 * heat, halo: 0.05, haze: 0.22 * heat, warm: 1. });
            for k in 0..7 {
                let r = |n: i32| hash(seed + n * 31, k);
                let (angle, far) = (r(0) * std::f32::consts::TAU, (0.012 + 0.075 * r(1) * r(1)) * (0.4 + burn.deep));
                let ink = Ink { thick: 0.0008, power: heat * (0.03 + 0.16 * r(2)), halo: 0.012, haze: 0., warm: 1. };
                // Some of them do not begin in the middle.
                pen.jump(on(angle + r(3) - 0.5, far * 0.4 * r(4)), on(angle, far), O, seed + k * 7, ink, 0.1);
            }
        }
        let a = &g.arc;
        let beat = Beat { time: g.clock, calm };
        live_water(&mut pen, g, beat);
        if a.on <= 0. && g.round != ARC {
            return;
        }
        if a.on <= 0. {
            // Ready and idle: now and then a tiny one jumps between two prongs.
            let n = (g.clock * 9.).floor() as i32;
            if hash(n / 2, 40) > 0.93 && !calm && a.charge > 20. {
                let ink = Ink { thick: 0.0007, power: 0.5, halo: 0.012, haze: 0.25, ..PLAIN };
                pen.jump(nozzle.tips[0], nozzle.tips[1], nozzle.out, n, ink, 0.8);
            }
            return;
        }
        // It breaks off faster than the arm comes down.
        let force = a.on * a.on * flicker(g.clock, calm) * if calm { 0.62 } else { 1. };
        let grounded = a.grounded();
        // The foot point wanders over the surface, a few centimetres.
        let (u, v) = sides(a.normal);
        let reach = if a.what == Struck::Water { 0.10 } else { 0.035 };
        let wander = |axis: i32| beat.random(90, axis, 6., true) * 0.8 + beat.random(91, axis, 13., false) * 0.45;
        let base = if a.what == Struck::Body { on_body(a.at, &limbs[0], camera.eye) } else { a.at };
        let foot = base + if grounded { (u * wander(0) + v * wander(1)) * reach } else { (u * wander(0) + v * wander(1)) * 0.25 };
        let guide = Guide::new(nozzle.at, nozzle.out, a.bow, foot, beat);
        let long = guide.long;

        // --- the channel --------------------------------------------------
        let mild = crooked(11, beat, long, 4);
        let main = trace(&guide, &crooked(11, beat, long, 7), &mild);
        let fade = |s: f32| if grounded { 1. } else { (1. - s).powf(0.8) };
        let blotch = |s: f32| {
            let x = s * 23.;
            let r = |k: f32| beat.random(70, k as i32, STRIKES, false);
            0.95 + 0.30 * (r(x.floor()) + (r(x.floor() + 1.) - r(x.floor())) * soft(x.fract()))
        };
        // Two of them: a dense one close by, and the wet night air farther out.
        for (halo, haze) in [(0.05, 0.55), (0.30, 0.32)] {
            let glow = Ink { thick: 0.0001, power: 0., halo, haze: haze * force, ..PLAIN };
            pen.line(&main.mild, &main.way, glow, h as f32 * if halo > 0.1 { 0.035 } else { 0.012 }, |s| (1., fade(s)));
        }
        let core = Ink { thick: 0.0015, power: force, halo: 0.011, haze: 0., ..PLAIN };
        pen.line(&main.at, &main.way, core, 1.6, |s| ((1. - 0.25 * s) * (0.75 + 0.3 * blotch(s)), blotch(s) * fade(s)));
        if !calm {
            // What is left of the strike before: a faint, cooling channel.
            let (_, part) = beat.step(STRIKES);
            let old = Beat { time: beat.time - 1. / STRIKES, calm };
            let before = trace(&guide, &crooked(11, old, long, 6), &mild);
            let ink = Ink { thick: 0.0012, power: 0.16 * force * (1. - part), ..PLAIN };
            pen.line(&before.at, &before.way, ink, 2.5, |s| (1., fade(s)));
        }

        // --- at the launcher: the coil glows, small arcs jump between the prongs ---
        pen.stroke(nozzle.coil, nozzle.at, (0.2, 0.), (0.2, 0.), Ink { thick: 0.001, power: 0., halo: 0.07, haze: 0.8 * force, ..PLAIN });
        for (k, tip) in nozzle.tips.iter().enumerate() {
            let (gen, life) = beat.turn(17., k as i32, 2);
            let r = |n: i32| hash(gen + k as i32 * 11, 60 + n);
            let ink = Ink { thick: 0.0008, power: life * force * (0.35 + 0.6 * r(0)), halo: 0.010, haze: 0., ..PLAIN };
            pen.jump(*tip, nozzle.at + nozzle.out * (0.012 + 0.03 * r(1)), O, gen * 3 + k as i32, ink, 0.7);
            if r(2) > 0.4 {
                pen.jump(*tip, nozzle.tips[(k + 1) % PRONGS], nozzle.out, gen * 5 + k as i32, ink, 0.9);
            }
        }

        // --- companions that wind around it -------------------------------
        for k in 0..3 {
            let seed = 200 + k * 40;
            let own = crooked(seed, beat, long, 7);
            let wide = (long * 0.020).clamp(0.008, 0.12) * (1. - 0.2 * k as f32);
            let (turns, start) = (1.2 + 0.9 * k as f32, k as f32 * 2.1);
            let (u, v) = sides((guide.p[3] - guide.p[0]).unit());
            let line: Vec<V> = main
                .mild
                .iter()
                .zip(&main.way)
                .zip(&own)
                .map(|((p, &s), o)| {
                    let turn = start + s * turns * std::f32::consts::TAU + beat.time * if calm { 0.5 } else { 2.3 + k as f32 };
                    // Where this is 0 it touches the channel and the two are one.
                    let away = (s * std::f32::consts::PI * (2. + k as f32) + start).sin().abs().powf(0.8) * wide * (0.25 + 0.75 * s);
                    let away = away * ((1. - s) * long / 0.2).min(1.) * soft(s * long / 0.5);
                    *p + (u * turn.cos() + v * turn.sin()) * away + (u * o.0 + v * o.1) * (long * 0.5 * soft(s * long / 0.4))
                })
                .collect();
            let ink = Ink { thick: 0.0011, power: force * (0.42 - 0.08 * k as f32) * beat.flicker(seed, 0.3, 1.2), halo: 0.02, haze: 0., ..PLAIN };
            let gate = |s: f32| {
                let x = s * 6.;
                let r = |n: f32| beat.random(seed + 9, n as i32, 9., false) * 0.5 + 0.5;
                soft((r(x.floor()) + (r(x.floor() + 1.) - r(x.floor())) * x.fract()) * 1.9 - 0.35)
            };
            pen.line(&line, &main.way, ink, 2., |s| (1., gate(s) * fade(s)));
        }

        // --- branches that end in the air ---------------------------------
        let (gen, life) = beat.turn(8.7, 0, 1);
        for k in 0..if grounded { 6 } else { 9 } {
            let r = |n: i32| hash(gen.wrapping_mul(31) + n, 400 + k);
            if !calm && beat.random(410, k, STRIKES, false) < -0.35 {
                continue;
            }
            let i = ((0.25 + 0.72 * r(0).powf(0.7)) * POINTS as f32) as usize;
            let (from, s) = (main.at[i], main.way[i]);
            let ahead = (main.mild[(i + 6).min(POINTS)] - main.mild[i.saturating_sub(6)]).unit();
            let (u, v) = sides(ahead);
            let angle = r(1) * std::f32::consts::TAU;
            let way = (ahead * (0.6 + 0.6 * r(2)) + u * angle.cos() * 0.8 + v * angle.sin() * 0.8).unit();
            let far = (long * (0.05 + 0.10 * r(3))).clamp(0.05, 0.85) * (0.5 + 0.6 * s);
            let ink = Ink { thick: 0.0012, power: life * force * (0.30 + 0.35 * r(4)) * fade(s), halo: 0.05, haze: 0.12 * life * force * fade(s), ..PLAIN };
            let to = from + way * far;
            pen.jump(from, to, O, gen * 17 + k, ink, 0.04);
            if r(5) > 0.5 {
                let mid = from.mix(to, 0.45);
                pen.jump(mid, mid + (way + u * (r(6) - 0.5) * 1.6 + v * (r(7) - 0.5) * 1.6).unit() * (far * 0.45), O, gen * 19 + k, Ink { power: ink.power * 0.6, haze: 0., ..ink }, 0.03);
            }
        }
        // --- now and then a stray jump to metal beside the way -------------
        let (n, part) = beat.step(3.1);
        if hash(n, 800) > 0.62 && part < 0.45 && long > 1.2 {
            let i = POINTS * 5 / 8;
            // Looked for from the smooth curve, so that it stays where it landed.
            if let Some(to) = metal_near(g, guide.at(main.way[i]), 1.3) {
                let force = force * if calm { (part / 0.45 * std::f32::consts::PI).sin() } else { 1. };
                let ink = Ink { thick: 0.0013, power: force * 0.55, halo: 0.025, haze: 0.08 * force, ..PLAIN };
                pen.jump(main.at[i], to, O, gen * 23, ink, 0.8);
                pen.spot(to, Ink { thick: 0.004, power: force * 0.8, halo: 0.05, haze: 0.2 * force, ..PLAIN });
            }
        }
        if grounded {
            self.foot(g, camera, (w, h), foot, force, beat, limbs);
        }
    }

    /// Where it goes in: a blinding point, and small arcs that crawl away from it.
    #[allow(clippy::too_many_arguments)]
    fn foot(&mut self, g: &Game, camera: &Camera, (w, h): (i32, i32), foot: V, force: f32, beat: Beat, limbs: &[Vec<shades::Rod>; 2]) {
        let mut pen = Pen { camera, up: camera.up(), size: (w as f32, h as f32), out: &mut self.all, air: &mut self.air };
        let a = &g.arc;
        // The glare of the point itself, and a wide weak one around it.
        pen.spot(foot, Ink { thick: 0.0044, power: force * 4., halo: 0.16, haze: 2.6 * force, ..PLAIN });
        pen.spot(foot, Ink { thick: 0.0044, power: 0., halo: 0.60, haze: 0.5 * force, ..PLAIN });
        let (u, v) = sides(a.normal);
        let (many, far) = match a.what {
            Struck::Glass => (9, 0.55),
            Struck::Water => (9, 0.75),
            Struck::Metal | Struck::Lock | Struck::Camera => (6, 0.24),
            Struck::Body => (2, 0.10),
            _ => (4, 0.13),
        };
        // Two more right beside it, never at the same place for long. So it is no ball.
        for k in 0..2 {
            let r = |n: i32| beat.random(480 + k * 5, n, 19., false);
            let p = foot + (u * r(0) + v * r(1)) * 0.022;
            pen.stroke(foot + a.normal * 0.01, p + a.normal * 0.01, (1., 1.), (0.8, 0.8), Ink { thick: 0.0034, power: force * (2. + r(2)), ..PLAIN });
        }
        for k in 0..many {
            // Each of them lives for a few strikes, and not all begin at once.
            let (gen, life) = beat.turn(13., k, 2);
            let r = |n: i32| hash(gen.wrapping_mul(37) + n, 500 + k);
            if r(0) < 0.25 {
                continue;
            }
            let angle = (k as f32 + r(1)) / many as f32 * std::f32::consts::TAU;
            let to = foot + (u * angle.cos() + v * angle.sin()) * (far * (0.3 + 0.7 * r(2))) + a.normal * 0.006;
            let ink = Ink { thick: 0.0012, power: life * force * (0.35 + 0.4 * r(3)), halo: 0.05, haze: 0.10 * life * force, ..PLAIN };
            pen.jump(foot, to, O, gen * 41 + k, ink, 0.05);
            if r(4) > 0.45 {
                let mid = foot.mix(to, 0.5);
                let side = angle + (r(5) - 0.5) * 2.2;
                pen.jump(mid, mid + (u * side.cos() + v * side.sin()) * (far * 0.35), O, gen * 43 + k, Ink { power: ink.power * 0.6, haze: 0., ..ink }, 0.03);
            }
        }
        // Over a body: from one place on it to the next, along the limbs.
        for (n, rods) in limbs.iter().enumerate().filter(|(_, rods)| !rods.is_empty()) {
            let skin = |r: [f32; 3]| {
                let rod = rods[(r[0] * 0.999 * rods.len() as f32) as usize];
                let (p, thick) = (rod[0].0.mix(rod[1].0, r[1]), rod[0].1.abs() + (rod[1].1.abs() - rod[0].1.abs()) * r[1]);
                let (u, v) = sides((rod[1].0 - rod[0].0).unit());
                let (s, c) = (r[2] * std::f32::consts::TAU).sin_cos();
                let out = u * c + v * s;
                // The side that can be seen.
                let out = out * if out.dot(camera.eye - p) < 0. { -1. } else { 1. };
                (p + out * (thick + 0.018), out)
            };
            let seed = 600 + n as i32 * 100;
            // Three of them crawl on from where it went in, each hop a little farther.
            for k in 0..if n == 0 { 3 } else { 0 } {
                let (gen, life) = beat.turn(13., k * 2, 5);
                let (mut from, mut out) = (foot, a.normal);
                for hop in 0..4 {
                    let r = |m: i32| hash(gen.wrapping_mul(59) + m, seed + k * 10 + hop);
                    let next = (0..9)
                        .map(|t| skin([r(t * 3), r(t * 3 + 1), r(t * 3 + 2)]))
                        .filter(|(p, _)| (0.10..0.42).contains(&(*p - from).len()))
                        .max_by(|a, b| (a.0 - foot).len().total_cmp(&(b.0 - foot).len()));
                    let Some((to, side)) = next else { break };
                    let ink = Ink { thick: 0.0012, power: life * force * (0.62 - 0.12 * hop as f32), halo: 0.05, haze: 0.15 * life * force, ..PLAIN };
                    pen.jump(from, to, (out + side) * 0.9, gen * 61 + k * 7 + hop, ink, 0.8);
                    (from, out) = (to, side);
                }
            }
            // The others come out here and there and go in again close by.
            for k in 0..if n == 0 { 6 } else { 8 } {
                let (gen, life) = beat.turn(13., k, 3);
                let r = |m: i32| hash(gen.wrapping_mul(53) + m, seed + 50 + k);
                let (p, out) = skin([r(0), r(1), r(2)]);
                let (q, _) = skin([r(0), (r(1) + 0.4 + 0.3 * r(4)).fract(), (r(2) + 0.2 * r(5)).fract()]);
                let q = p + (q - p) * (0.30 / (q - p).len().max(0.30));
                let ink = Ink { thick: 0.0010, power: life * force * (0.30 + 0.45 * r(6)), halo: 0.05, haze: 0.12 * life * force, ..PLAIN };
                pen.jump(p, q, out * 0.9, gen * 59 + k, ink, 0.3);
            }
        }
        // To a second person who stands too close.
        let mid = |i: usize| {
            let (a, b, _) = g.guards[i].axis();
            a.mix(b, 0.62)
        };
        if let (Some(i), Some(j)) = (a.who, a.side) {
            let (from, to) = (mid(i), mid(j));
            let d = (to - from).unit();
            let r = |n: i32| beat.random(700, n, 4.5, false) * 0.5;
            let from = from + d * 0.17 + Y * (r(0) * 0.5);
            let to = to - d * 0.17 + Y * (r(1) * 0.7);
            let guide = Guide::new(from, d, (from + to) * 0.5 + Y * 0.06, to, beat);
            let line = trace(&guide, &crooked(900, beat, guide.long, 6), &crooked(900, beat, guide.long, 4));
            let ink = Ink { thick: 0.0016, power: force * 0.8, halo: 0.12, haze: 0., ..PLAIN };
            pen.line(&line.at, &line.way, ink, 1.6, |_| (1., 1.));
            pen.line(&line.mild, &line.way, Ink { power: 0., haze: 0.4 * force, ..ink }, h as f32 * 0.02, |_| (1., 1.));
            for p in [from, to] {
                pen.spot(p, Ink { thick: 0.005, power: force, halo: 0.10, haze: 0.5 * force, ..PLAIN });
            }
        }
    }
}

/// Smoke from what is hot: a thin wisp that rises and thins out.
pub(super) fn smoke(g: &Game, camera: &Camera, puffs: &mut Vec<plumes::Puff>) {
    let mut from: Vec<(V, f32)> = g.burns.iter().rev().filter(|b| b.hot > 0.04).take(5).map(|b| (b.p + b.n * 0.03, b.hot.sqrt())).collect();
    let a = &g.arc;
    if a.on > 0. && a.who.is_some() {
        from.push((a.at + Y * 0.05, (a.dwell - 0.25).clamp(0., 1.) * a.on));
    }
    for (n, (p, hot)) in from.into_iter().enumerate() {
        if (p - camera.eye).len() > 25. {
            continue;
        }
        let light = lamps::at(g, p);
        for i in 0..12 {
            let t = g.clock / 2.2 + i as f32 / 12. + n as f32 * 0.37;
            let r = |j: i32| hash(t.floor() as i32 * 7 + i, 900 + j + n as i32 * 10) - 0.5;
            let a = t.fract();
            let sway = V(r(0) + 0.6 * (t * 5.).sin(), 0., r(1) + 0.6 * (t * 4.).cos()) * (0.10 * a);
            let at = p + sway + Y * (0.95 * a.powf(0.8));
            let cover = 0.55 * hot * (a * 6.).min(1.) * (1. - a).powf(1.4);
            puffs.push(plumes::Puff { p: at, size: 0.03 + 0.15 * a, cover, seed: r(2) + 0.5, light: lamps::scatter(g, &light, at) * 0.7 + V(0.10, 0.12, 0.25) * g.arc.on * (1. - a) });
        }
    }
}

/// The place on a posed body that is closest to `p`, on the side of the eye. The rules know
/// only roughly how somebody falls, and the arc must not end in the air above them.
fn on_body(p: V, rods: &[shades::Rod], eye: V) -> V {
    let near = |rod: &shades::Rod| {
        let (a, along) = (rod[0].0, rod[1].0 - rod[0].0);
        let t = ((p - a).dot(along) / along.dot(along).max(1e-6)).clamp(0., 1.);
        let q = a + along * t;
        let thick = rod[0].1.abs() + (rod[1].1.abs() - rod[0].1.abs()) * t;
        (q + (eye - q).unit() * thick, (q - p).len() - thick)
    };
    rods.iter().map(near).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(p, |best| best.0)
}

/// A piece of metal close by, and where on it an arc would land.
fn metal_near(g: &Game, p: V, reach: f32) -> Option<V> {
    let touch = |b: &Block| {
        let low = |k: f32, c: f32, h: f32| k.clamp(c - h, c + h);
        V(low(p.0, b.p.0, b.h.0), low(p.1, b.p.1, b.h.1), low(p.2, b.p.2, b.h.2))
    };
    g.w.iter()
        .filter(|b| crate::arc::metal(b.kind))
        .map(touch)
        .filter(|q| (0.08..reach).contains(&(*q - p).len()))
        .min_by(|a, b| (*a - p).len().total_cmp(&(*b - p).len()))
        // Not through a wall.
        .filter(|&q| clear(&g.w, p, q.mix(p, 0.03 / (q - p).len())))
}

/// Water that is live: arcs creep over its surface like the branches of a tree, away from
/// where the current goes in, others flare up here and there, and some climb the legs of
/// whoever stands in it.
fn live_water(pen: &mut Pen, g: &Game, beat: Beat) {
    for (n, (low, high)) in level().pools.iter().enumerate() {
        let left = g.charged.get(n).copied().unwrap_or(0.);
        let mid = low.mix(*high, 0.5);
        if left <= 0. || (mid - pen.camera.eye).len() > 40. {
            continue;
        }
        let force = (left * 0.8).min(1.) * flicker(g.clock + n as f32, beat.calm) * if beat.calm { 0.55 } else { 1. };
        let top = high.1 + 0.012;
        let inside = |p: V| V(p.0.clamp(low.0 + 0.05, high.0 - 0.05), top, p.2.clamp(low.2 + 0.05, high.2 - 0.05));
        let fed = g.arc.on > 0. && g.arc.what == Struck::Water && (g.arc.at - inside(g.arc.at)).len() < 0.1;
        let area = (high.0 - low.0) * (high.2 - low.2);
        // The more water, the more of them, up to a point.
        let free = (area * 0.7).clamp(5., 22.) as i32;
        let trunks = if fed { 9 } else { 0 };
        for k in 0..trunks + free {
            let (gen, life) = beat.turn(12., k * 3 + n as i32, 3);
            let r = |m: i32| hash(gen.wrapping_mul(71) + m, 1300 + k + n as i32 * 50);
            let from_foot = k < trunks;
            if r(0) < if from_foot { 0.12 } else { 0.45 } {
                continue;
            }
            let from = if from_foot { inside(g.arc.at) } else { V(low.0 + (high.0 - low.0) * r(1), top, low.2 + (high.2 - low.2) * r(2)) };
            let mut angle = if from_foot { (k as f32 + r(3)) / trunks as f32 } else { r(3) } * std::f32::consts::TAU;
            let mut far = if from_foot { 0.35 + 0.55 * r(4) } else { 0.18 + 0.35 * r(4) };
            let mut at = from;
            let mut power = life * force * if from_foot { 0.75 } else { 0.40 + 0.3 * r(5) };
            // Every trunk goes on in shorter and weaker pieces, with a branch at each joint.
            for hop in 0..if from_foot { 4 } else { 2 } {
                let q = |m: i32| hash(gen.wrapping_mul(83) + m + hop * 10, 1400 + k + n as i32 * 50);
                let on = |angle: f32, far: f32, at: V| inside(at + V(angle.cos(), 0., angle.sin()) * far);
                let to = on(angle, far, at);
                if (to - at).len() < 0.05 {
                    break;
                }
                let ink = Ink { thick: 0.0016, power, halo: 0.14, haze: 0.22 * power, ..PLAIN };
                let half = pen.creep(at, to, gen * 91 + k * 7 + hop, ink, 0.6);
                let side = angle + (0.5 + 0.6 * q(1)) * if q(2) > 0.5 { 1. } else { -1. };
                let thin = Ink { thick: 0.0011, power: power * 0.55, haze: 0., ..ink };
                let end = on(side, far * (0.35 + 0.4 * q(3)), half);
                let half = pen.creep(half, end, gen * 97 + k * 11 + hop, thin, 0.05);
                pen.creep(half, on(side + 1.6 * (q(4) - 0.5), far * 0.25, half), gen * 101 + k * 13 + hop, Ink { power: power * 0.35, ..thin }, 0.05);
                at = to;
                angle += (q(5) - 0.5) * 1.3;
                far *= 0.82;
                power *= 0.62;
            }
        }
        // Around the legs of those who stand in it.
        for (i, v) in g.guards.iter().enumerate().filter(|(_, v)| v.up() && g.pool_at(v.b.p) == Some(n)) {
            for k in 0..5 {
                let (gen, life) = beat.turn(12., k + i as i32, 2);
                let r = |m: i32| hash(gen.wrapping_mul(61) + m, 1700 + k + i as i32 * 10);
                if r(0) < 0.3 {
                    continue;
                }
                let (s, c) = (r(1) * std::f32::consts::TAU).sin_cos();
                let foot = inside(v.b.p + V(c, 0., s) * (0.25 + 0.35 * r(2)));
                let leg = v.b.p + V(v.face.2, 0., -v.face.0) * if r(3) > 0.5 { 0.11 } else { -0.11 };
                let knee = V(leg.0 + c * 0.09, top + 0.12 + 0.45 * r(4), leg.2 + s * 0.09);
                let ink = Ink { thick: 0.0013, power: life * force * 0.6, halo: 0.08, haze: 0.15 * life * force, ..PLAIN };
                pen.jump(foot, knee, V(c, 0., s), gen * 67 + k, ink, 0.5);
            }
        }
    }
}

/// Which strokes to draw: in third person all of them with the world. In first person
/// those near the eye come later, together with the hands.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Whole,
    Far,
    Near,
}

/// The program that draws strokes.
pub(super) struct ArcLight {
    program: u32,
    full: i32,
    air: i32,
}
impl ArcLight {
    pub unsafe fn new() -> Self {
        let program = compile(include_str!("arc.vert"), include_str!("arc.frag"));
        Self { program, full: glGetUniformLocation(program, b"full\0".as_ptr()), air: glGetUniformLocation(program, b"air\0".as_ptr()) }
    }
    /// Draw the strokes. `lens` holds the tangents of half the field of view that is set
    /// up in OpenGL, which for the hands is not that of the camera. `part` says which share
    /// is wanted. What is near the eye lies over the hands, or a finger would cut the arc
    /// in two. Leaves blending switched on, as usual for things that shine.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw(&self, strokes: &Strokes, camera: &Camera, lens: (f32, f32), size: (i32, i32), part: Part, full: bool, stream: &mut geometry::Stream) {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let up = camera.up();
        glUseProgram(self.program);
        glUniform1f(self.full, full as u8 as f32);
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        if part == Part::Near {
            glDisable(2929);
        }
        for (all, air) in [(&strokes.air, true), (&strokes.all, false)] {
            let b = &mut stream.batch;
            for s in all {
                let [a, c] = s.ends;
                let near = a[2].min(c[2]) < NEAR;
                if part != Part::Whole && near != (part == Part::Near) {
                    continue;
                }
                let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
                let far = dx.hypot(dy);
                let (dx, dy) = if far > 0.01 { (dx / far, dy / far) } else { (1., 0.) };
                // The core fades out within a few times its thickness.
                let reach = if air { s.halo } else { s.thick[0].max(s.thick[1]) * 7. + 1. };
                b.tag([a[0], a[1], c[0], c[1]]);
                b.normal(s.thick[0], s.thick[1], s.warm);
                b.tint([s.power[0], s.power[1], s.halo, 0.]);
                for (end, along, side) in [(a, -1., -1.), (c, 1., -1.), (c, 1., 1.), (a, -1., 1.)] {
                    let x = end[0] + (dx * along - dy * side) * reach;
                    let y = end[1] + (dy * along + dx * side) * reach;
                    let z = end[2];
                    b.vertex(camera.eye + camera.forward * z + camera.right * ((x / w * 2. - 1.) * lens.0 * z) + up * ((y / h * 2. - 1.) * lens.1 * z));
                }
            }
            glUniform1f(self.air, air as u8 as f32);
            glBlendEquation(if air { ADD } else { MAX });
            stream.flush(false);
        }
        glBlendEquation(ADD);
        glDepthMask(1);
        if part == Part::Near {
            glEnable(2929);
        }
        glUseProgram(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Controlled": whatever happens, it stays close to its curve, and both ends hold.
    #[test]
    fn the_line_never_strays_far() {
        for k in 0..400 {
            let long = 0.4 + (k % 20) as f32 * 0.65;
            let beat = Beat { time: k as f32 * 0.173, calm: k % 5 == 0 };
            let line = crooked(11, beat, long, 7);
            let most = line.iter().map(|(x, y)| x.hypot(*y)).fold(0., f32::max);
            assert!(most <= STRAY + 1e-4 && most > 0.004, "{k}: {most}");
            assert!(line[0].0.hypot(line[0].1) < 1e-5 && line[POINTS].0.hypot(line[POINTS].1) < 1e-5);
        }
    }
    /// With flashes switched off nothing jumps from one picture to the next.
    #[test]
    fn the_calm_version_only_glides() {
        let at = |t: f32| crooked(11, Beat { time: t, calm: true }, 6., 7);
        for k in 0..200 {
            let t = k as f32 * 0.11;
            let (a, b) = (at(t), at(t + 1. / 60.));
            let jump = a.iter().zip(&b).map(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1)).fold(0., f32::max);
            assert!(jump < 0.008, "{k}: {jump}");
            assert_eq!(flicker(t, true), flicker(t + 0.3, true));
        }
    }
}

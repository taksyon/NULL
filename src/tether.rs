//! Draws the grapple in the world: the braided line from the launcher to the claw, the
//! claw on its end, and the marks that it leaves.
//!
//! The rules (grapple.rs) only know where the claw is and how hard it pulls. How the line
//! hangs between the two ends is decided here: it leaves the drum in coils while the claw
//! flies, snaps straight when it bites, hums for a moment like a string, and whips about
//! on its way back. The first metre belongs to the hands and is drawn through their lens,
//! like the beginning of the ARC (arclight.rs).
use super::*;
use crate::grapple::{Catch, Phase};
use hall::Camera;
use launcher::claw::{self, Claw, Grip};
use stray::Drape;

extern "C" {
    fn glUniform1f(at: i32, value: f32);
}

/// Half the thickness of the line, in metres. Never thinner than this many pixels.
const THICK: f32 = 0.0034;
const LEAST: f32 = 0.62;
/// Points along the line.
const POINTS: usize = 96;
/// What is closer to the eye than this is drawn with the hands.
const NEAR: f32 = 1.1;

/// One point of the line in the picture: pixels, depth, metres from the launcher, and the
/// light there.
#[derive(Clone, Copy)]
struct Knot {
    at: [f32; 3],
    way: f32,
    light: V,
}
/// The line of one picture.
#[derive(Default)]
pub(super) struct Line {
    knots: Vec<Knot>,
    /// Light in the core, 0..1, and where along the line its pulse is.
    glow: f32,
    /// Never fainter than this. A line that falls out there has to be followed with the eyes.
    least: f32,
    pulse: f32,
    /// Where the claw sits: a point and three directions.
    seat: Option<(V, [V; 3], Grip)>,
}

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn frame(ahead: V, roll: f32) -> [V; 3] {
    let u = armor::cross(if ahead.1.abs() > 0.95 { X } else { Y }, ahead).unit();
    let v = armor::cross(ahead, u);
    let (s, c) = roll.sin_cos();
    [u * c + v * s, v * c - u * s, ahead]
}

/// How the claw is held at this moment: which way it points, its roll, and its fingers.
fn pose(g: &Game, home: V) -> (V, f32, Grip) {
    let l = &g.grapple;
    let out = (l.tip - home).unit();
    match l.phase {
        Phase::Flight => {
            // The fingers swing out within a few metres.
            let open = soft(l.t / 0.10);
            (l.way, 0.5 + l.t * 9., claw::FOLDED.mix(claw::SPREAD, open + 0.10 * (open * 9.).sin() * (1. - open)))
        }
        Phase::Back => {
            // Tail first, tumbling a little, and folded before it arrives.
            let wild = (1. - l.t * 1.6).max(0.) * (l.out / 3.).min(1.);
            let sway = V((l.t * 17.).sin(), (l.t * 21.).cos(), (l.t * 13.).sin()) * (0.55 * wild);
            let shut = soft(1. - (l.out - 0.8) / 3.);
            ((out + sway).unit(), l.t * 11., claw::SPREAD.mix(claw::FOLDED, shut.max(0.35)))
        }
        Phase::Fall => {
            let s = &l.stray;
            if s.lies > 0. {
                // On its fingers, the tail towards the line, and hopping once.
                let to = (s.bends.last().map_or(home, |b| b.at) - l.tip).unit();
                let hop = (1. - s.lies / 0.16).max(0.);
                let down = (s.normal * -0.8 - to * 0.55 + V((s.step as f32).sin(), 0., (s.step as f32 * 1.7).cos()) * (0.10 * hop)).unit();
                return (down, 0.5 + hop * hop * 1.6, claw::SPREAD.mix(claw::SUNK, soft((s.lies - 0.08) / 0.12) * 0.6));
            }
            // At the end of the line it is turned over. Then it tumbles, the heavy point
            // mostly ahead, and the fingers flap in the wind.
            let t = if s.spent { l.taut } else { 0. };
            let loose = soft(t / 0.35);
            let sway = V((t * 7.3).sin(), (t * 5.1).sin() * 0.7, (t * 6.1 + 1.).cos() - 0.54) * (0.85 * loose);
            let flap = 0.16 * loose * (t * 23.).sin() + 0.3 * (1. - s.knock / 0.2).max(0.);
            let fly = l.way.mix(out, (1. - loose) * 0.5);
            ((fly + sway).unit(), 0.5 + l.t * 9. * (1. - loose) + loose * t * 4.5, Grip { open: claw::SPREAD.open + flap, ..claw::SPREAD })
        }
        _ => {
            // It goes in at an angle, but never flat along the wall.
            let into = match l.what {
                Catch::Solid => (l.normal * -1.6 + l.way).unit(),
                _ => out,
            };
            // Shut with a snap that goes a little too far.
            let t = l.taut;
            let shut = 1. - (-t * 70.).exp() * (t * 160.).cos();
            (into, 0.5 + 0.2 * (l.way.0 * 40.).sin(), claw::SPREAD.mix(claw::SUNK, shut))
        }
    }
}

impl Line {
    /// Work out where everything is. `from` is the port of the launcher as the camera of the
    /// world sees it, `out` the way it points.
    pub fn plan(&mut self, g: &Game, camera: &Camera, size: (i32, i32), from: V, out: V, calm: bool) {
        self.knots.clear();
        self.seat = None;
        let l = &g.grapple;
        if !l.out() || g.hp <= 0. {
            return;
        }
        let (ahead, roll, grip) = pose(g, from);
        // The point of the claw is where the rules say, a little inside what it holds.
        let deep = match l.phase {
            Phase::Flight | Phase::Back => 0.,
            _ => 0.020,
        };
        let mid = l.tip + ahead * (deep - claw::NOSE * claw::GROWN);
        self.seat = Some((mid, frame(ahead, roll), grip));
        let to = mid + ahead * (claw::TAIL * claw::GROWN);
        // From the hand over all corners to the claw. Without any it is one straight way.
        let path = Drape::new(g, from, to);
        let way = path.first() - from;
        let long = path.long;
        let d = way.unit();
        let [side, up, _] = frame(d, 0.);

        // How loose it is: coils on the way out, straight as soon as it is tight.
        let fresh = (1. - l.t * 1.1).clamp(0.4, 1.);
        let (coil, sag, tight) = match l.phase {
            Phase::Flight => (0.085 * fresh, 0.030, 0.),
            // Slack, and still winding out of its coils.
            Phase::Fall => (0.05 + 0.10 * (1. - l.stray.v.len() / 40.).clamp(0., 1.) * (1. - l.taut * 1.2).clamp(0.25, 1.), 0., 0.),
            Phase::Back => (0.17 * soft(l.t / 0.10) * (1. - 0.4 * soft(l.t)), 0.05, 0.),
            _ => {
                let slack = (1. - l.taut / 0.075).max(0.);
                (0.060 * slack * slack, 0.026 * slack, 1.)
            }
        };
        // The string: two tones that die away, and the tremble of the motor.
        let ring = tight * (-l.taut * 6.5).exp() * (0.020 + 0.0040 * long).min(0.10) * if calm { 0.35 } else { 1. };
        let hum = tight * l.load * 0.0012 * if calm { 0.3 } else { 1. } * (l.speed / 10.).min(1.);
        let first = (l.taut * std::f32::consts::TAU * 11.).sin() * ring;
        let second = (l.taut * std::f32::consts::TAU * 23. + 0.6).sin() * ring * 0.45;
        let motor = (g.poise.clock * 190.).sin() * hum;
        // Coils stand still in the air while the line runs through them, and the last ones
        // travel with the claw.
        let turn = |s: f32| s * long * 7.5 - l.t * 26.;

        let light = lamps::at(g, to.mix(from, 0.5));
        let eye = camera.eye;
        let rise = camera.up();
        for i in 0..=POINTS {
            // Closer together near the eye, where a bend would show corners.
            let u = i as f32 / POINTS as f32;
            let ratio = (1. + long / 0.5).min(24.);
            let s = (ratio.powf(u) - 1.) / (ratio - 1.);
            let ends = (s * long / 0.35).min(1.) * ((1. - s) * long / 0.25).min(1.);
            let (sin, cos) = turn(s).sin_cos();
            // Wider in the middle, and never the same twice.
            let wide = coil * soft(ends) * (0.55 + 0.45 * (s * long * 2.3 + l.t * 5.).sin()) * (long / 4.).min(1.);
            let belly = (s * std::f32::consts::PI).sin();
            // Slack in the air makes wide loops, but not right in front of the eyes.
            let wide = if l.phase == Phase::Fall { wide * (0.12 + s * long * 0.10).min(1.) } else { wide };
            let mut p = path.at(s) + (side * cos + up * sin) * wide;
            p = p - Y * (sag * long * belly);
            p = p + up * (first * belly + motor * belly) + side * (second * (s * std::f32::consts::TAU).sin());
            // It leaves the way the port points.
            p = p + (out - d * out.dot(d)) * (0.10 * (s * long).min(1.) * (1. - (s * long / 0.9).min(1.)));
            let p = path.settle(p, s);
            let q = p - eye;
            let z = q.dot(camera.forward);
            let deep = z.max(0.01);
            let x = q.dot(camera.right) / (deep * camera.wide);
            let y = q.dot(rise) / (deep * camera.tall);
            let (w, h) = (size.0 as f32, size.1 as f32);
            let lit = if i % 8 == 0 { lamps::scatter(g, &light, p) } else { self.knots.last().map_or(O, |k| k.light) };
            self.knots.push(Knot { at: [(x * 0.5 + 0.5) * w, (y * 0.5 + 0.5) * h, z], way: s * long, light: lit });
        }
        // Between two measured places the light glides.
        for i in 0..=POINTS {
            let (a, b) = (i / 8 * 8, (i / 8 * 8 + 8).min(POINTS));
            if b > a {
                let k = (i - a) as f32 / (b - a) as f32;
                let mixed = self.knots[a].light.mix(self.knots[b].light, k);
                if i % 8 != 0 {
                    self.knots[i].light = mixed;
                }
            }
        }
        // The light: weak while nothing pulls, bright under load, with a pulse that runs out
        // to the claw and comes back with the line.
        let work = 0.35 + 0.65 * l.load.min(1.);
        self.least = if l.phase == Phase::Fall { 0.62 } else { 0. };
        self.glow = match l.phase {
            Phase::Back => 0.35,
            Phase::Flight | Phase::Fall => 0.7,
            _ => work + 0.5 * (-l.taut * 8.).exp() * if calm { 0.3 } else { 1. },
        };
        let run = if calm { 4. } else { 13. };
        self.pulse = g.poise.clock * run * if l.phase == Phase::Back { -1. } else { 1. };
    }
}

/// The meshes and the program.
pub(super) struct Tether {
    program: u32,
    full: i32,
    claw: Claw,
}
impl Tether {
    pub unsafe fn new(legacy: bool) -> Self {
        let program = compile(include_str!("tether.vert"), include_str!("tether.frag"));
        Self { program, full: glGetUniformLocation(program, b"full\0".as_ptr()), claw: Claw::load(legacy) }
    }
    /// The line. `lens` holds the tangents of half the field of view that is set in OpenGL.
    /// Blending is on afterwards, the way shining things expect it.
    pub unsafe fn draw(&self, line: &Line, camera: &Camera, lens: (f32, f32), size: (i32, i32), part: arclight::Part, full: bool, stream: &mut geometry::Stream) {
        if line.knots.is_empty() {
            return;
        }
        let (w, h) = (size.0 as f32, size.1 as f32);
        let up = camera.up();
        let place = |x: f32, y: f32, z: f32| camera.eye + camera.forward * z + camera.right * ((x / w * 2. - 1.) * lens.0 * z) + up * ((y / h * 2. - 1.) * lens.1 * z);
        let b = &mut stream.batch;
        // Which way the line runs on the screen at every point, for joints without gaps.
        let k = &line.knots;
        let side = |i: usize| {
            let (a, c) = (&k[i.saturating_sub(1)], &k[(i + 1).min(k.len() - 1)]);
            let (dx, dy) = (c.at[0] - a.at[0], c.at[1] - a.at[1]);
            let far = dx.hypot(dy).max(1e-3);
            (-dy / far, dx / far)
        };
        let long = k.last().map_or(1., |k| k.way);
        for i in 0..k.len() - 1 {
            let (a, c) = (&k[i], &k[i + 1]);
            if a.at[2] < 0.05 || c.at[2] < 0.05 {
                continue;
            }
            let near = a.at[2].min(c.at[2]) < NEAR;
            if part != arclight::Part::Whole && near != (part == arclight::Part::Near) {
                continue;
            }
            for (knot, n, s) in [(a, side(i), -1.), (c, side(i + 1), -1.), (c, side(i + 1), 1.), (a, side(i), 1.)] {
                // Pixels in a metre, and the thickness. Far away it gets fainter instead of
                // thinner than a pixel.
                let true_ = THICK * h * 0.5 / (camera.tall * knot.at[2]);
                let half = true_.clamp(LEAST, 40.);
                let faint = (true_ / half).powf(0.55).max(line.least);
                let reach = half + 1.;
                // One pulse every four metres.
                let beat = ((knot.way - line.pulse) / 4.).rem_euclid(1.);
                let beat = (-((beat - 0.5) / 0.07).powi(2)).exp();
                b.tag([s * reach / half, knot.way, half, 0.]);
                b.normal(line.glow * faint, beat, long);
                b.tint([knot.light.0, knot.light.1, knot.light.2, faint]);
                b.vertex(place(knot.at[0] + n.0 * s * reach, knot.at[1] + n.1 * s * reach, knot.at[2]));
            }
        }
        glUseProgram(self.program);
        glUniform1f(self.full, full as u8 as f32);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        if part == arclight::Part::Near {
            glDisable(2929);
        }
        stream.flush(false);
        if part == arclight::Part::Near {
            glEnable(2929);
        }
        glDepthMask(1);
        glUseProgram(0);
    }
    /// The claw at the end of it, and the glow of its lamp.
    pub unsafe fn draw_claw(&self, scene: &Scene, g: &Game, line: &Line, camera: &Camera, full: bool, calm: bool, stream: &mut geometry::Stream) {
        let Some((at, [x, y, z], grip)) = line.seat else { return };
        glDisable(3042);
        scene.metal.set(g, &lamps::at(g, at));
        glPushMatrix();
        let k = claw::GROWN;
        let m = [x.0 * k, x.1 * k, x.2 * k, 0., y.0 * k, y.1 * k, y.2 * k, 0., z.0 * k, z.1 * k, z.2 * k, 0., at.0, at.1, at.2, 1.];
        glMultMatrixf(m.as_ptr());
        self.claw.draw(grip, stream, scene.legacy);
        glPopMatrix();
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        // A flash when it bites, and otherwise a small steady light.
        let hit = if matches!(g.grapple.phase, Phase::Flight | Phase::Back | Phase::Fall) { 0. } else { (-g.grapple.taut * 26.).exp() * if calm { 0.3 } else { 1.4 } };
        let far = camera.away(at);
        // While it falls it can be thirty metres away, against the sky. Its lamp blinks then.
        let lost = if g.grapple.phase == Phase::Fall { 1. - soft(g.grapple.stray.lies * 6.) } else { 0. };
        let blink = if calm { 0.7 } else { 0.55 + 0.45 * (g.grapple.t * 30.).sin() };
        let wide = 0.050 + 0.07 * hit + (0.0045 + 0.0130 * lost) * far;
        let (u, v) = (camera.right * wide, camera.up() * wide);
        let at = at + (camera.eye - at).unit() * 0.06;
        let b = &mut stream.batch;
        let power = (0.34 + 0.8 * hit + 1.3 * lost * blink) * if full { 1. } else { 0.5 };
        b.tint([0.16 * power, 0.62 * power, 0.95 * power, 1.]);
        for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            b.tag([s, t, 0., 2.]);
            b.vertex(at + u * s + v * t);
        }
        glUseProgram(self.program);
        glUniform1f(self.full, full as u8 as f32);
        stream.flush(false);
        glDepthMask(1);
        glBlendFunc(1, 771);
        glUseProgram(0);
    }
    /// Where it has bitten: cuts in the wall that darken what is there.
    pub unsafe fn marks(&self, g: &Game, camera: &Camera, stream: &mut geometry::Stream) {
        let b = &mut stream.batch;
        let mut any = false;
        for (i, (p, n)) in g.grapple.marks.iter().enumerate() {
            let far = (*p - camera.eye).len();
            if closer::looks(far) > 16. || !camera.sees(*p, 0.2) || (camera.eye - *p).dot(*n) < 0. {
                continue;
            }
            any = true;
            let [x, y, _] = frame(*n, 0.7 + i as f32 * 1.9);
            let mid = *p + *n * (0.004 + 0.0012 * far);
            b.tint([0., 0., 0., 1. - soft((far - 11.) / 5.)]);
            for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.tag([s, t, 0., 3.]);
                b.vertex(mid + x * (0.062 * s) + y * (0.062 * t));
            }
        }
        if !any {
            return;
        }
        glUseProgram(self.program);
        glEnable(3042);
        glBlendFunc(0, 768);
        glDepthMask(0);
        stream.flush(false);
        glDepthMask(1);
        glBlendFunc(1, 771);
        glUseProgram(0);
    }
    /// Folded in the launcher.
    pub unsafe fn seated(&self, g: &Game, stream: &mut geometry::Stream, legacy: bool) {
        self.claw.seated(g, stream, legacy);
    }
}

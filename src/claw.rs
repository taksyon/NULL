//! The claw of the grapple: a model of three folding fingers around a steel point.
//!
//! Folded it sits in front of the port of the launcher (launcher.rs), and that is why it
//! is built in the same workshop. In flight the fingers swing open, and when it bites they
//! close. Millimetres again: the origin is the hinge ring, +Z points ahead.
use super::*;

/// The hinges: how far from the middle, and along it.
const ROOT: (f32, f32) = (6.6, 3.);
/// Length of the inner and the outer part of a finger.
const INNER: f32 = 27.;
const OUTER: f32 = 25.;
/// The tail, where the line is tied on, and the steel point in the middle, in metres.
pub(in super::super) const TAIL: f32 = -0.021;
pub(in super::super) const NOSE: f32 = 0.030;
/// In the world it is a little larger than in the launcher, or nobody would see it.
pub(in super::super) const GROWN: f32 = 2.3;

/// How a claw is held: fingers open, tips bent inwards (both in radians), and how bright
/// its lamp burns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Grip {
    pub open: f32,
    pub bent: f32,
    pub lamp: f32,
}
/// Folded, as it sits in the launcher.
pub(in super::super) const FOLDED: Grip = Grip { open: 0.05, bent: 0.10, lamp: 0.35 };
/// Spread wide in flight.
pub(in super::super) const SPREAD: Grip = Grip { open: 1.12, bent: 0.62, lamp: 1. };
/// Closed on a flat wall: the tips are ahead of the point, and in it.
pub(in super::super) const SUNK: Grip = Grip { open: 0.66, bent: 1.02, lamp: 1. };
impl Grip {
    pub fn mix(self, b: Grip, t: f32) -> Grip {
        let k = |a: f32, b: f32| a + (b - a) * t;
        Grip { open: k(self.open, b.open), bent: k(self.bent, b.bent), lamp: k(self.lamp, b.lamp) }
    }
}

/// Shaft, hinge ring, and the point.
fn hub(s: &mut Shop) {
    // The eye for the line, and the shaft that slides into the port.
    s.bar(Z * -21., Z * -18., (1.5, 2.6), SHINE, STEEL_FACE, 12);
    s.bar(Z * -18., Z * -5., (2.9, 2.9), GUN, STEEL_FACE, 12);
    for i in 0..3 {
        let z = -16.6 + i as f32 * 3.4;
        s.bar(Z * z, Z * (z + 1.3), (3.35, 3.35), MILLED, STEEL_FACE, 12);
    }
    // The body between the fingers, with a dark groove where the lamp sits.
    s.solid(Pull::Ahead, &ring((0., 0.), 6.4, 12), (-5.4, -1.4), (0.9, 0.3), MILLED, STEEL_FACE);
    s.bar(Z * -1.6, Z * 0.6, (4.9, 4.9), PIT, DULL, 12);
    s.solid(Pull::Ahead, &ring((0., 0.), 5.8, 12), (0.6, 6.4), (0.3, 1.1), GUN, STEEL_FACE);
    // The point: a drill of three steps.
    s.bar(Z * 6., Z * 13., (3.4, 2.9), MILLED, STEEL_FACE, 10);
    s.bar(Z * 13., Z * 21., (2.5, 1.9), SHINE, STEEL_FACE, 8);
    s.bar(Z * 21., Z * 30., (1.7, 0.2), SHINE, RUBBED, 8);
    // Two forks for each finger.
    for k in 0..3 {
        let (sin, cos) = (k as f32 / 3. * TAU).sin_cos();
        let (out, side) = (V(sin, cos, 0.), V(cos, -sin, 0.));
        let old = s.seat;
        s.seat = (out * 4.6 + Z * ROOT.1, [side, out, Z]);
        for x in [(-3.1, -1.9), (1.9, 3.1)] {
            s.solid(Pull::Across, &[(-3.4, -0.6), (2.6, -0.6), (2.6, 2.6), (1.0, 4.2), (-1.2, 4.2), (-3.4, 1.8)], x, (0.25, 0.25), GUN, STEEL_FACE);
        }
        s.bar(V(-3.5, 2., 0.), V(3.5, 2., 0.), (0.9, 0.9), SHINE, STEEL_FACE, 8);
        s.seat = old;
    }
}
/// The inner part of a finger around its hinge. It points ahead, +Y is away from the middle.
fn inner(s: &mut Shop) {
    s.solid(Pull::Across, &ring((0., 0.), 1.9, 8), (-1.7, 1.7), (0.3, 0.3), MILLED, STEEL_FACE);
    s.solid(Pull::Across, &[(0.4, -1.3), (INNER - 1.5, -0.9), (INNER, 0.), (INNER - 1.5, 1.3), (6., 2.7), (0.4, 1.6)], (-1.5, 1.5), (0.4, 0.4), GUN, STEEL_FACE);
    // The piston that spreads it.
    s.bar(V(0., 1.9, 5.), V(0., 1.5, INNER - 6.), (0.75, 0.55), SHINE, RUBBED, 8);
    s.solid(Pull::Across, &ring((INNER, 0.), 1.7, 8), (-2.2, 2.2), (0.3, 0.3), SHINE, STEEL_FACE);
}
/// The outer part around the second hinge: a talon with an edge ground bright.
fn outer(s: &mut Shop) {
    s.solid(Pull::Across, &[(-0.6, -1.4), (9., -2.0), (17., -2.6), (OUTER, -4.4), (17., -0.5), (8., 1.4), (-0.6, 1.4)], (-1.2, 1.2), (0.45, 0.45), MILLED, STEEL_FACE);
    s.solid(Pull::Across, &[(9., -2.6), (17.5, -3.5), (OUTER, -4.5), (16., -1.9), (9., -1.6)], (-0.55, 0.55), (0.2, 0.2), SHINE, RUBBED);
    // Teeth against slipping out.
    for z in [11., 14.5, 18.] {
        s.solid(Pull::Across, &[(z, -2.2), (z + 1.6, -2.2), (z - 0.2, -4.1)], (-0.5, 0.5), (0., 0.), SHINE, RUBBED);
    }
}

pub(in super::super) struct Claw {
    hub: Mesh,
    inner: Mesh,
    outer: Mesh,
}
impl Claw {
    pub unsafe fn load(legacy: bool) -> Self {
        let mesh = |make: fn(&mut Shop)| {
            let mut s = Shop::new(true);
            make(&mut s);
            Mesh::build(legacy, |b| s.finish(&[], b))
        };
        Claw { hub: mesh(hub), inner: mesh(inner), outer: mesh(outer) }
    }
    /// Draw it at the place that is set, with the shader for metal.
    pub unsafe fn draw(&self, grip: Grip, lights: &mut geometry::Stream, legacy: bool) {
        self.hub.draw();
        for k in 0..3 {
            glPushMatrix();
            glRotatef(k as f32 * -120., 0., 0., 1.);
            glTranslatef(0., ROOT.0 * 0.001, ROOT.1 * 0.001);
            glRotatef(-grip.open.to_degrees(), 1., 0., 0.);
            self.inner.draw();
            glTranslatef(0., 0., INNER * 0.001);
            glRotatef(grip.bent.to_degrees(), 1., 0., 0.);
            self.outer.draw();
            glPopMatrix();
        }
        // The lamp: a ring in the groove.
        let b = &mut lights.batch;
        b.color(0x7fe9ff, 1.);
        b.tag([grip.lamp, LAMP, 0., 1.]);
        for i in 0..12 {
            let edge = |i: i32| (i as f32 / 12. * TAU).sin_cos();
            for ((s, c), z) in [(edge(i), -1.2), (edge(i + 1), -1.2), (edge(i + 1), 0.3), (edge(i), 0.3)] {
                b.normal(s, c, 0.);
                b.vertex(V(s * 5.05, c * 5.05, z) * 0.001);
            }
        }
        b.tag([0., 0., 0., 1.]);
        lights.flush(legacy);
    }
    /// In the launcher, while the grapple is chosen and the line is in. It is pushed out of
    /// the port as the round is loaded, and snaps back in when it comes home.
    pub unsafe fn seated(&self, g: &Game, lights: &mut geometry::Stream, legacy: bool) {
        if g.round != HOOK || g.grapple.out() || g.ammo[HOOK] <= 0 {
            return;
        }
        let since = chosen(g).min(g.grapple.t);
        let out = smoothly((since / 0.24).clamp(0., 1.));
        // Fingers open and close once, to show that they can.
        let play = (1. - ((since - 0.30) / 0.16).abs()).max(0.) * if g.picked > 0. { 0.4 } else { 0.14 };
        glPushMatrix();
        glTranslatef(PORT.0 * 0.001, PORT.1 * 0.001, (PORT.2 - 26. + 28. * out) * 0.001);
        glRotatef(60., 0., 0., 1.);
        self.draw(Grip { open: FOLDED.open + play, ..FOLDED }, lights, legacy);
        glPopMatrix();
    }
}

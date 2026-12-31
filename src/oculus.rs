//! The picture of the lens in the mask: glass that swings in front of the eye, a ring of
//! metal around it, and an iris that breathes when the wheel turns. What the rules know
//! about it is in optic.rs, and the numbers beside it are drawn by magnified.rs.
//!
//! It works on the finished picture, just before the display is laid over it: a copy of the
//! window goes into a texture, and one shader bends the edge, splits its colours and
//! blurs whatever is not behind the glass. That costs one full screen of simple work, and
//! only while the lens is out. LOW saves the copy and gets the dark surroundings, the ring
//! and the iris alone.
use super::*;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glGenTextures(n: i32, ids: *mut u32);
    fn glUniform1i(at: i32, value: i32);
    fn glUniform1f(at: i32, value: f32);
    fn glUniform4f(at: i32, x: f32, y: f32, z: f32, w: f32);
}

/// Radius of the glass, where 1 is half the height of the window. It is cut off a little at
/// the top and at the bottom, like something right in front of the eye.
pub(super) const RADIUS: f32 = 1.10;

pub(super) struct Glass {
    program: u32,
    /// The copy of the window, and its size.
    copy: std::cell::Cell<(u32, i32, i32)>,
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
/// Where the middle of the glass is while it swings in: around a hinge beside the right eye.
fn middle(on: f32, aspect: f32) -> (f32, f32) {
    let hinge = (aspect + 0.7, -1.1);
    let (s, c) = ((1. - soft(on)) * -1.15).sin_cos();
    let (x, y) = (-hinge.0, -hinge.1);
    (hinge.0 + x * c - y * s, hinge.1 + x * s + y * c)
}
/// How far the iris is open, where 1 is the edge of the glass: narrow while the module
/// comes in, wide once it is there, and a short wink with every step of the wheel. On the
/// way out it stays open: whoever lets go wants to see again, and not a movement.
fn iris(on: f32, still: f32, out: bool) -> f32 {
    let x = still / 0.055;
    1.12 - if out { 0.16 } else { 0.72 } * (1. - soft((on - 0.45) / 0.55)) - 0.17 * x * (1. - x).exp()
}

/// How far the glass has darkened, 0..1. An explosion that is magnified five times fills all of
/// it with white, so the glass does what a welder's does: it is dark in the same instant, and
/// clears up while the fire burns down. What is small or beside the view leaves it alone.
fn tint(g: &Game) -> f32 {
    let (e, d) = (g.eye(), g.dir());
    let one = |w: &shock::Wave| {
        let (wide, lasts) = match w.kind {
            shock::Blow::Fire => (2.6, 0.9),
            shock::Blow::Pulse => (2.0, 0.35),
            _ => return 0.,
        };
        let to = w.p - e;
        let ahead = to.dot(d);
        if ahead <= 0. || w.age > lasts || (to - d * ahead).len() > wide + ahead * 0.8 / g.oculus.power() || !visible(&g.w, e, w.p + Y * 0.3) {
            return 0.;
        }
        // The part of the glass that the light takes up.
        let part = wide * g.oculus.power() / ahead.max(1.);
        soft((part - 0.35) / 0.9) * (1. - soft(w.age / lasts))
    };
    g.waves.iter().map(one).fold(0., f32::max) * soft(g.optic * 1.5)
}
impl Glass {
    pub unsafe fn load() -> Self {
        let program = compile(include_str!("oculus.vert"), include_str!("oculus.frag"));
        Self { program, copy: Default::default() }
    }
    /// Over whatever is in the window now. Leaves blending the way the display wants it.
    pub unsafe fn draw(&self, g: &Game, (w, h): (i32, i32), plain: bool, calm: bool) {
        if g.optic <= 0. {
            return;
        }
        let place = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        glDisable(2929);
        glActiveTexture(33984);
        if !plain {
            let (mut id, wide, tall) = self.copy.get();
            if id == 0 {
                glGenTextures(1, &mut id);
            }
            glBindTexture(3553, id);
            if (wide, tall) == (w, h) {
                glCopyTexSubImage2D(3553, 0, 0, 0, 0, 0, w, h);
            } else {
                glCopyTexImage2D(3553, 0, 0x8051, 0, 0, w, h, 0);
                for (k, v) in [(10240, 9729), (10241, 9729), (10242, 0x812F), (10243, 0x812F)] {
                    glTexParameteri(3553, k, v);
                }
            }
            self.copy.set((id, w, h));
        }
        let (x, y) = middle(g.optic, w as f32 / h as f32);
        // Eyes that cannot take anything quick get no wink.
        let still = if calm { 9. } else { g.oculus.still() };
        // How dark and soft it is beside the glass. On the way out the eye gets its view back
        // first, and then the glass is gone.
        let dark = soft((g.optic - if g.oculus.folds() { 0.4 } else { 0.15 }) / 0.6);
        glUseProgram(self.program);
        glUniform1i(place(b"picture\0"), 0);
        glUniform2f(place(b"size\0"), w as f32, h as f32);
        glUniform4f(place(b"lens\0"), x, y, RADIUS, iris(g.optic, still, g.oculus.folds()));
        glUniform4f(place(b"state\0"), g.oculus.power(), dark, g.clock, calm as u8 as f32);
        glUniform1f(place(b"tint\0"), tint(g) * if calm { 0.66 } else { 0.40 });
        glUniform1f(place(b"full\0"), !plain as u8 as f32);
        // The launcher is out of the picture, but its fire is seen on the rim and in the glass.
        let fire = (1. - g.poise.fired / 0.055).clamp(0., 1.);
        glUniform1f(place(b"fire\0"), fire * if calm { 0.35 } else { 1. });
        glEnable(3042);
        glBlendFunc(1, 771);
        glBegin(7);
        quad(V(-1., -1., 0.), X * 2., Y * 2.);
        glEnd();
        glUseProgram(0);
        glBindTexture(3553, 1);
        glBlendFunc(770, 771);
    }
}

#[test]
fn the_glass_comes_from_the_side_and_ends_in_the_middle() {
    let (x, y) = middle(1., 1.78);
    assert!(x.abs() < 1e-4 && y.abs() < 1e-4);
    let (x, y) = middle(0., 1.78);
    assert!((x - 1.78).max(y.abs() - 1.).max(0.) > RADIUS * 0.6 || (x - 1.78).max(0.).hypot((y.abs() - 1.).max(0.)) > RADIUS, "{x} {y}");
    assert!(iris(1., 9., false) > 1.1 && iris(1., 0.055, false) < 1. && iris(0.4, 9., false) < 0.5 && iris(0.4, 9., true) > 0.9);
}

/// The glass darkens for a fire that would fill it, and for nothing else.
#[test]
fn an_explosion_darkens_the_glass_only_where_it_would_fill_it() {
    let mut g = crate::tests::arena();
    (g.optic, g.yaw, g.pitch) = (1., 0., 0.);
    let e = g.eye();
    let mut at = |zoom: f32, p: V, age: f32| {
        g.oculus = optic::Oculus::set_to(zoom);
        g.waves = vec![shock::Wave { p, d: Y, kind: shock::Blow::Fire, age }];
        tint(&g)
    };
    let near = e - Z * 8.;
    assert!(at(5., near, 0.) > 0.95 && at(5., near, 0.4) > 0.2 && at(5., near, 0.95) == 0.);
    assert!(at(2., e - Z * 60., 0.) == 0., "far away it is a small light");
    assert!(at(5., e + Z * 8., 0.) == 0. && at(5., e + X * 8., 0.) == 0., "behind and beside the player");
}

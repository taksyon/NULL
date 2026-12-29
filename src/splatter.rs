//! Draws the blood of stains.rs: patches on floors and walls, and the drops on their way
//! there. The option BLOOD switches both off.
use super::*;
use plumes::Puff;

extern "C" {
    fn glPolygonOffset(factor: f32, units: f32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}

thread_local!(static SHOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(true) });
/// Follows the option BLOOD. Called once per picture.
pub(super) fn show(yes: bool) {
    SHOWN.set(yes);
}
pub(super) fn shown() -> bool {
    SHOWN.get()
}

/// Nothing of this is drawn further away.
const FAR: f32 = 45.;

pub(super) struct Splatter {
    pub program: u32,
    slots: lamps::Slots,
    eye: i32,
    face: i32,
    mid: i32,
    right: i32,
    up: i32,
    span: i32,
    look: i32,
    flow: i32,
    sheet: Mesh,
}
impl Splatter {
    pub unsafe fn load(legacy: bool) -> Self {
        let program = compile(include_str!("stains.vert"), &lit(include_str!("stains.frag")));
        let slots = lamps::Slots::find(program);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let out = Self {
            program,
            slots,
            eye: find(b"eye\0"),
            face: find(b"face\0"),
            mid: find(b"mid\0"),
            right: find(b"right\0"),
            up: find(b"up\0"),
            span: find(b"span\0"),
            look: find(b"look\0"),
            flow: find(b"flow\0"),
            sheet: Mesh::build(legacy, |b| b.quad(O, X, Y)),
        };
        glUseProgram(0);
        out
    }
    /// After everything solid that does not move, so that it lies on top of it.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera) {
        if !shown() || g.stains.is_empty() {
            return;
        }
        glEnable(3042);
        glBlendFunc(770, 771);
        glDepthMask(0);
        // Pulled a hair towards the eye, or it would flicker with the floor.
        glEnable(0x8037);
        glPolygonOffset(-1., -4.);
        for s in &g.stains {
            if s.age <= 0. || (s.p - camera.eye).len() > FAR || !camera.sees(s.p, s.size * 1.5) {
                continue;
            }
            self.slots.set(g, &lamps::at(g, s.p + s.n * 0.1));
            let (right, up) = stains::axes(s.n);
            let p = s.p + s.n * 0.004;
            glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
            glUniform3f(self.face, s.n.0, s.n.1, s.n.2);
            glUniform3f(self.mid, p.0, p.1, p.2);
            glUniform3f(self.right, right.0, right.1, right.2);
            glUniform3f(self.up, up.0, up.1, up.2);
            // Runs reach further down than the drops they come from.
            let e = s.edge;
            glUniform4f(self.span, -e[0], -e[1], e[2], e[3]);
            glUniform4f(self.look, s.size, s.grown(), s.dry(), s.left);
            glUniform4f(self.flow, s.way.dot(right), s.way.dot(up), s.luck, s.kind as u8 as f32);
            self.sheet.draw();
        }
        glDisable(0x8037);
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }
}

/// The hit `s` from the camera: every drop and every breath of mist that is in the air
/// now, with its place, its speed and how much of its short life is over. `i` tells them
/// apart, and every fifth is mist.
fn drops(s: &stains::Spurt) -> impl Iterator<Item = (i32, V, V, f32)> + '_ {
    let side = V(-s.way.2, 0., s.way.0);
    (0..(20. + 90. * s.much) as i32).filter_map(move |i| {
        let r = |j: i32| rand(i * 37 + j * 1009 + (s.luck * 9999.) as i32);
        // They leave one after the other, not as one ball.
        let (mist, long) = (i % 5 == 0, 0.24 + 0.34 * r(0));
        let t = s.age - 0.07 * r(1);
        let a = t / long;
        if !(0. ..1.).contains(&a) {
            return None;
        }
        // Most of it flies on behind them. A blade also draws an arc to the side, and that
        // is what is seen from in front.
        let v = if s.arc != O && i % 2 == 1 {
            s.arc * (0.5 + 3.6 * r(2)) + s.way * (1.3 * r(3) - 0.5) + Y * (0.3 + 0.75 * r(2) + 1.3 * r(4))
        } else {
            s.way * (1.6 + 4.6 * r(2)) + side * (2.6 * r(3) - 1.3) + Y * (2.3 * r(4) - 0.5)
        };
        let (v, fall) = if mist { (v * 0.35, 0.) } else { (v, 9.8) };
        let p = s.p + side * (0.10 * r(5) - 0.05) + v * t - Y * (fall * 0.5 * t * t);
        // The wall stops them, and there they become a stain.
        ((p - s.p).dot(s.way) < s.far - 0.04).then_some((i, p, v - Y * (fall * t), a))
    })
}
fn near_enough(s: &stains::Spurt, camera: &hall::Camera) -> bool {
    (s.p - camera.eye).len() < FAR && camera.sees(s.p + s.way, 2.5)
}
/// How brightly the lamps shine on a drop at `p`.
fn lit_at(g: &Game, light: &lamps::Light, p: V) -> f32 {
    let l = lamps::scatter(g, light, p);
    (l.0 + l.1 + l.2) / 3. + 0.02
}

/// The mist where the blade went through. Sorted and drawn with the steam.
pub(super) fn mist(g: &Game, camera: &hall::Camera, puffs: &mut Vec<Puff>) {
    for s in g.spurts.iter().filter(|s| shown() && near_enough(s, camera)) {
        let light = lamps::at(g, s.p);
        for (i, p, _, a) in drops(s).filter(|d| d.0 % 5 == 0) {
            let bright = lit_at(g, &light, p);
            puffs.push(Puff { p: p + s.arc * 0.16, size: 0.04 + 0.16 * a, cover: 0.20 * (1. - a) * s.much, seed: rand(i), light: V(0.30, 0.016, 0.014) * bright });
        }
    }
}
/// The drops themselves: short streaks along the way they fly, as an eye sees them.
pub(super) fn streaks(g: &Game, camera: &hall::Camera, b: &mut Batch) {
    for s in g.spurts.iter().filter(|s| shown() && near_enough(s, camera)) {
        let light = lamps::at(g, s.p);
        for (i, p, v, a) in drops(s).filter(|d| d.0 % 5 != 0) {
            let bright = lit_at(g, &light, p);
            let byte = |x: f32| ((x * bright).clamp(0., 1.).powf(1. / 2.2) * 255.) as u32;
            b.tex(fittings::skin::FLARE, 4., 0.);
            b.color(byte(0.30) << 16 | byte(0.013) << 8 | byte(0.011), 1. - a * a * a * a);
            let along = v * 0.011 + v.unit() * 0.006;
            let wide = armor::cross(along, p - camera.eye).unit() * (0.0035 + 0.0065 * rand(i * 13).powi(2));
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.normal(x, y, rand(i));
                b.vertex(p + along * x + wide * y);
            }
        }
    }
}

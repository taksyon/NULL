//! Draws the blood of stains.rs: the marks on floors and walls, and the drops on their way
//! there. The option BLOOD switches both off.
//!
//! All marks of one wound are one mesh. It is made anew while drops are still landing, and
//! then stays as it is: growing, running down and drying happen in stains.vert and
//! stains.frag, which only need to know how old everything is.
use super::*;
use plumes::Puff;
use stains::{Form, Spill, Stain};
use std::cell::RefCell;
use std::collections::HashMap;

extern "C" {
    fn glPolygonOffset(factor: f32, units: f32);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform1fv(loc: i32, count: i32, data: *const f32);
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
/// How far the drops of one wound get.
const WIDE: f32 = 4.;
/// Seconds a picture takes to be seen: a drop is as long as the way it goes meanwhile.
const SHUTTER: f32 = 0.009;

pub(super) struct Splatter {
    pub program: u32,
    slots: lamps::Slots,
    eye: i32,
    life: i32,
    busy: i32,
    pond: i32,
    spray: u32,
    plain: i32,
    /// The marks of every stain, and what they were made of.
    sheets: RefCell<HashMap<u32, (Shape, Mesh)>>,
    legacy: bool,
}
/// How many marks there are, where the wound was, how wide the last mark is, and whether
/// only half of them are shown.
type Shape = (usize, [u32; 4], bool);

/// The shaders of the marks.
pub(super) fn text() -> (String, String) {
    (lit(include_str!("stains.vert")), lit(include_str!("stains.frag")).replace("// SHARED_ECHO", include_str!("echo.glsl")))
}

impl Splatter {
    pub unsafe fn load(legacy: bool) -> Self {
        let (vertex, fragment) = text();
        let program = compile(&vertex, &fragment);
        let slots = lamps::Slots::find(program);
        echo::Echo::sampler(program);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let (eye, life, busy, pond) = (find(b"eye\0"), find(b"life\0"), find(b"lampBusy\0"), find(b"pond\0"));
        puddle::Puddle::samplers(program);
        let spray = compile(include_str!("spray.vert"), include_str!("spray.frag"));
        let plain = glGetUniformLocation(spray, b"plain\0".as_ptr());
        glUseProgram(0);
        Self { program, slots, eye, life, busy, pond, spray, plain, sheets: RefCell::default(), legacy }
    }
    /// The wet street has a picture of itself seen from below (puddle.rs), and so has the
    /// blood on it. `w` and `h` are the size of the whole picture.
    pub unsafe fn pond(&self, w: i32, h: i32, on: bool) {
        glUseProgram(self.program);
        glUniform3f(self.pond, w as f32, h as f32, on as u8 as f32);
    }
    /// After everything solid that does not move, so that it lies on top of it. `half` is
    /// for LOW quality: fewer of the small drops.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, half: bool) {
        if !shown() || g.stains.is_empty() {
            return;
        }
        let mut sheets = self.sheets.borrow_mut();
        if sheets.len() > 2 * g.stains.len() + 8 {
            sheets.retain(|nr, _| g.stains.iter().any(|s| s.nr == *nr));
        }
        glEnable(3042);
        glBlendFunc(770, 771);
        glDepthMask(0);
        // Pulled a hair towards the eye, or it would flicker with the floor.
        glEnable(0x8037);
        glPolygonOffset(-1., -4.);
        // Pools last. They cover what was thrown there before them.
        let (pools, others): (Vec<_>, Vec<_>) = g.stains.iter().partition(|s| s.kind == Spill::Pool);
        for s in others.into_iter().chain(pools) {
            let Some(last) = s.marks.last() else { continue };
            let wide = if s.kind == Spill::Pool { last.wide * 1.5 } else { WIDE };
            if s.age <= 0. || camera.away(s.p) > FAR || !camera.sees(s.p, wide) {
                continue;
            }
            let shape = (s.marks.len(), [s.p.0, s.p.1, s.p.2, last.wide].map(f32::to_bits), half);
            let sheet = sheets.entry(s.nr).or_insert_with(|| ((0, [0; 4], half), Mesh::build(self.legacy, |_| ())));
            if sheet.0 != shape {
                *sheet = (shape, Mesh::build(self.legacy, |b| lay(s, half, b)));
            }
            self.slots.set(g, &lamps::at(g, s.p + Y * 0.15));
            // Who stands or lies in the light is asked at the corners (stains.vert). To ask
            // again for every pixel would cost as much as all the rest.
            glUniform1fv(self.busy, lamps::LAMPS as i32, [0f32; lamps::LAMPS].as_ptr());
            glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
            glUniform4f(self.life, s.age, s.dry(), s.left, s.grown());
            sheet.1.draw();
        }
        glDisable(0x8037);
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }
    /// The drops in the air. After the averaging of steady.rs, which would only make them
    /// paler.
    pub unsafe fn spray(&self, g: &Game, camera: &hall::Camera, stream: &mut geometry::Stream, plain: bool) {
        let Some(first) = g.spurts.first() else { return };
        // While the world stands still they are a little slower, too.
        let shutter = SHUTTER * if g.held_breath().is_some() { 0.6 } else { 1. };
        let light = lamps::at(g, first.p);
        let b = &mut stream.batch;
        let mut drop = |p: V, v: V, size: f32, age: f32, luck: f32, water: bool| {
            let far = (p - camera.eye).len();
            // Never thinner than a pixel, but then it covers only a part of it. Right in front
            // of the eye it is out of focus.
            let blur = 0.0022 * (0.42 / far.max(0.05) - 1.).max(0.);
            // Water that a slide or a boot throws up passes the eyes, and a soft grey disc
            // on the lens is not what rain on a visor looks like: within arm's length it
            // thins out to nothing, and it is sharp all the way. Blood keeps its blur.
            let (blur, close) = if water { (0., ((far - 0.55) / 0.45).clamp(0., 1.)) } else { (blur, 1.) };
            if close <= 0. {
                return;
            }
            let wide = (size + blur).max(far * 0.0006);
            let (pace, way) = (v.len(), v.unit());
            // The thread is as long as the way it has fallen behind, until it breaks.
            let went = pace * shutter / wide;
            let thread = (0.085 * pace * age).min(size * (5. + 9. * luck)) / wide;
            let side = armor::cross(way, p - camera.eye).unit();
            let thin = (size / wide.min(size + blur * 0.4)).powi(2).max(0.25) * close;
            let l = lamps::scatter(g, &light, p);
            b.tint([l.0 * 1.6 + 0.02, l.1 * 1.6 + 0.02, l.2 * 1.6 + 0.02, thin]);
            b.normal(went, thread, side.1.atan2(way.1));
            let soft = (0.30 + blur / wide).min(1.);
            let back = went + thread + 1.3;
            for (x, y) in [(-1.3, -1.3), (back, -1.3), (back, 1.3), (-1.3, 1.3)] {
                b.tag([x, y, soft, water as u8 as f32 + 0.05 + 0.9 * luck]);
                b.vertex(p - way * (x * wide) + side * (y * wide));
            }
        };
        for s in g.spurts.iter().filter(|s| s.to.is_none() || shown()) {
            if plain && s.luck > 0.5 || (s.p - camera.eye).len() > 25. || !camera.sees(s.p, 0.4) {
                continue;
            }
            if s.size < 0.0055 {
                drop(s.p, s.v, s.size, s.age, s.luck, s.to.is_none());
                continue;
            }
            // So much at once is no ball. The air tears it into pieces, which stay close.
            for k in 0..if s.size < 0.009 { 3 } else { 7 } {
                let r = |j: i32| rand(k * 53 + j * 11 + (s.luck * 9999.) as i32) * 2. - 1.;
                let off = V(r(1), r(2), r(3)) * (s.size * (0.5 + 2.4 * (s.age * 5.).min(1.)));
                drop(s.p + off, s.v + off * 9., (s.size * (0.12 + 0.26 * r(4).abs().powi(2))).max(0.0014), s.age, r(5).abs(), s.to.is_none());
            }
        }
        glUseProgram(self.spray);
        glUniform1f(self.plain, plain as u8 as f32);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        stream.flush(self.legacy);
        glDepthMask(1);
        glUseProgram(0);
    }
}

/// One rectangle for each mark, along the way its drop was flying.
fn lay(s: &Stain, half: bool, b: &mut Batch) {
    for m in &s.marks {
        if half && m.form == Form::Drop && m.luck > 0.5 {
            continue;
        }
        let (ahead, back, across) = m.reach();
        let (right, up) = stains::axes(m.n);
        let e = s.edge.map(|e| e / m.wide);
        let (low, high) = match m.form {
            Form::Pool => ((-e[0], -e[1]), (e[2], e[3])),
            _ => ((-back, -across), (ahead, across)),
        };
        let (at, side) = (m.p + m.n * 0.003, m.side());
        let turn = m.way.dot(up).atan2(m.way.dot(right));
        b.tint([m.form as u8 as f32, m.shape().0, m.born, m.luck]);
        b.normal(m.n.0, m.n.1, m.n.2);
        // Shadows are worked out at the corners, so a large mark needs some in its middle.
        // What is round gets the corners of its rectangle cut off, where nothing is anyway.
        let round = matches!(m.form, Form::Burst | Form::Fine);
        let part = |from: f32, to: f32| ((to - from) * m.wide / 0.16).ceil().clamp(if round { 3. } else { 1. }, 14.);
        let (nx, ny) = (part(low.0, high.0), part(low.1, high.1));
        for k in 0..(nx * ny) as i32 {
            let (i, j) = ((k % nx as i32) as f32, (k / nx as i32) as f32);
            for (i, j) in [(i, j), (i + 1., j), (i + 1., j + 1.), (i, j + 1.)] {
                let outer = round && (i == 0. || i == nx) && (j == 0. || j == ny);
                let (i, j) = if outer { (i.clamp(0.5, nx - 0.5), j.clamp(0.5, ny - 0.5)) } else { (i, j) };
                let (x, y) = (low.0 + (high.0 - low.0) * i / nx, low.1 + (high.1 - low.1) * j / ny);
                b.tag([x, y, m.wide, turn]);
                b.vertex(at + m.way * (x * m.wide) + side * (y * m.wide));
            }
        }
    }
}

/// A breath of mist where a wound has just been opened. Sorted and drawn with the steam.
pub(super) fn mist(g: &Game, camera: &hall::Camera, puffs: &mut Vec<Puff>) {
    const LONG: f32 = 0.30;
    for s in g.stains.iter().filter(|s| shown() && s.kind != Spill::Pool && s.age < LONG) {
        if camera.away(s.p) > FAR || !camera.sees(s.p, 1.) {
            continue;
        }
        let light = lamps::at(g, s.p);
        for i in 0..9 {
            let r = |j: i32| rand(i * 37 + j * 1009 + s.nr as i32 * 7) * 2. - 1.;
            let a = (s.age / (LONG * (0.7 + 0.3 * r(0).abs()))).min(1.);
            let p = s.p + V(r(1), 0.3 + r(2).abs(), r(3)) * (0.04 + 0.26 * a.sqrt());
            let l = lamps::scatter(g, &light, p);
            let bright = (l.0 + l.1 + l.2) / 3. + 0.02;
            puffs.push(Puff { p, size: 0.03 + 0.12 * a, cover: 0.20 * (1. - a) * (1. - a), seed: rand(i), light: V(0.46, 0.010, 0.030) * bright });
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn marks_see_the_same_lamps_as_the_floor_below_them() {
        let (light, marks) = (include_str!("lighting.glsl"), include_str!("stains.vert"));
        for name in ["#define LAMPS ", "#define TUBE "] {
            let value = |code: &'static str| code.split(name).nth(1).unwrap().split_whitespace().next().unwrap();
            assert_eq!(value(light), value(marks), "{name}");
        }
    }
}

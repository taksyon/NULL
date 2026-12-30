//! What the wet streets mirror.
//!
//! A wet road at night is mostly a picture of what stands above it: lamps, windows and
//! neon, pulled into long streaks. Three steps make that picture, half as large as the
//! real one, before the road itself is drawn:
//!
//! 1. The street upside down, as the eye would see it through a hole in the road, in
//!    rough colours and without lamplight (reflection.frag).
//! 2. mirror.frag: most of what the road mirrors is also in the picture of the last
//!    frame (echo.rs), with all its light, people included. Whatever is found there
//!    replaces the rough colour. The fourth channel keeps how far above the road it is.
//! 3. smear.frag, three times: asphalt is rough, so each of its stones tilts the mirrored
//!    light up or down. Seen at a low angle that pulls a lamp into an upright streak and
//!    hardly makes it any wider. Each step is stronger, and half as large again.
//!
//! road.frag then mixes them: a puddle takes the sharp picture, bare asphalt the streaks,
//! and things that touch the road are sharp in both, right where they touch it.
//!
//! Low quality does without. There the road only answers to the lamps themselves.
use super::*;

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glActiveTexture(unit: u32);
    fn glScissor(x: i32, y: i32, w: i32, h: i32);
    fn glScalef(x: f32, y: f32, z: f32);
    fn glDepthRange(min: f64, max: f64);
    fn glUniform2f(loc: i32, x: f32, y: f32);
}
const FBO: u32 = 0x8d40;
/// Names of the pictures: the street upside down, its distances, then the finished mirror
/// picture and its three streaks.
const RAW: u32 = slots::PUDDLE.name;
const DEEP: u32 = RAW + 1;
const DONE: u32 = RAW + 2;
/// Where road.frag finds the last four, and mirror.frag the first two.
const UNIT: u32 = slots::PUDDLE.unit;
const RAW_UNIT: u32 = UNIT + 4;
/// How many streaks there are. The first is half as large as the mirror picture.
const STREAKS: usize = 3;
/// How far apart the thirteen places are that one streak looks at, in rows of the picture
/// it is made from.
const REACH: [f32; STREAKS] = [1.4, 2.6, 3.4];

/// The shaders of the second step.
pub(super) fn text() -> (String, String) {
    (loading::COVER.into(), lit(include_str!("mirror.frag")).replace("// SHARED_ECHO", include_str!("echo.glsl")))
}

#[derive(Default)]
pub(super) struct Puddle {
    fb: u32,
    relight: u32,
    smear: u32,
    size: (i32, i32),
}

impl Puddle {
    /// Tell road.frag where the pictures are. Once is enough.
    pub unsafe fn samplers(program: u32) {
        for (i, name) in ["mirror", "streakA", "streakB", "streakC"].into_iter().enumerate() {
            surface::sampler(program, name, UNIT as i32 + i as i32);
        }
    }
    /// Size of the mirror picture (0) or of a streak.
    fn step(&self, i: usize) -> (i32, i32) {
        ((self.size.0 >> i).max(1), (self.size.1 >> i).max(1))
    }
    unsafe fn resize(&mut self, size: (i32, i32)) {
        if self.fb == 0 {
            glGenFramebuffers(1, &mut self.fb);
            let (vertex, fragment) = text();
            self.relight = compile(&vertex, &fragment);
            glUseProgram(self.relight);
            surface::sampler(self.relight, "raw", RAW_UNIT as i32);
            surface::sampler(self.relight, "depthMap", RAW_UNIT as i32 + 1);
            echo::Echo::sampler(self.relight);
            self.smear = compile(loading::COVER, include_str!("smear.frag"));
            glUseProgram(self.smear);
            surface::sampler(self.smear, "from", RAW_UNIT as i32);
        }
        if self.size == size {
            return;
        }
        self.size = size;
        glBindFramebuffer(FBO, self.fb);
        glActiveTexture(33984 + RAW_UNIT);
        let make = |name: u32, (w, h): (i32, i32), format: i32, kind: u32, at: u32| {
            glBindTexture(3553, name);
            let smooth = if at == 0x8d00 { 9728 } else { 9729 };
            for (key, value) in [(10240, smooth), (10241, smooth), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, value);
            }
            glTexImage2D(3553, 0, format, w, h, 0, kind, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, at, 3553, name, 0);
        };
        make(DEEP, size, 0x81a6, 6402, 0x8d00);
        make(RAW, size, 0x881a, 6408, 0x8ce0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "mirror target");
        glFramebufferTexture2D(FBO, 0x8d00, 3553, 0, 0);
        for i in 0..=STREAKS {
            make(DONE + i as u32, self.step(i), 0x881a, 6408, 0x8ce0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "streak target");
        }
    }
    /// Make the pictures for this camera. Leaves the window's own target bound.
    pub unsafe fn reflect(&mut self, scene: &Scene, g: &Game, echo: &echo::Echo, camera: &hall::Camera, (w, h): (i32, i32)) {
        let (hw, hh) = ((w / 2).max(1), (h / 2).max(1));
        self.resize((hw, hh));
        let e = camera.eye;
        // The road lies below the horizon, and a streak looks at most a sixth of the
        // picture's height away from it. Nobody will ever see what is above that.
        let share = (camera.horizon() + 0.17).min(1.);
        let rows = |tall: i32| (share * tall as f32).ceil() as i32;
        glBindFramebuffer(FBO, self.fb);
        glFramebufferTexture2D(FBO, 0x8ce0, 3553, RAW, 0);
        glFramebufferTexture2D(FBO, 0x8d00, 3553, DEEP, 0);
        glViewport(0, 0, hw, hh);
        glScissor(0, 0, hw, rows(hh));
        glEnable(3089);
        glDepthRange(0., 1.);
        glClearColor(0., 0., 0., 1.);
        glClear(16640);
        glUseProgram(scene.reflection);
        glUniform3f(glGetUniformLocation(scene.reflection, b"eye\0".as_ptr()), e.0, -e.1, e.2);
        glPushMatrix();
        glScalef(1., -1., 1.);
        let below = camera.below();
        scene.hall.mirrored(&below, scene.reflection);
        glTexCoord3f(0., 0., 0.);
        meter::mark("mirror props");
        props::draw(scene.props.as_ref(), g, &below);
        meter::mark("mirror city");
        scene.outside.draw(g, &below, hall::Eye::Road);
        meter::mark("mirror neon");
        scene.neon.draw(g, below.eye, false);
        glPopMatrix();
        meter::mark("mirror light");
        glDisable(2929);
        glDisable(3042);
        glFramebufferTexture2D(FBO, 0x8d00, 3553, 0, 0);
        glActiveTexture(33984 + RAW_UNIT + 1);
        glBindTexture(3553, DEEP);
        glActiveTexture(33984 + RAW_UNIT);
        glBindTexture(3553, RAW);
        glFramebufferTexture2D(FBO, 0x8ce0, 3553, DONE, 0);
        echo.feed(self.relight, true);
        let slot = |name: &[u8]| glGetUniformLocation(self.relight, name.as_ptr());
        let (f, r, u) = (camera.forward, camera.right * camera.wide, camera.up() * camera.tall);
        glUniform3f(slot(b"target\0"), hw as f32, hh as f32, 0.);
        glUniform3f(slot(b"eye\0"), e.0, e.1, e.2);
        glUniform3f(slot(b"ahead\0"), f.0, f.1, f.2);
        glUniform3f(slot(b"right\0"), r.0, r.1, r.2);
        glUniform3f(slot(b"up\0"), u.0, u.1, u.2);
        page();
        glUseProgram(self.smear);
        let slot = |name: &[u8]| glGetUniformLocation(self.smear, name.as_ptr());
        for i in 0..STREAKS {
            let (from, to) = (self.step(i), self.step(i + 1));
            glBindTexture(3553, DONE + i as u32);
            glFramebufferTexture2D(FBO, 0x8ce0, 3553, DONE + i as u32 + 1, 0);
            glViewport(0, 0, to.0, to.1);
            glScissor(0, 0, to.0, rows(to.1));
            glUniform2f(slot(b"target\0"), to.0 as f32, to.1 as f32);
            glUniform2f(slot(b"reach\0"), 0., REACH[i] / from.1 as f32);
            page();
        }
        glDisable(3089);
        for i in 0..=STREAKS as u32 {
            glActiveTexture(33984 + UNIT + i);
            glBindTexture(3553, DONE + i);
        }
        glActiveTexture(33984);
        glBindFramebuffer(FBO, 0);
        glEnable(2929);
        glUseProgram(0);
        glViewport(0, 0, w, h);
    }
}
/// The whole target, for a shader that works on pictures.
unsafe fn page() {
    glBegin(7);
    quad(V(-1., -1., 0.), X * 2., Y * 2.);
    glEnd();
}

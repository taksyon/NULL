//! The last steps before a picture reaches the screen: eyes that get used to the
//! dark, a glow around bright things, colours for the display (lens.frag), smooth
//! edges, and the stretch to the size of the window.
//!
//! The glow is made by shrinking the picture five times, each time to half its
//! size, and then growing it back while adding the steps together. Small copies
//! are blurry by nature, so this gives a wide, soft halo for little work.
use super::*;
extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glGetTexImage(t: u32, level: i32, format: u32, kind: u32, data: *mut f32);
}
const FBO: u32 = 0x8d40;
const COLOR: u32 = 0x8ce0;
const STEPS: usize = 5;
/// Texture unit of the finished glow.
const UNIT: u32 = 19;
/// Fixed texture names, like the other textures of the renderer: the glow steps
/// from here up, then the finished picture before its edges are smoothed.
const FIRST: u32 = 910;
pub(super) const PICTURE: u32 = FIRST + STEPS as u32;
/// A single pixel that remembers how bright the last second was.
const EYE: u32 = PICTURE + 1;
/// Texture unit where lens.frag finds it.
const EYE_UNIT: u32 = 20;

pub(super) struct Post {
    shrink: u32,
    grow: u32,
    smooth: u32,
    measure: u32,
    fb: u32,
    size: (i32, i32),
    /// When the brightness was last measured.
    clock: Option<f32>,
}

/// Cover the whole target with the current program.
unsafe fn cover() {
    glBegin(7);
    quad(V(-1., -1., 0.), X * 2., Y * 2.);
    glEnd();
}

impl Post {
    pub unsafe fn load() -> Self {
        // These programs work in screen coordinates and need no camera.
        let vertex = "#version 120\nvoid main(){gl_Position=vec4(gl_Vertex.xy,0.,1.);}";
        let mut fb = 0;
        glGenFramebuffers(1, &mut fb);
        Self {
            shrink: compile(vertex, include_str!("shrink.frag")),
            grow: compile(vertex, include_str!("grow.frag")),
            smooth: compile(vertex, include_str!("smooth.frag")),
            measure: compile(vertex, include_str!("measure.frag")),
            fb,
            size: (0, 0),
            clock: None,
        }
    }
    fn step(&self, i: usize) -> (i32, i32) {
        ((self.size.0 >> (i + 1)).max(1), (self.size.1 >> (i + 1)).max(1))
    }
    unsafe fn resize(&mut self, w: i32, h: i32) {
        if self.size == (w, h) {
            return;
        }
        self.size = (w, h);
        glBindFramebuffer(FBO, self.fb);
        for i in 0..=STEPS {
            let (w, h) = if i == STEPS { (w, h) } else { self.step(i) };
            glBindTexture(3553, FIRST + i as u32);
            for key in [10240, 10241] {
                glTexParameteri(3553, key, 9729);
            }
            for key in [10242, 10243] {
                glTexParameteri(3553, key, 33071);
            }
            // Half floats for light, bytes for the finished picture.
            let format = if i == STEPS { 0x8058 } else { 0x881a };
            glTexImage2D(3553, 0, format, w, h, 0, 6408, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, COLOR, 3553, FIRST + i as u32, 0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "glow target {i}");
        }
    }
    /// Measure how bright `frame` is, and let the remembered brightness follow in
    /// about a second. lens.frag brightens or dims the picture a little with it.
    pub unsafe fn adapt(&mut self, frame: u32, clock: f32, still: bool) {
        glDisable(2929);
        glBindFramebuffer(FBO, self.fb);
        glBindTexture(3553, EYE);
        let first = self.clock.is_none();
        if first {
            for (key, value) in [(10240, 9728), (10241, 9728), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, value);
            }
            glTexImage2D(3553, 0, 0x881a, 1, 1, 0, 6408, 5126, std::ptr::null());
        }
        // A jump of the clock means another mission or a loaded game.
        let passed = clock - self.clock.unwrap_or(clock);
        let part = if first || still || !(0. ..0.5).contains(&passed) {
            1.
        } else {
            1. - (-passed * 1.6).exp()
        };
        self.clock = Some(clock);
        // The new value is mixed into the old one by ordinary transparency.
        glEnable(3042);
        glBlendFunc(770, 771);
        self.pass(self.measure, (frame, 1, 1), (EYE, 1, 1), part);
        glDisable(3042);
        glActiveTexture(33984 + EYE_UNIT);
        glBindTexture(3553, EYE);
        glActiveTexture(33984);
    }
    pub unsafe fn brightness(&self) -> f32 {
        let mut value = [0f32; 4];
        glBindTexture(3553, EYE);
        glGetTexImage(3553, 0, 6408, 5126, value.as_mut_ptr());
        value[0]
    }
    /// Blur the bright parts of `frame`. Leaves the glow on its own unit for
    /// lens.frag, and the picture target bound to draw into.
    pub unsafe fn glow(&mut self, frame: u32, w: i32, h: i32) {
        self.resize(w, h);
        glDisable(3042);
        glDisable(2929);
        glBindFramebuffer(FBO, self.fb);
        let mut from = (frame, w, h);
        for i in 0..STEPS {
            let (tw, th) = self.step(i);
            let texture = FIRST + i as u32;
            self.pass(self.shrink, from, (texture, tw, th), (i == 0) as u8 as f32);
            from = (texture, tw, th);
        }
        glEnable(3042);
        glBlendFunc(1, 1); // add to what is there
        for i in (0..STEPS - 1).rev() {
            let (tw, th) = self.step(i);
            self.pass(self.grow, from, (FIRST + i as u32, tw, th), 0.9);
            from = (FIRST + i as u32, tw, th);
        }
        // Back to ordinary transparency, which the HUD relies on.
        glBlendFunc(770, 771);
        glDisable(3042);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, FIRST);
        glActiveTexture(33984);
        glFramebufferTexture2D(FBO, COLOR, 3553, PICTURE, 0);
        glViewport(0, 0, w, h);
    }
    unsafe fn pass(&self, program: u32, from: (u32, i32, i32), to: (u32, i32, i32), extra: f32) {
        glFramebufferTexture2D(FBO, COLOR, 3553, to.0, 0);
        glViewport(0, 0, to.1, to.2);
        glBindTexture(3553, from.0);
        glUseProgram(program);
        let set = |name: &[u8], x: f32, y: f32, z: f32| {
            glUniform3f(glGetUniformLocation(program, name.as_ptr()), x, y, z)
        };
        set(b"target\0", to.1 as f32, to.2 as f32, extra);
        set(b"source\0", from.1 as f32, from.2 as f32, 0.);
        cover();
    }
    /// Tell lens.frag where the glow and the measured brightness are.
    pub unsafe fn sampler(program: u32) {
        surface::sampler(program, "glow", UNIT as i32);
        surface::sampler(program, "eye", EYE_UNIT as i32);
    }
    /// Copy a finished picture to the window, softening jagged edges.
    pub unsafe fn present(&self, picture: u32, size: (i32, i32), window: (i32, i32)) {
        glBindFramebuffer(FBO, 0);
        glDisable(2929);
        glViewport(0, 0, window.0, window.1);
        glBindTexture(3553, picture);
        // The low-quality picture is a plain target without smooth sampling.
        for key in [10240, 10241] {
            glTexParameteri(3553, key, 9729);
        }
        glUseProgram(self.smooth);
        for (name, (w, h)) in [(b"source\0", size), (b"target\0", window)] {
            glUniform3f(glGetUniformLocation(self.smooth, name.as_ptr()), w as f32, h as f32, 0.);
        }
        cover();
        glUseProgram(0);
    }
}

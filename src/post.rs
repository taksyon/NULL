//! The last steps before a picture reaches the screen: eyes that get used to the
//! dark, a glow around bright things, colours for the display (lens.frag), smooth
//! edges, and the stretch to the size of the window.
//!
//! The glow is made by shrinking the picture seven times, each time to half its
//! size, and then growing it back while mixing the steps together. Small copies
//! are blurry by nature, so this gives a wide, soft halo for little work. How much
//! each size counts (`SHARES`) decides whether it looks like glass or like cotton
//! wool: in a real lens most of the stray light stays close to the lamp.
//!
//! The gloom in corners is worked out here as well, at half size (nooks.frag),
//! and calmed (soothe.frag) before lens.frag lays it over the picture.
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
    fn glUniform1f(at: i32, value: f32);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glGetTexImage(t: u32, level: i32, format: u32, kind: u32, data: *mut f32);
}
const FBO: u32 = 0x8d40;
const COLOR: u32 = 0x8ce0;
const STEPS: usize = 7;
/// Texture unit of the finished glow.
const UNIT: u32 = slots::POST.unit;
/// Fixed texture names, like the other textures of the renderer: the glow steps
/// from here up, then the finished picture before its edges are smoothed.
const FIRST: u32 = slots::POST.name;
pub(super) const PICTURE: u32 = FIRST + STEPS as u32;
/// A single pixel that remembers how bright the last second was.
const EYE: u32 = PICTURE + 1;
/// Texture unit where lens.frag finds it.
const EYE_UNIT: u32 = UNIT + 1;
/// Gloom in corners, and the same picture halfway through calming it.
const NOOKS: u32 = EYE + 1;
pub(super) const NOOKS_UNIT: u32 = slots::NOOKS.unit;
/// The widest part of the glow alone: how much strong light falls into the lens.
const VEIL_UNIT: u32 = NOOKS_UNIT + 1;
const VEIL: usize = 4;
/// Share of each size in the glow, from narrow to wide. Every step reaches twice as far as
/// the one before. Stray light in a lens gets weaker with a bit more than the square of the
/// distance from the lamp, which comes to about a third less from step to step.
const SHARES: [f32; STEPS] = [0.30, 0.22, 0.16, 0.12, 0.09, 0.06, 0.05];

pub(super) struct Post {
    shrink: u32,
    grow: u32,
    smooth: u32,
    measure: u32,
    nooks: u32,
    soothe: u32,
    fb: u32,
    size: (i32, i32),
    /// The size of the picture whose corners are looked at. steady.rs may make a larger one of it.
    seen: (i32, i32),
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
            nooks: compile(vertex, include_str!("nooks.frag")),
            soothe: compile(vertex, include_str!("soothe.frag")),
            fb,
            size: (0, 0),
            seen: (0, 0),
            clock: None,
        }
    }
    fn step(&self, i: usize) -> (i32, i32) {
        ((self.size.0 >> (i + 1)).max(1), (self.size.1 >> (i + 1)).max(1))
    }
    /// The gloom in corners is half as large as the picture it is made from.
    fn half(&self) -> (i32, i32) {
        ((self.seen.0 / 2).max(1), (self.seen.1 / 2).max(1))
    }
    unsafe fn resize(&mut self, w: i32, h: i32) {
        if self.size == (w, h) {
            return;
        }
        self.size = (w, h);
        glBindFramebuffer(FBO, self.fb);
        // Half floats for light, and ten bits for the finished picture (eight would show
        // as bands in dark walls).
        let mut list = (0..STEPS).map(|i| (FIRST + i as u32, self.step(i), 0x881a)).collect::<Vec<_>>();
        list.push((PICTURE, (w, h), 0x8059));
        Self::make(&list);
    }
    /// Make room for pictures: name, size, format. Our own target is bound.
    unsafe fn make(list: &[(u32, (i32, i32), i32)]) {
        for &(texture, (w, h), format) in list {
            glBindTexture(3553, texture);
            for key in [10240, 10241] {
                glTexParameteri(3553, key, 9729);
            }
            for key in [10242, 10243] {
                glTexParameteri(3553, key, 33071);
            }
            glTexImage2D(3553, 0, format, w, h, 0, 6408, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, COLOR, 3553, texture, 0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "target {texture}");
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
    /// Find the dark corners from the `depth` of the picture. `slope` is the tangent of
    /// half the vertical field of view.
    pub unsafe fn corners(&mut self, depth: u32, w: i32, h: i32, slope: f32) {
        glDisable(3042);
        glDisable(2929);
        glBindFramebuffer(FBO, self.fb);
        if self.seen != (w, h) {
            self.seen = (w, h);
            // Two half floats: gloom and distance.
            Self::make(&[(NOOKS, self.half(), 0x822f), (NOOKS + 1, self.half(), 0x822f)]);
        }
        let (tw, th) = self.half();
        self.pass(self.nooks, (depth, w, h), (NOOKS, tw, th), slope);
        self.pass(self.soothe, (NOOKS, tw, th), (NOOKS + 1, tw, th), 0.);
        self.pass(self.soothe, (NOOKS + 1, tw, th), (NOOKS, tw, th), 1.);
        glActiveTexture(33984 + NOOKS_UNIT);
        glBindTexture(3553, NOOKS);
        glActiveTexture(33984);
    }
    /// Blur `frame`. Leaves the glow on its own unit for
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
        glBlendFunc(770, 771);
        for i in (0..STEPS - 1).rev() {
            let (tw, th) = self.step(i);
            // What the wider steps have together, compared with this one and them.
            let (rest, all) = (SHARES[i + 1..].iter().sum::<f32>(), SHARES[i..].iter().sum::<f32>());
            self.pass(self.grow, from, (FIRST + i as u32, tw, th), rest / all);
            from = (FIRST + i as u32, tw, th);
        }
        glDisable(3042);
        for (unit, texture) in [(UNIT, FIRST), (VEIL_UNIT, FIRST + VEIL as u32)] {
            glActiveTexture(33984 + unit);
            glBindTexture(3553, texture);
        }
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
        surface::sampler(program, "veil", VEIL_UNIT as i32);
    }
    /// Copy a finished picture to the window, softening jagged edges.
    pub unsafe fn present(&self, picture: u32, size: (i32, i32), window: (i32, i32), clock: f32, averaged: bool, grown: bool) {
        glBindFramebuffer(FBO, 0);
        glColorMask(1, 1, 1, 1);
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
        // The grain of the film changes with every picture.
        let moment = (clock * 47.).floor().rem_euclid(97.);
        glUniform1f(glGetUniformLocation(self.smooth, b"moment\0".as_ptr()), moment);
        glUniform1f(glGetUniformLocation(self.smooth, b"averaged\0".as_ptr()), averaged as u8 as f32);
        glUniform1f(glGetUniformLocation(self.smooth, b"grown\0".as_ptr()), grown as u8 as f32);
        cover();
        glUseProgram(0);
    }
}

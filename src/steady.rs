//! Calm edges: thin cables, fences and railings no longer crawl when the camera moves.
//!
//! A pixel looks at the world through a single point in its middle. A cable thinner than
//! a pixel is hit by some of these points and missed by others, so it breaks up into dots
//! that wander along it with every step. `smooth.frag` can soften such stairs, but it
//! cannot know what was missed.
//!
//! So every picture is taken with the camera moved by a part of a pixel (`nudge`), and the
//! last dozen pictures are averaged. When the camera or a person moves, steady.frag looks
//! up where each point was in the picture before. Whatever does not fit any more, because
//! something else covered it, is thrown away.
//!
//! One picture on its way through this file:
//!   scene (light.rs) -> air.frag: gloom in corners, haze around lamps and in the beams
//!                       of flashlights
//!                    -> steady.frag: the average, kept for the next picture as well
//!                    -> back into the scene's target, and on to glow and lens
use super::*;

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glDrawBuffers(n: i32, list: *const u32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glUniform3fv(loc: i32, count: i32, data: *const [f32; 3]);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
}
const FBO: u32 = 0x8d40;
const COLOR: u32 = 0x8ce0;
/// Fixed texture names, like the other textures of the renderer: the picture with its
/// air, then two averages that take turns.
const AIR: u32 = slots::STEADY.name;
const PAST: u32 = AIR + 1;
/// Texture unit of the average so far.
pub(super) const PAST_UNIT: u32 = slots::STEADY.unit;
/// So many people can tell the averaging how they moved.
const MOVERS: usize = 48;
/// A jump of the camera by more than this (metres) starts afresh.
const JUMP: f32 = 1.5;

#[derive(Default)]
pub(super) struct Steady {
    air: u32,
    blend: u32,
    fb: u32,
    size: (i32, i32),
    /// Counts the pictures.
    turn: usize,
    /// The camera of the picture before, if the average can go on from it.
    before: Option<hall::Camera>,
    /// Where everyone stood in the picture before, and how far they have come since.
    stood: Vec<V>,
    moved: Vec<V>,
    /// Off for single pictures and in low quality.
    pub on: bool,
}

/// A sequence that covers a pixel evenly after few steps (Halton).
fn halton(mut i: usize, base: usize) -> f32 {
    let (mut value, mut part) = (0., 1.);
    while i > 0 {
        part /= base as f32;
        value += part * (i % base) as f32;
        i /= base;
    }
    value
}

impl Steady {
    /// Begin a picture. Returns how far to move the camera, in parts of a pixel.
    pub fn nudge(&mut self, on: bool, people: impl Iterator<Item = V>) -> (f32, f32) {
        if !on {
            self.on = false;
            self.before = None;
            // Nothing is averaged, but the visors of guards mirror the picture before (actor.frag).
            self.turn = (self.turn + 1) % 8;
            return (0., 0.);
        }
        if !self.on {
            self.before = None;
        }
        self.on = true;
        self.turn = (self.turn + 1) % 8;
        let now: Vec<V> = people.take(MOVERS).collect();
        let known = now.len() == self.stood.len();
        self.moved = now
            .iter()
            .enumerate()
            .map(|(i, p)| if known { *p - self.stood[i] } else { O })
            // Whoever came from far away was put there and did not walk.
            .map(|d| if d.len() < 0.5 { d } else { O })
            .collect();
        self.stood = now;
        self.offset()
    }
    /// The offset of this picture.
    fn offset(&self) -> (f32, f32) {
        if self.on {
            (halton(self.turn + 1, 2) - 0.5, halton(self.turn + 1, 3) - 0.5)
        } else {
            (0., 0.)
        }
    }
    /// The texture with the picture as `settle` has left it, before rain and flames. For
    /// effects that show what is behind them.
    pub fn picture(&self) -> u32 {
        PAST + (self.turn as u32 + 1) % 2
    }
    /// The picture's fourth channel says who moves: 1 for the fixed world, 2 and up for
    /// people. Only people may write to it.
    pub unsafe fn tag(&self, on: bool) {
        glColorMask(1, 1, 1, on as u8);
    }
    /// The number that person `i` writes there.
    pub fn number(&self, i: usize) -> f32 {
        if self.on && i < MOVERS { 2. + i as f32 } else { 1. }
    }
    /// Where the patterns of shaders begin that look at a few places only and at others in
    /// every pixel, 0..1. Each picture has another beginning, so the average shows no pattern.
    /// Nothing for single pictures.
    pub fn grain(&self) -> Option<f32> {
        self.on.then_some((self.turn * 5 % 8) as f32 / 8.)
    }
    unsafe fn resize(&mut self, w: i32, h: i32) {
        if self.size == (w, h) {
            return;
        }
        if self.fb == 0 {
            self.blend = compile(loading::COVER, include_str!("steady.frag"));
            glUseProgram(self.blend);
            surface::sampler(self.blend, "depthMap", 1);
            surface::sampler(self.blend, "past", PAST_UNIT as i32);
            self.air = shader(include_str!("air.frag"));
            glUseProgram(self.air);
            surface::sampler(self.air, "depthMap", 1);
            surface::sampler(self.air, "nooks", post::NOOKS_UNIT as i32);
            surface::sampler(self.air, "murk", murk::UNIT as i32);
            glGenFramebuffers(1, &mut self.fb);
        }
        self.size = (w, h);
        self.before = None;
        glBindFramebuffer(FBO, self.fb);
        for texture in [AIR, PAST, PAST + 1] {
            glBindTexture(3553, texture);
            for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, value);
            }
            glTexImage2D(3553, 0, 0x881a, w, h, 0, 6408, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, COLOR, 3553, texture, 0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "steady target {texture}");
        }
    }
    /// Average `scene` with the pictures before. The result ends up in `scene` again.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn settle(&mut self, scene: u32, depth: u32, (w, h): (i32, i32), camera: hall::Camera, beams: &beams::Beams, shelter: f32) {
        self.resize(w, h);
        glDisable(3042);
        glDisable(2929);
        glColorMask(1, 1, 1, 1);
        glViewport(0, 0, w, h);
        glActiveTexture(33985);
        glBindTexture(3553, depth);
        glActiveTexture(33984);
        glBindFramebuffer(FBO, self.fb);
        glFramebufferTexture2D(FBO, COLOR, 3553, AIR, 0);
        glFramebufferTexture2D(FBO, COLOR + 1, 3553, 0, 0);
        glDrawBuffers(1, &COLOR);
        beams.lens(self.air, &camera, shelter);
        let at = |name: &[u8]| glGetUniformLocation(self.air, name.as_ptr());
        glUniform3f(at(b"lens\0"), w as f32, h as f32, 0.);
        glUniform3f(at(b"view\0"), camera.tall, self.grain().unwrap_or(0.), 0.);
        glBindTexture(3553, scene);
        cover();
        // The two averages take turns: one is read, the other written, together with the
        // scene's own target.
        let (from, to) = (PAST + self.turn as u32 % 2, PAST + (self.turn as u32 + 1) % 2);
        glFramebufferTexture2D(FBO, COLOR, 3553, to, 0);
        glFramebufferTexture2D(FBO, COLOR + 1, 3553, scene, 0);
        glDrawBuffers(2, [COLOR, COLOR + 1].as_ptr());
        glActiveTexture(33984 + PAST_UNIT);
        glBindTexture(3553, from);
        glActiveTexture(33984);
        glBindTexture(3553, AIR);
        glUseProgram(self.blend);
        let before = self.before.filter(|c| (c.eye - camera.eye).len() < JUMP);
        let at = |name: &[u8]| glGetUniformLocation(self.blend, name.as_ptr());
        let set = |name: &[u8], v: V| glUniform3f(at(name), v.0, v.1, v.2);
        set(b"size\0", V(w as f32, h as f32, before.is_some() as u8 as f32));
        let (jx, jy) = self.offset();
        let still = before.is_some_and(|c| {
            (c.eye - camera.eye).len() < 0.0005 && (c.forward - camera.forward).len() < 0.0001 && (c.right - camera.right).len() < 0.0001
        });
        set(b"nudge\0", V(jx, jy, still as u8 as f32));
        let old = before.unwrap_or(camera);
        // The line of sight through any pixel, one metre deep.
        set(b"ahead\0", camera.forward);
        set(b"right\0", camera.right * camera.wide);
        set(b"up\0", camera.up() * camera.tall);
        // And the way back into the picture before.
        set(b"since\0", camera.eye - old.eye);
        set(b"oldAhead\0", old.forward);
        set(b"oldRight\0", old.right * (1. / old.wide));
        set(b"oldUp\0", old.up() * (1. / old.tall));
        let moved: Vec<[f32; 3]> = self.moved.iter().map(|d| [d.0, d.1, d.2]).collect();
        if !moved.is_empty() {
            glUniform3fv(at(b"moved\0"), moved.len() as i32, moved.as_ptr());
        }
        cover();
        glFramebufferTexture2D(FBO, COLOR + 1, 3553, 0, 0);
        glDrawBuffers(1, &COLOR);
        glUseProgram(0);
        self.before = Some(camera);
    }
}
/// Cover the whole target with the current program.
unsafe fn cover() {
    glBegin(7);
    quad(V(-1., -1., 0.), X * 2., Y * 2.);
    glEnd();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The offsets of eight pictures lie evenly around the middle of the pixel.
    #[test]
    fn the_nudges_cancel_out() {
        let mut s = Steady::default();
        let all: Vec<_> = (0..8).map(|_| s.nudge(true, std::iter::empty())).collect();
        let mean = all.iter().fold((0., 0.), |m, j| (m.0 + j.0 / 8., m.1 + j.1 / 8.));
        assert!(mean.0.abs() < 0.07 && mean.1.abs() < 0.07, "{mean:?}");
        assert!(all.iter().all(|j| j.0.abs() <= 0.5 && j.1.abs() <= 0.5));
        // Patterns begin somewhere else in each of them as well.
        let mut grains: Vec<_> = (0..8).map(|_| { s.nudge(true, std::iter::empty()); s.grain().unwrap() }).collect();
        grains.sort_by(f32::total_cmp);
        assert!(grains.windows(2).all(|g| (g[1] - g[0] - 0.125).abs() < 1e-6), "{grains:?}");
        assert_eq!(s.nudge(false, std::iter::empty()), (0., 0.));
        assert_eq!(s.grain(), None);
    }
    /// Who walks is followed, who is put somewhere else is not.
    #[test]
    fn steps_are_followed_and_jumps_are_not() {
        let mut s = Steady::default();
        s.nudge(true, [O, X].into_iter());
        s.nudge(true, [X * 0.01, X * 9.].into_iter());
        assert!((s.moved[0].0 - 0.01).abs() < 1e-6);
        assert_eq!(s.moved[1], O);
        // Somebody new: nobody knows any more who was who.
        s.nudge(true, [O, X, Y].into_iter());
        assert!(s.moved.iter().all(|d| *d == O));
    }
}

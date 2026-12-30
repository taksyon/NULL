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
    fn glTexEnvf(target: u32, name: u32, value: f32);
    fn glDepthRange(min: f64, max: f64);
}
const FBO: u32 = 0x8d40;
const COLOR: u32 = 0x8ce0;
const DEPTH: u32 = 0x8d00;
const ALWAYS: u32 = 0x0207;
const LESS: u32 = 0x0201;
/// Fixed texture names, like the other textures of the renderer: two averages that take
/// turns, and the last three pictures with their air.
const PAST: u32 = slots::STEADY.name;
const AIR: u32 = slots::LATEST.name;
const KEPT: usize = slots::LATEST.names as usize;
/// Texture units of the picture before and the one before that.
const OLDER_UNIT: u32 = slots::LATEST.unit;
/// Texture unit of the average so far.
pub(super) const PAST_UNIT: u32 = slots::STEADY.unit;
/// So many people can tell the averaging how they moved.
const MOVERS: usize = 48;
/// A jump of the camera by more than this (metres) starts afresh.
const JUMP: f32 = 1.5;

/// Light, distances and size.
type Picture = (u32, u32, (i32, i32));

/// Where photographs of materials are read with mipmaps, by their units.
const PHOTOGRAPHS: [slots::Slot; 10] = [
    slots::WEAR, slots::SURFACE, slots::PAINTS, slots::LITTER, slots::SIGNS, slots::GRAIN, slots::SKINS, slots::HEIGHTS, slots::PRINTS, slots::PAVING,
];
/// Read photographs as sharply as the finished picture will show them, although fewer pixels
/// are drawn: `share` of its width. 1 is the ordinary way. The card would choose a smaller
/// copy otherwise, and no averaging brings back what that one has lost.
pub(super) unsafe fn sharpen(share: f32) {
    let bias = if share < 1. { share.log2() - EXTRA } else { 0. };
    for unit in PHOTOGRAPHS.iter().flat_map(|s| s.unit..s.unit + s.units).chain([0]) {
        glActiveTexture(33984 + unit);
        glTexEnvf(0x8500, 0x8501, bias); // TEXTURE_FILTER_CONTROL, TEXTURE_LOD_BIAS
    }
}
/// A little sharper than that. Every picture looks at other places of a photograph, so what
/// would sparkle in one is calm in the average.
const EXTRA: f32 = 0.2;

#[derive(Default)]
pub(super) struct Steady {
    air: u32,
    blend: u32,
    fb: u32,
    size: (i32, i32),
    /// The size of the picture as it is drawn. If it is smaller than the average, `grow` puts
    /// the average together instead of `blend`.
    drawn: (i32, i32),
    grow: u32,
    /// So many different nudges follow each other.
    round: usize,
    /// Counts the pictures.
    turn: usize,
    /// Which of the last pictures is written next, and how many there are besides.
    latest: (usize, usize),
    /// The camera of the picture before, if the average can go on from it.
    before: Option<hall::Camera>,
    /// Where everyone stood in the picture before, and how far they have come since.
    stood: Vec<V>,
    moved: Vec<V>,
    /// The player's arms in this picture, if they are in it, and in the one before.
    pub arms: Option<wrists::Pose>,
    arms_before: Option<wrists::Pose>,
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
    /// `share` is the width of the picture in percent of the finished one.
    pub fn nudge(&mut self, on: bool, share: i32, people: impl Iterator<Item = V>) -> (f32, f32) {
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
        // Fewer pixels need more pictures until every part of a finished pixel was looked at.
        self.round = match share { 90.. => 8, 70.. => 16, 58.. => 24, _ => 32 };
        self.turn = (self.turn + 1) % self.round;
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
    unsafe fn resize(&mut self, drawn: (i32, i32), (w, h): (i32, i32)) {
        if self.size == (w, h) && self.drawn == drawn {
            return;
        }
        if self.fb == 0 {
            let text = include_str!("steady.frag");
            self.blend = compile(loading::COVER, text);
            self.grow = compile(loading::COVER, &text.replacen("#version 120", "#version 120\n#define GROW", 1));
            for program in [self.blend, self.grow] {
                glUseProgram(program);
                surface::sampler(program, "depthMap", 1);
                surface::sampler(program, "past", PAST_UNIT as i32);
                surface::sampler(program, "older", OLDER_UNIT as i32);
                surface::sampler(program, "oldest", OLDER_UNIT as i32 + 1);
            }
            self.air = shader(include_str!("air.frag"));
            glUseProgram(self.air);
            surface::sampler(self.air, "depthMap", 1);
            surface::sampler(self.air, "nooks", post::NOOKS_UNIT as i32);
            surface::sampler(self.air, "murk", murk::UNIT as i32);
            glGenFramebuffers(1, &mut self.fb);
        }
        // The average survives when only the size of what goes into it changes. So nobody sees
        // when pace.rs chooses another one.
        let mut list = Vec::new();
        if self.drawn != drawn {
            self.latest.1 = 0;
            list.extend((0..KEPT as u32).map(|i| (AIR + i, drawn)));
        }
        if self.size != (w, h) {
            self.before = None;
            list.extend([(PAST, (w, h)), (PAST + 1, (w, h))]);
        }
        (self.size, self.drawn) = ((w, h), drawn);
        glBindFramebuffer(FBO, self.fb);
        glFramebufferTexture2D(FBO, COLOR + 1, 3553, 0, 0);
        for (texture, (w, h)) in list {
            glBindTexture(3553, texture);
            for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, value);
            }
            glTexImage2D(3553, 0, 0x881a, w, h, 0, 6408, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, COLOR, 3553, texture, 0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "steady target {texture}");
        }
    }
    /// Average a picture with the ones before: its light, its distances and its size. The
    /// result goes to `out`, which can be the same or something larger.
    pub unsafe fn settle(&mut self, (scene, depth, (w, h)): Picture, out: Picture, camera: hall::Camera, beams: &beams::Beams, shelter: f32) {
        self.resize((w, h), out.2);
        let grows = out.2 != (w, h);
        let latest = |back: usize| AIR + ((self.latest.0 + KEPT - back) % KEPT) as u32;
        let air = latest(0);
        glDisable(3042);
        glDisable(2929);
        glColorMask(1, 1, 1, 1);
        glViewport(0, 0, w, h);
        glActiveTexture(33985);
        glBindTexture(3553, depth);
        glActiveTexture(33984);
        glBindFramebuffer(FBO, self.fb);
        glFramebufferTexture2D(FBO, COLOR, 3553, air, 0);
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
        glFramebufferTexture2D(FBO, COLOR + 1, 3553, out.0, 0);
        glDrawBuffers(2, [COLOR, COLOR + 1].as_ptr());
        glActiveTexture(33984 + PAST_UNIT);
        glBindTexture(3553, from);
        for back in 1..KEPT {
            glActiveTexture(33984 + OLDER_UNIT + back as u32 - 1);
            glBindTexture(3553, latest(back));
        }
        glActiveTexture(33984);
        glBindTexture(3553, air);
        let program = if grows { self.grow } else { self.blend };
        glUseProgram(program);
        if grows {
            // The distances grow along, for all that is drawn into the finished picture.
            glFramebufferTexture2D(FBO, DEPTH, 3553, out.1, 0);
            glViewport(0, 0, out.2 .0, out.2 .1);
            glDepthRange(0., 1.);
            glEnable(2929);
            glDepthFunc(ALWAYS);
            glDepthMask(1);
        }
        let before = self.before.filter(|c| (c.eye - camera.eye).len() < JUMP);
        let at = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let set = |name: &[u8], v: V| glUniform3f(at(name), v.0, v.1, v.2);
        set(b"size\0", V(out.2 .0 as f32, out.2 .1 as f32, before.is_some() as u8 as f32));
        set(b"grid\0", V(w as f32, h as f32, w as f32 / out.2 .0 as f32));
        let kept = if before.is_some() { self.latest.1 as f32 } else { 0. };
        set(b"kept\0", V((kept > 0.) as u8 as f32, (kept > 1.) as u8 as f32, 0.));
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
        // Without arms nothing is that close, and nobody asks.
        if let Some(arms) = &self.arms {
            arms.tell(self.arms_before.as_ref().unwrap_or(arms), at);
        }
        self.arms_before = self.arms.take();
        let moved: Vec<[f32; 3]> = self.moved.iter().map(|d| [d.0, d.1, d.2]).collect();
        if !moved.is_empty() {
            glUniform3fv(at(b"moved\0"), moved.len() as i32, moved.as_ptr());
        }
        cover();
        glFramebufferTexture2D(FBO, COLOR + 1, 3553, 0, 0);
        if grows {
            glFramebufferTexture2D(FBO, DEPTH, 3553, 0, 0);
            glDepthFunc(LESS);
            glDisable(2929);
        }
        glDrawBuffers(1, &COLOR);
        glUseProgram(0);
        self.before = Some(camera);
        self.latest = ((self.latest.0 + 1) % KEPT, (self.latest.1 + 1).min(KEPT - 1));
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
        let all: Vec<_> = (0..8).map(|_| s.nudge(true, 100, std::iter::empty())).collect();
        let mean = all.iter().fold((0., 0.), |m, j| (m.0 + j.0 / 8., m.1 + j.1 / 8.));
        assert!(mean.0.abs() < 0.07 && mean.1.abs() < 0.07, "{mean:?}");
        assert!(all.iter().all(|j| j.0.abs() <= 0.5 && j.1.abs() <= 0.5));
        // Patterns begin somewhere else in each of them as well.
        let mut grains: Vec<_> = (0..8).map(|_| { s.nudge(true, 100, std::iter::empty()); s.grain().unwrap() }).collect();
        grains.sort_by(f32::total_cmp);
        assert!(grains.windows(2).all(|g| (g[1] - g[0] - 0.125).abs() < 1e-6), "{grains:?}");
        assert_eq!(s.nudge(false, 100, std::iter::empty()), (0., 0.));
        assert_eq!(s.grain(), None);
    }
    /// Who walks is followed, who is put somewhere else is not.
    #[test]
    fn steps_are_followed_and_jumps_are_not() {
        let mut s = Steady::default();
        s.nudge(true, 100, [O, X].into_iter());
        s.nudge(true, 100, [X * 0.01, X * 9.].into_iter());
        assert!((s.moved[0].0 - 0.01).abs() < 1e-6);
        assert_eq!(s.moved[1], O);
        // Somebody new: nobody knows any more who was who.
        s.nudge(true, 100, [O, X, Y].into_iter());
        assert!(s.moved.iter().all(|d| *d == O));
    }
}

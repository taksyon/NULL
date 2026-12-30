//! Draws the player as a hologram while BLACKOUT is active. veil.rs says how much of the
//! body is one.
//!
//! Whatever belongs to the player is drawn between [`Hologram::lift`] and
//! [`Hologram::lay`], by the same code as always. `lift` puts a sheet over the picture,
//! empty and of the same size, so that everything ends up there:
//!
//! 1. A copy of the picture without the player is kept, to look through the body. With
//!    it comes its depth, so that walls and people still hide the player.
//! 2. The body, its weapons and what it holds are drawn on the sheet. Only the nearest
//!    surface stays, so nobody sees the inside of the model. Where they are a hologram,
//!    veil.glsl notes down which way the surface is turned instead of a colour.
//! 3. `lay` puts the sheet on the picture: hologram.frag makes outline, scan lines and
//!    slips out of the notes and bends what is behind. Pieces that are solid at the
//!    moment follow in a second step, together with their depth.
//!
//! In FULL all of this comes after the averaging of steady.rs, which would smear what
//! flickers. The same is done for mirrors, for the picture of a camera and in LOW. Without a veil
//! both functions do nothing. Glowing things that are added to the picture (flashes,
//! sparks) have to be drawn after `lay`, because the sheet has no light behind it.
use super::*;
extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glActiveTexture(unit: u32);
    fn glScissor(x: i32, y: i32, w: i32, h: i32);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glUniform1f(at: i32, x: f32);
    fn glUniform4f(at: i32, x: f32, y: f32, z: f32, w: f32);
}
const FBO: u32 = 0x8d40;
/// Fixed texture names and units: the sheet, the picture behind it, and the depth.
const SHEET: u32 = slots::HOLOGRAM.name;
const BEHIND: u32 = SHEET + 1;
const DEEP: u32 = SHEET + 2;
const UNIT: u32 = slots::HOLOGRAM.unit;
const SCISSOR: u32 = 0x0c11;
const MASK: u32 = 0x0c23;

/// What is about to be drawn.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    /// The body from outside, somewhere in the world.
    Body,
    /// The same in a mirror. A mirror looks out at a slant, so that its middle is not
    /// where the camera points. With it comes half its height at a distance of a metre.
    Glass(f32),
    /// The own body, looking down at it.
    Below,
    /// The arms in front of the camera. True: they reach into the world, as on a victim.
    Arms(bool),
}

/// What stays the same for one picture.
#[derive(Clone, Copy, Default)]
struct Now {
    veil: Veil,
    clock: f32,
    calm: bool,
    low: bool,
}

#[derive(Default)]
pub(super) struct Hologram {
    program: u32,
    fb: u32,
    size: (i32, i32),
    now: Now,
    /// While something is being drawn on the sheet: the target it will be laid on, the
    /// part of the picture in use, and pixels per centimetre.
    open: Option<(u32, [i32; 4], f32)>,
    /// Which channels of the target may be written to.
    mask: [i32; 4],
    /// How bright the hologram is. Old mirrors swallow light, so it is stronger there.
    strong: f32,
    /// The programs that draw the player.
    pens: [u32; 2],
}

unsafe fn number(what: u32) -> i32 {
    let mut n = 0;
    glGetIntegerv(what, &mut n);
    n
}
unsafe fn find(program: u32, name: &[u8]) -> i32 {
    glGetUniformLocation(program, name.as_ptr())
}

impl Hologram {
    /// Once per picture, before anything is drawn. `pens` are the programs for people
    /// and for weapons.
    pub unsafe fn begin(&mut self, g: &Game, view: &View, low: bool, pens: [u32; 2]) {
        self.now = Now { veil: g.veil, clock: g.poise.clock % 600., calm: !view.settings.flashes, low };
        self.pens = pens;
    }

    unsafe fn fit(&mut self, w: i32, h: i32) {
        if self.program == 0 {
            self.program = compile("#version 120\nvoid main(){gl_Position=vec4(gl_Vertex.xy,0.,1.);}", include_str!("hologram.frag"));
            glUseProgram(self.program);
            for (i, name) in ["sheet", "behind", "deep"].into_iter().enumerate() {
                surface::sampler(self.program, name, UNIT as i32 + i as i32);
            }
            glGenFramebuffers(1, &mut self.fb);
        }
        if self.size.0 >= w && self.size.1 >= h {
            return;
        }
        self.size = (self.size.0.max(w), self.size.1.max(h));
        let (w, h) = self.size;
        for (i, name) in [SHEET, BEHIND, DEEP].into_iter().enumerate() {
            glActiveTexture(33984 + UNIT + i as u32);
            glBindTexture(3553, name);
            // The picture behind is looked at between its pixels, the notes are not.
            for key in [10240, 10241] {
                glTexParameteri(3553, key, if name == BEHIND { 9729 } else { 9728 });
            }
            for key in [10242, 10243] {
                glTexParameteri(3553, key, 33071);
            }
            let (format, kind) = if name == DEEP { (0x81a6, 6402) } else { (0x881a, 6408) };
            glTexImage2D(3553, 0, format, w, h, 0, kind, 5126, std::ptr::null());
        }
        glActiveTexture(33984);
        let before = number(0x8ca6) as u32;
        glBindFramebuffer(FBO, self.fb);
        glFramebufferTexture2D(FBO, 0x8ce0, 3553, SHEET, 0);
        glFramebufferTexture2D(FBO, 0x8d00, 3553, DEEP, 0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "hologram sheet");
        glBindFramebuffer(FBO, before);
    }

    /// Everything drawn from here to [`lay`](Self::lay) belongs to the player. `rods` is
    /// the body as a few rods, `hands` where its hands are, and `w` and `h` the size of
    /// the picture that is being drawn.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn lift(&mut self, part: Part, camera: &hall::Camera, rods: &[shades::Rod], hands: [V; 2], w: i32, h: i32) {
        if !self.now.veil.any() {
            return;
        }
        self.fit(w, h);
        let area = if part == Part::Body { around(camera, rods, w, h) } else { [0, 0, w, h] };
        let [x, y, wide, tall] = area;
        if wide <= 0 || tall <= 0 {
            return;
        }
        // How large a centimetre of the body appears.
        let far = match part {
            Part::Arms(_) => 0.95,
            Part::Below => 1.3 * camera.tall,
            Part::Glass(tall) => rods.first().map_or(3., |r| (r[0].0 - camera.eye).dot(camera.forward)).max(0.5) * tall,
            Part::Body => rods.first().map_or(3., |r| (r[0].0 - camera.eye).len()).max(0.5) * camera.tall,
        };
        let cm = h as f32 / (2. * far) / 100.;
        let target = number(0x8ca6) as u32;
        let copy = |unit: u32| {
            glActiveTexture(33984 + UNIT + unit);
            glCopyTexSubImage2D(3553, 0, x, y, x, y, wide, tall);
        };
        copy(1);
        // Arms are in front of everything, unless they reach into the world.
        let shared = part != Part::Arms(false);
        if shared {
            copy(2);
        }
        glActiveTexture(33984);
        glBindFramebuffer(FBO, self.fb);
        glGetIntegerv(MASK, self.mask.as_mut_ptr());
        glColorMask(1, 1, 1, 1);
        glEnable(SCISSOR);
        glScissor(x, y, wide, tall);
        glClearColor(0., 0., 0., 0.);
        glClear(if shared { 16384 } else { 16640 });
        let v = &self.now.veil;
        let burn = v.front() * if v.right { 1. } else { -1. };
        // Another choice of pieces for every stutter, but one and the same without flicker.
        let turn = v.stutter().filter(|_| !self.now.calm).map_or(9., |i| i as f32);
        let up = camera.up();
        for pen in self.pens {
            glUseProgram(pen);
            glUniform4f(find(pen, b"veil\0"), 1. + v.on, v.patches(self.now.calm), burn, self.now.calm as u8 as f32);
            glUniform4f(find(pen, b"veilClock\0"), self.now.clock, turn, matches!(part, Part::Arms(_)) as u8 as f32, 0.);
            for (name, p) in [(b"veilLeft\0".as_slice(), hands[0]), (b"veilRight\0", hands[1])] {
                let to = p - camera.eye;
                glUniform3f(find(pen, name), to.dot(camera.right), to.dot(up), -to.dot(camera.forward));
            }
        }
        self.strong = if matches!(part, Part::Glass(_)) { 2.2 } else { 1. };
        self.open = Some((target, area, cm));
    }

    /// The end of what [`lift`](Self::lift) began: put the player into the picture.
    pub unsafe fn lay(&mut self) {
        let Some((target, [x, y, wide, tall], cm)) = self.open.take() else { return };
        let program = number(0x8b8d) as u32;
        for pen in self.pens {
            glUseProgram(pen);
            glUniform4f(find(pen, b"veil\0"), 0., 0., 0., 0.);
        }
        glBindFramebuffer(FBO, target);
        glUseProgram(self.program);
        glUniform4f(find(self.program, b"size\0"), 1. / self.size.0 as f32, 1. / self.size.1 as f32, cm, (self.now.veil.burn > 0. && !self.now.calm) as u8 as f32);
        glUniform4f(find(self.program, b"box\0"), x as f32, y as f32, (x + wide) as f32, (y + tall) as f32);
        glUniform1f(find(self.program, b"strong\0"), self.strong);
        let beat = find(self.program, b"beat\0");
        let cover = || {
            glBegin(7);
            quad(V(-1., -1., 0.), X * 2., Y * 2.);
            glEnd();
        };
        let now = &self.now;
        glDisable(3042);
        glDisable(2929);
        glUniform4f(beat, now.clock, now.calm as u8 as f32, now.low as u8 as f32, 0.);
        cover();
        glEnable(2929);
        if !now.veil.whole(now.calm) {
            // The solid pieces, with their depth, as if they had been drawn as always.
            glDepthFunc(519);
            glUniform4f(beat, now.clock, now.calm as u8 as f32, now.low as u8 as f32, 1.);
            cover();
            glDepthFunc(513);
        }
        glDisable(SCISSOR);
        let [r, g, b, a] = self.mask.map(|m| m as u8);
        glColorMask(r, g, b, a);
        glUseProgram(program);
    }
}

/// The part of the picture with the body in it: left, bottom, width and height.
fn around(camera: &hall::Camera, rods: &[shades::Rod], w: i32, h: i32) -> [i32; 4] {
    /// Coat, hood, blade and specks reach this far beyond the rods, in metres.
    const ROOM: f32 = 0.34;
    let up = camera.up();
    let (mut low, mut high) = ([1f32; 2], [-1f32; 2]);
    for (p, _) in rods.iter().flatten() {
        let to = *p - camera.eye;
        let depth = to.dot(camera.forward);
        if depth < ROOM + 0.1 {
            return [0, 0, w, h];
        }
        for (i, (axis, slope)) in [(camera.right, camera.wide), (up, camera.tall)].into_iter().enumerate() {
            // Things at the near side of the ball appear a little larger.
            let (mid, room) = (to.dot(axis) / (depth * slope), ROOM / ((depth - ROOM) * slope));
            low[i] = low[i].min(mid - room);
            high[i] = high[i].max(mid + room);
        }
    }
    let pixel = |x: f32, all: i32| ((x.clamp(-1., 1.) * 0.5 + 0.5) * all as f32) as i32;
    let (x0, y0) = (pixel(low[0], w), pixel(low[1], h));
    let (x1, y1) = ((pixel(high[0], w) + 1).min(w), (pixel(high[1], h) + 1).min(h));
    if low[0] >= 1. || low[1] >= 1. || high[0] <= -1. || high[1] <= -1. {
        return [0; 4];
    }
    [x0, y0, x1 - x0, y1 - y0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_covers_the_body_and_no_more() {
        let camera = hall::Camera::new(V(0., 1.6, 4.), 0., 0., 1.6, 0.6);
        let rods = [[(V(0., 0., 0.), 0.1), (V(0., 1.8, 0.), 0.1)]];
        let [x, y, w, h] = around(&camera, &rods, 1600, 1000);
        // Four metres ahead a metre is 208 pixels.
        assert!((x + w / 2 - 800).abs() < 3 && (130..190).contains(&w), "{x} {w}");
        assert!(y < 180 && y + h > 540 && h < 560, "{y} {h}");
        // Right in front of the eyes: everything. Behind the camera or beside it: nothing much.
        let near = [[(V(0., 1.5, 3.8), 0.1); 2]];
        assert_eq!(around(&camera, &near, 1600, 1000), [0, 0, 1600, 1000]);
        let beside = [[(V(9., 1.5, 0.), 0.1); 2]];
        assert_eq!(around(&camera, &beside, 1600, 1000), [0; 4]);
    }

    /// Both programs that draw the player know the veil, and drawing uses its units only.
    #[test]
    fn pens_know_the_veil() {
        for code in [include_str!("actor.frag"), include_str!("metal.frag")] {
            assert!(code.contains("// SHARED_VEIL") && code.contains("ghost("));
        }
    }
}

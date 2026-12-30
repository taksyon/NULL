//! Reflections on floors, puddles and polished walls indoors.
//!
//! A wet or polished surface mostly mirrors things that are in the picture anyway:
//! the lamp at the end of the hall, the strip light below the counter. So the picture
//! of the last frame is kept, half as large, together with how far away everything
//! in it was. hall.frag follows the mirrored line of sight through that picture until
//! it meets something (echo.glsl). What lies outside the picture cannot be found this
//! way, and there the plain light of the room stands in, as before.
//!
//! Low quality does without.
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
    fn glGenerateMipmap(t: u32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
const FBO: u32 = 0x8d40;
/// Fixed name of the picture, and the texture unit where hall.frag finds it.
const IMAGE: u32 = slots::ECHO.name;
const UNIT: u32 = slots::ECHO.unit;

#[derive(Default)]
pub(super) struct Echo {
    fb: u32,
    program: u32,
    size: (i32, i32),
    /// The camera the kept picture was taken with, if there is one.
    taken: Option<hall::Camera>,
    /// Where the looks into it begin (`Steady::grain`): somewhere else in every picture that
    /// gets averaged with others, nothing for a single one.
    pub grain: Option<f32>,
}

impl Echo {
    /// Keep the finished picture for the next frame. `depth` holds the distances.
    pub unsafe fn keep(&mut self, frame: u32, depth: u32, (w, h): (i32, i32), camera: hall::Camera) {
        if self.fb == 0 {
            glGenFramebuffers(1, &mut self.fb);
            let vertex = "#version 120\nvoid main(){gl_Position=vec4(gl_Vertex.xy,0.,1.);}";
            self.program = compile(vertex, include_str!("echo.frag"));
            glUseProgram(self.program);
            surface::sampler(self.program, "depthMap", 1);
        }
        let half = ((w / 2).max(1), (h / 2).max(1));
        glBindFramebuffer(FBO, self.fb);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, IMAGE);
        if self.size != half {
            self.size = half;
            // Smaller copies stand in for the blur of dull surfaces.
            for (key, value) in [(10240, 9729), (10241, 9987), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, value);
            }
            // echo.glsl never asks for a copy smaller than the sixth.
            glTexParameteri(3553, 33085, 6);
            glTexImage2D(3553, 0, 0x881a, half.0, half.1, 0, 6408, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, 0x8ce0, 3553, IMAGE, 0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "echo target");
        }
        glActiveTexture(33985);
        glBindTexture(3553, depth);
        glActiveTexture(33984);
        glBindTexture(3553, frame);
        glDisable(3042);
        glDisable(2929);
        glViewport(0, 0, half.0, half.1);
        glUseProgram(self.program);
        glUniform3f(glGetUniformLocation(self.program, b"target\0".as_ptr()), half.0 as f32, half.1 as f32, 0.);
        glBegin(7);
        quad(V(-1., -1., 0.), X * 2., Y * 2.);
        glEnd();
        glActiveTexture(33984 + UNIT);
        glGenerateMipmap(3553);
        // Leave the usual textures where everybody expects them.
        glActiveTexture(33985);
        glBindTexture(3553, 2);
        glActiveTexture(33984);
        glBindTexture(3553, 1);
        self.taken = Some(camera);
    }
    /// Tell hall.frag about the kept picture, or with `on` false that there is none:
    /// mirrors and low quality look through other cameras.
    pub unsafe fn feed(&self, program: u32, on: bool) {
        glUseProgram(program);
        let slot = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let Some(c) = self.taken.as_ref().filter(|_| on) else {
            glUniform4f(slot(b"echoEye\0"), 0., 0., 0., 0.);
            return;
        };
        let (f, r, up) = (c.forward, c.right, c.up());
        glUniform4f(slot(b"echoEye\0"), c.eye.0, c.eye.1, c.eye.2, self.size.1 as f32);
        glUniform4f(slot(b"echoAhead\0"), f.0, f.1, f.2, self.grain.unwrap_or(0.));
        // Divided by the field of view, these lead straight to places in the picture.
        let (r, u) = (r * (0.5 / c.wide), up * (0.5 / c.tall));
        glUniform4f(slot(b"echoRight\0"), r.0, r.1, r.2, if self.grain.is_some() { 1. } else { 4. });
        glUniform4f(slot(b"echoUp\0"), u.0, u.1, u.2, 0.);
    }
    pub unsafe fn sampler(program: u32) {
        surface::sampler(program, "echo", UNIT as i32);
    }
}

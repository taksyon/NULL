//! Draws the flashlights of torch.rs.
//!
//! The few beams nearest to the camera become real lights. For each of them the
//! world is drawn once more from the lamp's point of view, which gives a shadow
//! map: one square tile per lamp in a single wide texture. Two places use it:
//!
//! - lighting.glsl lights every surface the beam reaches,
//! - lens.frag follows each line of sight through the beam and adds up the lit
//!   haze, so that railings and people cut dark shafts into it.
//!
//! The world is simplified to its collision boxes here. At this size nobody can
//! tell, and it costs next to nothing.
use super::*;
use crate::torch::{Beam, REACH};

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glDeleteFramebuffers(n: i32, ids: *const u32);
    fn glDrawBuffer(buf: u32);
    fn glReadBuffer(buf: u32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform3fv(loc: i32, count: i32, data: *const [f32; 3]);
}
const FBO: u32 = 0x8d40;
const DEPTH: u32 = 0x8d00;
/// Beams that are drawn at once. Must match TORCHES in torch.glsl.
const MOST: usize = 3;
/// Width and height of one tile of the shadow map.
const TILE: i32 = 640;
/// Texture unit and fixed name of the shadow map.
const UNIT: u32 = slots::TORCH.unit;
const MAP: u32 = slots::TORCH.name;
/// Beams further away than this are just a point of light.
const FAR: f32 = 55.;
/// Tangent of the angle at the edge of a beam, like TORCH_SPREAD in torch.glsl.
/// The map is square, so its corners reach a little further.
const SPREAD: f32 = 0.38 * 1.42;
/// How bright a beam is right at the lamp.
const POWER: f32 = 44.;

#[derive(Default)]
pub(super) struct Beams {
    gpu: Option<Gpu>,
    /// What shines this frame, brightest use first.
    list: Vec<(Beam, f32)>,
}
struct Gpu {
    fb: u32,
    program: u32,
    /// Everything that never moves.
    still: Mesh,
}

/// A box for the shadow map. Colours and normals do not matter there.
fn solid(batch: &mut Batch, b: &Block) {
    box_faces(batch, b.p, b.h * 2.);
}
/// Railings are collision boxes, but light passes between their bars.
fn bars(batch: &mut Batch, b: &Block) {
    let (along, long) = if b.h.0 > b.h.2 { (X, b.h.0 * 2.) } else { (Z, b.h.2 * 2.) };
    let base = b.p - Y * b.h.1;
    let tall = b.h.1 * 2.;
    let thin = V(0.03, 0.03, 0.03);
    for k in 1..=5 {
        let size = thin * if k == 5 { 2. } else { 0.7 } + along * long;
        box_faces(batch, base + Y * (tall * k as f32 / 5.), size);
    }
    let n = (long / 1.5).ceil() as i32;
    for i in 0..=n {
        let at = along * (long * (i as f32 / n as f32 - 0.5));
        box_faces(batch, base + at + Y * (tall * 0.5), V(0.05, tall, 0.05));
    }
}
/// Does this block stay where it is for the whole mission?
fn fixed(b: &Block) -> bool {
    !matches!(b.kind, Kind::Door | Kind::Vault | Kind::Lift | Kind::Vent | Kind::Glass | Kind::City)
}
/// The outline of a person: enough for a shadow on the wall.
fn person(batch: &mut Batch, p: V, face: V, gait: &Gait, prone: bool) {
    let c = 0;
    if prone {
        oval(batch, p + Y * 0.18, V(0.3, 0.16, 0.3) + V(face.0.abs(), 0., face.2.abs()) * 0.55, c);
        return;
    }
    let side = V(-face.2, 0., face.0);
    let place = |q: V| p + side * q.0 + Y * q.1 + face * q.2;
    let low = Y * -gait.drop();
    // Not `tube`: it makes up to forty sides out of these, for a shadow with a soft rim.
    for s in [-1., 1.] {
        let leg = gait.leg(s);
        prism(batch, place(leg.hip), place(leg.knee), 0.1, 0.07, c, 10);
        prism(batch, place(leg.knee), place(leg.ankle), 0.07, 0.05, c, 10);
        // Arms swing against the legs.
        let swing = leg.ankle.2 * -0.6;
        let shoulder = place(V(s * 0.22, 1.42, 0.)) + low;
        let elbow = place(V(s * 0.29, 1.12, swing * 0.5)) + low;
        prism(batch, shoulder, elbow, 0.06, 0.05, c, 10);
        prism(batch, elbow, place(V(s * 0.24, 0.98, 0.2 + swing)) + low, 0.05, 0.04, c, 10);
    }
    prism(batch, place(V(0., 0.88, 0.)), place(V(0., 1.46, 0.)) + low, 0.15, 0.2, c, 12);
    oval(batch, place(V(0., 1.66, 0.02)) + low, V(0.11, 0.14, 0.11), c);
}

impl Beams {
    /// Choose the beams that matter for this picture and draw their shadow maps.
    pub unsafe fn prepare(&mut self, g: &Game, camera: &hall::Camera, stream: &mut geometry::Stream, legacy: bool) {
        self.choose(g, camera);
        if self.gpu.is_none() {
            self.gpu = Some(Gpu::load(legacy));
        }
        let gpu = self.gpu.as_ref().unwrap();
        if self.list.is_empty() {
            return;
        }
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, 0);
        glActiveTexture(33984);
        glBindFramebuffer(FBO, gpu.fb);
        glViewport(0, 0, TILE * MOST as i32, TILE);
        glEnable(2929);
        glDisable(3042);
        glClear(256);
        glUseProgram(gpu.program);
        self.uniforms(gpu.program);
        let tile = glGetUniformLocation(gpu.program, b"tile\0".as_ptr());
        for (i, (beam, _)) in self.list.iter().enumerate() {
            glViewport(TILE * i as i32, 0, TILE, TILE);
            glUniform3f(tile, i as f32, 0., 0.);
            gpu.still.draw();
            let b = &mut stream.batch;
            // Only what the cone of light touches can throw a shadow.
            let near = |p: V, r: f32| {
                let to = p - beam.p;
                let ahead = to.dot(beam.dir);
                ahead > -r && ahead < REACH + r && (to - beam.dir * ahead).len() < ahead.max(0.) * SPREAD + r * 1.1
            };
            for s in &g.w {
                if !fixed(s) && !s.kind.clear() && s.kind != Kind::City && near(s.p, s.h.len()) {
                    solid(b, s);
                }
            }
            for s in &g.boxes {
                if near(s.p, 1.) {
                    cube(b, s.p + Y * BOX.1, BOX * 2., 0);
                }
            }
            for (j, other) in g.guards.iter().enumerate() {
                // The owner stands behind the lamp.
                if j != beam.who && stage::is_person(other) && near(other.b.p + Y * 0.9, 1.1) {
                    person(b, other.b.p, other.face, &other.gait, !other.up());
                }
            }
            if near(g.b.p + Y * 0.9, 1.1) {
                person(b, g.b.p, g.dir().flat().unit(), &g.gait, false);
            }
            stream.flush(legacy);
        }
        glUseProgram(0);
        glBindFramebuffer(FBO, 0);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, MAP);
        glActiveTexture(33984);
    }

    /// The nearest beams in the picture. One that is about to drop off the list
    /// fades out first, so that none ever vanishes from one frame to the next.
    fn choose(&mut self, g: &Game, camera: &hall::Camera) {
        let mut near: Vec<(f32, Beam)> = g
            .beams()
            .filter(|b| camera.sees(b.p + b.dir * (REACH * 0.5), REACH * 0.62))
            .map(|b| (camera.away(b.p), b))
            .filter(|(far, _)| *far < FAR)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let edge = near.get(MOST).map_or(FAR, |n| n.0);
        self.list = near
            .into_iter()
            .take(MOST)
            .map(|(far, b)| (b, b.power * POWER * ((edge - far) / 3.).min(1.)))
            .filter(|(_, power)| *power > 0.)
            .collect();
    }

    unsafe fn uniforms(&self, program: u32) {
        let mut at = [[0f32; 4]; MOST];
        let mut dir = [[0f32; 3]; MOST];
        for (n, (b, power)) in self.list.iter().enumerate() {
            at[n] = [b.p.0, b.p.1, b.p.2, *power];
            dir[n] = [b.dir.0, b.dir.1, b.dir.2];
        }
        glUniform4fv(glGetUniformLocation(program, b"torchAt\0".as_ptr()), MOST as i32, at.as_ptr());
        glUniform3fv(glGetUniformLocation(program, b"torchDir\0".as_ptr()), MOST as i32, dir.as_ptr());
    }
    /// Hand the beams to a program that lights surfaces or haze with them.
    pub unsafe fn feed(&self, program: u32) {
        glUseProgram(program);
        surface::sampler(program, "torchMap", UNIT as i32);
        self.uniforms(program);
    }
    /// Tell the final picture pass where the camera is.
    /// `shelter` is 0 in the rain and 1 indoors, where the air is clearer.
    pub unsafe fn lens(&self, program: u32, camera: &hall::Camera, shelter: f32) {
        self.feed(program);
        let haze = 0.0046 - 0.0032 * shelter;
        glUniform3f(glGetUniformLocation(program, b"haze\0".as_ptr()), haze, 0., 0.);
        let (f, r, up) = (camera.forward, camera.right, camera.up());
        for (name, v) in [("eyeAt", camera.eye), ("eyeRight", r), ("eyeUp", up), ("eyeAhead", f)] {
            let key = CString::new(name).unwrap();
            glUniform3f(glGetUniformLocation(program, key.as_ptr().cast()), v.0, v.1, v.2);
        }
    }
}
impl Gpu {
    unsafe fn load(legacy: bool) -> Self {
        let program = compile(
            &include_str!("beams.vert").replace("// TORCH", include_str!("torch.glsl")),
            "#version 120\nvoid main(){}",
        );
        let still = Mesh::build(legacy, |b| {
            for s in level().w.iter().filter(|s| fixed(s)) {
                if s.kind == Kind::Rail {
                    bars(b, s);
                } else {
                    solid(b, s);
                }
            }
        });
        let mut fb = 0;
        glGenFramebuffers(1, &mut fb);
        glBindFramebuffer(FBO, fb);
        glDrawBuffer(0);
        glReadBuffer(0);
        glBindTexture(3553, MAP);
        // Compared by the hardware, which also blends four neighbouring answers.
        for (key, value) in [
            (10240, 9729),
            (10241, 9729),
            (10242, 33071),
            (10243, 33071),
            (0x884c, 0x884e),
            (0x884d, 0x0203),
        ] {
            glTexParameteri(3553, key, value);
        }
        glTexImage2D(3553, 0, 0x81a6, TILE * MOST as i32, TILE, 0, 6402, 5126, std::ptr::null());
        glFramebufferTexture2D(FBO, DEPTH, 3553, MAP, 0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "flashlight framebuffer");
        glBindFramebuffer(FBO, 0);
        Self { fb, program, still }
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe { glDeleteFramebuffers(1, &self.fb) }
    }
}

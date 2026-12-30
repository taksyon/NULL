//! The air between the towers, worked out once in small for each picture.
//!
//! Rain and smoke catch light on the whole way from the eye to whatever stands behind them:
//! light of the streets, of fourteen signs with their halos, and of the lightning. Every dot
//! of the picture would have to add all of that up, and that cost more than all windows of the city
//! together. But air is soft. So this paints it into a small picture first, in layers: the
//! light on the first 20 metres of the way, on the first 37, and so on up to 420, and then
//! the clouds. city.frag and heaven.frag look between two of its dots and two of its layers
//! (`airUpTo` in cityair.glsl), and nobody can tell.
use super::*;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glGetBooleanv(what: u32, to: *mut u8);
    fn glIsEnabled(what: u32) -> u8;
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
/// Texture unit and texture name.
const UNIT: u32 = slots::HALOS.unit;
const PICTURE: u32 = slots::HALOS.name;
const FBO: u32 = 0x8d40;
/// Size of one layer, and how many there are. cityair.glsl counts on the same numbers.
const WIDE: i32 = 256;
const TALL: i32 = 144;
const LAYERS: i32 = 8;

/// The two texts of the program, also for loading.rs, which orders them early.
pub(super) fn text() -> (String, String) {
    let vertex = "#version 120\nvarying vec4 way;varying float layer;\
         void main(){vec3 q=gl_Vertex.xyz;gl_Position=vec4(q.x*2.-1.,(q.y+q.z)*.25-1.,0.,1.);\
         layer=q.z;way=gl_ModelViewProjectionMatrixInverse*vec4(q.xy*2.-1.,1.,1.);}";
    (vertex.into(), lit(include_str!("halos.frag")))
}

pub(super) struct Halos {
    program: u32,
    sheet: u32,
}
impl Halos {
    pub unsafe fn load(glow: &cityglow::Glow) -> Self {
        let (vertex, fragment) = text();
        let program = compile(&vertex, &fragment);
        glow.tell(program);
        surface::sampler(program, "wear", 1);
        glUseProgram(0);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, PICTURE);
        glTexImage2D(3553, 0, 0x881a, WIDE, TALL * LAYERS, 0, 6408, 0x1406, std::ptr::null());
        for (key, value) in [(10241, 9729), (10240, 9729), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
        glActiveTexture(33984);
        let mut sheet = 0;
        glGenFramebuffers(1, &mut sheet);
        let before = number(0x8ca6);
        glBindFramebuffer(FBO, sheet);
        glFramebufferTexture2D(FBO, 0x8ce0, 3553, PICTURE, 0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "the picture of the halos");
        glBindFramebuffer(FBO, before as u32);
        Self { program, sheet }
    }
    /// Tell a program that uses `airUpTo` where to look.
    pub unsafe fn tell(program: u32) {
        surface::sampler(program, "airlight", UNIT as i32);
    }
    /// Paint it for this camera, and tell the program `user` about it. The matrices have to be
    /// set already. `part`: how much of each side to use. For puddles half is enough.
    pub unsafe fn paint(&self, clock: f32, camera: &hall::Camera, part: f32, user: u32) {
        let (before, mut window, mut paint) = (number(0x8ca6), [0i32; 4], [0u8; 4]);
        glGetIntegerv(0x0ba2, window.as_mut_ptr());
        glGetBooleanv(0x0c23, paint.as_mut_ptr());
        // Depth, blending and cutting off would all be in the way.
        let on = [2929u32, 3042, 3089].map(|what| (what, glIsEnabled(what) != 0));
        on.iter().for_each(|(what, _)| glDisable(*what));
        glColorMask(1, 1, 1, 1);
        glBindFramebuffer(FBO, self.sheet);
        glViewport(0, 0, (WIDE as f32 * part) as i32, ((TALL * LAYERS) as f32 * part) as i32);
        glUseProgram(self.program);
        let find = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        let (e, f) = (camera.eye, camera.forward);
        glUniform3f(find(b"eye\0"), e.0, e.1, e.2);
        glUniform3f(find(b"ahead\0"), f.0, f.1, f.2);
        glUniform3f(find(b"weather\0"), clock, 0., 0.);
        glBegin(7);
        for i in 0..LAYERS {
            quad(V(0., 0., i as f32), X, Y);
        }
        glEnd();
        glBindFramebuffer(FBO, before as u32);
        glViewport(window[0], window[1], window[2], window[3]);
        glColorMask(paint[0], paint[1], paint[2], paint[3]);
        on.iter().filter(|(_, on)| *on).for_each(|(what, _)| glEnable(*what));
        glUseProgram(user);
        Self::frame(user, part);
    }
    /// Tell a program that is in use where in the target its picture lies.
    pub unsafe fn frame(program: u32, part: f32) {
        let mut window = [0i32; 4];
        glGetIntegerv(0x0ba2, window.as_mut_ptr());
        let [x, y, w, h] = window.map(|x| x as f32);
        glUniform4f(glGetUniformLocation(program, b"window\0".as_ptr()), x, y, 1. / w.max(1.), 1. / h.max(1.));
        glUniform1f(glGetUniformLocation(program, b"airPart\0".as_ptr()), part);
    }
}
unsafe fn number(what: u32) -> i32 {
    let mut n = 0;
    glGetIntegerv(what, &mut n);
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The shader finds the layers with a logarithm.
    #[test]
    fn layers_of_air_are_where_the_shaders_look_for_them() {
        let (air, paint) = (include_str!("cityair.glsl"), include_str!("halos.frag"));
        assert!(air.contains("log2(max(far,1.)*.05)*1.1363636,0.,5."), "the way back has changed");
        assert!(paint.contains("20.*exp2(layer*.88)"), "the way there has changed");
        for i in 0..6 {
            let far = 20. * 2f32.powf(i as f32 * 0.88);
            let k = (far * 0.05).log2() * 1.1363636;
            assert!((k - i as f32).abs() < 1e-3, "layer {i} lies at {k}");
        }
        assert!(air.contains(&format!("vec2(.5/{WIDE}.,.5/{TALL}.)")) && air.contains(&format!("/{LAYERS}.")));
        assert_eq!(LAYERS, 8, "the program of the small picture divides by eight");
    }
}

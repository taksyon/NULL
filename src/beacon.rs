//! The status lights on guards and machines: the soft halo around a small, bright lamp.
//!
//! A guard in black stands in a dark street, and what one sees first is a red point. The lamp
//! itself is part of the mesh and hardly larger than a thumbnail (actor.frag, `part`).
//! From twenty metres that is less than a pixel, but every lens and every eye spreads
//! strong light a little. This file adds that spread on top of the finished world, and the
//! glare of flashlights, which blind whoever looks into them.
use super::*;

/// One lamp: where it is, the way it shines, its colour and how strongly it is on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Light {
    pub at: V,
    pub out: V,
    pub color: u32,
    pub on: f32,
}

/// A square around each lamp, and in it the light, which is strong in the middle, falls off
/// steeply and then fades slowly, as light spreads in an eye. No edge may show, so the last
/// fifth goes down to nothing.
const VERTEX: &str = "#version 120
varying vec2 at;
varying vec3 light;
void main(){
    at=gl_MultiTexCoord0.xy;
    light=gl_Color.rgb;
    gl_Position=ftransform();
}";
const FRAGMENT: &str = "#version 120
varying vec2 at;
varying vec3 light;
uniform vec3 plain;
void main(){
    float r=length(at);
    float a=exp(-10.4*r/(1.+.35*r))*smoothstep(1.,.8,r);
    if(plain.x>.5){
        // Nobody develops this picture afterwards (`developed` in sights.rs).
        vec3 c=light*pow(a,1.6);
        gl_FragColor=vec4(pow(c/(1.+.55*c),vec3(1./2.2))*.7,0.);
    }else gl_FragColor=vec4(light*a,0.);
}";

/// A flashlight that is on: where its glass is, the way it shines and how strongly it is on.
pub(super) struct Glare {
    pub at: V,
    pub out: V,
    pub on: f32,
}
/// White with a touch of blue, like all cheap lamps of that kind.
const WHITE: u32 = 0xe2f4ff;

/// The two circles of light around a flashlight, `far` metres away and seen along `to_eye`:
/// how large they are and how strong. From the side one sees the edge of the glass at most,
/// and from behind nothing.
fn glare(l: &Glare, to_eye: V, far: f32) -> [(f32, f32); 2] {
    let front = l.out.dot(to_eye).max(0.);
    let edge = (front * 5.).min(1.);
    // Glare arises in the eye, so close by it covers a part of the picture and not the whole
    // man behind the lamp: about ten degrees to each side.
    let wide = (0.25 + 1.1 * front.powi(6)) * (far / 6.).clamp(0.15, 1.);
    [((0.10 + 0.10 * front) * (far / 3.).clamp(0.4, 1.), l.on * edge * (0.35 + 3.2 * front.powi(4))), (wide, l.on * 0.55 * front.powi(3))]
}

/// How large the halo is, in metres, seen from `far` metres away. On the picture it hardly
/// shrinks with distance, because it comes from the lens and not from the lamp.
fn size(far: f32) -> f32 {
    0.07 + 0.020 * far.min(45.)
}

/// How strong it is, seen along `to_eye`. A dome shines sideways as well, but not backwards.
pub(super) fn strength(l: &Light, to_eye: V, far: f32) -> f32 {
    let side = (l.out.dot(to_eye) * 1.1 + 0.25).clamp(0., 1.);
    // Air full of rain swallows it at last.
    l.on * side * side * (0.34 + 0.05 * far.min(14.)) * (-far / 70.).exp()
}

/// The little program that draws them.
pub(super) struct Halos {
    program: u32,
    plain: i32,
}

impl Halos {
    pub unsafe fn load() -> Self {
        let program = compile(VERTEX, FRAGMENT);
        Self { program, plain: glGetUniformLocation(program, b"plain\0".as_ptr()) }
    }
    /// Draws all halos on top of the world and leaves blending off.
    pub unsafe fn draw(&self, lights: &[Light], torches: &[Glare], camera: &hall::Camera, plain: bool) {
        if lights.is_empty() && torches.is_empty() {
            return;
        }
        glUseProgram(self.program);
        glUniform3f(self.plain, plain as u8 as f32, 0., 0.);
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        glBegin(7);
        let up = camera.up();
        let spread = |at: V, r: f32, color: u32, s: f32| {
            let c = sights::developed(color, s, false);
            glColor4f(c.0, c.1, c.2, 1.);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                glTexCoord3f(x, y, 0.);
                vertex(at + camera.right * (r * x) + up * (r * y));
            }
        };
        for l in torches {
            let way = camera.eye - l.at;
            let far = way.len();
            if far < 0.05 || far > 90. || !camera.sees(l.at, 1.4) {
                continue;
            }
            for (r, s) in glare(l, way * (1. / far), closer::looks(far)) {
                if s > 0.004 {
                    spread(l.at + way * (0.05 / far).min(0.5), r, WHITE, s);
                }
            }
        }
        for l in lights {
            let way = camera.eye - l.at;
            let far = way.len();
            if far < 0.05 || far > 90. || !camera.sees(l.at, 0.5) {
                continue;
            }
            let s = strength(l, way * (1. / far), far);
            if s < 0.004 {
                continue;
            }
            // A step towards the eye, or the housing would cut through it.
            spread(l.at + way * (0.05 / far).min(0.5), size(closer::looks(far)), l.color, s);
        }
        glEnd();
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flashlight_blinds_from_the_front_and_not_from_behind() {
        let l = Glare { at: O, out: Z, on: 1. };
        let strongest = |to: V| glare(&l, to.unit(), 6.).map(|(_, s)| s).into_iter().fold(0., f32::max);
        assert!(strongest(Z) > 2. && strongest(V(1., 0., 0.4)) < 0.6);
        assert_eq!(strongest(V(0.3, 0., -1.)), 0., "seen through its owner");
    }

    /// A guard has to be readable as one from twenty metres in the dark, by the light alone.
    #[test]
    fn a_status_light_is_still_seen_from_twenty_metres() {
        let l = Light { at: O, out: Z, color: 0xff2a1c, on: 1. };
        let near = strength(&l, Z, 2.);
        let far = strength(&l, Z, 20.);
        assert!(far > near && far > 0.5, "{near} {far}");
        // In pixels of a picture 1440 high it stays a point with a halo around it.
        let pixels = size(20.) / 20. * 720.;
        assert!((10. ..30.).contains(&pixels), "{pixels}");
        assert_eq!(strength(&l, Z * -1., 5.), 0., "seen through its owner");
    }
}

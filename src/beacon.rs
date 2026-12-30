//! The status lights on guards and machines: the soft halo around a small, bright lamp.
//!
//! The lamp itself is part of the mesh and hardly larger than a thumbnail (actor.frag, `part`).
//! Every lens and every eye spreads strong light a little. This file adds that spread on top of
//! the finished world, and the glare of flashlights, which blind whoever looks into them.
//!
//! For a long time these lamps were made to be seen from everywhere, and a guard forty metres
//! off was two red eyes in the night. Nobody had to look for him. Now they are made for those
//! who stand next to him ([`presence`]): across a street he is a dark shape in the dark, and
//! what gives him away is his flashlight, his steps, and the light of the place behind him.
use super::*;

/// One lamp: where it is, the way it shines, its colour and how strongly it is on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Light {
    pub at: V,
    pub out: V,
    pub color: u32,
    pub on: f32,
    pub reach: Reach,
}

/// Whom a lamp is meant for, and so how soon it is lost in the dark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reach {
    /// On somebody's gear. How alarmed its owner is, 0 to 1: they turn it up to find each
    /// other, so from the middle distance the light also says that something is wrong.
    Worn(f32),
    /// On a camera or a sentry gun. It hangs there to be noticed, or it would deter nobody, and
    /// whoever plans a way has to be able to count them.
    Fixed,
}

/// Up to so many metres a lamp is as bright as it was made.
const NEAR: f32 = 6.;
/// Beyond that it falls to a third every so many metres: on somebody calm, and on somebody
/// alarmed. At 15 metres that leaves a hint of the one and a glow of the other.
const FADES: (f32, f32) = (2.9, 5.);
/// The same for a machine on a wall, and what is always left of its light.
const FIXED: (f32, f32) = (9., 0.3);

/// How much of a lamp's light is left for an eye `far` metres away, 0 to 1. The lens in the mask
/// brings the lamp closer, but only as far as the root of its power: a guard forty metres off
/// then has a light again, and it is still not what one finds him by.
pub(super) fn presence(reach: Reach, far: f32) -> f32 {
    let beyond = (far / closer::power().sqrt() - NEAR).max(0.);
    match reach {
        Reach::Worn(alarm) => (-beyond / (FADES.0 + (FADES.1 - FADES.0) * alarm)).exp(),
        Reach::Fixed => FIXED.1 + (1. - FIXED.1) * (-beyond / FIXED.0).exp(),
    }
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
    l.on * presence(l.reach, far) * side * side * (0.34 + 0.05 * far.min(14.)) * (-far / 70.).exp()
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
        for (n, l) in lights.iter().enumerate() {
            // Somebody next to a mirror was drawn twice, but has the lamp only once.
            if lights[..n].iter().any(|o| (o.at - l.at).len() < 0.002) {
                continue;
            }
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

    fn worn(alarm: f32) -> Light {
        Light { at: O, out: Z, color: 0xff2a1c, on: 1., reach: Reach::Worn(alarm) }
    }
    #[test]
    fn a_status_light_belongs_to_the_eyes_next_to_it() {
        let l = worn(0.);
        let near = strength(&l, Z, 5.);
        assert!(near > 0.5, "{near}");
        assert!(strength(&l, Z, 15.) < near * 0.12, "a beacon at fifteen metres");
        assert!(strength(&l, Z, 25.) < 0.004 && strength(&l, Z, 40.) < 0.004, "nobody has to look for him");
        assert_eq!(strength(&l, Z * -1., 5.), 0., "seen through its owner");
    }
    #[test]
    fn an_alarmed_guard_shines_farther_than_a_calm_one_but_not_across_the_street() {
        let (calm, alarmed) = (worn(0.), worn(1.));
        assert_eq!(strength(&calm, Z, 4.), strength(&alarmed, Z, 4.));
        assert!(strength(&alarmed, Z, 15.) > 2.5 * strength(&calm, Z, 15.));
        assert!(strength(&alarmed, Z, 40.) < 0.004);
    }
    #[test]
    fn the_lens_in_the_mask_shows_the_light_again_and_not_all_of_it() {
        closer::set(8.);
        let left = presence(Reach::Worn(0.), 40.);
        closer::set(1.);
        assert!((0.02..0.3).contains(&left), "{left}");
    }
    #[test]
    fn a_camera_is_still_found_from_across_the_lobby() {
        assert!(presence(Reach::Fixed, 30.) > 0.3);
    }
}

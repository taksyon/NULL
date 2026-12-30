//! A drop kill through the player's own eyes: on the way down everything but the victim
//! streaks past, and when the blade goes in, some blood gets into the eyes.
//!
//! The streaks grow with [`Game::seized`] and end within one picture, at the blow. That
//! sudden stop is half of what makes it feel heavy. The blood hangs at the very border of
//! the picture, no further in than [`BORDER`], where it hides nothing, and is blinked away
//! after two seconds (stains.rs, `Smear`).
//!
//! gore.glsl draws both as a part of lens.frag. LOW quality has no such pass. For that
//! there is a simple version at the end of this file, drawn over the finished picture.
use super::*;
extern "C" {
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
    fn glTexCoord2f(x: f32, y: f32);
}

/// How far blood reaches into the picture, as a part of its width and of its height.
const BORDER: f32 = 0.056;
/// How far things at the border of the picture streak, as a part of their distance from
/// the victim, and how much darker it gets there.
const STREAK: f32 = 0.17;
const DARKER: f32 = 0.22;
/// How much the view widens.
const GULP: f32 = 0.075;

/// Does the camera hang somewhere else than in the head of the player? Photographs of the
/// scene from outside show what happens, not what is in somebody's eyes.
fn apart(g: &Game, camera: &hall::Camera) -> bool {
    !g.third && (camera.eye - g.eye()).len() > 1.
}
/// How strongly the picture follows the fall, 0..1. Somebody who does not want their head
/// to be moved gets less of it.
fn rush(g: &Game) -> f32 {
    g.seized() * (0.35 + 0.65 * g.nodding.clamp(0., 1.))
}
/// The view opens a little on the way down, and snaps back at the blow.
pub(super) fn gulp(g: &Game) -> f32 {
    if g.third { 0. } else { GULP * g.seized() * g.nodding.clamp(0., 1.) }
}
/// How much blood is in the eyes, 0..1. Not in those of somebody who watches from behind.
fn blood(g: &Game, flashes: bool) -> f32 {
    if g.third || !splatter::shown() { 0. } else { g.smear.eyes(!flashes) }
}
/// Where in the picture the victim is, 0..1 from the lower left. Whoever is out of view
/// pulls from the side they are on.
fn toward(g: &Game, camera: &hall::Camera) -> (f32, f32) {
    let Some(who) = g.clasped() else { return (0.5, 0.5) };
    let to = g.guards[who].b.p + Y * 1.3 - camera.eye;
    let up = armor::cross(camera.right, camera.forward);
    let deep = to.dot(camera.forward).max(0.3);
    let place = |along: f32, half: f32| (0.5 + along / (deep * half * 2.)).clamp(0.2, 0.8);
    (place(to.dot(camera.right), camera.wide), place(to.dot(up), camera.tall))
}

/// Hand over this picture's numbers. `post` is the program of lens.frag, in use.
pub(super) unsafe fn tell(post: u32, g: &Game, camera: &hall::Camera, flashes: bool) {
    let at = |name: &'static [u8]| glGetUniformLocation(post, name.as_ptr());
    let away = apart(g, camera) as u8 as f32;
    let (much, (x, y)) = (rush(g) * (1. - away), toward(g, camera));
    // The light comes back all at once. For some eyes that would be a flash.
    let dark = if flashes { DARKER * much } else { 0. };
    glUniform4f(at(b"goreRush\0"), STREAK * much, x, y, dark);
    glUniform4f(at(b"goreEyes\0"), blood(g, flashes) * (1. - away), BORDER, g.smear.luck, g.smear.eyes);
}

// --- LOW quality ------------------------------------------------------------------

/// A corner of something flat: place on the display (its height is 720), colour, cover.
type Corner = ((f32, f32), u32, f32);
/// The border as triangles: a film on all four sides, and some drops.
fn border(width: f32, much: f32, luck: f32) -> Vec<Corner> {
    let (wide, high) = (width * BORDER, 720. * BORDER);
    let mut all: Vec<Corner> = Vec::new();
    let film = 0.36 * much;
    let outer = [(0., 0.), (width, 0.), (width, 720.), (0., 720.)];
    let inner = [(wide, high), (width - wide, high), (width - wide, 720. - high), (wide, 720. - high)];
    for k in 0..4 {
        let n = (k + 1) % 4;
        let [a, b, c, d] = [(outer[k], film), (outer[n], film), (inner[n], 0.), (inner[k], 0.)];
        all.extend([a, b, c, a, c, d].map(|(p, cover)| (p, 0x5a0414, cover)));
    }
    let r = |i: u32| chance((luck * 65535.) as u32 + i * 37);
    for i in 0..34 {
        // Along the border, starting in a corner.
        let side = i % 4;
        let upright = side < 2;
        let room = if upright { wide } else { high };
        let size = room * (0.10 + 0.30 * r(i * 7).powi(2));
        let deep = size * 0.4 + (room - size * 1.6) * r(i * 7 + 1).powi(2);
        let along = size + (if upright { 720. } else { width } - 2. * size) * r(i * 7 + 2);
        let mid = match side {
            0 => (deep, along),
            1 => (width - deep, along),
            2 => (along, deep),
            _ => (along, 720. - deep),
        };
        // None of them is round.
        let bent = |k: u32| 0.8 + 0.4 * r(i * 7 + 3 + k % 9);
        for (r, tint, cover, up) in [(size, 0x480210, 0.80, 0.), (size * 0.17, 0xe09aa4, 0.30, size * 0.38)] {
            let on = |k: u32| {
                let a = k as f32 * std::f32::consts::TAU / 9.;
                ((mid.0 - up * 0.8 + r * bent(k) * a.cos(), mid.1 - up + r * bent(k) * a.sin()), tint, cover * much)
            };
            for k in 0..9 {
                all.extend([((mid.0 - up * 0.8, mid.1 - up), tint, cover * much), on(k), on(k + 1)]);
            }
        }
    }
    all
}
/// Both effects without lens.frag, over the finished picture. `width` is that of the flat
/// overlay, 720 units high.
pub(super) unsafe fn plain(g: &Game, camera: &hall::Camera, window: (i32, i32), width: f32, flashes: bool) {
    if apart(g, camera) {
        return;
    }
    let much = rush(g);
    if much > 0.02 {
        nightmare::keep(window.0, window.1);
        glEnable(3553);
        let (x, y) = toward(g, camera);
        let mid = (x * width, (1. - y) * 720.);
        // The picture once more, a little larger each time, and clear in the middle.
        for k in 1..=4 {
            let (size, cover) = (1. + STREAK * much * 0.24 * k as f32, 0.62 / k as f32 * much.sqrt());
            let point = |turn: usize, out: f32, cover: f32| {
                let a = turn as f32 * std::f32::consts::TAU / 24.;
                let p = (mid.0 + out * a.cos(), mid.1 + out * a.sin());
                let look = |p: f32, mid: f32| mid + (p - mid) / size;
                color(0xffffff, cover);
                glTexCoord2f(look(p.0, mid.0) / width, 1. - look(p.1, mid.1) / 720.);
                vertex(V(p.0, p.1, 0.));
            };
            glBegin(7);
            for turn in 0..24 {
                for (near, a, far, b) in [(230., 0., 560., 1.), (560., 1., 1700., 1.)] {
                    point(turn, near, a * cover);
                    point(turn + 1, near, a * cover);
                    point(turn + 1, far, b * cover);
                    point(turn, far, b * cover);
                }
            }
            glEnd();
        }
        glDisable(3553);
    }
    let red = blood(g, flashes);
    if red > 0. {
        glBegin(4);
        for (p, tint, cover) in border(width, red, g.smear.luck) {
            color(tint, cover);
            vertex(V(p.0, p.1, 0.));
        }
        glEnd();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stains::Smear;
    /// The inner 88 percent of the picture belong to the player. lens.frag gets the same
    /// number and has to stop there.
    #[test]
    fn blood_in_the_eyes_stays_at_the_border() {
        assert!(BORDER <= 0.06);
        for width in [960., 1152., 1280., 1720.] {
            for n in 0..40 {
                let all = border(width, 1., n as f32 / 40.);
                assert!(all.len() > 500);
                for ((x, y), ..) in all {
                    let (dx, dy) = (x.min(width - x) / width, y.min(720. - y) / 720.);
                    assert!(dx.min(dy) <= 0.0601, "{width}: {x} {y}");
                }
            }
        }
        let code = include_str!("gore.glsl");
        let (_, eyes) = code.split_once("vec3 goreInEyes(vec3 rgb){").unwrap();
        // The first thing it does with a place farther in is to leave it alone.
        let (first, _) = eyes.split_once("if(most<=0.)return rgb;").expect("no early way out");
        assert!(!first.contains("rgb=") && !first.contains("gl_FragColor"));
        // And nobody else is told about blood in the eyes.
        assert!(include_str!("lens.frag").matches("goreInEyes").count() == 1);
    }
    #[test]
    fn it_comes_with_the_blow_and_is_gone_after_three_seconds() {
        let at = |eyes: f32, calm: bool| Smear { eyes, ..Smear::default() }.eyes(calm);
        assert!(at(0.03, false) == 1. && at(0.9, false) > 0.9 && at(3., false) == 0.);
        // Nothing sudden for whoever asked for that.
        let steps = (0..400).map(|k| (at(k as f32 / 60., true) - at((k + 1) as f32 / 60., true)).abs());
        assert!(steps.fold(0., f32::max) < 0.2);
        assert!(at(0.2, true) == 1.);
        assert!(Smear::default().eyes(false) == 0. && Smear::default().blade() == 0.);
    }
}

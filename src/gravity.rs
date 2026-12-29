//! Impulse, as the whole screen sees it: a ball of bent space gathers in front of
//! the palm, tears loose, flies along the aim and bends the light of everything
//! behind it, as a very heavy star would.
//!
//! This file decides where that ball is, how strongly it bends and what else goes on
//! at that moment. gravity.glsl draws it. Everything follows from the age of the wave
//! in shock.rs, so the picture never needs a memory of its own.
use super::*;
use shock::{Blow, Wave};
extern "C" {
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}

/// Seconds in which space gathers in front of the palm.
const GATHER: f32 = 0.08;
/// Metres per second of the ball once it is loose.
const SPEED: f32 = 25.;
/// It dissolves after this many metres, if no wall was in the way.
const REACH: f32 = 9.;
/// How long a pulled ball takes to come back into the palm.
const RETURN: f32 = 0.32;

/// 0 before `from`, 1 after `to`, and a soft way in between.
fn soft(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// One moment of the whole event.
#[derive(Clone, Copy, Debug, Default)]
struct Well {
    /// Middle of the ball in the world.
    at: V,
    /// Metres from the middle to the bright ring, the Einstein radius: whatever is
    /// right behind the ball looks smeared out into a ring of this size.
    radius: f32,
    /// How much of that is black, 0..1.
    core: f32,
    /// Light of the ring.
    ring: f32,
    /// Above 0 the picture is drawn in towards the ball, below 0 it is pushed out.
    suck: f32,
    /// How far the lines on the ground have come, in metres, and their light.
    front: f32,
    grid: f32,
    /// Late copies of the picture.
    ghosts: f32,
    /// How dark and red the edges of the picture are.
    dim: f32,
}

/// `palm` is where the hand is now, `free` how far the ball can fly.
fn well(w: &Wave, palm: V, free: f32) -> Well {
    let a = w.age;
    // What is left at the end shivers a little and comes to rest.
    let shiver = |from: f32| if a > from { 0.05 * (-(a - from) * 6.5).exp() * ((a - from) * 36.).sin() } else { 0. };
    if w.kind == Blow::Pull {
        let far = free.min(7.5);
        let t = ((a - 0.06) / RETURN).clamp(0., 1.);
        let near = t.powf(1.5);
        let closed = 0.06 + RETURN;
        let open = soft(0., 0.07, a) * (1. - soft(closed, closed + 0.10, a));
        return Well {
            at: (w.p + w.d * far).mix(palm, near),
            radius: (1.25 * (1. - near) + 0.12 * near) * open,
            core: 0.62 + 0.30 * near,
            ring: 0.7 + 1.3 * soft(closed - 0.05, closed + 0.03, a),
            suck: 0.34 * soft(0.02, closed, a) * (1. - soft(closed, closed + 0.09, a)) - shiver(closed + 0.06),
            front: 10. * (1. - t),
            grid: soft(0., 0.08, a) * (1. - soft(closed - 0.02, closed + 0.18, a)),
            ghosts: 0.7 * soft(0.05, 0.2, a) * (1. - soft(closed, closed + 0.12, a)),
            dim: soft(0., 0.2, a) * (1. - soft(closed, closed + 0.22, a)),
        };
    }
    let gather = soft(0., GATHER, a);
    let loose = (a - GATHER).max(0.);
    let way = (loose * SPEED).min(free).min(REACH);
    // Against a wall it bursts: wider, then gone. In the open it just thins out.
    let stop = GATHER + free.min(REACH) / SPEED;
    let burst = soft(stop, stop + 0.24, a);
    let grown = 1. - (1. - (loose / 0.24).min(1.)).powi(2);
    // It leaves the palm and finds the line of the aim within two metres.
    let line = w.p + w.d * way;
    let from = palm + w.d * way;
    Well {
        at: from.mix(line, soft(0., 2., way)),
        radius: (0.12 * gather + 0.78 * grown) * (1. + 0.5 * burst) * (1. - burst * burst),
        core: (0.84 - 0.50 * soft(0., 0.10, loose)) * (1. - burst),
        ring: gather * (1.5 - 0.7 * soft(0., 0.12, loose)) * (1. - burst),
        suck: 0.42 * gather * (1. - soft(0., 0.05, loose))
            - 0.16 * soft(0., 0.05, loose) * (1. - soft(0.04, 0.2, loose))
            - shiver(GATHER + 0.16),
        front: loose * 19.,
        grid: gather * (1. - soft(0.30, 0.62, loose)),
        ghosts: 0.8 * soft(0., 0.06, loose) * (1. - soft(0.18, 0.50, loose)),
        dim: gather * (1. - soft(0.02, 0.22, loose)),
    }
}

/// Hand over this frame's numbers. `post` is the program of lens.frag, in use.
/// `calm` means: no flicker, please.
pub(super) unsafe fn tell(post: u32, g: &Game, camera: &hall::Camera, calm: bool) {
    let at = |name: &'static [u8]| glGetUniformLocation(post, name.as_ptr());
    let (far, force) = g.ripple();
    glUniform2f(at(b"ripple\0"), far, force);
    let bent = g.waves.iter().filter(|w| matches!(w.kind, Blow::Push | Blow::Pull)).min_by(|a, b| a.age.total_cmp(&b.age));
    let Some(w) = bent.filter(|w| (w.p - camera.eye).len() < 30.) else {
        glUniform4f(at(b"wellTime\0"), -1., 0., 0., 0.);
        return;
    };
    let up = armor::cross(camera.right, camera.forward);
    let palm = g.eye() + camera.forward * 0.78 - camera.right * 0.17 - up * 0.10;
    let free = g.w.iter().filter(|b| !b.kind.clear()).map(|b| b.ray(w.p, w.d)).fold(REACH + 1., f32::min);
    let s = well(w, palm, (free - 0.35).max(0.3));
    // Where that is in the picture. Heights count from 0 to 1.
    let to = s.at - camera.eye;
    let deep = to.dot(camera.forward);
    let safe = deep.max(0.25);
    let size = s.radius / (safe * camera.tall * 2.) * soft(0.1, 0.4, deep);
    // However close it is, it never fills the picture.
    let size = size / (1. + (size / 0.42).powi(3)).cbrt();
    glUniform4f(at(b"wellAt\0"), to.dot(camera.right) / (safe * camera.wide * 2.), to.dot(up) / (safe * camera.tall * 2.), deep, size);
    glUniform4f(at(b"wellForce\0"), s.core, s.ring, s.suck, s.dim);
    glUniform4f(at(b"wellWake\0"), s.front, s.grid, s.ghosts, s.radius);
    glUniform4f(at(b"wellTime\0"), w.age, if calm { 0. } else { 1. }, 0., 0.);
    glUniform3f(at(b"wellFrom\0"), w.p.0, w.p.1, w.p.2);
    glUniform3f(at(b"wellHere\0"), s.at.0, s.at.1, s.at.2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(kind: Blow, age: f32, free: f32) -> Well {
        well(&Wave { p: O, d: Z, kind, age }, V(-0.2, -0.1, 0.8), free)
    }
    #[test]
    fn a_push_leaves_and_a_pull_arrives() {
        assert!(at(Blow::Push, 0.07, 20.).at.2 < 1.);
        assert!(at(Blow::Push, 0.3, 20.).at.2 > 5.);
        assert!(at(Blow::Push, 0.4, 3.).at.2 < 3.1, "walls stop it");
        assert!(at(Blow::Pull, 0.05, 20.).at.2 > 7.);
        assert!(at(Blow::Pull, 0.39, 20.).at.2 < 1.);
    }
    #[test]
    fn nothing_jumps_and_everything_ends() {
        for kind in [Blow::Push, Blow::Pull] {
            for free in [0.3, 2., 20.] {
                for i in 0..900 {
                    let (a, b) = (at(kind, i as f32 * 0.001, free), at(kind, (i + 1) as f32 * 0.001, free));
                    assert!((a.radius - b.radius).abs() < 0.05 && (a.suck - b.suck).abs() < 0.05, "{kind:?} {free} {i}");
                }
                let end = at(kind, shock::PUSH, free);
                assert!(end.radius < 0.001 && end.grid + end.ghosts + end.dim < 0.001 && end.suck.abs() < 0.002);
            }
        }
    }
}

//! The faint light on things that Ghostwire could take from here. glimmer.rs decides
//! which ones and how strongly, this file only draws it.
//!
//! It is light added on top of the finished world: no hard edge anywhere, always
//! behind whatever stands in front of it, and small enough to leave a dark room dark.
use super::*;
use crate::glimmer::{Catch, Gleam};

/// Strength at a share of the radius, from the middle outwards. Around a lens there is
/// already a ring of light, so the halo begins there and fades out from it, fast at
/// first and then slowly, like light in damp air. Nowhere may an edge show.
const AROUND_A_LENS: [(f32, f32); 11] = [
    (0., 0.08), (0.20, 0.20), (0.27, 0.70), (0.32, 1.), (0.37, 0.72), (0.43, 0.46), (0.51, 0.26), (0.61, 0.125), (0.72, 0.05), (0.85, 0.013), (1., 0.),
];
/// Around something wider: strongest near its outline, and without any visible ring.
const AROUND_A_BOX: [(f32, f32); 7] = [(0., 0.40), (0.30, 0.50), (0.50, 0.60), (0.62, 0.40), (0.76, 0.17), (0.88, 0.05), (1., 0.)];
/// A glow that lies on a surface.
const ON_A_BAR: [(f32, f32); 6] = [(0., 1.), (0.15, 0.80), (0.35, 0.42), (0.60, 0.14), (0.80, 0.04), (1., 0.)];

/// One breath in and out takes about three seconds, 0..1.
fn breath(g: &Game, i: usize) -> f32 {
    0.5 + 0.5 * (g.clock * 2.1 + i as f32 * 1.3).sin()
}

/// Cyan light on the edges of camera `i`.
pub(super) fn rim(g: &Game, i: usize) -> V {
    let c = g.glimmer.cams.get(i).copied().unwrap_or_default();
    // One that already works for the player shines quietly, whoever is looking.
    let ours = if g.cam_ours(i) { 0.35 } else { 0. };
    let strength = ours + c.on * (0.45 + 0.55 * c.aim) * g.glimmer.charge;
    V(0.055, 0.42, 0.48) * strength
}

/// The same on guard `i`, if that is a machine.
pub(super) fn edge(g: &Game, i: usize) -> V {
    let c = g.glimmer.others.iter().find(|o| matches!(o.0, Catch::Guard(k) if k == i)).map_or(Gleam::default(), |o| o.1);
    V(0.055, 0.42, 0.48) * (c.on * (0.35 + 0.65 * c.aim) * g.glimmer.charge)
}

/// A step towards the eye, so that the thing itself does not cut through its halo. In
/// the picture it stays exactly where it was.
fn nearer(camera: &hall::Camera, p: V, step: f32) -> V {
    p - (p - camera.eye).unit() * step
}

/// Draws all halos. Expects the world to be finished, and leaves blending off.
pub(super) unsafe fn draw(g: &Game, camera: &hall::Camera, plain: bool) {
    let gl = &g.glimmer;
    glUseProgram(0);
    glEnable(3042);
    glBlendFunc(1, 1);
    glDepthMask(0);
    glBegin(4);
    let up = camera.up();
    for (i, c) in gl.cams.iter().enumerate() {
        let Some(cam) = g.cams.get(i) else { continue };
        let ours = g.cam_ours(i);
        if c.on < 0.01 && !ours {
            continue;
        }
        let lens = sights::lens_of(cam);
        let far = (lens - camera.eye).len();
        if !camera.sees(lens, 0.6) {
            continue;
        }
        // Those that are ours shine steadily, wherever the player stands and whatever the
        // Flux. The others breathe.
        let strength = if ours {
            0.20 * sights::flutter(g, i) + 0.06 * c.on * c.aim
        } else {
            c.on * (0.13 + 0.08 * breath(g, i) + 0.17 * c.aim) * gl.charge
        };
        // From afar it would shrink to a dot, so it grows a little against that.
        // The modelled ones have a smaller ring around a smaller lens.
        let r = if actor::machines::ready() { 0.17 } else { 0.30 } * (far / 9.).max(1.).powf(0.55) * (1. + 0.12 * c.aim);
        // A hand's width towards the eye, or the housing would cut through it.
        halo(nearer(camera, lens, 0.12), camera.right * r, up * r, strength, plain, &AROUND_A_LENS);
    }
    for (what, c) in &gl.others {
        other(g, camera, *what, *c, plain);
    }
    glEnd();
    glDepthMask(1);
    glDisable(3042);
}

/// Locks, breakers and machines: the same idea, much fainter.
unsafe fn other(g: &Game, camera: &hall::Camera, what: Catch, c: Gleam, plain: bool) {
    let strength = c.on * (0.03 + 0.02 * breath(g, 0) + 0.07 * c.aim) * g.glimmer.charge;
    match what {
        Catch::Door(i) => {
            // On the bar of light that tells the lock (hall.rs), while it is shut.
            let Some(d) = g.doors.get(i).filter(|d| d.open < 0.05 && g.live(d.circuit)) else { return };
            let s = d.shut;
            let along = if s.h.0 > s.h.2 { X } else { Z };
            let mut out = V(1., 0., 1.) - along;
            if (camera.eye - s.p).dot(out) < 0. {
                out = out * -1.;
            }
            if let Some((lamp, _)) = looks::doorways::lamp(d, camera.eye) {
                // Those with a model have a small lamp above them instead.
                halo(lamp + out * 0.02, along * 0.42, Y * 0.30, strength * 1.8, plain, &ON_A_BAR);
                return;
            }
            let bar = s.p - Y * (s.h.1 * 0.13) + out * 0.07;
            halo(bar, along * (s.h.dot(along) * 1.05), Y * 0.46, strength * 1.8, plain, &ON_A_BAR);
        }
        Catch::Device(i) => {
            let Some(d) = level().devices.get(i) else { return };
            halo(nearer(camera, d.p, 0.16), camera.right * 0.62, camera.up() * 0.78, strength, plain, &AROUND_A_BOX);
        }
        Catch::Guard(i) => {
            // Machines. People in armour keep to themselves that they could be hacked.
            let Some(b) = g.guards.get(i).filter(|b| b.machine() && b.turned <= 0.) else { return };
            let mid = b.b.p + Y * b.size().1;
            let (wide, tall) = if b.role == Role::Drone { (0.62, 0.42) } else { (0.60, 0.95) };
            // The modelled ones shine along their edges (`edge`), where fog would hide them.
            let strength = if actor::machines::ready() { strength * 0.22 } else { strength };
            halo(nearer(camera, mid, 0.3), camera.right * wide, camera.up() * tall, strength, plain, &AROUND_A_BOX);
        }
        Catch::Cam(_) => {}
    }
}

/// A soft round light in the plane of `u` and `v`, made of rings of triangles.
unsafe fn halo(at: V, u: V, v: V, strength: f32, plain: bool, rings: &[(f32, f32)]) {
    const PIECES: i32 = 28;
    let point = |k: i32, r: f32| {
        let (s, c) = (k as f32 * std::f32::consts::TAU / PIECES as f32).sin_cos();
        at + u * (r * c) + v * (r * s)
    };
    let put = |k: i32, (r, a): (f32, f32)| {
        // Without post-processing faint light comes out brighter, and the rim would show.
        let a = if plain { a.powf(1.7) } else { a };
        let l = sights::developed(ICE, a * strength, plain);
        glColor4f(l.0, l.1, l.2, 1.);
        vertex(point(k, r));
    };
    for pair in rings.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        for k in 0..PIECES {
            for (k, ring) in [(k, a), (k, b), (k + 1, b), (k, a), (k + 1, b), (k + 1, a)] {
                put(k, ring);
            }
        }
    }
}

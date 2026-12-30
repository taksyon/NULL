//! Portrait shots of the grapple (grapple.rs, tether.rs) and of the lens in the mask
//! (optic.rs, oculus.rs).
use super::*;
use crate::grapple::Phase;

const FIRE: usize = keys::FIRE as usize;

fn look(s: &mut Scenery, at: V) {
    let v = (at - s.g.eye()).unit();
    (s.g.yaw, s.g.pitch) = (v.0.atan2(-v.2), v.1.asin());
}
/// Stand somewhere with the grapple loaded, look at a point, and fire. Then so many
/// seconds pass.
fn cast(s: &mut Scenery, from: V, at: V, seconds: f32) {
    s.g.b = body(from);
    s.g.round = HOOK;
    s.hold(&[], 0.6);
    look(s, at);
    s.hold(&[FIRE], 1. / 120.);
    s.g.attack(false);
    s.hold(&[], seconds);
}
/// At the wall of the lobby, from this far away.
fn close(s: &mut Scenery, far: f32) {
    let (from, d) = (V(-8., FLOOR[0], -48.), V(0.69, 0., -0.72).unit());
    let to = from + d * (wall(&s.g.w, from + Y * 1.5, d) - far);
    cast(s, to, from + d * 60. + Y * 1.5, 0.);
}
/// Until the line is in this phase, and a little longer.
fn until(s: &mut Scenery, phase: Phase, more: f32) {
    for _ in 0..400 {
        if s.g.grapple.phase == phase {
            break;
        }
        s.hold(&[], 1. / 120.);
    }
    s.hold(&[], more);
}

/// Somewhere in the street with the front of a house and its roof edge ahead.
const STREET: V = V(0., 0.02, 8.);
const HIGH: V = V(-8.66, 10.96, 3.);

pub(super) fn all() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    vec![
        shot("grapple-ready", |s| {
            s.g.round = HOOK;
            s.hold(&[], 1.2);
        }),
        shot("grapple-flight", |s| cast(s, STREET, HIGH, 0.10)),
        shot("grapple-bite", |s| {
            cast(s, STREET, HIGH, 0.);
            until(s, Phase::Pull, 0.02);
        }),
        shot("grapple-pull", |s| {
            cast(s, STREET, HIGH, 0.);
            until(s, Phase::Pull, 0.35);
        }),
        shot("grapple-pull-third", |s| {
            s.g.third = true;
            s.hold(&[], 0.8);
            cast(s, STREET, HIGH, 0.);
            until(s, Phase::Pull, 0.35);
        }),
        shot("grapple-guard", |s| {
            s.guard(9.);
            s.g.guards[1].wait = 99.;
            s.g.round = HOOK;
            s.hold(&[], 0.5);
            let p = s.g.guards[1].b.p + Y * 1.2;
            look(s, p);
            s.g.attack(false);
            until(s, Phase::Fetch, 0.25);
        }),
        // The claw from close up: in the wall, on its way, and under a ceiling.
        shot("grapple-claw", |s| {
            close(s, 2.6);
            until(s, Phase::Pull, 0.12);
        }),
        shot("grapple-claw-flight", |s| {
            close(s, 6.);
            s.hold(&[], 0.034);
        }),
        shot("grapple-mark", |s| {
            close(s, 2.6);
            until(s, Phase::Idle, 0.4);
            let at = s.g.grapple.marks[0].0;
            look(s, at);
        }),
        shot("grapple-hang", |s| {
            cast(s, STREET, V(1.5, 9., 4.), 0.);
            until(s, Phase::Hang, 0.8);
        }),
        Shot { name: "grapple-side", camera: Some(from(60., 3.2, 1.6, 1.2)), fov: 60., play: |s| {
            cast(s, STREET, HIGH, 0.);
            until(s, Phase::Pull, 0.3);
        } },
        shot("grapple-back", |s| {
            cast(s, STREET, HIGH, 0.);
            until(s, Phase::Pull, 0.1);
            s.g.key(44);
            s.hold(&[], 0.14);
        }),
    ]
}

/// Look at a point through the lens in the mask, at this step of the wheel.
fn closer(s: &mut Scenery, from: V, at: V, step: i32) {
    s.g.b = body(from);
    s.hold(&[], 0.8);
    look(s, at);
    s.g.key(8);
    s.hold(&[8], 1. / 60.);
    (0..step).for_each(|_| s.g.wheel(1));
    s.hold(&[8], 0.9);
}
/// The southern end of the street, from where the light in the gate is forty metres away.
const SOUTH: V = V(0., 0.02, 19.);
/// Somebody stands so far down the street.
fn far_off(s: &mut Scenery, metres: f32) -> V {
    let p = SOUTH - Z * metres;
    s.g.guards[1].b = body(p);
    s.g.guards[1].home = p;
    s.g.guards[1].face = V(0.5, 0., 1.).unit();
    s.g.guards[1].wait = 99.;
    p + Y * 1.45
}
pub(super) fn lenses() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    vec![
        shot("zoom-none", |s| {
            let at = far_off(s, 40.);
            closer(s, SOUTH, at, 0);
        }),
        shot("zoom-2", |s| {
            let at = far_off(s, 40.);
            closer(s, SOUTH, at, 1);
        }),
        shot("zoom-guard", |s| {
            let at = far_off(s, 40.);
            closer(s, SOUTH, at, 5);
        }),
        shot("zoom-most", |s| {
            let at = far_off(s, 40.);
            closer(s, SOUTH, at, 9);
        }),
        shot("zoom-city", |s| closer(s, HIGH + Y * 0.06, HIGH + V(-0.94, 0.10, -0.34) * 40., 2)),
        shot("zoom-in", |s| {
            let at = far_off(s, 40.);
            closer(s, SOUTH, at, 0);
            s.g.wheel(1);
            s.hold(&[8], 1. / 120.);
        }),
        shot("zoom-out", |s| {
            let at = far_off(s, 40.);
            closer(s, SOUTH, at, 5);
            s.hold(&[], 1. / 120.);
        }),
    ]
}

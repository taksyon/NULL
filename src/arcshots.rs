//! Portrait shots of the electric arc (arc.rs, arclight.rs).
use super::*;

const FIRE: usize = keys::FIRE as usize;

/// Choose the arc and hold the trigger for a while.
fn burn(s: &mut Scenery, seconds: f32) {
    s.g.round = ARC;
    s.hold(&[], 0.5);
    s.hold(&[FIRE], seconds);
}
/// Look at a point.
fn look(s: &mut Scenery, at: V) {
    let v = (at - s.g.eye()).unit();
    (s.g.yaw, s.g.pitch) = (v.0.atan2(-v.2), v.1.asin());
}
/// At a guard some way ahead, who has turned around.
fn person(s: &mut Scenery, ahead: f32, seconds: f32) {
    s.guard(ahead);
    s.g.round = ARC;
    s.g.guards[1].wait = 99.;
    let p = s.g.guards[1].b.p + Y * 1.15;
    s.hold(&[], 0.5);
    look(s, p);
    let f = s.g.dir().flat().unit();
    let g = &mut s.g.guards[1];
    (g.b.p, g.face) = (p - Y * 1.15, f * -1.);
    s.hold(&[FIRE], seconds);
}
/// In the lobby, this far from the wall ahead.
fn wall_ahead(s: &mut Scenery, far: f32, yaw: f32, pitch: f32) {
    let from = V(-8., FLOOR[0], -48.);
    s.g.b.p = from;
    s.g.yaw = yaw;
    s.g.pitch = 0.;
    let d = s.g.dir();
    let free = wall(&s.g.w, s.g.eye(), d);
    s.g.b.p = from + d * (free - far);
    s.g.pitch = pitch;
    burn(s, 0.7);
}
/// In front of a door for staff, `off` metres away from its middle.
fn door(s: &mut Scenery, far: f32, seconds: f32) {
    let k = s.g.doors.iter().position(|d| d.lock == Lock::Staff).unwrap_or(0);
    let b = s.g.w[s.g.doors[k].block];
    let across = if b.h.0 < b.h.2 { X } else { Z };
    // On the side with more room.
    let room = |d: V| wall(&s.g.w, b.p + d * 0.4, d);
    let out = if room(across) > room(across * -1.) { across } else { across * -1. };
    let side = if across == X { Z } else { X };
    s.g.b.p = b.p + out * far + side * 0.3 - Y * (b.h.1 - 0.02);
    look(s, b.p + side * (b.h.dot(side) * 0.55) - Y * 0.1);
    burn(s, seconds);
}
/// At the edge of the pool in the undercity, with somebody standing in it.
fn water(s: &mut Scenery) {
    let (low, high) = level().pools[1];
    let mid = low.mix(high, 0.5);
    s.g.guards[1].b.p = V(mid.0 + 0.9, low.1, mid.2 - 1.6);
    s.g.guards[1].face = Z;
    s.g.guards[1].wait = 99.;
    s.g.b.p = V(mid.0, UNDER, high.2 + 1.1);
    look(s, V(mid.0 - 0.3, high.1, mid.2 + 0.6));
    burn(s, 0.6);
}

/// At a camera, from below.
fn camera(s: &mut Scenery, seconds: f32) {
    let p = s.g.cams[1].p;
    let spots = (0..48).map(|k| {
        let (sin, cos) = (k as f32 * 0.42).sin_cos();
        p + V(cos, 0., sin) * 3. - Y * 1.2
    });
    let spot = spots.into_iter().find(|&q| clear(&s.g.w, q, p) && below(&s.g.w, q, 3.) < 2.9).unwrap_or(p);
    s.g.b.p = spot - Y * (below(&s.g.w, spot, 4.) - 0.02);
    s.hold(&[], 0.1);
    let at = s.g.cams[1].p;
    look(s, at);
    burn(s, seconds);
}
/// At a pane of glass: it spreads out and gets no further.
fn glass(s: &mut Scenery) {
    let from = V(-8., FLOOR[0], -48.);
    s.g.b.p = from;
    s.g.yaw = 0.76;
    s.g.pitch = 0.;
    let f = s.g.dir();
    s.g.b.p = from + f * (wall(&s.g.w, s.g.eye(), f) - 4.);
    let mid = s.g.b.p + f * 1.8 + Y * 1.5;
    s.g.w.push(Block { p: mid, h: V(0.9, 1.5, 0.04), kind: Kind::Glass });
    look(s, mid + Y * 0.1);
    burn(s, 0.6);
}

pub(super) fn all() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    let from = |around, distance, height, target| Some(From { around, distance, height, target });
    let side = |name, camera, play| Shot { name, camera, fov: 50., play };
    vec![
        shot("arc-guard", |s| person(s, 4.5, 0.62)),
        // The same without the arc, to compare: chosen but not used, and with a spike loaded.
        shot("arc-idle", |s| {
            person(s, 4.5, 0.);
            s.hold(&[], 0.62)
        }),
        shot("arc-none", |s| {
            person(s, 4.5, 0.);
            s.g.round = 0;
            s.hold(&[], 0.62)
        }),
        shot("arc-guard-close", |s| person(s, 1.7, 0.62)),
        shot("arc-guard-far", |s| person(s, 11.5, 0.62)),
        shot("arc-guard-calm", |s| person(s, 4.5, 0.62)),
        shot("arc-worker", |s| {
            s.g.guards[1].look = Look::Worker(1);
            person(s, 2.1, 0.62)
        }),
        shot("arc-camera", |s| camera(s, 0.55)),
        shot("arc-camera-dead", |s| camera(s, 0.80)),
        shot("arc-glass", glass),
        shot("arc-film", |s| person(s, 4.5, 0.05)),
        // Going down in it, and what is left when it stops.
        shot("arc-fall", |s| person(s, 3., 1.1)),
        shot("arc-let-go", |s| {
            wall_ahead(s, 1.6, 0.76, -0.05);
            s.hold(&[], 0.02)
        }),
        shot("arc-wall-near", |s| wall_ahead(s, 1.5, 0.76, 0.)),
        shot("arc-wall-far", |s| wall_ahead(s, 9., 0.9, 0.05)),
        shot("arc-water", water),
        // The pool after a SHOCK round or when the arc is gone: live by itself.
        shot("arc-water-after", |s| {
            water(s);
            s.hold(&[], 0.9)
        }),
        // Turning quickly: the arc bends, but does not become a whip.
        shot("arc-turn", |s| {
            person(s, 4.5, 0.3);
            for _ in 0..24 {
                s.g.yaw += 0.03;
                s.hold(&[FIRE], 1. / 120.);
            }
        }),
        // The strongest men last longer.
        shot("arc-enforcer", |s| {
            s.g.guards[1].look = Look::Enforcer;
            s.g.guards[1].role = Role::Enforcer;
            person(s, 3., 0.62)
        }),
        shot("arc-lock", |s| door(s, 1.9, 0.8)),
        shot("arc-lock-open", |s| door(s, 1.9, 1.06)),
        shot("arc-air", |s| {
            s.g.pitch = 0.5;
            burn(s, 0.6)
        }),
        shot("arc-pair", |s| {
            let mut other = s.g.guards[1].clone();
            let (f, r) = (s.g.dir().flat().unit(), s.g.right());
            (other.b.p, other.face, other.wait) = (s.g.b.p + f * 5.2 + r * 1.7, f * -1., 99.);
            s.g.guards.push(other);
            person(s, 4.5, 0.62)
        }),
        side("arc-third", from(155., 3.4, 1.9, 1.25), |s| person(s, 4.5, 0.62)),
        side("arc-side", from(38., 5.4, 1.7, 1.2), |s| person(s, 3.6, 0.62)),
        Shot { name: "arc-behind", camera: None, fov: 74., play: |s| {
            s.g.third = true;
            person(s, 5., 0.62)
        } },
    ]
}

//! What the line of the grapple does to the left arm: it points at the claw, gives way when
//! the line snaps tight, and trembles under the motor. For the arms in front of the camera
//! and for the whole body alike. grapple.rs says how much of it (`Grapple::arm`).
use super::*;
use crate::grapple::Phase;

/// The farthest the arm turns away from where the eyes look, in radians.
const WIDEST: f32 = 1.05;

/// The jerk along the line right after the bite, 0..1, and gone within a third of a second.
fn jerk(g: &Game) -> f32 {
    let l = &g.grapple;
    if matches!(l.phase, Phase::Pull | Phase::Hang | Phase::Fetch) { (l.taut / 0.025).min(1.) * (-l.taut * 9.).exp() } else { 0. }
}

/// The left arm in the first person, which hangs on the eyes as `left`.
pub(super) fn arm(g: &Game, left: Frame, eye: V) -> Frame {
    let l = &g.grapple;
    let w = smooth(l.arm);
    if w <= 0.001 {
        return left;
    }
    let ahead = left.turn.rotate(Z);
    // Around the shoulder.
    let hinge = eye + left.turn.rotate(V(0.17, -0.20, 0.));
    let way = (l.hold() - hinge).unit();
    let off = ahead.dot(way).clamp(-1., 1.).acos();
    // Only most of the way: the arm follows the line, it is not a needle.
    let share = 0.8 * w * (WIDEST / off.max(WIDEST));
    let led = if l.out() { Quat::NONE.mix(Quat::arc(ahead, way), share) } else { Quat::NONE };
    let shake = l.load * (l.speed / 12.).min(1.) * w;
    let t = g.poise.clock * std::f32::consts::TAU;
    let hum = V((t * 19.3).sin(), (t * 23.7).sin(), (t * 15.1).sin()) * (0.0011 * shake);
    // Pulled out of the shoulder a little, most of all at the first tug.
    let out = way * (0.055 * jerk(g) + 0.018 * l.load * w);
    let turn = led.then(left.turn);
    Frame { turn, at: hinge + led.rotate(left.at - hinge) + out + hum }
}

/// The left arm of the whole body.
pub(super) fn body(g: &Game, world: Frame, bones: &mut [Frame; BONES]) {
    let w = smooth(g.grapple.arm);
    if w > 0.001 && g.grapple.out() {
        let hit = world.turn.inverse().rotate(g.grapple.hold() - world.at);
        point_at(bones, hit, w);
    }
}

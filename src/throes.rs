//! What a person shows of their last second, beyond where the joints are: fists, eyes, the
//! lights of the armour, and the weapon or umbrella that slips out of the hands.
//!
//! assassin.rs says how far it has come ([`crate::assassin::Last`]). The joints themselves
//! are drawn by droop.rs.
use super::*;
use crate::assassin::{Last, FLIES, LANDS};

/// Seconds after the hands came until the weapon slips.
const SLIPS: f32 = 0.05;

/// The fists close around whatever they have got hold of.
pub(super) fn fists(lib: &Library, pose: &mut Pose, e: &Last) {
    let fist = &lib.clips[CARRY].frames[0];
    for (side, hand) in [(0, Bone::L_ARM + 4..Bone::R_ARM), (1, Bone::R_HAND + 1..Bone::L_LEG)] {
        let w = smooth(e.fists[side]);
        for i in hand {
            pose.turn[i] = pose.turn[i].mix(fist.turn[i], w);
        }
    }
}
/// The weapon on its way from the hands to the floor, relative to the actor. `held` is
/// where it was, `world` and `scale` how the actor stands.
pub(super) fn weapon(e: &Last, held: Frame, world: Quat, scale: f32) -> Option<Frame> {
    let (p, yaw) = e.gun?;
    // Flat on its side.
    let flat = Quat::from_axes([Y, X * -1., Z]);
    let floor = Frame { turn: world.inverse().then(Quat::yaw(yaw)).then(flat), at: world.inverse().rotate(p + Y * 0.028) * (1. / scale) };
    // Distance fallen grows with time squared.
    let t = ((e.t - SLIPS) / (LANDS - SLIPS)).clamp(0., 1.);
    let mut f = held.mix(floor, t * t);
    // Sideways it goes at an even pace.
    let side = held.at.mix(floor.at, t);
    f.at = V(side.0, f.at.1, side.2);
    Some(f)
}
/// An open umbrella that nobody holds any more, relative to the actor. It is light and flies
/// ahead of its owner, canopy first, comes down on its rim and rocks until it lies.
pub(super) fn umbrella(e: &Last, held: Frame, world: Quat, scale: f32) -> Option<Frame> {
    /// Lying on the rim and on the end of the handle, the shaft points this far up, in
    /// radians. Follows from the shape in armor.rs.
    const TILT: f32 = 0.66;
    let (p, yaw) = e.gun?;
    let t = (e.t - 0.03).max(0.);
    let flies = FLIES - 0.03;
    let s = (t / flies).min(1.);
    // Up and down on the rim, softer every time.
    let rock = if t > flies { ((t - flies) * 11.).sin() * (-(t - flies) * 3.4).exp() * 0.16 } else { 0. };
    let lies = Quat::yaw(yaw + rock * 0.6).then(Quat::about(X, std::f32::consts::FRAC_PI_2 - TILT)).then(Quat::about(Y, rock * 1.5));
    let floor = Frame { turn: world.inverse().then(lies), at: world.inverse().rotate(p + lies.rotate(Y * 0.10) + Y * 0.012) * (1. / scale) };
    let mut f = held.mix(floor, smooth(s));
    let (side, drop) = (held.at.mix(floor.at, 1. - (1. - s) * (1. - s)), s.powf(1.7));
    f.at = V(side.0, held.at.1 + (floor.at.1 - held.at.1) * drop + 0.25 * s * (1. - s), side.2);
    Some(f)
}
/// How far the eyes are shut: wide open while it happens, and never quite closed again.
pub(super) fn eyes(e: &Last) -> f32 {
    0.62 * smooth((e.since - 0.35) / 0.7)
}
/// How dark the lights on the armour are. They stutter and go out after the blade went in.
pub(super) fn dark(e: &Last) -> f32 {
    let t = e.since - 0.12;
    if lamps::calm() {
        return smooth(t / 0.5) * 0.96;
    }
    let stutter = if (0.09..0.15).contains(&t) || (0.24..0.33).contains(&t) { 0.35 } else { 1. };
    (t / 0.04).clamp(0., 1.) * stutter * 0.96
}

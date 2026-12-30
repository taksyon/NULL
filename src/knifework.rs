//! Hands and steel during an assassination from behind (assassin.rs).
//!
//! The tables in score.rs say where the left hand and the blade are at every moment, most
//! of the time measured from a part of the victim: from the head that is torn back, or from
//! the neck that is cut. This file asks the victim's real skeleton where that is, exactly as
//! it will be drawn, and bends the player's arms until the hands are there. The same goes
//! for the arms in front of the camera and for the whole body seen from outside, in a shadow
//! or in a mirror.
use super::clinch::{put_hand, view};
use super::*;
use crate::assassin::{self, Slay};
use crate::ragdoll::{ANKLE, HIP, KNEE, WAIST};
use crate::score::{self, keys, Key, On, Part};

/// The parts of the victim that hands and steel can touch: how each is turned, and where
/// its joint is, in the world.
pub(super) struct Held {
    head: Frame,
    neck: Frame,
    chest: Frame,
    size: f32,
    /// No helmet and no collar.
    bare: bool,
}
impl Held {
    /// The tables are written for the helmet and the collar of a guard. On a bare head and
    /// a bare neck the same hand lies closer, by as much as there is less to hold.
    fn fit(&self, on: On, part: Part, p: V) -> V {
        if !self.bare {
            return p;
        }
        let less = |x: f32, thick: f32, share: f32| x - x.signum() * x.abs().min(thick) * (1. - share);
        match on {
            On::Head => V(less(p.0, 0.16, 0.5), p.1, if p.2 > 0. { less(p.2, 0.18, 0.70) } else { less(p.2, 0.177, 0.62) }),
            // The blade lies along x there, and is as long as ever.
            On::Neck if part == Part::Blade => V(p.0, p.1, less(p.2, 0.11, 0.55)),
            On::Neck => V(less(p.0, 0.11, 0.55), p.1, less(p.2, 0.11, 0.55)),
            // Nor are there any pads on the shoulders.
            On::Chest if p.1 > 0.2 => V(p.0 * 0.8, p.1 - 0.04, p.2),
            _ => p,
        }
    }
}

impl Cast {
    /// Measure the victim exactly as they will be drawn.
    pub(super) fn held(&self, g: &Game) -> Option<Held> {
        let s = g.assassin.now?;
        let is_person = super::super::super::stage::is_person;
        let place = g.guards.get(..s.victim)?.iter().filter(|b| is_person(b)).count();
        let a = super::super::super::stage::people(g, false).into_iter().nth(place)?;
        let role = role(a.look);
        let model = &self.models[role.model].body;
        let p = model.place(&self.library, &a.motion, &role, a.p, a.facing, None);
        let part = |slot: usize| {
            let row = |r: usize| p[slot * 3 + r];
            let axis = |c: usize| V(row(0)[c], row(1)[c], row(2)[c]) * (1. / role.scale);
            let q = model.bind[slot].at;
            let at = |r: usize| row(r)[0] * q.0 + row(r)[1] * q.1 + row(r)[2] * q.2 + row(r)[3];
            Frame { turn: Quat::from_axes([axis(0), axis(1), axis(2)]), at: V(at(0), at(1), at(2)) }
        };
        let bare = !matches!(a.look, Look::Guard | Look::Enforcer | Look::Marksman | Look::Warden | Look::Hunter);
        Some(Held { head: part(Bone::HEAD), neck: part(Bone::NECK), chest: part(Bone::CHEST), size: role.scale, bare })
    }
}

/// Turn numbers that belong together into a turn again.
fn turn_of(keys: &[(f32, Quat)], t: f32) -> Quat {
    let mut q: Vec<[f32; 4]> = keys.iter().map(|k| k.1 .0).collect();
    // A turn and its negative are the same. Neighbours have to be on the same side.
    for k in 1..q.len() {
        if q[k].iter().zip(q[k - 1]).map(|(a, b)| a * b).sum::<f32>() < 0. {
            q[k] = q[k].map(|x| -x);
        }
    }
    Quat(score::through(q.len(), |k| (keys[k].0, q[k]), t)).unit()
}

/// Where one of the player's hands is at this moment, in the world. `turn` makes a frame out
/// of the two directions in the table.
fn hand(g: &Game, s: &Slay, h: &Held, part: Part, turn: impl Fn(V, V) -> Quat) -> Frame {
    let keys = keys(s.way, part);
    let eye = view(g);
    let stage = Frame { turn: Quat::yaw(s.ahead.0.atan2(s.ahead.2)), at: s.spot };
    let placed: Vec<(f32, Frame)> = keys
        .iter()
        .map(|k: &Key| {
            let (from, size) = match k.on {
                On::Place => (stage, s.tall),
                On::Eye => (eye, 1.),
                On::Head => (h.head, h.size),
                On::Neck => (h.neck, h.size),
                On::Chest => (h.chest, h.size),
            };
            (k.at, from.then(Frame { turn: turn(k.q, k.r), at: h.fit(k.on, part, k.p) * size }))
        })
        .collect();
    let at = |k: usize| (placed[k].0, [placed[k].1.at.0, placed[k].1.at.1, placed[k].1.at.2]);
    let [x, y, z] = score::through(placed.len(), at, s.t);
    let turns: Vec<_> = placed.iter().map(|p| (p.0, p.1.turn)).collect();
    Frame { turn: turn_of(&turns, s.t), at: V(x, y, z) }
}
/// How far a hand is on its way from the victim back to its usual place, 0..1.
fn returning(keys: &[Key], t: f32) -> f32 {
    let Some(k) = keys.iter().rposition(|k| k.on != On::Eye) else { return 0. };
    keys.get(k + 1).map_or(0., |next| smooth((t - keys[k].at) / (next.at - keys[k].at)))
}
/// The left hand from the way its fingers and its back point.
fn palm(fingers: V, back: V) -> Quat {
    let x = fingers.unit();
    let y = (back - x * x.dot(back)).unit() * -1.;
    Quat::from_axes([x, y, armor::cross(x, y)])
}
/// The blade from the way its tip and its edge point.
fn steel(tip: V, edge: V) -> Quat {
    let y = tip.unit();
    let z = (edge - y * y.dot(edge)).unit();
    Quat::from_axes([armor::cross(y, z), y, z])
}

/// Lay the scene over the arms that `bones` already has. `world` places the skeleton in the
/// world. Returns the blade relative to the skeleton.
#[allow(clippy::too_many_arguments)]
pub(super) fn arms<const N: usize>(g: &Game, h: &Held, worlds: [Frame; 2], grip: Frame, bind: &[Frame; N], bones: &mut [Frame; N], whole: bool) -> Frame {
    let Some(s) = g.assassin.now else { return bones[Bone::R_HAND].then(grip) };
    let w = g.slaughter();
    // Afterwards the hands go back to where the player's eyes are used to see them. Seen from
    // outside that is a strange place for them, so there they go home at once.
    let home = |part: Part| if whole { w * (1. - returning(keys(s.way, part), s.t)) } else { w };
    let (left_w, right_w) = (home(Part::Palm), home(Part::Blade));
    let give = if whole { 0.10 } else { 0.24 };
    let eye = view(g);
    // In front of the camera nobody sees the shoulders, so they go where the arm looks best.
    if !whole {
        for (arm, part, world) in [(Bone::L_ARM, Part::LeftShoulder, worlds[0]), (Bone::R_ARM, Part::RightShoulder, worlds[1])] {
            let by = world.turn.inverse().rotate(eye.turn.rotate(score::flow(keys(s.way, part), s.t))) * w;
            for i in arm_bones::<N>(arm, 0) {
                bones[i].at = bones[i].at + by;
            }
        }
    }
    // The left hand.
    let home = worlds[0].inverse();
    let left = home.then(hand(g, &s, h, Part::Palm, palm));
    let left = Frame { at: bones[Bone::L_ARM + 3].at.mix(left.at, left_w), ..left };
    let out = home.turn.rotate(eye.turn.rotate(score::flow(keys(s.way, Part::PalmElbow), s.t)));
    // A palm holds whichever way its fingers lie, so the forearm decides about that. Except
    // over a mouth from the front: there the fingers have to go up along the face.
    let roll = if s.way == assassin::Way::Chin { O } else { Y };
    put_hand(bones, bind, Bone::L_ARM, left, roll, out.unit(), left_w, give);
    // The blade.
    let home = worlds[1].inverse();
    let blade = home.then(hand(g, &s, h, Part::Blade, steel));
    // Turned over in the fingers, to stab downwards.
    let over = score::flow(keys(s.way, Part::Curl), s.t).0;
    let spin = |part: f32| Frame { turn: Quat::about(X, std::f32::consts::PI * part), at: O };
    let goal = blade.then(spin(-over)).then(grip.inverse());
    let goal = Frame { at: bones[Bone::R_HAND].at.mix(goal.at, right_w), ..goal };
    let out = home.turn.rotate(eye.turn.rotate(score::flow(keys(s.way, Part::BladeElbow), s.t)));
    put_hand(bones, bind, Bone::R_ARM, goal, O, out.unit(), right_w, give);
    bones[Bone::R_HAND].then(grip).then(spin(over * right_w))
}

// -------------------------------------------------------------- the whole body

/// Bend the back by the angle and about the axis of `by`, a third at each of its joints.
fn bow(bones: &mut [Frame; BONES], by: V) {
    let angle = by.len();
    if angle < 1e-4 {
        return;
    }
    let turn = Quat::about(by * (1. / angle), angle / 3.);
    for joint in [Bone::SPINE, Bone::SPINE1, Bone::CHEST] {
        let pivot = bones[joint].at;
        for b in &mut bones[joint..Bone::L_LEG] {
            *b = Frame { turn: turn.then(b.turn), at: pivot + turn.rotate(b.at - pivot) };
        }
    }
}

/// Where the right boot strikes, as a place for the ankle in the world, and how far it is on
/// its way there.
fn boot(s: &Slay) -> Option<(V, f32)> {
    let ahead = s.ahead;
    let pulse = |up: f32, on: f32, off: f32, down: f32| smooth((s.t - up) / (on - up)) * (1. - smooth((s.t - off) / (down - off)));
    match s.way {
        // Into the hollow of the knee, and down with it.
        assassin::Way::Kneel => {
            let j = s.joints(s.t.clamp(0.13, 0.22));
            Some((j[KNEE + 1].mix(j[ANKLE + 1], 0.10) - ahead * 0.17 + Y * 0.03, pulse(0.02, 0.13, 0.22, 0.38)))
        }
        // In the small of the back, to get the blade out again.
        assassin::Way::Rim => {
            let j = s.joints(s.t);
            Some((j[WAIST].mix(j[HIP + 1], 0.45) - ahead * 0.26, pulse(0.44, 0.57, 0.70, 0.90)))
        }
        _ => None,
    }
}

/// The player's own body while it happens, seen from outside, in a shadow or in a mirror.
/// The feet take one long step and then stand, one ahead and one behind. The back bends to
/// wherever the hands and the eyes have to be.
pub(super) fn stance(g: &Game, h: &Held, world: Frame, bind: &[Frame; BONES], bones: &mut [Frame; BONES]) {
    let Some(s) = g.assassin.now else { return };
    let w = s.came(0.10);
    let w = smooth(w) * smooth(s.weight);
    let home = world.inverse();
    let local = |p: V| home.then(Frame { turn: Quat::NONE, at: p }).at;
    let nav = &level().nav;
    // Which way the body faces once it is there. The eyes may wander off, the feet do not.
    let look = score::flow(keys(s.way, Part::Look), s.beats().into).1.to_radians();
    let facing = Quat::yaw(s.ahead.0.atan2(s.ahead.2) + look);
    let mut feet = [O; 2];
    let mut kick = 0.;
    for (k, (foot, side)) in feet.iter_mut().zip([1., -1.]).enumerate() {
        let from = s.from + facing.rotate(X * (side * 0.10));
        let to = s.stand + facing.rotate([V(0.11, 0., 0.19), V(-0.14, 0., -0.24)][k]);
        let u = smooth((s.t + s.wait - [0., 0.05][k]) / (s.wait + [0.14, 0.17][k]));
        let floor = |p: V| nav.ground(V(p.0, s.stand.1, p.2)).unwrap_or(s.stand.1);
        let flat = from.mix(to, u);
        let lift = (std::f32::consts::PI * u).sin() * (0.04 + 0.08 * (to - from).len().min(1.));
        *foot = V(flat.0, floor(flat) + bind[Bone::L_LEG + 2].at.1 + lift, flat.2);
        if let (1, Some((at, share))) = (k, boot(&s)) {
            *foot = foot.mix(at, share);
            kick = share;
        }
        *foot = local(*foot);
    }
    // The hips go between the feet and a little down.
    let shift = ((feet[0] + feet[1]) * 0.5 - bones[0].at).flat() * ((1. - 0.7 * kick) * 0.6 * w) - Y * (0.05 * w);
    for b in bones.iter_mut() {
        b.at = b.at + shift;
    }
    // The back follows whatever pulls at it: hands that have to reach, and the head.
    let goals = [
        (Bone::L_ARM + 1, local(hand(g, &s, h, Part::Palm, palm).at)),
        (Bone::R_ARM + 1, local(hand(g, &s, h, Part::Blade, steel).at)),
    ];
    let eyes = local(s.eye);
    let mut whole = O;
    for _ in 0..5 {
        let pivot = bones[Bone::SPINE].at;
        let (mut twist, mut weight) = (O, 0.);
        let mut pull = |at: V, force: V| {
            twist = twist + armor::cross(at - pivot, force);
            weight += (at - pivot).dot(at - pivot);
        };
        let head = bones[Bone::HEAD].at + V(0., 0.06, 0.08);
        pull(head, (eyes - head).flat() * 0.9);
        for (shoulder, goal) in goals {
            let far = goal - bones[shoulder].at;
            pull(bones[shoulder].at, far.unit() * (far.len() - 0.54).max(0.));
        }
        let by = twist * (1.6 / weight);
        // Not before the feet are there, or a long step would become a dive.
        let most = 0.32 + 0.45 * smooth((s.t - 0.10) / 0.12);
        let by = by * (most / (whole + by).len()).min(1.);
        whole = whole + by;
        bow(bones, by * w);
    }
    let down = (eyes.1 - bones[Bone::HEAD].at.1 - 0.06).clamp(-0.22, 0.04) * w;
    // Lower the hips until both legs reach.
    let mut drop = -down;
    for (foot, leg) in feet.iter().zip([Bone::L_LEG, Bone::R_LEG]) {
        let (hip, knee, ankle) = (bones[leg].at, bones[leg + 1].at, bones[leg + 2].at);
        let full = ((knee - hip).len() + (ankle - knee).len()) * 0.985;
        let to = ankle.mix(*foot, w) - hip;
        let straight = (full * full - to.flat().dot(to.flat())).max(0.).sqrt();
        drop = drop.max((-to.1 - straight).min(0.4));
    }
    for b in bones.iter_mut() {
        b.at.1 -= drop;
    }
    let level = home.turn.then(facing);
    for (k, (foot, leg)) in feet.iter().zip([Bone::L_LEG, Bone::R_LEG]).enumerate() {
        let ankle = bones[leg + 2].at + Y * drop;
        let out = level.rotate(V([0.10, -0.22][k], 0., 1.));
        let mut leged = *bones;
        bend(&mut leged, leg, ankle.mix(*foot, w), out);
        // The back foot points a little outwards, and the sole goes ahead in a kick.
        let turn = level.then(Quat::yaw([0.05, -0.5 * (1. - kick)][k])).then(Quat::about(X, [0., -1.0 * kick][k]));
        for i in [leg + 2, leg + 3] {
            let rest = Frame { turn: turn.then(bind[i].turn), at: leged[leg + 2].at + turn.rotate(bind[i].at - bind[leg + 2].at) };
            leged[i].turn = bones[i].turn.mix(rest.turn, w);
            leged[i].at = if i == leg + 2 { leged[i].at } else { (leged[leg + 2].at + bones[i].at - bones[leg + 2].at).mix(rest.at, w) };
        }
        *bones = leged;
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::each;

    /// The rules cannot ask the picture how tall somebody is.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn rules_and_picture_agree_about_how_tall_people_are() {
        each(|look, role, _, _| assert_eq!(crate::assassin::tall(look), role.scale, "{look:?}"));
    }
}

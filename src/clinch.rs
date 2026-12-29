//! Hands on a victim: the player's arms during a drop assassination.
//!
//! finisher.rs says how far the scene has come. This file knows where things really
//! are: it asks the victim's skeleton for the neck, the head and the chest, decides
//! where each hand should be at this moment, and bends shoulder and elbow until it
//! is there. The same code serves both views, the arms in front of the camera and
//! the whole body seen from outside.
//!
//! The blade is held the other way round for this, like an ice pick. It spins into
//! that grip when it is raised (raised.rs) and back again at the end.
use super::*;
use crate::finisher::{Blow, Finish, IN, OUT, SPIKE};

/// Where the victim is, in the world.
#[derive(Clone, Copy)]
pub(super) struct Marks {
    neck: V,
    head: V,
    /// From the hips to the neck.
    spine: V,
    /// The ankle closer to the player.
    ankle: V,
    /// Where the second victim's chest is.
    second: Option<V>,
}
/// Where a hand should be: the wrist, and which way fingers and back of the hand
/// point.
#[derive(Clone, Copy)]
pub(super) struct Grab {
    pub(super) at: V,
    pub(super) fingers: V,
    pub(super) back: V,
}
/// Fist to the point where the blade enters, when it is all the way in.
const DEEP: f32 = 0.19;

fn lerp(a: V, b: V, t: f32) -> V {
    a + (b - a) * t
}
/// Turn half round, or part of it, so that the blade points out of the other end of
/// the fist.
fn spin(part: f32) -> Quat {
    Quat::about(X, std::f32::consts::PI * part)
}

impl Cast {
    /// Measure the person the player lands on. While nobody is found yet, the hands
    /// point at a place in the air ahead, and glide over from there.
    pub(super) fn marks(&self, g: &Game) -> Option<Marks> {
        let real = self.measure(g);
        let found = if g.haul.is_some() { 1. } else { smooth((g.leap + g.finish.map_or(0., |f| f.t)) / 0.15) };
        if real.is_some() && found >= 1. || g.poise.dive <= 0. && g.slicing() <= 0. && real.is_none() {
            return real;
        }
        let neck = raised::target(view(g));
        let air = Marks { neck, head: neck + Y * 0.06, spine: Y, ankle: neck, second: None };
        let Some(real) = real else { return Some(air) };
        let mix = |a: V, b: V| lerp(a, b, found);
        Some(Marks { neck: mix(air.neck, real.neck), head: mix(air.head, real.head), spine: mix(air.spine, real.spine).unit(), ..real })
    }
    fn measure(&self, g: &Game) -> Option<Marks> {
        let joints = |i: usize| {
            let b = g.guards.get(i)?;
            if !super::super::super::stage::is_person(b) {
                return None;
            }
            let role = role(b.look);
            let model = &self.models[role.model].body;
            let p = model.place(&self.library, &b.motion, &role, b.b.p, b.face, None);
            Some([Bone::NECK, Bone::HEAD, 0, Bone::CHEST, Bone::L_LEG + 2, Bone::R_LEG + 2].map(|bone| {
                let q = model.bind[bone].at;
                let row = |r: usize| {
                    let m = p[bone * 3 + r];
                    m[0] * q.0 + m[1] * q.1 + m[2] * q.2 + m[3]
                };
                V(row(0), row(1), row(2))
            }))
        };
        let [neck, head, hips, _, l, r] = joints(g.clasped()?)?;
        let second = g.finish.and_then(|f| f.second).and_then(joints).map(|j| j[3]);
        let eye = g.eye();
        let ankle = if (l - eye).len() < (r - eye).len() { l } else { r };
        Some(Marks { neck, ankle, head, spine: (neck - hips).unit(), second })
    }
}

/// Where hands and blade belong right now. `eye` is the frame of the view: +Z ahead,
/// +X to the left. The blade is a frame with +Y towards its tip. `scene` is what happens
/// on their shoulders, nothing during the fall. `whole` is the body seen from outside.
fn plan(g: &Game, m: &Marks, eye: Frame, scene: Option<Finish>, whole: bool) -> (Grab, Frame) {
    let (t, blow, front) = scene.map_or((-1., Blow::Blade, false), |f| (f.t, f.blow, f.front));
    let lethal = scene.map_or(g.blade_out(), |f| f.blow != Blow::Choke);
    let from = |v: V| eye.at + eye.turn.rotate(v);
    let along = |v: V| eye.turn.rotate(v);
    let ahead = scene.map_or(g.dir().flat().unit(), |f| f.ahead);
    let right = V(-ahead.2, 0., ahead.0);
    let lying = 1. - smooth((m.spine.1 - 0.1) / 0.8);

    // The left hand: stretched out during the leap, then on the collar.
    let collar = m.neck - right * 0.10 + Y * (0.05 + 0.04 * lying) - m.spine * 0.02;
    let mut left = Grab {
        at: collar - ahead * 0.09 + Y * 0.045,
        fingers: (ahead * 0.8 - Y * 0.45 + right * 0.35).unit(),
        back: (Y * 0.85 + ahead * 0.35 - right * 0.3).unit(),
    };
    let reach = Grab {
        // The other hand rides the same wind, the other way round.
        at: from(raised::reach(whole) + if scene.is_none() { raised::sway(g) * -0.8 } else { O }),
        fingers: along(V(-0.12, 0.10, 1.)).unit(),
        back: along(V(0.25, 0.95, -0.1)).unit(),
    };
    let arrive = smooth(t / 0.12);
    left = Grab {
        at: lerp(reach.at, left.at, arrive),
        fingers: lerp(reach.fingers, left.fingers, arrive).unit(),
        back: lerp(reach.back, left.back, arrive).unit(),
    };
    if let Some(chest) = m.second {
        // Point the wrist at the other one, fire, and come back.
        let w = smooth((t - 0.16) / 0.14) * (1. - smooth((t - SPIKE - 0.12) / 0.22));
        // Low and far to the side, so that the sleeve does not cover the view.
        let shoulder = from(V(0.24, -0.24, 0.16));
        let to = (chest - shoulder).unit();
        left = Grab {
            at: lerp(left.at, shoulder + to * 0.44, w),
            fingers: lerp(left.fingers, (to - Y * 0.25).unit(), w).unit(),
            back: lerp(left.back, Y, w).unit(),
        };
    }

    if !lethal {
        // The right arm goes round the throat, the left hand holds the head.
        let throat = m.neck + ahead * if front { 0.02 } else { 0.10 } - right * 0.02 + Y * 0.03;
        let w = smooth(t / 0.2);
        let out = smooth((t - 1.2) / 0.25);
        let hand = Grab {
            at: lerp(from(V(-0.16, -0.12, 0.46)), throat, w * (1. - out)),
            fingers: lerp(along(V(0.2, 0.1, 1.)), right * -0.9 + ahead * 0.3 - Y * 0.2, w).unit(),
            back: lerp(along(V(-0.3, 0.9, -0.2)), ahead * 0.8 + Y * 0.6, w).unit(),
        };
        let crown = m.head + Y * 0.13 - ahead * 0.07 - right * 0.05;
        left.at = lerp(left.at, crown, w * (1. - out * 0.4));
        let side = armor::cross(hand.fingers, hand.back * -1.).unit();
        return (left, Frame { turn: Quat::from_axes([hand.fingers, armor::cross(side, hand.fingers), side]), at: hand.at });
    }

    // The point beside the neck, behind the collarbone.
    let entry = m.neck + right * 0.085 - m.spine * 0.03 + Y * (0.02 + 0.05 * lying);
    // Straight down at first. With the victim on the floor it leans towards the
    // player, or the arm would have to reach over it.
    let into = lerp(ahead * 0.22 - Y * 0.95 - right * 0.12, ahead * 0.42 - Y * 0.85 - right * 0.10, lying).unit();
    let shoulder = from(V(-0.20, -0.18, 0.));
    let hold = |fist: V, tip: V| {
        let y = tip.unit();
        let arm = (fist - shoulder).unit();
        let z = (arm - y * arm.dot(y) + ahead * 0.02).unit();
        // The hand is turned so that the fingers point away from the elbow.
        Frame { turn: Quat::from_axes([armor::cross(y, z * -1.), y, z * -1.]), at: fist }
    };
    // Drawn back over the right shoulder, the tip already looking at the neck.
    let sway = if scene.is_none() { raised::sway(g) } else { O };
    let high = from(raised::fist(whole) + sway);
    let drawn = hold(high, entry - high);
    if scene.is_none() {
        // The fall is over and there was nobody: down, and across the ground.
        let w = g.slicing() * smooth(g.plunge.cut / 0.05);
        let (fist, tip) = raised::stroke(g.plunge.cut);
        // The whole body kneels lower than the eyes admit, and reaches farther.
        let low = hold(from(if whole { fist + V(0., -0.24, 0.05) * smooth(g.plunge.cut / 0.10) } else { fist }), along(tip));
        let brace = Grab { at: from(V(0.24, -0.27, 0.36)), fingers: along(V(-0.15, -0.35, 1.)).unit(), back: along(V(0.2, 1., 0.2)).unit() };
        let w2 = g.slicing() * smooth(g.plunge.cut / 0.12);
        left.at = lerp(left.at, brace.at, w2);
        left.fingers = lerp(left.fingers, brace.fingers, w2).unit();
        left.back = lerp(left.back, brace.back, w2).unit();
        return (left, drawn.mix(low, w));
    }
    let deep = hold(entry - into * DEEP, into);
    // Hanging in the air before, down in a twentieth of a second.
    let stab = ((t - 0.07) / (IN - 0.07)).clamp(0., 1.);
    let stab = stab * stab;
    let mut blade = drawn.mix(deep, stab);
    if blow == Blow::Glance {
        // Skids over the plate and off to the right.
        let slip = smooth((t - IN + 0.01) / 0.13);
        let off = hold(entry - into * 0.42 + right * 0.24 + Y * 0.06, right * 0.75 - Y * 0.35 + ahead * 0.5);
        let touch = hold(entry - into * 0.66, into);
        return (left, drawn.mix(touch, stab).mix(off, slip));
    }
    // Out again: a quarter turn first, then straight up and to the side.
    let twist = smooth((t - OUT + 0.10) / 0.12);
    let pull = smooth((t - OUT) / 0.16);
    let free = hold(entry - into * 0.50 + right * 0.30, (into - right * 0.5).unit());
    blade = blade.mix(free, pull);
    blade.turn = blade.turn.then(Quat::yaw(1.1 * twist * (1. - pull)));
    // A flick to the right shakes it clean.
    let flick = smooth((t - OUT - 0.13) / 0.12);
    let side = from(V(-0.34, -0.22, 0.44));
    let clean = hold(side, along(V(-0.75, -0.55, 0.45)));
    blade = blade.mix(clean, flick);
    // The other hand pushes off and lets go.
    let away = smooth((t - OUT - 0.10) / 0.2);
    left.at = lerp(left.at, from(V(0.24, -0.30, 0.34)), away);
    (left, blade)
}

/// Bend an arm so that the wrist is at `hand.at`, then turn the hand, fingers
/// included. `out` is where the elbow should point.
///
/// `axis` is a direction of the hand about which it may roll: a blade cuts the same
/// however the fist sits around it, and a palm holds whichever way the fingers lie.
/// The hand takes the roll that suits the forearm, or the wrist would wring. The
/// shoulder may follow by up to `give` metres when the arm is too short.
pub(super) fn put_hand<const N: usize>(bones: &mut [Frame; N], bind: &[Frame; N], arm: usize, hand: Frame, axis: V, out: V, w: f32, give: f32) {
    let (elbow, wrist) = (arm + 2, arm + 3);
    let was = bones[wrist];
    let far = hand.at - bones[arm + 1].at;
    let long = (bones[elbow].at - bones[arm + 1].at).len() + (was.at - bones[elbow].at).len();
    let short = (far.len() - long * 0.97).clamp(0., give);
    for bone in &mut bones[arm + 1..wrist] {
        bone.at = bone.at + far.unit() * short;
    }
    let mut reach = *bones;
    reach[wrist].at = was.at + far.unit() * short;
    bend(&mut reach, arm + 1, hand.at, out);
    // The hand as it would hang from this forearm by itself.
    let easy = reach[elbow].turn.then(bind[elbow].turn.inverse()).then(bind[wrist].turn);
    let dot = |a: Quat, b: Quat| a.0.iter().zip(b.0).map(|(a, b)| a * b).sum::<f32>();
    let half = Quat([axis.0, axis.1, axis.2, 0.]);
    let (c, s) = (dot(hand.turn, easy), dot(hand.turn.then(half), easy));
    let roll = Quat([axis.0 * s, axis.1 * s, axis.2 * s, c]).unit();
    let turn = was.turn.mix(hand.turn.then(roll), w);
    // Whatever twist is left is shared with the forearm, as in a real arm.
    let change = turn.then(easy.inverse());
    let bone = (reach[wrist].at - reach[elbow].at).unit();
    let twist = 2. * V(change.0[0], change.0[1], change.0[2]).dot(bone).atan2(change.0[3]);
    let twist = crate::poise::wrap(twist) * 0.5 * w;
    reach[elbow].turn = Quat::about(bone, twist).then(reach[elbow].turn);
    let now = Frame { turn, at: reach[wrist].at };
    let change = now.then(was.inverse());
    for i in arm_bones::<N>(arm, 3) {
        reach[i] = change.then(bones[i]);
    }
    *bones = reach;
}

/// Lay the scene over the arms that `bones` already has. `world` places the skeleton
/// and `eye` the view, both in the world. Returns the blade relative to the skeleton.
pub(super) fn arms<const N: usize>(
    g: &Game,
    marks: &Marks,
    world: Frame,
    eye: Frame,
    grip: Frame,
    bind: &[Frame; N],
    bones: &mut [Frame; N],
    whole: bool,
) -> Frame {
    // In front of the camera nobody sees the shoulders.
    let give = if g.third { 0.07 } else { 0.2 };
    let w = g.clasp();
    let home = world.inverse();
    let (mut left, mut blade) = plan(g, marks, eye, g.finish, whole);
    if g.finish.is_some_and(|f| f.over) && g.poise.dive > 0. {
        // On to the next one while the last scene still fades out.
        let (l, b) = plan(g, marks, eye, None, whole);
        let k = smooth(g.poise.dive);
        left = Grab { at: lerp(left.at, l.at, k), fingers: lerp(left.fingers, l.fingers, k).unit(), back: lerp(left.back, l.back, k).unit() };
        blade = blade.mix(b, k);
    }
    if let Some(f) = g.finish.filter(|f| !f.over && f.t < 0.12 && g.slicing() > 0.) {
        // The cut had begun already when somebody turned out to be right there.
        let (_, b) = plan(g, marks, eye, None, whole);
        blade = b.mix(blade, smooth(f.t / 0.12));
    }
    let lethal = g.blade_out();
    let local = |v: V| home.turn.rotate(v);

    let hauling = g.finish.is_none() && g.haul.is_some();
    let left = if hauling {
        let to = (marks.ankle - eye.at).unit();
        Grab { at: marks.ankle - to * 0.08, fingers: (to + eye.turn.rotate(X) * -0.6).unit(), back: eye.turn.rotate(X) }
    } else {
        left
    };
    // While nobody is found yet, the left hand is still free to shoot and to cast.
    let p = &g.poise;
    let busy = p.aim.max(g.arc.on).max(pulse(p.shot, 0.04, FIRE + 0.1, 0.2)).max(pulse(p.cast, 0.04, shove::SHOVE, 0.16));
    let free = if g.finish.is_none() && g.pounce.is_none() && !hauling { 1. - busy } else { 1. };
    let x = left.fingers;
    let y = (left.back - x * x.dot(left.back)).unit() * -1.;
    let hand = Frame { turn: Quat::from_axes([x, y, armor::cross(x, y)]), at: left.at };
    let hand = home.then(hand);
    let l = w * free;
    let hand = Frame { at: lerp(bones[Bone::L_ARM + 3].at, hand.at, l), ..hand };
    let out = local(eye.turn.rotate(V(0.9, -0.7, -0.2)));
    if l > 0. {
        put_hand(bones, bind, Bone::L_ARM, hand, Y, out, l, give);
    }

    if hauling {
        return bones[Bone::R_HAND].then(grip);
    }
    let was = bones[Bone::R_HAND];
    // During the leap the blade turns over in the fingers.
    let turn = spin(if lethal { smooth(w * 1.3) } else { 0. });
    let hand = if lethal { home.then(blade).then(Frame { turn: spin(1.), at: O }).then(grip.inverse()) } else { home.then(blade) };
    let hand = Frame { at: lerp(was.at, hand.at, w), ..hand };
    let out = local(eye.turn.rotate(V(-1., if lethal { 0.1 } else { -0.6 }, -0.3)));
    // The blade in the hand, or for bare hands the back of the palm.
    let axis = if lethal { grip.turn.rotate(Y) } else { Y };
    put_hand(bones, bind, Bone::R_ARM, hand, axis, out, w, give);
    bones[Bone::R_HAND].then(grip).then(Frame { turn, at: O })
}

/// Seen from outside, the whole back bends over the victim.
pub(super) fn stoop(g: &Game, parents: &[usize; BONES], pose: &mut Pose) {
    let Some(f) = g.finish else { return };
    let w = smooth(f.t / 0.2) * f.weight * if f.blow == Blow::Glance { 0.5 } else { 1. };
    for (bone, by) in [(Bone::SPINE, 0.34), (Bone::SPINE1, 0.36), (Bone::CHEST, 0.28), (Bone::HEAD, -0.35)] {
        pose.bend(parents, bone, Quat::about(X, by * w));
    }
}

/// The frame of the view, for [`arms`].
pub(super) fn view(g: &Game) -> Frame {
    let f = g.dir().flat().unit();
    let turn = Quat::yaw(f.0.atan2(f.2)).then(Quat::about(X, -g.pitch));
    Frame { turn, at: g.eye() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The director in finisher.rs has no skeleton to ask. Its table has to match.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_neck_is_where_the_scene_expects_it() {
        let lib = Library::read(&assets::read("clips.nac")).unwrap();
        let bytes = assets::read("trooper.nac");
        let a = Avatar::read(&bytes).unwrap();
        let body = Body { bind: a.bind, offset: a.offset, hip: a.hip, lift: a.lift };
        for (k, path) in crate::finisher::NECK.iter().enumerate() {
            for (i, (height, ahead)) in path.iter().enumerate() {
                let pose = lib.clips[FALL + k].seconds(i as f32 * 0.1);
                let neck = body.bones(&lib.parents, &pose)[Bone::NECK].at;
                let far = neck.2 * if k == 1 { -1. } else { 1. };
                assert!((neck.1 - height).abs() < 0.03 && (far - ahead).abs() < 0.03, "{k} {i} {neck:?}");
            }
        }
    }

    /// Both hands arrive: the left one on the collar, the blade beside the neck.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn hands_and_blade_touch_the_victim() {
        let own = super::super::arms::tests::arms().0;
        let body = &own.body;
        let mut g = Game::new();
        g.menu = false;
        let street = g.clone();
        g.guards.truncate(2);
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.cloak = 9.;
        g.w = vec![Block::new(V(0., -0.5, 0.), V(30., 0.5, 30.))];
        g.guards[1].b.p = V(0., 0., -1.);
        g.guards[1].face = Z * -1.;
        g.guards[1].role = crate::Role::Guard;
        g.b = body_at(V(0., 4.5, 0.));
        g.pitch = -1.2;
        g.yaw = 0.;
        g.attack(true);
        let mut looked = 0;
        for _ in 0..400 {
            g.tick(1. / 120., &[0; 512]);
            let Some(f) = g.finish.filter(|f| (IN + 0.03..OUT - 0.12).contains(&f.t)) else { continue };
            let up = Y;
            let marks = Marks { neck: f.neck, head: f.neck + up * 0.06, spine: up, ankle: O, second: None };
            let eye = view(&g);
            let world = Frame { turn: eye.turn, at: eye.at - eye.turn.rotate(own.head()) };
            let mut bones = body.bones(own.parents(), &own.pose(&street, None).pose);
            let blade = world.then(arms(&g, &marks, world, eye, own.grip(), &body.bind, &mut bones, false));
            let left = world.then(bones[Bone::L_ARM + 3]).at;
            assert!((left - f.neck).len() < 0.24, "left hand {} m away at {}", (left - f.neck).len(), f.t);
            // The point on the blade that should be at the skin.
            let skin = blade.at + blade.turn.rotate(Y) * DEEP;
            assert!((skin - f.neck).len() < 0.17, "blade {} m away at {}", (skin - f.neck).len(), f.t);
            looked += 1;
        }
        assert!(looked > 60);
    }
    fn body_at(p: V) -> crate::physics::Body {
        crate::physics::body(p)
    }
}

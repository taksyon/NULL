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
use crate::render::streak::{moments, only_fast, Row, LOW, TIP};
use crate::finisher::{Blow, Finish, IN, OUT, SPIKE};
use crate::tackle::{RISE, STAND};
use crate::poise::wrap;

/// Where the victim is, in the world.
#[derive(Clone, Copy)]
pub(super) struct Marks {
    neck: V,
    head: V,
    /// From the hips to the neck.
    spine: V,
    /// The ankle closer to the player.
    ankle: V,
    /// Where the arms begin, their left one first.
    arms: [V; 2],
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
/// Fist to the point where the blade enters: when the tip touches the skin, and when it is
/// all the way in.
const TOUCH: f32 = 0.60;
const DEEP: f32 = 0.17;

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
        let found = if g.haul.is_some() { 1. } else { smooth((g.leap + g.finish.map_or(0., |f| f.since)) / 0.12) };
        if real.is_some() && found >= 1. || g.poise.dive <= 0. && g.slicing() <= 0. && real.is_none() {
            return real;
        }
        let neck = raised::target(view(g));
        let air = Marks { neck, head: neck + Y * 0.06, spine: Y, ankle: neck, arms: [neck; 2], second: None };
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
            // Without strength their joints decide where the neck is, not a clip.
            let motion = Motion { limp: g.drooping(i), ..b.motion };
            let p = model.place(&self.library, &motion, &role, b.b.p, b.face, None);
            Some([Bone::NECK, Bone::HEAD, 0, Bone::CHEST, Bone::L_LEG + 2, Bone::R_LEG + 2, Bone::L_ARM + 1, Bone::R_ARM + 1].map(|bone| {
                let q = model.bind[bone].at;
                let row = |r: usize| {
                    let m = p[bone * 3 + r];
                    m[0] * q.0 + m[1] * q.1 + m[2] * q.2 + m[3]
                };
                V(row(0), row(1), row(2))
            }))
        };
        let [neck, head, hips, _, l, r, la, ra] = joints(g.clasped()?)?;
        let second = g.finish.and_then(|f| f.second).and_then(joints).map(|j| j[3]);
        let eye = g.eye();
        let ankle = if (l - eye).len() < (r - eye).len() { l } else { r };
        Some(Marks { neck, ankle, head, spine: (neck - hips).unit(), arms: [la, ra], second })
    }
}

/// How the neck will lie at the impact, seen from the eyes: what to add to where it is
/// now. The fall takes care of the rest of the way, the arm only has to be ready for it.
fn coming(g: &Game) -> V {
    let Some((i, _)) = g.pounce else { return O };
    let left = g.plunge.left.min(0.4);
    let mut fall = (g.b.v - g.pace_of(i)) * left;
    fall.1 = fall.1.min(0.);
    Y * (0.62 * (1. - g.low)) - fall
}

/// Where hands and blade belong right now. `eye` is the frame of the view: +Z ahead,
/// +X to the left. The blade is a frame with +Y towards its tip. `scene` is what happens
/// on their shoulders, nothing during the fall. `whole` is the body seen from outside.
fn plan(g: &Game, m: &Marks, eye: Frame, scene: Option<Finish>, whole: bool) -> (Grab, Frame) {
    // Two clocks: the blow goes through while the world stands still (finisher.rs).
    let (t, since, blow) = scene.map_or((-1., -1., Blow::Blade), |f| (f.t, f.since, f.blow));
    let lethal = scene.map_or(g.blade_out(), |f| !f.blow.bare());
    let from = |v: V| eye.at + eye.turn.rotate(v);
    let along = |v: V| eye.turn.rotate(v);
    let ahead = scene.map_or(g.dir().flat().unit(), |f| f.ahead);
    let right = V(-ahead.2, 0., ahead.0);
    let lying = 1. - smooth((m.spine.1 - 0.1) / 0.8);
    let neck = m.neck + if scene.is_none() { coming(g) } else { O };
    // The last tenth of a second before the impact.
    let strike = if scene.is_none() { g.striking() } else { 1. };

    // The left hand: stretched out during the leap, then on the collar.
    let collar = neck - right * 0.10 + Y * (0.05 + 0.04 * lying) - m.spine * 0.02;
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
    let arrive = smooth(strike);
    left = Grab {
        at: lerp(reach.at, left.at, arrive),
        fingers: lerp(reach.fingers, left.fingers, arrive).unit(),
        back: lerp(reach.back, left.back, arrive).unit(),
    };
    if let Some(chest) = m.second {
        // Point the wrist at the other one, fire, and come back.
        let w = smooth((t - SPIKE + 0.13) / 0.10) * (1. - smooth((t - SPIKE - 0.07) / 0.14));
        // Low and far to the side, so that the sleeve does not cover the view.
        let shoulder = from(V(0.24, -0.24, 0.16));
        let to = (chest - shoulder).unit();
        left = Grab {
            at: lerp(left.at, shoulder + to * 0.44, w),
            fingers: lerp(left.fingers, (to - Y * 0.25).unit(), w).unit(),
            back: lerp(left.back, Y, w).unit(),
        };
    }

    if !lethal && (scene.is_some_and(|f| f.rolls()) || g.pounce.is_some_and(|p| g.steep(p.0))) {
        return embrace(g, m, eye, scene, whole);
    }
    if !lethal {
        // The right fist comes down beside the neck with the whole weight behind it. Then
        // both hands keep them on the floor for a moment.
        let up = from(raised::fist(whole) + V(0.03, 0.02, 0.));
        let deep = smooth(since / IN);
        let hit = neck + right * 0.09 + Y * (0.17 - 0.08 * deep) - ahead * 0.10;
        let out = smooth((t - 0.38) / 0.22);
        let rest = from(V(-0.20, -0.30, 0.38));
        let hand = Grab {
            at: lerp(lerp(up, hit, strike * strike), rest, out),
            fingers: lerp(along(V(0.15, 0.55, 0.8)), (ahead * 0.72 - Y * 0.62 - right * 0.30).unit(), smooth(strike)).unit(),
            back: lerp(along(V(-0.45, 0.75, -0.5)), (Y * 0.62 + ahead * 0.55 + right * 0.55).unit(), smooth(strike)).unit(),
        };
        let away = smooth((t - 0.42) / 0.22);
        left.at = lerp(left.at, from(V(0.22, -0.30, 0.36)), away);
        let side = armor::cross(hand.fingers, hand.back * -1.).unit();
        return (left, Frame { turn: Quat::from_axes([hand.fingers, armor::cross(side, hand.fingers), side]), at: hand.at });
    }

    // The point beside the neck, behind the collarbone.
    let entry = neck + right * 0.085 - m.spine * 0.03 + Y * (0.02 + 0.05 * lying);
    // Straight down at first. With the victim on the floor it leans towards the
    // player, or the arm would have to reach over it.
    let into = lerp(ahead * 0.22 - Y * 0.95 - right * 0.12, ahead * 0.42 - Y * 0.85 - right * 0.10, lying).unit();
    let hold = |fist: V, tip: V| wield(eye, ahead, fist, tip);
    // Drawn back over the right shoulder, the tip already looking at the neck.
    let sway = if scene.is_none() { raised::sway(g) } else { O };
    let high = from(raised::fist(whole) + sway + if scene.is_none() { raised::flung(g) } else { O });
    let aim = if g.pounce.is_some() { lerp(m.neck, entry, smooth(strike)) } else { entry };
    let drawn = hold(high, aim - high);
    if scene.is_none() && g.pounce.is_none() {
        // The fall is over and there was nobody: down, and across the ground.
        let blade = slash(g, eye, drawn, g.plunge.cut, whole);
        let brace = Grab { at: from(V(0.24, -0.27, 0.36)), fingers: along(V(-0.15, -0.35, 1.)).unit(), back: along(V(0.2, 1., 0.2)).unit() };
        let w2 = g.slicing() * smooth(g.plunge.cut / 0.12);
        left.at = lerp(left.at, brace.at, w2);
        left.fingers = lerp(left.fingers, brace.fingers, w2).unit();
        left.back = lerp(left.back, brace.back, w2).unit();
        return (left, blade);
    }
    // The tip meets the skin at the very moment the boots do.
    let touch = hold(entry - into * TOUCH, into);
    if scene.is_none() {
        return (left, drawn.mix(touch, strike * strike));
    }
    if blow == Blow::Glance {
        // Skids over the plate and off to the right.
        let slip = smooth(since / 0.10);
        let off = hold(entry - into * 0.42 + right * 0.24 + Y * 0.06, right * 0.75 - Y * 0.35 + ahead * 0.5);
        return (left, touch.mix(off, slip));
    }
    // In up to the fist, with the whole weight of the body behind it.
    let deep = hold(entry - into * DEEP, into);
    let stab = (since / IN).clamp(0., 1.);
    let mut blade = touch.mix(deep, 1. - (1. - stab) * (1. - stab));
    // Out again: a quarter turn first, then torn up and to the side.
    let twist = smooth((t - OUT + 0.09) / 0.10);
    let pull = ((t - OUT) / 0.075).clamp(0., 1.);
    let pull = pull * (2. - pull);
    let free = hold(entry - into * 0.52 + right * 0.32 + Y * 0.04, (into - right * 0.55).unit());
    blade = blade.mix(free, pull);
    blade.turn = blade.turn.then(Quat::yaw(1.1 * twist * (1. - pull)));
    // On in the same swing, to the right and down. That shakes it clean.
    let flick = smooth((t - OUT - 0.065) / 0.13);
    let side = from(V(-0.34, -0.22, 0.44));
    let clean = hold(side, along(V(-0.75, -0.55, 0.45)));
    blade = blade.mix(clean, flick);
    // The other hand holds against it, then pushes off and lets go.
    let away = smooth((t - OUT - 0.08) / 0.18);
    left.at = lerp(left.at, from(V(0.24, -0.30, 0.34)), away);
    (left, blade)
}

/// The open right hand as [`arms`] wants it.
fn palm(g: Grab) -> Frame {
    let side = armor::cross(g.fingers, g.back * -1.).unit();
    Frame { turn: Quat::from_axes([g.fingers, armor::cross(side, g.fingers), side]), at: g.at }
}
/// Both arms around somebody, for the roll after a high fall (tackle.rs): one hand hooked
/// in over each shoulder. Halfway round they push, then one of them finds
/// the floor, and the player gets up.
fn embrace(g: &Game, m: &Marks, eye: Frame, scene: Option<Finish>, whole: bool) -> (Grab, Frame) {
    let from = |v: V| eye.at + eye.turn.rotate(v);
    let along = |v: V| eye.turn.rotate(v);
    let mix = |a: Grab, b: Grab, t: f32| Grab { at: lerp(a.at, b.at, t), fingers: lerp(a.fingers, b.fingers, t).unit(), back: lerp(a.back, b.back, t).unit() };
    // Wide open during the leap. `s` is 1 for the left hand.
    let open = |s: f32| {
        let q = raised::reach(whole);
        Grab { at: from(V(s * (q.0 + 0.07), q.1 + 0.03, q.2 - 0.02)), fingers: along(V(-0.10 * s, 0.25, 1.)).unit(), back: along(V(0.55 * s, 0.75, -0.25)).unit() }
    };
    let (t, since) = scene.map_or((-1., -1.), |f| (f.t, f.since));
    let ahead = scene.map_or(g.dir().flat().unit(), |f| f.ahead);
    // Up is towards their head, out is from them to the player, side is the player's left.
    let (up, out) = scene.map_or((Y, ahead * -1.), |f| {
        let p = f.pair(f.t);
        (p.up, p.out)
    });
    let side = armor::cross(up, out * -1.);
    let more = if scene.is_none() { coming(g) } else { O };
    // Whichever shoulder is on that side.
    let [a, b] = m.arms;
    let (l, r) = if (a - b).dot(side) >= 0. { (a + more, b + more) } else { (b + more, a + more) };
    // Over the shoulder, the fingers hooked in behind the collarbone.
    let over = Grab {
        at: r + out * 0.115 - up * 0.075 + side * 0.015,
        fingers: (up * 0.86 - out * 0.46 + side * 0.20).unit(),
        back: (out * 0.86 + up * 0.46 - side * 0.20).unit(),
    };
    // Around the other one, farther out and lower, the thumb inside.
    let around = Grab {
        at: l + side * 0.045 + out * 0.105 - up * 0.095,
        fingers: (up * 0.72 - out * 0.64 - side * 0.28).unit(),
        back: (out * 0.72 + up * 0.55 + side * 0.42).unit(),
    };
    let (mut over, mut around) = (over, around);
    if !whole && scene.is_some() && g.nodding < crate::tackle::FULL {
        // The eyes stay above them (HEAD MOVEMENT), so the hands do as well: they turn over
        // whoever is below, like a log.
        let mid = (l + r) * 0.5 - up * 0.06;
        let out = (eye.at - mid).unit();
        let side = along(X);
        let rolled = smooth(t / 0.18);
        let hand = |s: f32| Grab {
            at: mid + side * (0.15 * s) + out * 0.19,
            fingers: (armor::cross(side, out) * 0.85 - out * 0.45 - side * (0.25 * s)).unit(),
            back: (out * 0.85 + armor::cross(side, out) * 0.45 + side * (0.2 * s)).unit(),
        };
        (over, around) = (mix(over, hand(-1.), rolled), mix(around, hand(1.), rolled));
    }
    let strike = if scene.is_none() { g.striking() } else { 1. };
    let close = smooth(strike) * if scene.is_none() { 0.75 } else { 0.75 + 0.25 * smooth(since / 0.05) };
    let (mut left, mut right) = (mix(open(1.), around, close), mix(open(-1.), over, close));
    if let Some(f) = scene {
        // Away with them: both arms stretched, the palms against them for as long as they reach.
        let k = smooth((f.round(t) - 0.56) / 0.12);
        let p = f.pair(t);
        let calm = !whole && g.nodding < crate::tackle::FULL;
        let (up, out, side) = if calm { (f.ahead, Y, along(X)) } else { (up, out, side) };
        // Seen from outside straight away from the chest, for the eyes a bit higher.
        let (far, high) = if whole { (0.46, 0.02) } else { (0.36, 0.34) };
        let chest = if whole { p.neck + out * 0.27 } else { eye.at - up * 0.05 + out * -0.10 };
        let push = |s: f32| Grab {
            at: chest + side * (0.15 * s) - out * far + up * high,
            fingers: (up * 0.88 - out * 0.45 - side * (0.12 * s)).unit(),
            back: (out * 0.88 + up * 0.45 + side * (0.25 * s)).unit(),
        };
        (left, right) = (mix(left, push(1.), k), mix(right, push(-1.), k));
        // The left hand on the floor takes the weight, the right one comes up again.
        let down = smooth((t - RISE + 0.04) / 0.16) * (1. - smooth((t - STAND) / 0.16));
        let spot = from(V(0.26, 0., 0.36));
        let floor = V(spot.0, g.b.p.1 + 0.075, spot.2);
        // Only as far as an arm reaches.
        let shoulder = from(V(0.20, -0.20, 0.));
        let way = floor - shoulder;
        let lean = Grab { at: shoulder + way * (0.60 / way.len().max(0.60)), fingers: (f.tumble.wish - Y * 0.25 + side * 0.2).unit(), back: Y };
        left = mix(left, lean, down);
        let rest = |s: f32| Grab { at: from(V(0.21 * s, -0.30, 0.37)), fingers: along(V(-0.15 * s, 0.35, 0.9)).unit(), back: along(V(0.5 * s, 0.8, -0.3)).unit() };
        right = mix(right, rest(-1.), smooth((t - RISE) / 0.18));
        left = mix(left, rest(1.), smooth((t - STAND) / 0.16));
    }
    (left, palm(right))
}

/// The blade in the right fist, with the tip pointing somewhere. The hand is turned so that the
/// fingers point away from the elbow.
fn wield(eye: Frame, ahead: V, fist: V, tip: V) -> Frame {
    let y = tip.unit();
    let arm = (fist - eye.at - eye.turn.rotate(V(-0.20, -0.18, 0.))).unit();
    let z = (arm - y * arm.dot(y) + ahead * 0.02).unit();
    Frame { turn: Quat::from_axes([armor::cross(y, z * -1.), y, z * -1.]), at: fist }
}

/// Where the blade is `t` seconds into the cut at the end of a fall. `drawn` is where it was
/// held until then.
fn slash(g: &Game, eye: Frame, drawn: Frame, t: f32, whole: bool) -> Frame {
    let (fist, tip) = raised::stroke(t);
    // The whole body kneels lower than the eyes admit, and reaches farther.
    let fist = if whole { fist + V(0., -0.24, 0.05) * smooth(t / 0.10) } else { fist };
    let low = wield(eye, g.dir().flat().unit(), eye.at + eye.turn.rotate(fist), eye.turn.rotate(tip));
    drawn.mix(low, g.slicing() * smooth(t / 0.035))
}

/// The smear behind that cut, like the one behind every other.
pub(super) fn smear(g: &Game) -> Vec<Row> {
    let t = g.plunge.cut;
    if t > 0.24 || !g.blade_out() || g.finish.is_some() || g.pounce.is_some() || g.haul.is_some() {
        return Vec::new();
    }
    let eye = view(g);
    let mut rows: Vec<Row> = moments(t)
        .map(|ago| {
            let t = (t - ago).max(0.);
            let blade = slash(g, eye, wield(eye, g.dir().flat().unit(), eye.at + eye.turn.rotate(raised::fist(false)), eye.turn.rotate(raised::stroke(0.).1)), t, false);
            let point = |p: V| blade.at + blade.turn.rotate(p);
            let edge = smooth((t - 0.05) / 0.012) * (1. - smooth((t - 0.16) / 0.045));
            Row { low: point(LOW), tip: point(TIP), fast: edge, ago }
        })
        .collect();
    only_fast(&mut rows);
    rows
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
    let twist = wrap(twist) * 0.5 * w;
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
    if let Some(f) = g.finish.filter(|f| !f.over && f.since < 0.07 && g.slicing() > 0.) {
        // The cut had begun already when somebody turned out to be right there.
        let (_, b) = plan(g, marks, eye, None, whole);
        blade = b.mix(blade, smooth(f.since / 0.07));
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
    let Some(f) = g.finish.filter(|f| !f.rolls()) else { return };
    let w = smooth(f.since / 0.12) * f.weight * if f.blow == Blow::Glance { 0.5 } else { 1. };
    for (bone, by) in [(Bone::SPINE, 0.34), (Bone::SPINE1, 0.36), (Bone::CHEST, 0.28), (Bone::HEAD, -0.35)] {
        pose.bend(parents, bone, Quat::about(X, by * w));
    }
}

/// The same for the roll: stretched out in the dive, the legs pulled up a bit and one of them
/// swinging over, then one knee on the floor.
pub(super) fn tuck(g: &Game, parents: &[usize; BONES], pose: &mut Pose, idle: &Pose, kneel: &Pose) {
    let Some((_, w)) = g.sprawl() else { return };
    let f = g.rolling();
    let lying = f.map_or(0., |f| smooth(f.t / 0.12)) * w;
    let mut flat = idle.clone();
    let swing = f.map_or(0., |f| (f.round(f.t) * std::f32::consts::TAU).sin());
    for (leg, thigh, knee) in [(Bone::L_LEG, 0.42 + 0.30 * swing, 0.75), (Bone::R_LEG, 0.20 - 0.25 * swing, 0.45)] {
        flat.bend(parents, leg, Quat::about(X, -thigh));
        flat.bend(parents, leg + 1, Quat::about(X, knee));
        flat.bend(parents, leg + 2, Quat::about(X, 0.6));
    }
    for (bone, by) in [(Bone::SPINE1, 0.10), (Bone::CHEST, 0.12), (Bone::HEAD, -0.45)] {
        flat.bend(parents, bone, Quat::about(X, by));
    }
    *pose = pose.mix(&flat, lying.max(w * smooth(g.folded())));
    let knee = f.map_or(0., |f| f.on_a_knee());
    if knee > 0. {
        *pose = pose.mix(kneel, knee);
    }
}

/// The same for a body that lies there or dives head first: it looks past its own forehead.
pub(super) fn gaze(g: &Game) -> Frame {
    let Some(([feet, left, up, front], w)) = g.sprawl() else { return view(g) };
    let ahead = (up * 0.90 + front * 0.44).unit();
    let own = Frame { turn: Quat::from_axes([left, armor::cross(ahead, left), ahead]), at: feet + up * 1.60 + front * 0.12 };
    let w = if g.pounce.is_some() { g.folded() } else { w };
    view(g).mix(own, w)
}
/// The frame of the view, for [`arms`].
pub(super) fn view(g: &Game) -> Frame {
    let f = g.dir().flat().unit();
    let turn = Quat::yaw(f.0.atan2(f.2)).then(Quat::about(X, -g.pitch)).then(Quat::about(Z, g.upset()));
    Frame { turn, at: g.eye() }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            let Some(f) = g.finish.filter(|f| (IN + 0.03..OUT - 0.05).contains(&f.t)) else { continue };
            let up = Y;
            let marks = Marks { neck: f.neck, head: f.neck + up * 0.06, spine: up, ankle: O, arms: [O; 2], second: None };
            let eye = view(&g);
            let world = Frame { turn: eye.turn, at: eye.at - eye.turn.rotate(own.head()) };
            let mut bones = body.bones(own.parents(), &own.pose(&street, None).pose);
            let blade = world.then(arms(&g, &marks, world, eye, own.grip(), &body.bind, &mut bones, false));
            let left = world.then(bones[Bone::L_ARM + 3]).at;
            // That is the wrist. The fingers are on the collar.
            assert!((left - f.neck).len() < 0.27, "left hand {} m away at {}", (left - f.neck).len(), f.t);
            // The point on the blade that should be at the skin.
            let skin = blade.at + blade.turn.rotate(Y) * DEEP;
            assert!((skin - f.neck).len() < 0.17, "blade {} m away at {}", (skin - f.neck).len(), f.t);
            looked += 1;
        }
        assert!(looked > 30);
    }
    /// The eyes race towards the neck at 20 m/s, and in the last instant the hand must not
    /// stay behind: that would be one picture with a glove right in front of the lens.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_left_hand_stays_ahead_of_the_eyes_until_it_has_the_collar() {
        let own = super::super::arms::tests::arms().0;
        for up in [3.5, 5., 8., 14.] {
            let mut g = crate::finisher::tests::above(up);
            let street = g.clone();
            g.attack(true);
            let mut last: Option<V> = None;
            for _ in 0..300 {
                g.tick(1. / 120., &[0; 512]);
                if g.finish.is_some_and(|f| f.since > 0.1) {
                    break;
                }
                // Before that the arms are still on their way up.
                if g.finish.is_none() && (g.pounce.is_none() || g.leap < 0.25) {
                    continue;
                }
                let neck = g.finish.map_or(g.guards[0].b.p + Y * 1.434, |f| f.neck);
                let marks = Marks { neck, head: neck + Y * 0.06, spine: Y, ankle: O, arms: [O; 2], second: None };
                let eye = view(&g);
                let world = Frame { turn: eye.turn, at: eye.at - eye.turn.rotate(own.head()) };
                let mut bones = own.body.bones(own.parents(), &own.pose(&street, None).pose);
                arms(&g, &marks, world, eye, own.grip(), &own.body.bind, &mut bones, false);
                let hand = eye.inverse().then(world).then(bones[Bone::L_ARM + 3]).at;
                assert!(hand.2 > 0.40, "{up} m, {:.3} s before the blow: the hand is at {hand:?}", g.plunge.left);
                let step = last.map_or(0., |l| (hand - l).len());
                assert!(step < 0.13, "{up} m, {:.3} s before the blow: the hand jumps {step} m", g.plunge.left);
                last = Some(hand);
            }
            assert!(last.is_some() && g.finish.is_some(), "{up} m: nobody was hit");
        }
    }
    fn body_at(p: V) -> crate::physics::Body {
        crate::physics::body(p)
    }
}

//! How the player heaves a body off the shoulder: both arms, made of code instead of a
//! recorded clip, like Impulse in shove.rs.
//!
//! While FIRE is held both hands take hold of the weight next to the left ear and draw
//! it back. Letting go drives them forwards and up until the arms are straight, they
//! drift apart, sink, shake the strain out of the wrists and go home. The same path
//! serves the arms in front of the camera and those of the whole body.
use super::*;

/// How long it takes from letting go until the arms are free, and the last part of it.
pub(super) const HEFT: f32 = 0.74;
const HOME: f32 = 0.26;

/// One moment. For each hand where the wrist is (outwards on its own side, up, ahead of
/// the eye, in metres), then how far the palms have turned from "up and to the ear" to
/// "ahead", and how far the fingers are closed.
struct Key {
    at: f32,
    left: V,
    right: V,
    turn: f32,
    fist: f32,
}
const fn key(at: f32, left: V, right: V, turn: f32, fist: f32) -> Key {
    Key { at, left, right, turn, fist }
}
/// The first one is where the hands wait while FIRE is held.
const THROW: [Key; 8] = [
    key(0.00, V(0.215, -0.130, 0.270), V(-0.080, -0.215, 0.290), 0.0, 0.62),
    key(0.05, V(0.190, -0.085, 0.390), V(-0.020, -0.150, 0.430), 0.45, 0.40),
    key(0.12, V(0.130, -0.035, 0.560), V(0.085, -0.070, 0.560), 1.0, 0.0),
    key(0.19, V(0.145, -0.060, 0.565), V(0.110, -0.090, 0.560), 1.0, 0.0),
    key(0.34, V(0.200, -0.170, 0.470), V(0.180, -0.190, 0.460), 0.7, 0.15),
    key(0.44, V(0.215, -0.205, 0.420), V(0.200, -0.225, 0.415), 0.5, 0.35),
    key(0.56, V(0.215, -0.215, 0.390), V(0.205, -0.235, 0.390), 0.4, 0.30),
    key(0.74, V(0.200, -0.230, 0.370), V(0.200, -0.250, 0.380), 0.3, 0.35),
];

fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}

/// The keys above with a smooth way through them: the speed at each key is the one of
/// its neighbours, so the hands never stop in between.
fn moment(t: f32) -> (V, V, f32, f32) {
    let last = THROW.len() - 1;
    let t = t.clamp(0., THROW[last].at);
    let i = THROW.iter().rposition(|k| k.at <= t).unwrap_or(0).min(last - 1);
    let (a, b) = (&THROW[i], &THROW[i + 1]);
    let (before, after) = (&THROW[i.saturating_sub(1)], &THROW[(i + 2).min(last)]);
    let long = b.at - a.at;
    let s = (t - a.at) / long;
    let (s2, s3) = (s * s, s * s * s);
    let ease = |p: f32, q: f32, m: f32, n: f32| {
        p * (2. * s3 - 3. * s2 + 1.) + m * long * (s3 - 2. * s2 + s) + q * (3. * s2 - 2. * s3) + n * long * (s3 - s2)
    };
    let one = |f: fn(&Key) -> f32| {
        let m = if i == 0 { 0. } else { (f(b) - f(before)) / (b.at - before.at) };
        let n = if i + 1 == last { 0. } else { (f(after) - f(a)) / (after.at - a.at) };
        ease(f(a), f(b), m, n)
    };
    (
        V(one(|k| k.left.0), one(|k| k.left.1), one(|k| k.left.2)),
        V(one(|k| k.right.0), one(|k| k.right.1), one(|k| k.right.2)),
        one(|k| k.turn).clamp(0., 1.),
        one(|k| k.fist).clamp(0., 1.),
    )
}

/// The left hand on the leg of whoever hangs over the shoulder, while nothing is thrown.
const HOLD: V = V(0.225, -0.170, 0.290);

/// How much the left arm in front of the camera holds on to a body, 0..1. A power takes
/// it away for a moment.
pub(super) fn holds(p: &poise::Poise) -> f32 {
    smooth(p.carry) * smooth((p.cast - 0.45) / 0.3)
}
/// How much the arms belong to this gesture right now, 0..1.
pub(super) fn weight(p: &poise::Poise) -> f32 {
    let going = 1. - smooth((p.hurled - (HEFT - HOME)) / HOME);
    smooth(p.heft).max(if p.hurled < HEFT { going } else { 0. })
}

/// Put both arms of `pose` into the gesture. `eye` is where the eyes are on this body,
/// `pitch` how far they look up, `open` poses with an open left and an open right hand,
/// `held` how much the left hand holds on to the body before and after.
///
/// Works for the body seen from outside, whose hands have three fingers, and for the arms
/// in front of the camera with all five.
#[allow(clippy::too_many_arguments)]
pub(super) fn heft<const N: usize>(body: &BodyOf<N>, parents: &[usize; N], pose: &PoseOf<N>, open: [&PoseOf<N>; 2], eye: V, pitch: f32, held: f32, p: &poise::Poise) -> PoseOf<N> {
    let w = weight(p);
    if w.max(held) <= 0.001 {
        return pose.clone();
    }
    let t = if p.hurled < HEFT { p.hurled } else { 0. };
    let (left, right, turn, fist) = moment(t);
    let left = if p.hurled < HEFT { left } else { HOLD + (left - HOLD) * smooth(p.heft) };
    // Strain while it is held back, and loose wrists afterwards.
    let tremble = (p.clock * 47.).sin() * 0.0022 * p.heft * (p.hurled >= HEFT) as u8 as f32;
    let shake = (t * 34.).sin() * smooth((t - 0.26) / 0.1) * (1. - smooth((t - 0.44) / 0.2)) * 0.30;
    let mut q = pose.clone();
    for (arm, wrist, open) in [(Bone::L_ARM, left, open[0]), (Bone::R_ARM, right, open[1])] {
        let (upper, fore, hand) = (arm + 1, arm + 2, arm + 3);
        let fingers = arms::fingers::<N>(arm);
        let [index, rest] = [fingers[1][0], fingers[2][0]];
        // Start from the open hand, arm and all, and not from whatever the arm is doing:
        // its forearm may be turned the other way round, and then the twist further down
        // could flip from one side to the other.
        q.lay(open, arm, 1.);
        let out = body.bind[upper].at.0.signum();
        let view = Quat::about(X, -pitch);
        let goal = eye + view.rotate(V(wrist.0 * out, wrist.1 + tremble, wrist.2));
        // Two bones between the shoulder and the wrist, the elbow hanging down and out.
        let at = body.bones(parents, &q);
        let from = at[upper].at;
        let (one, two) = ((at[fore].at - from).len(), (at[hand].at - at[fore].at).len());
        let to = goal - from;
        let far = to.len().clamp((one - two).abs() + 0.03, (one + two) * 0.99);
        let to = to.unit();
        let along = (one * one - two * two + far * far) / (2. * far);
        let hang = V(0.75 * out, -1., -0.1);
        let hang = (hang - to * hang.dot(to)).unit();
        let elbow = from + to * along + hang * (one * one - along * along).max(0.).sqrt();
        q.bend(parents, upper, Quat::arc(at[fore].at - from, elbow - from));
        let at = body.bones(parents, &q);
        q.bend(parents, fore, Quat::arc(at[hand].at - at[fore].at, from + to * far - at[fore].at));
        // How the hand lies now, and how it should: holding something from below and
        // from the side, then pushing it away.
        let at = body.bones(parents, &q);
        let frame = |fingers: V, side: V| {
            let y = fingers.unit();
            let x = (side - y * side.dot(y)).unit();
            Quat::from_axes([x, y, cross(x, y)])
        };
        let hold = frame(V(-0.35 * out, 0.75, 0.45), V(-0.75 * out, -0.25, 0.35));
        let push = frame(V(0.10 * out, 0.95, 0.42), V(-out, 0.12, 0.));
        let limp = Quat::about(X, shake + 0.35 * smooth((t - 0.22) / 0.2));
        let goal = view.then(limp).then(hold.mix(push, smooth(turn)));
        let now = frame(at[rest].at - at[hand].at, at[index].at - at[rest].at);
        let twist = {
            let [x, y, z, s] = goal.then(now.inverse()).0;
            let axis = (at[hand].at - at[fore].at).unit();
            (axis, poise::wrap(2. * V(x, y, z).dot(axis).atan2(s)))
        };
        q.bend(parents, fore, Quat::about(twist.0, twist.1 * 0.6));
        let at = body.bones(parents, &q);
        let now = frame(at[rest].at - at[hand].at, at[index].at - at[rest].at);
        // A wrist does not turn as far as one might like.
        let rest_of_it = goal.then(now.inverse());
        q.bend(parents, hand, Quat::NONE.mix(rest_of_it, 0.8));
        let at = body.bones(parents, &q);
        let side = (at[index].at - at[rest].at).unit();
        let ahead = (at[rest].at - at[hand].at).unit();
        // Out of the palm: that way the fingers close, the little one furthest.
        let palm = cross(ahead, side) * out;
        let sign = cross(side, ahead).dot(palm).signum();
        for (finger, share) in fingers[1..].iter().zip([0.85, 1., 1.04, 1.1]) {
            for (&bone, more) in finger.iter().zip([1., 1.12, 0.65]) {
                q.bend(parents, bone, Quat::about(side, (0.10 + fist * 0.80) * share * more * sign));
            }
        }
    }
    let mut done = pose.clone();
    done.lay(&q, LEFT, w.max(held));
    done.lay(&q, RIGHT, w);
    done
}

/// The trunk and the knees of the whole body: back and to the side under the weight,
/// then all of it goes into the throw.
pub(super) fn sway(parents: &[usize; BONES], pose: &mut Pose, p: &poise::Poise) {
    let (back, ahead) = p.throw();
    if back.max(ahead.abs()) < 0.001 {
        return;
    }
    // Yaw turns to the left, a turn about X bends forwards.
    let turn = Quat::yaw(0.42 * back - 0.50 * ahead).then(Quat::about(X, -0.16 * back + 0.36 * ahead));
    for (bone, share) in [(Bone::SPINE, 0.3), (Bone::SPINE1, 0.35), (Bone::CHEST, 0.35)] {
        pose.bend(parents, bone, Quat::NONE.mix(turn, share));
    }
    pose.bend(parents, Bone::HEAD, Quat::NONE.mix(turn, 0.75).inverse());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_hands_push_ahead_and_nothing_jumps() {
        let arms = arms::tests::arms().0;
        let (body, parents, eye) = (&arms.body, arms.parents(), arms.head());
        let (rest, open) = (arms.pose(&super::super::tests::street(), None).pose, arms.open());
        let open = [&open[0], &open[1]];
        let mut p = poise::Poise::default();
        let mut hands = |hurled: f32, heft_: f32| {
            (p.hurled, p.heft) = (hurled, heft_);
            let q = heft(body, parents, &rest, open, eye, 0., 0., &p);
            assert!(q.turn.iter().all(|t| t.0.iter().all(|v| v.is_finite())));
            let b = body.bones(parents, &q);
            [b[Bone::L_ARM + 3].at - eye, b[Bone::R_HAND].at - eye]
        };
        let home = hands(99., 0.);
        let (held, out) = (hands(99., 1.), hands(0.13, 0.3));
        for k in 0..2 {
            assert!(out[k].2 > held[k].2 + 0.12, "{k}: {:?} {:?}", held[k], out[k]);
            assert!((hands(HEFT, 0.)[k] - home[k]).len() < 0.001);
        }
        let mut last = hands(0., 1.);
        for i in 1..100 {
            let now = hands(i as f32 / 120., (1. - i as f32 / 20.).max(0.));
            for k in 0..2 {
                assert!((now[k] - last[k]).len() < 0.06, "{i} {k}: {:?} {:?}", last[k], now[k]);
            }
            last = now;
        }
    }
}

//! The gesture of Impulse, made of code instead of a recorded clip.
//!
//! The other powers share one motion of the left arm. Impulse has its own: the open
//! palm draws back, slams forward with spread fingers, and the blow runs back through
//! the arm. The pull is the opposite: the hand reaches out, closes and drags.
//!
//! It starts from whatever pose the arm is in and ends there again. The arm is solved
//! from the wrist: given where the palm should be, bend shoulder and elbow to match.
use super::*;

/// How long the whole gesture takes, and its last part in which the arm goes home.
pub(super) const SHOVE: f32 = 0.62;
const HOME: f32 = 0.24;

/// One moment: where the wrist is (outwards, up, ahead of the eye, in metres), how far
/// the fingers are spread and how far they are closed.
struct Key(f32, V, f32, f32);
const PUSH: [Key; 7] = [
    Key(0.00, V(0.20, -0.22, 0.30), 0.0, 0.25),
    Key(0.07, V(0.185, -0.20, 0.25), 0.2, 0.35),
    Key(0.115, V(0.080, -0.105, 0.48), 1.0, 0.0),
    Key(0.16, V(0.115, -0.115, 0.35), 1.0, 0.0),
    Key(0.22, V(0.090, -0.110, 0.42), 0.9, 0.0),
    Key(0.38, V(0.095, -0.115, 0.41), 0.7, 0.05),
    Key(0.62, V(0.18, -0.20, 0.36), 0.2, 0.2),
];
const PULL: [Key; 6] = [
    Key(0.00, V(0.18, -0.20, 0.34), 0.3, 0.0),
    Key(0.08, V(0.085, -0.105, 0.48), 1.0, 0.0),
    Key(0.16, V(0.09, -0.110, 0.47), 0.8, 0.15),
    Key(0.36, V(0.17, -0.165, 0.30), 0.1, 0.9),
    Key(0.44, V(0.165, -0.160, 0.32), 0.0, 1.0),
    Key(0.62, V(0.18, -0.20, 0.34), 0.0, 0.7),
];

fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}

/// The keys above, with soft ways between them.
fn moment(keys: &[Key], t: f32) -> (V, f32, f32) {
    let next = keys.iter().position(|k| k.0 > t).unwrap_or(keys.len());
    let (Some(a), Some(b)) = (keys.get(next.wrapping_sub(1)), keys.get(next)) else {
        let k = if next == 0 { &keys[0] } else { &keys[keys.len() - 1] };
        return (k.1, k.2, k.3);
    };
    let s = smooth((t - a.0) / (b.0 - a.0));
    (a.1.mix(b.1, s), a.2 + (b.2 - a.2) * s, a.3 + (b.3 - a.3) * s)
}

/// Put the left arm of `pose` into the gesture, `t` seconds after it began. `eye` is
/// where the eyes are on this body and `pitch` how far they look up. `open` is any pose
/// with an open hand.
pub(super) fn shove(body: &Body, parents: &[usize; BONES], pose: &Pose, open: &Pose, eye: V, pitch: f32, t: f32, pull: bool) -> Pose {
    let w = pulse(t, 0.06, SHOVE, HOME);
    if w <= 0.001 {
        return pose.clone();
    }
    let (wrist, spread, fist) = moment(if pull { &PULL } else { &PUSH }, t);
    const ARM: usize = Bone::L_ARM + 1;
    const ELBOW: usize = ARM + 1;
    const HAND: usize = ARM + 2;
    // Thumb, index finger, and the other three as one. Each has two joints.
    let [thumb, index, rest] = [HAND + 1, HAND + 3, HAND + 5];

    let mut p = pose.clone();
    p.turn[thumb..rest + 2].copy_from_slice(&open.turn[thumb..rest + 2]);
    let out = body.bind[ARM].at.0.signum();
    let view = Quat::about(X, -pitch);
    let goal = eye + view.rotate(V(wrist.0 * out, wrist.1, wrist.2));

    // Two bones of known length between the shoulder and the wrist: the elbow is where
    // both reach, on the side that hangs down and outwards.
    let at = body.bones(parents, &p);
    let from = at[ARM].at;
    let (upper, lower) = ((at[ELBOW].at - from).len(), (at[HAND].at - at[ELBOW].at).len());
    let to = goal - from;
    let far = to.len().clamp((upper - lower).abs() + 0.02, (upper + lower) * 0.995);
    let to = to.unit();
    let along = (upper * upper - lower * lower + far * far) / (2. * far);
    let hang = V(0.55 * out, -1., -0.15);
    let hang = (hang - to * hang.dot(to)).unit();
    let elbow = from + to * along + hang * (upper * upper - along * along).max(0.).sqrt();
    p.bend(parents, ARM, Quat::arc(at[ELBOW].at - from, elbow - from));
    let at = body.bones(parents, &p);
    p.bend(parents, ELBOW, Quat::arc(at[HAND].at - at[ELBOW].at, from + to * far - at[ELBOW].at));

    // The palm faces ahead and the fingers point up. Measure how the hand lies now.
    let at = body.bones(parents, &p);
    let frame = |fingers: V, side: V| {
        let y = fingers.unit();
        let x = (side - y * side.dot(y)).unit();
        Quat::from_axes([x, y, cross(x, y)])
    };
    let now = frame(at[rest].at - at[HAND].at, at[index].at - at[rest].at);
    // The index finger lies on the inner side when the left palm looks away from us.
    let lean = if pull { 0.30 } else { -0.10 };
    let goal = view.then(frame(V(0.16 * out, 1., lean), V(-out, 0.16, 0.)));
    let turn = goal.then(now.inverse());
    // Half of the twist belongs to the forearm, or the wrist would look wrung out.
    let axis = (at[HAND].at - at[ELBOW].at).unit();
    let [x, y, z, s] = turn.0;
    let twist = 2. * V(x, y, z).dot(axis).atan2(s);
    // A little less, so that the launcher rolls outwards and lets us see the hand.
    p.bend(parents, ELBOW, Quat::about(axis, poise::wrap(twist) * 0.5 - 0.9 * out));
    let at = body.bones(parents, &p);
    let now = frame(at[rest].at - at[HAND].at, at[index].at - at[rest].at);
    p.bend(parents, HAND, goal.then(now.inverse()));

    // Fingers: apart while it pushes, closed while it drags.
    let [side, _, face] = goal.axes();
    // `face` looks at us or away, depending on the hand. The fingers close away from us.
    let ahead = view.rotate(Z);
    let face = face * face.dot(ahead).signum();
    let open = spread * 0.40;
    for (bone, by) in [(index, 0.5), (rest, -0.45), (thumb, 1.)] {
        p.bend(parents, bone, Quat::about(face, open * by * -out));
    }
    let curl = Quat::about(side, fist * 0.95 * cross(side, goal.axes()[1]).dot(ahead).signum());
    for bone in [index, rest, index + 1, rest + 1] {
        p.bend(parents, bone, curl);
    }
    let mut done = pose.clone();
    for b in Bone::L_ARM..Bone::L_ARM + 10 {
        done.turn[b] = pose.turn[b].mix(p.turn[b], w);
    }
    done
}

//! The player's hands on the keys of the grand piano.
//!
//! pianist.rs says which finger is on which key. Here the wrists are put in front of those
//! keys, and every finger is bent until its tip lies on the ivory: the two joints beyond the
//! knuckle bend together, as they do in real fingers, and just as far as the distance asks for.
//! So a key that goes down takes its finger along, whatever the hand does meanwhile.
use super::arms::{fingers, Arms, JOINTS, LEFT, RIGHT};
use super::clinch::put_hand;
use super::*;
use crate::pianist::{Hand, SPREAD};
use crate::piano::{beside, black, FOOT, HANDS, HEIGHT};

/// Where the tips lie on the white keys, thumb first: metres in from the front of the keys.
/// The middle finger is the longest.
const TIPS: [f32; 5] = [0.040, 0.060, 0.068, 0.062, 0.046];
/// How much farther in a hand goes for black keys, and how high these are.
const DEEPER: f32 = 0.032;
const TALL: f32 = 0.0115;
/// Fingers that do nothing are this high above the keys.
const HOVER: f32 = 0.012;
/// Half the thickness of a finger at its tip.
const PAD: f32 = 0.0075;
/// From the tip of the middle finger back to the wrist, and how high the wrist is.
const BACK: f32 = 0.150;
const ARCH: f32 = 0.066;

/// Are there hands on the keys? Until then the weapons are on their way down.
pub(super) fn playing(g: &Game) -> bool {
    g.piano.lean > HANDS
}
/// A place at the piano: to the right, up from the floor, and towards the player.
fn place(u: f32, h: f32, v: f32) -> V {
    V(FOOT.0 + v, FOOT.1 + h, FOOT.2 - u)
}
/// The shoulders of somebody who sits there. They face the piano, wherever the eyes look, and
/// are lower and farther back than usual: a sleeve is open where the shoulder ends, and
/// whoever looks aside would see into it.
pub(super) fn seat(eye: V, head: V) -> Frame {
    let turn = Quat::yaw(-std::f32::consts::FRAC_PI_2);
    Frame { turn, at: eye + turn.rotate(V(0., -0.10, -0.12) - head) }
}

/// Where the tip of finger `f` belongs.
fn goal(h: &Hand, f: usize, side: f32, clock: f32) -> V {
    let own = h.u + SPREAD[f] * side;
    let rest = place(own, HEIGHT + PAD + HOVER + TALL * h.deep
        // Never quite still, and no two alike.
        + 0.0016 * (clock * 1.3 + f as f32 * 1.9 + side).sin(), -0.022 - TIPS[f] - DEEPER * h.deep);
    let key = h.keys[f];
    if key == 0 {
        return rest;
    }
    // On a key it goes where the key is, as far as its own hand has got there.
    let lag = (h.to - h.u).clamp(-0.03, 0.03);
    let (tall, down, depth) = if black(key) { (TALL, 0.0085, -0.022 - 0.056 - 0.022) } else { (0., 0.010, -0.022 - TIPS[f] * 0.9) };
    let depth = if black(key) { depth - 0.25 * (TIPS[f] - 0.05) } else { depth - 0.010 * h.deep };
    let on = place(beside(key) - lag, HEIGHT + PAD + tall - down * h.press[f], depth);
    rest.mix(on, smooth(h.press[f] * 1.6))
}

/// Bend one finger so that its tip is at `tip`. `up` is where its knuckles bulge.
fn curl(bones: &mut [Frame; JOINTS], finger: &[usize], tip: V, up: V) {
    let [a, b, c] = [finger[0], finger[1], finger[2]];
    let (first, second) = (bones[b].at - bones[a].at, bones[c].at - bones[b].at);
    // The last bone has no joint at its end. It goes on as the one before, a little shorter.
    let last = bones[c].turn.then(bones[b].turn.inverse()).rotate(second) * 0.92;
    let long = [first.len(), second.len(), last.len()];
    let to = tip - bones[a].at;
    // The tip of a finger bent by `x` at its middle joint, as a drawing on paper.
    let bent = |x: f32| {
        let (s1, c1) = x.sin_cos();
        let (s2, c2) = (x * 1.62).sin_cos();
        let one = (long[0], 0f32);
        let two = (one.0 + long[1] * c1, -long[1] * s1);
        [one, two, (two.0 + long[2] * c2, two.1 - long[2] * s2)]
    };
    let far = |x: f32| bent(x)[2].0.hypot(bent(x)[2].1);
    let (mut low, mut high) = (0.05f32, 1.75f32);
    for _ in 0..14 {
        let x = (low + high) * 0.5;
        if far(x) > to.len() { low = x } else { high = x }
    }
    let p = bent(low);
    let along = to.unit();
    let up = (up - along * along.dot(up)).unit();
    // Turn the drawing so that its tip lies on the line to the goal.
    let (l, n) = (p[2].0.hypot(p[2].1).max(1e-4), p[2]);
    let (co, si) = (n.0 / l, n.1 / l);
    let spot = |q: (f32, f32)| along * (q.0 * co + q.1 * si) + up * (q.1 * co - q.0 * si);
    let [one, two, end] = p.map(spot);
    let at = bones[a].at;
    for (bone, was, now, place) in [(a, first, one, at), (b, second, two - one, at + one), (c, last, end - two, at + two)] {
        bones[bone].turn = Quat::arc(was.unit(), now.unit()).then(bones[bone].turn);
        bones[bone].at = place;
    }
}

/// Lay both hands on the keys. `world` is where the skeleton is, and `bones` have open hands.
pub(super) fn hands(g: &Game, world: Frame, bind: &[Frame; JOINTS], bones: &mut [Frame; JOINTS]) {
    let home = world.inverse();
    let local = |v: V| home.then(Frame { turn: Quat::NONE, at: v }).at;
    // They come up from the lap.
    let up = smooth((g.piano.lean - HANDS) / (1. - HANDS));
    for (hand, arm, side) in [(&g.piano.hands[0], LEFT, -1.), (&g.piano.hands[1], RIGHT, 1.)] {
        // The hand leans towards whichever finger strikes, and gives way a little.
        let struck: f32 = hand.press.iter().sum::<f32>().min(2.);
        let tilt: f32 = (0..5).map(|f| hand.press[f] * SPREAD[f]).sum::<f32>() * side;
        // For a wide chord the hand gets flatter, and moves over to help the short thumb.
        let far = (0..5).map(|f| if hand.keys[f] == 0 { 0. } else { (beside(hand.keys[f]) - hand.u).abs() * hand.press[f] }).fold(0., f32::max);
        let flat = smooth((far - 0.050) / 0.035);
        let middle = hand.u + (0.004 - 0.012 * flat) * side;
        let wrist = place(middle, HEIGHT + ARCH + TALL * hand.deep - 0.003 * struck - 0.016 * flat, -0.022 - TIPS[2] - DEEPER * hand.deep + BACK - 0.010 * flat);
        let lap = wrist + V(0.16, -0.34, 0.);
        let at = lap.mix(wrist, up) + Y * (0.05 * (4. * up * (1. - up)));
        let ahead = X * -1.;
        let right = Z * -1.;
        // Fingers point a little inwards, more so in front of the chest than far out.
        let inward = (0.10 - 0.55 * hand.u * side).clamp(-0.35, 0.35);
        let fingers_to = (ahead - right * (side * inward) - Y * 0.10).unit();
        let back = (Y + right * (side * 0.10 + tilt * 2.5) + ahead * 0.05).unit();
        let y = (back - fingers_to * fingers_to.dot(back)).unit() * -1.;
        let goal_hand = home.then(Frame { turn: Quat::from_axes([fingers_to, y, armor::cross(fingers_to, y)]), at });
        let out = home.turn.rotate((right * side - Y * 0.75).unit());
        put_hand(bones, bind, arm, goal_hand, O, out, 1., 0.24);
        let bulge = home.turn.rotate(back);
        let moved = at - wrist;
        for (f, joints) in fingers::<JOINTS>(arm).iter().enumerate() {
            let tip = local(goal(hand, f, side, g.poise.clock) + moved);
            // The thumb lies on its side: its joints bulge outwards, away from the fingers.
            let bulge = if f == 0 { home.turn.rotate((back * 0.55 - right * side).unit()) } else { bulge };
            curl(bones, joints, tip, bulge);
        }
    }
}

/// Both hands open, as the fingers begin.
pub(super) fn open(arms: &Arms) -> ArmPoseOf {
    let [left, right] = arms.open();
    let mut pose = left;
    pose.lay(&right, RIGHT, 1.);
    pose
}
type ArmPoseOf = PoseOf<JOINTS>;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every finger that plays touches its key, and no finger goes through the keyboard.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_tips_of_the_fingers_are_on_the_keys_they_strike() {
        let (hero, _) = super::super::tests::hero();
        let arms = hero.arms.as_ref().unwrap();
        let mut g = Game::new();
        g.piano.lean = 1.;
        for chord in [[48u8, 52, 55], [49, 54, 58], [50, 57, 62], [60, 64, 67], [66, 70, 73], [84, 88, 96]] {
            for (hand, side) in [(0, -1.), (1, 1.)] {
                g.piano.hands = crate::pianist::ready(chord[1] as i32 - [7, 21][hand]);
                chord.iter().for_each(|k| g.piano.hands[hand].strike(*k, side));
                (0..60).for_each(|_| crate::pianist::advance(&mut g.piano.hands, 1. / 120.));
                let eye = V(-6.42, 26.25, -44.25);
                let world = seat(eye, arms.head());
                let mut bones = arms.body.bones(arms.parents(), &open(arms));
                hands(&g, world, &arms.body.bind, &mut bones);
                let arm = [LEFT, RIGHT][hand];
                for (f, joints) in fingers::<JOINTS>(arm).iter().enumerate() {
                    let h = &g.piano.hands[hand];
                    let [b, c] = [joints[1], joints[2]].map(|j| bones[j]);
                    // The last bone, along the same axis as the one before it.
                    let axis = b.turn.inverse().rotate(c.at - b.at);
                    let tip = world.then(Frame { turn: Quat::NONE, at: c.at + c.turn.rotate(axis) * 0.92 }).at;
                    let low = FOOT.1 + HEIGHT - 0.012;
                    assert!(tip.1 > low, "{chord:?}, hand {hand}, finger {f}: {} m too low", low - tip.1);
                    if h.holds[f] {
                        let u = FOOT.2 - tip.2;
                        // A wide chord is a stretch, and a finger may end on the edge of its key.
                        let near = if chord[2] - chord[0] > 8 { 0.018 } else { 0.008 };
                        assert!((u - beside(h.keys[f])).abs() < near, "{chord:?}, hand {hand}, finger {f}: {:.3} beside its key", u - beside(h.keys[f]));
                    }
                }
            }
        }
    }
}

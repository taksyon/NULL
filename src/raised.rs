//! The blade raised in a fall, and the cut across the ground at the end of it.
//!
//! plunge.rs says when. This file says what it looks like, and like clinch.rs it makes
//! the poses out of numbers: a few places for the fist, with a soft way through them.
//! clinch.rs bends the arms until the hands are there, whatever pose they had before.
//!
//! The raised pose is the first frame of the scene on the victim's shoulders. That is
//! why nothing jumps when a fall finds somebody after all: the hands are already there.
use super::*;

/// Where the fist waits above the right side of the view: left, up, and ahead of the eyes
/// in metres. Seen from outside the whole arm goes up, over the shoulder.
pub(super) fn fist(whole: bool) -> V {
    if whole { V(-0.27, 0.30, 0.08) } else { V(-0.27, 0.150, 0.33) }
}
/// Nobody holds an arm perfectly still in the wind of a fall. Gone right before the
/// impact, where the scene takes over.
pub(super) fn sway(g: &Game) -> V {
    let wind = smooth(-g.b.v.1 / 9.) * (1. - g.hush()) * (1. - smooth(g.plunge.cut / 0.05).min(g.slicing()));
    let t = g.clock % 600.;
    V((t * 17.).sin() * 0.004 + (t * 5.3).sin() * 0.004, (t * 23.).sin() * 0.003 + (t * 7.1).sin() * 0.006, (t * 11.).sin() * 0.004) * wind
}
/// The open left hand reaches for whoever is down there.
pub(super) fn reach(whole: bool) -> V {
    if whole { V(0.16, -0.16, 0.50) } else { V(0.15, -0.13, 0.48) }
}
/// With nobody to aim at, the tip looks at a point below and ahead.
pub(super) fn target(eye: Frame) -> V {
    let ahead = eye.turn.rotate(Z).flat().unit();
    eye.at + eye.turn.rotate(Z) * 1.1 + ahead * 0.35 - Y * 0.75
}

/// One moment of the falling cut: seconds, the fist as above, and where the tip points.
struct Key(f32, V, V);
/// Down past the right knee, flat across the ground to the left, and to rest there.
const PATH: [Key; 5] = [
    Key(0.00, V(-0.27, 0.150, 0.33), V(0.25, -0.75, 0.6)),
    Key(0.09, V(-0.25, -0.08, 0.46), V(-0.22, -0.60, 0.76)),
    Key(0.16, V(-0.10, -0.17, 0.52), V(0.18, -0.40, 0.90)),
    Key(0.26, V(0.09, -0.19, 0.48), V(0.80, -0.26, 0.54)),
    Key(0.40, V(0.15, -0.21, 0.42), V(0.97, -0.20, 0.12)),
];
/// The fist and the tip `t` seconds into the cut. A curve through all the keys that does
/// not stop at any of them.
pub(super) fn stroke(t: f32) -> (V, V) {
    let last = PATH.len() - 1;
    if t >= PATH[last].0 {
        return (PATH[last].1, PATH[last].2.unit());
    }
    let i = PATH.iter().rposition(|k| k.0 <= t).unwrap_or(0).min(last - 1);
    let (a, b) = (&PATH[i], &PATH[i + 1]);
    let long = b.0 - a.0;
    let s = ((t - a.0) / long).clamp(0., 1.);
    let through = |get: &dyn Fn(&Key) -> V| {
        // Speed at a key: from the one before to the one after. At rest at both ends.
        let speed = |k: usize| {
            if k == 0 || k == last {
                return O;
            }
            (get(&PATH[k + 1]) - get(&PATH[k - 1])) * (1. / (PATH[k + 1].0 - PATH[k - 1].0))
        };
        let (s2, s3) = (s * s, s * s * s);
        get(a) * (2. * s3 - 3. * s2 + 1.)
            + speed(i) * (long * (s3 - 2. * s2 + s))
            + get(b) * (3. * s2 - 2. * s3)
            + speed(i + 1) * (long * (s3 - s2))
    };
    (through(&|k| k.1), through(&|k| k.2).unit())
}

/// Seen from outside: knees drawn up and the back bent over them while the fall lasts.
/// Right before the boots hit somebody the legs reach for them.
pub(super) fn body(g: &Game, parents: &[usize; BONES], pose: &mut Pose) {
    let scene = if g.staged() { 0. } else { 1. };
    let w = smooth(g.poise.dive) * scene;
    if w <= 0.001 {
        return;
    }
    let ground = if g.b.ground { smooth(g.poise.landed / 0.06) } else { 0. };
    let tuck = w * (1. - 0.55 * g.hush()) * (1. - smooth(g.plunge.cut / 0.10).min(g.slicing())) * (1. - ground);
    for (leg, k) in [(Bone::L_LEG, 1.), (Bone::R_LEG, 0.72)] {
        pose.bend(parents, leg, Quat::about(X, -1.05 * k * tuck));
        pose.bend(parents, leg + 1, Quat::about(X, 1.25 * k * tuck));
        pose.bend(parents, leg + 2, Quat::about(X, 0.35 * tuck));
    }
    for (bone, by) in [(Bone::SPINE, 0.12), (Bone::SPINE1, 0.14), (Bone::CHEST, 0.10)] {
        pose.bend(parents, bone, Quat::about(X, by * w));
    }
    // The right shoulder goes back with the raised arm.
    pose.bend(parents, Bone::CHEST, Quat::yaw(-0.22 * w));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cut starts where the raised blade is, and goes without a stop to the left.
    #[test]
    fn the_falling_cut_is_one_movement() {
        assert!((stroke(0.).0 - fist(false)).len() < 0.001);
        let mut last = stroke(0.);
        for i in 1..=80 {
            let now = stroke(i as f32 / 120.);
            assert!((now.0 - last.0).len() < 0.06 && now.1.dot(last.1) > 0.9, "{i}: {:?} {:?}", last, now);
            last = now;
        }
        assert!(stroke(0.12).0.1 < -0.1 && stroke(0.40).0.0 > 0.1);
    }
}

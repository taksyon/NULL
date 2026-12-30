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
/// On the way up the arm goes a little too far: it is thrown there, not lifted.
pub(super) fn flung(g: &Game) -> V {
    let up = g.poise.dive;
    V(-0.03, 0.06, -0.05) * (4. * up * (1. - up)).powi(2)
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
/// It has the beat of the cuts in cuts.rs. First the whole arm is torn back over the shoulder,
/// for three pictures. Then it is thrown across, three quarters of a metre in 0.06 s, with the
/// tip looking down at the ground it scrapes along. It is in the middle of the picture when
/// the boots meet the ground. Then it tears on past the left edge, turns around out there and comes to rest.
const PATH: [Key; 9] = [
    Key(0.000, V(-0.27, 0.150, 0.33), V(0.25, -0.75, 0.6)),
    Key(0.040, V(-0.36, 0.210, 0.27), V(-0.55, -0.36, 0.72)),
    Key(0.070, V(-0.33, 0.110, 0.38), V(-0.84, -0.34, 0.42)),
    Key(0.092, V(-0.19, 0.045, 0.48), V(-0.40, -0.50, 0.77)),
    Key(0.112, V(0.00, -0.010, 0.49), V(0.42, -0.52, 0.74)),
    Key(0.135, V(0.18, -0.060, 0.43), V(0.90, -0.34, 0.28)),
    Key(0.165, V(0.29, -0.110, 0.35), V(0.88, -0.30, -0.30)),
    Key(0.240, V(0.22, -0.150, 0.39), V(0.97, -0.10, 0.20)),
    Key(0.400, V(0.13, -0.195, 0.41), V(0.93, 0.08, 0.35)),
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

    /// The cut starts where the raised blade is and crosses the view in one go, as hard as
    /// every other cut and just when the boots are down.
    #[test]
    fn the_falling_cut_is_one_movement() {
        assert!((stroke(0.).0 - fist(false)).len() < 0.001);
        let mut last = stroke(0.);
        let (mut fast, mut across) = (0f32, 9.);
        for i in 1..=160 {
            let t = i as f32 / 240.;
            let now = stroke(t);
            let way = (now.0 - last.0).len();
            // Three pictures at 60 a second for the way across, and never two poses with nothing
            // in between.
            assert!(way < 0.065 && now.1.dot(last.1) > 0.85, "{t}: {:?} {:?}", last, now);
            fast = fast.max(way * 240.);
            if last.1.0 < 0. && now.1.0 >= 0. && t > 0.05 {
                across = t;
            }
            last = now;
        }
        assert!(fast > 9., "only {fast} m/s");
        assert!((0.09..0.115).contains(&across), "in the middle after {across} s");
        assert!(stroke(0.15).0.1 < -0.05 && stroke(0.40).0.0 > 0.1);
    }
}

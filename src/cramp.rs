//! What a current does to a body (arc.rs): every muscle pulls at once. The back bends
//! backwards, the head goes with it, the elbows come up and the fists close. On top of
//! that everything trembles, and every few tenths of a second a jerk runs through it.
//! The lights on the armour stutter, the eyelids flutter.
//!
//! All of it is laid over whatever the body was doing. `Motion::cramp` says how much.
use super::*;

/// Numbers that belong together: smooth noise -1..1, `rate` times a second.
fn tremble(t: f32, rate: f32, seed: f32) -> f32 {
    let x = t * rate + seed * 17.;
    let at = |n: f32| ((n * 127.1 + seed * 311.7).sin() * 43_758.547).rem_euclid(1.) * 2. - 1.;
    let (n, f) = (x.floor(), smooth(x.fract()));
    at(n) + (at(n + 1.) - at(n)) * f
}
/// The jerks: 1 at the start of each, and gone after a tenth of a second.
fn jerk(t: f32) -> f32 {
    const EVERY: f32 = 0.27;
    let n = (t / EVERY).floor();
    let luck = |k: f32| ((n * 91.7 + k).sin() * 43_758.547).rem_euclid(1.);
    let since = t - (n + 0.35 * luck(1.)) * EVERY;
    if since < 0. { 0. } else { (since / 0.018).min(1.) * (-since * 19.).exp() * (0.5 + 0.5 * luck(2.)) }
}
/// Turn a bone and all that hangs on it around its joint. `by` is an axis of the body (X
/// to its left, Y up, Z ahead) times an angle in radians.
fn bend(bones: &mut [Frame; BONES], parents: &[usize; BONES], joint: usize, by: V) {
    let angle = by.len();
    if angle < 1e-4 {
        return;
    }
    let (s, c) = (angle * 0.5).sin_cos();
    let n = by * (s / angle);
    let q = Quat([n.0, n.1, n.2, c]);
    let at = bones[joint].at;
    let mut hangs = [false; BONES];
    hangs[joint] = true;
    for i in joint..BONES {
        if i > joint {
            hangs[i] = hangs[parents[i]];
        }
        if hangs[i] {
            bones[i] = Frame { turn: q.then(bones[i].turn), at: at + q.rotate(bones[i].at - at) };
        }
    }
}

/// Lay the cramp over a posed body.
pub(super) fn seize(bones: &mut [Frame; BONES], parents: &[usize; BONES], m: &Motion, armed: bool) {
    let k = smooth(m.cramp);
    if k <= 0. {
        return;
    }
    let lying = matches!(m.act, Act::Fall | Act::Slung);
    let t = m.time;
    let jolt = jerk(t);
    let r = |rate: f32, seed: f32| tremble(t, rate, seed);
    // On the floor there is little room for the back to bend.
    let back = if lying { 0.35 } else { 1. } * k;
    let arch = back * (0.13 + 0.07 * r(3., 1.) + 0.16 * jolt);
    for (n, j) in [Bone::SPINE, Bone::SPINE1, Bone::CHEST].into_iter().enumerate() {
        let n = n as f32;
        bend(bones, parents, j, V(-arch + 0.022 * k * r(15., 2. + n), 0.05 * k * r(5., 5. + n), 0.05 * k * r(6., 8. + n)));
    }
    bend(bones, parents, Bone::NECK, V(-0.22 * back - 0.25 * jolt * k, 0.16 * k * r(4., 11.), 0.10 * k * r(7., 12.)));
    bend(bones, parents, Bone::HEAD, V(-0.20 * back + 0.06 * k * r(16., 13.), 0.08 * k * r(13., 14.), 0.06 * k * r(14., 15.)));
    // Both hands stay on a weapon, so those arms only tremble.
    let free = if armed { 0.12 } else if lying { 0.45 } else { 1. } * k;
    for (n, (arm, side)) in [(Bone::L_ARM, 1.), (Bone::R_ARM, -1.)].into_iter().enumerate() {
        let n = n as f32 * 9.;
        // Shoulders up, elbows out, forearms pulled in.
        bend(bones, parents, arm, V(0., 0., side * 0.12 * free));
        let out = side * (0.26 + 0.12 * r(3.3, 20. + n) + 0.20 * jolt);
        bend(bones, parents, arm + 1, V(0.05 * k * r(14., 21. + n), 0.12 * free * r(5., 22. + n), out * free));
        // The forearm turns towards its own shoulder.
        let (elbow, hand, shoulder) = (bones[arm + 2].at, bones[arm + 3].at, bones[arm + 1].at);
        let axis = armor::cross(hand - elbow, shoulder + Z * 0.22 - elbow);
        let curl = free * (1.25 + 0.25 * r(3.7, 23. + n) - 0.30 * jolt) + 0.05 * k * r(15., 24. + n);
        if axis.len() > 1e-4 {
            bend(bones, parents, arm + 2, axis.unit() * curl);
        }
        bend(bones, parents, arm + 3, V(0.12 * free * r(16., 25. + n), 0., 0.12 * free * r(15., 26. + n)));
    }
    // The knees give a little, and tremble against each other.
    let soft = if lying { 0.5 } else { 1. } * k;
    for (n, (leg, side)) in [(Bone::L_LEG, 1.), (Bone::R_LEG, -1.)].into_iter().enumerate() {
        let n = n as f32 * 7.;
        let give = soft * (0.14 + 0.08 * r(4., 40. + n) + 0.20 * jolt);
        bend(bones, parents, leg, V(-give, 0., side * (0.05 * soft + 0.03 * k * r(13., 41. + n))));
        bend(bones, parents, leg + 1, V(give * 2. + 0.04 * k * r(14., 42. + n), 0., 0.));
        bend(bones, parents, leg + 2, V(-give, 0., 0.));
    }
}
/// How far the fists are closed, 0..1.
pub(super) fn fists(m: &Motion) -> f32 {
    smooth(m.cramp * 1.6)
}
/// How dark the lights on somebody are while the current goes through them.
pub(super) fn dark(m: &Motion) -> f32 {
    if m.cramp <= 0.05 {
        return 0.;
    }
    if lamps::calm() {
        return 0.6 * m.cramp.min(1.);
    }
    // Off for a moment, on for a moment, never in step.
    let off = tremble(m.time, 21., 60.) * 0.6 + tremble(m.time, 9., 61.) * 0.6;
    smooth(off * 3. + 0.4) * 0.93 * m.cramp.min(1.)
}
/// Eyelids that flutter over eyes that roll up. `usual` is what the eyes would do else.
pub(super) fn eyes(m: &Motion, usual: [f32; 4]) -> [f32; 4] {
    if m.cramp <= 0. || matches!(m.act, Act::Fall | Act::Slung) {
        return usual;
    }
    let k = smooth(m.cramp);
    let shut = (0.45 + 0.75 * tremble(m.time, 17., 70.)).clamp(0., 1.);
    let [breath, lid, right, down] = usual;
    [breath * (1. - k), lid + (shut - lid) * k, right * (1. - k), down + (-0.011 - down) * k]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_cramp_bends_the_body_but_does_not_stretch_it() {
        let lib = Library::read(&assets::read("clips.nac")).unwrap();
        let bytes = assets::read("suit.nac");
        let a = Avatar::read(&bytes).unwrap();
        let body = Body { bind: a.bind, offset: a.offset, hip: a.hip, lift: a.lift };
        let parents = &lib.parents;
        let pose = lib.clips[0].frames[0].clone();
        let calm = body.bones(parents, &pose);
        for k in 0..60 {
            let m = Motion { cramp: 1., time: k as f32 * 0.07, act: Act::Stagger, ..Motion::default() };
            let mut bones = calm;
            seize(&mut bones, parents, &m, false);
            for i in 1..BONES {
                let long = |b: &[Frame; BONES]| (b[i].at - b[parents[i]].at).len();
                assert!((long(&bones) - long(&calm)).abs() < 1e-3, "bone {i}");
            }
            // The fists come up, the feet stay near the ground.
            assert!(bones[Bone::R_HAND].at.1 > calm[Bone::R_HAND].at.1 + 0.1, "{k}");
            assert!((bones[Bone::L_LEG + 2].at - calm[Bone::L_LEG + 2].at).len() < 0.35, "{k}");
            assert!((0. ..=1.).contains(&dark(&m)) && eyes(&m, [0.; 4])[1] <= 1.);
        }
        let mut same = calm;
        seize(&mut same, parents, &Motion::default(), false);
        assert!((same[Bone::HEAD].at - calm[Bone::HEAD].at).len() == 0.);
    }
}

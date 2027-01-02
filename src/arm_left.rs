//! The left arm in front of the camera: at rest, the launcher, and the powers.
//!
//! The clips come from tools/arm_left.py. This file only decides which of them are to be
//! seen right now and how much of each, from the least to the most urgent. What the hand
//! is up to, and since when, is counted in lefthand.rs. The right arm has its own file.
//!
//! Shots and powers begin right with the raised arm. Whatever the arm was doing before
//! goes on for a few hundredths of a second while the new gesture takes over. So the arm
//! never jumps, no matter which key follows which.
use super::*;
use crate::trigger::REACH;
use lefthand::{Deed, ROLL};

/// Order of the clips in null_left.nac.
#[derive(Clone, Copy)]
pub(super) enum Play {
    Rest,
    Low,
    Dash,
    Slide,
    /// Sneaking: closer to the body.
    Creep,
    /// Out of the way of a cut.
    Aside,
    Guard,
    Fire,
    /// The inside of the wrist, with the lights of the launcher.
    Show,
    /// Glitch, Overclock, Ghostwire and Blackout. Impulse is in shove.rs.
    Aim,
    Cast,
    Grab,
    Thread,
    Curtain,
    /// The ARC burns. The first picture is the arm held out, the second one pushed back.
    Arc,
    Shake,
    /// Small things a hand does when it has nothing to do. The order is that of
    /// lefthand.rs.
    Roll,
    /// The same as Fire up to the closing of the fist, but the launcher is empty.
    Dry = 20,
    Choke,
    /// One finger after the other, for pictures.
    Wave,
}
pub(super) const NAMES: [&str; 23] = [
    "rest", "low", "dash", "slide", "creep", "aside", "guard", "fire", "show", "aim", "cast", "grab", "thread", "curtain",
    "arc", "shake", "roll", "stretch", "rub", "glance", "dry", "choke", "wave",
];
const _: () = assert!(Play::Roll as usize + ROLL.len() == Play::Dry as usize);

/// Seconds the gestures take, all the way back to rest.
const SHOT: f32 = 2.0;
const GLITCH: f32 = 0.75;
const GRAB: f32 = 1.0;
const THREAD: f32 = 0.95;
const CURTAIN: f32 = 1.1;
const SHAKE: f32 = 0.85;

/// 1 from the start, and 0 at the end: how much of a gesture is left.
fn fading(t: f32, length: f32, release: f32) -> f32 {
    1. - smooth((t - length + release) / release)
}

/// How much a shot or a power still needs the arm, 1 from the very first moment on. Until
/// this is over neither a block nor a cut gets it.
fn urgent(was: &Deed) -> f32 {
    let cast = if was.power == 3 { fading(was.cast, shove::SHOVE, 0.24) } else { fading(was.cast, 0.65, 0.2) };
    fading(was.shot, REACH + 0.60, 0.25).max(cast)
}

/// How much of the arm a cut may take that began `swing` seconds ago. Nothing if the shot or
/// the power came later: the arm would dip away once more on its way back to rest.
fn yields(was: &Deed, swing: f32) -> f32 {
    if was.age() < swing {
        return 0.;
    }
    // Once the best part of the gesture is over, the blade does not have to wait for the rest.
    let hold = [0.28, 0.45, 0.45, 0.36, 0.50][was.power.min(4)];
    1. - fading(was.shot, REACH + 0.40, 0.2).max(fading(was.cast, hold, 0.2))
}

/// How much the left hand is busy with a shot, with a power other than Impulse, and with
/// Impulse. The long way back to rest does not count: a cut may push the arm aside there.
///
/// Two powers in a row are one long effort. Without what is left of the first one the arm
/// would hang loose for the very moment in which the second one begins, and in a sprint it
/// would drop by a hand's width and come up again at once.
pub(super) fn busy(p: &Poise) -> [f32; 3] {
    let of = |d: &Deed| {
        let cast = smooth(d.cast / 0.04) * fading(d.cast, 0.65, 0.2);
        let shove = pulse(d.cast, 0.06, shove::SHOVE, 0.24);
        let shot = smooth((d.shot - d.skip) / 0.02) * fading(d.shot, REACH + 0.60, 0.25);
        if d.power == 3 { [shot, 0., shove] } else { [shot, cast, 0.] }
    };
    let (now, was) = (of(&Deed::of(p)), of(&p.before));
    let left = 1. - smooth(Deed::of(p).age() / 0.10);
    std::array::from_fn(|i| 1. - (1. - now[i]) * (1. - was[i] * left))
}

/// How far the left arm pumps at a sprint, in radians: the upper arm, the forearm, and how
/// much lower the forearm is held all the while. The forearm turns against the upper arm, so
/// the launcher goes fore and aft more than up and down: a swing that lifted it laid it over
/// the bars of VITAL, FLUX and LIGHT at the top of every second step.
const PUMP: (f32, f32, f32) = (0.22, -0.16, 0.09);
/// How much lower the forearm is held while a sprint is in the air, in radians. A falling
/// body lets its arms trail upwards, and the launcher rose large into the lower left just
/// before the hand went down to brace a slide.
const AIRBORNE: f32 = 0.22;

impl Arms {
    fn left(&self, p: Play) -> &ClipOf<JOINTS> {
        &self.left.clips[p as usize]
    }
    /// The clip of a power and how long it is.
    fn gesture(&self, power: usize) -> Option<(&ClipOf<JOINTS>, f32)> {
        match power {
            0 => Some((self.left(Play::Cast), GLITCH)),
            1 => Some((self.left(Play::Grab), GRAB)),
            2 => Some((self.left(Play::Thread), THREAD)),
            4 => Some((self.left(Play::Curtain), CURTAIN)),
            _ => None,
        }
    }
    /// Lay the last shot and the last power over a pose, the newer one on top. `dash` is how
    /// fast the legs run: a sprint does not wait until the arm feels like coming down after
    /// a shot. A block and a cut take the arm back even sooner: `wait` is how much they
    /// want of it, and `swing` how long ago the cut was.
    fn deed(&self, pose: &ArmPose, was: &Deed, dash: f32, wait: [f32; 3]) -> ArmPose {
        let mut out = pose.clone();
        for shot in if was.shoots() { [false, true] } else { [true, false] } {
            if shot {
                let hurry = dash * smooth((was.shot - REACH - 0.35) / 0.35);
                let clip = self.left(if was.dud { Play::Dry } else { Play::Fire });
                out.lay(&clip.seconds(was.shot), LEFT, fading(was.shot, SHOT, 0.3) * (1. - hurry));
            } else if let Some((clip, length)) = self.gesture(was.power) {
                out.lay(&clip.seconds(was.cast), LEFT, fading(was.cast, length, 0.2));
            } else if was.cast < shove::SHOVE {
                out = shove::shove(&self.body, self.parents(), &out, &self.left(Play::Aim).at(0.), self.head(), 0., was.cast, was.inward);
            }
        }
        let [guard, aside, swing] = wait;
        out.lay(&self.left(Play::Guard).at(0.), LEFT, guard * (1. - urgent(was)));
        out.lay(&self.left(Play::Aside).at(0.), LEFT, aside * yields(was, swing));
        out
    }
    /// The same while the latest deed takes over. `under` is the arm as it was when the key
    /// was pressed.
    ///
    /// Mixing two moving poses can flip: a forearm that is turned by half a circle may go
    /// either way round, and which way is shorter can change from one picture to the next.
    /// So this looks only once, at the beginning, how far each bone is from where the
    /// gesture starts, and lets that distance melt away on top of the gesture.
    fn takeover(&self, pose: &ArmPose, under: &ArmPose, now: &Deed, dash: f32, wait: [f32; 3]) -> ArmPose {
        let start = self.deed(pose, &now.later(-now.age()), dash, wait);
        let mut out = self.deed(pose, now, dash, wait);
        let left = 1. - now.takeover();
        for b in arm_bones::<JOINTS>(LEFT, 0) {
            let away = under.turn[b].then(start.turn[b].inverse());
            out.turn[b] = Quat::NONE.mix(away, left).then(out.turn[b]);
        }
        out
    }

    /// The whole pose, of which only the left arm counts.
    pub(super) fn left_arm(&self, g: &Game, d: &Deeds) -> ArmPose {
        let p = &g.poise;
        let mut pose = self.left(Play::Rest).seconds(p.clock);
        pose.lay(&self.left(Play::Creep).at(0.), LEFT, d.sneak);
        // Something small to do.
        let (whim, t) = (p.whim, p.fidget);
        if let Some(length) = ROLL.get(whim).filter(|&&l| t < l) {
            let clip = &self.left.clips[Play::Roll as usize + whim];
            pose.lay(&clip.seconds(t), LEFT, smooth(t / 0.2) * fading(t, *length, 0.2) * p.leisure);
        }
        pose.lay(&self.left(Play::Dash).at(0.), LEFT, d.dash.max(Self::flight(g)));
        pose.lay(&self.left(Play::Slide).at(0.), LEFT, d.slide);
        let [shot, cast, _] = busy(p);

        // Choosing a round turns the wrist to show the lights of the launcher, with a short
        // shake, as if to settle the new round.
        if p.look > 0.001 {
            let mut show = self.left(Play::Show).at(0.);
            let t = 1.8 - g.picked;
            let shake = (t * 38.).sin() * (-t * 8.).exp();
            show.bend(self.parents(), LEFT + 2, Quat::about(Z, shake * 0.16));
            show.bend(self.parents(), LEFT + 3, Quat::about(X, shake * 0.12));
            pose.lay(&show, LEFT, smooth(p.look) * (1. - d.dash));
        }
        // The ARC has let go: the hand is shaken out once.
        if p.spent < SHAKE {
            pose.lay(&self.left(Play::Shake).seconds(p.spent), LEFT, p.strain * fading(p.spent, SHAKE, 0.2));
        }
        // A Glitch lets go of the aim. The hand stays up until the gesture has taken over.
        let aim = if p.power == 0 && p.cast < 0.1 { (p.aim * (14. * p.cast).exp()).min(1.) } else { p.aim };
        pose.lay(&self.left(Play::Aim).at(0.), LEFT, aim);

        // The latest shot or power takes over from the one before it, which may itself
        // have only just begun.
        let now = Deed::of(p);
        let wait = [p.guard, p.cuts.opened(p.swing) * Self::unhurried(g), p.swing];
        pose = if now.takeover() < 1. {
            // `before` stands still at the moment of the key, so the cut has to as well.
            let was = &p.before;
            let then = [wait[0], wait[1], wait[2] - now.age()];
            let mut under = self.deed(&pose, was, d.dash, then);
            if was.takeover() < 1. {
                under = self.takeover(&pose, &self.deed(&pose, &was.earlier(), d.dash, then), was, d.dash, then);
            }
            self.takeover(&pose, &under, &now, d.dash, wait)
        } else {
            self.deed(&pose, &now, d.dash, wait)
        };
        if g.arc.on > 0. {
            pose.lay(&self.current(p.clock), LEFT, smooth(g.arc.on));
        }
        // On the line of the grapple the arm is held out, and pushed back by its load.
        let line = smooth(g.grapple.arm);
        if line > 0. {
            pose.lay(&self.left(Play::Arc).at(0.35 + 0.5 * g.grapple.load.min(1.)), LEFT, line);
        }

        // The arm keeps hanging from the shoulder while it is held up after a shot.
        let deed = shot.max(cast).max(d.shove).max(p.aim).max(p.guard).max(smooth(p.dry)).max(smooth(g.arc.on)).max(line);
        // While the blade needs the room, only a little of that is left.
        let aside = p.cuts.opened(p.swing) * Self::left_spare(g);
        self.sway(g, d, &mut pose, (1. - deed) * (1. - 0.8 * aside));

        // Impulse counts as well: without it the arm that has let go of the rung hangs below
        // the picture for the whole push, and the power seems to come from nowhere.
        let busy = p.aim.max(cast).max(shot).max(d.shove).max(p.guard);
        pose.lay(&self.left(Play::Low).at(0.), LEFT, p.carry.max(d.hang * (1. - smooth(busy))));
        pose.lay(&self.left(Play::Choke).at(0.), LEFT, p.grab);
        // Fingers half closed, ready to hold on to somebody. clinch.rs moves the hand.
        pose.lay(&self.left(Play::Choke).at(0.), LEFT, g.clasp().max(g.slaughter()));
        pose
    }

    /// How much of a sprint is in the air, 0..1. The legs let go of the run there, but the
    /// arm with the launcher stays where the run held it: on its way up to rest it filled the
    /// lower left of the picture, only to go down again for the landing.
    fn flight(g: &Game) -> f32 {
        smooth(((g.motion.speed - 5.6) / 1.6).clamp(0., 1.)) * (1. - g.poise.footing) * (1. - smooth(g.poise.hung))
    }

    /// The arm hangs from the shoulder like something that has weight. The forearm swings
    /// a little later than the step, the hand later still, and the fingers last. Turning
    /// round leaves it behind for a moment. In a sprint it pumps against the other arm.
    fn sway(&self, g: &Game, d: &Deeds, pose: &mut ArmPose, w: f32) {
        let (m, p) = (&g.motion, &g.poise);
        let step = m.cycle * std::f32::consts::TAU;
        let pace = (m.speed / 6.).min(1.) * p.footing * w;
        let drag = (p.turn * 0.022).clamp(-0.12, 0.12) * w;
        let air = d.dash.max(Self::flight(g)) * (1. - p.footing) * (1. - d.slide);
        let fall = (p.rise * -0.010).clamp(-0.08, 0.10 * (1. - air)) * w;
        let bones = self.parents();
        let late = |by: f32| ((step - by).sin() * pace, ((step - by) * 2.).cos() * pace);
        let (a, b) = late(1.0);
        let loose = 1. - 0.6 * d.dash;
        pose.bend(bones, LEFT + 2, Quat::about(X, b * 0.026 * loose - fall).then(Quat::yaw(a * 0.034 * loose + drag)));
        let (a, b) = late(1.9);
        pose.bend(bones, LEFT + 3, Quat::about(X, b * 0.050 * loose - fall * 1.2).then(Quat::yaw(a * 0.045 * loose + drag * 0.8)));
        let (a, _) = late(2.6);
        for finger in &fingers::<JOINTS>(LEFT)[1..] {
            pose.bend(bones, finger[0], Quat::yaw((a * 0.05 * loose + drag) * 0.8));
        }
        if d.dash > 0.001 {
            // Down and back while the other fist is in front (PUMP in tools/arm_right.py).
            let pump = (step - FRONT).cos() * d.dash * w * (1. - d.slide) * p.footing;
            // Less far than the fist with the blade, and lower: at the top of a larger swing
            // the forearm with the launcher filled the lower left corner on every second
            // step and lay over the bars of VITAL and FLUX.
            pose.bend(bones, LEFT + 1, Quat::about(X, pump * PUMP.0));
            pose.bend(bones, LEFT + 2, Quat::about(X, pump * PUMP.1 - PUMP.2 * d.dash - AIRBORNE * air * w));
        }
        if d.slide > 0.001 {
            // The floor rattles the hand that skims it: two paces that never meet, and the
            // fingers a moment after the wrist.
            let rattle = |late: f32| ((p.lain - late) * 31.).sin() * 0.6 + ((p.lain - late) * 19.7).sin() * 0.4;
            let k = d.slide * w * smooth(p.lain / 0.12);
            pose.bend(bones, LEFT + 2, Quat::about(X, rattle(0.) * 0.012 * k));
            pose.bend(bones, LEFT + 3, Quat::about(X, rattle(0.02) * 0.030 * k));
            for finger in &fingers::<JOINTS>(LEFT)[1..] {
                pose.bend(bones, finger[0], Quat::about(X, rattle(0.045) * 0.04 * k));
            }
        }
        // Even an arm at rest is never quite still.
        let w = w * (1. - pace) * (1. - p.guard);
        let [a, b] = [0.3, 0.9].map(|late| drift(p.clock - late, 1.).map(|x| x * w));
        pose.bend(bones, LEFT + 2, Quat::about(X, a[0] * 0.009).then(Quat::yaw(a[1] * 0.010)));
        pose.bend(bones, LEFT + 3, Quat::about(X, b[0] * 0.022).then(Quat::yaw(b[1] * 0.018)));
    }

    /// The arm with the ARC in it. Nothing about it is still: the current shakes every
    /// finger at its own pace and pushes against the arm.
    fn current(&self, clock: f32) -> ArmPose {
        let noise = |k: f32| {
            let t = clock * std::f32::consts::TAU;
            ((t * (11.3 + k)).sin() + (t * (17.9 - k * 1.7)).sin() * 0.7 + (t * (29.3 + k * 0.9)).sin() * 0.4) / 2.1
        };
        let push = 0.55 + 0.25 * (clock * 5.3).sin() + 0.25 * noise(0.3);
        let mut pose = self.left(Play::Arc).at(push.clamp(0., 1.));
        let bones = self.parents();
        pose.bend(bones, LEFT + 2, Quat::about(X, noise(1.1) * 0.010).then(Quat::yaw(noise(2.3) * 0.010)));
        pose.bend(bones, LEFT + 3, Quat::about(X, noise(3.1) * 0.022).then(Quat::about(Z, noise(4.7) * 0.022)));
        for (f, finger) in fingers::<JOINTS>(LEFT).iter().enumerate() {
            let k = f as f32 * 1.37;
            pose.bend(bones, finger[0], Quat::about(X, noise(k) * 0.055));
            pose.bend(bones, finger[1], Quat::about(X, noise(k + 0.6) * 0.075));
        }
        pose
    }
    /// Whether a cut may push the left arm aside, as far as shots and powers do not matter:
    /// not while it aims, blocks, clicks, burns, or shows the round just chosen.
    fn unhurried(g: &Game) -> f32 {
        let p = &g.poise;
        1. - smooth(p.aim.max(p.look).max(p.guard).max(p.dry).max(g.arc.on).max(g.grapple.arm))
    }
    /// How much time the left arm has to keep the balance during a cut, 0..1. A new shot or
    /// power takes it away as softly as it takes over the arm.
    pub(super) fn left_spare(g: &Game) -> f32 {
        let (now, was) = (Deed::of(&g.poise), &g.poise.before);
        let (t, swing) = (now.takeover(), g.poise.swing);
        Self::unhurried(g) * (yields(&now, swing) * t + yields(was, swing - now.age()) * (1. - t))
    }

    /// The gesture of Overclock, Ghostwire or Blackout for the body as others see it, and
    /// how much of it. Both have the same bones, so one gesture serves both.
    pub(in super::super) fn power_outside(&self, p: &Poise) -> Option<(Pose, f32)> {
        let (clip, length) = self.gesture(p.power).filter(|_| p.power != 0)?;
        let over = clip.seconds(p.cast);
        let w = smooth(p.cast / 0.09) * fading(p.cast, length, 0.35);
        Some((Pose { turn: std::array::from_fn(|i| over.turn[i]), root: over.root }, w))
    }

    /// The same for a shot: the arm that is thrust at the target and the fist that closes.
    pub(in super::super) fn shot_outside(&self, p: &Poise) -> (Pose, f32) {
        let over = self.left(if p.dud { Play::Dry } else { Play::Fire }).seconds(p.shot);
        let w = smooth((p.shot - p.skip + 0.01) / 0.045) * fading(p.shot, SHOT, 0.7);
        (Pose { turn: std::array::from_fn(|i| over.turn[i]), root: over.root }, w)
    }

    /// How much the left hand has to do that cannot wait, even on a ladder.
    pub(super) fn left_busy(g: &Game, d: &Deeds) -> f32 {
        g.poise.aim.max(d.cast).max(d.shot).max(d.shove).max(g.poise.guard).max(smooth(g.arc.on.max(g.grapple.arm)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hero::tests::{hold, street};
    const DT: f32 = 1. / 120.;
    const HAND: usize = LEFT + 3;

    /// The left arm as it is drawn, seen from the eye: +X is left, +Y up, +Z ahead.
    fn bones(arms: &Arms, g: &Game) -> [Frame; JOINTS] {
        let mut b = arms.body.bones(arms.parents(), &arms.pose(g, None).pose);
        b.iter_mut().for_each(|f| f.at = f.at - arms.head());
        b
    }
    /// The end of the barrel, and the way it points.
    fn barrel(arms: &Arms, g: &Game) -> (V, V) {
        let bind = &arms.body.bind;
        let joints: Vec<V> = bind.iter().map(|f| f.at).collect();
        let seat = Frame { turn: Quat::from_axes(mount(&joints)), at: joints[HAND] };
        let f = bones(arms, g)[LEFT + 2].then(bind[LEFT + 2].inverse()).then(seat);
        (f.at + f.turn.rotate(arsenal::MUZZLE), f.turn.rotate(Z))
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_shot_leaves_from_the_barrel_and_the_barrel_points_ahead() {
        let (arms, _) = arms::tests::arms();
        let mut g = street();
        hold(&mut g, &[], 0.3, |_| {});
        g.attack(false);
        hold(&mut g, &[], 0.034, |_| {});
        let (port, way) = barrel(&arms, &g);
        assert!(way.2 > 0.75, "{way:?}");
        // The arms have a lens of their own (SLOPE in render.rs). What counts is where
        // things are on the screen, in halves of its height.
        let world = (Settings::default().fov.to_radians() * 0.5).tan();
        let to = g.muzzle() - g.eye();
        let (side, up, far) = (-to.dot(g.right()), to.1, to.dot(g.dir()));
        let spot = |x: f32, y: f32, z: f32, slope: f32| (x / (z * slope), y / (z * slope));
        let (hand, bolt) = (spot(port.0, port.1, port.2, 0.58), spot(side, up, far, world));
        let off = (hand.0 - bolt.0).hypot(hand.1 - bolt.1);
        assert!(off < 0.08, "the barrel is at {hand:?} on the screen, Game::muzzle at {bolt:?}");
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn no_gesture_jumps_and_all_of_them_end_at_rest() {
        let (arms, _) = arms::tests::arms();
        // What can happen: a shot, each power, another round, the ARC on and off.
        let begin = |g: &mut Game, what: usize| match what {
            0 => g.fire(),
            1..=5 => g.poise.casts(what - 1, false),
            6 => g.cycle(1),
            _ => {}
        };
        // The second one in the middle of the first, or right on its heels.
        for (first, second, gap) in [3, 8, 35].into_iter().flat_map(|gap| (0..64).map(move |i| (i / 8, i % 8, gap))) {
            let mut g = street();
            hold(&mut g, &[], 0.3, |_| {});
            let home = bones(&arms, &g)[HAND];
            let mut last = home;
            let mut arc: f32 = 0.;
            for i in 0..400 {
                match i {
                    10 => begin(&mut g, first),
                    _ if i == 10 + gap => begin(&mut g, second),
                    _ => {}
                }
                let burns = first == 7 && i < 10 + gap || second == 7 && (10 + gap..90).contains(&i);
                arc += (burns as u8 as f32 - arc) * 0.2;
                g.arc.on = if arc < 0.01 { 0. } else { arc };
                hold(&mut g, &[], DT * 1.5, |_| {});
                let now = bones(&arms, &g)[HAND];
                let (way, turn) = ((now.at - last.at).len(), last.turn.inverse().then(now.turn).0[3].abs().min(1.).acos() * 2.);
                // Only a shot may whip the hand round: out to the target, and back with the blow.
                let (far, most) = if g.poise.shot < 0.14 { (0.15, 2.2) } else { (0.085, 0.9) };
                assert!(way < far && turn < most, "{first} then {second} after {gap}, step {i}: {way} m, {turn} rad");
                last = now;
            }
            assert!((last.at - home.at).len() < 0.012, "{first} then {second} ends at {:?}, not {:?}", last.at, home.at);
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn legs_and_blocks_never_make_the_arm_jump() {
        const W: usize = 26;
        const SPACE: usize = 44;
        const SHIFT: usize = 225;
        let (arms, _) = arms::tests::arms();
        let mut g = street();
        hold(&mut g, &[W, SHIFT], 0.8, |_| {});
        let mut last = bones(&arms, &g)[HAND];
        // A shot and a jump in a sprint, then a shot out of a block.
        for i in 0..420 {
            match i {
                20 | 230 => g.fire(),
                200 => g.guard_up(true),
                _ => {}
            }
            let keys: &[usize] = if (110..125).contains(&i) { &[W, SHIFT, SPACE] } else { &[W, SHIFT] };
            hold(&mut g, if i < 180 { keys } else { &[] }, DT * 1.5, |_| {});
            let now = bones(&arms, &g)[HAND];
            assert!((now.at - last.at).len() < if g.poise.shot < 0.14 { 0.15 } else { 0.06 }, "step {i}: {} m", (now.at - last.at).len());
            last = now;
            if i == 105 {
                assert!(g.poise.shot > 0.65 && last.at.1 < -0.10, "the arm should be running again, not {:?}", last.at);
            }
            if i == 238 {
                assert!(last.at.1 > -0.13, "the shot leaves from a raised arm, not {:?}", last.at);
            }
        }
    }

    /// One power on the heels of another, in the middle of a sprint: the arm goes on from
    /// where it is and does not swing along with the legs in between.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_second_power_in_a_sprint_does_not_drop_the_arm() {
        let keys = [26, 225];
        let (arms, _) = arms::tests::arms();
        // At every point of a step, because the legs push up as well as down.
        for (first, second, wait) in [(2, 1, 0.40), (2, 4, 0.30), (0, 1, 0.42), (3, 4, 0.30), (1, 2, 0.35)].into_iter().flat_map(|(a, b, t)| (0..4).map(move |k| (a, b, t + 0.05 * k as f32))) {
            let mut g = street();
            hold(&mut g, &keys, 0.8, |_| {});
            g.poise.casts(first, false);
            hold(&mut g, &keys, wait, |_| {});
            let mut last = bones(&arms, &g)[HAND].at;
            g.poise.casts(second, false);
            for i in 0..8 {
                hold(&mut g, &keys, DT, |_| {});
                let now = bones(&arms, &g)[HAND].at;
                assert!((now - last).len() < 0.045, "{first} then {second} after {wait}, step {i}: {} m", (now - last).len());
                last = now;
            }
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_lazy_hand_looks_at_the_other_one_and_is_never_even() {
        let (arms, _) = arms::tests::arms();
        let mut g = street();
        hold(&mut g, &[], 0.3, |_| {});
        let b = bones(&arms, &g);
        let f = fingers::<JOINTS>(LEFT);
        // Out of the palm of the left hand: to the right.
        let (index, middle) = (b[f[1][0]].at, b[f[2][0]].at);
        let palm = armor::cross(middle - b[HAND].at, index - middle).unit();
        assert!(palm.0 < -0.75, "{palm:?}");
        // From the index to the little finger, each one is bent more than the one before.
        let bend: Vec<f32> = f[1..].iter().map(|k| (b[k[1]].at - b[k[0]].at).unit().dot((b[k[0]].at - b[HAND].at).unit())).collect();
        assert!(bend.windows(2).all(|w| w[0] > w[1] + 0.005), "{bend:?}");
    }

    /// On a ladder the left hand lets go for a power. With Impulse it used to drop below
    /// the picture until the push was over.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn impulse_on_a_ladder_pushes_with_the_open_palm_in_front_of_the_eyes() {
        let (arms, _) = arms::tests::arms();
        for route in [0, 1, 8] {
            let r = &pipes::ROUTES[route];
            let mut g = street();
            g.b.p = r.hang(r.foot.1 + 3.) + r.out * 0.1;
            g.b.ground = false;
            (g.yaw, g.pitch) = ((-r.out.0).atan2(r.out.2), 0.1);
            hold(&mut g, &[26], 0.35, |_| {});
            hold(&mut g, &[], 1., |_| {});
            assert!(g.holding(), "route {route}");
            g.poise.casts(3, false);
            let mut last = bones(&arms, &g)[HAND];
            let mut farthest = last;
            for i in 0..90 {
                hold(&mut g, &[], DT, |_| {});
                let now = bones(&arms, &g)[HAND];
                assert!((now.at - last.at).len() < 0.085, "route {route}, step {i}: {} m", (now.at - last.at).len());
                if now.at.2 > farthest.at.2 {
                    farthest = now;
                }
                last = now;
            }
            // The wrist of the push: 0.48 m ahead and a hand's width below the eyes.
            assert!(farthest.at.2 > 0.42 && farthest.at.1 > -0.16, "route {route}: the push went to {:?}", farthest.at);
        }
    }
}

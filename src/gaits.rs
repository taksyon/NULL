//! The recordings of people who walk and run, laid over whatever else they do.
//!
//! gaits.nac holds some thirty-five of them, from a stroll to a sprint, for men and for women. In
//! all of them the left foot lands at the beginning of the loop and the right one in the middle, so
//! any two can be mixed. src/tread.rs decides which two, how far the legs have got from standing to
//! walking, and where in the world the feet are. This file makes a body out of it:
//!
//! 1. `stride` puts the walk on top of the posture somebody has while standing. Arms and chest join
//!    in as far as they have nothing else to do.
//! 2. `follow` lets hips and chest come after the head.
//! 3. `ground` leans the body and bends the legs until the feet are where they belong.
//!
//! tools/actor_gaits.py makes the file. Without it everybody walks as they used to.
use super::*;
use crate::footwork::TAKES;
use crate::tread::{self, PACES};

pub(super) struct Gaits {
    clips: Vec<Clip>,
    /// Setting off and turning round, in the order of `TAKES` (footwork.rs). May be empty.
    takes: Vec<Clip>,
}

/// How far the chest and head take part in walking: fully, unless they have something else to do.
fn swings(act: Act) -> f32 {
    matches!(act, Act::Walk | Act::Run | Act::Idle) as u8 as f32
}
/// Whether the legs of an act may be replaced by steps.
fn steps(act: Act) -> f32 {
    (act.on_feet() && !matches!(act, Act::Sneak | Act::Prowl | Act::Stagger)) as u8 as f32
}
/// The same for a motion that changes from one act to the next.
fn during(m: &Motion, what: fn(Act) -> f32) -> f32 {
    let before = what(m.last);
    before + (what(m.act) - before) * smooth(m.blend)
}

impl Gaits {
    pub fn read(bytes: &[u8]) -> Result<Self, &'static str> {
        let names: Vec<&str> = PACES.iter().map(|p| p.name).collect();
        let (library, strides) = Library::strides(bytes, &names)?;
        for ((clip, pace), stride) in library.clips.iter().zip(&PACES).zip(strides) {
            // The simulation places the feet without seeing this file.
            if !clip.looped || (stride - pace.stride).abs() > 0.002 || clip.frames.len() % pace.laps as usize != 0 {
                return Err("gaits.nac does not go with tread.rs");
            }
        }
        Ok(Self { clips: library.clips, takes: Vec::new() })
    }
    /// The recordings of steps.nac as well.
    pub fn with(mut self, bytes: &[u8]) -> Result<Self, &'static str> {
        let names: Vec<&str> = TAKES.iter().map(|t| t.name).collect();
        let library = Library::strides(bytes, &names)?.0;
        // The simulation knows what the feet do without seeing this file.
        if library.clips.iter().zip(&TAKES).any(|(c, t)| c.looped || ((c.frames.len() - 1) as f32 / c.fps - t.seconds).abs() > 0.002) {
            return Err("steps.nac does not go with footwork.rs");
        }
        self.takes = library.clips;
        Ok(self)
    }
    /// Both files, as far as they are there.
    pub fn packed() -> Option<Self> {
        let walks = Self::read(&assets::find("gaits.nac")?).ok()?;
        Some(match assets::find("steps.nac") {
            Some(bytes) => walks.with(&bytes).ok()?,
            None => walks,
        })
    }
    /// The legs, and all that swings with them, at this moment.
    fn walk(&self, m: &Motion) -> Pose {
        let blend = m.tread.blend();
        let one = |i: usize| {
            let laps = PACES[i].laps as f32;
            let lap = if laps > 1. && m.tread.lap { 1. } else { 0. };
            self.clips[i].cycle((m.cycle + lap) / laps)
        };
        match blend.share {
            s if s < 0.01 => one(blend.of[0]),
            s if s > 0.99 => one(blend.of[1]),
            s => one(blend.of[0]).mix(&one(blend.of[1]), s),
        }
    }
    /// Put the walk on top of a posture.
    pub fn stride(&self, pose: &mut Pose, m: &Motion, cast: &Role) {
        let free = during(m, steps);
        let still = pose.clone();
        let much = m.tread.amount() * free;
        if much > 0.002 {
            Self::lay(pose, &still, self.walk(m), much, m, cast);
        }
        // What was recorded between standing and walking covers both.
        for (take, t, share) in m.tread.play.layers() {
            if share * free > 0.002 && !self.takes.is_empty() {
                let clip = &self.takes[take];
                let frame = clip.at(t * (clip.frames.len() - 1) as f32);
                if TAKES[take].turns() {
                    *pose = pose.mix(&Self::round(&still, &clip.frames[0], frame), share * free);
                } else {
                    Self::lay(pose, &still, frame, share * free, m, cast);
                }
            }
        }
    }
    /// The legs of somebody who turns round. Above the hips people go on with whatever they were
    /// doing, a telephone at the ear or a weapon in both hands. Only what the turn itself does to
    /// chest, head and arms is added, which is the difference to the `first` frame.
    fn round(still: &Pose, first: &Pose, mut now: Pose) -> Pose {
        let chest = |p: &Pose| p.spine().then(p.turn[Bone::SPINE1]);
        let bent = chest(&now).then(chest(first).inverse()).then(chest(still));
        for bone in Bone::SPINE1 + 1..Bone::L_LEG {
            now.turn[bone] = still.turn[bone].then(first.turn[bone].inverse()).then(now.turn[bone]);
        }
        now.turn[Bone::SPINE1] = now.spine().inverse().then(bent);
        now
    }
    /// Mix a body that moves its legs into a pose. `still` is what the same body does with its
    /// arms and its chest while it stands.
    fn lay(pose: &mut Pose, still: &Pose, mut walk: Pose, much: f32, m: &Motion, cast: &Role) {
        let under = pose.clone();
        let upper = during(m, swings);
        if upper < 0.999 {
            let whole = walk.clone();
            walk.carry_upper(still);
            for bone in Bone::SPINE1..Bone::L_LEG {
                walk.turn[bone] = walk.turn[bone].mix(whole.turn[bone], upper);
            }
        }
        *pose = under.mix(&walk, much);
        for (arm, side) in [(Bone::L_ARM, 1.), (Bone::R_ARM, -1.)] {
            // Both hands on the weapon stay there. Everybody else swings one arm a little
            // farther than the other, and both of them less with an umbrella up.
            let who = m.life.who as f32;
            let own = m.tread.mannered().arms * (1. + side * 0.12 * (who * 2.4).sin());
            let share = if cast.armed { 0. } else { (own * (1. - 0.35 * m.umbrella)).min(1.) };
            for bone in arm..arm + 10 {
                let goal = still.turn[bone].mix(walk.turn[bone], share);
                pose.turn[bone] = under.turn[bone].mix(goal, much);
            }
        }
    }
}

/// How far behind the ankle a heel touches the floor, in metres.
const HEEL: f32 = 0.05;
/// How far above the floor the women of the collection were recorded, in metres.
const HIGH: f32 = 0.0245;
/// The farthest that hips go down so that both feet reach the floor, in metres.
const GIVE: f32 = 0.09;

/// How much of what tread.rs knows applies to this body.
fn valid(m: &Motion) -> f32 {
    m.tread.hold * on_feet(m) * m.limp.map_or(1., |d| 1. - d.share)
}

/// Turn the hips to where the legs go. The chest goes half of the way, unless it aims.
pub(super) fn follow(m: &Motion, parents: &[usize; BONES], pose: &mut Pose, yaw: f32) {
    let wide = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let hips = wide(m.tread.hips - yaw) * valid(m);
    pose.twist(hips);
    let chest = during(m, |a| !matches!(a, Act::Aim | Act::Strike | Act::Stagger) as u8 as f32);
    // Sidestepping, the chest keeps looking ahead.
    let late = wide(m.tread.hips - yaw - m.heading) * valid(m) * chest * 0.45 * (1. - m.tread.play.amount());
    pose.bend(parents, Bone::SPINE1, Quat::yaw(late));
    pose.bend(parents, Bone::NECK, Quat::yaw(-late));
}

/// Lean the body, and bend the legs until both feet are where they stand in the world. `size` is
/// how much larger than the recorded skeleton this one is in the leg.
pub(super) fn ground(m: &Motion, bones: &mut [Frame; BONES], bind: &[Frame; BONES], yaw: f32, size: f32, scale: f32) {
    let much = valid(m);
    if much < 0.002 {
        return;
    }
    // How much of the legs is a recording that knows where its feet are.
    let played = m.tread.play.amount();
    let world = Quat::yaw(yaw).inverse();
    let legs = [Bone::L_LEG, Bone::R_LEG];
    let mut goals = [O; 2];
    let mut full = [0.; 2];
    let mut lowest = 9f32;
    for ((goal, long), (foot, leg)) in goals.iter_mut().zip(&mut full).zip(m.tread.feet.iter().zip(legs)) {
        let (ankle, toe) = (bones[leg + 2].at, bones[leg + 3].at);
        let turn = Quat::yaw(foot.yaw - m.tread.hips);
        // Every body has shoes of its own. These are points of the sole, against its joint.
        let sole = |bone: usize, z: f32| bones[bone].turn.rotate(bind[bone].turn.inverse().rotate(Y * -bind[bone].at.1 + Z * z));
        let heel = sole(leg + 2, -HEEL);
        let (back, ball) = (ankle.1 + heel.1, toe.1 + sole(leg + 3, 0.).1);
        let gap = back.min(ball).min(toe.1 + sole(leg + 3, 0.05).1);
        let near = smooth(1. - foot.swing / 0.22).max(smooth((foot.swing - 0.72) / 0.25));

        // In the air, and for whoever only stands: the way the recorded foot goes, moved to where
        // this one belongs, whichever way the body has turned meanwhile.
        let here = world.rotate(foot.at) * (1. / scale);
        let mut there = here + turn.rotate((ankle - world.rotate(foot.drawn) * size).flat()) * (1. - played);
        // On the ground nothing is left to the recording but the angle of the sole. It turns on
        // the heel until it lies flat, and then on the ball.
        // Which way it points is told by the axis it rolls about: a foot on its toes has no front.
        let across = turn.rotate(bones[leg + 2].turn.rotate(bind[leg + 2].turn.inverse().rotate(X))).flat().unit();
        let along = V(-across.2, 0., across.0);
        let flat = bind[leg + 3].at - bind[leg + 2].at;
        let on_heel = here - along * HEEL - turn.rotate(heel.flat());
        let on_ball = here + across * flat.0 + along * flat.2 - turn.rotate((toe - ankle).flat());
        let held = on_ball + (on_heel - on_ball) * smooth((ball - back) / 0.02);
        // Between a run and a sprint the two recordings do not agree about when a foot leaves. If
        // it is well on its way in them, it is not called back.
        let gone = smooth(((held - there).len() - 0.05) / 0.10);
        // Whoever only stands may lift a foot because the recording does. While it lies flat, it
        // lies where it is.
        let rests = 1. - smooth((back.max(ball) - 0.012) / 0.02);
        there = there + (held - there) * (near * (1. - gone) * smooth(m.tread.amount() * 4.).max(played).max(rests));
        *goal = ankle + ((there - ankle).flat() + Y * (foot.up / scale)) * much;
        // The lowest point of a sole that carries touches the floor, and none is ever below it.
        let pull = if gap < 0. { gap } else { gap * near * (1. - smooth((gap - 0.03) / 0.04)) };
        goal.1 -= pull * much;
        lowest = lowest.min(gap);
        let whole = (bind[leg].at - bind[leg + 1].at).len() + (bind[leg + 1].at - bind[leg + 2].at).len();
        // As straight as the recording has it, or almost straight: a knee never snaps.
        *long = (ankle - bones[leg].at).len().clamp(whole * 0.975, whole * 0.997);
    }
    // The body leans around the point it stands on, as a whole.
    let [ahead, left] = m.tread.lean.map(|a| a * much);
    let lean = Quat::about(X, ahead).then(Quat::about(Z, -left));
    let high = if m.tread.woman() { lowest.clamp(0., HIGH * size) } else { 0. };
    let push = X * (m.tread.shift() * much) - Y * ((m.tread.dip() + high) * much);
    for bone in bones[..].iter_mut() {
        bone.at = lean.rotate(bone.at) + push;
        bone.turn = lean.then(bone.turn);
    }
    let mut drop = 0f32;
    for ((goal, long), leg) in goals.iter().zip(full).zip(legs) {
        let to = *goal - bones[leg].at;
        let tall = (long * long - to.flat().dot(to.flat())).max(0.04).sqrt();
        drop = drop.max(-to.1 - tall);
    }
    // Nobody goes down on their knees for a foot that is far behind. The heel comes up instead.
    drop = GIVE * (1. - (-drop / GIVE).exp());
    for bone in bones.iter_mut() {
        bone.at.1 -= drop;
    }
    let level = lean.inverse();
    for ((goal, foot), leg) in goals.iter().zip(&m.tread.feet).zip(legs) {
        let wide = (foot.yaw - m.tread.hips + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let turn = wide * much;
        // The knee looks half as far to the side as the toes do.
        let hip = bones[leg].at;
        let half = Quat::yaw(turn * 0.5);
        for k in 0..4 {
            let bone = &mut bones[leg + k];
            bone.at = hip + half.rotate(bone.at - hip);
            bone.turn = half.then(bone.turn);
        }
        // A foot that is only moved over peels off the floor over the ball, and lands on the heel.
        let front = Quat::yaw(m.tread.hips - yaw + turn);
        let peel = (foot.up / tread::HEIGHT).min(1.) * 0.45 * if foot.swing > 0. { (1. - 1.5 * foot.swing).max(-0.3) } else { -0.3 } * (1. - m.tread.amount()) * (1. - played) * much;
        let ankle = bind[leg + 2].at;
        let on = front.rotate(if peel > 0. { (bind[leg + 3].at - ankle).flat() } else { Z * -HEEL }) - Y * ankle.1;
        stride_to(bones, bind, leg, *goal + on - Quat::about(front.rotate(X), peel).rotate(on));
        // The sole keeps the angle to the floor that it was recorded with.
        let ankle = bones[leg + 2].at;
        let flat = half.then(level).then(half.inverse());
        let flat = Quat::about(half.inverse().rotate(front.rotate(X)), peel).then(flat);
        for k in 2..4 {
            let bone = &mut bones[leg + k];
            bone.at = ankle + flat.rotate(bone.at - ankle);
            bone.at = ankle + half.rotate(bone.at - ankle);
            bone.turn = half.then(flat).then(bone.turn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{each, library};
    use super::*;
    const DT: f32 = 1. / 120.;

    fn all() -> Library {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        lib.gaits = assets::find("gaits.nac").map(|b| Gaits::read(&b).unwrap());
        lib.gaits = lib.gaits.map(|g| match assets::find("steps.nac") {
            Some(b) => g.with(&b).unwrap(),
            None => g,
        });
        lib
    }
    /// What the soles of somebody do on a way through the world.
    #[derive(Default, Debug)]
    struct Soles {
        /// Millimetres a sole slides for every step, on average and at worst.
        slid: f32,
        worst: f32,
        /// The farthest that any joint of the legs moves against the body in one step of the
        /// simulation, in metres, and the most a knee changes its angle, in radians.
        jerk: f32,
        snap: f32,
        steps: usize,
        /// How low and how high the lower one of the two soles gets, in metres.
        low: f32,
        high: f32,
    }
    /// Walk somebody along a way: at every moment the pace, the direction, and what they do.
    fn walk(lib: &Library, body: &Body, role: &Role, manner: u8, seconds: f32, way: impl Fn(f32) -> (f32, f32, Act)) -> Soles {
        let life = motion::Life { who: 7, ..Default::default() };
        let mut m = Motion { life, blend: 1., ..Motion::default() };
        m.tread.manner = manner;
        let (mut p, mut v, mut yaw) = (O, O, way(0.).1);
        let mut out = Soles { low: 9., high: -9., ..Soles::default() };
        let mut spot: [Option<(V, f32)>; 2] = [None; 2];
        let mut before: Option<([V; 6], [f32; 2])> = None;
        for i in 0..(seconds / DT) as usize {
            let (pace, to, act) = way(i as f32 * DT);
            // Whoever is idle is calm, and turns without haste.
            let rate = if act == Act::Idle { m.tread.unhurried(to - yaw, 5., DT) } else { 5. };
            let turn = (to - yaw).clamp(-rate * DT, rate * DT);
            yaw += turn;
            let dir = V(to.sin(), 0., to.cos());
            v = v + (dir * crate::ai::setting_off(pace, v) - v) * (DT * if pace > 0. { 9. } else { 10. });
            p = p + v * DT;
            let face = V(yaw.sin(), 0., yaw.cos());
            m.set(act);
            m.advance(v * DT, face, DT);
            let palette = body.place(lib, &m, role, p, face, None);
            let at = |bone: usize| carried(&palette, bone, body.bind[bone].at);
            let mut joints = [O; 6];
            let mut knees = [0.; 2];
            let mut lower = 9f32;
            for (f, leg) in [Bone::L_LEG, Bone::R_LEG].into_iter().enumerate() {
                let (hip, knee, ankle, toe) = (at(leg), at(leg + 1), at(leg + 2), at(leg + 3));
                for (k, q) in [knee, ankle, toe].into_iter().enumerate() {
                    joints[f * 3 + k] = Quat::yaw(yaw).inverse().rotate(q - p);
                }
                knees[f] = (knee - hip).unit().dot((ankle - knee).unit()).clamp(-1., 1.).acos();
                lower = lower.min(toe.1 - body.bind[leg + 3].at.1 * role.scale).min(ankle.1 - body.bind[leg + 2].at.1 * role.scale);
                // A sole that lies flat carries weight. While the heel comes up the ball turns.
                let flat = toe.1 - body.bind[leg + 3].at.1 * role.scale < 0.012 && ankle.1 - body.bind[leg + 2].at.1 * role.scale < 0.022;
                match (&mut spot[f], flat) {
                    (Some((last, sum)), true) => {
                        *sum += (toe - *last).flat().len() * 1000.;
                        *last = toe;
                    }
                    (Some((_, sum)), false) => {
                        (out.slid, out.worst, out.steps) = (out.slid + *sum, out.worst.max(*sum), out.steps + 1);
                        spot[f] = None;
                    }
                    (None, true) => spot[f] = Some((toe, 0.)),
                    _ => {}
                }
            }
            (out.low, out.high) = (out.low.min(lower), out.high.max(lower));
            if let Some((was, bent)) = before {
                for (a, b) in was.iter().zip(&joints) {
                    out.jerk = out.jerk.max((*a - *b).len());
                }
                for (a, b) in bent.iter().zip(&knees) {
                    out.snap = out.snap.max((a - b).abs());
                }
            }
            before = Some((joints, knees));
        }
        out.slid /= out.steps.max(1) as f32;
        out
    }

    /// The ways everybody goes: straight on, round corners, off and to a stop, on the spot.
    fn ways(speed: f32) -> [(&'static str, f32, Box<dyn Fn(f32) -> (f32, f32, Act)>); 6] {
        let act = if speed > 3. { Act::Run } else { Act::Walk };
        [
            ("straight on", 6., Box::new(move |t| if t < 0.5 { (0., 0., Act::Idle) } else { (speed, 0., act) })),
            ("round corners", 8., Box::new(move |t| (speed, [0., 1.57, 0.4, -0.8][(t / 2.) as usize % 4], act))),
            ("off and to a stop", 9., Box::new(move |t| if t % 3. < 1.7 { (speed, 0., act) } else { (0., 0., Act::Idle) })),
            ("on the spot", 8., Box::new(move |t| (0., [0., 1.57, 0.4, -2.][(t / 2.) as usize % 4], Act::Alert))),
            ("round without haste", 15., Box::new(move |t| (0., [0., 1.57, 0.4, -2., -0.3, 2.8][(t / 2.5) as usize % 6], Act::Idle))),
            // Something else comes up in the middle of it.
            ("round and called away", 12., Box::new(move |t| {
                let (turn, later) = ((t / 2.) as usize, t % 2.);
                let wait = 0.35 + 0.17 * turn as f32;
                let way = [1.57, -1.57, 1.57, -1.57, 1.5, -1.6][turn % 6];
                if later < 0.3 { (0., -way, Act::Idle) } else if later < 0.3 + wait { (0., way, Act::Idle) } else if turn % 2 == 0 { (speed, way, act) } else { (0., -way, Act::Alert) }
            })),
        ]
    }

    /// `SLIDES=1 dev/test -v feet_stand_still` prints a line for everybody, number 0 being the walk
    /// from before there were manners: 40 mm a step straight on, 72 round corners, 109 to a stop.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn feet_stand_still_while_the_body_goes_on() {
        let lib = all();
        if lib.gaits.is_none() {
            return;
        }
        let report = std::env::var("SLIDES").is_ok();
        each(|look, role, _, body| {
            if !matches!(look, Look::Civilian(0) | Look::Civilian(1) | Look::Guard) {
                return;
            }
            for manner in 0..18u8 {
                if manner > 0 && (manner >= 10) != role.female || manner == 0 && !report {
                    continue;
                }
                let mut tread = crate::tread::Tread::default();
                tread.manner = manner;
                let own = tread.mannered().speed;
                for speed in [own, 4.4] {
                    for ((name, seconds, way), most) in ways(speed).into_iter().zip([26., 26., 42., 22., 18., 42.]) {
                        let s = walk(&lib, body, role, manner, seconds, way);
                        if report {
                            println!("{look:?} manner {manner} at {speed} {name}: {:.1} mm a step, at worst {:.0}, {} steps, jerk {:.3}, knee {:.3}, low {:.3} high {:.3}", s.slid, s.worst, s.steps, s.jerk, s.snap, s.low, s.high);
                            continue;
                        }
                        let who = format!("{look:?} {manner} {name} at {speed}: {s:?}");
                        assert!(s.steps > 3 && s.slid < most, "slides: {who}");
                        assert!(s.low > -0.006, "sinks into the floor: {who}");
                        assert!(s.jerk < if speed > 3. { 0.11 } else { 0.07 } && s.snap < if speed > 3. { 0.6 } else { 0.29 }, "a leg jumps: {who}");
                        assert!(speed > 3. || s.high < if name.ends_with("away") { 0.085 } else { 0.075 }, "floats: {who}");
                    }
                }
            }
        });
    }

    /// `PLACE="0 0.3 -40" SECONDS=60 NOISE=20 dev/test -v everybody_in_the_real_mission` runs the
    /// mission and prints where the bodies of real people misbehaved most: who, when, where. Then
    /// `dev/play "unseen, at PLACE, wait T, stalk NUMBER 2.5 90, film .0167 24, wait .4"` shows it.
    #[test]
    #[ignore = "a survey"]
    fn everybody_in_the_real_mission() {
        let lib = all();
        let mut bodies: Vec<(Look, Body)> = Vec::new();
        each(|look, _, _, body| bodies.push((look, Body { bind: body.bind, offset: body.offset, hip: body.hip, lift: body.lift })));
        let var = |n: &str, usual: &str| std::env::var(n).unwrap_or(usual.into());
        let at: Vec<f32> = var("PLACE", "0 0.3 -36").split(' ').map(|n| n.parse().unwrap()).collect();
        let (seconds, noise, god): (f32, f32, bool) = (var("SECONDS", "40").parse().unwrap(), var("NOISE", "0").parse().unwrap(), var("GOD", "").len() > 0);
        let mut g = Game::new();
        g.menu = false;
        if god { g.cheats.god = true } else { g.cheats.unseen = true }
        g.b.p = V(at[0], at[1], at[2]);
        type Was = ([V; 10], [Option<(V, f32)>; 2], f32);
        let mut was: Vec<Option<Was>> = vec![None; 400];
        // What, how much, who, and the words for it.
        let mut found: Vec<(&str, f32, usize, String)> = Vec::new();
        let (mut slid, mut steps) = ([0f32; 3], [0usize; 3]);
        for i in 0..(seconds / DT) as usize {
            let t = i as f32 * DT;
            if noise > 0. && (t % 14. - 4.).abs() < DT * 0.6 {
                g.noise.push((g.b.p, noise));
            }
            g.sounds.clear();
            g.tick(DT, &[0u8; 512]);
            for (n, b) in g.guards.iter().enumerate() {
                let m = &b.motion;
                if t < 1. || b.machine() || !b.up() || b.dormant || m.limp.is_some() || b.seated > 0. || b.stun > 0. {
                    was[n] = None;
                    continue;
                }
                let of = |l: &Look| std::mem::discriminant(l) == std::mem::discriminant(&b.look) && role(*l).model == role(b.look).model;
                let Some((_, body)) = bodies.iter().find(|x| of(&x.0)) else { continue };
                let cast = role(b.look);
                let feet = b.b.p + Y * m.trail;
                let palette = body.place(&lib, m, &cast, feet, b.face, Some(&level().nav));
                let at = |bone: usize| carried(&palette, bone, body.bind[bone].at);
                let yaw = b.face.0.atan2(b.face.2);
                let own = |q: V| Quat::yaw(yaw).inverse().rotate(q - feet);
                let mut joints = [O; 10];
                let mut spot = was[n].map_or([None; 2], |w| w.1);
                let kind = if m.speed > 2.4 { 2 } else if m.speed > 0.3 { 1 } else { 0 };
                let mut tell = |what: &'static str, much: f32| {
                    let words = format!("{what} {much:.3}: {n} {:?} at {:.1} {:.1} {:.1}, {t:.2} s, {:?} {:?} after {:?} {:.2}, {:.1} m/s manner {}, swing {:.2} {:.2} cycle {:.2} going {:.2}", b.look, b.b.p.0, b.b.p.1, b.b.p.2, b.mind, m.act, m.last, m.blend, m.speed, m.tread.manner, m.tread.feet[0].swing, m.tread.feet[1].swing, m.cycle, m.tread.going);
                    match found.iter_mut().find(|f| f.0 == what && f.2 == n) {
                        Some(f) if f.1 >= much => {}
                        Some(f) => *f = (what, much, n, words),
                        None => found.push((what, much, n, words)),
                    }
                };
                let mut lower = 9f32;
                for (f, leg) in [Bone::L_LEG, Bone::R_LEG].into_iter().enumerate() {
                    let (knee, ankle, toe) = (at(leg + 1), at(leg + 2), at(leg + 3));
                    for (k, q) in [knee, ankle, toe].into_iter().enumerate() {
                        joints[f * 3 + k] = own(q);
                    }
                    let floor = |q: V| level().nav.ground_within(V(q.0, b.b.p.1, q.2), 1.1, 0.8).unwrap_or(b.b.p.1);
                    let heel = ankle.1 - body.bind[leg + 2].at.1 * cast.scale - floor(ankle);
                    let ball = toe.1 - body.bind[leg + 3].at.1 * cast.scale - floor(toe);
                    lower = lower.min(heel.min(ball));
                    if ball.max(heel) < -0.03 { tell("sinks", -ball.max(heel)) }
                    let flat = ball < 0.012 && heel < 0.022;
                    match (&mut spot[f], flat) {
                        (Some((last, sum)), true) => {
                            *sum += (toe - *last).flat().len();
                            *last = toe;
                            if *sum > 0.06 && m.act.on_feet() { tell("slides", *sum) }
                        }
                        (Some((_, sum)), false) => {
                            if *sum > 0.01 && kind == 0 && std::env::var("LIST").is_ok() {
                                println!("contact {:.0} mm until {t:.2}: {n} {:?} foot {f}, take {} {:.2}, before {} {:.2}", *sum * 1000., b.look, m.tread.play.take, m.tread.play.t, m.tread.play.old, m.tread.play.old_t);
                            }
                            slid[kind] += *sum;
                            steps[kind] += 1;
                            spot[f] = None;
                        }
                        (None, true) => spot[f] = Some((toe, 0.)),
                        _ => {}
                    }
                }
                for (k, bone) in [Bone::L_ARM + 3, Bone::R_HAND, Bone::HEAD, Bone::CHEST].into_iter().enumerate() {
                    joints[6 + k] = own(at(bone));
                }
                // TRACE="123 15.4 15.5" prints every step of one person.
                let trace: Vec<f32> = var("TRACE", "").split_whitespace().map(|n| n.parse().unwrap()).collect();
                if trace.len() == 3 && trace[0] as usize == n && (trace[1]..trace[2]).contains(&t) {
                    let l = |v: V| format!("{:.3} {:.3} {:.3}", v.0, v.1, v.2);
                    println!("{t:.3} toes {} | {} yaw {:.2} {:.2} hips {:.2} face {yaw:.2} take {} {:.3} share {:.2}", l(at(Bone::L_LEG + 3)), l(at(Bone::R_LEG + 3)), m.tread.feet[0].yaw, m.tread.feet[1].yaw, m.tread.hips, m.tread.play.take, m.tread.play.t, m.tread.play.share);
                    println!("{t:.3} {:?} v {:.2} go {:.2} cyc {:.3} | L {} at {} should {} sw {:.2} up {:.3} | R {} at {} should {} sw {:.2} up {:.3} | y {:.3} trail {:.3} body {:.3} base {:.3} {:.3} steep {:.2} ride {:.2}", m.act, m.speed, m.tread.going, m.cycle, l(joints[1]), l(own(m.tread.feet[0].at + feet)), l(own(m.tread.feet[0].should + feet)), m.tread.feet[0].swing, m.tread.feet[0].up, l(joints[4]), l(own(m.tread.feet[1].at + feet)), l(own(m.tread.feet[1].should + feet)), m.tread.feet[1].swing, m.tread.feet[1].up, b.b.p.1, m.trail, m.tread.body, m.tread.feet[0].base, m.tread.feet[1].base, m.tread.steep, m.tread.ride);
                }
                // How long nothing carries somebody who does not run.
                let mut floats = was[n].map_or(0., |w| w.2);
                floats = if lower > 0.03 && m.speed < 2. && m.act.on_feet() { floats + DT } else { 0. };
                if floats > 0.12 { tell("floats", floats) }
                if let Some((old, ..)) = &was[n] {
                    for (k, (a, q)) in old.iter().zip(&joints).enumerate() {
                        let far = (*a - *q).len();
                        if far > if k < 6 { 0.075 } else { 0.05 } { tell(if k < 6 { ["leg jumps, knee", "leg jumps, ankle", "leg jumps, toe"][k % 3] } else if k < 8 { "hand jumps" } else { "head jumps" }, far) }
                    }
                }
                was[n] = Some((joints, spot, floats));
            }
        }
        found.sort_by(|a, b| a.0.cmp(b.0).then(b.1.total_cmp(&a.1)));
        let mut last = ("", 0);
        for (what, _, _, words) in &found {
            last = if last.0 == *what { (last.0, last.1 + 1) } else { (*what, 0) };
            if last.1 < 7 { println!("{words}") }
        }
        for (k, name) in ["standing", "walking", "running"].into_iter().enumerate() {
            println!("{name}: {:.1} mm a step, {} steps", slid[k] * 1000. / steps[k].max(1) as f32, steps[k]);
        }
    }

    /// Where the clips have the ankles of whoever stands: `STANDS` and `stance` in src/tread.rs.
    #[test]
    #[ignore = "prints a table"]
    fn where_people_put_their_feet_while_they_stand() {
        let lib = all();
        each(|look, role, _, body| {
            if !matches!(look, Look::Civilian(0) | Look::Civilian(1) | Look::Guard) {
                return;
            }
            for &act in Act::ALL.iter().filter(|a| **a == Act::Aim || a.on_feet() && a.stride().is_none()) {
                let mut out = String::new();
                for time in [0.5, 3.] {
                    let m = Motion { act, last: act, time, blend: 1., life: motion::Life { who: 7, ..Default::default() }, ..Motion::default() };
                    let bones = body.bones(&lib.parents, &lib.pose(&m, role));
                    for leg in [Bone::L_LEG, Bone::R_LEG] {
                        let (a, t) = (bones[leg + 2].at * (1. / body.hip), bones[leg + 3].at * (1. / body.hip));
                        out += &format!(" {:.3} {:.3} turn {:.2} |", a.0, a.2, (t - a).0.atan2((t - a).2));
                    }
                }
                println!("{look:?} {act:?} {out}");
            }
        });
    }
}

//! What people do while they do nothing, and what makes one person different from the next.
//!
//! * **Habits.** habits.nac holds some eighty recordings of people who wait: they shift their
//!   weight, yawn, brush dust off a sleeve, read messages. All of them begin and end in the
//!   same posture, so they can be strung together without a jump. Everybody gets an order of
//!   their own, chosen by their number and their nature, and it is endless.
//! * **Bearing.** A back that is a little rounder, a head that leans, a walk of one's own.
//! * **Eyes.** They jump first and the head follows. Now and then somebody looks at the player.
//! * **Hands** come down slower than feet set off, so nobody drops an arm to walk away.
//!
//! Everything follows from a person's number and from how long they have been at it. There is
//! nothing to save, and a picture taken twice is the same picture. tools/actor_habits.py makes
//! the file. A copy of the game without it still runs, with everybody as calm as before.
use super::*;

/// What kind of waiting somebody does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Nature {
    Calm,
    Bored,
    Nervous,
    /// Reads and listens to a telephone, unless the hand is needed for an umbrella.
    Busy,
    /// Both hands on a carbine.
    Armed,
}

/// Names in the file, in its order. How often something comes up is decided by the lists below.
const CLIPS: [&str; 88] = [
    "m_calm1", "m_calm2", "m_calm3", "m_calm4", "m_calm5", "m_calm6", "m_shift1", "m_shift2",
    "m_wait1", "m_wait2", "m_nerve1", "m_nerve2", "m_nerve3", "f_calm1", "f_calm2", "f_calm3",
    "f_calm4", "f_shift1", "f_wait1", "f_nerve1", "m_cough1", "m_cough2", "m_dust", "m_look1",
    "m_look2", "m_look3", "m_roll", "m_scratch", "m_shake", "m_leg", "m_stretch", "m_face1",
    "m_face2", "m_hair", "m_yawn", "f_cough", "f_dust", "f_nail", "f_look1", "f_look2",
    "f_roll", "f_scratch", "f_shake", "f_leg", "f_stretch", "f_face", "f_hair", "f_yawn",
    "m_text", "f_text", "m_call", "m_talk1", "m_talk2", "m_talk3", "m_hear1", "m_hear2",
    "f_talk1", "f_talk2", "f_talk3", "f_hear1", "f_hear2", "m_sit1", "m_sit2", "m_sit3",
    "m_sitlook", "m_sitscr", "m_sitface", "m_sityawn", "f_sit1", "f_sit2", "f_sitlook",
    "f_sitface", "f_sithair", "m_walk1", "m_walk2", "m_walk3", "m_walk4", "m_walk5", "f_walk1",
    "f_walk2", "f_walk3", "f_walk4", "g_radio", "g_visor", "g_check", "g_loose", "warm", "",
];
const COUNT: usize = CLIPS.len() - 1;

/// What somebody does for a while, and the short things in between: places in the table above.
/// A name that stands there twice comes up twice as often.
type List = (&'static [u8], &'static [u8]);

/// Where a recording stands in the table. The compiler works it out: this is asked for
/// everybody in every picture, and a misspelt name gets no further than that.
const fn place_of(name: &str) -> u8 {
    let mut i = 0;
    while i < CLIPS.len() {
        let (a, b) = (CLIPS[i].as_bytes(), name.as_bytes());
        let mut k = 0;
        while k < a.len() && k < b.len() && a[k] == b[k] {
            k += 1;
        }
        if k == a.len() && k == b.len() {
            return i as u8;
        }
        i += 1;
    }
    panic!("no recording has this name")
}
/// The places of several recordings.
macro_rules! named {
    ($($name:literal),* $(,)?) => {{
        const PLACES: &[u8] = &[$(place_of($name)),*];
        PLACES
    }};
}

/// The lists for somebody who stands, for men and for women.
fn standing(nature: Nature, female: bool) -> List {
    use Nature::*;
    match (nature, female) {
        (Calm, false) => (
            named!["m_calm1", "m_calm2", "m_calm3", "m_calm4", "m_shift1", "m_calm6"],
            named!["m_look1", "m_look2", "m_look1", "m_face1", "m_dust", "m_roll", "m_cough1", "m_hair"],
        ),
        (Bored, false) => (
            named!["m_wait1", "m_wait2", "m_calm5", "m_shift2", "m_calm6"],
            named!["m_yawn", "m_stretch", "m_roll", "m_scratch", "m_look3", "m_face2", "m_shake"],
        ),
        (Nervous, false) => (
            named!["m_nerve1", "m_nerve2", "m_nerve3", "m_nerve3", "m_shift2"],
            named!["m_look1", "m_look2", "m_look3", "m_leg", "m_cough2", "m_face2", "m_scratch"],
        ),
        (Busy, false) => (named!["m_text", "m_text", "m_call", "m_calm1"], named!["m_look1", "m_face1", "m_roll"]),
        (Calm, true) => (
            named!["f_calm1", "f_calm2", "f_calm3", "f_calm4", "f_shift1"],
            named!["f_look1", "f_look2", "f_hair", "f_nail", "f_dust", "f_face"],
        ),
        (Bored, true) => (
            named!["f_wait1", "f_shift1", "f_calm2"],
            named!["f_yawn", "f_stretch", "f_nail", "f_roll", "f_hair", "f_leg", "f_shake"],
        ),
        (Nervous, true) => (
            named!["f_nerve1", "f_wait1", "f_calm2"],
            named!["f_look1", "f_look2", "f_cough", "f_scratch", "f_leg", "f_face"],
        ),
        (Busy, true) => (named!["f_text", "f_text", "f_calm2"], named!["f_hair", "f_look1", "f_nail"]),
        (Armed, _) => (
            named!["m_calm1", "m_calm2", "m_calm4", "m_shift1", "m_calm3"],
            named!["g_radio", "g_visor", "g_check", "g_loose", "m_look1", "m_look2", "m_look3", "m_roll"],
        ),
    }
}
fn talking(female: bool) -> List {
    if female {
        (named!["f_talk1", "f_talk2", "f_talk3", "f_hear1"], named!["f_hear2", "f_look1", "f_hair"])
    } else {
        (named!["m_talk1", "m_talk2", "m_talk3", "m_hear1"], named!["m_hear2", "m_look1", "m_face1"])
    }
}
fn sitting(female: bool) -> List {
    if female {
        (named!["f_sit1", "f_sit2"], named!["f_sitlook", "f_sitface", "f_sithair"])
    } else {
        (named!["m_sit1", "m_sit2", "m_sit3"], named!["m_sitlook", "m_sitscr", "m_sitface", "m_sityawn"])
    }
}

/// So many turns make one round of somebody's order. Then it begins again, without a seam.
const ROUND: u32 = 12;

/// A number between 0 and 1 that is always the same for the same question.
fn luck(who: u8, mood: u16, k: u32) -> f32 {
    chance((who as u32).wrapping_mul(0x9e37).wrapping_add((mood as u32) << 8).wrapping_add(k.wrapping_mul(0x01f3_5b1d)))
}

/// Nature of somebody: most of the time that is a matter of luck.
pub(super) fn nature(look: Look, who: u8) -> Nature {
    use Nature::*;
    let l = luck(who, 0, 77);
    let pick = |calm: f32, bored: f32, nervous: f32| match l {
        _ if l < calm => Calm,
        _ if l < calm + bored => Bored,
        _ if l < calm + bored + nervous => Nervous,
        _ => Busy,
    };
    match look {
        _ if look.armed() => Armed,
        Look::Civilian(_) => pick(0.25, 0.25, 0.15),
        Look::Executive(_) => pick(0.45, 0.2, 0.05),
        Look::Scientist(_) | Look::Worker(_) | Look::Technician => pick(0.5, 0.35, 0.05),
        Look::Subject(_) => Nervous,
        _ => Calm,
    }
}

/// The recordings, and how to find them.
pub(super) struct Habits {
    clips: Vec<Clip>,
}

/// One entry of somebody's order: which recording, and how far into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Doing {
    clip: usize,
    since: f32,
}

impl Habits {
    pub fn read(bytes: &[u8]) -> Result<Self, &'static str> {
        let library = Library::parse(bytes, &CLIPS[..COUNT])?;
        for (clip, name) in library.clips.iter().zip(CLIPS) {
            if !clip.looped || clip.frames.len() < 4 {
                return Err(name);
            }
        }
        Ok(Self { clips: library.clips })
    }
    fn length(&self, clip: usize) -> f32 {
        self.clips[clip].frames.len() as f32 / self.clips[clip].fps
    }

    /// What somebody is at after `time` seconds of an act. None where people have no choice.
    pub fn doing(&self, act: Act, time: f32, mood: u16, m: &Motion, cast: &Role) -> Option<Doing> {
        let who = m.life.who;
        if who == 0 {
            return None;
        }
        let mut nature = nature(cast.look, who);
        if nature == Nature::Busy && m.umbrella > 0. {
            nature = Nature::Bored;
        }
        // Whoever stops somewhere looks round first. Whoever speaks begins to speak.
        let (list, first) = match act {
            Act::Idle => (standing(nature, cast.female), if luck(who, mood, 5) < 0.6 { 1 } else { 0 }),
            // He is used to being listened to.
            Act::Talk if cast.look == Look::Voss => ((named!["m_talk1", "m_talk3", "m_talk2"], named!["m_hear2", "m_talk2"]), 0),
            Act::Talk => (talking(cast.female), 0),
            Act::Sit => (sitting(cast.female), 0),
            // The hands have something to do (evening.rs), so the body only waits.
            Act::Write => ((named!["m_sit1", "m_sit2"], named![]), 0),
            Act::Browse | Act::Pour | Act::Gaze => ((named!["m_calm1", "m_calm2", "m_calm3", "m_calm4"], named![]), 0),
            // Those who stand at a fire have nothing to type.
            Act::Work if matches!(cast.look, Look::Civilian(_)) => ((named![], named![]), 0),
            _ => return None,
        };
        if list.0.is_empty() {
            return Some(Doing { clip: place_of("warm") as usize, since: time + who as f32 * 3.1 });
        }
        let entry = |k: u32| {
            let turn = k + first;
            // Something short follows something long three times out of four.
            let short = turn % 2 == 1 && !list.1.is_empty();
            if short && luck(who, mood, k * 3 + 1) > 0.75 && k > 0 {
                return None;
            }
            let from = if short { list.1 } else { list.0 };
            let mut pick = (luck(who, mood, k * 3) * from.len() as f32) as usize % from.len();
            // Not the same thing twice in a row, two turns ago is too soon as well.
            if k > 1 && pick == (luck(who, mood, (k - 2) * 3) * from.len() as f32) as usize % from.len() {
                pick = (pick + 1) % from.len();
            }
            Some(from[pick] as usize)
        };
        let round: [Option<usize>; ROUND as usize] = std::array::from_fn(|k| entry(k as u32));
        let all: f32 = round.iter().flatten().map(|&c| self.length(c)).sum();
        let mut left = time.max(0.) % all;
        for clip in round.into_iter().flatten() {
            if left < self.length(clip) {
                return Some(Doing { clip, since: left });
            }
            left -= self.length(clip);
        }
        // Rounding can leave a hair's breadth at the end of the round, which is its beginning.
        round[0].map(|clip| Doing { clip, since: 0. })
    }
    /// The pose that goes with it, and whether the arms belong to it as well, which is not so
    /// for most of what armed people do.
    pub fn pose(&self, doing: Doing) -> (Pose, bool) {
        (self.clips[doing.clip].seconds(doing.since), CLIPS[doing.clip].starts_with("g_"))
    }
    /// Seconds since a telephone was reached for, and until the hand is empty again. None for
    /// somebody who does something else.
    fn on_the_line(&self, act: Act, time: f32, mood: u16, m: &Motion, cast: &Role) -> Option<(f32, f32)> {
        let d = self.doing(act, time, mood, m, cast)?;
        matches!(CLIPS[d.clip], "m_text" | "f_text" | "m_call").then(|| (d.since, self.length(d.clip) - d.since))
    }
    /// Whether somebody has a telephone in the hand right now (telephone.rs). It comes out of
    /// the pocket and goes back there while the hand is down.
    pub fn telephone(&self, m: &Motion, cast: &Role) -> bool {
        let holds = |act, time, mood| self.on_the_line(act, time, mood, m, cast).is_some_and(|(since, left)| since > 0.45 && left > 0.35);
        // Whoever is taken from behind (assassin.rs) does not let go of it.
        let fading = lowering(m).is_some_and(|t| t < 0.8) || m.dying.is_some();
        holds(m.act, m.time, m.life.mood[0]) || fading && holds(m.last, m.last_time, m.life.mood[1])
    }
    /// How much eyes and head belong to the telephone, 0..1. Whoever reads looks at nothing else.
    pub fn absorbed(&self, m: &Motion, cast: &Role) -> f32 {
        let much = |act, time, mood| {
            self.on_the_line(act, time, mood, m, cast).map_or(0., |(since, left)| smooth(since / 0.7) * smooth(left / 0.7))
        };
        let before = much(m.last, m.last_time, m.life.mood[1]);
        before + (much(m.act, m.time, m.life.mood[0]) - before) * smooth(m.blend)
    }
    /// The walk of somebody. None is the usual one.
    pub fn walk(&self, m: &Motion, cast: &Role) -> Option<&Clip> {
        if m.life.who == 0 {
            return None;
        }
        let from = if cast.armed {
            // A swagger does not go with a carbine.
            named!["", "m_walk1", "m_walk4", "m_walk3"]
        } else if cast.female {
            named!["", "f_walk1", "f_walk2", "f_walk3", "f_walk4"]
        } else {
            named!["", "m_walk1", "m_walk2", "m_walk3", "m_walk4", "m_walk5"]
        };
        self.clips.get(from[(luck(m.life.who, 0, 31) * from.len() as f32) as usize % from.len()] as usize)
    }
}

/// Acts in which somebody is at ease, so that all of this applies.
fn at_ease(act: Act) -> bool {
    use Act::*;
    matches!(act, Idle | Walk | Talk | Sit | Desk | Work | Alert | Write | Browse | Pour | Gaze)
}

/// Seconds an arm takes to come down when an act is over.
const LOWER: f32 = 0.62;

/// How far the arms have changed from the last act to this one, if they are still at it.
pub(super) fn lowering(m: &Motion) -> Option<f32> {
    (m.life.who > 0 && m.time < LOWER && at_ease(m.act) && at_ease(m.last)).then(|| smooth(m.time / LOWER))
}

/// How somebody holds themselves: small angles for the back and the head, always the same for
/// the same person.
pub(super) fn bearing(m: &Motion, parents: &[usize; BONES], pose: &mut Pose, cast: &Role) {
    let who = m.life.who;
    if who == 0 {
        return;
    }
    let share = |act: Act| at_ease(act) as u8 as f32;
    let weight = share(m.last) + (share(m.act) - share(m.last)) * m.blend;
    if weight <= 0. {
        return;
    }
    let l = |k: u32| luck(who, 0, 100 + k) - 0.5;
    // Drill straightens a back, and a chair holds it.
    let much = weight * if cast.armed { 0.5 } else if m.act == Act::Sit { 0.4 } else { 1. };
    let stoop = (l(0) + 0.12) * 0.20 * much;
    let list_ = l(1) * 0.07 * much;
    for bone in [Bone::SPINE1, Bone::CHEST] {
        pose.bend(parents, bone, Quat::about(X, stoop * 0.5).then(Quat::about(Z, list_ * 0.5)));
    }
    // The eyes want to stay level all the same, so the head takes most of it back.
    pose.bend(parents, Bone::NECK, Quat::about(X, stoop * -0.2 + l(2) * 0.06 * much));
    pose.bend(parents, Bone::HEAD, Quat::about(X, stoop * -0.45 + l(3) * 0.12 * much).then(Quat::about(Z, (l(4) * 0.13 - list_ * 0.6) * much)));
    // One shoulder is always a little lower.
    if !cast.armed {
        let drop = l(5) * 0.12 * much;
        pose.bend(parents, Bone::L_ARM, Quat::about(Z, drop - 0.02));
        pose.bend(parents, Bone::R_ARM, Quat::about(Z, drop + 0.02));
    }
}

/// Where somebody looks, against the direction of the body: yaw towards their left and pitch
/// downwards in radians, first of the head and then what the eyes add to it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Gaze {
    pub head: [f32; 2],
    pub eyes: [f32; 2],
}
/// Eyes jump at once, a head needs a moment to start and half a second to arrive.
const LATE: f32 = 0.13;
const FOLLOW: f32 = 0.55;
/// As far as eyes turn in a head that keeps still.
const ROLL: f32 = 0.5;

/// The short way from the direction `yaw` to another one, in radians.
pub(super) fn turned(to: f32, yaw: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - yaw + PI).rem_euclid(TAU) - PI
}

/// `p` is where the feet are, `yaw` where the body faces. `absorbed` keeps eyes and head on a
/// telephone.
pub(super) fn gaze(m: &Motion, cast: &Role, p: V, yaw: f32, absorbed: f32) -> Gaze {
    let who = m.life.who;
    let act = |a: Act| match a {
        Act::Idle | Act::Walk => 1.,
        Act::Talk | Act::Sit => 0.6,
        _ => 0.,
    };
    let weight = (act(m.last) + (act(m.act) - act(m.last)) * m.blend) * (1. - absorbed);
    if who == 0 || weight <= 0. {
        // A display is held a little lower than the face points.
        return Gaze { head: [0.; 2], eyes: [0., 0.3 * absorbed] };
    }
    const EVERY: f32 = 2.4;
    let t = m.time + who as f32 * 0.77;
    let turn = (t / EVERY).floor();
    // The glance number `turn - back`: when it began, and where it goes.
    let glance = |back: i32| {
        let k = turn as i32 - back;
        let l = |n: u32| luck(who, 9, (k + 7) as u32 * 5 + n);
        let begin = k as f32 * EVERY + l(0) * 1.1;
        // Half of the time there is nothing to see.
        let wide = if cast.armed { 0.55 } else { 0.8 };
        let goal = if l(1) < 0.45 { [0., 0.03] } else { [(l(2) - 0.5) * 2. * wide, (l(3) - 0.35) * 0.3] };
        (begin, goal)
    };
    let mix = |a: [f32; 2], b: [f32; 2], t: f32| [0, 1].map(|i| a[i] + (b[i] - a[i]) * t);
    let (now, last, older) = (glance(0), glance(1), glance(2));
    let step = |from: f32, wait: f32, over: f32| smooth((t - from - wait) / over);
    let path = |wait: f32, over: f32| mix(mix(older.1, last.1, step(last.0, wait, over)), now.1, step(now.0, wait, over));
    let (mut head, mut eyes) = (path(LATE, FOLLOW), path(0., 0.05));
    if let Some(guest) = m.life.guest.filter(|_| !cast.armed) {
        // Somebody comes by. One looks up, not at once and not for the whole time.
        let to = guest - (p + Y * 1.6 * cast.scale);
        let far = to.flat().len();
        let side = turned(to.0.atan2(to.2), yaw);
        let near = smooth((4.2 - far) / 1.4) * smooth((1.35 - side.abs()) / 0.35);
        const LOOK: f32 = 5.3;
        let beat = (t / LOOK).floor();
        let since = t - beat * LOOK;
        let willing = (luck(who, 11, beat as i64 as u32) < 0.6) as u8 as f32;
        let hold = |wait: f32, over: f32| willing * near * smooth((since - 0.6 - wait) / over) * smooth((LOOK - since) / over.max(0.25));
        let goal = [side.clamp(-0.95, 0.95), (-to.1).atan2(far.max(0.3)).clamp(-0.4, 0.5)];
        head = mix(head, goal, hold(LATE, FOLLOW) * 0.9);
        eyes = mix(eyes, goal, hold(0., 0.08));
    }
    Gaze {
        head: head.map(|a| a * weight),
        eyes: [0, 1].map(|i| ((eyes[i] - head[i]) * weight + [0., 0.3][i] * absorbed).clamp(-ROLL, ROLL)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn habits() -> Option<Habits> {
        assets::find("habits.nac").map(|b| Habits::read(&b).unwrap())
    }
    fn somebody(who: u8) -> Motion {
        Motion { life: motion::Life { who, ..Default::default() }, blend: 1., ..Motion::default() }
    }
    /// Radians between two poses, at the bone that differs most.
    fn gap(a: &Pose, b: &Pose) -> (f32, usize) {
        (0..BONES)
            .map(|i| {
                let dot: f32 = a.turn[i].0.iter().zip(b.turn[i].0).map(|(x, y)| x * y).sum();
                (dot.abs().min(1.).acos() * 2., i)
            })
            .fold((0., 0), |a, b| if b.0 > a.0 { b } else { a })
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn one_habit_follows_another_without_a_jump() {
        let mut library = super::super::tests::library();
        library.habits = habits();
        let Some(habits) = library.habits.as_ref() else { return };
        for look in [Look::Civilian(0), Look::Civilian(1), Look::Guard, Look::Executive(1), Look::Subject(0)] {
            let role = role(look);
            for who in [1, 2, 3, 40, 99] {
                let m = somebody(who);
                for act in [Act::Idle, Act::Talk, Act::Sit] {
                    let at = |t: f32| habits.doing(act, t, 5, &m, &role).unwrap();
                    let (mut last, mut seen, mut a) = (at(0.), 1, library.act(act, 0., &m, &role, 5));
                    for i in 1..9000 {
                        let t = i as f32 / 30.;
                        let (now, b) = (at(t), library.act(act, t, &m, &role, 5));
                        let (jump, bone) = gap(&a, &b);
                        // Hands that brush off dust are quick, but nothing is this quick.
                        assert!(jump < 0.75, "{look:?} {who} {act:?}: bone {bone} jumps by {jump} at {t}, from {} to {}", CLIPS[last.clip], CLIPS[now.clip]);
                        assert!((a.root - b.root).len() < 0.05, "{} to {}", CLIPS[last.clip], CLIPS[now.clip]);
                        seen += (now.clip != last.clip) as i32;
                        (last, a) = (now, b);
                    }
                    assert!(seen > 8, "{look:?} {who} did only {seen} things in five minutes of {act:?}");
                }
            }
        }
    }

    #[test]
    fn nobody_does_what_the_neighbour_does() {
        let Some(habits) = habits() else { return };
        for look in [Look::Civilian(0), Look::Guard, Look::Executive(1)] {
            let role = role(look);
            // Ten people in a row, looked at once a second for a minute.
            let same = (0..600)
                .filter(|i| {
                    let (who, t) = (i / 60 + 1, (i % 60) as f32);
                    let clip = |w| habits.doing(Act::Idle, t, 0, &somebody(w), &role).unwrap();
                    clip(who as u8) == clip(who as u8 + 1)
                })
                .count();
            assert!(same < 60, "{look:?}: in step for {same} of 600 seconds");
        }
    }

    #[test]
    fn eyes_arrive_before_the_head_does() {
        let role = role(Look::Civilian(0));
        let mut led = 0;
        for who in 1..40 {
            let mut m = somebody(who);
            let mut last = gaze(&m, &role, O, 0., 0.);
            for _ in 0..2400 {
                m.time += 1. / 120.;
                let g = gaze(&m, &role, O, 0., 0.);
                let speed = (g.head[0] - last.head[0]).abs() * 120.;
                assert!(speed < 5., "a head that snaps round: {speed} rad/s");
                assert!(g.eyes[0].abs() <= ROLL && g.eyes[1].abs() <= ROLL);
                // Large glances: at the start the eyes are there, and the head is not.
                led += (g.eyes[0].abs() > 0.3 && speed < 0.2) as i32;
                last = g;
            }
        }
        assert!(led > 100, "eyes never lead: {led}");
    }

    /// The player walks past. Civilians notice, guards have rules of their own for that.
    #[test]
    fn some_people_look_at_whoever_comes_by() {
        let noticed = |look: Look| {
            (1..60)
                .filter(|&who| {
                    let mut m = somebody(who);
                    m.life.guest = Some(V(1.4, 1.62, 1.8));
                    let want = 1.4f32.atan2(1.8);
                    (0..600).any(|i| {
                        m.time = i as f32 / 60.;
                        let g = gaze(&m, &role(look), O, 0., 0.);
                        (g.head[0] + g.eyes[0] - want).abs() < 0.03
                    })
                })
                .count()
        };
        assert!(noticed(Look::Civilian(0)) > 35);
        assert!(noticed(Look::Guard) < 12);
    }
}

//! Films of people who are only there: waiting, talking, walking, turning. Part of portrait.rs.
//!
//! Nobody's mind is involved. Everybody stands on the stage (stage.rs) and gets one act, and
//! what one sees is what habit.rs and soles.rs make of it: `dev/film folk-men 2 16`.
use super::stage::{Actor, Drill};
use super::*;
use crate::motion::{Act, Life, Look, Motion};
#[path = "drillshots.rs"]
mod drillshots;


/// The middle of the row, in the hall of the tower where it is neither bright nor dark.
const MIDDLE: V = V(5.2, 0.3, -39.6);

/// A row that looks at the camera, `gap` metres apart. `first` is the number of the first
/// person, and with it what they are like.
fn row(s: &mut Scenery, folk: &[(Look, Act)], gap: f32, first: u8, facing: V) {
    drillshots::done();
    // Without the hands and the display of the player.
    (s.targets.staged, s.targets.photo) = (true, true);
    s.targets.actors = folk
        .iter()
        .enumerate()
        .map(|(n, &(look, act))| {
            let life = Life { who: first + n as u8, ..Life::default() };
            let mut motion = Motion { act, last: act, blend: 1., life, ..Motion::default() };
            motion.tread.suit(look, life.who);
            Actor {
                look,
                motion,
                drill: Default::default(),
                pace: O,
                p: MIDDLE + Z * ((n as f32 - (folk.len() as f32 - 1.) * 0.5) * gap),
                facing,
                hidden: false,
                wound: [0.; 4],
            }
        })
        .collect();
    // Everybody has been at it for a while.
    for a in &mut s.targets.actors {
        a.motion.speed = act_speed(a.motion.act);
        if a.motion.speed > 0. {
            (0..360).for_each(|_| advance(std::slice::from_mut(a), 0., 1. / 120.));
        }
    }
    s.g.b.p = MIDDLE + V(-3.4, 0., 0.);
    s.g.yaw = std::f32::consts::FRAC_PI_2;
    s.g.pitch = -0.13;
}
fn act_speed(act: Act) -> f32 {
    match act {
        Act::Walk => 1.25,
        Act::Run => 3.2,
        _ => 0.,
    }
}
/// The same from close to the ground, to watch the shoes.
fn low(s: &mut Scenery) {
    s.targets.lens = Some((MIDDLE + V(-2.2, 0.62, 0.), std::f32::consts::FRAC_PI_2, -0.16));
}
/// Guards and others from `away` metres, as large as the player sees them: to find out whether
/// the coarser meshes for that distance show (thin.rs).
fn afar(s: &mut Scenery, away: f32) {
    use Look::*;
    row(s, &[Guard, Civilian(0), Enforcer, Civilian(1), Marksman, Executive(0), Warden].map(|l| (l, Act::Idle)), 0.75, 21, X * -1.);
    s.g.b.p = MIDDLE - X * (away + 2.);
    s.targets.lens = Some((MIDDLE + V(-away, 1.62, 0.), std::f32::consts::FRAC_PI_2, -0.09));
}
/// The director at one stop of his evening, seen from `eye`, from the moment he begins.
fn at_home(s: &mut Scenery, stop: usize, eye: V) {
    let post = crate::level::level().cast[0].route[stop];
    row(s, &[(Look::Voss, post.act)], 1., 1, post.face);
    let seat = crate::level::level().seats.iter().find(|q| q.post == post.p);
    let a = &mut s.targets.actors[0];
    (a.p, a.facing) = seat.map_or((post.p, post.face), |q| (q.p, q.face));
    let to = a.p + Y * if seat.is_some() { 1.0 } else { 1.25 } - eye;
    // The player waits behind the camera.
    s.g.b.p = eye - to.flat().unit() * 2.4 - Y * 0.7;
    s.targets.lens = Some((eye, to.0.atan2(-to.2), to.1.atan2(to.flat().len())));
}
/// The same from close by, `from` seconds into it: the eye is `off` from his soles (to his left,
/// up, ahead) and looks at what is `at` from them.
fn at_hand(s: &mut Scenery, stop: usize, from: f32, off: V, at: V) {
    at_home(s, stop, O);
    let a = &mut s.targets.actors[0];
    (a.motion.time, a.motion.last_time, a.motion.blend) = (from, from, 1.);
    let ahead = a.facing.flat().unit();
    let seen = |v: V| a.p + V(ahead.2, 0., -ahead.0) * v.0 + Y * v.1 + ahead * v.2;
    let (eye, to) = (seen(off), seen(at) - seen(off));
    s.g.b.p = eye - to.flat().unit() * 2.4 - Y * 0.7;
    s.targets.lens = Some((eye, to.0.atan2(-to.2), to.1.atan2(to.flat().len())));
}
/// Two people with a telephone, after `time` seconds of waiting, from up close.
fn callers(s: &mut Scenery, looks: [Look; 2], time: f32) {
    row(s, &looks.map(|l| (l, Act::Idle)), 0.75, 1, X * -1.);
    let mut first = 1;
    for a in &mut s.targets.actors {
        a.motion.life.who = actor::a_caller(a.look, first, time);
        a.motion.time = time;
        first = a.motion.life.who + 1;
    }
    s.targets.lens = Some((MIDDLE + V(-1.25, 1.62, 0.), std::f32::consts::FRAC_PI_2, -0.24));
}
/// What guards say without a word (teamwork.rs): over there, over there on the other side, wait, and
/// down beside somebody who sleeps. From in front, or from the side.
fn signs(s: &mut Scenery, facing: V) {
    use crate::teamwork::Sign;
    let all = [(Look::Guard, Act::Aim), (Look::Warden, Act::Alert), (Look::Guard, Act::Alert), (Look::Marksman, Act::Alert)];
    row(s, &all, 0.95, 21, facing);
    s.targets.actors.iter_mut().for_each(|a| a.p = a.p - Z * 0.9);
    let left = V(facing.2, 0., -facing.0);
    let what = [
        (drill::Mood::Fight, facing, Some((Sign::Point, facing * 0.35 + left)), 0.),
        (drill::Mood::Seek, facing, Some((Sign::Point, facing - left * 0.45)), 0.),
        (drill::Mood::Seek, facing, Some((Sign::Halt, facing)), 0.),
        (drill::Mood::Calm, facing * 0.8 - Y, Some((Sign::Point, facing * 0.8 - Y)), 1.),
    ];
    for (n, (a, (mood, look, sign, kneel))) in s.targets.actors.iter_mut().zip(what).enumerate() {
        a.motion.drill = drill::Drill::of(21 + n as u8, drill::Wits { mood, look: Some(look), keen: 1., sign, kneel, windup: 0.45, ..Default::default() });
        (0..200).for_each(|_| a.motion.advance(O, a.facing, 1. / 120.));
    }
}
/// Three people who have noticed somebody to their left, to their right and straight ahead, in
/// the moment in which only the eyes have arrived there (`habit::gaze`).
fn noticed(s: &mut Scenery) {
    row(s, &[(Look::Civilian(0), Act::Idle), (Look::Civilian(1), Act::Idle), (Look::Executive(0), Act::Idle)], 0.42, 1, X * -1.);
    let lens = MIDDLE + V(-2.2, 1.62, 0.);
    for (a, turn) in s.targets.actors.iter_mut().zip([0.45f32, 0., -0.45]) {
        let to = (lens - a.p).flat().unit();
        a.facing = V(to.0 * turn.cos() + to.2 * turn.sin(), 0., to.2 * turn.cos() - to.0 * turn.sin());
        a.motion.life.guest = Some(lens);
        (a.motion.life.who, a.motion.time) = actor::a_look(a.look, a.p, a.facing, lens);
    }
    s.targets.lens = Some((lens, std::f32::consts::FRAC_PI_2, -0.03));
}
/// One step for everybody on the stage. Whoever walks does so on the spot, and whoever is on
/// the alert turns round every few seconds, the way the rules turn a guard who hears something.
pub(super) fn advance(actors: &mut [Actor], clock: f32, dt: f32) {
    if drillshots::follow(actors, dt) {
        return;
    }
    for a in actors {
        if a.drill.0 != Drill::None {
            drill(a, dt);
            continue;
        }
        if a.motion.act == Act::Alert {
            let yaw = [-0.2f32, -2.4, 0.9, -1.57][(clock / 2.) as usize % 4];
            let goal = V(yaw.sin(), 0., yaw.cos());
            a.facing = (a.facing + (goal - a.facing) * (5. * dt) + X * 1e-4).unit();
        }
        let speed = if a.motion.act == Act::Walk && a.motion.tread.manner > 0 { a.motion.tread.mannered().speed } else { act_speed(a.motion.act) };
        a.motion.advance(a.facing * (speed * dt), a.facing, dt);
    }
}
/// Walk as the rules make people walk (`Game::go`, `Game::turn`), but through empty air.
fn drill(a: &mut Actor, dt: f32) {
    let t = a.drill.1;
    a.drill.1 += dt;
    let easy = a.motion.tread.mannered().speed;
    let (go, turn, act) = match a.drill.0 {
        Drill::Start if (0.4..2.4).contains(&t) => (easy, None, Act::Walk),
        Drill::Rush if (0.4..1.6).contains(&t) => (4.4, None, Act::Run),
        Drill::Rush if (1.6..2.6).contains(&t) => (easy, None, Act::Walk),
        Drill::Spot => (0., Some((if t < 0.3 { 0. } else if t < 2.2 { 1.57 } else { -1.2 }, 3.)), Act::Idle),
        Drill::Corner => (easy, Some((if t < 1.1 { 0. } else { 1.57 }, 5.)), Act::Walk),
        _ => (0., None, Act::Idle),
    };
    if let Some((yaw, rate)) = turn {
        // Yaw 0 is where the picture begins: along the row, towards the south.
        let have = a.facing.0.atan2(a.facing.2);
        let gap = crate::footwork::between(have, yaw);
        let rate = if a.drill.0 == Drill::Spot { a.motion.tread.unhurried(gap, rate, dt) } else { rate };
        let next = have + gap.clamp(-rate * dt, rate * dt);
        a.facing = V(next.sin(), 0., next.cos());
    }
    let way = match (a.drill.0, turn) {
        (Drill::Corner, Some((yaw, _))) => V(yaw.sin(), 0., yaw.cos()),
        _ => a.facing,
    };
    a.pace = a.pace + (way * crate::ai::setting_off(go, a.pace) - a.pace) * (dt * if go > 0. { 9. } else { 10. });
    // A run would leave the picture at once.
    if a.drill.0 != Drill::Rush {
        a.p = a.p + a.pace * dt;
    }
    a.motion.set(act);
    a.motion.advance(a.pace * dt, a.facing, dt);
}
/// A machine in good light, `eye` metres away from its middle, without the glow of Ghostwire.
fn machine(s: &mut Scenery, job: Role, up: bool, high: f32, eye: V) {
    row(s, &[], 1., 1, X);
    s.g.energy = 0.;
    // Everybody has gone home for the photographs, so somebody is turned into a machine.
    let v = &mut s.g.guards[0];
    (v.role, v.boss) = (job, false);
    (v.b.p, v.b.v, v.face) = (MIDDLE + Y * high, V(0., 0., 0.), V(-0.80, 0., 0.60));
    if !up {
        v.hp = 0;
    }
    let mid = v.b.p + Y * if job == Role::Turret { 0.85 } else { 0.3 };
    let to = eye * -1.;
    s.targets.lens = Some((mid + eye, to.0.atan2(-to.2), to.unit().1.asin()));
}
/// The camera in the hall, from `eye` metres away.
fn watched(s: &mut Scenery, eye: V) {
    row(s, &[], 1., 1, X);
    s.g.energy = 0.;
    let lens = sights::lens_of(&s.g.cams[0]);
    let to = eye * -1.;
    s.targets.lens = Some((lens + eye, to.0.atan2(-to.2), to.unit().1.asin()));
}
/// People who really walk somewhere, seen from the side. `back` is where they start from.
fn drilled(s: &mut Scenery, folk: &[Look], first: u8, kind: Drill, gap: f32, from: V, lens: (V, f32)) {
    row(s, &folk.iter().map(|&l| (l, Act::Idle)).collect::<Vec<_>>(), 1., first, Z);
    for (n, a) in s.targets.actors.iter_mut().enumerate() {
        a.p = MIDDLE + from + X * (n as f32 * gap);
        (a.drill, a.motion.time) = ((kind, 0.), n as f32 * 3.);
        a.motion.speed = 0.;
    }
    s.targets.lens = Some((MIDDLE + lens.0, std::f32::consts::FRAC_PI_2, lens.1));
}
pub(super) fn shots() -> Vec<Shot> {
    use Act::*;
    use Look::*;
    let shot = |name, play| Shot { name, camera: None, fov: 52., play };
    let mut all = vec![
        shot("folk-men", |s| row(s, &[Civilian(0), Civilian(2), Executive(0), Worker(1), Civilian(3)].map(|l| (l, Idle)), 0.8, 1, X * -1.)),
        shot("folk-crowd", |s| row(s, &[Civilian(0), Civilian(1), Civilian(2), Civilian(3), Civilian(4), Civilian(5)].map(|l| (l, Idle)), 0.72, 71, X * -1.)),
        shot("folk-women", |s| row(s, &[Civilian(1), Executive(1), Civilian(4), Subject(0), Scientist(1)].map(|l| (l, Idle)), 0.8, 11, X * -1.)),
        shot("folk-guards", |s| row(s, &[Guard, Enforcer, Marksman, Warden].map(|l| (l, Idle)), 0.95, 21, X * -1.)),
        shot("folk-signs", |s| signs(s, X * -1.)),
        shot("folk-signs-side", |s| signs(s, Z)),
        Shot { name: "folk-four", camera: None, fov: 72., play: |s| afar(s, 3.8) },
        Shot { name: "folk-eight", camera: None, fov: 72., play: |s| afar(s, 8.2) },
        shot("folk-talk", |s| row(s, &[(Civilian(1), Talk), (Civilian(2), Talk), (Executive(0), Talk), (Executive(1), Talk)], 0.9, 31, X * -1.)),
        shot("folk-walk", |s| row(s, &[(Civilian(0), Walk), (Civilian(2), Walk), (Civilian(1), Walk), (Executive(1), Walk), (Guard, Walk)], 0.95, 41, X * -1.)),
        shot("folk-walk-side", |s| row(s, &[(Civilian(0), Walk), (Civilian(2), Walk), (Civilian(1), Walk), (Guard, Walk)], 1.0, 41, Z)),
        shot("folk-gaits", |s| {
            row(s, &[(Civilian(0), Walk), (Civilian(4), Walk), (Worker(1), Walk), (Executive(1), Walk), (Subject(0), Walk), (Enforcer, Walk)], 0.86, 41, Z);
            for (a, manner) in s.targets.actors.iter_mut().zip([2, 13, 5, 11, 16, 9]) {
                a.motion.tread.manner = manner;
            }
        }),
        shot("folk-odd", |s| {
            row(s, &[(Civilian(0), Walk), (Civilian(2), Walk), (Civilian(1), Walk), (Civilian(4), Walk)], 0.95, 41, Z);
            for (a, manner) in s.targets.actors.iter_mut().zip([6, 7, 16, 17]) {
                a.motion.tread.manner = manner;
            }
        }),
        shot("folk-run-side", |s| row(s, &[(Civilian(0), Run), (Civilian(1), Run), (Guard, Run)], 1.5, 41, Z)),
        shot("folk-start", |s| drilled(s, &[Civilian(0), Guard], 41, Drill::Start, 1.3, Z * -1.6 - X * 0.3, (V(-3.1, 1.1, 0.), -0.06))),
        shot("folk-start-low", |s| drilled(s, &[Civilian(1)], 42, Drill::Start, 1., Z * -1.2, (V(-2.1, 0.55, 0.), -0.10))),
        shot("folk-rush", |s| drilled(s, &[Guard], 41, Drill::Rush, 1., O, (V(-2.6, 1.0, 0.), -0.05))),
        shot("folk-spot", |s| {
            drilled(s, &[Guard, Civilian(1), Civilian(0)], 41, Drill::Spot, 0., Z * 0., (V(-2.9, 0.95, 0.), -0.06));
            for (n, a) in s.targets.actors.iter_mut().enumerate() {
                a.p = a.p + Z * (n as f32 - 1.) * 0.95;
            }
        }),
        shot("folk-corner", |s| drilled(s, &[Guard, Civilian(1)], 41, Drill::Corner, -1.2, Z * -1.3 - X * 0.2, (V(-3.4, 1.9, 0.6), -0.30))),
        shot("folk-turn", |s| row(s, &[(Guard, Alert), (Civilian(1), Alert), (Enforcer, Alert)], 1.1, 51, X * -1.)),
        // The director in his own rooms (evening.rs), where he really does it.
        shot("evening-desk", |s| at_home(s, 0, V(-0.62, 26.5, -62.45))),
        shot("evening-desk-back", |s| at_home(s, 0, V(2.3, 26.65, -59.9))),
        shot("evening-shelf", |s| at_home(s, 1, V(0.15, 26.75, -61.9))),
        shot("evening-pen-down", |s| at_hand(s, 0, 17.7, V(0.55, 1.25, 0.95), V(-0.1, 0.8, 0.45))),
        shot("evening-pen-up", |s| at_hand(s, 0, 35.1, V(0.55, 1.25, 0.95), V(-0.1, 0.8, 0.45))),
        shot("evening-book-out", |s| at_hand(s, 1, 1.5, V(0.75, 1.5, -0.15), V(0.05, 1.3, 0.5))),
        shot("evening-book-in", |s| at_hand(s, 1, 11.9, V(0.75, 1.5, -0.15), V(0.05, 1.3, 0.5))),
        shot("evening-drink", |s| at_home(s, 2, V(7.75, 26.75, -44.7))),
        shot("evening-window", |s| at_home(s, 3, V(-8.9, 26.7, -49.6))),
        shot("folk-phone-men", |s| callers(s, [Civilian(0), Executive(0)], 9.)),
        shot("folk-phone-women", |s| callers(s, [Civilian(1), Executive(1)], 9.)),
        Shot { name: "folk-eyes", camera: None, fov: 17., play: noticed },
        shot("folk-turn-low", |s| {
            row(s, &[(Guard, Alert), (Civilian(1), Alert), (Civilian(0), Alert)], 0.8, 51, X * -1.);
            low(s)
        }),
        shot("folk-walk-low", |s| {
            row(s, &[(Civilian(0), Walk), (Civilian(1), Walk), (Guard, Walk)], 0.9, 41, Z);
            low(s)
        }),
        shot("machine-turret", |s| machine(s, Role::Turret, true, 0., V(-1.7, 0.75, 0.25))),
        shot("machine-turret-back", |s| machine(s, Role::Turret, true, 0., V(1.3, 0.7, -1.2))),
        shot("machine-turret-dead", |s| machine(s, Role::Turret, false, 0., V(-1.7, 0.75, 0.25))),
        shot("machine-drone", |s| machine(s, Role::Drone, true, 1.6, V(-1.5, -0.5, 0.2))),
        shot("machine-drone-calm", |s| machine(s, Role::Drone, true, 1.6, V(-1.5, -0.5, 0.2))),
        shot("machine-drone-above", |s| machine(s, Role::Drone, true, 0.7, V(-1.1, 0.8, -0.7))),
        shot("machine-drone-dead", |s| machine(s, Role::Drone, false, 0.02, V(-1.1, 1.1, 0.5))),
        shot("machine-camera", |s| watched(s, V(-0.75, -0.40, 0.9))),
        shot("machine-camera-side", |s| watched(s, V(1.1, -0.25, -0.1))),
        shot("folk-fire", |s| row(s, &[(Civilian(0), Work), (Civilian(1), Work), (Civilian(2), Work)], 0.9, 61, X * -1.)),
    ];
    all.extend(drillshots::shots());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_starts_on_top_of_a_planter_or_a_table() {
        // Whoever is placed too close to something solid is pushed out of it, and up is one way out.
        let mut g = Game::new();
        g.menu = false;
        let placed: Vec<V> = g.guards.iter().map(|b| b.b.p).collect();
        for _ in 0..60 {
            g.tick(1. / 120., &[0; 512]);
        }
        for (b, at) in g.guards.iter().zip(placed).filter(|(b, _)| b.role != Role::Drone) {
            assert!((b.b.p.1 - at.1).abs() < 0.05, "{:?} belongs to {at:?} and stands at {:?}", b.look, b.b.p);
        }
    }
}

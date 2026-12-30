//! Films of guards at work: on patrol, startled, searching, firing, striking, being hit, and of
//! people who are afraid. Part of folk.rs, `dev/film drill-notice 0.08 16`.
//!
//! No mind is involved. A script says what somebody thinks at which moment, and one sees what
//! drill.rs and bearing.rs make of it.
use super::*;
use crate::drill::{windup, Drill, Mood, Wits};
use std::cell::Cell;

type Script = fn(&mut Actor, usize, f32, f32);
thread_local! {
    /// What everybody on the stage does now, and since when.
    static SCRIPT: Cell<Option<(Script, f32)>> = const { Cell::new(None) };
}
/// Nobody has a script any more.
pub(super) fn done() {
    SCRIPT.set(None);
}
/// One step of the script, if there is one.
pub(super) fn follow(actors: &mut [Actor], dt: f32) -> bool {
    let Some((script, t)) = SCRIPT.get() else { return false };
    for (n, a) in actors.iter_mut().enumerate() {
        script(a, n, t, dt);
        let step = a.facing * (act_speed(a.motion.act) * dt);
        a.motion.advance(step, a.facing, dt);
    }
    SCRIPT.set(Some((script, t + dt)));
    true
}
/// The laboratories, where there is light.
const LAB: V = V(-9.5, 10., -59.7);

/// Some people in a row, seen from `eye`, who follow a script.
fn play(s: &mut Scenery, looks: &[Look], gap: f32, facing: V, eye: V, down: f32, script: Script) {
    row(s, &looks.iter().map(|&l| (l, Act::Idle)).collect::<Vec<_>>(), gap, 21, facing);
    let away = LAB - MIDDLE;
    for a in &mut s.targets.actors {
        a.p = a.p + away;
        a.motion.drill = Drill::of(a.motion.life.who, Wits::default());
        a.motion.time = a.motion.life.who as f32 * 1.7;
    }
    s.g.b.p = LAB + V(-7., 0., 0.);
    s.g.energy = 0.;
    s.targets.lens = Some((LAB + eye, (eye.0 * -1.).atan2(eye.2), down));
    SCRIPT.set(Some((script, 0.)));
}
/// Seconds after `at`, as if every step were the first one there.
fn just(t: f32, at: f32, dt: f32) -> bool {
    t >= at && t < at + dt
}
fn guard(mood: Mood, look: V) -> Wits {
    Wits { mood, look: Some(look), keen: if mood == Mood::Calm { 0. } else { 1. }, windup: 0.45, ..Wits::default() }
}

/// On patrol, everybody a different way of carrying it.
fn patrol(a: &mut Actor, n: usize, t: f32, dt: f32) {
    if just(t, 0., dt) {
        // The five ways, one after the other.
        (a.motion.drill.who, a.motion.drill.clock) = actor::a_carrier(n);
        a.motion.life.who = a.motion.drill.who;
    }
    a.motion.set(Act::Walk);
}
/// Walks, stops, turns, sets off again.
fn halts(a: &mut Actor, n: usize, t: f32, dt: f32) {
    patrol(a, n, t, dt);
    a.motion.set(if (1.2..2.6).contains(&t) { Act::Idle } else { Act::Walk });
    let goal = if t > 1.8 { Z * -1. } else { X * -1. };
    a.facing = (a.facing + (goal - a.facing) * (5. * dt)).unit();
}
/// Calm, then something is there, then it is clear what.
fn notice(a: &mut Actor, _: usize, t: f32, dt: f32) {
    let to = V(-0.8, 0.05, 0.75);
    let mood = if t < 0.4 { Mood::Calm } else if t < 1.6 { Mood::Wary } else { Mood::Fight };
    a.motion.drill.told(guard(mood, to));
    if t > 0.4 {
        let goal = to.flat().unit();
        a.facing = (a.facing + (goal - a.facing) * (5. * dt)).unit();
    }
    a.motion.set(match mood {
        Mood::Calm => Act::Idle,
        Mood::Wary => Act::Alert,
        _ => Act::Aim,
    });
}
/// Looks for somebody, on the spot and then on the way.
fn search(a: &mut Actor, n: usize, _: f32, _: f32) {
    a.motion.drill.told(Wits { scan: true, look: None, ..guard(Mood::Seek, X) });
    a.motion.set(if n % 2 == 0 { Act::Alert } else { Act::Walk });
}
/// Everything that can go on in a guard, side by side: calm, wary, on the way to look, searching,
/// hunting, fighting. From afar one has to see which is which.
fn moods(a: &mut Actor, n: usize, t: f32, _: f32) {
    let mood = [Mood::Calm, Mood::Wary, Mood::Check, Mood::Seek, Mood::Hunt, Mood::Fight][n % 6];
    a.motion.drill.told(Wits { scan: matches!(mood, Mood::Seek | Mood::Hunt), ..guard(mood, a.facing) });
    a.motion.set(match mood {
        Mood::Calm if t > 1. => Act::Idle,
        Mood::Calm | Mood::Check | Mood::Seek => Act::Walk,
        Mood::Wary => Act::Alert,
        Mood::Hunt => Act::Run,
        Mood::Fight => Act::Aim,
    });
}
/// Calm, wary, searching, hunting, from the other end of the corridor.
fn moods_far(a: &mut Actor, n: usize, t: f32, dt: f32) {
    moods(a, [0, 1, 3, 4][n % 4], t, dt);
}
fn far(s: &mut Scenery, facing: V) {
    play(s, &[Look::Guard; 4], if facing.0 == 0. { 0.9 } else { 0.75 }, facing, V(-5.2, 1.45, 0.), -0.09, moods_far);
    s.targets.lens = Some((LAB + V(8.4, 1.62, 0.), -std::f32::consts::FRAC_PI_2, -0.05));
}
/// Two who have a word with each other, in turns.
fn chat(a: &mut Actor, n: usize, t: f32, _: f32) {
    let speaks = ((t / 3.) as usize + n) % 2 == 0;
    a.facing = if n % 2 == 0 { Z } else { Z * -1. };
    a.motion.drill.told(Wits { talk: Some(speaks), keen: 0.9, look: Some(a.facing), ..Wits::default() });
    a.motion.set(if speaks { Act::Talk } else { Act::Idle });
}
/// Comes to a wall, and pulls the weapon in.
fn tuck(a: &mut Actor, _: usize, t: f32, _: f32) {
    let wall = (t > 0.5) as u8 as f32;
    a.motion.drill.told(Wits { wall, ..guard(if t > 2. { Mood::Check } else { Mood::Calm }, a.facing) });
    a.motion.set(if t > 0.5 { Act::Idle } else { Act::Walk });
}
/// Aims and fires, now and then a step to the side.
fn fire(a: &mut Actor, n: usize, t: f32, dt: f32) {
    a.motion.drill.told(guard(Mood::Fight, a.facing));
    a.motion.set(Act::Aim);
    if just((t + n as f32 * 0.2) % 0.9, 0.75, dt) {
        a.motion.drill.fired(if a.look == Look::Marksman { 1.6 } else { 1. });
    }
}
/// One blow with the weapon after the other.
fn strike(a: &mut Actor, n: usize, t: f32, _: f32) {
    let role = [Role::Guard, Role::Enforcer, Role::Warden, Role::Hunter, Role::Protector][n % 5];
    a.motion.drill.told(Wits { windup: windup(role), ..guard(Mood::Fight, a.facing) });
    let since = (t - 0.3).rem_euclid(1.9);
    a.motion.set(if since < windup(role) && t > 0.3 { Act::Strike } else { Act::Alert });
}
/// A cut from four sides, which nobody dies of.
fn hit(a: &mut Actor, n: usize, t: f32, dt: f32) {
    let mood = if t < 0.3 { Mood::Wary } else { Mood::Fight };
    a.motion.drill.told(guard(mood, a.facing));
    a.motion.set(Act::Alert);
    if just(t, 0.3, dt) {
        let f = a.facing;
        let left = V(f.2, 0., -f.0);
        a.motion.struck([f * -1., f, left, left * -1.][n % 4], 0.);
    }
}
/// The blade stops the blow, and they stand there with their arms open.
fn parry(a: &mut Actor, _: usize, t: f32, dt: f32) {
    let mut w = guard(Mood::Fight, a.facing);
    w.daze = if t > 0.6 { (2.5 - t).max(0.) } else { 0. };
    a.motion.drill.told(w);
    if just(t, 0.6, dt) {
        a.motion.drill.parried();
    }
    a.motion.set(if t < 0.15 { Act::Alert } else if t < 0.6 { Act::Strike } else if t < 2.5 { Act::Stagger } else { Act::Alert });
}
/// Shots nearby: they stare, and then they run.
fn panic(a: &mut Actor, n: usize, t: f32, _: f32) {
    let look = if t < 1.6 || (t + n as f32 * 0.3) % 1.2 > 0.9 { 1. } else { 0. };
    let fear = (t > 0.3) as u8 as f32;
    a.motion.drill.told(Wits { fear, look: Some(V(-1., 0., 0.6)), keen: look * fear, ..Wits::default() });
    a.motion.set(if t < 0.3 { Act::Idle } else if t < 1.4 { Act::Alert } else if t < 3.6 { Act::Run } else { Act::Cower });
}

pub(super) fn shots() -> Vec<Shot> {
    use Look::*;
    let shot = |name, play| Shot { name, camera: None, fov: 40., play };
    const FOUR: [Look; 4] = [Guard, Enforcer, Marksman, Warden];
    const FIVE: [Look; 5] = [Guard, Enforcer, Marksman, Warden, Guard];
    const FOLK: [Look; 4] = [Civilian(0), Civilian(1), Executive(0), Scientist(1)];
    vec![
        shot("drill-patrol", |s| play(s, &FIVE, 0.72, X * -1., V(-4.4, 1.45, 0.), -0.09, patrol)),
        shot("drill-patrol-side", |s| play(s, &FIVE, 0.75, Z, V(-4.8, 1.45, 0.), -0.09, patrol)),
        shot("drill-halt", |s| play(s, &FOUR, 0.85, X * -1., V(-4.4, 1.45, 0.), -0.09, halts)),
        shot("drill-notice", |s| play(s, &FOUR, 0.85, X * -1., V(-3.9, 1.45, 0.), -0.09, notice)),
        shot("drill-notice-close", |s| play(s, &[Guard], 1.0, X * -1., V(-2.2, 1.5, 0.), -0.09, notice)),
        shot("drill-search", |s| play(s, &FOUR, 0.85, X * -1., V(-3.9, 1.45, 0.), -0.09, search)),
        shot("drill-moods", |s| play(s, &[Guard; 6], 0.9, X * -1., V(-5.2, 1.45, 0.), -0.09, moods)),
        shot("drill-moods-side", |s| play(s, &[Guard; 6], 1.05, Z, V(-5.8, 1.45, 0.), -0.09, moods)),
        shot("drill-moods-far", |s| far(s, X)),
        shot("drill-moods-far-side", |s| far(s, Z)),
        shot("drill-wall", |s| play(s, &FOUR, 0.85, X * -1., V(-3.4, 1.45, 0.), -0.07, tuck)),
        shot("drill-wall-side", |s| play(s, &[Guard, Enforcer, Warden], 1.1, Z, V(-3.4, 1.45, 0.), -0.07, tuck)),
        shot("drill-chat", |s| play(s, &[Guard, Enforcer], 1.15, Z, V(-2.7, 1.45, 0.), -0.09, chat)),
        shot("drill-fire", |s| play(s, &FOUR, 0.85, X * -1., V(-3.9, 1.45, 0.), -0.09, fire)),
        shot("drill-fire-side", |s| play(s, &[Guard, Enforcer, Marksman], 1.1, Z, V(-3.9, 1.45, 0.), -0.09, fire)),
        shot("drill-recoil", |s| {
            play(s, &[Guard, Marksman], 1.25, Z, V(-2.3, 1.5, 0.), -0.04, fire);
            s.hold(&[], 0.72)
        }),
        shot("drill-carry", |s| play(s, &[Guard, Enforcer, Marksman], 0.8, X * -1., V(-2.4, 1.35, 0.), -0.05, patrol)),
        shot("drill-carry-other", |s| play(s, &[Enforcer, Warden, Warden, Marksman, Marksman], 0.8, X * -1., V(-2.4, 1.35, 0.), -0.05, patrol)),
        shot("drill-strike", |s| play(s, &[Enforcer, Warden, Hunter, Protector], 0.85, X * -1., V(-4.4, 1.45, 0.), -0.09, strike)),
        shot("drill-strike-side", |s| play(s, &[Guard, Enforcer, Warden], 1.1, Z, V(-4.2, 1.45, 0.), -0.09, strike)),
        shot("drill-hit", |s| play(s, &[Warden, Warden, Enforcer, Enforcer], 0.85, X * -1., V(-3.9, 1.45, 0.), -0.09, hit)),
        shot("drill-hit-side", |s| play(s, &[Warden, Warden, Enforcer], 1.1, Z, V(-3.9, 1.45, 0.), -0.09, hit)),
        shot("drill-parry", |s| play(s, &[Guard, Enforcer, Warden], 1.1, X * -1., V(-3.9, 1.45, 0.), -0.09, parry)),
        shot("drill-panic", |s| play(s, &FOLK, 0.85, X * -1., V(-3.9, 1.45, 0.), -0.09, panic)),
        shot("drill-panic-side", |s| play(s, &FOLK, 0.85, Z, V(-4.2, 1.45, 0.), -0.09, panic)),
    ]
}

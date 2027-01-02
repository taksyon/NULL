//! A look for holes in CROUCH pressed anew in a slide, which ends it in a crouch at once.
//!
//! landslide.rs has the rule as it was meant. These tests go where it was not: the key
//! tapped fast for gain, the press in the first step, in the air, with the key that stays
//! crouched, and around a save. Nothing here repairs anything. A test that is switched off
//! with `#[ignore]` names a defect that is still in the game.
use super::*;

const TICK: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
const CTRL: usize = 224;

fn mission() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.hushed = true;
    g.cams.iter_mut().for_each(|c| c.dead = true);
    g.yaw = 0.;
    g.pitch = 0.;
    g
}
fn street() -> Game {
    let mut g = mission();
    g.guards.truncate(1);
    g.guards[0].b.p = V(60., 0.3, -40.);
    g
}
fn held(keys: &[usize]) -> [u8; 512] {
    let mut all = [0; 512];
    keys.iter().for_each(|&k| all[k] = 1);
    all
}
fn hold(g: &mut Game, keys: &[usize], seconds: f32) {
    let all = held(keys);
    for _ in 0..(seconds / TICK).round() as usize {
        g.tick(TICK, &all);
    }
}
fn speed(g: &Game) -> f32 {
    g.b.v.flat().len()
}
/// Thirty metres north from a flying start with keys chosen anew in every step: seconds,
/// top speed, slides begun, footholds.
fn thirty(mut keys: impl FnMut(&Game, usize) -> Vec<usize>) -> (f32, f32, usize, usize) {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    g.sounds.clear();
    let from = g.b.p.2;
    let (mut top, mut skids, mut holds): (f32, usize, usize) = (0., 0, 0);
    for step in 0..2400 {
        if from - g.b.p.2 >= 30. {
            return (step as f32 * TICK, top, skids, holds);
        }
        let k = keys(&g, step);
        g.tick(TICK, &held(&k));
        skids += g.sounds.iter().filter(|c| matches!(c, Cue::Skid(_))).count();
        holds += g.sounds.iter().filter(|c| matches!(c, Cue::Foothold(_))).count();
        g.sounds.clear();
        top = top.max(speed(&g));
    }
    panic!("never got thirty metres far: {:?}", g.b.p);
}


/// A sprint north and half of a slide, with CROUCH let go again.
fn sliding(mut g: Game) -> Game {
    g.b.p = V(0., 0.3, 19.);
    hold(&mut g, &[W, SHIFT], 1.2);
    hold(&mut g, &[W, SHIFT, CTRL], 0.2);
    hold(&mut g, &[W, SHIFT], 0.1);
    assert!(g.slide > 0.3 && !g.crouch);
    g
}
fn tapping(period: usize, down: usize) -> (f32, f32, usize, usize) {
    thirty(|_, step| if step % period < down { vec![W, SHIFT, CTRL] } else { vec![W, SHIFT] })
}

/// Measured: the sprint takes 3.75 s over thirty metres. Taps a finger can do (the key down
/// for a thirtieth of a second or longer) take 3.70 to 4.2 s, with a slide and its noise
/// of five metres at every second press.
#[test]
fn crouch_tapped_as_fast_as_a_finger_can_is_no_quicker_than_the_sprint() {
    let sprint = thirty(|_, _| vec![W, SHIFT]).0;
    for (period, down) in [(8, 4), (12, 4), (16, 4), (12, 6), (24, 12), (40, 20)] {
        let tapped = tapping(period, down);
        assert!(tapped.0 > sprint * 0.97, "{period}/{down}: {tapped:?} against {sprint}");
        assert!(tapped.1 < 10.2, "{tapped:?}");
    }
}

/// Every second press begins a new slide with its push, the press between ends it before it
/// has slowed down. Down for one step in two: 2.96 s instead of 3.75 s, 89 slides and top
/// speed 11.2 m/s. Before the press ended a slide, chained slides took 4.6 s.
#[test]
fn crouch_tapped_in_every_second_step_is_no_quicker_than_the_sprint() {
    let sprint = thirty(|_, _| vec![W, SHIFT]).0;
    let tapped = tapping(2, 1);
    assert!(tapped.0 > sprint * 0.97 && tapped.1 < 10.2, "{tapped:?} against {sprint}");
}

/// Down for one picture at 60 a second, up for three: 3.53 s, and 27 slides are heard.
#[test]
fn crouch_tapped_for_one_picture_in_four_is_no_quicker_than_the_sprint() {
    let sprint = thirty(|_, _| vec![W, SHIFT]).0;
    let tapped = tapping(8, 2);
    assert!(tapped.0 > sprint * 0.97, "{tapped:?} against {sprint}");
}

#[test]
fn the_press_in_the_third_step_of_a_slide_ends_it_without_a_jump_of_the_eyes() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.2);
    let from = g.b.p.2;
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    hold(&mut g, &[W, SHIFT], TICK);
    let eye = g.eye().1;
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide <= 0. && g.crouch && (g.eye().1 - eye).abs() < 0.08, "{} {}", g.slide, g.eye().1 - eye);
    let mut last = g.eye().1;
    for _ in 0..120 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0. && g.eye().1 <= last + 0.001 && last - g.eye().1 < 0.08);
        last = g.eye().1;
    }
    // Less than half of a whole slide, which goes 5.6 m.
    assert!(from - g.b.p.2 < 3., "{}", from - g.b.p.2);
}

/// Carried over an edge, the slide is ended by the press as well: without a sound, since
/// no boot finds hold in the air. Noticed and left alone: from there on the body is
/// crouched in the air and loses its speed as any crouch does, 7.7 m/s down to 2.4 m/s in a
/// fall of three metres, and lands two metres short of where the slide would have taken it.
#[test]
fn the_press_in_the_air_ends_the_slide_without_the_sound_of_a_boot() {
    let mut g = sliding(street());
    g.b.p.1 += 3.;
    hold(&mut g, &[W, SHIFT], TICK);
    assert!(!g.b.ground && g.slide > 0.);
    g.sounds.clear();
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide <= 0. && g.crouch && !g.sounds.iter().any(|c| matches!(c, Cue::Foothold(_) | Cue::Skid(_))), "{:?}", g.sounds);
}

/// A tap of the key that stays begins a slide at a sprint, and then the body counts as
/// crouched all through it. So the held key is never "pressed anew" and does nothing.
#[test]
fn a_slide_begun_with_the_key_that_stays_is_ended_by_the_held_key_too() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.2);
    g.key(keys::SNEAK);
    hold(&mut g, &[W, SHIFT], 0.2);
    assert!(g.slide > 0.);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide <= 0., "still sliding: {}", g.slide);
}

#[test]
fn the_key_that_stays_and_the_held_key_together_end_a_slide_once_and_twice_the_key_stands_up() {
    // CROUCH held all through, then the key that stays: down, and down after letting go.
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.2);
    hold(&mut g, &[W, SHIFT, CTRL], 0.2);
    g.sounds.clear();
    g.key(keys::SNEAK);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide <= 0. && g.sneak && g.sounds.iter().filter(|c| matches!(c, Cue::Foothold(_))).count() == 1, "{:?}", g.sounds);
    hold(&mut g, &[W, SHIFT], 0.5);
    assert!(g.crouch && speed(&g) < 2.6);
    // Pressed twice in two steps: the slide is over and the player is on his feet, running.
    let mut g = sliding(street());
    g.key(keys::SNEAK);
    hold(&mut g, &[W, SHIFT], TICK);
    g.key(keys::SNEAK);
    hold(&mut g, &[W, SHIFT], 0.3);
    assert!(g.slide <= 0. && !g.crouch && !g.sneak && speed(&g) > 7.5);
}

#[test]
fn a_save_before_the_press_and_one_after_it_go_on_as_the_game_itself() {
    // A save with sounds still waiting is not read back, so they are played first.
    let load = |g: &mut Game| {
        g.sounds.clear();
        let mut loaded = crate::store::decode::<Game>(&crate::store::encode(g)).expect("the save cannot be read");
        loaded.menu = false;
        loaded
    };
    let mut g = sliding(mission());
    let mut before = load(&mut g);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    let mut after = load(&mut g);
    hold(&mut before, &[W, SHIFT, CTRL], TICK);
    for g in [&mut g, &mut before, &mut after] {
        hold(g, &[W, SHIFT, CTRL], 0.3);
        assert!(g.slide <= 0. && g.crouch);
    }
    assert!((g.b.p - before.b.p).len() < 0.01 && (g.b.p - after.b.p).len() < 0.01, "{:?} {:?} {:?}", g.b.p, before.b.p, after.b.p);
    // Saved in a slide with CROUCH held: the key still held after loading is no new press.
    let mut g = mission();
    g.b.p = V(0., 0.3, 19.);
    hold(&mut g, &[W, SHIFT], 1.2);
    hold(&mut g, &[W, SHIFT, CTRL], 0.2);
    let mut loaded = load(&mut g);
    hold(&mut loaded, &[W, SHIFT, CTRL], TICK);
    assert!(loaded.slide > 0.);
}

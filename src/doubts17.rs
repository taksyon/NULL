//! More doubts about the slide and the sprint: fast displays, the launcher, the ways out by a power, and the legs that find their run again.
//!
//! The first file of doubts (doubts16.rs) tried the ends of a slide that the rules know.
//! This one asks what the picture does on a display faster than the simulation, where a
//! round goes while the head is still sinking, and whether the softer pick-up of speed
//! (skid.rs, `Game.regain`) can be carried into something that has nothing to do with a
//! slide. Those marked `ignore` fail today: the comment above says what fails and whose it is.
use super::between::Between;
use super::stress::splits;
use super::*;

const TICK: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
const CTRL: usize = 224;
const SPACE: usize = 44;

fn street() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.hushed = true;
    g.guards.truncate(1);
    g.guards[0].b.p = V(60., 0.3, -40.);
    g.cams.iter_mut().for_each(|c| c.dead = true);
    g.yaw = 0.;
    g.pitch = 0.;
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
fn sliding(seconds: f32) -> Game {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], seconds);
    g
}

/// A display faster than the simulation shows moments between two steps (between.rs). The
/// eyes of such a picture should be as far between the two steps as the moment is.
///
/// It failed (between.rs `Moment::mix` with headwork.rs `cushion` and `nod_slide`) while
/// `Game.low` was blended between two steps and `Poise.bowed`, `slid`, `skid`, `sunk`, `lain`
/// and `plain` were not: the cushion adds `0.62 * (low - bowed)` to the eyes, which took the
/// blended `low` out again, so the eyes stood still in every second picture of every crouch.
///
/// `before` is held for a second, then each of `then` for its seconds while the pictures are
/// measured, `rate` of them a second. Every picture has to lie on the straight line between
/// the two steps around it, as far along as its moment is, and while the head goes down or
/// up no picture may show the height of the one before.
///
/// The arms hang on these eyes and go by the same timers and by the cycle of the steps, so
/// the timers are asked as well: each is between its two steps in a picture between them.
fn pictures(before: &[usize], then: &[(&[usize], f32)], rate: f64, what: &str) {
    let mut g = street();
    hold(&mut g, before, 1.);
    let mut between = Between::default();
    let eyes = |g: &Game| g.sight().0;
    let timers = |g: &Game| {
        let p = &g.poise;
        [p.slid, p.sunk, p.bowed, p.plain, p.skid.min(1.), p.lain.min(1.), p.rush, p.crept, p.footing]
    };
    let mut rest = 0f64;
    let (mut last, mut due_last, mut was, mut old) = (eyes(&g), eyes(&g), eyes(&g), timers(&g));
    let (mut still, mut moving) = (0, 0);
    for (keys, seconds) in then {
        let keys = held(keys);
        for picture in 0..(*seconds as f64 * rate) as usize {
            // The steps of this picture one by one, to know the two that it lies between.
            rest += 1. / rate;
            while rest >= game::STEP {
                (was, old) = (eyes(&g), timers(&g));
                between.advance(&mut g, &mut 0., game::STEP, &keys);
                rest -= game::STEP;
            }
            let part = (rest / game::STEP) as f32;
            let (now, new) = (eyes(&g), timers(&g));
            between.show(&mut g, part);
            let (seen, shown) = (eyes(&g), timers(&g));
            between.hide(&mut g);
            let line = was + (now - was) * part;
            let off = (seen - line).len();
            assert!(off < 0.004, "{what} at {rate} Hz, picture {picture}: the eyes go from {was:?} to {now:?}, and the picture {part} of the way has them at {seen:?}");
            for (i, ((a, b), c)) in old.iter().zip(&new).zip(&shown).enumerate() {
                // A clock that began anew in this step runs from nothing.
                let a = if (i == 4 || i == 5) && b < a { 0. } else { *a };
                assert!((c - (a + (b - a) * part)).abs() < 1e-4, "{what} at {rate} Hz, picture {picture}: a timer goes from {a} to {b}, and the picture {part} of the way has {c}");
            }
            // Where the steps themselves say the eyes went since the last picture.
            let due = (line.1 - due_last.1).abs();
            if due > 0.002 {
                moving += 1;
                still += ((seen.1 - last.1).abs() < due * 0.5) as i32;
            }
            (last, due_last) = (seen, line);
        }
    }
    println!("{what} at {rate} Hz: {still} of {moving} pictures stood still");
    assert!(moving > 5 && still == 0, "{what} at {rate} Hz: in {still} of {moving} pictures the eyes stood where they were in the picture before, while the head went down or up");
}

#[test]
fn on_a_fast_display_the_eyes_of_a_picture_between_two_steps_are_between_them_in_a_slide() {
    for rate in [240., 144., 165.] {
        pictures(&[W, SHIFT], &[(&[W, SHIFT, CTRL], 0.4), (&[W, SHIFT], 0.6)], rate, "a slide and the way up");
    }
}
#[test]
fn on_a_fast_display_the_eyes_of_a_picture_between_two_steps_are_between_them_in_a_crouch() {
    for rate in [240., 144., 165.] {
        pictures(&[], &[(&[CTRL], 0.4)], rate, "crouching");
        pictures(&[W], &[(&[W, CTRL], 0.4)], rate, "crouching out of a walk");
    }
}
#[test]
fn on_a_fast_display_the_eyes_of_a_picture_between_two_steps_are_between_them_when_standing_up() {
    for rate in [240., 144., 165.] {
        pictures(&[CTRL], &[(&[], 0.5)], rate, "standing up");
        pictures(&[W, CTRL], &[(&[W, SHIFT], 0.5)], rate, "standing up into a run");
    }
}

/// The round leaves the eye of the rules along the aim of the rules. The picture of the
/// first moments of a slide is taken from lower down and tipped up. Measured ten metres
/// ahead: how far from the middle of the picture does the round arrive?
///
/// It was 29 cm beside the crosshair, seven steps into the slide, while the view tipped up
/// by 2 degrees as the feet shot ahead (headwork.rs `nod_slide`), and three times as much at
/// 30 m. The tip is gone. What is left is that the picture is taken from lower down than the
/// round starts: the same at every distance, and held to what a crouch out of a walk has
/// for a moment, which is measured here as well.
#[test]
fn a_round_fired_while_dropping_into_a_slide_arrives_within_a_hand_of_the_crosshair() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    let mut worst = (0f32, 0);
    for step in 0..90 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        let (at, yaw, pitch, _) = g.sight();
        let seen = at + V(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()) * 10.;
        let goes = g.eye() + g.shot() * 10.;
        let miss = (seen - goes).len();
        if miss > worst.0 {
            worst = (miss, step);
        }
    }
    // The same measure for a sprint and for an ordinary crouch out of a walk.
    let mut usual = 0f32;
    let mut h = street();
    for keys in [&[W, SHIFT][..], &[W], &[W, CTRL], &[W]] {
        for _ in 0..120 {
            hold(&mut h, keys, TICK);
            let (at, yaw, pitch, _) = h.sight();
            let seen = at + V(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()) * 10.;
            usual = usual.max((seen - (h.eye() + h.shot() * 10.)).len());
        }
    }
    println!("running, walking and crouching: {usual} m");
    println!("furthest from the crosshair at 10 m: {} m, {} steps into the slide", worst.0, worst.1);
    assert!(worst.0 <= usual + 0.002 && usual < 0.1, "{worst:?}, and {usual} m otherwise");
}

/// Where the picture is taken from, measured from the feet. A Glitch lets the picture
/// travel behind the body for a moment: that journey is left out.
fn own(g: &Game) -> V {
    g.sight().0 - g.camera() + g.eye() - g.b.p
}
// The drop into a plain slide moves the eyes up to 5.4 cm in one step. More than that is a jolt.
fn jolts(g: &mut Game, keys: &[usize], steps: usize, what: &str) {
    let mut last = (g.nod().roll, own(&g));
    for step in 0..steps {
        hold(g, keys, TICK);
        let now = (g.nod().roll, own(g));
        let (roll, moved) = ((now.0 - last.0).abs(), (now.1 - last.1).len());
        assert!(roll < 0.006, "{what}, step {step}: the tilt goes from {} to {} in one step", last.0, now.0);
        assert!(moved < 0.06, "{what}, step {step}: the eyes move {moved} m against the body in one step, {:?} to {:?}", last.1, now.1);
        last = now;
    }
}

/// The ways out of a slide that a power gives, and a shot, at three moments of it.
#[test]
fn a_power_or_a_shot_in_a_slide_never_moves_the_head_in_one_step() {
    type Way = fn(&mut Game);
    // A cut is left out: it turns the head by itself, in a slide as much as at a run
    // (dev/play with `eyes` gives the same jolt for both).
    let ways: [(&str, Way); 3] = [
        ("a glitch", |g| {
            g.power(0);
        }),
        ("overclock", |g| g.power(1)),
        ("a shot", |g| g.fire()),
    ];
    for (name, way) in ways {
        for seconds in [0.03, 0.12, 0.4] {
            let mut g = sliding(seconds);
            g.energy = 100.;
            g.owned.iter_mut().for_each(|o| *o = true);
            assert!(g.slide > 0.);
            // The step in which it happens counts too, but a turn of the mouse is not a jolt.
            let before = (g.nod().roll, own(&g));
            way(&mut g);
            {
                let now = (g.nod().roll, own(&g));
                assert!((now.0 - before.0).abs() < 0.006 && (now.1 - before.1).len() < 0.06, "{name} {seconds} s into a slide: at once {before:?} to {now:?}");
            }
            jolts(&mut g, &[W, SHIFT, CTRL], 60, &format!("{name} {seconds} s into a slide"));
            jolts(&mut g, &[W, SHIFT], 120, &format!("{name} {seconds} s into a slide, then running"));
        }
    }
}

/// The soft pick-up of speed belongs to the quarter of a second after a slide.
///
/// It failed while `regain` was counted down in `walk`: whoever flies (NOCLIP) does not
/// walk, so the count stood still, and the first quarter of a second on the ground a
/// minute later was still the slow start of somebody who has just slid. Now the step
/// itself counts (game.rs `tick`).
#[test]
    // Needs the soft start after a slide, which is switched off (skid::SOFT_START).
    #[ignore]
fn the_slow_start_after_a_slide_is_not_kept_for_later_by_flying() {
    let mut g = sliding(0.2);
    while g.slide > 0. {
        hold(&mut g, &[W, SHIFT], TICK);
    }
    assert!(g.regain > 0.2);
    g.toggle_fly();
    hold(&mut g, &[W], 3.);
    assert!(g.regain == 0., "three seconds later the legs still have {} s of slow start left", g.regain);
}

#[test]
fn the_slow_start_after_a_slide_is_over_a_third_of_a_second_later_whatever_was_pressed() {
    for seconds in [0.03, 0.3, 0.7] {
        for after in [&[W, SHIFT][..], &[W, SHIFT, SPACE], &[W, CTRL], &[], &[SPACE]] {
            let mut g = sliding(seconds);
            while g.slide > 0. {
                hold(&mut g, after, TICK);
            }
            hold(&mut g, after, 0.3);
            assert!(g.regain == 0., "{seconds} {after:?}: {}", g.regain);
            // And a sprint from standing, later, is the sprint it always was.
            hold(&mut g, &[], 1.);
            hold(&mut g, &[W, SHIFT], 0.15);
            assert!(g.b.v.flat().len() > 7.5, "{seconds} {after:?}: a sprint from standing reaches only {} m/s in 0.15 s", g.b.v.flat().len());
        }
    }
}

#[test]
    // Needs the soft start after a slide, which is switched off (skid::SOFT_START).
    #[ignore]
fn a_game_saved_while_the_legs_find_their_run_again_goes_on_the_same() {
    for more in [1usize, 10, 25] {
        let mut g = sliding(0.2);
        while g.slide > 0. {
            hold(&mut g, &[W, SHIFT], TICK);
        }
        hold(&mut g, &[W, SHIFT], more as f32 * TICK);
        assert!(g.regain > 0.);
        assert_eq!(splits(&g, &held(&[W, SHIFT]), &[], 120), None, "saved {more} steps after the slide");
    }
}

/// A jump out of a slide that lands within the quarter of a second cannot happen, and one
/// that ends the slide in the air never begins the slow start at all.
#[test]
fn a_slide_that_ends_in_the_air_leaves_no_slow_start_for_the_landing() {
    let mut g = sliding(0.3);
    hold(&mut g, &[W, SHIFT, SPACE], 0.05);
    assert!(g.slide <= 0. && !g.b.ground);
    for _ in 0..200 {
        hold(&mut g, &[W, SHIFT], TICK);
        assert!(g.regain == 0., "{}", g.regain);
    }
}

/// The grapple cast steeply upwards three hundredths of a second into a slide.
///
/// Six steps after the cast the tilt of the head changes by 0.007 in one step, more than
/// the slide tilts it by itself. Measured: that is the line's own nod (grapple.rs
/// `nod_line`), the jerk towards the claw when the line goes taut, 0.008 in its first step.
/// The same cast at a run tilts the head by 0.0087 in one step, more than in the slide,
/// where the slide's own tilt happens to go the other way. So the slide is held to what is
/// left when the line's part is taken away, and the whole to the same cast at a run.
#[test]
fn a_line_cast_in_the_first_moment_of_a_slide_tilts_the_head_no_harder_than_the_same_cast_at_a_run() {
    let cast = |slide: bool| {
        let keys: &[usize] = if slide { &[W, SHIFT, CTRL] } else { &[W, SHIFT] };
        let mut g = if slide { sliding(0.03) } else { sliding(0.) };
        hold(&mut g, keys, if slide { 0. } else { 0.03 });
        g.owned.iter_mut().for_each(|o| *o = true);
        g.pitch = 0.7;
        g.cast_line();
        let (mut last, mut worst, mut tugs) = ((g.nod().roll, g.nod_line().roll, own(&g)), 0f32, 0f32);
        for step in 0..60 {
            hold(&mut g, keys, TICK);
            let now = (g.nod().roll, g.nod_line().roll, own(&g));
            let (all, line) = (now.0 - last.0, now.1 - last.1);
            assert!((all - line).abs() < 0.006, "slide {slide}, step {step}: without the line the tilt goes by {} in one step", all - line);
            assert!((now.2 - last.2).len() < 0.06, "slide {slide}, step {step}: the eyes move {} m against the body in one step", (now.2 - last.2).len());
            (worst, tugs, last) = (worst.max(all.abs()), tugs.max(line.abs()), now);
        }
        assert!(tugs > 0.004, "slide {slide}: the line never went taut, {tugs}");
        worst
    };
    let (slide, run) = (cast(true), cast(false));
    println!("the hardest tilt in one step: {slide} in a slide, {run} at a run");
    assert!(slide < run + 0.001, "{slide} in a slide, {run} at a run");
}

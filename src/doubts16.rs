//! Doubts about the slide and the sprint: tests by somebody who did not build them, about what their builders did not try.
//!
//! The slide got a picture of its own: the head sinks and tilts (headwork.rs), the body lies
//! down by weights that never jump (glide.rs), the ground throws spray (skid.rs). Each test
//! here began as an attempt to make one of those jump, stick or go on after the slide was
//! over. Those marked `ignore` still break it: the comment above says what fails.
use super::stress::splits;
use super::*;

const TICK: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
const CTRL: usize = 224;
const SPACE: usize = 44;

/// The player alone on the street, looking north.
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
/// A sprint north and `seconds` of a slide.
fn sliding(seconds: f32) -> Game {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], seconds);
    g
}
/// Everything of the slide that is only picture and sound is at rest again.
fn at_rest(g: &Game) -> Result<(), String> {
    let (s, p) = (&g.glide, &g.poise);
    if g.slide > 0. || s.down != 0. || s.leave != 0. || p.slid > 0.01 || g.skidding().is_some() || g.ambience(false).skid.is_some() {
        return Err(format!("slide {} glide {s:?} slid {} skidding {:?}", g.slide, p.slid, g.skidding()));
    }
    Ok(())
}

/// Slides can be chained: CROUCH let go and pressed again as soon as the first is over, with
/// SPRINT held all the time. The head is then still down and tilted from the first one.
///
/// It failed once: `Poise.skid` is set to 0 when the second slide begins while `Poise.slid`
/// is still up, and the roll and the sinking of the head were multiplied by that clock. So in
/// the one step in which the second slide began the head came up by about 13 cm and the tilt
/// of 4 degrees was gone, and the blade arm's clip started over. Head and arms now have
/// clocks of their own (`Poise.sunk`, `Poise.lain`).
#[test]
fn a_second_slide_right_after_the_first_does_not_throw_the_head_up_for_one_picture() {
    for pause in [0usize, 6, 12, 24] {
        let mut g = sliding(0.2);
        // CROUCH is let go, the slide runs out by itself and the sprint goes on.
        while g.slide > 0. {
            hold(&mut g, &[W, SHIFT], TICK);
        }
        let mut took = 0;
        while g.b.v.flat().len() <= 6.3 && took < 120 {
            hold(&mut g, &[W, SHIFT], TICK);
            took += 1;
        }
        hold(&mut g, &[W, SHIFT], pause as f32 * TICK);
        println!("{pause}: fast enough again {took} steps after the slide, the head is still {} in it", g.poise.slid);
        assert!(g.b.v.flat().len() > 6.2, "{pause}: too slow for a second slide");
        let mut last = (g.nod(), g.sight().0 - g.eye());
        for step in 0..40 {
            hold(&mut g, &[W, SHIFT, CTRL], TICK);
            if step == 0 {
                assert!(g.slide > 0., "{pause}: no second slide");
            }
            let now = (g.nod(), g.sight().0 - g.eye());
            // The sinking of the head alone. What `sight` adds beyond it is the cushion, which
            // moves against the body on purpose in the step in which the rules drop the eyes.
            let (roll, rise) = ((now.0.roll - last.0.roll).abs(), (now.0.shift - last.0.shift).len());
            assert!(roll < 0.006, "{pause} steps after the first, step {step}: the tilt changes by {roll} in one step, from {} to {}", last.0.roll, now.0.roll);
            assert!(rise < 0.01, "{pause} steps after the first, step {step}: the head moves {rise} m in one step");
            last = now;
        }
    }
}

/// NOCLIP (F2) switched on in the middle of a slide.
///
/// It failed while `Glide::follow` was called in `walk`: whoever flies does not walk, so the
/// body went on lying in its slide under the eyes for the whole flight. Now `Game::tick`
/// calls it after either way of moving.
#[test]
fn whoever_begins_to_fly_in_the_middle_of_a_slide_does_not_go_on_lying_in_it() {
    let mut g = sliding(0.3);
    assert!(g.glide.down > 0.9 && g.poise.slid > 0.9);
    g.toggle_fly();
    hold(&mut g, &[W], 2.);
    assert!(g.slide <= 0.);
    assert!(g.glide.down == 0., "two seconds into the flight the body is still {} down", g.glide.down);
    assert!(g.poise.slid < 0.01, "two seconds into the flight the head is still {} in the slide", g.poise.slid);
    assert!(g.nod().roll.abs() < 0.01, "the head is still tilted by {}", g.nod().roll);
}

#[test]
fn a_slide_saved_at_any_moment_goes_on_with_the_same_picture() {
    // On the way down, lying, in the last step, on the way up into the run and into the crouch.
    for (seconds, after) in [(0.02, &[W, SHIFT, CTRL][..]), (0.1, &[W, SHIFT, CTRL]), (0.4, &[W, SHIFT, CTRL]), (0.74, &[W, SHIFT]), (0.74, &[W, CTRL]), (0.8, &[W, SHIFT]), (0.85, &[W, CTRL]), (0.95, &[])] {
        let g = sliding(seconds);
        assert!(g.glide.down > 0., "{seconds}");
        assert_eq!(splits(&g, &held(after), &[], 240), None, "saved {seconds} s into the slide");
    }
}

#[test]
fn however_a_slide_ends_its_picture_and_its_sound_are_at_rest_soon_after() {
    type End = fn(&mut Game);
    let ends: [(&str, End); 7] = [
        ("time", |g| hold(g, &[W, CTRL], 0.8)),
        ("a jump", |g| hold(g, &[W, SHIFT, SPACE], 0.1)),
        ("a glitch", |g| g.slide = 0.),
        ("a wall", |g| {
            g.b.v = O;
            hold(g, &[CTRL], 0.05)
        }),
        ("the air", |g| {
            g.b.p = g.b.p + Y * 6.;
            g.b.ground = false;
            hold(g, &[W], 0.05)
        }),
        ("death and a refill", |g| {
            g.hp = 0.;
            hold(g, &[], 0.5);
            assert!(g.frozen() && g.ambience(g.frozen()).skid.is_none(), "the slide is heard on the screen of the dead");
            g.refill();
        }),
        ("a tackle of the glitch kind", |g| {
            g.slide = 0.;
            g.b.v = O;
        }),
    ];
    for (name, end) in ends {
        for seconds in [0.03, 0.3, 0.6] {
            let mut g = sliding(seconds);
            assert!(g.slide > 0., "{name}");
            end(&mut g);
            hold(&mut g, &[], 2.5);
            if let Err(still) = at_rest(&g) {
                panic!("a slide of {seconds} s ended by {name}: {still}");
            }
            assert!(g.nod().roll.abs() < 0.002 && (g.sight().0 - g.camera()).len() < 0.002, "{name}: the head is not back, {:?}", g.nod());
        }
    }
}

#[test]
fn a_slide_never_puts_the_eyes_into_something_solid_not_even_at_a_wall() {
    // North of the start the street ends at the tower: a sprint from every distance, so that
    // the slide meets whatever stands there in every one of its phases.
    for start in 0..24 {
        let mut g = street();
        g.b.p = V(0.4 * (start % 5) as f32, g.b.p.1, 19. - start as f32);
        for step in 0..420 {
            let keys: &[usize] = match step {
                0..110 => &[W, SHIFT],
                110..150 => &[W, SHIFT, CTRL],
                150..300 => &[W, CTRL],
                _ => &[W],
            };
            g.tick(TICK, &held(keys));
            let head = bounds(g.sight().0, V(0.04, 0.04, 0.04));
            assert!(!g.w.iter().any(|b| b.overlaps(head)), "from z {}: step {step}, the eyes are inside something at {:?}", 19 - start, g.sight().0);
        }
    }
}

#[test]
fn nobody_who_does_not_slide_has_anything_of_a_slide_about_them() {
    let mut g = street();
    for keys in [&[W, CTRL][..], &[], &[W, SHIFT], &[W, SHIFT, SPACE], &[]] {
        for _ in 0..120 {
            g.tick(TICK, &held(keys));
            assert!(g.glide.down == 0. && g.glide.leave == 0. && g.poise.slid == 0. && g.skidding().is_none());
        }
    }
}

/// Time slowed down (the pace of the cheat page) is the same slide, only with more pictures.
#[test]
fn a_slide_in_slow_time_ends_with_the_head_where_the_rules_have_it() {
    let mut g = street();
    for (dt, steps) in [(TICK, 120), (TICK * 0.25, 2000)] {
        for step in 0..steps {
            let keys: &[usize] = if step < steps / 3 { &[W, SHIFT, CTRL] } else { &[W, SHIFT] };
            let before = g.nod();
            g.tick(dt, &held(if step == 0 { &[W, SHIFT] } else { keys }));
            let now = g.nod();
            assert!((now.roll - before.roll).abs() < 0.006, "dt {dt} step {step}: {} to {}", before.roll, now.roll);
        }
    }
}

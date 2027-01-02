//! A sprint jump that lands in a slide: tests of the rule, one for each way it could go wrong.
//!
//! The rule is in `Game::walk` (game.rs) and skid.rs: whoever jumps at a sprint, presses
//! CROUCH in the air and still holds it with SPRINT and forward when the boots come down goes
//! straight into a slide, a little less of one than from the ground (`skid::LANDING`). Every
//! key here goes the way of the real ones, through `Game::tick`.
use super::*;

const TICK: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
const CTRL: usize = 224;
const SPACE: usize = 44;

/// The player on the street, looking north, with everybody of the mission around: a save
/// only loads with the full cast, and a body for the shoulder has to come from somewhere.
fn mission() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.hushed = true;
    g.cams.iter_mut().for_each(|c| c.dead = true);
    g.yaw = 0.;
    g.pitch = 0.;
    g
}
/// The same alone.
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
/// Hold `keys` until the boots are down, at most two seconds. Tells how many steps it took.
fn until_down(g: &mut Game, keys: &[usize]) -> usize {
    let all = held(keys);
    for step in 0..240 {
        if g.b.ground {
            return step;
        }
        g.tick(TICK, &all);
    }
    panic!("never came down: {:?}", g.b.p);
}
fn speed(g: &Game) -> f32 {
    g.b.v.flat().len()
}
/// A sprint north and a jump, with the boots just off the ground.
fn jumped() -> Game {
    leaps(street())
}
fn leaps(mut g: Game) -> Game {
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, SPACE], 0.1);
    assert!(!g.b.ground && g.dashed && speed(&g) > 7.9, "no sprint jump: {} m/s", speed(&g));
    g
}
/// The same, down again with `air` held on the way and `after` from the landing on, for one
/// step: was that landing a slide?
fn lands(air: &[usize], after: &[usize]) -> Game {
    let mut g = jumped();
    until_down(&mut g, air);
    hold(&mut g, after, TICK);
    g
}
/// How a slide runs from its first step: the speed it begins with, the seconds it lasts and
/// the metres it covers.
fn measured(g: &mut Game, keys: &[usize]) -> (f32, f32, f32) {
    assert!(g.slide > 0., "no slide to measure");
    let (first, from) = (speed(g), g.b.p);
    let mut steps = 1;
    while g.slide > 0. {
        hold(g, keys, TICK);
        steps += 1;
        assert!(steps < 240, "the slide never ends");
    }
    (first, steps as f32 * TICK, (g.b.p - from).flat().len())
}
/// Everything of the slide that is only picture and sound is at rest again.
fn at_rest(g: &Game) -> bool {
    let (s, p) = (&g.glide, &g.poise);
    g.slide <= 0. && s.down == 0. && s.leave == 0. && !s.ahead && p.slid <= 0.01 && g.skidding().is_none()
}

#[test]
fn a_sprint_jump_with_crouch_pressed_in_the_air_lands_in_a_slide_that_is_nine_tenths_of_one_from_the_ground() {
    let mut ground = street();
    hold(&mut ground, &[W, SHIFT], 1.6);
    hold(&mut ground, &[W, SHIFT, CTRL], TICK);
    let plain = measured(&mut ground, &[W, SHIFT, CTRL]);

    let mut g = lands(&[W, SHIFT, CTRL], &[W, SHIFT, CTRL]);
    assert!(g.slide > 0. && g.b.ground, "the landing is no slide");
    let landed = measured(&mut g, &[W, SHIFT, CTRL]);
    println!("from the ground {plain:?}, out of a landing {landed:?}");
    // Speed and time are the constant. The way is a little less than both together would
    // give, because the slide brakes from its first step.
    assert!((landed.0 / plain.0 - skid::LANDING).abs() < 0.02, "begins with {} m/s, a ground slide with {}", landed.0, plain.0);
    assert!((landed.1 / plain.1 - skid::LANDING).abs() < 0.03, "lasts {} s, a ground slide {}", landed.1, plain.1);
    assert!(landed.2 > 0.78 * plain.2 && landed.2 < 0.9 * plain.2, "goes {} m, a ground slide {}", landed.2, plain.2);
    // Slightly dampened is still a push: faster than the sprint it came from.
    assert!(landed.0 > 8.8, "{}", landed.0);
    hold(&mut g, &[W, SHIFT], 1.);
    assert!(at_rest(&g) && !g.crouch && speed(&g) > 7.9, "no run after it: {} m/s", speed(&g));
}

#[test]
fn the_speed_of_a_sprint_survives_the_jump_with_crouch_held_as_long_as_sprint_is_held_too() {
    let mut g = jumped();
    let steps = until_down(&mut g, &[W, SHIFT, CTRL]);
    assert!(steps > 60 && g.crouch, "{steps} steps in the air");
    assert!(speed(&g) > 7.9, "came down with {} m/s", speed(&g));
    // Without SPRINT the knees are drawn up as they always were, and the air brakes.
    let mut g = jumped();
    until_down(&mut g, &[W, CTRL]);
    assert!(speed(&g) < 3., "came down with {} m/s", speed(&g));
}

#[test]
fn a_landing_without_sprint_or_without_forward_or_without_crouch_is_no_slide() {
    for (air, after) in [
        // SPRINT let go in the very step of the landing, then forward, then CROUCH.
        (&[W, SHIFT, CTRL][..], &[W, CTRL][..]),
        (&[W, SHIFT, CTRL], &[SHIFT, CTRL]),
        (&[W, SHIFT, CTRL], &[W, SHIFT]),
        // And each of them let go in the air already.
        (&[W, CTRL], &[W, CTRL]),
        (&[SHIFT, CTRL], &[SHIFT, CTRL]),
        (&[W, SHIFT], &[W, SHIFT]),
    ] {
        let mut g = lands(air, after);
        for _ in 0..30 {
            assert!(g.slide <= 0. && g.b.ground, "{air:?} then {after:?} slides");
            hold(&mut g, after, TICK);
        }
        assert!(!g.dashed);
    }
}

#[test]
fn crouch_held_since_a_crouched_walk_and_through_a_jump_is_no_slide() {
    let mut g = street();
    // SPRINT and forward are held all the time: only the speed of a sprint is missing.
    hold(&mut g, &[W, CTRL], 0.8);
    hold(&mut g, &[W, SHIFT, CTRL], 0.3);
    hold(&mut g, &[W, SHIFT, CTRL, SPACE], 0.1);
    assert!(!g.b.ground && !g.dashed, "a sprint jump out of a crouched walk: {} m/s", speed(&g));
    until_down(&mut g, &[W, SHIFT, CTRL]);
    for _ in 0..30 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0.);
    }
    assert!(speed(&g) < 3., "{} m/s", speed(&g));
}

#[test]
fn with_somebody_over_the_shoulder_no_landing_is_a_slide_however_strong_the_player() {
    let mut g = mission();
    g.owned[Upgrade::Strength as usize] = true;
    g.spare(1);
    g.carry = Some(1);
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, SPACE], 0.1);
    assert!(!g.b.ground && speed(&g) > 7., "{} m/s", speed(&g));
    until_down(&mut g, &[W, SHIFT, CTRL]);
    for _ in 0..30 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0. && g.carry.is_some() && !g.glide.ahead && g.glide.down == 0.);
    }
}

#[test]
fn a_jump_that_comes_down_from_high_up_or_ends_in_a_cut_lands_on_the_feet() {
    // Four metres further up in the middle of the jump, as off a roof: 5.3 m of fall.
    let mut g = jumped();
    g.b.p.1 += 4.;
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    let mut shown = false;
    while !g.b.ground {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        shown |= g.glide.ahead || g.glide.down > 0.;
    }
    assert!(g.plunge.top - g.b.p.1 > skid::FALL && !shown, "fell {} m, legs ahead {shown}", g.plunge.top - g.b.p.1);
    for _ in 0..30 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0.);
    }
    assert_eq!(g.hp, 100.);
    // Just below the limit it still is one.
    let mut g = jumped();
    g.b.p.1 += 1.5;
    until_down(&mut g, &[W, SHIFT, CTRL]);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.plunge.top - g.b.p.1 < skid::FALL && g.slide > 0., "fell {} m", g.plunge.top - g.b.p.1);
    // The blade raised for a falling cut: that landing is the cut's, on one knee.
    let mut g = jumped();
    hold(&mut g, &[W, SHIFT, CTRL], 0.3);
    g.plunge.armed = Some(true);
    until_down(&mut g, &[W, SHIFT, CTRL]);
    for _ in 0..30 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0.);
    }
}

#[test]
fn crouch_pressed_in_the_very_step_of_the_landing_is_the_slide_of_a_landing_and_one_step_later_that_of_the_ground() {
    let g = lands(&[W, SHIFT], &[W, SHIFT, CTRL]);
    assert!((g.slide - (skid::LASTS * skid::LANDING - TICK)).abs() < 1e-4, "{} s left", g.slide);
    let first = speed(&g);
    let mut g = lands(&[W, SHIFT], &[W, SHIFT]);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!((g.slide - (skid::LASTS - TICK)).abs() < 1e-4, "{} s left", g.slide);
    assert!(speed(&g) > first + 0.8, "{} after {first}", speed(&g));
}

#[test]
fn an_air_step_on_the_way_changes_nothing_about_the_landing_slide() {
    let mut g = jumped();
    g.owned[Upgrade::AirStep as usize] = true;
    hold(&mut g, &[W, SHIFT], 0.15);
    hold(&mut g, &[W, SHIFT, SPACE], 0.05);
    assert!(g.stepped && g.dashed, "no second jump");
    until_down(&mut g, &[W, SHIFT, CTRL]);
    assert!(g.plunge.top - g.b.p.1 < skid::FALL, "fell {} m", g.plunge.top - g.b.p.1);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!((g.slide - (skid::LASTS * skid::LANDING - TICK)).abs() < 1e-4, "{} s left", g.slide);
    // An AIR STEP leaves with up to 9 m/s, and the slide has nine tenths of that and its push.
    assert!(speed(&g) > 8.8 && speed(&g) < (9. + skid::PUSH) * skid::LANDING + 0.01, "{} m/s", speed(&g));
}

#[test]
fn slide_jump_and_slide_again_chain_with_crouch_held_all_the_way_and_never_get_faster_than_the_first() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], 0.2);
    let top = 8. + skid::PUSH;
    assert!(g.slide > 0.);
    for hop in 0..6 {
        hold(&mut g, &[W, SHIFT, CTRL, SPACE], 0.1);
        assert!(!g.b.ground && g.slide <= 0. && g.dashed, "hop {hop}: no jump out of the slide");
        until_down(&mut g, &[W, SHIFT, CTRL]);
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!((g.slide - (skid::LASTS * skid::LANDING - TICK)).abs() < 1e-4, "hop {hop}: {} s left", g.slide);
        assert!(speed(&g) < top, "hop {hop}: {} m/s", speed(&g));
        hold(&mut g, &[W, SHIFT, CTRL], 0.2);
        g.b.p = V(0., g.b.p.1, 12.);
    }
}

/// The street with something built on it, measured from where the jumper is a tenth of a
/// second after the boots left the ground: on the flat the jump comes down 4.7 m north of
/// there, and through a height of one metre 3.6 m north.
fn landing_on(blocks: &[Block]) -> Game {
    let mut g = jumped();
    let at = g.b.p;
    g.w.extend(blocks.iter().map(|b| Block::new(b.p + V(at.0, 0., at.2), b.h)));
    g
}

#[test]
fn a_landing_on_a_crate_slides_over_its_top_and_off_its_edge_and_ends_like_any_slide() {
    // A stack of crates, a metre high and three metres long.
    let mut g = landing_on(&[Block::new(V(0., 0.5, -3.7), V(1., 0.5, 1.5))]);
    until_down(&mut g, &[W, SHIFT, CTRL]);
    assert!((g.b.p.1 - 1.).abs() < 0.01, "landed at {:?}", g.b.p);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide > 0., "no slide on the crate");
    let mut off = false;
    for _ in 0..240 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        off |= !g.b.ground;
    }
    assert!(off && g.b.ground && g.b.p.1 < 0.31 && at_rest(&g), "{:?} slide {} glide {:?}", g.b.p, g.slide, g.glide);
}

#[test]
fn a_landing_on_a_kerb_slides_on_and_down_its_far_edge_without_leaving_the_ground() {
    // A slab a hand high and two metres long, begun half a metre before the boots come down.
    let mut g = landing_on(&[Block::new(V(0., 0.09, -5.2), V(1.5, 0.09, 1.))]);
    until_down(&mut g, &[W, SHIFT, CTRL]);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide > 0. && (g.b.p.1 - 0.18).abs() < 0.01, "no slide on the kerb at {:?} with {} m/s", g.b.p, speed(&g));
    let left = g.slide;
    while g.b.p.1 > 0.01 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.b.ground && g.slide > 0., "off the kerb at {:?}: ground {} slide {}", g.b.p, g.b.ground, g.slide);
    }
    assert!(g.slide < left && g.slide > 0.3, "{} s left", g.slide);
    hold(&mut g, &[W, SHIFT, CTRL], 1.5);
    assert!(at_rest(&g) && g.crouch);
}

/// Stairs going up are where the rule says no more often than not, and for a reason that is
/// older than the rule: a body that falls onto them meets the front of a step before it
/// meets the top of one, and in the air that is a wall. It takes all the speed, and without
/// the speed there is no slide. The run, and a slide from the ground, climb the same steps.
#[test]
fn a_landing_that_meets_the_front_of_a_stair_in_the_air_has_lost_its_speed_and_is_no_slide() {
    // Eight steps up, a hand high and 0.4 m deep each, beginning where the jump comes down.
    let stairs: Vec<Block> = (0..8).map(|i| Block::new(V(0., 0.09 * (i + 1) as f32, -4.3 - 0.4 * i as f32 - 2.2), V(1.5, 0.09 * (i + 1) as f32, 2.2))).collect();
    let mut g = landing_on(&stairs);
    until_down(&mut g, &[W, SHIFT, CTRL]);
    assert!(g.b.p.1 > 0.1 && speed(&g) < skid::FAST, "at {:?} with {} m/s", g.b.p, speed(&g));
    for step in 0..240 {
        let before = g.b.p;
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0. && g.b.p.1 >= before.1 - 0.01, "step {step}: slide {} from {before:?} to {:?}", g.slide, g.b.p);
    }
    // Crouched up the stairs, as after any landing with CROUCH held.
    assert!(at_rest(&g) && g.crouch && g.b.ground && g.b.p.1 > 1.4, "{:?} glide {:?}", g.b.p, g.glide);
}

#[test]
fn a_landing_in_the_mouth_of_a_duct_slides_into_it_and_stays_down_under_its_roof() {
    // A ledge a metre up and a roof 1.2 m above it that begins where the jump comes down.
    let mut g = landing_on(&[Block::new(V(0., 0.5, -6.3), V(1.5, 0.5, 3.)), Block::new(V(0., 2.7, -6.6), V(1.5, 0.5, 2.7))]);
    until_down(&mut g, &[W, SHIFT, CTRL]);
    assert!((g.b.p.1 - 1.).abs() < 0.01 && speed(&g) > 7.9, "landed at {:?} with {} m/s", g.b.p, speed(&g));
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide > 0., "no slide at {:?}", g.b.p);
    let from = g.b.p;
    hold(&mut g, &[W, SHIFT, CTRL], 0.9);
    assert!((g.b.p - from).flat().len() > 3.5, "stuck in the mouth: {:?} to {:?}", from, g.b.p);
    // SPRINT alone: under the roof nobody stands up, and the eyes stay below it.
    hold(&mut g, &[W, SHIFT], 0.3);
    assert!(g.crouch && g.slide <= 0. && g.eye().1 < 2.2, "crouch {} eye {}", g.crouch, g.eye().1);
    hold(&mut g, &[W, SHIFT], 2.);
    assert!(!g.crouch && at_rest(&g), "never stood up behind the duct");
}

#[test]
fn landing_and_slide_are_heard_as_one_landing_and_one_slide() {
    let heard = |air: &[usize], after: &[usize]| {
        let mut g = jumped();
        let mut all = vec![];
        for step in 0..200 {
            let keys = if g.b.ground { after } else { air };
            g.tick(TICK, &held(keys));
            all.extend(g.sounds.iter().filter(|c| matches!(c, Cue::Land(..) | Cue::Skid(_) | Cue::Foothold(_))).map(|c| (step, *c)));
            g.sounds.clear();
        }
        all
    };
    let plain = heard(&[W, SHIFT], &[W, SHIFT]);
    let slid = heard(&[W, SHIFT, CTRL], &[W, SHIFT, CTRL]);
    assert!(plain.len() == 1 && matches!(plain[0].1, Cue::Land(..)), "{plain:?}");
    // The same landing, in the same step and as loud, and the slide one step after it.
    assert_eq!(slid[0], plain[0], "{slid:?}");
    assert!(matches!(slid[1], (step, Cue::Skid(_)) if step == plain[0].0 + 1), "{slid:?}");
    assert!(slid.len() == 3 && matches!(slid[2].1, Cue::Foothold(_)), "{slid:?}");
}

#[test]
fn a_game_saved_in_the_air_of_a_sprint_jump_still_lands_in_its_slide() {
    let mut g = leaps(mission());
    hold(&mut g, &[W, SHIFT, CTRL], 0.3);
    g.sounds.clear();
    let mut loaded = crate::store::decode::<Game>(&crate::store::encode(&g)).expect("the save cannot be read");
    loaded.menu = false;
    assert!(loaded.dashed && !loaded.b.ground);
    until_down(&mut loaded, &[W, SHIFT, CTRL]);
    hold(&mut loaded, &[W, SHIFT, CTRL], TICK);
    assert!(loaded.slide > 0.);
}

/// A sprint north and half of a slide, with CROUCH let go again.
fn sliding() -> Game {
    let mut g = street();
    g.b.p = V(0., 0.3, 19.);
    hold(&mut g, &[W, SHIFT], 1.2);
    hold(&mut g, &[W, SHIFT, CTRL], 0.2);
    hold(&mut g, &[W, SHIFT], 0.1);
    assert!(g.slide > 0.3 && !g.crouch, "{} {}", g.slide, g.crouch);
    g
}

#[test]
fn crouch_pressed_anew_in_a_slide_ends_it_in_a_crouch_and_starts_no_new_slide() {
    let mut g = sliding();
    let fast = speed(&g);
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide <= 0. && g.crouch, "{} {}", g.slide, g.crouch);
    // The speed is not taken away in one step: the legs brake as they do anywhere.
    assert!(speed(&g) > fast * 0.7, "{} after {fast}", speed(&g));
    // Held on, it stays a crouch at a creep, however fast the body still was.
    for _ in 0..60 {
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide <= 0. && g.crouch);
    }
    assert!(speed(&g) < 2.6, "{}", speed(&g));
    // Let go with SPRINT held, the run is back.
    hold(&mut g, &[W, SHIFT], 0.5);
    assert!(!g.crouch && speed(&g) > 7.5);
}

#[test]
fn the_key_that_stays_crouched_pressed_in_a_slide_ends_it_in_a_crouch_that_stays() {
    let mut g = sliding();
    g.key(keys::SNEAK);
    assert!(g.slide <= 0. && g.sneak);
    hold(&mut g, &[W], 0.5);
    assert!(g.crouch && g.slide <= 0. && speed(&g) < 2.6, "{}", speed(&g));
    // Without a slide the key works as ever: pressed again, the player stands.
    g.key(keys::SNEAK);
    hold(&mut g, &[W], 0.3);
    assert!(!g.crouch);
}

#[test]
fn crouch_held_all_through_a_slide_changes_nothing_about_it() {
    let mut g = street();
    g.b.p = V(0., 0.3, 19.);
    hold(&mut g, &[W, SHIFT], 1.2);
    hold(&mut g, &[W, SHIFT, CTRL], 0.5);
    assert!(g.slide > 0.);
}

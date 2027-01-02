//! A look for holes in three things merged on one day: the slide out of a sprint jump, the blade turned along the forearm at a sprint, and the boot of the slide lying lower.
//!
//! landslide.rs holds the rule of the landing slide down, one test for each way it was meant
//! to go. These tests go where it did not: the same keys pressed for gain, SPRINT let go in
//! the air, a landing on somebody, what guards hear of it. Nothing here repairs anything. A
//! test that is switched off with `#[ignore]` names a defect that is still in the game.
use super::*;

const TICK: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
const CTRL: usize = 224;
const SPACE: usize = 44;

/// The player on the street, looking north, with everybody of the mission around.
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
fn speed(g: &Game) -> f32 {
    g.b.v.flat().len()
}

/// Thirty metres north from a flying start, with keys chosen anew in every step by `keys`
/// (it is told the game and the step). Seconds it took, and the highest speed on the way.
fn thirty(mut keys: impl FnMut(&Game, usize) -> Vec<usize>) -> (f32, f32) {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    let from = g.b.p.2;
    let mut top: f32 = 0.;
    for step in 0..1200 {
        if from - g.b.p.2 >= 30. {
            return (step as f32 * TICK, top);
        }
        let k = keys(&g, step);
        g.tick(TICK, &held(&k));
        top = top.max(speed(&g));
    }
    panic!("never got thirty metres far: {:?}", g.b.p);
}

/// A sprint north and a jump, with the boots just off the ground.
fn jumped(mut g: Game) -> Game {
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, SPACE], 0.1);
    assert!(!g.b.ground && g.dashed, "no sprint jump");
    g
}
fn until_down(g: &mut Game, keys: &[usize]) -> usize {
    for step in 0..240 {
        if g.b.ground {
            return step;
        }
        hold(g, keys, TICK);
    }
    panic!("never came down: {:?}", g.b.p);
}
fn at_rest(g: &Game) -> bool {
    g.slide <= 0. && g.glide.down == 0. && g.glide.leave == 0. && !g.glide.ahead && g.poise.slid <= 0.01 && g.skidding().is_none()
}
/// Is hopping from landing slide to landing slide a quicker way down the street than the
/// sprint? Each landing gives a push, and the air no longer brakes, so the worry is real.
/// Measured: thirty metres take 3.75 s at a sprint and 3.63 s with a jump out of every
/// landing in its first step, which is the best there is. A thirtieth faster for a noise of
/// five metres at every landing is no way to cheat, and the speed never passes that of the
/// first slide.
#[test]
fn hopping_from_landing_slide_to_landing_slide_is_at_most_a_twentieth_quicker_over_thirty_metres_than_the_sprint() {
    let plain = thirty(|_, _| vec![W, SHIFT]);
    assert!(plain.1 < 8.01, "{plain:?}");
    for stay in [0usize, 1, 2, 6, 12, 24, 40] {
        // Jump, CROUCH in the air, land in the slide, stay in it for `stay` steps, jump again.
        let (mut slid, mut pressed, mut hops) = (0, false, 0);
        let hopped = thirty(|g, _| {
            if !g.b.ground {
                hops += (slid > 0) as usize;
                (slid, pressed) = (0, false);
                return vec![W, SHIFT, CTRL];
            }
            slid += 1;
            pressed = slid > stay && !pressed;
            if pressed { vec![W, SHIFT, CTRL, SPACE] } else { vec![W, SHIFT, CTRL] }
        });
        println!("{stay} steps of every slide: {hopped:?} with {hops} jumps, the sprint {plain:?}");
        assert!(hops >= 3, "{stay}: only {hops} jumps, this measured something else");
        assert!(hopped.0 > plain.0 * 0.95, "{stay} steps of every slide: thirty metres in {} s, at a sprint {} s", hopped.0, plain.0);
        assert!(hopped.1 < 8. + skid::PUSH, "{stay}: {} m/s", hopped.1);
    }
}

/// SPRINT let go in the air brakes as it always did, and pressed again it pulls the speed
/// back up. Whoever lands fast enough after that still slides, whoever does not lands in a
/// crouch: the landing only asks what is held and how fast the body is.
#[test]
fn sprint_let_go_in_the_air_and_pressed_again_slides_only_if_the_speed_came_back() {
    for (off, slides) in [(0.02, true), (0.2, true), (0.45, false)] {
        let mut g = jumped(street());
        hold(&mut g, &[W, CTRL], off);
        assert!(!g.b.ground, "{off}: down already");
        until_down(&mut g, &[W, SHIFT, CTRL]);
        let came = speed(&g);
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        println!("SPRINT off for {off} s: down with {came} m/s, slide {}", g.slide);
        assert_eq!(g.slide > 0., came > skid::FAST, "{off}: down with {came} m/s, slide {}", g.slide);
        assert_eq!(g.slide > 0., slides, "{off}: down with {came} m/s");
        assert!(speed(&g) < 8. + skid::PUSH);
        hold(&mut g, &[W, SHIFT, CTRL], 1.5);
        assert!(at_rest(&g) && g.crouch && !g.dashed, "{off}");
    }
}

/// A wall across the way, nearer or farther. Met in the air it takes the speed and the
/// landing is none; met in the slide it ends the slide. Either way the body is at rest
/// before the wall, crouched as long as CROUCH is held, and up again when it is let go.
#[test]
fn a_landing_slide_against_a_wall_ends_there_and_the_body_gets_up_again() {
    for far in [2.0f32, 4., 4.6, 4.9, 5., 5.1, 5.4, 6., 7., 9.] {
        let mut g = jumped(street());
        let at = g.b.p;
        g.w.push(Block::new(V(at.0, 1.5, at.2 - far - 0.5), V(3., 1.5, 0.5)));
        until_down(&mut g, &[W, SHIFT, CTRL]);
        hold(&mut g, &[W, SHIFT, CTRL], 1.5);
        assert!(at_rest(&g) && g.crouch && speed(&g) < 0.01 && g.b.p.2 > at.2 - far && g.b.p.1.abs() < 0.01, "wall {far} m ahead: at {:?}, slide {}, glide {:?}", g.b.p, g.slide, g.glide);
        hold(&mut g, &[], 1.);
        assert!(at_rest(&g) && !g.crouch && g.low < 0.01, "wall {far} m ahead: not up again");
    }
}

/// A crate a metre high whose near or far edge lies right where the boots come down, moved
/// through that place by a hand's width at a time. Wherever it stands: nobody is stuck in
/// it, nobody falls through the street, and three seconds later everything is at rest.
#[test]
fn a_landing_on_either_edge_of_a_crate_leaves_nobody_stuck_or_lying() {
    for tenth in 0..40 {
        let far = 2.5 + 0.1 * tenth as f32;
        let mut g = jumped(street());
        let at = g.b.p;
        g.w.push(Block::new(V(at.0, 0.5, at.2 - far - 0.6), V(1., 0.5, 0.6)));
        let mut top: f32 = 0.;
        for _ in 0..360 {
            hold(&mut g, &[W, SHIFT, CTRL], TICK);
            top = top.max(speed(&g));
        }
        let p = g.b.p;
        assert!(p.1 > -0.01 && p.1 < 1.01 && p.0.abs() < 0.01 && p.2.is_finite(), "crate {far} m ahead: at {p:?}");
        assert!(top < 8. + skid::PUSH, "crate {far} m ahead: {top} m/s");
        assert!(at_rest(&g) && g.b.ground && !g.dashed, "crate {far} m ahead: at {p:?} slide {} glide {:?}", g.slide, g.glide);
    }
}

/// The player has never been stopped by the body of a guard, and a slide from the ground
/// goes through one who stands in the way. The slide of a landing does the same and no
/// more: it is no kill from above, it hurts nobody, and it ends where it would have ended
/// on an empty street, wherever the guard stands between the landing and the end.
#[test]
fn a_landing_slide_into_a_guard_goes_where_it_would_have_gone_without_him_and_harms_nobody() {
    let alone = {
        let mut g = jumped(street());
        until_down(&mut g, &[W, SHIFT, CTRL]);
        hold(&mut g, &[W, SHIFT, CTRL], TICK + 1.6);
        g.b.p
    };
    for far in [3.5f32, 4.2, 4.7, 4.8, 5.2, 6., 7.5] {
        let mut g = jumped(street());
        let at = g.b.p;
        g.guards[0].b.p = V(at.0, 0., at.2 - far);
        until_down(&mut g, &[W, SHIFT, CTRL]);
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide > 0., "guard {far} m ahead: no slide");
        hold(&mut g, &[W, SHIFT, CTRL], 1.6);
        assert!(g.guards[0].up() && g.plunge.armed.is_none() && g.finish.is_none(), "guard {far} m ahead: he was struck");
        assert!((g.b.p - alone).len() < 0.05 && at_rest(&g), "guard {far} m ahead: ended at {:?}, alone at {alone:?}", g.b.p);
    }
}

/// The same keys twice give the same place to the last digit, with the whole mission
/// around, and a save in the air goes on exactly as the game that was never saved.
#[test]
fn the_same_keys_of_a_jump_and_its_slide_give_the_same_place_twice_and_after_a_save_in_the_air() {
    let run = |save: bool| {
        let mut g = jumped(mission());
        hold(&mut g, &[W, SHIFT, CTRL], 0.3);
        if save {
            assert!(g.dashed && !g.b.ground);
            g.sounds.clear();
            g = crate::store::decode::<Game>(&crate::store::encode(&g)).expect("the save cannot be read");
            g.menu = false;
        }
        let mut way = vec![];
        for _ in 0..3 {
            for keys in [&[W, SHIFT, CTRL][..], &[W, SHIFT, CTRL, SPACE], &[W, SHIFT, CTRL]] {
                for _ in 0..40 {
                    g.tick(TICK, &held(keys));
                    way.push((g.b.p.0.to_bits(), g.b.p.1.to_bits(), g.b.p.2.to_bits(), g.slide.to_bits(), g.poise.grip.to_bits(), g.dashed));
                }
            }
        }
        way
    };
    let first = run(false);
    assert!(first == run(false), "the same keys, another way");
    let saved = run(true);
    let differs = first.iter().zip(&saved).position(|(a, b)| a != b);
    assert!(differs.is_none(), "after a save in the air the way differs from step {differs:?}");
}

/// The blade, as `Game::key` knows it.
const BLADE: i32 = 9;

/// A sprint until the blade lies back along the forearm.
fn turned() -> Game {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.5);
    assert!(g.poise.grip == 1. && g.poise.flips == 0., "a sprint of 1.5 s: grip {}", g.poise.grip);
    g
}
/// A sprint from a standstill until the blade is this far round in the hand.
fn flipping(share: f32) -> Game {
    let mut g = street();
    for _ in 0..240 {
        if g.poise.grip >= share {
            return g;
        }
        hold(&mut g, &[W, SHIFT], TICK);
    }
    panic!("the blade never got {share} of the way round: {}", g.poise.grip);
}
/// The grip of every step while `keys` are held.
fn grips(g: &mut Game, keys: &[usize], seconds: f32) -> Vec<f32> {
    (0..(seconds / TICK).round() as usize).map(|_| { g.tick(TICK, &held(keys)); g.poise.grip }).collect()
}
/// One press of the blade with the sprint held on.
fn cut(g: &mut Game) {
    g.key(BLADE);
    hold(g, &[W, SHIFT], TICK);
    assert!(g.poise.swing < 0.1, "X cut nothing: the swing is {} s old", g.poise.swing);
}

/// Four cuts in a row without letting go of SPRINT, and one in the middle of the flip at
/// three places of it. Each time the blade has to be all the way in front before the edge
/// crosses the picture (`cuts::CROSS`), must not turn back while the cut is on its way, and
/// lies along the arm again afterwards if the run went on. Never a value outside 0..1.
#[test]
fn a_cut_at_a_sprint_or_in_the_middle_of_the_flip_has_the_blade_in_front_before_the_edge_crosses() {
    let mut tried = vec![(turned(), 4, "at a full sprint")];
    tried.extend([0.1, 0.5, 0.9].map(|share| (flipping(share), 1, "in the middle of the flip")));
    for (mut g, cuts, what) in tried {
        for n in 0..cuts {
            let before = g.poise.grip;
            // Back to the start of the street, or the fourth cut is made against the tower.
            g.b.p = V(0., g.b.p.1, 12.);
            cut(&mut g);
            let way = grips(&mut g, &[W, SHIFT], 1.6);
            let front = way.iter().position(|&x| x <= 0.).unwrap_or_else(|| panic!("{what}, cut {n} from grip {before}: the blade never came to the front, lowest {:?}", way.iter().cloned().reduce(f32::min)));
            let back = way.iter().rposition(|&x| x < 1.).unwrap();
            println!("{what}, cut {n} from grip {before}: in front after {} steps, along the arm again after {}", front + 1, back + 2);
            assert!((front + 1) as f32 * TICK <= cuts::CROSS + TICK, "{what}, cut {n} from grip {before}: in front only after {} steps, the edge crosses at {} s", front + 1, cuts::CROSS);
            assert!(way[..front].windows(2).all(|w| w[1] <= w[0]), "{what}, cut {n}: the blade turned back on its way to the front");
            assert!(way.iter().all(|x| (0. ..=1.).contains(x)) && back < way.len() - 1, "{what}, cut {n}: never along the arm again");
        }
    }
}

/// Stopping in the middle of the flip takes the blade back the way it came within half a
/// second; a slide or a jump begun there leaves it for the run that follows, on whichever
/// side of the middle it was. With somebody over the shoulder it never turns at all.
#[test]
fn a_stop_in_the_middle_of_the_flip_turns_the_blade_back_and_a_body_on_the_shoulder_never_turns_it() {
    let mut g = flipping(0.5);
    let way = grips(&mut g, &[], 1.);
    let home = way.iter().position(|&x| x <= 0.).expect("the blade never came back");
    println!("stopped at half: back after {} steps", home + 1);
    // The legs need a moment to lose the speed of the sprint, then it turns back.
    assert!(home < 60, "back only after {} steps", home + 1);
    for keys in [&[W, SHIFT, CTRL][..], &[W, SHIFT, SPACE]] {
        for share in [0.3, 0.7] {
            let mut g = flipping(share);
            let way = grips(&mut g, keys, 0.4);
            let end = if share > 0.5 { 1. } else { 0. };
            assert!(way.windows(2).all(|w| if end > 0.5 { w[1] >= w[0] } else { w[1] <= w[0] }), "{keys:?} at {share}: the blade went to and fro: {way:?}");
            hold(&mut g, &[W, SHIFT], 2.);
            assert!(g.poise.grip == 1., "{keys:?} at {share}: the run after it has grip {}", g.poise.grip);
        }
    }
    let mut g = mission();
    g.spare(1);
    g.carry = Some(1);
    assert!(grips(&mut g, &[W, SHIFT], 1.5).iter().all(|&x| x == 0.), "the blade turned with a body on the shoulder");
}

/// A save in the middle of the flip: the loaded game has the blade as far round and moving
/// as fast, and goes on like the one that was never saved. And between two steps the
/// picture asks for the grip a little while ago (`Poise::gripped`): at 240 pictures a
/// second that is half a step, and it has to lie between the two steps around it.
#[test]
fn a_save_in_the_middle_of_the_flip_goes_on_turning_and_half_a_step_back_lies_between_the_steps() {
    let mut g = mission();
    let mut before = g.poise.grip;
    let mut moved = 0;
    for _ in 0..120 {
        hold(&mut g, &[W, SHIFT], TICK);
        let half = g.poise.gripped(TICK / 2.);
        let (low, high) = (before.min(g.poise.grip), before.max(g.poise.grip));
        assert!(half >= low - 1e-5 && half <= high + 1e-5, "half a step back {half}, the steps {before} and {}", g.poise.grip);
        if g.poise.grip != before {
            moved += 1;
            assert!(((half - (before + g.poise.grip) / 2.).abs()) < 1e-4, "half a step back {half} is not the middle of {before} and {}", g.poise.grip);
        }
        before = g.poise.grip;
        if moved == 15 {
            break;
        }
    }
    assert!(moved == 15 && g.poise.grip > 0.2 && g.poise.grip < 0.8, "no flip to save: {}", g.poise.grip);
    g.sounds.clear();
    let mut loaded = crate::store::decode::<Game>(&crate::store::encode(&g)).expect("the save cannot be read");
    loaded.menu = false;
    assert!(loaded.poise.grip == g.poise.grip && loaded.poise.flips == g.poise.flips, "saved {} at {}, loaded {} at {}", g.poise.grip, g.poise.flips, loaded.poise.grip, loaded.poise.flips);
    assert!(grips(&mut g, &[W, SHIFT], 1.) == grips(&mut loaded, &[W, SHIFT], 1.), "the loaded flip goes another way");
}

/// The block raised on top of W and SPRINT at full speed has to hold, and the run has to give
/// way to it. ALT and the middle mouse button reach the rules through `guard_up`, as a press. One run of the day before seemed to show a sprint that refused the block; played with
/// real keys it blocks at once and walks at the pace of a block. This holds that down.
#[test]
fn alt_held_at_a_full_sprint_blocks_and_slows_the_run_to_the_pace_of_a_block() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.5);
    let fast = (g.b.v.0.powi(2) + g.b.v.2.powi(2)).sqrt();
    assert!(fast > 7., "no sprint to begin with: {fast} m/s");
    g.guard_up(true);
    hold(&mut g, &[W, SHIFT], 0.5);
    let slow = (g.b.v.0.powi(2) + g.b.v.2.powi(2)).sqrt();
    assert!(g.block, "the sprint has taken the block down again");
    assert!(slow < 4., "blocking, but still running at {slow} m/s");
}

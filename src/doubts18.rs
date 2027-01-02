//! Last doubts about the slide and the sprint: the ways out of a slide at real places, slides in a chain against the old rules, slow displays and the pause.
//!
//! The two files before (doubts16.rs, doubts17.rs) tried the slide on the open street.
//! This one takes it to the crate, the ladder, the stairs, the doors, the roofs and the
//! ducts, by keys only, and holds each against the same way taken at a sprint. Then it
//! plays the new rules (`Game.regain`, `Game.owed`, skid.rs) against the old ones with the
//! same random keys, to find a slide that the old rules would not have given. Those marked
//! `ignore` fail today: the comment above says what fails and whose it is.
use super::between::Between;
use super::stress::splits;
use super::*;

const TICK: f32 = 1. / 120.;
const A: usize = 4;
const D: usize = 7;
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
/// Where the picture is taken from, measured from the feet (as in doubts17.rs).
fn own(g: &Game) -> V {
    g.sight().0 - g.camera() + g.eye() - g.b.p
}
/// The rules as they were before the soft start: nothing held back, nothing owed.
fn old_step(g: &mut Game, keys: &[u8]) {
    g.tick(TICK, keys);
    (g.regain, g.owed) = (0., V(0., 0., 0.));
}

/// One way through a place: stand there, look there, run, then the steps as written.
struct Way {
    name: &'static str,
    at: V,
    yaw: f32,
    run: f32,
    /// Keys and seconds after the run. `CTRL` in the first of them is the slide.
    then: &'static [(&'static [usize], f32)],
    /// The head turns to this yaw after the first step, if given (to face a ladder).
    face: Option<f32>,
}

/// Walks a way and returns the hardest movement of the eyes against the body in one step,
/// the hardest change of the tilt, whether a slide began, and what is not at rest at the end.
fn walk_way(way: &Way, slide: bool) -> (f32, f32, bool, Option<String>) {
    let mut g = street();
    (g.b.p, g.yaw) = (way.at, way.yaw.to_radians());
    hold(&mut g, &[], 0.2);
    hold(&mut g, &[W, SHIFT], way.run);
    let (mut moved, mut tilted, mut slid) = (0f32, 0f32, false);
    let mut last = (g.nod().roll, own(&g));
    let mut script: Vec<(Vec<usize>, f32)> = way.then.iter().map(|(k, s)| (k.iter().copied().filter(|&k| slide || k != CTRL).collect(), *s)).collect();
    script.push((vec![], 3.));
    for (n, (keys, seconds)) in script.iter().enumerate() {
        for _ in 0..(seconds / TICK).round() as usize {
            g.tick(TICK, &held(keys));
            slid |= g.slide > 0.;
            let now = (g.nod().roll, own(&g));
            (moved, tilted) = (moved.max((now.1 - last.1).len()), tilted.max((now.0 - last.0).abs()));
            last = now;
            let head = bounds(g.sight().0, V(0.04, 0.04, 0.04));
            assert!(!g.w.iter().any(|b| b.overlaps(head)), "{}: the eyes are inside something at {:?}", way.name, g.sight().0);
        }
        if n == 0 {
            if let Some(yaw) = way.face {
                g.yaw = yaw.to_radians();
            }
        }
    }
    let (s, p) = (&g.glide, &g.poise);
    let rest = (g.slide > 0. || s.down != 0. || s.leave != 0. || p.slid > 0.01 || g.skidding().is_some() || g.ambience(false).skid.is_some() || g.regain != 0. || g.nod().roll.abs() > 0.002)
        .then(|| format!("slide {} glide {s:?} slid {} regain {} roll {} at {:?}", g.slide, p.slid, g.regain, g.nod().roll, g.b.p));
    (moved, tilted, slid, rest)
}

const SLIDE: &[usize] = &[W, SHIFT, CTRL];
const WAYS: &[Way] = &[
    Way { name: "into a crate and over it", at: V(3.7, 0., 19.5), yaw: 0., run: 0.75, then: &[(SLIDE, 0.3), (&[W, SPACE], 0.5), (&[W], 0.5)], face: None },
    Way { name: "to a ladder and up", at: V(9.2, 0., -2.4), yaw: 76., run: 0.5, then: &[(SLIDE, 0.1), (SLIDE, 0.15), (&[W], 1.5)], face: Some(0.) },
    Way { name: "down the station stairs", at: V(-26.5, 0., 14.5), yaw: 0., run: 0.5, then: &[(SLIDE, 0.8), (&[W, SHIFT], 0.5)], face: None },
    Way { name: "up the tower stairs", at: V(-15., 0.3, -62.8), yaw: 0., run: 0.4, then: &[(SLIDE, 0.8), (&[W, SHIFT], 0.5)], face: None },
    Way { name: "through the front door", at: V(-1., 0., -27.), yaw: 0., run: 0.7, then: &[(SLIDE, 0.8), (&[W, SHIFT], 0.5)], face: None },
    Way { name: "into the vent shaft", at: V(-14., 0.3, -42.), yaw: 270., run: 0.3, then: &[(SLIDE, 0.8), (&[W, CTRL], 0.5)], face: None },
    Way { name: "off the footbridge, north", at: V(0., 4., -7.6), yaw: 0., run: 0.4, then: &[(SLIDE, 0.8), (&[W, SHIFT], 1.)], face: None },
    Way { name: "off the footbridge, east", at: V(0., 4., -7.6), yaw: 90., run: 0.15, then: &[(SLIDE, 0.8), (&[W, SHIFT], 1.)], face: None },
    Way { name: "off the footbridge, south", at: V(0., 4., -7.6), yaw: 180., run: 0.6, then: &[(SLIDE, 0.8), (&[W, SHIFT], 1.)], face: None },
    Way { name: "off the roof of the house", at: V(58.4, 20., -8.5), yaw: 90., run: 0.3, then: &[(SLIDE, 0.8), (&[W, SHIFT], 2.)], face: None },
    Way { name: "along the roof of the house", at: V(58.4, 20., -8.5), yaw: -28., run: 0.9, then: &[(SLIDE, 0.8), (&[W, SHIFT], 1.)], face: None },
    Way { name: "off the terrace", at: V(0., 20., -13.), yaw: 180., run: 0.5, then: &[(SLIDE, 0.8), (&[W, SHIFT], 2.)], face: None },
    Way { name: "into the brick wall", at: V(2., 0., 15.), yaw: 90., run: 0.46, then: &[(SLIDE, 0.5), (&[W, SHIFT], 0.5)], face: None },
];

/// Every way out of a slide that a place gives, by keys alone. Three seconds later nothing
/// of the slide is left in picture, sound or rules, and the eyes were never inside anything.
#[test]
fn a_slide_at_the_crate_the_ladder_the_stairs_the_doors_and_the_roofs_is_at_rest_three_seconds_later() {
    let mut slides = 0;
    for way in WAYS {
        let (moved, tilted, slid, rest) = walk_way(way, true);
        let (usual, usual_tilt, _, _) = walk_way(way, false);
        println!("{}: slid {slid}; eyes {moved:.3} m a step (at a sprint {usual:.3}), tilt {tilted:.4} (at a sprint {usual_tilt:.4})", way.name);
        slides += slid as i32;
        if let Some(rest) = rest {
            panic!("{}: not at rest: {rest}", way.name);
        }
    }
    assert!(slides >= 7, "only {slides} of the ways had a slide in them: the places have moved");
}

/// The same ways: the eyes never move against the body harder in one step than a plain
/// slide moves them (5.4 cm, doubts17.rs) on top of what the same way does at a sprint, where
/// stairs and thresholds lift the feet under the eyes.
#[test]
fn a_slide_at_the_crate_the_ladder_the_stairs_the_doors_and_the_roofs_never_jolts_the_eyes_more_than_the_same_way_at_a_sprint() {
    for way in WAYS {
        let (moved, tilted, _, _) = walk_way(way, true);
        let (usual, _, _, _) = walk_way(way, false);
        assert!(moved < usual + 0.06, "{}: the eyes move {moved} m against the body in one step, {usual} m at a sprint", way.name);
        assert!(tilted < 0.006, "{}: the tilt changes by {tilted} in one step", way.name);
    }
}

/// Four slides as a player chains them: CROUCH held a quarter of a second, SPRINT all the
/// time, the next press `gap` seconds after the slide before is over.
#[test]
fn four_slides_in_a_row_at_a_players_rhythm_never_move_the_head_or_the_body_in_one_step() {
    for gap in [0.05f32, 0.12, 0.2, 0.3, 0.45] {
        let mut g = street();
        g.b.p = V(0., 0., 19.);
        hold(&mut g, &[W, SHIFT], 0.9);
        let mut last = (g.nod().roll, own(&g), g.glide.down, g.poise.slid);
        let (mut slides, mut wait, mut press) = (0, 0., 0.25);
        for step in 0..1200 {
            let was = g.slide;
            let keys: &[usize] = if press > 0. { &[W, SHIFT, CTRL] } else { &[W, SHIFT] };
            g.tick(TICK, &held(keys));
            press -= TICK;
            if was <= 0. && g.slide > 0. {
                slides += 1;
            }
            if was > 0. && g.slide <= 0. {
                wait = gap;
            } else if wait > 0. {
                wait -= TICK;
                if wait <= 0. {
                    press = 0.25;
                }
            }
            // The street is short: back to its south end, which the picture does not know.
            if g.b.p.2 < 2. {
                g.b.p.2 += 14.;
            }
            let now = (g.nod().roll, own(&g), g.glide.down, g.poise.slid);
            assert!((now.0 - last.0).abs() < 0.006, "gap {gap}, step {step}: the tilt goes from {} to {}", last.0, now.0);
            assert!((now.1 - last.1).len() < 0.06, "gap {gap}, step {step}: the eyes move {} m against the body", (now.1 - last.1).len());
            assert!((now.2 - last.2).abs() < 0.12, "gap {gap}, step {step}: the body goes from {} to {} down in one step", last.2, now.2);
            last = now;
            if slides == 4 && g.slide <= 0. {
                break;
            }
        }
        assert!(slides >= if gap < 0.1 { 1 } else { 4 }, "gap {gap}: only {slides} slides");
    }
}

/// Ten slides chained as tightly as the rules allow, for every gap of 0 to 12 steps
/// between two of them: the new rules never give a higher speed than the old ones, and never
/// carry further in the same time.
#[test]
fn ten_chained_slides_are_never_faster_and_never_go_further_than_under_the_old_rules() {
    let chain = |old: bool, gap: usize| {
        let mut g = street();
        g.b.p = V(0., 0., 19.);
        let (mut slides, mut press, mut far, mut fastest) = (0, 130usize, 0f32, 0f32);
        for step in 0..1600 {
            let keys = held(if (press..press + 6).contains(&step) { &[W, SHIFT, CTRL] } else { &[W, SHIFT] });
            let (was, from) = (g.slide, g.b.p);
            if old { old_step(&mut g, &keys) } else { g.tick(TICK, &keys) }
            far += (g.b.p - from).flat().len();
            fastest = fastest.max(g.b.v.flat().len());
            slides += (was <= 0. && g.slide > 0.) as usize;
            if was > 0. && g.slide <= 0. {
                press = step + 1 + gap;
            } else if g.slide <= 0. && step == press + 6 {
                // Too early for a slide: the player tries again at once.
                press = step + 1;
            }
            if g.b.p.2 < 2. {
                g.b.p.2 += 14.;
            }
        }
        (slides, far, fastest)
    };
    for gap in 0..13 {
        let (old, new) = (chain(true, gap), chain(false, gap));
        println!("gap {gap}: slides, metres, fastest: old {old:?} new {new:?}");
        assert!(new.2 <= old.2 + 0.005, "gap {gap}: the fastest moment is {} m/s, under the old rules {}", new.2, old.2);
        assert!(new.1 <= old.1 + 0.02, "gap {gap}: {} m in the same time, under the old rules {}", new.1, old.1);
        assert!(new.0 <= old.0, "gap {gap}: {} slides, under the old rules {}", new.0, old.0);
        // And not much is lost either.
        assert!(new.1 > old.1 - 2.5 && new.0 + 1 >= old.0, "gap {gap}: old {old:?} new {new:?}");
    }
}

/// The new and the old rules with the same random keys, side by side, until one of them
/// begins a slide: the new rules never begin one that the old ones do not begin in the
/// same step, and never a faster one. Turning, strafing, jumping, stopping and running
/// into the crate and the walls of the street are all in it.
///
/// FAILS (feel: skid.rs `owes` and `slide_speed`), seed 132 at step 256. A slide ends at
/// 3.2 m/s along a wall, then W+SHIFT+A pushes the run into that wall. The wall takes the
/// sideways speed away from the body in every step, under the old rules as well, but the
/// debt goes on counting it: 0.1 s later the body has 2.8 m/s, the old rules have 4.9 m/s
/// and no slide, and `owed` is (-4.5, 0, 2.1), so `slide_speed` says 6.6 m/s. CROUCH then
/// begins a slide out of 2.8 m/s that leaves the player at 6.4 m/s in one step. What is
/// owed should never be more than what the old rules' body would really have: the part
/// of it that points into a wall has to go when the wall stops the body.
#[test]
#[ignore]
fn what_the_soft_start_owes_never_begins_a_slide_that_the_old_rules_would_not_have_begun() {
    let (mut begun, mut missed, mut worst) = (0, 0, 0f32);
    for seed in 0..400u32 {
        let mut r = seed.wrapping_mul(2654435761).wrapping_add(12345);
        let mut next = |n: u32| {
            r = r.wrapping_mul(1664525).wrapping_add(1013904223);
            (r >> 16) % n
        };
        let (mut new, mut old) = (street(), street());
        for g in [&mut new, &mut old] {
            g.b.p = V(0., 0., 15.);
            hold(g, &[W, SHIFT], 0.6);
            hold(g, &[W, SHIFT, CTRL], 0.05);
        }
        let (mut keys, mut slides) = (vec![W, SHIFT], 0);
        for step in 0..500 {
            if step % 4 == 0 {
                keys = vec![];
                if next(10) < 8 { keys.push(W) }
                if next(10) < 8 { keys.push(SHIFT) }
                if next(10) < 3 { keys.push(CTRL) }
                if next(20) < 1 { keys.push(SPACE) }
                if next(10) < 2 { keys.push(if next(2) == 0 { A } else { D }) }
                if next(8) == 0 {
                    let turn = (next(240) as f32 - 120.).to_radians();
                    new.yaw += turn;
                    old.yaw += turn;
                }
            }
            let all = held(&keys);
            // The old rules' player gets up to 9 cm ahead after a slide. Further apart than
            // that, one of the two has met a wall that the other has not.
            if (new.b.p - old.b.p).len() > 0.12 {
                break;
            }
            let (a, b) = (new.slide, old.slide);
            new.tick(TICK, &all);
            old_step(&mut old, &all);
            let (now, then) = (a <= 0. && new.slide > 0., b <= 0. && old.slide > 0.);
            if now || then {
                let apart = (new.b.p - old.b.p).len();
                if now && !then {
                    panic!("seed {seed}, step {step}: a slide begins at {} m/s that the old rules do not begin, with {} m/s, {apart} m apart; keys {keys:?}", new.b.v.flat().len(), old.b.v.flat().len());
                }
                if now && then {
                    begun += 1;
                    let more = new.b.v.flat().len() - old.b.v.flat().len();
                    worst = worst.max(more.abs());
                    assert!(more < 0.01, "seed {seed}, step {step}: the slide begins {more} m/s faster than under the old rules");
                }
                missed += (then && !now) as i32;
                slides += 1;
                if now != then || slides > 6 {
                    break;
                }
            }
            if (new.b.p - old.b.p).len() > 0.12 {
                break;
            }
        }
    }
    println!("{begun} slides began in both, {missed} only under the old rules, speeds at most {worst} m/s apart");
    assert!(begun > 150, "{begun}");
    assert!(missed * 10 <= begun, "{missed} slides of the old rules are missing, of {begun}");
}

/// skid.rs says of the soft start: "Braking and turning are as quick as ever: only getting
/// faster is held back." So: out of a slide, the head turns a quarter to the right at once
/// and the run goes on. A tenth of a second later the old rules have the player running
/// east.
///
/// FAILS (feel: skid.rs `found_legs`). A tenth of a second after the turn the old rules
/// have 7.5 m/s east and 0.4 m/s north left; now it is 1.1 m/s east and 4.4 m/s still
/// north. `found_legs` limits the whole push whenever the wish is faster than the speed,
/// so the turn is held back together with the pick-up, for the quarter of a second: the
/// player who slides up to a corner and turns goes on straight for about half a metre.
#[test]
#[ignore]
fn right_after_a_slide_a_turn_of_the_run_is_as_quick_as_under_the_old_rules() {
    let turn = |old: bool| {
        let mut g = street();
        g.b.p = V(0., 0., 19.);
        hold(&mut g, &[W, SHIFT], 1.);
        hold(&mut g, &[W, SHIFT, CTRL], 0.2);
        while g.slide > 0. {
            g.tick(TICK, &held(&[W, SHIFT]));
        }
        g.regain = if old { 0. } else { g.regain };
        g.yaw = 90f32.to_radians();
        for _ in 0..12 {
            if old { old_step(&mut g, &held(&[W, SHIFT])) } else { g.tick(TICK, &held(&[W, SHIFT])) }
        }
        g.b.v
    };
    let (old, new) = (turn(true), turn(false));
    println!("a tenth of a second after the turn: old {old:?} new {new:?}");
    // East is +x, and what is left of the way north is -z.
    assert!(new.0 > old.0 - 1. && new.2 < old.2 + 1., "under the old rules {old:?}, now {new:?}");
}

/// A save in the gap between two slides of a chain, while something is owed.
#[test]
    // Needs the soft start after a slide, which is switched off (skid::SOFT_START).
    #[ignore]
fn a_game_saved_between_two_slides_of_a_chain_chains_the_same() {
    for more in [1usize, 3, 5, 8, 14] {
        let mut g = street();
        g.b.p = V(0., 0., 19.);
        hold(&mut g, &[W, SHIFT], 1.);
        hold(&mut g, &[W, SHIFT, CTRL], 0.05);
        while g.slide > 0. {
            g.tick(TICK, &held(&[W, SHIFT]));
        }
        hold(&mut g, &[W, SHIFT], more as f32 * TICK);
        assert!(g.regain > 0.);
        assert_eq!(splits(&g, &held(&[W, SHIFT, CTRL]), &[], 120), None, "saved {more} steps after the slide, then CROUCH");
        assert_eq!(splits(&g, &held(&[W, SHIFT, SPACE]), &[], 120), None, "saved {more} steps after the slide, then JUMP");
    }
}

/// A display slower than the simulation shows only every second or fourth step, and a
/// picture between two steps lies between them: eyes and timers.
#[test]
fn on_a_slow_display_the_eyes_of_a_slide_are_never_beyond_the_two_steps_around_the_picture() {
    for rate in [30f64, 50., 60., 75., 240.] {
        let mut g = street();
        hold(&mut g, &[W, SHIFT], 1.);
        let mut between = Between::default();
        let eyes = |g: &Game| (g.sight().0, g.nod().roll);
        let (mut rest, mut was) = (0f64, eyes(&g));
        for (keys, seconds) in [(&[W, SHIFT, CTRL][..], 0.4), (&[W, SHIFT], 0.5), (&[W, SHIFT, CTRL], 0.8), (&[], 0.5)] {
            let keys = held(keys);
            for picture in 0..(seconds * rate) as usize {
                rest += 1. / rate;
                while rest >= game::STEP {
                    was = eyes(&g);
                    between.advance(&mut g, &mut 0., game::STEP, &keys);
                    rest -= game::STEP;
                }
                let part = (rest / game::STEP) as f32;
                let now = eyes(&g);
                between.show(&mut g, part);
                let seen = eyes(&g);
                between.hide(&mut g);
                let line = was.0 + (now.0 - was.0) * part;
                assert!((seen.0 - line).len() < 0.004, "{rate} Hz, picture {picture}: the eyes go from {:?} to {:?}, and the picture {part} of the way has them at {:?}", was.0, now.0, seen.0);
                let (low, high) = (was.1.min(now.1) - 0.0005, was.1.max(now.1) + 0.0005);
                assert!(seen.1 >= low && seen.1 <= high, "{rate} Hz, picture {picture}: the tilt goes from {} to {}, and the picture has {}", was.1, now.1, seen.1);
                assert_eq!(eyes(&g).0, now.0, "{rate} Hz: the picture changed the game");
            }
        }
    }
}

/// ESC in the middle of a slide: the sound of the slide stops with the game, and is there
/// again when it goes on.
#[test]
fn the_pause_in_the_middle_of_a_slide_silences_it_and_the_slide_goes_on_after() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], 0.3);
    assert!(g.ambience(g.frozen()).skid.is_some(), "no sound of a slide in a slide");
    let before = (g.b.p, g.slide, g.glide.down);
    g.menu = true;
    hold(&mut g, &[W, SHIFT, CTRL], 1.);
    assert!(g.ambience(g.frozen()).skid.is_none(), "the slide is heard in the pause");
    assert!(!g.sees_own_body(), "the own legs are drawn behind the pause menu");
    assert_eq!(before, (g.b.p, g.slide, g.glide.down));
    g.menu = false;
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide > 0. && g.ambience(g.frozen()).skid.is_some(), "the slide or its sound did not come back");
}

/// The own legs come up into the picture in a slide (ownbody.rs). Not in the third person,
/// not through a camera, not for the dead.
#[test]
fn the_own_legs_of_a_slide_are_not_drawn_in_the_third_person_nor_for_the_dead() {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], 0.3);
    assert!(g.sees_own_body());
    g.third = true;
    assert!(!g.sees_own_body());
    g.third = false;
    g.hp = 0.;
    assert!(!g.sees_own_body());
}

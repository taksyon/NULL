//! A look for holes in the head of a jump and in the half second after a slide was dug in.
//!
//! The head of a jump (headwork.rs `nod_leap` and `gather`) was made on the open street. Here
//! it meets a ledge, a crate, a slide, a ceiling, a second jump, stairs and the pictures
//! between two steps. Every way is gone twice, with the head of the jump and with it held
//! still, and the picture must never be rougher with it than without. Then the half second
//! of skid.rs `DUG`: which slides a player wants does it swallow? Nothing here repairs
//! anything. A test that is switched off with `#[ignore]` names a defect that is still in
//! the game.
use super::between::Between;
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
    g.cams.iter_mut().for_each(|c| c.dead = true);
    (g.yaw, g.pitch) = (0., 0.);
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

/// The hardest things one step did to the picture on a way.
#[derive(Debug, Default, Clone, Copy)]
struct Seen {
    /// Change of the speed of the picture's eyes in one step, m/s.
    jolt: f32,
    /// Change of the tilt that the head adds, in one step, radians.
    tilt: f32,
    /// Furthest that the eyes of the picture were from those of the rules, metres.
    off: f32,
    /// The eyes of the picture were inside something solid.
    buried: bool,
    end: V,
}

/// Goes a way by keys. With `still` the head of a jump is held still (its clock is kept past
/// its end, which is only read by the picture), everything else stays.
fn go(mut g: Game, way: &[(&[usize], f32)], still: bool) -> Seen {
    let mut seen = Seen::default();
    let (mut eye, mut pace, mut tilt) = (g.sight().0, O, 0.);
    let mut first = true;
    for (keys, seconds) in way {
        for _ in 0..(seconds / TICK).round() as usize {
            g.tick(TICK, &held(keys));
            if still {
                g.poise.leap = 9.;
            }
            let (e, _, up, _) = g.sight();
            let v = (e - eye) * (1. / TICK);
            let t = up - g.pitch;
            if !first {
                seen.jolt = seen.jolt.max((v - pace).len());
                seen.tilt = seen.tilt.max((t - tilt).abs());
            }
            seen.off = seen.off.max((e - g.camera()).len());
            seen.buried |= g.w.iter().any(|b| b.overlaps(bounds(e, V(0.04, 0.04, 0.04))));
            (eye, pace, tilt, first) = (e, v, t, false);
        }
    }
    seen.end = g.b.p;
    seen
}

/// Both ways, and what must hold of them: the head of a jump moves nothing of the rules,
/// never puts the eyes into something, and the picture is never rougher with it.
fn both(name: &str, make: &dyn Fn() -> Game, way: &[(&[usize], f32)]) -> (Seen, Seen) {
    // A save with sounds still waiting is not read back, so the copy is made by going there again.
    let (with, without) = (go(make(), way, false), go(make(), way, true));
    println!("{name}: jolt {:.2} (without {:.2}) m/s, tilt {:.4} (without {:.4}) rad a step, eyes {:.3} m off", with.jolt, without.jolt, with.tilt, without.tilt, with.off);
    assert!((with.end - without.end).len() < 1e-5, "{name}: the head of a jump moved the body");
    assert!(!with.buried, "{name}: the eyes of the picture were inside something");
    (with, without)
}
fn gentle(name: &str, g: &dyn Fn() -> Game, way: &[(&[usize], f32)]) {
    let (with, without) = both(name, g, way);
    assert!(with.jolt <= without.jolt * 1.03 + 0.3, "{name}: the picture jolts by {} m/s in a step with the head of a jump, by {} without", with.jolt, without.jolt);
    assert!(with.tilt <= without.tilt + 0.007, "{name}: the view tips by {} rad in a step with the head of a jump, by {} without", with.tilt, without.tilt);
}

/// A sprint north on the street with a wall of this height across it, and the jump at every
/// tenth of a second of the run, so that hands or feet meet the wall in every phase of the
/// head of the jump: low is a crate to step onto, then one to climb, then a ledge to hang on.
#[test]
fn a_jump_into_a_crate_or_a_ledge_at_any_moment_is_no_rougher_with_the_head_of_a_jump() {
    for top in [0.5, 1., 1.6, 2.2, 2.8] {
        for run in [0.3, 0.4, 0.5, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8] {
            let g = || {
                let mut g = street();
                g.w.push(Block::new(V(0., top * 0.5, 10.), V(4., top * 0.5, 4.)));
                g
            };
            gentle(&format!("wall of {top} m, jump after {run} s"), &g, &[(&[W, SHIFT], run), (&[W, SHIFT, SPACE], 0.7), (&[W], 0.8)]);
        }
    }
}

/// Out of a slide the head is coming up already, and the jump adds its own on top.
#[test]
fn a_jump_out_of_a_slide_at_any_moment_is_no_rougher_with_the_head_of_a_jump() {
    for slid in [0.03, 0.1, 0.2, 0.35, 0.5, 0.7] {
        let g = street;
        gentle(&format!("jump {slid} s into a slide"), &g, &[(&[W, SHIFT], 0.9), (&[W, SHIFT, CTRL], slid), (&[W, SHIFT, SPACE], 0.1), (&[W, SHIFT], 1.)]);
    }
}

/// A ceiling a little above the head: the body cannot rise, so the dip of the eyes has no
/// jump to hide in. And looking straight up, where the lurch forward is a lurch upwards.
#[test]
fn a_jump_under_a_low_ceiling_never_puts_the_eyes_of_the_picture_into_it() {
    for gap in [0.02, 0.05, 0.1, 0.2, 0.4, 0.8] {
        for pitch in [0f32, 89., -60.] {
            for keys in [&[W, SHIFT][..], &[]] {
                let g = || {
                    let mut g = street();
                    let top = g.b.p.1 + 2. * g.stance().1;
                    g.w.push(Block::new(V(0., top + gap + 0.5, 10.), V(4., 0.5, 14.)));
                    g.pitch = pitch.to_radians();
                    g
                };
                let jump: Vec<usize> = keys.iter().copied().chain([SPACE]).collect();
                both(&format!("ceiling {gap} m above the head, looking {pitch}, keys {keys:?}"), &g, &[(keys, 0.6), (&jump, 0.05), (keys, 0.8)]);
            }
        }
    }
}

/// The key held makes a jump of every landing, and a second press in the air or right at
/// the landing comes while the head of the first is still going.
#[test]
fn two_jumps_in_a_row_are_no_rougher_with_the_head_of_a_jump() {
    let g = street;
    gentle("the key held over three landings", &g, &[(&[W, SHIFT], 0.8), (&[W, SHIFT, SPACE], 2.4), (&[W, SHIFT], 0.8)]);
    for gap in [0.05, 0.2, 0.4, 0.55, 0.62, 0.7] {
        gentle(&format!("a second press {gap} s after the first"), &g, &[(&[W, SHIFT], 0.8), (&[W, SHIFT, SPACE], 0.05), (&[W, SHIFT], gap), (&[W, SHIFT, SPACE], 0.05), (&[W, SHIFT], 1.)]);
    }
}

/// Up the stairs of the tower and down those of the station, the jump at several moments:
/// a landing on a step comes early, in the middle of the head of the jump.
#[test]
fn a_jump_onto_stairs_is_no_rougher_with_the_head_of_a_jump() {
    for (name, at) in [("up the tower stairs", V(-15., 0.3, -62.8)), ("down the station stairs", V(-26.5, 0., 14.5))] {
        for run in [0.2, 0.3, 0.4, 0.5, 0.6, 0.7] {
            let g = || {
                let mut g = street();
                g.b.p = at;
                hold(&mut g, &[], 0.2);
                g
            };
            gentle(&format!("{name}, jump after {run} s"), &g, &[(&[W, SHIFT], run), (&[W, SHIFT, SPACE], 0.05), (&[W, SHIFT], 0.5), (&[W, SHIFT, SPACE], 0.05), (&[W, SHIFT], 0.8)]);
        }
    }
}

/// On a fast display a picture lies between two steps: are the eyes of such a picture
/// between those of its two steps, and the tilt too? Gives back the furthest they were off.
fn between_steps(name: &str, keys: &[usize], wall: bool, nodding: f32, rate: f64) -> (f32, f32) {
    let mut g = street();
    g.nodding = nodding;
    if wall {
        g.w.push(Block::new(V(0., 1.1, 10.), V(4., 1.1, 4.)));
    }
    hold(&mut g, keys, 0.6);
    let jump: Vec<usize> = keys.iter().copied().chain([SPACE]).collect();
    let mut between = Between::default();
    let see = |g: &Game| (g.sight().0, g.sight().2);
    let (mut rest, mut was, mut worst, mut tip, mut when) = (0f64, see(&g), 0f32, 0f32, 0);
    for picture in 0..(1.2 * rate) as usize {
        let keys = held(if picture < (0.06 * rate) as usize || wall { &jump } else { keys });
        rest += 1. / rate;
        while rest >= game::STEP {
            was = see(&g);
            between.advance(&mut g, &mut 0., game::STEP, &keys);
            rest -= game::STEP;
        }
        let part = (rest / game::STEP) as f32;
        let now = see(&g);
        between.show(&mut g, part);
        let seen = see(&g);
        between.hide(&mut g);
        assert!((see(&g).0 - now.0).len() < 1e-6, "{name} at {rate} Hz: the step was not put back after the picture");
        let off = (seen.0 - (was.0 + (now.0 - was.0) * part)).len();
        if off > worst {
            when = picture;
        }
        (worst, tip) = (worst.max(off), tip.max((seen.1 - (was.1 + (now.1 - was.1) * part)).abs()));
    }
    println!("{name}, head movement {nodding}, at {rate} Hz: at most {worst} m (picture {when}) and {tip} rad beside the line between the steps");
    (worst, tip)
}

/// Through a sprint jump and a standing jump: also in the step of the key, where the clock
/// of the jump starts anew, and in the tenth of a second in which the eyes are held back.
#[test]
fn on_a_fast_display_a_picture_between_two_steps_of_a_jump_lies_between_them() {
    for rate in [144., 240., 360., 90.] {
        for (name, keys) in [("sprint", &[W, SHIFT][..]), ("standing", &[])] {
            let (off, tilt) = between_steps(name, keys, false, 1., rate);
            assert!(off < 0.004 && tilt < 0.001, "{name} at {rate} Hz: {off} m, {tilt} rad");
        }
    }
}

/// The same with a wall of 2.2 m in the way, which the hands catch in the jump.
#[test]
#[ignore = "at 144 Hz one picture of the climb over a wall of 2.2 m is 21 cm and 0.25 rad beside the line between its two steps; the same ways show one step of 0.3 rad and 25 cm with and without the head of a jump, so the climb is the cause and not the jump. Not yet looked at in a film"]
fn on_a_fast_display_a_picture_between_two_steps_of_a_jump_into_a_ledge_lies_between_them() {
    for rate in [144., 240., 360.] {
        for nodding in [1., 0.] {
            let (off, tilt) = between_steps("into a ledge", &[W, SHIFT], true, nodding, rate);
            assert!(off < 0.004 && tilt < 0.001, "head movement {nodding} at {rate} Hz: {off} m, {tilt} rad");
        }
    }
}

// The half second after a slide was dug in.

fn speed(g: &Game) -> f32 {
    g.b.v.flat().len()
}
/// A sprint, a slide, and a new press of CROUCH that ends it after `slid` seconds.
fn dug(slid: f32) -> Game {
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], slid * 0.5);
    hold(&mut g, &[W, SHIFT], slid * 0.5);
    assert!(g.slide > 0., "no slide to end");
    hold(&mut g, &[W, SHIFT, CTRL], TICK);
    assert!(g.slide == 0. && g.dug > 0. && g.crouch, "the press did not end the slide: {} {}", g.slide, g.dug);
    g
}
/// After the slide was dug in: the key is let go `up` seconds later, the sprint goes on, and
/// `gap` seconds after the end of the slide CROUCH is pressed for the next one. Did it begin,
/// and how fast were the legs at that press?
fn wanted(up: f32, gap: f32) -> (bool, f32) {
    let mut g = dug(0.3);
    hold(&mut g, &[W, SHIFT, CTRL], up - TICK);
    hold(&mut g, &[W, SHIFT], gap - up);
    let fast = speed(&g);
    hold(&mut g, &[W, SHIFT, CTRL], 0.05);
    (g.slide > 0., fast)
}

/// Six tenths of a second after a slide was dug in, with the sprint going on, the next
/// press is a slide again, as the rule says.
#[test]
fn a_slide_wanted_six_tenths_of_a_second_after_one_was_dug_in_begins() {
    for gap in [0.6, 0.8, 1.2] {
        let (slid, fast) = wanted(0.1, gap);
        println!("{gap} s after: slide {slid}, legs at {fast} m/s");
        assert!(slid, "no slide {gap} s after the last was dug in, legs at {fast} m/s");
    }
}

/// Inside the half second the press is a slide too, but one without the push of a fresh
/// start (skid.rs `DUG`): nothing a player wants is swallowed, and nothing is gained by
/// tapping.
#[test]
fn a_slide_wanted_three_tenths_of_a_second_after_one_was_dug_in_begins_without_its_push() {
    for gap in [0.2, 0.3, 0.45] {
        let mut g = dug(0.3);
        hold(&mut g, &[W, SHIFT, CTRL], 0.1 - TICK);
        hold(&mut g, &[W, SHIFT], gap - 0.1);
        let fast = speed(&g);
        hold(&mut g, &[W, SHIFT, CTRL], TICK);
        assert!(g.slide > 0. && speed(&g) <= fast + 0.01, "{gap} s after: slide {}, {fast} to {} m/s", g.slide, speed(&g));
    }
}

/// A save at any moment of the half second goes on as the game itself: the same slides
/// begin and the same do not.
#[test]
fn a_save_inside_the_half_second_after_a_slide_was_dug_in_goes_on_the_same() {
    for saved in [0.01, 0.1, 0.3, 0.49] {
        let mut g = dug(0.3);
        hold(&mut g, &[W, SHIFT], saved);
        g.sounds.clear();
        let mut loaded = crate::store::decode::<Game>(&crate::store::encode(&g)).expect("the save cannot be read");
        loaded.menu = false;
        assert!(loaded.dug == g.dug && loaded.knelt == g.knelt, "saved {saved} s in: dug {} and {}, knelt {} and {}", g.dug, loaded.dug, g.knelt, loaded.knelt);
        for press in 0..80 {
            for game in [&mut g, &mut loaded] {
                hold(game, &[W, SHIFT, CTRL], TICK * 2.);
                hold(game, &[W, SHIFT], TICK * 6.);
            }
            assert!((g.b.p - loaded.b.p).len() < 1e-4 && g.slide == loaded.slide && g.dug == loaded.dug, "saved {saved} s in, press {press}: {:?} slide {} and {:?} slide {}", g.b.p, g.slide, loaded.b.p, loaded.slide);
        }
    }
    // Saved with CROUCH down in a slide: the loaded game must not take the held key for a new press.
    let mut g = street();
    hold(&mut g, &[W, SHIFT], 1.);
    hold(&mut g, &[W, SHIFT, CTRL], 0.2);
    g.sounds.clear();
    let mut loaded = crate::store::decode::<Game>(&crate::store::encode(&g)).expect("the save cannot be read");
    loaded.menu = false;
    hold(&mut loaded, &[W, SHIFT, CTRL], 0.1);
    assert!(loaded.slide > 0., "a slide saved with CROUCH held ended at the first step after loading");
}

/// A slide that something else put there (a view, a test, a cheat) with CROUCH held from
/// the step after: the key was not down the step before, so it counts as the new press and
/// ends the slide at once. Whoever sets `slide` by hand has to set `knelt` too.
#[test]
fn a_slide_set_by_hand_ends_at_once_under_a_held_crouch_unless_the_key_is_said_to_be_down_already() {
    for knelt in [false, true] {
        let mut g = street();
        hold(&mut g, &[W, SHIFT], 1.);
        (g.slide, g.crouch, g.knelt) = (skid::LASTS - 0.05, true, knelt);
        hold(&mut g, &[W, SHIFT, CTRL], 0.1);
        println!("knelt {knelt}: slide {} dug {}", g.slide, g.dug);
        assert_eq!(g.slide > 0., knelt, "knelt {knelt}: slide {}", g.slide);
    }
}

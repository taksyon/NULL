//! A look at the slide and the sprint where no round looked: dying in a slide and beginning again, a body on the shoulder, the edge of a roof, the real quicksave.
//!
//! The files before (doubts16.rs to doubts18.rs) tried the slide on the street and at real
//! places. These tests only hold down what a look at the running game found to be in order,
//! so that it stays so. Nothing here repairs anything.
use super::*;

const TICK: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
const CTRL: usize = 224;

/// The player alone on the street with one more guard far away, looking north.
fn street() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.hushed = true;
    g.guards.truncate(2);
    g.guards[0].b.p = V(60., 0.3, -40.);
    g.guards[1].b.p = V(62., 0.3, -40.);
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
/// Everything of the slide that is only picture and sound, as one line.
fn traces(g: &Game) -> String {
    format!("slide {} glide {:?} slid {:.3} skidding {:?} heard {} wake {}", g.slide, g.glide, g.poise.slid, g.skidding(), g.ambience(g.frozen()).skid.is_some(), g.wake.len())
}
fn at_rest(g: &Game) -> bool {
    g.slide <= 0. && g.glide.down == 0. && g.glide.leave == 0. && g.poise.slid <= 0.01 && g.skidding().is_none() && g.ambience(false).skid.is_none() && g.wake.is_empty()
}

/// Shot dead in the middle of a slide: time stands still under the screen of the dead, so
/// the body stays lying as it was, but nothing of the slide may be heard. R then begins the
/// mission again, and the new one must not start with a body that is down, a head that is
/// tilted, mist in the air or the hiss of the slide.
#[test]
fn whoever_dies_in_a_slide_and_begins_again_starts_upright_with_no_mist_and_no_hiss() {
    for seconds in [0.03, 0.3, 0.6] {
        let mut g = sliding(seconds);
        assert!(g.slide > 0. && g.glide.down > 0., "{seconds}: no slide to die in");
        g.hp = 0.;
        hold(&mut g, &[W, SHIFT, CTRL], 1.);
        assert!(g.frozen(), "{seconds}");
        assert!(g.ambience(g.frozen()).skid.is_none(), "{seconds}: the slide is heard on the screen of the dead: {}", traces(&g));
        g.key(21);
        assert!(g.hp > 0., "{seconds}: R did not begin again");
        g.menu = false;
        assert!(at_rest(&g), "{seconds}: the new mission begins with {}", traces(&g));
        hold(&mut g, &[], 0.5);
        assert!(at_rest(&g), "{seconds}: half a second into the new mission: {}", traces(&g));
        assert!(g.nod().roll.abs() < 0.002, "{seconds}: the head of the new mission is tilted by {}", g.nod().roll);
    }
}

/// With somebody over the shoulder there is no sprint and so no slide (the old rule). So
/// nothing of their pictures may show either: no body lying down, no spray, no hiss.
#[test]
fn with_a_body_over_the_shoulder_sprint_and_crouch_show_nothing_of_a_slide() {
    let mut g = street();
    g.spare(1);
    g.carry = Some(1);
    hold(&mut g, &[W, SHIFT], 1.2);
    let speed = V(g.b.v.0, 0., g.b.v.2).len();
    assert!(speed < 4.5, "a sprint with a body on the shoulder: {speed} m/s");
    for step in 0..120 {
        g.tick(TICK, &held(&[W, SHIFT, CTRL]));
        assert!(g.carry.is_some(), "the body was dropped");
        assert!(at_rest(&g), "step {step} with a body on the shoulder: {}", traces(&g));
    }
}

/// The top roof ends 15 m west of its middle with a low rim and a drop of five metres onto
/// the terrace. A run-up of twelve metres gets a slide going that crosses the rim. In the air
/// the slide is over at once by the rules, and its picture and sound have to follow: nobody
/// lies on their back through a fall of five metres, and nothing hisses without a floor.
#[test]
fn a_slide_over_the_rim_of_the_top_roof_ends_in_the_air_and_is_at_rest_after_the_landing() {
    let mut g = street();
    g.b.p = V(4., 30., -46.);
    g.yaw = 270f32.to_radians();
    hold(&mut g, &[], 0.3);
    hold(&mut g, &[W, SHIFT], 1.5);
    hold(&mut g, &[W, SHIFT, CTRL], 0.05);
    assert!(g.slide > 0. && g.b.p.1 > 29.5, "no slide began on the roof: at {:?}, {}", g.b.p, traces(&g));
    let (mut left, mut before_air) = (None, 0.);
    for step in 0..360 {
        let before = if g.b.ground { g.slide } else { before_air };
        before_air = before;
        g.tick(TICK, &held(&[W, SHIFT, CTRL]));
        if left.is_none() && !g.b.ground && g.b.p.1 < 29.9 {
            left = Some(step);
            assert!(before > 0., "the slide was over before the rim, at step {step}");
        }
        if let Some(at) = left {
            assert!(g.skidding().is_none() || step <= at + 6, "step {step}: the floor still sprays {} steps after it was left", step - at);
            assert!(g.ambience(false).skid.is_none() || step <= at + 6, "step {step}: the slide still hisses in the air");
            assert!(g.glide.down < 0.5 || step <= at + 30, "step {step}: still lying in a fall: {}", traces(&g));
        }
    }
    assert!(left.is_some(), "never left the roof: at {:?}", g.b.p);
    assert!(g.b.p.1 < 28., "did not fall: at {:?}", g.b.p);
    hold(&mut g, &[], 2.5);
    assert!(at_rest(&g), "after the landing: {}", traces(&g));
}

/// F5 and F8 as the keys call them (`Game::quicksave`, `Game::quickload` in settings.rs).
/// They write into the folder of the player, so the real pair runs only when
/// XDG_CONFIG_HOME points below /tmp; otherwise the same steps are done by hand without a
/// file. Either way the slide has to go on as if nothing had happened: place, clock, how far
/// the body is down, the tilt of the head, the spray and the hiss.
#[test]
fn a_quicksave_in_the_middle_of_a_slide_loads_into_the_same_slide_picture_and_sound() {
    let real = std::env::var("XDG_CONFIG_HOME").is_ok_and(|p| p.starts_with("/tmp"));
    for seconds in [0.02, 0.3, 0.6, 0.74] {
        // The whole mission with everybody in it: a save only loads with the full cast.
        let mut g = Game::new();
        g.menu = false;
        g.hushed = true;
        g.yaw = 0.;
        hold(&mut g, &[W, SHIFT], 1.);
        hold(&mut g, &[W, SHIFT, CTRL], seconds);
        // The twin is never saved. Saving forgets the sounds of this step, so it does too.
        let mut twin = g.clone();
        twin.sounds.clear();
        if real {
            g.quicksave();
            hold(&mut g, &[W], 0.4);
            g.quickload();
        } else {
            g.sounds.clear();
            g = crate::store::decode::<Game>(&crate::store::encode(&g)).expect("the save cannot be read");
            g.menu = false;
        }
        assert!(g.slide > 0. && g.glide.down > 0., "{seconds}: loaded out of the slide: {}", traces(&g));
        let keys = held(&[W, SHIFT, CTRL]);
        for step in 0..240 {
            let (a, b) = (traces(&g), traces(&twin));
            assert_eq!(a, b, "saved {seconds} s into the slide, step {step} after loading (real keys: {real})");
            assert!((g.b.p - twin.b.p).len() < 1e-4 && (g.nod().roll - twin.nod().roll).abs() < 1e-5 && (g.sight().0 - twin.sight().0).len() < 1e-4, "saved {seconds} s into the slide, step {step}: the eyes differ");
            g.tick(TICK, &keys);
            twin.tick(TICK, &keys);
        }
    }
    println!("quicksave in a slide: {}", if real { "through F5 and F8" } else { "by hand, XDG_CONFIG_HOME is not below /tmp" });
}

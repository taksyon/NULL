//! Doubts: tests by somebody who did not build the thing, about what its builder did not try.
//!
//! Each of them began as an attempt to break something new. Those that broke it stayed to
//! keep the repair in place, the others stayed to say what was tried.
use super::stress::splits;
use super::*;
use crate::level::plans::penthouse::SPYGLASS;

const TICK: f32 = 1. / 120.;

/// The player in front of the spyglass, with one guard far below.
fn glass() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.hushed = true;
    g.guards.truncate(2);
    g.guards[0].b.p = V(0., 0.3, -40.);
    g.guards[1].b.p = V(3., 0.3, -40.);
    g.b.p = SPYGLASS + X * 0.9;
    let to = Game::spyglass_at() - (g.b.p + Y * 1.62);
    (g.yaw, g.pitch) = (to.0.atan2(-to.2), (to.1 / to.len()).asin());
    run(&mut g, 0.3, &[0; 512]);
    g
}
fn run(g: &mut Game, seconds: f32, keys: &[u8]) {
    for _ in 0..(seconds / TICK) as usize {
        g.tick(TICK, keys);
    }
}

#[test]
fn the_ears_stay_in_the_room_while_an_eye_is_at_the_spyglass() {
    let mut g = glass();
    let behind = g.b.p + X * 4.;
    let (open, dull) = (g.ambience(false).indoors, g.muffle(g.ear(), behind));
    g.key(8);
    run(&mut g, 1., &[0; 512]);
    assert!(g.spyglass.on());
    let (open_now, dull_now) = (g.ambience(false).indoors, g.muffle(g.ear(), behind));
    assert!((open - open_now).abs() < 0.01, "the room is indoors by {open_now} instead of {open}");
    assert!((dull - dull_now).abs() < 0.01, "a step behind the player is muffled by {dull_now} instead of {dull}");
}

#[test]
fn the_lens_of_the_mask_is_folded_after_the_spyglass_even_with_sprint_held_all_the_time() {
    let mut g = glass();
    let mut keys = [0; 512];
    keys[225] = 1;
    run(&mut g, 0.2, &keys);
    g.key(8);
    run(&mut g, 1., &keys);
    assert!(g.spyglass.on());
    g.key(44);
    run(&mut g, 1., &keys);
    assert!(g.oculus.folds() && g.optic < 0.01, "the lens stayed out at {} times", g.oculus.power());
}

#[test]
fn the_wheel_takes_the_eye_off_the_spyglass_and_leaves_the_round_alone() {
    let mut g = glass();
    g.key(8);
    run(&mut g, 1., &[0; 512]);
    let round = g.round;
    g.wheel(1);
    assert!(!g.spyglass.on() && g.round == round);
}

#[test]
fn a_save_in_the_middle_of_a_look_through_the_spyglass_goes_on_in_the_same_way() {
    for (after, third) in [(0.1, false), (1., false), (1., true)] {
        let mut g = glass();
        g.third = third;
        g.key(8);
        run(&mut g, after, &[0; 512]);
        assert_eq!(splits(&g, &[0; 512], &[(60, 44)], 240), None, "after {after} s");
        // And once more on the way back.
        g.key(44);
        run(&mut g, 0.05, &[0; 512]);
        assert_eq!(splits(&g, &[0; 512], &[], 120), None, "on the way back");
        run(&mut g, 0.6, &[0; 512]);
        assert_eq!(g.third, third);
    }
}

#[test]
fn whoever_dies_at_the_spyglass_gets_the_eyes_back() {
    let mut g = glass();
    g.key(8);
    run(&mut g, 1., &[0; 512]);
    g.hp = 0.;
    run(&mut g, 1., &[0; 512]);
    assert!((g.eye() - g.b.p).flat().len() < 0.6, "the eyes stayed outside: {:?}", g.eye());
}

/// A guard six metres behind the player's back, looking at it. How long until he is sure?
#[test]
fn a_guard_behind_the_spyglass_sees_the_player_as_fast_as_anywhere() {
    let time = |look: bool| {
        let mut g = glass();
        if look {
            g.key(8);
            run(&mut g, 1., &[0; 512]);
        }
        let b = &mut g.guards[1];
        b.role = Role::Guard;
        b.spawn = level::level().cast.iter().position(|s| s.role == Role::Guard && s.route.len() == 1).unwrap();
        b.b.p = g.b.p + X * 6.;
        (b.home, b.face, b.mind) = (b.b.p, X * -1., Mind::Routine);
        for step in 0..1200 {
            // His post would turn him away again.
            if g.guards[1].mind == Mind::Routine {
                g.guards[1].face = X * -1.;
            }
            g.tick(TICK, &[0; 512]);
            if g.guards[1].mind == Mind::Combat {
                return step as f32 * TICK;
            }
        }
        println!("never: {:?} at {:?} facing {:?}, player {:?}", g.guards[1].mind, g.guards[1].b.p, g.guards[1].face, g.b.p);
        f32::INFINITY
    };
    let (plain, looking) = (time(false), time(true));
    println!("seen after {plain:.2} s standing, {looking:.2} s at the spyglass");
    assert!((plain - looking).abs() < 0.05, "{plain} s against {looking} s");
}

/// The three who run errands (errands.rs), by their number among the people.
fn errand_runners(g: &Game) -> Vec<usize> {
    let l = level::level();
    [errands::WATCHER, errands::CLERK, errands::SQUATTER].iter().map(|w| (0..g.guards.len()).find(|&i| (l.cast[g.guards[i].spawn].route[0].p - w.0).len() < 0.05).unwrap()).collect()
}

#[test]
fn a_save_in_the_middle_of_an_errand_goes_on_in_the_same_way() {
    let mut g = Game::new();
    g.menu = false;
    (g.b.p, g.b.ground) = (V(0., 60., 60.), true);
    let who = errand_runners(&g);
    let mut walking = [0; 3];
    for second in 0..100 {
        run(&mut g, 1., &[0; 512]);
        let on_the_way: Vec<bool> = who.iter().map(|&i| g.guards[i].b.v.flat().len() > 0.3).collect();
        if second % 4 == 0 && on_the_way.iter().any(|w| *w) {
            for n in 0..3 {
                walking[n] += on_the_way[n] as usize;
            }
            assert_eq!(splits(&g, &[0; 512], &[], 360), None, "after {second} s");
        }
    }
    assert!(walking.iter().all(|n| *n > 0), "not everybody was caught on the way: {walking:?}");
}

/// What do they do when the alarm goes while they are away from home? Told, and nobody may
/// end up inside something or outside the world.
#[test]
fn an_alarm_in_the_middle_of_an_errand_leaves_nobody_stuck_in_a_door() {
    let l = level::level();
    for after in [30., 60.] {
        let mut g = Game::new();
        g.menu = false;
        (g.b.p, g.b.ground) = (V(0., 60., 60.), true);
        let who = errand_runners(&g);
        run(&mut g, after, &[0; 512]);
        let before: Vec<V> = who.iter().map(|&i| g.guards[i].b.p).collect();
        g.alarm = 60.;
        let mut far = [0f32; 3];
        let mut still = [0f32; 3];
        let mut last = before.clone();
        for _ in 0..40 * 120 {
            g.tick(TICK, &[0; 512]);
            g.alarm = g.alarm.max(20.);
            for (n, &i) in who.iter().enumerate() {
                let p = g.guards[i].b.p;
                far[n] = far[n].max((p - before[n]).len());
                assert!(p.1 > -30. && p.1 < 40., "fell out of the world: {p:?}");
                let inside = |b: &Block| (p.0 - b.p.0).abs() < b.h.0 - 0.25 && (p.2 - b.p.2).abs() < b.h.2 - 0.25 && p.1 + 0.9 > b.p.1 - b.h.1 && p.1 + 0.9 < b.p.1 + b.h.1;
                assert!(!g.w.iter().any(inside), "inside something at {p:?} {after} s");
                still[n] = if (p - last[n]).len() > 0.001 { 0. } else { still[n] + TICK };
                last[n] = p;
            }
        }
        for (n, &i) in who.iter().enumerate() {
            let b = &g.guards[i];
            println!("alarm after {after} s: number {i} was at {:.1?}, went {:.1} m, now {:?} {:?} at {:.1?}, home {:.1?}", before[n], far[n], b.mind, b.motion.act, b.b.p, l.cast[b.spawn].route[0].p);
        }
    }
}

/// How much faster is a crouched player noticed in the light of the three new lamps? Light
/// changes no distance (ai.rs: only the rate, 0.3 + 0.7 * light), so this prints the rate with
/// the lamp against the rate without, and holds the worst place to at most double.
#[test]
fn the_new_lamps_make_nobody_seen_twice_as_fast() {
    let l = level::level();
    let mut g = Game::new();
    g.menu = false;
    let scene = g.scene();
    let mut lamps: Vec<(V, f32)> = level::plans::upper::CONSOLES.iter().map(|p| (*p, 20.)).collect();
    lamps.push((V(19.32, 3.1, -61.4), 0.));
    for (at, floor) in lamps {
        let n = l.lamps.iter().position(|lamp| lamp.p == at).expect("the lamp has moved");
        let lamp = &l.lamps[n];
        let (mut worst, mut place, mut sum, mut count, mut lit) = (1f32, O, 0., 0, 0);
        let mut x = lamp.min.0 + 0.25;
        while x < lamp.max.0 {
            let mut z = lamp.min.2 + 0.25;
            while z < lamp.max.2 {
                let p = V(x, floor + 0.6, z);
                x_z(&mut g, n, p, &scene, &mut |with: f32, without: f32| {
                    let ratio = (0.3 + 0.7 * with) / (0.3 + 0.7 * without);
                    sum += ratio;
                    count += 1;
                    lit += (ratio > 1.01) as usize;
                    if ratio > worst {
                        (worst, place) = (ratio, p);
                    }
                });
                z += 0.5;
            }
            x += 0.5;
        }
        println!("lamp at {at:?}: {lit} of {count} places brighter, noticed {:.2} times as fast on average and {worst:.2} times at the worst place {place:.1?}", sum / count as f32);
        assert!(worst < 2., "{worst}");
    }
}
/// The light at a free place with one lamp on and with it out.
fn x_z(g: &mut Game, lamp: usize, p: V, scene: &[Block], tell: &mut dyn FnMut(f32, f32)) {
    if scene.iter().any(|b| (p.0 - b.p.0).abs() < b.h.0 && (p.1 - b.p.1).abs() < b.h.1 && (p.2 - b.p.2).abs() < b.h.2) {
        return;
    }
    g.dark[lamp] = false;
    let with = g.light_at(p, scene);
    g.dark[lamp] = true;
    let without = g.light_at(p, scene);
    g.dark[lamp] = false;
    tell(with, without);
}

/// Around and on top of the things that became solid upstairs and downstairs (the dishes on the
/// top roof, dead tubes on one wire): wherever a body fits, it also gets away again.
#[test]
fn nobody_is_caught_beside_or_on_the_new_solids() {
    let l = level::level();
    let mut boxes: Vec<Block> = level::plans::penthouse::TOP_DISHES.iter().map(|(foot, r, _, _)| *l.w.iter().find(|b| b.holds(*foot + Y * (r * 0.5))).expect("a dish is not solid")).collect();
    boxes.extend(l.w[l.soffits..].iter().filter(|b| l.dead.iter().any(|lamp| lamp.form == level::Form::Tube && lamp.p.1 < 10. && b.holds(lamp.p))).copied());
    let mut start = Game::new();
    start.menu = false;
    start.guards.truncate(1);
    start.cams.clear();
    let scene = start.scene();
    let (mut tried, mut caught) = (0, Vec::new());
    for b in &boxes {
        let mut places = vec![V(b.p.0, b.top() + 0.02, b.p.2)];
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::TAU / 12.;
            let out = V(a.sin() * (b.h.0 + 0.45), 0., a.cos() * (b.h.2 + 0.45));
            places.push(V(b.p.0, b.p.1 - b.h.1 + 0.02, b.p.2) + out);
        }
        for p in places {
            let body = physics::bounds(p, physics::HUMAN);
            if scene.iter().any(|w| w.overlaps(body)) {
                continue;
            }
            tried += 1;
            let mut free = false;
            for way in 0..8 {
                let mut g = start.clone();
                (g.b.p, g.yaw, g.pitch) = (p, way as f32 * std::f32::consts::TAU / 8., 0.);
                let mut keys = [0; 512];
                run(&mut g, 0.4, &keys);
                let from = g.b.p;
                keys[26] = 1;
                run(&mut g, 1.2, &keys);
                if (g.b.p - from).len() > 1. {
                    free = true;
                    break;
                }
            }
            if !free {
                caught.push(p);
            }
        }
    }
    println!("{} solids, {tried} places where a body fits", boxes.len());
    assert!(tried > 20 && caught.is_empty(), "caught at {caught:?}");
}

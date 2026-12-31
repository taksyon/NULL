//! Rules of the game, checked without a window. Each test sets up a small
//! situation, runs the simulation and looks at the outcome.
use super::*;
use crate::level::homes;
fn aim(g: &mut Game, point: V) {
    let v = (point - g.eye()).unit();
    g.yaw = v.0.atan2(-v.2);
    g.pitch = v.1.asin();
}
fn jump(g: &mut Game, point: V, y: f32) {
    aim(g, point);
    let p = g.target().expect("clear landing");
    assert!(
        (p.1 - y).abs() < 0.01,
        "from {:?} aiming {:?} landed {:?}",
        g.b.p,
        point,
        p
    );
    g.energy = 100.;
    g.power(0);
    assert_eq!(p, g.b.p);
}
/// An empty plain with one sentry in the middle, for tests that need quiet.
/// Doors, lifts and cameras are gone too, because they refer to level solids. Ways are still
/// looked up in the real level: a guard who walks farther here goes around houses that are gone.
pub(super) fn arena() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.w = vec![Block::new(V(0., -0.5, 0.), V(40., 0.5, 40.))];
    g.doors.clear();
    g.lifts.clear();
    g.slings.clear();
    g.cams.clear();
    g.boxes.clear();
    g.loot.clear();
    // Position 0 is reserved for Voss, who sits this one out far away.
    g.guards.truncate(2);
    g.guards[0].b = body(V(-38., 0., -38.));
    g.guards[1].role = Role::Guard;
    g.guards[1].b = body(O);
    g.guards[1].home = O;
    // Borrow the entry of someone who stays in one place.
    g.guards[1].spawn = level()
        .cast
        .iter()
        .position(|s| s.role == Role::Guard && s.route.len() == 1)
        .unwrap();
    g
}
pub(super) fn run(g: &mut Game, seconds: f32) {
    for _ in 0..(seconds * 120.) as usize {
        g.tick(1. / 120., &[0; 512]);
    }
}
#[test]
fn fixed_steps_match_across_render_rates() {
    let simulate = |rate: usize| {
        let mut g = Game::new();
        g.menu = false;
        let mut remainder = 0.;
        let mut keys = [0; 512];
        keys[26] = 1;
        for _ in 0..rate {
            g.advance(&mut remainder, 1. / rate as f64, &keys, |_| {});
        }
        (g.b.p, g.b.v, g.clock)
    };
    assert_eq!(simulate(30), simulate(240));
}
fn wall_scene() -> Game {
    let mut g = arena();
    g.guards.clear();
    g.b = body(O);
    g.w = vec![
        Block::new(V(0., -0.5, 0.), V(20., 0.5, 20.)),
        Block::new(V(0., 6., -6.5), V(8., 6., 0.5)),
    ];
    g
}
#[test]
fn wall_glitch_snaps_near_face_and_keeps_head_clear() {
    for third in [false, true] {
        let mut g = wall_scene();
        g.third = third;
        aim(&mut g, V(1., 0.35, -6.));
        let preview = g.outcome().unwrap();
        g.power(0);
        assert_eq!(preview.p, g.b.p);
        assert!(g.b.ground && g.b.p.1.abs() < 0.001);
        assert!((g.b.p.2 + 5.665).abs() < 0.001);
        assert!(!g.w.iter().any(|b| bounds(g.b.p, HUMAN).overlaps(*b)));
    }
}
#[test]
fn spire_wall_shots_resolve_in_both_directions_and_views() {
    for third in [false, true] {
        for side in [-1., 1.] {
            for air in [true, false] {
                let mut g = Game::new();
                g.menu = false;
                g.b.p = V(0., 0., 14.5);
                g.third = third;
                g.yaw = side * std::f32::consts::FRAC_PI_2;
                // Above a hand's reach of the floor, below that of the ledge.
                // The camera over the shoulder looks down on things a little.
                g.pitch = match air { true if third => 0.03, true => 0.12, _ => -0.12 };
                let preview = g.outcome().unwrap();
                assert_eq!(
                    preview.ground, !air,
                    "{side} third={third} landing={:?}",
                    preview.p
                );
                assert!((preview.p.0 * side - 6.165).abs() < 0.001);
                g.power(0);
                assert_eq!(g.b.p, preview.p);
                assert_eq!(g.energy, 78.);
                for _ in 0..90 {
                    g.tick(1. / 120., &[0; 512]);
                }
                assert!(g.b.ground && g.b.p.1.abs() < 0.001);
            }
        }
    }
}
#[test]
fn wall_glitch_doesnt_charge_twice_when_already_flush() {
    let mut g = wall_scene();
    g.pitch = 0.;
    g.power(0);
    let first = g.b.p;
    g.power(0);
    assert_eq!(first, g.b.p);
    assert_eq!(g.energy, 78.);
}
#[test]
fn wall_glitch_falls_at_height_and_over_void() {
    for y in [1.62, 6.] {
        let mut g = wall_scene();
        if y < 2. {
            g.w.remove(0);
        }
        aim(&mut g, V(0., y, -6.));
        let p = g.target().unwrap();
        g.power(0);
        assert_eq!(g.b.p, p);
        assert!(!g.b.ground && (p.2 + 5.665).abs() < 0.001);
        g.tick(1. / 120., &[0; 512]);
        assert!(g.b.p.1 < p.1);
    }
}
#[test]
fn wall_glitch_finds_raised_floor_and_rejects_blocked_space() {
    let mut g = wall_scene();
    g.w.push(Block::new(V(0., 0.5, -5.), V(2., 0.5, 1.)));
    aim(&mut g, V(0., 2.4, -6.));
    let p = g.outcome().unwrap();
    assert!(p.ground && (p.p.1 - 1.).abs() < 0.001);
    g.w.push(Block::new(V(0., 2.68, -5.), V(2., 0.1, 1.)));
    // Too low to stand in: the player arrives crouched.
    let r = g.reach().unwrap();
    assert!(r.low && (r.p.1 - 1.).abs() < 0.001);
    // Too low even for that: end up somewhere else.
    g.w[3].p.1 = 1.9;
    assert!(g.reach().is_none_or(|r| r.p.2 > -4. || r.p.1 >= 2.));
}
#[test]
fn glitch_keeps_air_velocity_and_catches_lips() {
    let mut g = Game::new();
    g.b.v = V(4., -3., 1.);
    g.pitch = 1.2;
    g.power(0);
    assert!(g.b.p.1 > 5. && !g.b.ground);
    assert_eq!(g.b.v, V(4., -3., 1.));
    g.b.p = START;
    jump(&mut g, V(0., 3.86, 12.), 4.);
    assert!(g.b.ground);
    assert_eq!(g.b.v, V(4., 0., 1.));
}
#[test]
fn preview_matches_release_in_both_views() {
    for third in [true, false] {
        for pitch in [0.295, 1.2] {
            let mut g = Game::new();
            g.third = third;
            g.pitch = pitch;
            g.b.v = V(3., -2., 0.);
            let preview = g.outcome().unwrap();
            assert_eq!(preview.ground, pitch < 1.);
            g.power(0);
            assert_eq!(g.b.p, preview.p);
            assert_eq!(g.b.v, preview.v);
            assert_eq!(g.b.ground, preview.ground);
        }
    }
}
#[test]
fn early_and_late_jumps_only_fire_once() {
    let mut g = Game::new();
    g.menu = false;
    g.b.p.1 = 0.02;
    g.b.v.1 = -2.;
    g.key(44);
    for _ in 0..6 {
        g.tick(1. / 120., &[0; 512]);
    }
    assert!(g.b.v.1 > 6.);
    g.b.ground = true;
    g.b.p = V(22., 0., 0.);
    g.b.v = O;
    for _ in 0..5 {
        g.tick(1. / 120., &[0; 512]);
    }
    g.key(44);
    g.tick(1. / 120., &[0; 512]);
    let rise = g.b.v.1;
    assert!(rise > 7.);
    g.key(44);
    g.tick(1. / 120., &[0; 512]);
    assert!(g.b.v.1 < rise);
}
#[test]
fn jump_and_mantle_cooling_stack() {
    let mut g = Game::new();
    g.menu = false;
    g.b = body(V(3., 0., 7.4));
    g.b.ground = true;
    let mut keys = [0; 512];
    keys[26] = 1;
    keys[44] = 1;
    let mut grabbed = false;
    for _ in 0..120 {
        g.tick(1. / 120., &keys);
        if g.mantle.is_some() {
            grabbed = true;
            keys = [0; 512];
        }
        assert!(!g.scene().iter().any(|b| bounds(g.b.p, HUMAN).overlaps(*b)));
    }
    assert!(grabbed && g.b.ground);
    assert!((g.b.p.1 - 2.5).abs() < 0.001);
    assert_eq!(g.energy, 100.);
}
#[test]
fn mantle_requires_headroom_and_forward_contact() {
    let lip = Block::new(V(0., 0., -1.31), V(1., 1., 1.));
    let ceiling = Block::new(Y * 2.2, V(2., 0.1, 2.));
    assert!(mantle_goal(O, Z * (-1.), &[lip]).is_some());
    // 1.1 m of room: only crouched. Half a metre: not at all.
    assert!(mantle_goal(O, Z * (-1.), &[lip, ceiling]).unwrap().1);
    let slab = Block::new(Y * 1.6, V(2., 0.1, 2.));
    assert!(mantle_goal(O, Z * (-1.), &[lip, slab]).is_none());
    assert!(mantle_goal(O, Z, &[lip]).is_none());
    // 2.1 m is out of reach.
    assert!(mantle_goal(Y * (-1.1), Z * (-1.), &[lip]).is_none());
}
#[test]
fn express_route() {
    let mut g = Game::new();
    jump(&mut g, V(0., 3.86, 12.), 4.);
    jump(&mut g, V(0., 7.86, 6.), 8.);
    jump(&mut g, V(-1.6, 11.86, 1.5), 12.);
    jump(&mut g, V(-1., 15.86, -4.), 16.);
    jump(&mut g, V(2., 17.86, -7.5), 18.);
    jump(&mut g, V(2., 19.9, -11.), 20.);
}
#[test]
fn flank_routes() {
    // The other side has its own steps, see eastside.rs.
    for s in [-1.] {
        let mut g = Game::new();
        jump(&mut g, V(s * 7., 3.9, 17.), 4.);
        g.b.p = V(s * 10., 4., 12.);
        jump(&mut g, V(s * 13., 7.9, 10.), 8.);
        g.b.p = V(s * 14., 8., 5.);
        jump(&mut g, V(s * 12., 11.9, 3.), 12.);
        g.b.p = V(s * 12., 12., -2.);
        jump(&mut g, V(s * 14., 15.9, -4.), 16.);
        g.b.p = V(s * 15., 16., -9.);
        jump(&mut g, V(s * 12., 19.9, -11.), 20.);
    }
}
#[test]
fn cargo_transfers_momentum_and_stacks() {
    let mut g = Game::new();
    g.w.truncate(1);
    g.boxes = vec![body(O), body(X * 1.11), body(X * 5.), body(X * 5. + Y * 3.)];
    g.boxes[0].v = X * 9.;
    let mut w = g.scene();
    let sounds = cargo_step(&mut g.boxes, &mut w, 1. / 120.);
    assert_eq!(sounds.len(), 1);
    assert!(g.boxes[1].v.0 > g.boxes[0].v.0);
    for _ in 0..120 {
        cargo_step(&mut g.boxes, &mut w, 1. / 120.);
        for (i, b) in w[1..].iter().enumerate() {
            assert!(!w[1..1 + i].iter().any(|c| c.overlaps(*b)));
        }
    }
    assert!((g.boxes[3].p.1 - 1.1).abs() < 0.001);
}
#[test]
fn cargo_noise_draws_attention_without_revealing_cloaked_player() {
    let mut g = arena();
    g.cloak = 8.;
    g.b.p = V(6., 0., 6.);
    g.boxes = vec![body(X * 4. + Y * 0.01)];
    g.boxes[0].v = Y * (-6.);
    run(&mut g, 0.8);
    // The sentry has turned towards the crash but has not seen anyone.
    assert!(g.guards[1].face.dot(X) > 0.97, "{:?}", g.guards[1].face);
    assert_eq!(g.guards[1].mind, Mind::Suspicious);
    assert_eq!(g.guards[1].alert, 0.);
    assert!((g.guards[1].focus - X * 4.).flat().len() < 0.5);
}
#[test]
fn lure_moves_with_cargo_pulses_three_times_and_expires() {
    let mut g = arena();
    g.boxes = vec![body(X * 5.)];
    // Out of the sentry's sight: firing ends the veil.
    g.guards[1].face = Z * -1.;
    g.b.p = V(5., 0., 12.);
    g.cloak = 8.;
    for _ in 0..4 {
        g.key(20);
    }
    assert_eq!(g.round, LURE);
    aim(&mut g, V(5., 0.5, 0.));
    g.attack(false);
    assert_eq!(g.ammo[LURE], 3);
    assert_eq!(g.boxes[0].v, O);
    assert_eq!(g.lures[0].normal, Z);
    let first = g.lures[0].point;
    g.tick(1. / 120., &[0; 512]);
    assert!((g.guards[1].focus - first).len() < 1e-5);
    g.boxes[0].p = g.boxes[0].p + X * 2.;
    run(&mut g, 2.5);
    assert!(g.lures.is_empty());
    assert_eq!(
        g.sounds
            .iter()
            .filter(|s| matches!(s, Cue::Lure(_)))
            .count(),
        3
    );
    // The last pulse came from where the crate had been moved to, and the
    // sentry is on the way there.
    let v = &g.guards[1];
    assert!((v.focus - first - X * 2.).len() < 0.001, "{:?} {first:?} {:?}", v.focus, v.mind);
    assert_eq!(g.guards[1].alert, 0.);
    assert!(matches!(g.guards[1].mind, Mind::Suspicious | Mind::Investigate));
}
#[test]
fn ammo_types_cycle_back_to_the_first() {
    let mut g = arena();
    for _ in 0..AMMO.len() {
        g.key(20);
    }
    assert_eq!(g.round, 0);
}
#[test]
fn lure_respects_walls_and_misses() {
    let mut g = arena();
    g.b.p = V(9., 0., 4.);
    g.w.push(Block::new(V(4., 1., 0.), V(0.1, 2., 6.)));
    g.round = LURE;
    g.pitch = 1.4;
    g.attack(false);
    assert!(g.lures.is_empty());
    g.cool = 0.;
    aim(&mut g, X * 9.);
    g.attack(false);
    g.tick(1. / 120., &[0; 512]);
    assert_eq!(g.lures.len(), 1);
    assert_eq!(g.lures[0].normal, Y);
    // Nine metres and a wall away: too quiet to notice.
    assert_eq!(g.guards[1].attention, 0.);
}
#[test]
fn equipment_has_clear_placement_and_blocks_rays() {
    let game = Game::new();
    for &(kind, foot) in &PROPS {
        let h = kind.half();
        let shape = bounds(foot, h);
        assert_eq!(game.scene().iter().filter(|b| b.overlaps(shape)).count(), 1);
        let distance = wall(&game.w, shape.p + Z * (h.2 + 0.2), Z * (-1.));
        assert!((distance - 0.2).abs() < 0.001);
        assert!(!shape.overlaps(bounds(START, HUMAN)));
    }
}
#[test]
fn spawn_is_safe() {
    let mut g = Game::new();
    g.menu = false;
    for _ in 0..120 {
        run(&mut g, 0.5);
        // Say who it was, so that the patrol can be moved.
        for v in &g.guards {
            assert!(!v.sees, "{:?} from {:?} at {:?} sees the spawn after {}s, {:?} focus {:?}", v.role, v.home, v.b.p, g.clock, v.mind, v.focus);
        }
    }
    assert_eq!(g.hp, 100.);
    assert!(g.b.ground);
    assert!(g.guards.iter().all(|a| a.hp > 0));
}
#[test]
fn walls_stop_glitch_and_shots() {
    let mut g = Game::new();
    // The switch house at the foot of the terrace, see midway.rs.
    g.b.p = V(-3.6, 0., -1.);
    aim(&mut g, V(-3.6, 1., -8.));
    assert!(g.target().is_none_or(|p| p.2 > -5. || p.1 >= 3.));
    g.guards[1].b.p = V(-3.6, 0., -8.);
    g.attack(false);
    assert_eq!(g.guards[1].hp, 1);
}
#[test]
fn sounds_follow_successful_actions() {
    let mut g = Game::new();
    g.energy = 0.;
    g.power(0);
    g.ammo[0] = 0;
    g.attack(false);
    assert!(g.sounds.is_empty());
    g.attack(true);
    g.attack(true);
    assert_eq!(g.sounds, [Cue::Cut(cuts::Stroke::Down)]);
    g.cool = 0.;
    g.ammo[0] = 1;
    g.attack(false);
    assert_eq!(g.sounds, [Cue::Cut(cuts::Stroke::Down), Cue::Vector]);
}
#[test]
fn objective_requires_target_dead() {
    let mut g = Game::new();
    g.b.p = EXIT;
    g.interact();
    assert!(!g.won);
    // Stand right behind Voss at the study desk.
    let voss = g.guards[0].b.p;
    g.b.p = voss - g.guards[0].face * 1.4;
    aim(&mut g, voss + Y);
    g.attack(true);
    assert!(g.guards[0].hp <= 0, "{} left, {}", g.guards[0].hp, g.msg);
    assert!(matches!(g.sounds[..2], [Cue::Cut(_), Cue::Struck(false)]));
    g.b.p = EXIT;
    g.interact();
    assert!(g.won);
    assert_eq!(g.fate, Fate::Killed);
}
#[test]
fn credits_and_intel() {
    let mut g = Game::new();
    g.menu = false;
    g.b.p = g.loot[0].p;
    g.interact();
    g.key(43);
    g.key(30);
    assert!(g.has(Upgrade::Range));
    assert_eq!(g.credits, 0);
    for _ in 0..3 {
        g.b.p = g.loot.iter().find(|v| v.item == Item::Intel).unwrap().p;
        g.interact()
    }
    assert_eq!(g.guards[0].hp, 1);
    assert!(g.cams.iter().filter(|c| c.circuit == Circuit::Street).all(|c| c.off > 0.));
}
#[test]
fn darts() {
    for i in 0..AMMO.len() {
        let mut g = Game::new();
        g.round = i;
        g.guards[1].b.p = V(0., 0., 15.);
        aim(&mut g, V(0., 1., 15.));
        g.attack(false);
        let b = &g.guards[1];
        assert!(match i {
            1 => b.sleep,
            2 => b.fire > 0.,
            SHOCK => b.stun > 0.,
            LURE => b.hp == 1 && !b.sleep && g.lures.len() == 1,
            TAG => b.hp == 1 && b.marked > 0.,
            GLUE => b.hp == 1 && b.glued > 0.,
            // Nothing comes of a short press: it has to be held.
            ARC => b.hp == 1 && b.up(),
            // The claw is still on its way.
            HOOK => b.hp == 1 && g.grapple.out() && g.grapple.what == grapple::Catch::Person,
            _ => b.hp <= 0,
        });
    }
}
#[test]
fn powers() {
    let mut g = Game::new();
    g.power(1);
    assert!(g.slow > 0.);
    g.power(4);
    assert!(g.cloak > 0.);
    g.energy = 100.;
    let p = g.cams[0].p;
    aim(&mut g, p);
    g.power(2);
    assert!(g.cams[0].off > 0.);
    let p = g.boxes[0].p + Y * 0.5;
    aim(&mut g, p);
    g.power(3);
    assert!(g.boxes[0].v.len() > 0.);
}


// --- whole routes, walked with the real controls ----------------------------

/// Walk to `goal` by pressing keys, following the same graph the guards use.
/// Presses E when something is in the way. Returns the place it got stuck at.
fn walk_to(g: &mut Game, goal: V) -> Result<(), String> {
    let path = level()
        .nav
        .path(g.b.p, goal)
        .ok_or(format!("no way from {:?} to {goal:?}", g.b.p))?;
    for point in path {
        let mut left = 120 * 14;
        let mut still = 0;
        loop {
            let to = point - g.b.p;
            if to.flat().len() < 0.35 && to.1.abs() < 1.2 {
                break;
            }
            g.yaw = to.0.atan2(-to.2);
            g.pitch = 0.;
            let mut keys = [0; 512];
            keys[26] = 1;
            let before = g.b.p;
            g.tick(1. / 120., &keys);
            still = if (g.b.p - before).flat().len() < 0.004 { still + 1 } else { 0 };
            if still == 20 {
                g.interact();
            }
            // Sidestep, the way anyone would around a door frame.
            if still > 90 {
                keys[26] = 0;
                keys[if left % 240 > 120 { 4 } else { 7 }] = 1;
                for _ in 0..30 {
                    g.tick(1. / 120., &keys);
                }
                still = 0;
            }
            left -= 1;
            if left == 0 || g.hp <= 0. {
                return Err(format!("stuck at {:?} on the way to {point:?}: {}", g.b.p, g.msg));
            }
        }
    }
    Ok(())
}
/// The building without its staff, and with a key card in the pocket.
fn empty_tower() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.guards.truncate(1);
    g.cams.clear();
    g.card = true;
    g
}
#[test]
fn front_door_to_roof_on_foot() {
    let mut g = empty_tower();
    for stop in [
        V(0., 0.3, -41.),   // Lobby
        V(8., 5., -40.),    // Offices
        V(0., 10., -41.6),  // Theatre
        V(0., 15., -40.),   // Server floor
        V(0., 20., -39.),   // Garden
        V(0., 25., -50.),   // Glass floor of the penthouse
    ] {
        if let Err(e) = walk_to(&mut g, stop) {
            panic!("{e}");
        }
    }
    assert_eq!(g.hp, 100.);
}
/// The hoist behind the market, the arm of the crane, and a jump to the tower.
/// Then back, and all the way down through Lethe House.
#[test]
fn the_crane_leads_to_the_tower_and_back() {
    let mut g = empty_tower();
    let hoist = &level().lifts[level().lifts.len() - 1];
    let deck = g.w[hoist.block].p;
    g.b.p = V(deck.0, g.w[hoist.block].top(), deck.2 + 0.5);
    for _ in 0..90 * 120 {
        g.tick(1. / 120., &[0; 512]);
        if g.b.p.1 > homes::JIB - 0.02 && g.b.ground {
            break;
        }
    }
    assert!((g.b.p.1 - homes::JIB).abs() < 0.05, "the hoist ends at the arm, not at {:?}", g.b.p);
    // Step onto the arm, walk to its end, and jump.
    let run_to = |g: &mut Game, goal: V, leap: bool| {
        for i in 0..240 {
            let to = goal - g.b.p;
            if to.flat().len() < 0.3 {
                break;
            }
            g.yaw = to.0.atan2(-to.2);
            let mut keys = [0; 512];
            keys[26] = 1;
            keys[44] = (leap && i > 12) as u8;
            g.tick(1. / 120., &keys);
        }
        run(g, 0.6);
    };
    run_to(&mut g, V(24.4, homes::JIB, homes::JIB_Z), false);
    run_to(&mut g, V(22.4, homes::JIB, homes::JIB_Z), false);
    assert!((g.b.p.1 - homes::JIB).abs() < 0.05, "fell off the arm: {:?}", g.b.p);
    run_to(&mut g, V(19.6, 22.5, -39.4), true);
    assert!((g.b.p.1 - 22.5).abs() < 0.1 && g.b.ground && g.hp == 100., "missed the scaffolding: {:?}", g.b.p);
    // The other way: along the arm, down the mast, and out by the front gate.
    g.b.p = V(23., homes::JIB, homes::JIB_Z);
    for stop in [V(54., homes::ROOF, -14.), V(54., 5., -17.), V(33., 0., -25.)] {
        if let Err(e) = walk_to(&mut g, stop) {
            panic!("{e}");
        }
    }
    // Wiping the ledger makes the neighbours look away.
    assert!(!g.forgiven);
    g.forgive();
    assert!(g.goals().iter().any(|goal| goal.done && goal.text.contains("LEDGER")));
}
#[test]
fn undercity_route_leads_into_the_basement() {
    let mut g = empty_tower();
    for stop in [V(-34., -6., -12.), V(-5., -6., -40.), V(0., 0.3, -41.)] {
        if let Err(e) = walk_to(&mut g, stop) {
            panic!("{e}");
        }
    }
}
/// The rooftop approach with every guard awake, the way version 0.1 played,
/// then the assassination and the way out.
/// `cargo test --release -- --ignored speed --nocapture`: cost of the rules alone.
#[test]
#[ignore]
fn speed() {
    let mut g = Game::new();
    g.menu = false;
    g.b.p = V(0., 0.3, -44.);
    let start = std::time::Instant::now();
    for _ in 0..1200 {
        g.hp = 100.;
        g.tick(1. / 120., &[0; 512]);
    }
    let ms = start.elapsed().as_secs_f32() * 1000. / 1200.;
    println!("{ms:.3} ms per step, {:.1}% of real time, {} characters", ms * 12., g.guards.len());
}
#[test]
fn live_mission() {
    let mut g = Game::new();
    g.menu = false;
    for (point, height) in [
        (V(0., 3.86, 12.), 4.),
        (V(0., 7.86, 6.), 8.),
        (V(-1.6, 11.86, 1.5), 12.),
        (V(-1., 15.86, -4.), 16.),
        (V(2., 17.86, -7.5), 18.),
        (V(2., 19.9, -11.), 20.),
    ] {
        run(&mut g, 0.9);
        aim(&mut g, point);
        g.power(0);
        assert!((g.b.p.1 - height).abs() < 0.01, "{:?} {} {}", g.b.p, g.energy, g.msg);
    }
    assert!(g.hp > 0., "killed on the way up");
    // Voss at his desk, from behind, with the launcher's sedative.
    let voss = g.guards[0].b.p;
    g.b = body(voss - g.guards[0].face * 2.2);
    g.b.ground = true;
    aim(&mut g, voss + Y);
    g.round = 0;
    g.cool = 0.;
    g.attack(false);
    for _ in 0..3 {
        run(&mut g, 0.6);
        let p = g.guards[0].b.p + Y;
        aim(&mut g, p);
        g.attack(false);
    }
    assert!(g.guards[0].hp <= 0, "{:?} {}", g.guards[0].b.p, g.msg);
    assert_eq!(g.fate, Fate::Killed);
    // Out over the terrace: Glitch from its edge down to the east pad.
    g.hp = 100.;
    g.energy = 100.;
    g.b = body(V(3., 20., -11.));
    run(&mut g, 0.2);
    aim(&mut g, V(10., 16., -9.));
    g.power(0);
    run(&mut g, 1.);
    g.interact();
    assert!(g.won && g.hp > 0., "{:?} {} {}", g.b.p, g.hp, g.energy);
}
/// A mission in full swing survives saving, and continues exactly the same way.
#[test]
fn saves_resume_the_same_mission() {
    let mut g = Game::new();
    g.menu = false;
    g.power(0);
    g.attack(false);
    g.ignite(4);
    g.power[Circuit::Labs as usize] = false;
    run(&mut g, 4.);
    g.sounds.clear();
    let mut copy: Game = store::decode(&store::encode(&g)).expect("save must load");
    run(&mut g, 3.);
    run(&mut copy, 3.);
    g.sounds.clear();
    copy.sounds.clear();
    assert!(store::encode(&g) == store::encode(&copy), "the loaded mission took another course");
}

// --- above everyone's heads -------------------------------------------------

/// Every duct, girder and tray has to be good for something: a crouched body
/// fits on top along most of its length, and people can walk underneath.
#[test]
fn the_rafters_can_be_crawled() {
    let l = level();
    let overhead: Vec<&Block> =
        l.w.iter().filter(|b| matches!(b.kind, Kind::Duct | Kind::Beam | Kind::Tray)).collect();
    assert!(overhead.len() > 50, "only {}", overhead.len());
    for b in overhead {
        let along = if b.h.0 > b.h.2 { X } else { Z };
        let long = b.h.dot(along);
        let n = (long * 4.) as i32;
        // Doors, grilles and the like open. Only fixed solids count.
        let fits = (-n..=n)
            .filter(|i| {
                let p = V(b.p.0, b.top() + 0.001, b.p.2) + along * (*i as f32 / n as f32 * (long - 0.35));
                !l.w.iter().any(|s| s.kind != Kind::Vent && s.overlaps(bounds(p, LOW)))
            })
            .count();
        let share = fits as f32 / (2 * n + 1) as f32;
        assert!(share > 0.8, "{:?} at {:?} is blocked, {share} free", b.kind, b.p);
    }
}
/// Up onto a duct with a plain jump and pull-up, no Flux needed.
#[test]
fn ducts_can_be_reached_on_foot() {
    let mut g = empty_tower();
    // A run-up of a step or two before the duct along the inner wall.
    g.b = body(V(4., 0.3, -42.6));
    g.b.ground = true;
    g.yaw = 0.;
    let mut keys = [0; 512];
    keys[26] = 1;
    keys[44] = 1;
    for _ in 0..240 {
        g.tick(1. / 120., &keys);
        if g.mantle.is_some() {
            keys = [0; 512];
        }
    }
    assert!((g.b.p.1 - 0.3 - DECK).abs() < 0.01, "ended at {:?}", g.b.p);
    assert!(g.crouch && g.b.ground);
}
/// A guard right below does not notice someone on the duct. The same guard
/// does when they stand on the floor in front of him, or after watching them
/// vanish.
#[test]
fn guards_rarely_look_up() {
    let mut g = arena();
    g.w.push(Block { kind: Kind::Duct, ..Block::new(V(0., 2.8, 4.), V(8., 0.22, 0.5)) });
    g.guards[1].face = Z;
    g.b = body(V(1., 3.02, 4.));
    g.b.ground = true;
    let mut keys = [0; 512];
    keys[224] = 1;
    for _ in 0..360 {
        g.guards[1].face = Z;
        g.tick(1. / 120., &keys);
    }
    assert!((g.b.p.1 - 3.02).abs() < 0.01);
    assert_eq!(g.guards[1].alert, 0.);
    g.guards[1].blinked = true;
    let w = g.scene();
    assert!(g.notice(1, &w) > 0.);
    g.guards[1].blinked = false;
    g.b.p = V(1., 0., 5.);
    assert!(g.notice(1, &w) > 0.);
}
/// Seen, and then gone: the guard reports it, says that he has lost the player, looks into
/// places around and is back at work after about half a minute.
#[test]
fn a_guard_who_loses_the_player_says_so_and_searches_for_half_a_minute() {
    // On the real street, because the ways between the hiding places take most of the time.
    let mut g = Game::new();
    g.menu = false;
    g.guards = arena().guards;
    g.toggle_god();
    let post = V(0., 0., 11.);
    (g.guards[1].b, g.guards[1].home, g.guards[1].face) = (body(post), post, Z);
    let until = |g: &mut Game, mind: Mind, most: f32| {
        let mut t = 0.;
        while g.guards[1].mind != mind {
            run(g, 0.05);
            t += 0.05;
            assert!(t < most, "not {mind:?} after {t} s but {:?}", g.guards[1].mind);
        }
        t
    };
    until(&mut g, Mind::Combat, 4.);
    run(&mut g, 2.);
    g.cloak = 99.;
    g.sounds.clear();
    let gone = until(&mut g, Mind::Search, 9.5);
    run(&mut g, 2.8);
    let calls: Vec<Bark> = g.sounds.iter().filter_map(|c| if let Cue::Bark(_, b) = c { Some(*b) } else { None }).collect();
    assert_eq!(calls, [Bark::Report, Bark::Lost]);
    let all = gone + 2.8 + until(&mut g, Mind::Routine, 50.);
    assert!((20. ..45.).contains(&all), "{all} s");
}
#[test]
fn blueprints_build_weapons_that_open_new_ways() {
    // Four plans in the mission, one for each modification.
    let plans = level().loot.iter().filter(|l| l.item == Item::Blueprint).count();
    assert_eq!(plans as i32, UPGRADES.iter().map(|o| o.plans).sum::<i32>());
    let find = |u: Upgrade| Upgrade::ALL.iter().position(|v| *v == u).unwrap();
    let mut g = arena();
    g.credits = 500;
    g.buy(find(Upgrade::Cycle));
    assert!(!g.has(Upgrade::Cycle), "built without a plan");
    g.plans = 4;
    for u in [Upgrade::Cycle, Upgrade::Ricochet, Upgrade::Edge, Upgrade::Monofilament] {
        g.buy(find(u));
        assert!(g.has(u));
    }
    assert_eq!((g.plans, g.credits), (0, 300));
    // A spike off the wall finds a guard around the corner.
    g.b.p = O;
    g.b.ground = true;
    g.w.push(Block::new(V(0., 2., -6.), V(6., 2., 0.2)));
    g.w.push(Block::new(V(2., 2., -2.), V(0.2, 2., 2.)));
    g.guards[1].b.p = V(4., 0., -3.6);
    g.guards[1].alert = 0.;
    aim(&mut g, V(1., 1.3, -5.8));
    g.attack(false);
    assert!(g.guards[1].hp <= 0, "missed");
    assert!(g.cool < 0.3);
    // A blade that kills gives Flux back.
    let mut h = arena();
    h.owned[find(Upgrade::Edge)] = true;
    h.energy = 40.;
    h.b.p = O;
    h.guards[1].b.p = V(0., 0., -1.4);
    h.guards[1].face = Z * -1.;
    aim(&mut h, V(0., 1.2, -1.4));
    h.attack(true);
    assert!(h.guards[1].hp <= 0 && h.energy == 60.);
    // And one that cuts bolts opens a staff door, but not the sealed ones.
    for (lock, opens) in [(Lock::Staff, true), (Lock::Sealed, false)] {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.owned[find(Upgrade::Monofilament)] = true;
        let i = g.doors.iter().position(|d| d.lock == lock).unwrap();
        let shut = g.doors[i].shut;
        let out = if shut.h.0 < shut.h.2 { X } else { Z };
        g.b.p = shut.p - Y * shut.h.1 + out * 1.4;
        aim(&mut g, shut.p);
        g.attack(true);
        assert_eq!(g.doors[i].lock == Lock::Free, opens, "{lock:?}");
    }
}
/// Run with `cargo test --release -- --ignored --nocapture thinking_time`.
#[test]
#[ignore = "a measurement"]
fn thinking_time() {
    let mut g = Game::new();
    g.menu = false;
    let start = std::time::Instant::now();
    for _ in 0..1200 {
        g.tick(1. / 120., &[0; 512]);
    }
    println!("{:.3} ms per step, {} people", start.elapsed().as_secs_f64() / 1.2, g.guards.len());
}
/// Patrols walk through doors all day long and never wonder who opened them. A door that the
/// player opens right beside a guard is another matter.
#[test]
fn guards_only_wonder_about_doors_that_the_player_opens() {
    let mut g = Game::new();
    g.menu = false;
    g.toggle_unseen();
    let mut moved = 0;
    for _ in 0..120 * 40 {
        g.tick(1. / 120., &[0; 512]);
        for c in std::mem::take(&mut g.sounds) {
            assert!(!matches!(c, Cue::Bark(_, Bark::Curious | Bark::Investigate)), "{c:?}");
            moved += matches!(c, Cue::Door(..)) as u32;
        }
    }
    assert!(moved > 20, "hardly anybody went through a door, so this proves nothing: {moved}");
    let mut g = Game::new();
    g.menu = false;
    // The first unlocked door with room to stand beside it.
    let beside = |d: &Door| {
        let across = if d.shut.h.0 < d.shut.h.2 { X } else { Z };
        [1., -1.].map(|side| d.shut.p - Y * d.shut.h.1 + across * (2.2 * side)).into_iter().find(|p| {
            level().nav.nearest(*p).is_some_and(|n| (level().nav.nodes[n] - *p).len() < 0.5)
        })
    };
    let (i, spot) = g.doors.iter().enumerate().filter(|(_, d)| d.lock == Lock::Free).find_map(|(i, d)| Some((i, beside(d)?))).unwrap();
    let who = g.guards.iter().position(|q| q.role == Role::Guard).unwrap();
    g.guards[who].b = body(spot);
    g.guards[who].path.clear();
    // The player is far away: this is about the ears. The leaf muffles its own opening, and
    // four seconds later it falls shut.
    g.push_door(i);
    let mut heard = false;
    for _ in 0..60 {
        run(&mut g, 0.1);
        heard |= g.guards[who].mind == Mind::Suspicious;
    }
    assert!(heard);
}
/// A shot in the market: everybody is startled first, and then they start to run one after the
/// other. All at once would look like a machine, and cost a hitch in the picture.
#[test]
fn a_crowd_does_not_start_running_in_the_same_instant() {
    let mut g = Game::new();
    g.menu = false;
    g.toggle_god();
    g.b = body(V(26., 0.02, 6.));
    run(&mut g, 0.5);
    g.noise.push((g.b.p + Y, 40.));
    let on_the_run = |g: &Game| g.guards.iter().filter(|q| q.mind == Mind::Flee && !q.path.is_empty()).count();
    let (mut most, mut before) = (0, 0);
    for _ in 0..50 {
        g.tick(1. / 120., &[0; 512]);
        let now = on_the_run(&g);
        most = most.max(now.saturating_sub(before));
        before = now;
    }
    assert!(before > 25 && most < 8, "{before} are running, {most} of them started at once");
}

/// This way, twenty metres up, leads close along a corner. Whoever sets off slowly must not set
/// off again in every step in which the shoulder touches it: that held a guard up for a second.
#[test]
fn a_guard_who_rubs_along_a_corner_is_not_held_up_by_it() {
    let mut g = Game::new();
    g.menu = false;
    let i = (0..g.guards.len()).find(|&i| g.guards[i].role == Role::Guard).unwrap();
    let goal = V(5.8, 20., -15.4);
    g.guards[i].b = body(V(-2.5, 20.02, -12.));
    let b = &mut g.guards[i];
    (b.mind, b.known, b.focus, b.since) = (Mind::Investigate, goal, goal, 0.);
    let mut t = 0.;
    while (g.guards[i].b.p - goal).flat().len() > 1.6 && t < 12. {
        (g.b.p, g.b.v, g.b.ground, g.hp) = (V(0., 60., 60.), O, true, 100.);
        g.tick(1. / 120., &[0; 512]);
        t += 1. / 120.;
    }
    assert!(t < 5.9, "{t} s for nine metres");
}

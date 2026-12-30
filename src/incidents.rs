//! Chains of events, checked without a window: a power cut and everything it
//! causes, people noticing that something is wrong, and the long way to end the
//! mission. tests.rs covers the single parts.
use super::tests::{arena, run};
use super::*;
use crate::world::Use;

/// The whole district at work, with an invisible player in a corner.
fn district() -> Game {
    let mut g = Game::new();
    g.menu = false;
    g.no_radio();
    g.b.p = V(-24., 0., 20.);
    g
}
/// Let time pass without the player being noticed or hurt.
fn wait(g: &mut Game, seconds: f32, mut done: impl FnMut(&Game) -> bool) -> bool {
    for _ in 0..(seconds * 4.) as usize {
        g.cloak = 9.;
        g.hp = 100.;
        run(g, 0.25);
        if done(g) {
            return true;
        }
    }
    false
}

// --- fighting ----------------------------------------------------------------

#[test]
fn a_parried_blow_leaves_the_attacker_open() {
    let mut g = arena();
    g.b.p = V(0., 0., 1.6);
    // Looking at the guard, who stands to the north.
    (g.yaw, g.pitch) = (0., 0.);
    g.guard_up(true);
    g.enemy_blow(1, 30., true);
    assert_eq!(g.hp, 100.);
    assert!(g.guards[1].stun > 1.);
    // Too late: only blocked, which takes the edge off.
    g.parry = 0.;
    g.guards[1].stun = 0.;
    g.enemy_blow(1, 30., false);
    assert!(g.hp < 100. && g.hp > 85., "{}", g.hp);
    assert_eq!(g.guards[1].stun, 0.);
    // From behind nothing helps.
    let before = g.hp;
    g.yaw = std::f32::consts::PI;
    g.guard_up(false);
    g.guard_up(true);
    g.enemy_blow(1, 30., false);
    assert_eq!(g.hp, before - 30.);
}
#[test]
fn a_parried_bolt_flies_back_to_its_sender() {
    let mut g = arena();
    g.b.p = V(0., 0., 9.);
    (g.yaw, g.pitch) = (0., 0.);
    let health = g.guards[1].hp;
    let from = g.guards[1].head();
    let to = g.eye() - Y * 0.2;
    g.bolts.push(Bolt { p: from, v: (to - from).unit() * 34., life: 1.6, damage: 20., friendly: false, owner: 1 });
    let scene = g.scene();
    for _ in 0..120 {
        g.parry = 0.2;
        g.projectiles(1. / 120., &scene);
    }
    assert_eq!(g.hp, 100.);
    assert!(g.guards[1].hp < health, "the bolt missed its sender");
}

// --- electricity ---------------------------------------------------------------

/// One lever, five consequences, none of them scripted for this lever.
#[test]
fn without_the_generator_the_tower_goes_blind_dark_and_open() {
    let mut g = district();
    let inside = V(0., 1.9, -40.);
    let scene = g.scene();
    let bright = g.lamplight(inside, &scene);
    let locked: Vec<usize> = (0..g.doors.len()).filter(|&i| g.doors[i].lock == Lock::Staff).collect();
    assert!(locked.len() > 3);
    g.push_door(locked[0]);
    assert_eq!(g.doors[locked[0]].hold, 0., "opened without a card");
    g.generator = false;
    assert!(g.lamplight(inside, &scene) < bright * 0.5);
    for i in 0..g.cams.len() {
        assert!(!g.cam_live(i) || matches!(g.cams[i].circuit, Circuit::Street | Circuit::Homes));
    }
    for i in locked {
        g.push_door(i);
        assert!(g.doors[i].hold > 0., "door {i} stayed shut");
    }
    // The lift stops between storeys, with whoever is in it.
    let lift = g.lifts.iter().position(|l| !l.auto).unwrap();
    g.lifts[lift].goal = 2;
    let height = g.w[g.lifts[lift].block].p.1;
    run(&mut g, 1.);
    assert_eq!(g.w[g.lifts[lift].block].p.1, height);
    g.generator = true;
    run(&mut g, 1.);
    assert!(g.w[g.lifts[lift].block].p.1 > height + 1.);
}
#[test]
fn somebody_comes_to_repair_a_breaker() {
    let mut g = district();
    let d = level().devices.iter().find(|d| d.kind == Gadget::Breaker && d.circuit == Circuit::Lobby).unwrap();
    g.switch(Circuit::Lobby, false, d.p);
    assert!(!g.live(Circuit::Lobby));
    // Not at once: that would look like magic.
    assert!(!wait(&mut g, 5., |g| g.live(Circuit::Lobby)));
    let mut sent = false;
    let fixed = wait(&mut g, 120., |g| {
        sent |= g.guards.iter().any(|p| p.task == Some(Circuit::Lobby));
        g.live(Circuit::Lobby)
    });
    assert!(sent && fixed, "sent {sent}, fixed {fixed}");
}

// --- people miss each other ------------------------------------------------------

#[test]
fn a_missing_guard_is_missed() {
    let mut g = district();
    // One of the two at the front door, hidden where nobody walks.
    let who = g.guards.iter().position(|p| (p.home - V(-2.6, 0., -32.6)).len() < 0.5).unwrap();
    let post = g.guards[who].home;
    g.guards[who].sleep = true;
    g.guards[who].b.p = V(-20., 0., 23.);
    let came = wait(&mut g, 120., |g| {
        g.guards[who].missed && g.guards.iter().any(|p| p.up() && p.mind == Mind::Investigate && (p.known - post).len() < 0.5)
    });
    assert!(came, "nobody asked where he was");
}

// --- the long way ----------------------------------------------------------------

/// Evidence, broadcast, sleep, link cut, out. Nobody dies.
#[test]
fn the_mission_can_end_without_a_death() {
    let mut g = district();
    let core = level().devices.iter().position(|d| d.kind == Gadget::Broadcast).unwrap();
    let at = level().devices[core].p;
    let stand = |g: &mut Game, p: V, look: V| {
        g.b = body(p);
        g.b.ground = true;
        let v = (look - g.eye()).unit();
        (g.yaw, g.pitch) = (v.0.atan2(-v.2), v.1.asin());
    };
    // Without proof the core refuses.
    stand(&mut g, V(at.0 - 1.2, 15., at.2), at);
    assert_eq!(g.target_use(), Some(Use::Device(core)));
    g.interact();
    assert!(!g.exposed && g.msg.contains("LEDGER"), "{}", g.msg);
    // All three pieces really lie somewhere.
    for id in 0..3 {
        let i = g.loot.iter().position(|l| l.item == Item::Evidence && l.id == id).expect("no such evidence");
        let p = g.loot[i].p;
        stand(&mut g, p - Y * 0.8 + X * 0.9, p);
        assert_eq!(g.target_use(), Some(Use::Take(i)));
        g.interact();
    }
    assert_eq!(g.evidence, [true; 3]);
    // Voss cannot be cut off while the district still trusts him.
    g.subdue(0);
    let voss = g.guards[0].b.p;
    stand(&mut g, voss + X * 1.2, voss + Y * 0.3);
    assert_eq!(g.target_use(), Some(Use::Lift(0)));
    stand(&mut g, V(at.0 - 1.2, 15., at.2), at);
    g.interact();
    assert!(g.exposed && g.located);
    assert!(g.guards.iter().filter(|p| matches!(p.role, Role::Warden | Role::Protector)).all(|p| p.mind == Mind::Cower), "loyal to the end");
    stand(&mut g, voss + X * 1.2, voss + Y * 0.3);
    assert_eq!(g.target_use(), Some(Use::Sever));
    g.interact();
    assert_eq!(g.fate, Fate::Severed);
    stand(&mut g, EXIT + X, EXIT + Z * 3.);
    assert_eq!(g.target_use(), Some(Use::Extract));
    g.interact();
    assert!(g.won);
    assert_eq!((g.tally.kills, g.verdict()), (0, "NULL REFERENCE"));
}
/// The glass over the atrium carries a man only as long as it is whole.
#[test]
fn breaking_the_glass_floor_drops_whoever_stands_on_it() {
    let mut g = district();
    // Above the open atrium, and right above the column of light in its middle.
    for spot in [V(3., 25., -48.), V(0., 25., -52.)] {
        let mut guard = g.guards.iter().find(|p| p.role == Role::Guard).unwrap().clone();
        guard.b = body(spot);
        guard.home = spot;
        let who = g.guards.len();
        g.guards.push(guard);
        run(&mut g, 0.3);
        assert!((g.guards[who].b.p.1 - 25.).abs() < 0.1, "{:?}", g.guards[who].b.p);
        g.shatter_near(spot, 1., 5.);
        run(&mut g, 5.);
        assert!(g.guards[who].b.p.1 < 18. && g.guards[who].hp <= 0, "still at {:?}", g.guards[who].b.p);
    }
}

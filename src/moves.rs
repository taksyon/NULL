//! Tests of crouching, sliding and the second jump in midair, played with the
//! real keys of a new game: every press goes through keys.rs like in the window.
use super::*;
use crate::keys::Keys;
use crate::tests::arena;

const W: usize = 26;
const SPACE: usize = 44;
const SHIFT: usize = 225;
const CTRL: usize = 224;
const C: usize = 6;

/// A player with ten fingers on an empty plain.
struct Hands {
    g: Game,
    keys: Keys,
    down: [u8; 512],
}
impl Hands {
    fn new() -> Self {
        let mut g = arena();
        g.guards.truncate(1);
        g.b = body(V(0., 0., 30.));
        g.b.ground = true;
        (g.yaw, g.pitch) = (0., 0.);
        Self { g, keys: Keys::default(), down: [0; 512] }
    }
    fn press(&mut self, key: usize) {
        self.down[key] = 1;
        self.g.key(self.keys.heard(key as i32, &self.g));
    }
    fn release(&mut self, key: usize) {
        self.down[key] = 0;
    }
    fn tap(&mut self, key: usize) {
        self.press(key);
        self.wait(0.05);
        self.release(key);
    }
    /// Let time pass. Returns the greatest height of the feet meanwhile.
    fn wait(&mut self, seconds: f32) -> f32 {
        let held = self.keys.held(&self.down, 0);
        let mut top = self.g.b.p.1;
        for _ in 0..(seconds * 120.).round() as usize {
            self.g.tick(1. / 120., &held);
            top = top.max(self.g.b.p.1);
        }
        top
    }
    fn boosts(&self) -> usize {
        self.g.sounds.iter().filter(|c| matches!(c, Cue::Boost)).count()
    }
    fn roof(&mut self) {
        // 1.2 m of room, for as far as anybody crawls here.
        self.g.w.push(Block::new(V(0., 2.2, 20.), V(3., 1., 6.)));
    }
}

#[test]
fn one_key_crouches_until_pressed_again_the_other_while_held() {
    let mut h = Hands::new();
    h.tap(C);
    h.wait(0.5);
    assert!(h.g.crouch && h.g.stance() == LOW);
    h.tap(C);
    h.wait(0.1);
    assert!(!h.g.crouch);
    h.press(CTRL);
    h.wait(0.1);
    assert!(h.g.crouch);
    h.release(CTRL);
    h.wait(0.1);
    assert!(!h.g.crouch);
    // Both at once: C decides what is left when Ctrl comes up.
    h.press(CTRL);
    h.tap(C);
    h.release(CTRL);
    h.wait(0.1);
    assert!(h.g.crouch);
    h.press(CTRL);
    h.tap(C);
    h.wait(0.1);
    assert!(h.g.crouch);
    h.release(CTRL);
    h.wait(0.1);
    assert!(!h.g.crouch);
}
#[test]
fn running_and_jumping_stand_up() {
    let mut h = Hands::new();
    h.tap(C);
    h.press(W);
    h.wait(0.3);
    assert!(h.g.crouch);
    h.press(SHIFT);
    h.wait(0.3);
    assert!(!h.g.crouch && h.g.b.v.flat().len() > 7.);
    h.release(SHIFT);
    h.release(W);
    h.wait(0.3);
    h.tap(C);
    h.wait(0.2);
    assert!(h.g.crouch);
    let top = h.g.b.p.1;
    h.press(SPACE);
    h.release(SPACE);
    assert!(h.wait(0.5) > top + 1.2);
    h.wait(0.6);
    assert!(!h.g.crouch && h.g.b.ground);
}
#[test]
fn a_slide_ends_on_the_run_or_in_a_crouch() {
    for stay in [false, true] {
        let mut h = Hands::new();
        h.press(W);
        h.press(SHIFT);
        h.wait(0.6);
        h.tap(C);
        assert!(h.g.slide > 0. && h.g.crouch);
        if stay {
            h.release(SHIFT);
        }
        h.wait(1.2);
        assert!(h.g.slide <= 0.);
        assert_eq!(h.g.crouch, stay);
        // Nothing hangs: one more press turns it around, or slides again.
        h.tap(C);
        h.wait(0.1);
        assert_eq!(h.g.crouch, !stay);
    }
}
#[test]
fn nobody_stands_up_into_a_ceiling() {
    let mut h = Hands::new();
    h.roof();
    h.tap(C);
    h.press(W);
    while h.g.b.p.2 > 24. {
        h.wait(0.1);
    }
    // Neither the key nor a run nor a jump lifts the head through the ceiling.
    h.tap(C);
    h.wait(0.2);
    assert!(h.g.crouch);
    h.tap(C);
    h.press(SHIFT);
    h.wait(0.2);
    assert!(h.g.crouch);
    h.tap(SPACE);
    // Out on the far side the run begins, because SPRINT is still down.
    for _ in 0..80 {
        h.wait(0.1);
        assert!(!h.g.w.iter().any(|b| b.overlaps(bounds(h.g.b.p, h.g.stance()))));
    }
    assert!(h.g.b.p.2 < 13. && !h.g.crouch);
}
#[test]
fn a_crouch_outlasts_a_camera_but_not_a_new_game() {
    let mut h = Hands::new();
    h.g.cams = level().cams.clone();
    h.g.power = vec![true; Circuit::ALL.len()];
    h.tap(C);
    h.g.cams[0].mine = 60.;
    h.g.remote = Some(0);
    h.wait(0.2);
    assert!(h.g.remote.is_some() && h.g.crouch);
    // Space leaves the feed. The same press does not jump.
    h.press(SPACE);
    h.wait(0.3);
    assert!(h.g.remote.is_none() && h.g.crouch && h.g.b.ground);
    h.release(SPACE);
    // A menu in between changes nothing either.
    h.press(41);
    h.press(41);
    h.wait(0.1);
    assert!(h.g.crouch);
    h.g.hp = 0.;
    h.press(21);
    assert!(!h.g.crouch && !h.g.sneak && !h.g.menu);
}

/// The height of one jump: tapped, held, or with a second tap after some time.
fn height(owned: bool, held: bool, again: Option<f32>) -> (f32, usize) {
    let mut h = Hands::new();
    h.g.owned[Upgrade::AirStep as usize] = owned;
    h.press(SPACE);
    let mut top = h.wait(0.05);
    if !held {
        h.release(SPACE);
    }
    if let Some(t) = again {
        top = top.max(h.wait(t));
        h.press(SPACE);
        top = top.max(h.wait(0.05));
        h.release(SPACE);
    }
    top = top.max(h.wait(if held { 0.75 } else { 1.3 }));
    (top, h.boosts())
}
#[test]
fn air_step_makes_jumps_higher_once() {
    let (plain, none) = height(true, false, None);
    assert!((1.25..1.45).contains(&plain) && none == 0);
    // Without the upgrade nothing changes.
    assert_eq!(height(false, true, None), (plain, 0));
    assert_eq!(height(false, false, Some(0.2)), (plain, 0));
    // Holding does it at the top. Tapping again does it at once, and on the way up
    // it reaches the same height.
    for (top, n) in [height(true, true, None), height(true, false, Some(0.1)), height(true, false, Some(0.25))] {
        assert!((1.6..1.8).contains(&(top / plain)) && n == 1, "{top} of {plain}, {n}");
    }
    // Only one until the ground.
    let mut h = Hands::new();
    h.g.owned[Upgrade::AirStep as usize] = true;
    h.tap(SPACE);
    for _ in 0..4 {
        h.wait(0.05);
        h.tap(SPACE);
    }
    assert_eq!(h.boosts(), 1);
    while !h.g.b.ground {
        h.wait(0.02);
    }
    h.wait(0.2);
    h.tap(SPACE);
    h.wait(0.1);
    h.tap(SPACE);
    assert_eq!(h.boosts(), 2);
}
/// A wall whose top is this high. Returns where the climb ended and how many
/// second jumps it took.
fn climb(top: f32, start: f32) -> (f32, usize) {
    let mut h = Hands::new();
    h.g.owned[Upgrade::AirStep as usize] = true;
    h.g.w.push(Block::new(V(0., top * 0.5, 20.), V(4., top * 0.5, 4.)));
    h.g.b.p.2 = 24.32 + start;
    h.press(W);
    h.press(SPACE);
    for _ in 0..150 {
        h.wait(1. / 60.);
        // Let go once the hands have it, or the next jump follows on top.
        if h.g.mantle.is_some() {
            h.release(SPACE);
            h.release(W);
        }
    }
    ((h.g.b.p.1 * 100.).round() / 100., h.boosts())
}
#[test]
fn ledges_in_reach_are_climbed_without_the_second_jump() {
    for start in [0.1, 0.5, 1., 1.5] {
        for top in [2., 2.6, 3.] {
            assert_eq!(climb(top, start), (top, 0), "{top} from {start}");
        }
        // Too high for one jump, but not for two.
        assert_eq!(climb(3.8, start), (3.8, 1), "from {start}");
    }
    // And five metres are still too many. The player keeps hopping below.
    assert!(climb(5., 0.5).0 < 2.5);
}
#[test]
fn a_long_fall_is_only_slowed_down() {
    let mut h = Hands::new();
    h.g.owned[Upgrade::AirStep as usize] = true;
    h.g.b = Body { p: V(0., 60., 30.), v: Y * -30., ground: false };
    h.wait(0.1);
    h.press(SPACE);
    h.wait(1. / 120.);
    assert_eq!(h.boosts(), 1);
    assert!(h.g.b.v.1 < -14., "{:?}", h.g.b.v);
}
#[test]
fn upgrades_can_be_reached_with_keys_and_mouse() {
    let mut g = arena();
    let n = UPGRADES.len();
    g.shop = true;
    // Sideways and back again, also from a last line without a neighbour.
    for i in 0..n {
        g.cursor = i;
        g.browse(79);
        assert!(g.cursor < n && (g.cursor != i || n == 1));
        g.browse(80);
        assert!(g.cursor < n);
    }
    assert_eq!(UPGRADES[Upgrade::AirStep as usize].name, "AIR STEP");
    g.credits = 50;
    g.buy(Upgrade::AirStep as usize);
    assert!(g.has(Upgrade::AirStep) && g.credits == 0);
}
/// Pressed just past an edge, one press is one jump. The second is still there.
#[test]
fn a_late_jump_from_an_edge_does_not_use_up_the_second_one() {
    let mut h = Hands::new();
    h.g.owned[Upgrade::AirStep as usize] = true;
    h.g.b = Body { p: V(0., 20., 30.), v: O, ground: false };
    h.g.jump_grace = 0.05;
    h.tap(SPACE);
    assert_eq!(h.boosts(), 0);
    assert!(h.g.b.v.1 > 6. && h.g.b.v.1 < 7.8);
    h.wait(0.1);
    h.tap(SPACE);
    assert_eq!(h.boosts(), 1);
}
/// The same when pushing off from a ladder or a pipe.
#[test]
fn pushing_off_from_a_pipe_does_not_use_up_the_second_jump() {
    let mut h = Hands::new();
    h.g.w = level().w.clone();
    h.g.owned[Upgrade::AirStep as usize] = true;
    let r = &pipes::ROUTES[0];
    h.g.b = Body { p: r.hang(r.foot.1 + 2.), v: O, ground: false };
    h.g.yaw = (-r.out.0).atan2(r.out.2);
    h.press(W);
    h.wait(0.2);
    assert!(h.g.holding());
    // Look away from the wall and jump.
    h.release(W);
    h.g.yaw += std::f32::consts::PI;
    h.tap(SPACE);
    assert!(!h.g.holding());
    assert_eq!(h.boosts(), 0);
    h.tap(SPACE);
    assert_eq!(h.boosts(), 1);
}

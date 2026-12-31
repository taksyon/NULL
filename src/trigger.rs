//! The trigger of the launcher is a fist: the arm is thrust at the target, and the round
//! leaves at the moment the hand closes.
//!
//! So there are a few hundredths of a second between the key and the shot. They are part of
//! the rules and not only of the picture: whoever turns meanwhile hits what is under the
//! crosshair at the end, because that is where the arm points by then. While the arm is
//! still out from the last shot the hand only has to open and close, which is quicker, and
//! behind the lens in the mask (optic.rs) the arm is up already.
//!
//! What the round does is `attack` in combat.rs. What the arm looks like is arm_left.rs.
use super::*;

/// Seconds from the key to the shot: with the arm at rest, and with the arm still out.
pub const REACH: f32 = 8. / 120.;
pub const AGAIN: f32 = 5. / 120.;
/// The blade is in the other hand. It only waits until the shot has gone through the body.
pub const KICK: f32 = 0.18;
/// So long after a shot the arm is still out.
const STAYS: f32 = 0.75;
/// Something that happened long ago.
const PAST: f32 = 99.;

data! {
    #[derive(Debug)]
    struct Trigger {
        /// Seconds until the fist is closed, if it is about to.
        left: Option<f32>,
        /// Seconds since the arm was last held out.
        out: f32,
    }
}
impl Default for Trigger {
    fn default() -> Self {
        Self { left: None, out: PAST }
    }
}
impl Trigger {
    /// Between the key and the shot.
    pub fn pulled(&self) -> bool {
        self.left.is_some()
    }
    /// The arm is needed for something else, and the next shot has to raise it again.
    pub fn lowers(&mut self) {
        self.out = PAST;
    }
}

impl Game {
    /// How long the hand would need from now until it is closed.
    pub fn reach_time(&self) -> f32 {
        if self.optic > 0.5 {
            0.
        } else if self.trigger.out < STAYS && !self.block {
            AGAIN
        } else {
            REACH
        }
    }
    /// The key for FIRE goes down.
    pub fn fire(&mut self) {
        // Something in the hands is thrown, a line is called back, and the ARC looks at the
        // key by itself. None of that needs a fist.
        if self.held.is_some() || self.carry.is_some() || self.grapple.out() || self.round == ARC || self.arm_is_taken() {
            return self.attack(false);
        }
        let need = self.reach_time();
        // The key for BLADE came first, and that cut has not even begun.
        if self.poise.cuts.asked && self.blade_waits() > 0. {
            return;
        }
        // A press during the last moments of the pause between two shots is early enough: the
        // hand closes when the next round is in place, and not a moment later.
        if self.trigger.pulled() || self.cool > need + 0.001 || self.hurry() || self.intent() {
            return;
        }
        self.poise.raises(REACH - need);
        self.trigger = Trigger { left: Some(need.max(self.cool)), out: 0. };
        // Behind the lens the hand is closed already.
        if need > 0. {
            self.sounds.push(Cue::Fist);
        }
        self.close_fist(0.);
    }
    /// Seconds until the blade may be swung.
    pub fn blade_waits(&self) -> f32 {
        if self.trigger.out < STAYS { self.cool.min(KICK - self.trigger.out).max(0.) } else { self.cool }
    }
    /// A shot is on its way, or has only just left. Whoever presses BLADE now
    /// means "and then the blade": that cut follows as soon as it may ([`KICK`]), and is
    /// forgotten when the hands are given something else to do meanwhile.
    pub fn after_the_shot(&self) -> bool {
        self.trigger.pulled() || self.trigger.out < STAYS && self.blade_waits() > 0.
    }
    /// Both arms, or the whole body, belong to something else.
    fn arm_is_taken(&self) -> bool {
        self.grab.is_some() || self.pounce.is_some() || self.haul.is_some() || self.remote.is_some() || self.staged() || self.slays() || self.at_play()
    }
    /// One step of the player's own time.
    pub fn close_fist(&mut self, dt: f32) {
        self.trigger.out = (self.trigger.out + dt).min(PAST);
        let Some(left) = self.trigger.left else { return };
        if self.arm_is_taken() || self.held.is_some() || self.carry.is_some() || self.grapple.out() || self.hp <= 0. {
            self.trigger.left = None;
            return;
        }
        let left = left - dt;
        self.trigger.left = Some(left);
        // A hair of room for the sums of many small steps.
        if left < 0.0005 && self.cool < 0.0005 {
            self.discharge();
        }
    }
    /// The fist is closed.
    fn discharge(&mut self) {
        self.trigger = Trigger { left: None, out: 0. };
        self.cool = 0.;
        self.attack(false);
    }
    /// Another round is about to be chosen. The one the key was pressed for leaves first.
    pub fn hurry_shot(&mut self) {
        if self.trigger.pulled() {
            self.discharge();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::arena;
    const DT: f32 = 1. / 120.;
    const LAG: usize = 8;

    fn steps(g: &mut Game, n: usize) {
        (0..n).for_each(|_| g.tick(DT, &[0; 512]));
    }
    /// Steps from the key to the shot.
    fn lag(g: &mut Game) -> usize {
        let (round, n) = (g.round, g.ammo[g.round]);
        g.fire();
        let mut count = 0;
        while g.ammo[round] == n {
            steps(g, 1);
            count += 1;
            assert!(count < 60, "it never leaves");
        }
        count
    }
    fn ready() -> Game {
        let mut g = arena();
        g.toggle_unseen();
        g.guards[1].b.p = V(0., 0., -10.);
        steps(&mut g, 20);
        g
    }

    #[test]
    fn the_round_leaves_when_the_fist_closes_and_sooner_while_the_arm_is_still_out() {
        let mut g = ready();
        assert_eq!(lag(&mut g), LAG);
        // At any time before the pause is over the key does nothing.
        steps(&mut g, 30);
        g.fire();
        assert!(!g.trigger.pulled());
        steps(&mut g, 40);
        assert_eq!(lag(&mut g), 5);
        // Once the arm is down it has to come up again.
        steps(&mut g, 120);
        assert_eq!(lag(&mut g), LAG);
    }

    #[test]
    fn every_kind_of_round_waits_for_the_fist() {
        for round in (0..AMMO.len()).filter(|r| *r != ARC) {
            let mut g = ready();
            g.round = round;
            g.ammo[round] = 3;
            assert_eq!(lag(&mut g), LAG, "{}", AMMO[round]);
        }
        let mut g = ready();
        g.round = ARC;
        let mut keys = [0; 512];
        keys[keys::FIRE as usize] = 1;
        g.fire();
        let count = (1..60).find(|_| { g.tick(DT, &keys); g.arc.lit }).unwrap();
        assert!((LAG - 1..=LAG + 1).contains(&count), "{count}");
    }

    #[test]
    fn an_empty_launcher_clicks_when_the_fist_closes_and_nothing_flashes() {
        let mut g = ready();
        g.ammo[0] = 0;
        g.fire();
        steps(&mut g, LAG - 1);
        assert!(g.poise.click > 1.);
        steps(&mut g, 1);
        assert!(g.poise.click < 0.02 && g.poise.dud && g.poise.fired > 1. && g.ammo[0] == 0);
    }

    #[test]
    fn a_round_goes_where_the_crosshair_is_at_the_moment_it_leaves() {
        let mut g = ready();
        let hp = g.guards[1].hp;
        g.yaw = 0.5;
        g.fire();
        steps(&mut g, LAG - 1);
        let to = (g.guards[1].b.p + Y * 1.1 - g.eye()).unit();
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
        steps(&mut g, 1);
        assert!(g.guards[1].hp < hp);
    }

    #[test]
    fn death_a_menu_a_document_and_a_scene_forget_the_shot() {
        let ends: [(&str, fn(&mut Game)); 5] = [
            ("death", |g| g.wounded(999., None)),
            ("menu", |g| { g.key(41); g.key(41) }),
            ("shop", |g| { g.key(43); g.key(43) }),
            ("hold", |g| g.grab = Some((1, 1.5))),
            ("camera", |g| g.remote = Some(0)),
        ];
        for (name, end) in ends {
            let mut g = ready();
            let n = g.ammo[0];
            if name == "camera" {
                g.cams = Game::new().cams;
            }
            g.fire();
            steps(&mut g, 3);
            assert!(g.trigger.pulled());
            end(&mut g);
            g.hp = g.hp.max(if name == "death" { 0. } else { 1. });
            steps(&mut g, 1);
            if name == "camera" { g.remote = None }
            steps(&mut g, 30);
            assert!(!g.trigger.pulled() && g.ammo[0] == n, "{name}");
        }
    }

    #[test]
    fn another_round_chosen_in_the_middle_of_a_shot_does_not_change_or_lose_it() {
        let mut g = ready();
        let n = g.ammo[0];
        g.fire();
        steps(&mut g, 3);
        g.cycle(1);
        assert!(g.ammo[0] == n - 1 && g.round == 1 && g.ammo[1] == 6);
        steps(&mut g, 60);
        assert_eq!(g.ammo[1], 6);
    }

    #[test]
    fn a_cut_right_after_the_key_waits_for_the_shot_and_a_shot_never_leaves_in_the_middle_of_a_cut() {
        let mut g = ready();
        let n = g.ammo[0];
        g.fire();
        steps(&mut g, 2);
        g.key(9);
        assert!(g.slash == 0.);
        steps(&mut g, LAG);
        assert!(g.ammo[0] == n - 1 && g.slash == 0.);
        // It is not forgotten: the cut follows when the arm has taken the kick of the shot.
        let pause = (1..120).find(|_| { steps(&mut g, 1); g.slash > 0. });
        assert!(pause.is_some_and(|n| (18..=24).contains(&n)), "{pause:?}");
        steps(&mut g, 120);
        g.key(9);
        steps(&mut g, 10);
        g.fire();
        steps(&mut g, 60);
        assert!(g.slash == 0. && g.ammo[0] == n - 1);
    }

    #[test]
    fn a_cut_that_waits_for_the_pause_after_a_shot_is_forgotten_when_the_hands_get_something_else_to_do() {
        let ends: [(&str, fn(&mut Game)); 5] = [
            ("nothing", |_| {}),
            ("block", |g| g.guard_up(true)),
            ("menu", |g| { g.key(41); g.key(41) }),
            ("subdue", |g| g.key(10)),
            ("use", |g| g.key(8)),
        ];
        for (name, end) in ends {
            let mut g = ready();
            g.fire();
            steps(&mut g, 20);
            g.key(9);
            steps(&mut g, 5);
            end(&mut g);
            let cut = (0..120).any(|_| { steps(&mut g, 1); g.slash > 0. });
            assert_eq!(cut, name == "nothing", "{name}");
        }
        // And whoever presses FIRE after it gets the cut first, not another shot.
        let mut g = ready();
        let n = g.ammo[0];
        g.fire();
        steps(&mut g, 15);
        g.key(9);
        steps(&mut g, 5);
        g.fire();
        steps(&mut g, 20);
        assert!(g.slash > 0. && g.ammo[0] == n - 1);
    }

    #[test]
    fn a_game_saved_with_the_fist_half_closed_goes_on_and_fires() {
        let mut g = Game::new();
        g.menu = false;
        steps(&mut g, 20);
        let n = g.ammo[0];
        g.fire();
        steps(&mut g, 4);
        g.sounds.clear();
        let mut other: Game = store::decode(&store::encode(&g)).unwrap();
        steps(&mut other, LAG - 4);
        assert_eq!(other.ammo[0], n - 1);
    }

    #[test]
    fn slow_motion_and_the_frame_rate_do_not_change_the_step_in_which_it_leaves() {
        let mut g = ready();
        g.slow = 5.;
        assert_eq!(lag(&mut g), LAG);
    }
}

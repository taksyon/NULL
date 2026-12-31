//! Help for new players, by situation: one quiet line the first time a power or a tool would be useful.
//!
//! Five powers, ten rounds and thirty keys are too much for one card at the start. So each of
//! these lines waits for its moment: the first armed guard ahead, the first locked door, the first camera, the first guard
//! seen from behind, the first wall that is too high, the first body in the open. Each one comes
//! once in a mission, never while anybody is alarmed, never while the display says something
//! else, and never two in a quarter of a minute. The option HINTS switches the writing off
//! (hud.rs draws it, smaller and paler than a message). The rules here do not know about the
//! option, so a game plays the same with and without.
use super::*;

/// Seconds a line stays, and the least time between two of them.
const STAYS: f32 = 7.;
const APART: f32 = 15.;
/// The first one may come this early in a mission: the first camera looks at the street a few steps
/// from where everybody starts, and its alarm should not be the first thing a new player learns.
const FIRST: f32 = 6.;
/// What is said. `[NAME]` becomes the player's own key.
pub const TIPS: [&str; 6] = [
    "STAFF DOOR   /   [GHOSTWIRE] OPENS IT WITHOUT A CARD",
    "CAMERA AHEAD   /   STAY OUT OF ITS VIEW, OR LOOK AT IT AND PRESS [GHOSTWIRE]",
    "BEHIND SOMEBODY   /   [SUBDUE] PUTS TO SLEEP, [BLADE] KILLS",
    "TOO HIGH TO CLIMB   /   HOLD [AIM GLITCH], LOOK AT THE EDGE, LET GO",
    "A BODY IN THE OPEN GETS FOUND   /   [USE] LIFTS IT, [FIRE] THROWS IT",
    "ARMED GUARD AHEAD   /   HE SHOOTS STRANGERS. [CROUCH] AND GO ROUND, OR COME FROM BEHIND",
];
const DOOR: usize = 0;
const CAMERA: usize = 1;
const BEHIND: usize = 2;
const LEDGE: usize = 3;
const BODY: usize = 4;
const GUARD: usize = 5;
/// From how far away an armed guard is pointed out, in metres. Far enough to turn round in time.
const AHEAD: f32 = 24.;

data! {
    #[derive(Default)]
    struct Tips {
        /// Which lines have been shown, one bit each.
        seen: u32,
        /// The line on the display, and seconds it still stays.
        now: usize,
        left: f32,
        /// Seconds since the last one ended.
        quiet: f32,
        /// Seconds the player has stood in front of a wall that is too high.
        wall: f32,
    }
}

impl Tips {
    /// What the display should say now, if anything.
    pub fn line(&self) -> Option<&'static str> {
        (self.left > 0.).then(|| TIPS[self.now])
    }
}

impl Game {
    /// Is anybody after the player, or about to be? Then nobody reads.
    fn pressed_hard(&self) -> bool {
        self.alarm > 0.
            || self.guards.iter().any(|g| {
                g.up() && g.hostile() && g.turned <= 0. && (g.b.p - self.b.p).len() < 40. && (g.alert > 0.3 || !matches!(g.mind, Mind::Routine | Mind::Errand))
            })
    }
    /// Once per step.
    pub fn tips(&mut self, dt: f32) {
        let t = &mut self.tips;
        if t.left > 0. {
            t.left -= dt;
            t.quiet = 0.;
        } else {
            t.quiet += dt;
        }
        // Four looks a second are plenty.
        if !self.beat.is_multiple_of(30) {
            return;
        }
        if self.pressed_hard() {
            self.tips.left = 0.;
            return;
        }
        let step = dt * 30.;
        let high = self.wall_too_high();
        let t = &mut self.tips;
        t.wall = if high { t.wall + step } else { 0. };
        if t.left > 0. || t.quiet < APART && t.seen != 0 || self.timer > 0. || self.clock < FIRST || t.seen == (1 << TIPS.len()) - 1 {
            return;
        }
        if self.remote.is_some() || self.carry.is_some() || self.grab.is_some() || self.at_piano() || self.at_cabinet() {
            return;
        }
        let fresh = |n: usize| self.tips.seen & 1 << n == 0;
        let (at, eye, dir) = (self.b.p, self.eye(), self.dir());
        let what = if fresh(BEHIND) && self.holdable().is_some_and(|i| self.guards[i].hostile()) {
            BEHIND
        } else if fresh(DOOR) && !self.card && self.doors.iter().any(|d| d.lock == Lock::Staff && d.open < 0.1 && (d.shut.p - eye).len() < 3. && (d.shut.p - eye).unit().dot(dir) > 0.5) {
            DOOR
        } else if fresh(BODY) && self.guards.iter().enumerate().any(|(i, b)| !b.up() && b.hostile() && !b.machine() && !b.found && self.limp(i).is_none_or(|l| l.from.is_none()) && (b.b.p - at).len() < 3.) {
            BODY
        } else if fresh(CAMERA) && self.cams.iter().any(|c| !c.dead && c.off <= 0. && c.mine <= 0. && (c.p - eye).len() < 16. && (c.p - eye).unit().dot(dir) > 0.8 && visible(&self.w, eye, c.p - (c.p - eye).unit() * 0.4)) {
            CAMERA
        } else if fresh(GUARD) && self.guards.iter().any(|b| b.up() && b.hostile() && !b.machine() && b.turned <= 0. && (b.b.p - at).len() < AHEAD && (b.b.p - at).len() > 6. && (b.b.p + Y * 1.2 - eye).unit().dot(dir) > 0.7 && visible(&self.w, eye, b.head())) {
            GUARD
        } else if fresh(LEDGE) && self.tips.wall > 1.2 {
            LEDGE
        } else {
            return;
        };
        let t = &mut self.tips;
        t.seen |= 1 << what;
        (t.now, t.left) = (what, STAYS);
    }
    /// On the ground, face to a wall whose top is above what hands can reach and within
    /// what a Glitch can.
    fn wall_too_high(&self) -> bool {
        if !self.b.ground || self.mantle.is_some() {
            return false;
        }
        let (eye, dir) = (self.eye(), self.dir().flat().unit());
        let near = self.w.iter().filter(|b| !matches!(b.kind, Kind::Door | Kind::Glass | Kind::Lift)).min_by(|a, b| a.ray(eye, dir).total_cmp(&b.ray(eye, dir)));
        near.is_some_and(|b| {
            let top = b.p.1 + b.h.1 - self.b.p.1;
            b.ray(eye, dir) < 1.3 && top > 2.8 && top < 9.
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// A quiet plain late enough in the mission, with the player far from the sentry.
    fn quiet() -> Game {
        let mut g = arena();
        g.clock = 60.;
        // The sentry in the middle has been pointed out already.
        (g.tips.quiet, g.tips.seen) = (99., 1 << GUARD);
        g.b.p = V(0., 0., 20.);
        (g.yaw, g.pitch) = (0., 0.);
        g
    }
    fn behind(g: &mut Game) {
        g.guards[1].face = V(0., 0., -1.);
        g.b.p = V(0., 0., 1.5);
    }

    #[test]
    fn behind_a_guard_for_the_first_time_the_hold_is_explained_once() {
        let mut g = quiet();
        run(&mut g, 1.);
        assert_eq!(g.tips.line(), None);
        behind(&mut g);
        run(&mut g, 0.5);
        assert_eq!(g.tips.line(), Some(TIPS[BEHIND]));
        run(&mut g, STAYS + 0.5);
        assert_eq!(g.tips.line(), None, "it leaves by itself");
        g.tips.quiet = 99.;
        run(&mut g, 1.);
        assert_eq!(g.tips.line(), None, "and never comes back");
    }

    #[test]
    fn the_first_armed_guard_ahead_is_pointed_out_from_a_safe_distance() {
        let mut g = quiet();
        g.tips.seen = 0;
        // Too far away, then behind the player's back, then in sight.
        g.b.p = V(0., 0., 30.);
        run(&mut g, 0.5);
        assert_eq!(g.tips.line(), None);
        g.b.p = V(0., 0., 20.);
        g.yaw = std::f32::consts::PI;
        run(&mut g, 0.5);
        assert_eq!(g.tips.line(), None);
        g.yaw = 0.;
        run(&mut g, 0.5);
        assert_eq!(g.tips.line(), Some(TIPS[GUARD]));
    }

    #[test]
    fn no_help_while_somebody_is_alarmed_and_what_stands_there_goes() {
        let mut g = quiet();
        behind(&mut g);
        g.guards[1].alert = 0.6;
        g.guards[1].stun = 5.;
        run(&mut g, 0.5);
        assert_eq!((g.tips.line(), g.tips.seen), (None, 1 << GUARD));
        let mut g = quiet();
        behind(&mut g);
        run(&mut g, 0.5);
        assert!(g.tips.line().is_some());
        g.alarm = 5.;
        run(&mut g, 0.5);
        assert_eq!(g.tips.line(), None);
    }

    #[test]
    fn help_waits_while_the_display_says_something_else_and_keeps_its_distance() {
        let mut g = quiet();
        behind(&mut g);
        // A sentry turns round now and then. This one is kept from it.
        (g.cheats.unseen, g.guards[1].stun) = (true, 30.);
        g.say("SOMETHING ELSE");
        run(&mut g, 1.);
        assert_eq!(g.tips.line(), None);
        run(&mut g, 4.);
        assert_eq!(g.tips.line(), Some(TIPS[BEHIND]), "{:?} {} {:?} {:?}", g.guards[1].mind, g.guards[1].alert, g.guards[1].face, g.holdable());
        // The next one, a body at the feet, has to wait for a quarter of a minute.
        g.guards[1].sleep = true;
        g.b.p = V(0., 0., 2.);
        run(&mut g, STAYS + 3.);
        assert_eq!(g.tips.line(), None);
        run(&mut g, APART);
        assert_eq!(g.tips.line(), Some(TIPS[BODY]));
    }

    #[test]
    fn a_wall_too_high_to_climb_brings_the_glitch_to_mind() {
        let mut g = quiet();
        g.w.push(Block::new(V(0., 2.5, 18.), V(3., 2.5, 0.5)));
        g.b.p = V(0., 0., 19.3);
        run(&mut g, 3.);
        assert_eq!(g.tips.line(), Some(TIPS[LEDGE]));
        // A wall as high as a house is no ledge.
        let mut g = quiet();
        g.w.push(Block::new(V(0., 10., 18.), V(3., 10., 0.5)));
        g.b.p = V(0., 0., 19.3);
        run(&mut g, 3.);
        assert_eq!(g.tips.line(), None);
    }

    #[test]
    fn the_first_camera_and_the_first_locked_door_get_their_line_on_the_real_street() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.iter_mut().for_each(|b| b.b.p = b.b.p - Y * 300.);
        (g.clock, g.tips.quiet) = (60., 99.);
        let c = g.cams.iter().position(|c| !c.dead).unwrap();
        let p = g.cams[c].p;
        g.cams.iter_mut().for_each(|c| c.off = 1e6);
        g.cams[c].off = 0.;
        g.cheats.unseen = true;
        // Right below it, looking up at it.
        g.b.p = p - Y * 1.9 + g.cams[c].face.flat().unit() * 1.5;
        g.b.v = O;
        let to = (p - g.eye()).unit();
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
        g.tick(1. / 120., &[0; 512]);
        g.beat = 29;
        g.tick(1. / 120., &[0; 512]);
        assert_eq!(g.tips.line(), Some(TIPS[CAMERA]), "{:?} {:?}", g.dir(), to);
        (g.tips.left, g.tips.quiet) = (0., 99.);
        let d = g.doors.iter().position(|d| d.lock == Lock::Staff).unwrap();
        let (p, h) = (g.doors[d].shut.p, g.doors[d].shut.h);
        let out = if h.0 < h.2 { V(1., 0., 0.) } else { V(0., 0., 1.) };
        g.b.p = p + out * 1.5 - Y * 0.8;
        let to = (p - g.eye()).unit();
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
        g.beat = 29;
        g.tick(1. / 120., &[0; 512]);
        assert_eq!(g.tips.line(), Some(TIPS[DOOR]));
    }

    #[test]
    fn what_was_shown_is_saved() {
        let mut g = quiet();
        behind(&mut g);
        run(&mut g, 0.5);
        // As a quicksave does it: without the sounds of this moment.
        g.sounds.clear();
        let h: Game = store::decode(&store::encode(&g)).expect("the save does not load");
        assert_eq!((h.tips.seen, h.tips.line()), (1 << BEHIND | 1 << GUARD, Some(TIPS[BEHIND])));
    }
}

//! The panic button of the director: when he runs from the player, the alarm of the house goes a moment later.
//!
//! A man with a safe room has a button for it in his pocket. He needs a moment to get at it
//! while he runs, and that moment is the player's: whoever puts him to sleep or kills him
//! within it has a quiet house still. The bell of a fire drill is no flight, and while the
//! alarm is ringing anyway there is nothing to press. No state of its own: the moment is read
//! from how long he has been running, so a saved game goes on the same.
use super::*;

/// Seconds from his first step until the alarm: the start he gives, a hand into the jacket, a thumb.
pub const REACH: f32 = 3.;

impl Game {
    /// Once per step, after everybody has made up his mind.
    pub fn panic_button(&mut self, dt: f32) {
        // Some tests play in a world without people.
        let Some(v) = self.guards.first() else { return };
        let fleeing = v.boss && v.up() && v.mind == Mind::Flee && !v.drill && !v.freed && v.stun <= 0. && v.turned <= 0.;
        // The one step in which his thumb is on it.
        if fleeing && v.since >= REACH && v.since < REACH + dt.max(1e-4) && self.alarm <= 0. {
            let (at, from) = (v.focus, v.b.p);
            self.raise(at, from);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// The plain with the director on it, frightened by the player.
    fn frightened() -> Game {
        let mut g = arena();
        g.guards[1].b.p = V(30., 0., 30.);
        g.guards[0].b = body(V(0., 0., 0.));
        g.b.p = V(0., 0., 6.);
        let at = g.b.p;
        g.panic(0, at);
        assert_eq!(g.guards[0].mind, Mind::Flee);
        g
    }

    #[test]
    fn when_voss_runs_from_the_player_the_alarm_goes_three_seconds_later() {
        let mut g = frightened();
        g.cheats.unseen = true;
        run(&mut g, REACH - 0.2);
        assert_eq!((g.tally.alarms, g.heat), (0, 0), "too early");
        run(&mut g, 0.4);
        assert!(g.tally.alarms == 1 && g.heat == 1 && g.alarm > 0., "no alarm: {} {}", g.tally.alarms, g.alarm);
        // Once is enough.
        run(&mut g, 30.);
        assert_eq!(g.tally.alarms, 1);
    }

    #[test]
    fn asleep_or_dead_within_those_seconds_he_presses_nothing() {
        for kill in [false, true] {
            let mut g = frightened();
            g.cheats.unseen = true;
            run(&mut g, REACH - 0.5);
            if kill {
                g.strike(0, 99, V(0., 0., -1.), false);
            } else {
                g.subdue(0);
            }
            assert!(!g.guards[0].up());
            run(&mut g, 5.);
            assert_eq!(g.tally.alarms, 0, "killed {kill}");
        }
    }

    #[test]
    fn the_bell_of_a_drill_is_no_reason_to_press_it() {
        let mut g = frightened();
        g.cheats.unseen = true;
        g.guards[0].drill = true;
        run(&mut g, REACH + 1.);
        assert_eq!(g.tally.alarms, 0);
    }
}

//! Mercy: what it earns to put guards to sleep instead of killing them, and why that is the harder way.
//!
//! A dead guard is gone for good. A sleeping one is only gone for a while: the dose wears off after
//! `DOSE` seconds, he gets up and rings the alarm. Whoever wants him to stay down has to carry him
//! `AWAY` metres from where he fell and lay him down there, which takes time and both hands. Then
//! he is bound, and only a colleague who finds him can get him up again.
//!
//! In return, as long as nobody has died, every third guard put to sleep is paid for (`STEPS`), and
//! from the second step on the sleeper hold closes faster (`GRIP`). The first death ends all of
//! that for the rest of the mission. What was paid stays paid.
//!
//! Only the real ways into sleep (`Game::subdue`) start the clock. Voss, the Retriever, machines and
//! people who would not fight sleep as long as they like.
use super::*;

/// Seconds until somebody wakes up by himself. Long enough to pass him and to carry him off,
/// too short to clear a whole storey and come back later.
pub const DOSE: f32 = 150.;
/// So many seconds before that the player is told, once for each sleeper.
const STIRS: f32 = 20.;
/// How far from where he fell somebody has to be laid down to count as put away, in metres.
/// Half a storey up or down counts as well.
pub const AWAY: f32 = 8.;
/// What the guards put to sleep are worth while nobody has died: how many, credits, shards.
pub const STEPS: [(usize, i32, i32); 3] = [(3, 50, 0), (6, 75, 0), (10, 100, 1)];
/// From the second step on the hold takes only this part of its time.
pub const GRIP: f32 = 0.7;

data! {
    /// Somebody whose dose wears off: who, seconds left, and where he fell.
    #[derive(Copy, Debug)]
    struct Doze { who: usize, left: f32, fell: V }
}
data! {
    #[derive(Default)]
    struct Mercy {
        dozing: Vec<Doze>,
        /// Carried away and tied up. They sleep until a colleague finds them.
        bound: Vec<usize>,
        /// Whoever has counted for the reward already, so that nobody is counted twice.
        spared: Vec<usize>,
        /// How many of `STEPS` have been paid.
        paid: usize,
        /// Somebody died. The track is closed.
        broken: bool,
        /// How often the way to bind somebody has been explained.
        told: i32,
        /// For the page after the mission: how many were ever bound, and how many woke by themselves.
        tied: i32,
        woke: i32,
    }
}

impl Game {
    /// Somebody has just been put to sleep (combat.rs).
    pub fn spare(&mut self, i: usize) {
        let g = &self.guards[i];
        if !g.hostile() || g.machine() || g.boss || g.role == Role::Hunter {
            return;
        }
        let fell = g.b.p;
        self.mercy.dozing.retain(|d| d.who != i);
        self.mercy.dozing.push(Doze { who: i, left: DOSE, fell });
        if self.mercy.told < 3 {
            self.mercy.told += 1;
            self.say("SUBDUED   /   HE WILL WAKE UP   /   CARRY HIM AWAY TO BIND HIM");
        }
        if self.died() || self.mercy.spared.contains(&i) {
            return;
        }
        self.mercy.spared.push(i);
        let Some(&(need, credits, shards)) = STEPS.get(self.mercy.paid) else { return };
        if self.mercy.spared.len() < need {
            return;
        }
        self.mercy.paid += 1;
        self.credits += credits;
        self.shards += shards;
        self.sounds.push(Cue::Pickup);
        let extra = match self.mercy.paid {
            2 => "   /   YOUR HOLD IS FASTER",
            3 => "   /   NEURAL SHARD",
            _ => "",
        };
        self.say(&format!("MERCY   /   {need} ASLEEP, NOBODY DEAD   /   +{credits} CREDITS{extra}"));
    }
    /// Has anybody died by the player's hand in this mission?
    fn died(&self) -> bool {
        self.tally.kills + self.tally.civilians > 0
    }
    /// What mercy has paid so far: credits and shards.
    pub fn mercy_pay(&self) -> (i32, i32) {
        STEPS.iter().take(self.mercy.paid).fold((0, 0), |a, s| (a.0 + s.1, a.1 + s.2))
    }
    /// How much of its usual time the sleeper hold takes.
    pub fn mercy_grip(&self) -> f32 {
        if self.mercy.paid >= 2 && !self.died() { GRIP } else { 1. }
    }
    /// For the display while a sleeper is carried whose dose still runs: how many metres are
    /// missing before he can be bound, 0 when it is far enough. Nothing for anybody else.
    pub fn binding(&self) -> Option<u32> {
        let d = self.mercy.dozing.iter().find(|d| Some(d.who) == self.carry)?;
        let way = self.b.p - d.fell;
        Some(if way.1.abs() >= 2. { 0 } else { (AWAY - way.flat().len()).max(0.).ceil() as u32 })
    }
    /// Somebody was laid down by hand (world.rs). Far enough from where he fell, he is bound.
    pub fn bind(&mut self, i: usize) {
        let Some(n) = self.mercy.dozing.iter().position(|d| d.who == i) else { return };
        let way = self.guards[i].b.p - self.mercy.dozing[n].fell;
        if way.flat().len() < AWAY && way.1.abs() < 2. {
            // Nobody carries a tape measure: say how much is missing, not only how much it takes.
            let more = (AWAY - way.flat().len()).ceil();
            self.say(&format!("TOO CLOSE TO WHERE HE FELL   /   {more} M FARTHER AND HE CAN BE BOUND"));
            return;
        }
        self.mercy.dozing.remove(n);
        self.mercy.bound.push(i);
        self.mercy.tied += 1;
        self.say("BOUND   /   HE STAYS DOWN UNTIL SOMEBODY FINDS HIM");
    }
    /// Once per step: doses wear off.
    pub fn doze(&mut self, delta: f32) {
        if self.died() && !self.mercy.broken {
            self.mercy.broken = true;
            if !self.mercy.spared.is_empty() {
                self.say("SOMEBODY DIED   /   NO MORE PAY FOR MERCY");
            }
        }
        if self.mercy.dozing.is_empty() && self.mercy.bound.is_empty() {
            return;
        }
        // Woken by a colleague, killed after all, or put back on their feet by a test function.
        let asleep = |g: &Game, i: usize| g.guards.get(i).is_some_and(|b| b.sleep && b.hp > 0);
        let mut m = std::mem::take(&mut self.mercy);
        m.dozing.retain(|d| asleep(self, d.who));
        m.bound.retain(|&i| asleep(self, i));
        let mut up = vec![];
        for d in &mut m.dozing {
            // Nobody wakes up on a shoulder or in the air: that would need rules of its own.
            if self.carry == Some(d.who) || self.limp(d.who).is_some_and(|l| !l.still) && d.left < 1. {
                continue;
            }
            let before = d.left;
            d.left -= delta;
            if before > STIRS && d.left <= STIRS {
                up.push((d.who, false));
            }
            if d.left <= 0. {
                up.push((d.who, true));
            }
        }
        m.dozing.retain(|d| d.left > 0.);
        self.mercy = m;
        for (j, awake) in up {
            let here = self.guards[j].b.p;
            if !awake {
                if (here - self.b.p).len() < 40. {
                    self.say("SOMEBODY YOU PUT TO SLEEP IS STIRRING");
                }
                continue;
            }
            self.wake_up(j, here);
            self.mercy.woke += 1;
            // He does not know who it was or where they went. He knows that it happened.
            if !self.guards[j].found {
                self.tally.found += 1;
            }
            // Not "man down": he is the man, and he is up. He reports in.
            self.speak(j, Bark::Report);
            self.raise(here, here);
            // Wherever the player is by now: an alarm out of nowhere would only be confusing.
            self.say("SOMEBODY YOU PUT TO SLEEP WOKE UP   /   HE RAISED THE ALARM");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// A plain with so many sentries in a row, far from each other and looking away.
    fn row(n: usize) -> Game {
        let mut g = arena();
        let one = g.guards[1].clone();
        for k in 1..n {
            let mut b = one.clone();
            b.b = body(V(k as f32 * 3., 0., 0.));
            g.guards.push(b);
        }
        g.b.p = V(0., 0., 30.);
        g
    }

    #[test]
    fn whoever_is_put_to_sleep_wakes_up_after_a_while_and_rings_the_alarm() {
        let mut g = row(1);
        g.subdue(1);
        run(&mut g, DOSE - 1.);
        assert!(g.guards[1].sleep && g.tally.alarms == 0, "too early");
        run(&mut g, 2.);
        assert!(!g.guards[1].sleep && g.guards[1].up(), "he sleeps on");
        assert_eq!((g.tally.alarms, g.tally.found, g.tally.spotted), (1, 1, 0));
        assert!(g.msg.contains("WOKE UP"), "{}", g.msg);
        assert_eq!((g.mercy.woke, g.mercy.tied), (1, 0), "the page after the mission counts him");
    }

    #[test]
    fn carried_away_and_laid_down_he_is_bound_and_sleeps_on() {
        let mut g = row(1);
        g.subdue(1);
        g.guards[1].b.p = V(AWAY + 1., 0., 0.);
        g.bind(1);
        assert!(g.msg.starts_with("BOUND"), "{}", g.msg);
        run(&mut g, DOSE + 5.);
        assert!(g.guards[1].sleep && g.tally.alarms == 0);
        assert_eq!((g.mercy.woke, g.mercy.tied), (0, 1));
    }

    #[test]
    fn whoever_carries_a_sleeper_is_told_how_far_it_still_is() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(2);
        g.b.p = g.guards[1].b.p;
        assert_eq!(g.binding(), None);
        g.spare(1);
        g.carry = Some(1);
        assert_eq!(g.binding(), Some(AWAY as u32));
        g.b.p = g.b.p + X * 5.5;
        assert_eq!(g.binding(), Some(3));
        g.b.p = g.b.p + X * 3.;
        assert_eq!(g.binding(), Some(0));
        g.carry = None;
        assert_eq!(g.binding(), None);
    }

    #[test]
    fn laid_down_next_to_where_he_fell_he_is_not_bound() {
        let mut g = row(1);
        g.subdue(1);
        g.guards[1].b.p = V(2., 0., 0.);
        g.bind(1);
        assert!(g.msg.starts_with("TOO CLOSE") && g.msg.contains("6 M FARTHER"), "{}", g.msg);
        run(&mut g, DOSE + 1.);
        assert!(!g.guards[1].sleep);
    }

    #[test]
    fn laid_down_by_hand_too_close_he_still_wakes_up_and_gets_on_his_feet() {
        let mut g = row(1);
        g.b.p = V(0., 0., 1.5);
        g.subdue(1);
        run(&mut g, 1.5);
        g.carry = Some(1);
        g.let_drop(1);
        run(&mut g, 0.5);
        g.carry = None;
        g.lay_down(1);
        g.bind(1);
        assert!(g.msg.starts_with("TOO CLOSE"), "{}", g.msg);
        assert!(g.limp(1).is_some(), "the test wants somebody who lies there limp");
        g.b.p = V(0., 0., 35.);
        run(&mut g, DOSE + 8.);
        assert!(g.guards[1].up() && g.tally.alarms == 1, "he sleeps on, limp: {}", g.limp(1).is_some());
        assert!(g.limp(1).is_none(), "awake, and still lying there");
    }

    #[test]
    fn nobody_wakes_up_on_the_shoulder() {
        let mut g = row(1);
        g.subdue(1);
        g.carry = Some(1);
        run(&mut g, DOSE + 5.);
        assert!(g.guards[1].sleep && g.tally.alarms == 0);
    }

    #[test]
    fn voss_and_people_parked_by_a_test_sleep_as_long_as_they_like() {
        let mut g = row(2);
        g.subdue(0);
        // Both, or the one who is awake finds the other and shakes him.
        (g.guards[1].sleep, g.guards[2].sleep) = (true, true);
        run(&mut g, DOSE + 5.);
        assert!(g.guards[0].sleep && g.guards[1].sleep && g.guards[2].sleep && g.tally.alarms == 0);
    }

    #[test]
    fn every_third_guard_asleep_is_paid_for_as_long_as_nobody_died() {
        let mut g = row(11);
        let before = (g.credits, g.shards);
        for i in 1..=3 {
            g.subdue(i);
        }
        assert_eq!(g.credits - before.0, 50, "{}", g.msg);
        assert!(g.msg.starts_with("MERCY"), "{}", g.msg);
        assert_eq!(g.mercy_grip(), 1.);
        for i in 4..=6 {
            g.subdue(i);
        }
        assert_eq!((g.credits - before.0, g.mercy_grip()), (125, GRIP));
        for i in 7..=10 {
            g.subdue(i);
        }
        assert_eq!((g.credits - before.0, g.shards - before.1), (225, 1));
        assert_eq!(g.mercy_pay(), (225, 1));
        // Nothing after the last step.
        g.subdue(11);
        assert_eq!(g.credits - before.0, 225);
    }

    #[test]
    fn the_same_guard_put_to_sleep_again_counts_once() {
        let mut g = row(3);
        let before = g.credits;
        for _ in 0..4 {
            g.subdue(1);
            let here = g.guards[1].b.p;
            g.wake_up(1, here);
            run(&mut g, 0.1);
        }
        g.subdue(2);
        assert_eq!((g.credits, g.mercy.spared.len()), (before, 2));
    }

    #[test]
    fn one_death_ends_the_pay_and_the_fast_hold() {
        let mut g = row(8);
        let before = g.credits;
        for i in 1..=6 {
            g.subdue(i);
        }
        assert_eq!(g.mercy_grip(), GRIP);
        g.tally.kills = 1;
        run(&mut g, 0.1);
        assert!(g.msg.starts_with("SOMEBODY DIED"), "{}", g.msg);
        assert_eq!(g.mercy_grip(), 1.);
        let paid = g.credits;
        g.subdue(7);
        g.subdue(8);
        assert_eq!((paid - before, g.credits), (125, paid));
    }

    #[test]
    fn the_clocks_of_the_sleepers_are_saved() {
        let mut g = row(1);
        g.subdue(1);
        run(&mut g, 10.);
        // As a quicksave does it: without the sounds of this moment.
        g.sounds.clear();
        let h: Game = store::decode(&store::encode(&g)).expect("the save does not load");
        assert_eq!(h.mercy.dozing.len(), 1);
        assert!((h.mercy.dozing[0].left - (DOSE - 10.)).abs() < 0.1);
    }
}

//! The Retriever: Voss Neural's answer to somebody who keeps getting away.
//!
//! It stands plugged in on the lab floor (`KENNEL`) and does nothing at all until
//! the building is on full alert. Then it is let out. It does not look for the
//! player, it follows the trail the player left:
//!
//! * `scent` drops a crumb every metre the player walks. Water and rain take no
//!   scent, and a long jump or a Glitch leaves a gap.
//! * `track` finds the freshest crumb nearby and walks along the trail, faster
//!   than somebody creeping, slower than somebody walking away. At a gap it has
//!   lost the trail and searches the place, mostly upwards.
//!
//! Darkness and Blackout do not help against it. Breaking the trail does, and so
//! do EMP rounds, noise makers, and pulling its plug before it ever wakes.
use super::*;

/// Where it sleeps: the middle of the pod, on the floor.
pub const KENNEL: V = V(-10.9, 10., -57.33);
/// Metres between two crumbs, and the distance that counts as a gap.
const SPACING: f32 = 1.1;
const LEAP: f32 = 3.4;
/// Crumbs kept. The oldest ones go stale.
const MEMORY: usize = 110;
/// How far it can smell a crumb.
const NOSE: f32 = 4.5;
/// How far ahead on the trail it aims, in crumbs.
const AHEAD: u32 = 4;
const TRACKING: f32 = 3.5;

data! {
    /// A spot the player walked over.
    #[derive(Copy)]
    struct Crumb {
        p: V,
        /// Counts up, so the newest has the highest number.
        n: u32,
        /// Nothing leads here from the crumb before.
        gap: bool,
    }
}

impl Game {
    /// Leave a trail. Called every tick.
    pub fn scent(&mut self) {
        let p = self.b.p;
        if self.pool_at(p).is_some() || self.showered(p + Y * 0.1) || self.zone_at(p + Y).map_or(1., |z| z.open) > 0.6 {
            self.washed = true;
        }
        if !self.b.ground {
            return;
        }
        let last = self.trail.last().copied();
        let far = last.map_or(99., |c| (p - c.p).len());
        if far < SPACING || self.washed && (self.pool_at(p).is_some() || self.zone_at(p + Y).map_or(1., |z| z.open) > 0.6) {
            return;
        }
        let gap = far > LEAP || self.washed;
        self.washed = false;
        self.trail.push(Crumb { p, n: last.map_or(1, |c| c.n + 1), gap });
        if self.trail.len() > MEMORY {
            self.trail.remove(0);
        }
    }

    /// Let it out once the building is on full alert.
    pub fn release(&mut self) {
        if self.heat < 3 || !self.beat.is_multiple_of(60) {
            return;
        }
        for i in 0..self.guards.len() {
            let g = &self.guards[i];
            if g.role != Role::Hunter || !g.dormant || !g.up() {
                continue;
            }
            // Its handlers know roughly where the last alarm came from.
            let at = self.trail.last().map_or(self.b.p, |c| c.p);
            self.rouse(i);
            self.guards[i].known = at;
            self.say("RETRIEVER RELEASED   /   IT FOLLOWS YOUR TRAIL");
        }
    }
    /// Awake, for whatever reason.
    pub fn rouse(&mut self, i: usize) {
        let g = &mut self.guards[i];
        g.dormant = false;
        g.hush = 0.;
        let at = g.head();
        self.think(i, Mind::Investigate);
        self.sounds.push(Cue::Howl(at));
    }
    /// Pull the plug while it sleeps. Nobody will wonder about it.
    pub fn unplug(&mut self) {
        let Some(i) = self.guards.iter().position(|g| g.role == Role::Hunter) else { return };
        if !self.guards[i].dormant || !self.guards[i].up() {
            self.say("THE POD IS EMPTY");
            self.sounds.push(Cue::Denied);
            return;
        }
        self.subdue(i);
        let g = &mut self.guards[i];
        g.dormant = false;
        (g.found, g.missed) = (true, true);
        self.sounds.push(Cue::Switch);
        self.say("RETRIEVER UNPLUGGED   /   SLEEP, THEN");
    }

    /// Follow the trail. Returns false if there is none to follow here.
    pub fn track(&mut self, i: usize, dt: f32) -> bool {
        if self.cheats.unseen {
            self.guards[i].keen = false;
            return false;
        }
        let g = &self.guards[i];
        let (here, at) = (g.b.p, g.scent);
        if !g.keen {
            // The freshest crumb in reach, newer than anything smelled so far.
            let near = |c: &&Crumb| c.n > at && (c.p - here).len() < NOSE && (c.p.1 - here.1).abs() < 1.6;
            let Some(k) = self.trail.iter().rposition(|c| near(&c)) else { return false };
            // It walks to this one first, wherever the trail came from before.
            self.trail[k].gap = false;
            let g = &mut self.guards[i];
            (g.scent, g.keen) = (self.trail[k].n - 1, true);
            self.think(i, Mind::Investigate);
            self.sounds.push(Cue::Sniff(here + Y * 1.4));
            return true;
        }
        // The next few crumbs, up to the first gap.
        let next = || self.trail.iter().filter(|c| c.n > at && c.n <= at + AHEAD).take_while(|c| !c.gap);
        if let Some(c) = next().filter(|c| (c.p - here).len() < 1.2).last() {
            self.guards[i].scent = c.n;
            return true;
        }
        let Some(goal) = next().last().map(|c| c.p) else {
            // The end. Somebody standing right there is found all the same.
            let close = (self.b.p - here).len() < 2.4;
            let g = &mut self.guards[i];
            g.keen = false;
            if close {
                g.alert = 1.;
                g.known = self.b.p;
            } else {
                g.known = here;
                g.blinked = true;
                self.think(i, Mind::Search);
                self.sounds.push(Cue::Snarl(here + Y * 1.4));
            }
            return true;
        };
        let stuck = self.go(i, goal, TRACKING, dt);
        let g = &mut self.guards[i];
        if stuck && g.path.is_empty() && (goal - g.b.p).len() > 1.2 {
            // The trail leads where it cannot walk, such as onto a duct.
            g.keen = false;
            g.scent = at + AHEAD;
            g.known = goal;
            g.blinked = true;
            self.think(i, Mind::Search);
        } else if g.hush <= 0. {
            // Heard long before it is seen.
            g.hush = 2.6 + 1.4 * chance(self.beat);
            let p = g.head();
            self.sounds.push(Cue::Sniff(p));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mission in which nobody but the Retriever takes part.
    fn hunt() -> (Game, usize) {
        let mut g = Game::new();
        g.menu = false;
        let i = g.guards.iter().position(|b| b.role == Role::Hunter).expect("a hunter in the cast");
        for (j, b) in g.guards.iter_mut().enumerate() {
            if j != i {
                b.sleep = true;
                b.found = true;
                b.missed = true;
            }
        }
        for c in &mut g.cams {
            c.off = 9999.;
        }
        (g, i)
    }
    /// Walk the player along a line, dropping crumbs, without the simulation.
    fn lay(g: &mut Game, from: V, to: V) {
        let n = ((to - from).len() / 0.5).ceil() as i32;
        for k in 0..=n {
            g.b.p = from + (to - from) * (k as f32 / n as f32);
            g.b.ground = true;
            g.scent();
        }
    }
    const NONE: [u8; 512] = [0; 512];

    #[test]
    fn it_sleeps_until_full_alert_and_can_be_unplugged_before() {
        let (mut g, i) = hunt();
        g.cloak = 1e9;
        for _ in 0..600 {
            g.tick(1. / 120., &NONE);
        }
        assert!(g.guards[i].dormant && (g.guards[i].b.p - KENNEL).flat().len() < 0.05);
        assert!(!g.guards[i].hostile(), "a sleeping hunter counts as a threat");
        let mut calm = g.clone();
        calm.unplug();
        calm.heat = 3;
        g.heat = 3;
        for _ in 0..240 {
            g.tick(1. / 120., &NONE);
            calm.tick(1. / 120., &NONE);
        }
        assert!(!g.guards[i].dormant && g.guards[i].hostile());
        assert!((g.guards[i].b.p - KENNEL).flat().len() > 1., "it never left the pod");
        assert!(!calm.guards[i].up() && calm.heat == 3);
    }

    #[test]
    fn it_follows_the_trail_in_the_dark_and_loses_it_at_a_gap() {
        // Along the lab corridor and into the hall, then a Glitch away.
        let (mut g, i) = hunt();
        g.cloak = 1e9;
        g.guards[i].dormant = false;
        g.guards[i].b.p = V(-7.5, 10., -60.);
        lay(&mut g, V(-6., 10., -60.), V(7.5, 10., -60.));
        lay(&mut g, V(7.5, 10., -60.), V(7.5, 10., -48.));
        let end = g.b.p;
        g.b.p = V(0., 25., -61.);
        g.b.ground = true;
        g.scent();
        assert!(g.trail.last().unwrap().gap, "a leap leaves no gap");
        let mut close = f32::MAX;
        for _ in 0..120 * 14 {
            g.tick(1. / 120., &NONE);
            close = close.min((g.guards[i].b.p - end).len());
        }
        assert!(close < 1.6, "it stopped {close} m before the end of the trail");
        assert!(matches!(g.guards[i].mind, Mind::Search | Mind::Investigate | Mind::Routine));
        assert!(!g.guards[i].keen, "still on a trail that ended");
    }

    #[test]
    fn water_and_rain_take_no_scent() {
        let (mut g, _) = hunt();
        g.trail.clear();
        let (a, b) = level().pools[0];
        let mid = V((a.0 + b.0) * 0.5, a.1, (a.2 + b.2) * 0.5);
        lay(&mut g, mid - X * 0.5, mid + X * 0.5);
        assert!(g.trail.is_empty(), "scent on water");
        // The street in front of the tower lies in the rain.
        lay(&mut g, V(-4., 0., 10.), V(4., 0., 10.));
        assert!(g.trail.is_empty(), "scent in the rain");
        lay(&mut g, V(-6., 10., -60.), V(0., 10., -60.));
        assert!(g.trail.len() > 4 && g.trail[0].gap && !g.trail[1].gap);
    }

    #[test]
    fn it_kills_those_who_stand_still_and_an_emp_floors_it() {
        let (mut g, i) = hunt();
        g.guards[i].dormant = false;
        g.guards[i].b.p = V(-7.5, 10., -60.);
        lay(&mut g, V(-6., 10., -60.), V(6., 10., -60.));
        g.cloak = 1e9;
        for _ in 0..120 * 12 {
            g.b.p = V(6., 10., -60.);
            g.tick(1. / 120., &NONE);
        }
        assert!(g.hp < 100., "Blackout hides from the nose");
    }
}

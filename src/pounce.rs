//! Attacks from above, and from below.
//!
//! Standing on a duct or falling past a balcony, the player can drop onto
//! somebody below: with the blade or with bare hands. The leap steers
//! itself, because hitting a walking guard from five metres up by hand would be
//! luck. It is still a real jump through the real world: it can be blocked, and
//! the victim can walk away under a roof. Who can be reached in the middle of a
//! fall, and what happens if there is nobody, is decided in plunge.rs.
//!
//! With bare hands and from high up (tackle.rs) the two of them roll over each other, which
//! takes longer and leaves the player open for as long.
//!
//! The other way round, whoever stands at an open edge just above the player can be
//! pulled off it by the ankles. Railings save them.
use super::*;
use crate::finisher::Blow;
use crate::motion::Act;

/// Height of a head above the feet.
const HEAD: f32 = 1.7;
/// How much higher the player's feet have to be, at least and at most.
const ABOVE: (f32, f32) = (2.1, 11.);
/// Longest leap sideways from a ledge.
const REACH: f32 = 3.;
/// How far an arm reaches for somebody above: sideways, and up from the player's
/// feet to theirs, at least and at most. A jump helps.
const ARM: (f32, f32, f32) = (1.7, 1.2, 2.9);
/// How fast somebody is pulled over an edge by the ankles, m/s.
const YANK: f32 = 4.8;

impl Game {
    /// Whoever would be hit by an attack from above right now.
    pub fn prey(&self) -> Option<usize> {
        if self.pounce.is_some()
            || self.grab.is_some()
            || self.carry.is_some()
            || self.remote.is_some()
            || self.mantle.is_some()
        {
            return None;
        }
        // In the air the fall itself decides.
        if self.aloft() {
            return self.quarry(self.plunge.armed != Some(false));
        }
        let d = self.dir();
        let mut best = None;
        let mut nearest = f32::MAX;
        for (i, g) in self.guards.iter().enumerate() {
            let to = g.b.p - self.b.p;
            let side = to.flat().len();
            if !g.up() || g.machine() || self.limp(i).is_some() || side > REACH || !(ABOVE.0..ABOVE.1).contains(&-to.1) {
                continue;
            }
            // Look at them, or at least down when they are right below.
            let aimed = (g.b.p + Y * 1.2 - self.eye()).unit().dot(d);
            if aimed < 0.8 && !(side < 1. && d.1 < -0.35) {
                continue;
            }
            if side < nearest && self.open_below(g.b.p) {
                nearest = side;
                best = Some(i);
            }
        }
        best
    }
    /// The same, and still while the leap at them goes on. For the mark over their head.
    pub fn doomed(&self) -> Option<usize> {
        self.pounce.map(|p| p.0).or_else(|| self.prey())
    }
    /// Is the way free: first across, then down onto the head?
    fn open_below(&self, feet: V) -> bool {
        let from = self.b.p + Y * 0.9;
        let over = V(feet.0, from.1, feet.2);
        let head = V(feet.0, feet.1 + HEAD + 0.1, feet.2);
        clear(&self.w, from, over) && clear(&self.w, over, head)
    }

    /// Leap, if there is anybody to leap at. Tells whether there was.
    pub fn pounce(&mut self, lethal: bool) -> bool {
        // Bare hands do nothing to a machine.
        let Some(i) = self.prey().filter(|&i| lethal || !self.guards[i].machine()) else { return false };
        self.pounce = Some((i, lethal));
        self.leap = 0.;
        self.sounds.push(Cue::Dive);
        self.plunge.left = plunge::PAST;
        self.plunge.turning = O;
        self.plunge.haste = 0.;
        self.slide = 0.;
        self.block = false;
        if self.b.ground {
            // Push off hard enough to be past the edge before the fall begins.
            self.b.v = Y * 2.4;
            self.b.ground = false;
            let to = self.guards[i].b.p - self.b.p;
            let t = plunge::course(to, self.b.v, HEAD, 0.).unwrap_or(0.35).max(0.04);
            self.b.v = self.b.v + to.flat().unit() * (to.flat().len() / t).clamp(to.flat().len().min(1.) * 4.2, 9.);
        }
        self.sounds.push(Cue::Mantle);
        true
    }

    /// Steer the leap, and end it when the feet meet the target. Runs once per
    /// step, just before the body moves.
    pub fn dive(&mut self, dt: f32) {
        let Some((i, lethal)) = self.pounce else { return };
        self.leap += dt;
        let was = (self.yaw, self.pitch);
        self.lock_on(i, dt);
        self.plunge.turning = V(poise::wrap(self.yaw - was.0), self.pitch - was.1, 0.) * (1. / dt);
        let (walk, height) = (self.pace_of(i), self.shoulders(i));
        let g = &self.guards[i];
        let to = g.b.p - self.b.p;
        // They fell asleep, stepped under something, or a wall was in the way. The blade
        // stays up for somebody else (plunge.rs).
        if !g.up() || self.leap > 2.2 || -to.1 < 0.1 {
            self.pounce = None;
            self.plunge.armed = Some(lethal);
            return;
        }
        if plunge::on_them(to, height) {
            self.pounce = None;
            if g.machine() {
                return self.scrap(i);
            }
            // What follows is shown by finisher.rs. The rules are settled right here. The
            // scene turns the view during this step already, once is enough.
            (self.yaw, self.pitch) = was;
            self.bring_down(i, lethal);
            return;
        }
        // Arrive above them at the moment the feet reach their shoulders.
        let (v, to) = (self.b.v, self.short_of(to));
        if let Some(t) = plunge::course(to, v - walk, height, self.leap - dt) {
            self.plunge.left = t;
            self.b.v = plunge::bend(v - walk, to, t, dt) + walk + Y * v.1;
        }
        // The world has them by the collar and throws them down.
        let more = plunge::tug(self.leap - dt) * dt;
        self.b.v.1 -= more;
        self.plunge.haste += more;
    }
    /// Boots and blade go through a drone or a turret, and the fall goes on from there.
    fn scrap(&mut self, i: usize) {
        self.plunge.cut = 0.03;
        self.slash = 0.34;
        self.cool = 0.3;
        self.menace = 8.;
        self.sounds.extend([Cue::Tackle, Cue::Razor, Cue::Contact]);
        let v = self.b.v;
        self.strike(i, 99, v.flat() * 0.4 - Y * 2., true);
        self.report_hit(i, false);
        self.harvest(i);
        // Off it again, forwards.
        self.b.v = v.flat() * 0.5 + self.dir().flat().unit() * 1.5 + Y * 2.6;
        // From here it is a new fall.
        self.plunge.top = self.b.p.1;
    }

    /// Whoever could be pulled down from an edge above right now.
    pub fn dangling(&self) -> Option<usize> {
        if self.pounce.is_some()
            || self.haul.is_some()
            || self.grab.is_some()
            || self.carry.is_some()
            || self.remote.is_some()
            || self.mantle.is_some()
        {
            return None;
        }
        let (e, d) = (self.eye(), self.dir());
        let reach = |g: &Guard| {
            let to = g.b.p - self.b.p;
            let side = to.flat().len();
            let shin = g.b.p + Y * 0.25;
            if !g.up() || g.machine() || !g.b.ground || side > ARM.0 || !(ARM.1..ARM.2).contains(&to.1) {
                return None;
            }
            // Straight up past the edge, then across to the ankles, with nothing in
            // between. The floor must end within half a step of them.
            let above = V(e.0, shin.1, e.2);
            let edge = shin - to.flat().unit() * 0.85;
            let open = clear(&self.w, e, above)
                && clear(&self.w, above, shin)
                && clear(&self.w, edge, edge - Y * 1.2);
            ((shin - e).unit().dot(d) > 0.75 && open).then_some(side)
        };
        (0..self.guards.len())
            .filter(|&i| self.limp(i).is_none())
            .filter_map(|i| Some((i, reach(&self.guards[i])?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    /// Pull them down, if there is anybody. Tells whether there was.
    pub fn haul_down(&mut self, lethal: bool) -> bool {
        let Some(i) = self.dangling() else { return false };
        self.haul = Some((i, lethal, 0.));
        self.cool = 0.5;
        let from = self.b.p;
        let g = &mut self.guards[i];
        // Off the edge and a little past the player, too surprised to do anything.
        let way = (from - g.b.p).flat().unit();
        g.b.v = way * YANK + Y * 0.3;
        g.b.ground = false;
        g.stun = g.stun.max(2.5);
        g.path.clear();
        g.face = way;
        g.motion.set(Act::Stagger);
        self.sounds.push(Cue::Mantle);
        true
    }
    /// Follow the fall to its end. Runs once per step.
    pub fn hauling(&mut self, dt: f32) {
        let Some((i, lethal, since)) = self.haul else { return };
        // Watch them come down.
        self.lock_on(i, dt);
        let from = self.b.p;
        let g = &mut self.guards[i];
        let above = g.b.p.1 - from.1 > 0.9;
        if !g.up() {
            self.haul = None;
        } else if above && since < 0.7 {
            // Still on the edge: keep pulling until there is nothing under them.
            // In the air they slow down, to land in front of the player and not behind.
            let way = (from - g.b.p).flat();
            let held = g.b.ground || !clear(&self.w, g.b.p + Y * 0.2, g.b.p - Y * 0.5);
            let pace = if held { YANK } else { ((way.len() - 0.75) * 9.).clamp(0., YANK) };
            // The world pulls at them as it does at somebody who leaps.
            let more = if held { 0. } else { plunge::tug(since) * dt };
            g.b.v = way.unit() * pace + Y * (g.b.v.1.min(0.3) - more);
            self.haul = Some((i, lethal, since + dt));
        } else if (g.b.ground || g.b.p.1 - from.1 < 0.4 && g.b.v.1 < -2.) && since > 0.15 || since > 1.6 {
            // They never get to stand: caught in the fall and thrown to the floor. The hands
            // are on them already.
            self.leap = 1.;
            self.stage(i, if lethal { Blow::Blade } else { Blow::Choke }, None, None);
            self.haul = None;
            // Whoever comes down like this is pushed to the ground from above.
            if let Some(f) = &mut self.finish {
                f.perch = finisher::PERCH;
            }
            if lethal {
                self.sounds.push(Cue::Slice);
            } else {
                self.sounds.extend([Cue::Tackle, Cue::Seize]);
            }
            if lethal {
                self.menace = 8.;
                self.strike(i, 99, O, true);
                self.report_hit(i, true);
                self.harvest(i);
            } else {
                self.subdue(i);
            }
            self.crumple(i);
            self.sounds.retain(|c| !matches!(c, Cue::Body(_)));
        } else {
            self.haul = Some((i, lethal, since + dt));
        }
    }

    /// The full weight of the player from above.
    pub fn bring_down(&mut self, i: usize, lethal: bool) {
        let g = &self.guards[i];
        // Heavy armour spreads the blow, unless one knows where it opens.
        let plated = matches!(g.role, Role::Enforcer | Role::Warden)
            && g.stun <= 0.
            && !self.has(Upgrade::Terminal);
        let blow = match (plated, lethal) {
            (true, _) => Blow::Glance,
            (_, true) => Blow::Blade,
            _ => Blow::Choke,
        };
        // From high up two bodies roll, if there is room for it (tackle.rs).
        let strip = if blow == Blow::Choke && self.steep(i) { self.landing_strip(g.b.p, self.drop_way(i)) } else { None };
        let blow = if strip.is_some() { Blow::Tackle } else { blow };
        // One spike from the wrist for whoever stands right next to them.
        let second = if blow == Blow::Blade && self.ammo[0] > 0 { self.neighbour(i) } else { None };
        if let Some(j) = second {
            self.guards[j].stun = 1.5;
        }
        self.stage(i, blow, second, strip);
        // The slice has everything in it, the two bodies too. Nothing else at that moment.
        match blow {
            Blow::Glance => self.sounds.extend([Cue::Tackle, Cue::Clang]),
            Blow::Choke | Blow::Tackle => self.sounds.extend([Cue::Tackle, Cue::Seize]),
            _ => self.sounds.push(Cue::Slice),
        }
        if self.cloak > 0. && !self.has(Upgrade::VeilStrike) {
            self.cloak = self.cloak.min(1.5);
        }
        if lethal {
            self.slash = 0.34;
            self.cool = 0.4;
            self.menace = 8.;
        }
        if plated {
            let from = self.b.p;
            let g = &mut self.guards[i];
            g.stun = 2.6;
            g.alert = 1.;
            g.known = from;
            g.motion.set(Act::Stagger);
            self.strike(i, if lethal { 2 } else { 0 }, O, true);
            self.glance_off();
            self.say("ARMORED   /   DAZED FOR A MOMENT");
        } else if lethal {
            self.strike(i, 99, O, true);
            self.report_hit(i, true);
            self.harvest(i);
            // Killing Voss or a bystander has a message of its own.
            let g = &self.guards[i];
            if !g.boss && !g.civilian() {
                self.say("DROP KILL");
            }
        } else {
            self.subdue(i);
        }
        if !plated {
            self.crumple(i);
        }
        // They are still on their feet. finisher.rs plays the thud when they land.
        self.sounds.retain(|c| !matches!(c, Cue::Body(_)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A guard five metres below the edge the player crouches on.
    fn perch(role: Role) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![
            Block::new(V(0., -0.5, 0.), V(20., 0.5, 20.)),
            Block::new(V(0., 4.75, 4.), V(4., 0.25, 2.)),
        ];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        let i = g.guards.iter().position(|b| b.role == role).unwrap();
        g.guards.swap(0, i);
        g.guards.truncate(1);
        let b = &mut g.guards[0];
        b.boss = false;
        b.b = body(V(0.4, 0., 0.6));
        b.wait = 99.;
        g.b = body(V(0., 5., 2.4));
        g.b.ground = true;
        g.pitch = -1.;
        g
    }
    fn run(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 120.) as i32 {
            g.tick(1. / 120., &[0; 512]);
        }
    }

    #[test]
    fn dropping_kills_or_subdues_and_breaks_the_fall() {
        for lethal in [true, false] {
            let mut g = perch(Role::Guard);
            assert_eq!(g.prey(), Some(0));
            if lethal { g.attack(true) } else { g.choke() }
            assert!(g.pounce.is_some());
            // Long enough for the whole scene of finisher.rs.
            run(&mut g, 3.);
            assert_eq!(g.guards[0].hp <= 0, lethal);
            assert_eq!(g.guards[0].sleep, !lethal);
            assert_eq!(g.hp, 100., "the landing hurt");
            assert!(g.b.ground && g.b.p.1.abs() < 0.01 && g.pounce.is_none());
        }
    }
    #[test]
    fn armour_survives_a_drop_without_the_upgrade() {
        let mut g = perch(Role::Enforcer);
        g.attack(true);
        run(&mut g, 0.8);
        assert!(g.guards[0].hp > 0 && g.guards[0].stun > 1.);
        let mut g = perch(Role::Enforcer);
        g.owned[Upgrade::ALL.iter().position(|u| *u == Upgrade::Terminal).unwrap()] = true;
        g.attack(true);
        run(&mut g, 0.8);
        assert!(g.guards[0].hp <= 0);
    }
    #[test]
    fn floors_and_distance_protect_from_above() {
        // Behind a floor.
        let mut g = perch(Role::Guard);
        g.w.push(Block::new(V(0., 3., 0.), V(4., 0.1, 4.)));
        assert_eq!(g.prey(), None);
        // Too far to the side.
        let mut g = perch(Role::Guard);
        g.guards[0].b.p = V(0., 0., -3.);
        assert_eq!(g.prey(), None);
        // Looking elsewhere.
        let mut g = perch(Role::Guard);
        g.pitch = 0.5;
        assert_eq!(g.prey(), None);
        // On the same floor the blade works as always.
        let mut g = perch(Role::Guard);
        g.b.p = V(0.4, 0., 2.);
        assert_eq!(g.prey(), None);
        g.attack(true);
        assert!(g.pounce.is_none() && g.slash > 0.);
    }
    #[test]
    fn someone_at_an_edge_can_be_pulled_down() {
        // The player on the ground, a guard on a deck 2.6 m up.
        let below = |role: Role| {
            let mut g = perch(role);
            g.w = vec![
                Block::new(V(0., -0.5, 0.), V(20., 0.5, 20.)),
                Block::new(V(0., 2.35, -2.), V(4., 0.25, 2.)),
            ];
            g.guards[0].b = body(V(0., 2.6, -0.4));
            g.guards[0].b.ground = true;
            g.guards[0].face = Z * -1.;
            g.b = body(V(0., 0., 0.6));
            g.b.ground = true;
            g.pitch = 0.9;
            g.yaw = 0.;
            g
        };
        for lethal in [true, false] {
            let mut g = below(Role::Guard);
            assert_eq!(g.dangling(), Some(0));
            if lethal { g.attack(true) } else { g.choke() }
            run(&mut g, 1.4);
            assert_eq!((g.guards[0].hp <= 0, g.guards[0].sleep), (lethal, !lethal));
            assert!(g.guards[0].b.p.1 < 0.1 && g.haul.is_none(), "{:?}", g.guards[0].b.p);
        }
        // Not through a railing, not from the middle of the deck, not from too far below.
        let mut g = below(Role::Guard);
        g.w.push(Block { kind: Kind::Rail, ..Block::new(V(0., 3.1, -0.05), V(4., 0.5, 0.03)) });
        assert_eq!(g.dangling(), None);
        let mut g = below(Role::Guard);
        g.guards[0].b.p.2 = -1.0;
        assert_eq!(g.dangling(), None);
        let mut g = below(Role::Guard);
        g.b.p.1 = -0.4;
        assert_eq!(g.dangling(), None);
    }
    #[test]
    fn a_leap_that_misses_ends_by_itself() {
        let mut g = perch(Role::Guard);
        g.attack(true);
        // The target is suddenly somewhere else.
        g.guards[0].b.p = V(15., 0., -15.);
        run(&mut g, 2.5);
        assert!(g.pounce.is_none() && g.guards[0].hp > 0);
    }
}

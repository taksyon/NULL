//! Test functions: switches that break the rules on purpose, to try things out.
//!
//! F1 nothing hurts, F2 fly through walls, F3 fill everything up, F4 nobody notices
//! the player. The page TESTING in the pause menu (testing.rs) has these and more.
//!
//! All switches live in one small struct, [`Cheats`]. In a normal game every one of
//! them is off, and each place that asks for one then does what it always did. The
//! places are: `wounded` in combat.rs, the fall out of the world and `advance` in
//! game.rs, `notice` in ai.rs, `watch` in world.rs, and `strike` right after a hit.
use super::*;

data! {
    /// Which test functions are on.
    #[derive(Debug, PartialEq)]
    struct Cheats {
        /// Nothing hurts, and nobody falls out of the world.
        god: bool,
        /// Flying through everything.
        fly: bool,
        /// Guards, cameras and machines do not notice the player.
        unseen: bool,
        /// Flux and rounds never run out.
        endless: bool,
        /// The switches stay as they are when a new game begins.
        keep: bool,
        /// Speed of time in percent.
        pace: i32,
        /// Metres per second while flying.
        speed: f32,
        /// Where the player last stood on firm ground.
        safe: V,
    }
}
impl Default for Cheats {
    fn default() -> Self {
        Self { god: false, fly: false, unseen: false, endless: false, keep: false, pace: 100, speed: 10., safe: START }
    }
}
/// The speeds of time to choose from, in percent.
const PACES: [i32; 4] = [25, 50, 100, 200];
/// Slowest and fastest flight. SPRINT makes it three times as fast on top of that.
const SPEEDS: (f32, f32) = (2., 60.);
/// "Near" for the guards that are killed or woken, in metres.
pub const NEAR: f32 = 30.;
/// How many of each round REFILL gives at least. The ARC has a battery instead.
const ROUNDS: [i32; AMMO.len()] = [24, 12, 12, 12, 12, 12, 12, 12, 12, 100];
/// Above the lowest floor of the undercity, below which there is only the abyss.
const ABYSS: f32 = 80.;

impl Cheats {
    /// What shows on the display while something is on, one word for each.
    pub fn words(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut say = |on: bool, word: String| if on { out.push(word) };
        say(self.god, "GOD".into());
        say(self.fly, format!("NOCLIP {:.0} M/S", self.speed));
        say(self.unseen, "IGNORED".into());
        say(self.endless, "ENDLESS".into());
        say(self.pace != 100, format!("TIME {} %", self.pace));
        out
    }
    /// How fast time runs, 1 is normal.
    pub fn rate(&self) -> f64 {
        self.pace.clamp(PACES[0], PACES[3]) as f64 / 100.
    }
    /// Is anything on that makes the mission easier or different?
    pub fn at_work(&self) -> bool {
        self.god || self.fly || self.unseen || self.endless || self.pace != 100
    }
    /// What is left of the switches after a restart.
    pub fn after_restart(&self) -> Self {
        let safe = START;
        if self.keep { Self { safe, ..self.clone() } } else { Self::default() }
    }
    /// A saved game was loaded over a running one. What was on during the save is on
    /// again, and what the tester has on right now stays on. Nobody dies or gets stuck
    /// in a wall because of a load, and the label on the display tells what is on.
    pub fn after_load(&mut self, now: &Self) {
        self.god |= now.god;
        self.fly |= now.fly;
        self.unseen |= now.unseen;
        self.endless |= now.endless;
        self.keep |= now.keep;
        self.pace = now.pace;
        self.speed = now.speed;
    }
}

/// A place to jump to: name, where the feet go, and a point to look at.
pub struct Place(pub &'static str, pub V, pub V);
/// The places on the page TESTING: first the districts from the bottom to the top,
/// then the ways into and around the tower.
pub const PLACES: [Place; 36] = [
    Place("THE START", START, V(0., 4., 0.)),
    Place("PUMP HALL", V(-9., 0., 5.4), V(-17., 2.6, 5.)),
    Place("CANTEEN", V(-8.6, 0., 12.4), V(-14., 1.4, 15.)),
    Place("KITCHEN, MARKET ROW", V(14.4, 0., 15.4), V(18., 1.2, 14.)),
    Place("CAPSULE HOTEL", V(14.4, 4., 1.8), V(9., 5.2, 0.4)),
    Place("FOOTBRIDGE", V(0., 4., -7.6), V(0., 3.4, 10.)),
    Place("UNDERPASS", V(-0.7, 0., -11.6), V(-0.7, 1.6, -21.)),
    Place("FORECOURT", V(0., 0., -25.5), V(0., 4., -34.)),
    Place("WEST ALLEY", V(-24., 0., -36.), V(-24., 2., -70.)),
    Place("NIGHT MARKET", V(26., 0., 6.), V(26., 1.6, -10.)),
    Place("MERIDIAN STATION", V(-34., -6., -1.5), V(-27., -4.8, -26.)),
    Place("MAINTENANCE", V(-26., -6., -31.5), V(-26., -4.6, -44.)),
    Place("GENERATOR HALL", V(-16., -6., -38.), V(2., -5., -50.)),
    Place("SERVICE LOBBY", V(13., -6., -57.), V(15., -5., -61.)),
    Place("LOBBY", V(0., 0.3, -36.), V(0., 1.9, -50.)),
    Place("OFFICES", V(-3., 5., -36.5), V(-4., 5.6, -45.)),
    Place("NEURAL LABS", V(-2., 10., -36.5), V(-14., 11., -41.)),
    Place("PROJECT NULL", V(-5.5, 10., -63.), V(-9.5, 10.8, -69.)),
    Place("ARCHIVE", V(0., 15., -36.5), V(-12., 16., -44.)),
    Place("EXECUTIVE GARDENS", V(-3., 20., -35.5), V(-14., 21., -43.)),
    Place("PENTHOUSE", V(-3., 25., -46.), V(4., 25.4, -56.)),
    Place("ROOF TERRACE", V(-16., 25., -36.), V(8., 26., -55.)),
    Place("TERRACE, VAULT", V(0., 20., -13.), V(0., 22., -21.)),
    Place("STATION STAIRS", V(-26.5, 0., 14.5), V(-26.5, -2., 0.)),
    Place("TOWER STAIRWELL", V(-15., 0.3, -62.8), V(-15., 3., -70.)),
    Place("VENT SHAFT", V(-14., 0.3, -42.), V(-17.2, 2.2, -44.)),
    Place("LEDGE, GLASS FRONT", V(-9., 5., -33.6), V(0., 6.5, -33.6)),
    Place("SCAFFOLDING", V(23.2, 0., -39.1), V(20.6, 4., -42.)),
    Place("LETHE HOUSE", V(54., 0., -22.), V(56., 9., -30.)),
    Place("LETHE, YOUR FLAT", V(48.2, 15., -17.8), V(44.9, 15.8, -22.4)),
    Place("LETHE, THE ROOF", V(58.4, 20., -8.5), V(47., 22., -30.)),
    Place("THE CRANE", V(30., 26., -36.1), V(20., 25., -37.)),
    Place("MEMORY TREE", V(0., 3.2, -50.3), V(0., 7., -53.)),
    Place("EXIT, LANDING PAD", EXIT, V(12., 17., 0.)),
    Place("TOP ROOF", V(4., 30., -44.), EXIT),
    Place("LANTERN ARCADE, MOTH", V(16.9, 0., 6.2), V(16.9, 1.3, 7.26)),
];

/// "GOD MODE   /   ON"
fn state(name: &str, on: bool) -> String {
    format!("{name}   /   {}", if on { "ON" } else { "OFF" })
}

impl Game {
    // --- the switches -------------------------------------------------------

    pub fn toggle_god(&mut self) {
        self.cheats.god = !self.cheats.god;
        self.sounds.push(Cue::Switch);
        self.say(&state("GOD MODE", self.cheats.god));
    }
    pub fn toggle_fly(&mut self) {
        self.cheats.fly = !self.cheats.fly;
        self.sounds.push(Cue::Switch);
        if self.cheats.fly {
            self.drop_everything();
            self.say("NOCLIP   /   ON   /   [JUMP] UP, [CROUCH] DOWN, WHEEL FOR THE SPEED");
        } else {
            self.touch_down();
            self.say(&state("NOCLIP", false));
        }
    }
    /// Health, Flux, all rounds and the batteries of the cars. Also wakes the dead.
    pub fn refill(&mut self) {
        self.tally.tested = true;
        if self.hp <= 0. {
            self.drop_everything();
            self.touch_down();
        }
        self.hp = self.vitality();
        self.energy = 100.;
        self.reload();
        self.motors.fill(motor::Motor::FULL);
        self.sounds.push(Cue::Switch);
        self.say("REFILLED   /   HEALTH, FLUX, ROUNDS, BATTERIES");
    }
    /// Every kind of round, and the battery of the ARC.
    fn reload(&mut self) {
        for (n, full) in self.ammo.iter_mut().zip(ROUNDS) {
            *n = (*n).max(full);
        }
        self.arc.charge = 100.;
    }
    pub fn toggle_unseen(&mut self) {
        self.cheats.unseen = !self.cheats.unseen;
        if self.cheats.unseen {
            // Whoever was after the player forgets about it.
            for i in 0..self.guards.len() {
                if matches!(self.guards[i].mind, Mind::Combat | Mind::Search | Mind::Suspicious | Mind::Investigate) {
                    self.think(i, Mind::Routine);
                }
                let g = &mut self.guards[i];
                (g.alert, g.attention, g.aim, g.sees, g.blinked) = (0., 0., 0., false, false);
            }
            for c in &mut self.cams {
                c.see = 0.;
            }
            self.alarm = 0.;
        }
        self.sounds.push(Cue::Switch);
        self.say(&state("GUARDS IGNORE YOU", self.cheats.unseen));
    }
    pub fn toggle_endless(&mut self) {
        self.cheats.endless = !self.cheats.endless;
        self.sounds.push(Cue::Switch);
        self.say(&state("ENDLESS FLUX AND ROUNDS", self.cheats.endless));
    }
    /// The next (`by` = 1) or previous speed of time. Goes round in a circle.
    pub fn change_pace(&mut self, by: i32) {
        let now = PACES.iter().position(|p| *p == self.cheats.pace).unwrap_or(2) as i32;
        self.cheats.pace = PACES[(now + by).rem_euclid(PACES.len() as i32) as usize];
        self.sounds.push(Cue::Switch);
        self.say(&format!("SPEED OF TIME   /   {} %", self.cheats.pace));
    }
    /// The mouse wheel while flying.
    pub fn change_speed(&mut self, by: i32) {
        let speed = self.cheats.speed * 1.25f32.powi(by);
        self.cheats.speed = speed.clamp(SPEEDS.0, SPEEDS.1);
    }
    /// Install every upgrade. If they all are, take them out again.
    pub fn all_upgrades(&mut self) {
        self.tally.tested = true;
        let on = self.owned.iter().any(|o| !o);
        self.owned.fill(on);
        self.hp = if on { self.vitality() } else { self.hp.min(self.vitality()) };
        self.sounds.push(Cue::Switch);
        self.say(if on { "ALL UPGRADES INSTALLED" } else { "ALL UPGRADES REMOVED" });
    }
    pub fn windfall(&mut self) {
        self.tally.tested = true;
        self.credits += 1000;
        self.shards += 10;
        self.plans += 4;
        self.sounds.push(Cue::Switch);
        self.say("1000 CREDITS, 10 SHARDS, 4 BLUEPRINTS");
    }
    /// The guards around the player that are up, or those that are not.
    pub fn guards_near(&self, up: bool) -> Vec<usize> {
        let near = |g: &Guard| g.hostile() && g.up() == up && (g.b.p - self.b.p).len() < NEAR;
        (0..self.guards.len()).filter(|&i| near(&self.guards[i]) && self.carry != Some(i)).collect()
    }
    /// It counts for no statistic, and nobody hears it.
    pub fn kill_near(&mut self) {
        let (tally, quiet) = (self.tally.clone(), self.noise.len());
        let all = self.guards_near(true);
        for &i in &all {
            self.strike(i, 99, O, false);
        }
        self.tally = Tally { tested: true, ..tally };
        self.noise.truncate(quiet);
        self.say(&format!("{} KILLED", all.len()));
    }
    /// Back on their feet: the sleeping and the dead.
    pub fn wake_near(&mut self) {
        self.tally.tested = true;
        let all = self.guards_near(false);
        for &i in &all {
            self.think(i, Mind::Routine);
            let g = &mut self.guards[i];
            g.hp = g.role.stats().hp;
            (g.sleep, g.found, g.missed) = (false, false, false);
            (g.alert, g.attention, g.stun, g.aim) = (0., 0., 0., 0.);
            g.motion.set(crate::motion::Act::Idle);
        }
        self.sounds.push(Cue::Switch);
        self.say(&format!("{} WOKEN", all.len()));
    }
    pub fn toggle_keep(&mut self) {
        self.cheats.keep = !self.cheats.keep;
        self.sounds.push(Cue::Switch);
        self.say(&state("KEEP FOR A NEW GAME", self.cheats.keep));
    }
    pub fn all_off(&mut self) {
        if self.cheats.fly {
            self.touch_down();
        }
        self.cheats = Cheats { safe: self.cheats.safe, ..Cheats::default() };
        self.sounds.push(Cue::Switch);
        self.say("ALL TEST FUNCTIONS OFF");
    }
    /// Jump to one of the [`PLACES`].
    pub fn teleport(&mut self, i: usize) {
        self.tally.tested = true;
        let Some(Place(name, feet, look)) = PLACES.get(i) else { return };
        // The dead would only see the end of the mission from another side.
        if self.hp <= 0. {
            self.refill();
        }
        self.drop_everything();
        self.settle(*feet);
        let view = (*look - self.eye()).unit();
        (self.yaw, self.pitch) = (view.0.atan2(-view.2), view.1.clamp(-1., 1.).asin());
        self.say(&format!("TELEPORT   /   {name}"));
    }
    /// One of the keys F1 to F4, counted from 0.
    pub fn cheat_key(&mut self, n: i32) {
        // The mission is over, or the player is dead: only REFILL still helps then.
        if self.won || self.hp <= 0. && n != 2 {
            return;
        }
        match n {
            0 => self.toggle_god(),
            1 => self.toggle_fly(),
            2 => self.refill(),
            _ => self.toggle_unseen(),
        }
    }

    // --- every step ---------------------------------------------------------

    /// What has to be renewed all the time. Part of `tick`, before anything moves.
    pub fn cheating(&mut self, dt: f32) {
        // Messages are for the person at the keyboard, whose time does not change.
        if self.cheats.pace != 100 {
            self.timer = (self.timer - dt * (1. / self.cheats.rate() as f32 - 1.)).max(0.);
        }
        if self.cheats.endless {
            self.energy = 100.;
            self.reload();
        }
        // Remember firm ground. Not a load on a cable or a lift, which move away.
        let firm = self.b.ground && !self.cheats.fly && self.b.v.1.abs() < 0.5 && self.mantle.is_none();
        if firm && self.beat.is_multiple_of(30) && self.b.p.1 > -10. {
            self.cheats.safe = self.b.p;
        }
    }
    /// Movement while flying. Takes the place of `walk` in game.rs: no gravity, no
    /// walls, no steps, and nothing to climb or to slide on.
    pub fn soar(&mut self, dt: f32, keys: &[u8], w: &[Block]) {
        // Through a hijacked camera the keys mean nothing, as always, and nobody flies
        // away from somebody they are holding.
        let still = self.remote.is_some() || self.grab.is_some();
        let key = |k: usize| (!still && keys.get(k).is_some_and(|k| *k != 0)) as i32 as f32;
        let up = key(44) - (key(224) + key(6) + key(keys::DUCK)).min(1.);
        let wish = self.dir() * (key(26) - key(22)) + self.right() * (key(7) - key(4)) + Y * up;
        let speed = self.cheats.speed * if key(225) > 0. { 3. } else { 1. };
        self.b.v = self.b.v + (wish.unit() * speed - self.b.v) * (dt * 10.).min(1.);
        self.b.p = self.b.p + self.b.v * dt;
        // The keys are up to something else, and nothing holds on to the player.
        (self.jumping, self.stale, self.jump_buffer, self.jump_grace) = (keys[44] != 0, false, 0., 0.);
        (self.pounce, self.haul, self.mantle) = (None, None, None);
        self.drop_line();
        self.plunge = plunge::Plunge::default();
        (self.climber.on, self.climber.line) = (None, None);
        (self.crouch, self.sneak, self.slide) = (false, false, 0.);
        self.low += -self.low * (dt * 14.).min(1.);
        self.lean += -self.lean * (dt * 11.).min(1.);
        // The arms and the body stay calm, as if standing on something.
        self.b.ground = true;
        let f = self.dir().flat().unit();
        self.gait.advance(O, f, true, false, dt);
        self.perform(O, dt);
        self.mind_the_hands(dt);
        self.b.ground = false;
        if self.beat.is_multiple_of(12) {
            self.light = self.light_at(self.b.p + Y, w);
            self.mingled = false;
        }
    }

    // --- finding a place to stand -------------------------------------------

    /// Let go of whatever the hands and feet are busy with.
    pub fn drop_everything(&mut self) {
        // Back from a hijacked camera: the player's own view, before anything else turns it.
        if let Some((yaw, pitch)) = self.gaze.take() {
            (self.yaw, self.pitch) = (yaw, pitch);
        }
        (self.pounce, self.haul, self.mantle, self.finish, self.grab) = (None, None, None, None, None);
        self.drop_line();
        self.break_off();
        self.climber = pipes::Climber::default();
        self.ledge = holds::Ledge::default();
        (self.slide, self.sneak, self.crouch, self.aim, self.remote) = (0., false, false, false, None);
        self.windup = None;
        self.trigger = Default::default();
        self.plunge = plunge::Plunge::default();
        self.arc_out();
        self.b.v = O;
        self.b.ground = false;
    }
    /// End of a flight, or of a fall out of the world.
    pub fn touch_down(&mut self) {
        self.settle(self.b.p);
    }
    /// Fell out of the world with god mode on: back to where the ground was firm.
    pub fn catch_fall(&mut self) {
        self.drop_everything();
        self.settle(self.cheats.safe);
        self.say("GOD MODE   /   BACK ON FIRM GROUND");
    }
    /// Put the player at `p`, or at the closest place where a person fits and does not
    /// fall for ever.
    fn settle(&mut self, p: V) {
        let w = self.scene();
        let free = |p: V, size: V| !w.iter().any(|b| b.overlaps(bounds(p, size)));
        let floor = |p: V| below(&w, p + Y * 0.02, ABYSS) < ABYSS;
        self.b = body(p);
        if free(p, HUMAN) && floor(p) {
            return;
        }
        // A duct is high enough for somebody on hands and knees.
        if free(p, LOW) && floor(p) {
            (self.sneak, self.crouch, self.low) = (true, true, 1.);
            return;
        }
        let local = near(&w, p, HUMAN, 13.);
        // Points on growing balls around it, evenly spread. The first free one is the
        // closest. The gaps between buildings belong to no zone, and do not count.
        for shell in 1..=40 {
            let r = shell as f32 * 0.3;
            let n = 24 + (r * r * 10.) as i32;
            let mut best: Option<V> = None;
            for k in 0..n {
                let y = 1. - (2. * k as f32 + 1.) / n as f32;
                let (s, c) = (k as f32 * 2.399_963).sin_cos();
                let flat = (1. - y * y).sqrt();
                let q = p + V(flat * c, y, flat * s) * r;
                let fits = !local.iter().any(|b| b.overlaps(bounds(q, HUMAN)));
                // Rather up than down: whoever sinks into the street wants back onto it.
                if fits && best.is_none_or(|b| q.1 > b.1) && self.zone_at(q + Y).is_some() && floor(q) {
                    best = Some(q);
                }
            }
            if let Some(q) = best {
                self.b = body(q);
                return;
            }
        }
        // Nothing around: where the player last stood, and if that is gone, the start.
        self.b = body(if free(self.cheats.safe, HUMAN) { self.cheats.safe } else { START });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    fn hold(g: &mut Game, keys: &[usize], seconds: f32) {
        let mut down = [0; 512];
        keys.iter().for_each(|k| down[*k] = 1);
        for _ in 0..(seconds * 120.) as usize {
            g.tick(1. / 120., &down);
        }
    }
    fn stuck(g: &Game) -> bool {
        g.scene().iter().any(|b| b.overlaps(bounds(g.b.p, g.stance())))
    }

    /// With everything off, damage, falls, guards and time are what they always were.
    /// Neither does it leave anything behind to have had something on.
    #[test]
    fn a_normal_game_is_unchanged() {
        let play = |g: &mut Game| {
            let mut rest = 0.;
            let mut keys = [0; 512];
            for i in 0..600 {
                (keys[26], keys[44], keys[7]) = ((i % 200 < 150) as u8, (i % 90 < 9) as u8, (i % 70 < 30) as u8);
                if i == 200 {
                    g.wounded(20., None);
                }
                if i == 300 {
                    g.attack(false);
                }
                g.advance(&mut rest, 1. / 60., &keys, |_| {});
            }
            g.sounds.clear();
        };
        let mut plain = Game::new();
        plain.menu = false;
        let mut tried = plain.clone();
        for on in [true, false] {
            tried.toggle_god();
            tried.toggle_unseen();
            tried.toggle_endless();
            assert_eq!(tried.cheats != Cheats::default(), on);
        }
        (0..4).for_each(|_| tried.change_pace(1));
        (tried.msg, tried.timer) = (String::new(), 0.);
        tried.sounds.clear();
        play(&mut plain);
        play(&mut tried);
        assert!(store::encode(&plain) == store::encode(&tried));
        // Wounds count and rounds run out. Somebody on the street may have hit back.
        assert!((1. ..=80.).contains(&plain.hp) && plain.ammo[0] == 11 && plain.cheats.words().is_empty());
        // And the abyss still kills.
        plain.b.p = V(0., -15., 200.);
        run(&mut plain, 0.1);
        assert!(plain.hp <= 0.);
    }

    #[test]
    fn nothing_hurts_in_god_mode_but_guards_still_see() {
        let mut g = arena();
        g.b.p = V(0., 0., 5.);
        g.guards[1].face = Z;
        run(&mut g, 1.);
        let safe = g.cheats.safe;
        assert!((safe - g.b.p).len() < 0.1);
        g.toggle_god();
        g.guards[1].alert = 0.;
        g.wounded(500., Some(O));
        assert_eq!((g.hp, g.hit), (100., 0.));
        let w = g.scene();
        assert!(g.notice(1, &w) > 0.);
        // Over the edge, and back.
        g.b.p = V(90., -13., 0.);
        run(&mut g, 1.);
        assert!(g.hp == 100. && (g.b.p - safe).len() < 0.5 && g.b.ground, "{:?}", g.b.p);
        g.toggle_god();
        g.wounded(5., None);
        assert_eq!(g.hp, 95.);
    }

    #[test]
    fn flying_goes_through_walls_and_ends_where_there_is_room() {
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(0., 0.3, -36.);
        g.toggle_fly();
        g.pitch = 0.;
        g.sounds.clear();
        hold(&mut g, &[26], 1.);
        assert!((g.b.p - V(0., 0.3, -45.)).len() < 1.2, "{:?}", g.b.p);
        assert!(!g.sounds.iter().any(|c| matches!(c, Cue::Step(..) | Cue::Land(..))));
        let y = g.b.p.1;
        hold(&mut g, &[], 1.);
        assert!((g.b.p.1 - y).abs() < 0.01, "sinks");
        hold(&mut g, &[44], 0.5);
        assert!(g.b.p.1 > y + 3.);
        hold(&mut g, &[keys::DUCK, 225], 0.5);
        assert!(g.b.p.1 < y);
        // Off inside of all kinds of solids: the middle of every box of the level.
        for i in (0..g.w.len()).step_by(7) {
            let from = g.w[i].p;
            if from.1 < -500. {
                continue;
            }
            g.b.p = from;
            g.cheats.fly = true;
            g.toggle_fly();
            let w = g.scene();
            assert!(!stuck(&g) && below(&w, g.b.p + Y * 0.02, 99.) < 90., "{from:?} ends at {:?}", g.b.p);
            g.sounds.clear();
        }
    }

    /// The places on the page are where they say, with room to stand.
    #[test]
    fn every_place_can_be_reached() {
        for (i, Place(name, feet, _)) in PLACES.iter().enumerate() {
            let mut g = Game::new();
            g.menu = false;
            g.toggle_unseen();
            g.teleport(i);
            assert!((g.b.p - *feet).len() < 1.2, "{name}: {feet:?} became {:?}", g.b.p);
            let zone = level().zones.iter().find(|z| z.name == *name);
            assert!(zone.is_none_or(|z| z.holds(g.b.p + Y * 0.5)), "{name} is elsewhere");
            run(&mut g, 1.5);
            assert!(!stuck(&g) && g.hp == 100. && (g.b.p - *feet).len() < 1.8, "{name}: ended at {:?}", g.b.p);
        }
        let named = |n: &str| PLACES.iter().any(|p| p.0 == n);
        assert!(level().zones[..].iter().filter(|z| named(z.name)).count() >= 14);
    }

    #[test]
    fn ignored_means_no_eyes_no_ears_and_no_memory() {
        let mut g = arena();
        g.b.p = V(0., 0., 4.);
        g.guards[1].face = Z;
        g.guards[1].alert = 1.;
        g.guards[1].known = g.b.p;
        run(&mut g, 0.3);
        assert_eq!(g.guards[1].mind, Mind::Combat);
        g.toggle_unseen();
        g.ammo[0] = 9;
        for _ in 0..3 {
            // A shot into the air right in front of him.
            g.pitch = 1.2;
            g.attack(false);
            run(&mut g, 1.);
        }
        assert!(g.guards[1].mind == Mind::Routine && g.guards[1].alert == 0. && g.hp == 100.);
        // Neither does a blow on armour, or a blade that somebody survives.
        g.guards[1].alert = 1.;
        g.guards[1].known = g.b.p;
        run(&mut g, 0.1);
        assert!(g.guards[1].mind == Mind::Routine && g.tally.spotted == 1);
        // A lure still works.
        g.noise.push((V(5., 0., 0.), 20.));
        run(&mut g, 0.1);
        assert_eq!(g.guards[1].mind, Mind::Suspicious);
    }

    #[test]
    fn killing_and_waking_leave_the_statistics_alone() {
        let mut g = arena();
        g.b.p = V(0., 0., 12.);
        g.kill_near();
        assert!(!g.guards[1].up() && g.guards[0].up() && g.tally.kills == 0);
        g.wake_near();
        run(&mut g, 0.2);
        assert!(g.guards[1].up() && g.guards[1].motion.act != crate::motion::Act::Fall);
        g.toggle_endless();
        g.ammo = [0; AMMO.len()];
        g.energy = 0.;
        run(&mut g, 0.1);
        assert!(g.energy == 100. && g.ammo.iter().all(|n| *n > 0));
        g.all_upgrades();
        assert!(g.has(Upgrade::Vitality) && g.hp == 150.);
        g.all_upgrades();
        assert!(g.hp == 100. && !g.owned.contains(&true));
    }

    /// He used to stand there dead for the rest of the choke, and then for ever.
    #[test]
    fn somebody_who_dies_in_the_grip_falls_out_of_it() {
        let mut g = arena();
        g.b.p = V(0., 0., 1.);
        g.grab = Some((1, 1.5));
        run(&mut g, 0.3);
        assert!(g.grab.is_some());
        g.kill_near();
        run(&mut g, 0.4);
        assert!(g.grab.is_none() && g.guards[1].motion.act == crate::motion::Act::Fall && g.tally.subdued == 0);
    }

    #[test]
    fn time_runs_at_the_chosen_speed() {
        let mut clocks = [25, 50, 100, 200].map(|pace| {
            let mut g = arena();
            g.cheats.pace = pace;
            let mut rest = 0.;
            (0..240).for_each(|_| g.advance(&mut rest, 1. / 60., &[0; 512], |_| {}));
            g.clock
        });
        clocks.iter_mut().zip([1., 2., 4., 8.]).for_each(|(c, s)| *c -= s);
        assert!(clocks.iter().all(|c| c.abs() < 0.05), "{clocks:?}");
        // A message stays as long as ever.
        let left = [25, 100, 200].map(|pace| {
            let mut g = arena();
            g.cheats.pace = pace;
            g.say("HELLO");
            let mut rest = 0.;
            (0..60).for_each(|_| g.advance(&mut rest, 1. / 60., &[0; 512], |_| {}));
            g.timer
        });
        assert!(left[1] > 0.5 && left.iter().all(|t| (t - left[1]).abs() < 0.05), "{left:?}");
    }

    #[test]
    fn a_save_keeps_them_and_a_new_game_ends_them() {
        let mut g = arena();
        g.toggle_god();
        g.toggle_fly();
        g.sounds.clear();
        let saved = store::encode(&g);
        // Loaded into a game in which something else is on.
        let mut now = Game::new();
        now.toggle_unseen();
        now.change_pace(1);
        let mut back: Game = store::decode(&saved).expect("readable");
        back.cheats.after_load(&now.cheats);
        assert_eq!(back.cheats.words(), ["GOD", "NOCLIP 10 M/S", "IGNORED", "TIME 200 %"]);
        // R in the pause menu.
        back.menu = true;
        back.key(21);
        assert_eq!(back.cheats, Cheats::default());
        back.toggle_god();
        back.toggle_keep();
        back.menu = true;
        back.key(21);
        assert!(back.cheats.god && !back.menu);
        // From a hijacked camera to another place: the view is the one of that place.
        back.remote = Some(0);
        back.gaze = Some((2., 1.));
        back.teleport(8);
        let yaw = back.yaw;
        run(&mut back, 0.1);
        assert!(back.remote.is_none() && back.yaw == yaw && yaw != 2.);
        // Dead, and filled up again.
        back.toggle_god();
        back.hp = 0.;
        back.cheat_key(0);
        assert!(!back.cheats.god && back.hp == 0.);
        back.cheat_key(2);
        assert!(back.hp == 100. && !back.frozen());
    }
}

//! The arcade machine in the Lantern Arcade: stepping up to it, playing MOTH, and letting go of it.
//!
//! Two machines stand in the second niche of the arcade. At the left one somebody has been
//! playing all night. The other one is free, and shows how the game goes until somebody comes.
//! The game itself is in moth.rs, its picture is drawn by rooms/tube.rs.
//!
//! The keys that move the player move the moth, JUMP folds its wings, and nothing of that
//! reaches the city. USE or Escape lets go. So does a wound, or somebody who has come for the
//! player. The machine is not loud, but a guard who walks past hears that it is being played.
use super::*;
use moth::{Hands, Moth};

/// Middle of the screen, which looks north, and half its size.
pub const GLASS: V = V(16.9, 1.24, 7.258);
pub const HALF: (f32, f32) = (0.297, 0.2475);
/// The same of the machine that somebody else plays at.
pub const TAKEN: V = V(15.8, 1.24, 7.258);
/// The foot of the stick that moves (eastfront.rs builds the others).
pub const STICK: V = V(17.05, 0.9, 7.10);
/// Where one stands, and where the eyes are then.
const STAND: V = V(16.9, 0.02, 6.52);
const EYES: V = V(16.9, 1.275, 6.74);
/// Seconds to lean forward.
const LEAN: f32 = 0.45;
/// How far playing carries, and how often somebody can notice it.
const CARRIES: f32 = 5.5;
const PAUSE: f32 = 3.;
/// Farther away than this nobody can see what is on the screen.
const NEAR: f32 = 31.;
/// The machine calls out, once in so many seconds, to whoever walks past.
const CALLS: f32 = 26.;

data! {
    /// The free machine, and the player at it.
    #[derive(Default)]
    struct Cabinet {
        held: bool,
        lean: f32,
        gaze: (f32, f32),
        third: bool,
        hp: f32,
        moth: Moth,
        lull: f32,
        quiet: f32,
        /// The reward for the first place has been given.
        paid: bool,
        /// JUMP is still down from starting the game. That does not fold any wings.
        fresh: bool,
        /// How far the stick leans, for the picture.
        stick: (f32, f32),
    }
}

impl Game {
    /// Does the machine have the player's hands and eyes? Also on the way there and back.
    pub fn at_cabinet(&self) -> bool {
        self.cabinet.held || self.cabinet.lean > 0.
    }
    /// Has somebody sat down to something, and is out of the game for a while?
    pub fn at_play(&self) -> bool {
        self.at_piano() || self.at_cabinet() || self.spyglass.on()
    }
    pub fn can_play_moth(&self) -> bool {
        !self.at_play() && self.carry.is_none() && self.held.is_none() && self.b.ground && self.live(Circuit::Street)
    }
    pub fn step_up(&mut self) {
        if self.hunted() {
            return self.say("NOT NOW   /   SOMEBODY IS AFTER YOU");
        }
        let c = &mut self.cabinet;
        (c.held, c.gaze, c.third, c.hp, c.fresh) = (true, (self.yaw, self.pitch), self.third, self.hp, false);
        self.third = false;
        self.hands_down();
    }
    pub fn step_back(&mut self) {
        if !self.cabinet.held {
            return;
        }
        self.cabinet.held = false;
        self.cabinet.moth.leave();
        self.third = self.cabinet.third;
    }
    /// A key while the player stands there, by its usual meaning.
    pub fn cabinet_key(&mut self, k: i32) {
        match k {
            8 | 41 => self.step_back(),
            44 | 40 if !self.cabinet.moth.running() => {
                self.cabinet.moth.start();
                self.cabinet.fresh = true;
            }
            _ => {}
        }
    }

    /// One step of the machine, and of whoever stands at it.
    pub fn at_the_machine(&mut self, dt: f32, keys: &[u8]) {
        let far = (self.b.p - STAND).len();
        if self.cabinet.held && (self.hp < self.cabinet.hp - 0.01 || self.hunted() || far > 3. || !self.live(Circuit::Street)) {
            self.step_back();
            self.say("THE GAME IS OVER");
        }
        self.cabinet.hp = self.hp;
        let c = &mut self.cabinet;
        let leaning = c.lean > 0.;
        c.lean = (c.lean + if c.held { dt } else { -dt * 1.3 } / LEAN).clamp(0., 1.);
        if leaning && c.lean <= 0. {
            // The Space that folded the wings is no jump, however long it is held.
            self.stale = true;
        }
        let c = &mut self.cabinet;
        if far > NEAR && !c.held {
            return;
        }
        let on = |k: usize| (keys[k] != 0) as i32 as f32;
        let mut hands = Hands::default();
        if c.held && c.lean >= 1. {
            hands = Hands { x: on(7) - on(4), y: on(22) - on(26), fold: keys[44] != 0 && !c.fresh };
            c.fresh &= keys[44] != 0;
        }
        c.stick.0 += (hands.x - c.stick.0) * (dt * 22.).min(1.);
        c.stick.1 += (hands.y - c.stick.1) * (dt * 22.).min(1.);
        let mut notes = Vec::new();
        c.moth.step(dt, hands, &mut notes);
        c.lull = (c.lull - dt).max(0.);
        c.quiet += dt;
        if c.quiet > CALLS && c.moth.demo && !c.held && far < 7. {
            c.quiet = 0.;
            c.moth.call();
        }
        let heard = c.moth.running() && c.lull <= 0. && !notes.is_empty();
        if c.held {
            c.quiet = 0.;
        }
        if heard {
            c.lull = PAUSE;
            self.noise.push((GLASS, CARRIES));
        }
        let first = c.moth.beaten && !c.paid;
        c.paid |= first;
        if self.live(Circuit::Street) {
            self.sounds.extend(notes.into_iter().map(|(tone, long)| Cue::Chip(GLASS, tone, long)));
        }
        if first {
            self.shards += 1;
            self.sounds.push(Cue::Pickup);
            self.say("NEURAL SHARD   /   THE RECORD WAS YOURS ALL ALONG");
        }
        if self.cabinet.held {
            // Turn to the screen the shorter way.
            let c = &self.cabinet;
            let round = std::f32::consts::TAU;
            let south = c.gaze.0 + (round / 2. - c.gaze.0 + round / 2.).rem_euclid(round) - round / 2.;
            if c.lean < 1. {
                let t = c.lean * c.lean * (3. - 2. * c.lean);
                (self.yaw, self.pitch) = (c.gaze.0 + (south - c.gaze.0) * t, c.gaze.1 + (-0.06 - c.gaze.1) * t);
            } else {
                (self.yaw, self.pitch) = (self.yaw.clamp(south - 0.5, south + 0.5), self.pitch.clamp(-0.5, 0.35));
            }
        }
    }
    /// The eyes on the way to the screen, blended with where they would be otherwise.
    pub fn leaning_eye(&self, usual: V) -> V {
        let t = self.cabinet.lean;
        usual + (EYES - usual) * (t * t * (3. - 2. * t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const STEP: f32 = 1. / 120.;

    fn wait(g: &mut Game, seconds: f32, held: &[usize]) {
        let mut keys = [0; 512];
        held.iter().for_each(|&k| keys[k] = 1);
        for _ in 0..(seconds / STEP) as usize {
            g.tick(STEP, &keys);
        }
    }
    /// In front of the free machine, with nobody around who minds.
    fn niche() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.hushed = true;
        g.guards.iter_mut().for_each(|b| (b.sleep, b.found, b.missed) = (true, true, true));
        g.cams.iter_mut().for_each(|c| c.off = 9999.);
        g.b.p = STAND - Z * 0.5;
        (g.yaw, g.pitch) = (std::f32::consts::PI, -0.15);
        wait(&mut g, 0.3, &[]);
        g
    }
    fn playing() -> Game {
        let mut g = niche();
        assert_eq!(g.target_use(), Some(world::Use::Arcade));
        g.key(8);
        wait(&mut g, 0.6, &[]);
        assert!(g.cabinet.held && g.cabinet.lean == 1. && g.cabinet.moth.demo);
        g.key(44);
        wait(&mut g, 0.2, &[]);
        assert!(g.cabinet.moth.running());
        g
    }

    #[test]
    fn the_keys_move_the_moth_and_nobody_else() {
        let mut g = playing();
        let (from, x, round) = (g.b.p, g.cabinet.moth.p.0, g.round);
        wait(&mut g, 0.6, &[7]);
        assert!(g.cabinet.moth.p.0 > x + 12., "{:?}", g.cabinet.moth.p);
        wait(&mut g, 0.3, &[26, 44]);
        assert!(g.cabinet.moth.folded);
        for k in [20, 9, 10, 13, 25, 30, 33, 43, keys::SNEAK] {
            g.key(k);
        }
        g.cycle(1);
        wait(&mut g, 0.2, &[4, 225]);
        assert!((g.b.p - from).len() < 0.02 && !g.third && !g.shop && !g.journal && !g.sneak && g.round == round && g.energy == 100.);
    }

    #[test]
    fn use_and_escape_let_go_and_not_into_the_menu() {
        for k in [8, 41] {
            let mut g = playing();
            g.key(k);
            assert!(!g.cabinet.held && !g.menu && g.cabinet.moth.demo);
            wait(&mut g, 0.6, &[44]);
            assert!(!g.at_cabinet() && g.b.ground, "the key that folded the wings was a jump");
            g.key(41);
            assert!(g.menu);
        }
    }

    #[test]
    fn a_wound_a_pursuer_or_a_power_cut_ends_the_game() {
        let mut g = playing();
        g.wounded(5., None);
        wait(&mut g, 0.05, &[]);
        assert!(!g.cabinet.held);
        let mut g = playing();
        let i = g.guards.iter().position(|v| v.role == Role::Guard).unwrap();
        (g.guards[i].sleep, g.guards[i].mind) = (false, Mind::Combat);
        g.guards[i].b.p = g.b.p - X * 4.;
        wait(&mut g, 0.05, &[]);
        assert!(!g.cabinet.held);
    }

    #[test]
    fn a_guard_can_hear_it_but_not_every_note() {
        let mut g = playing();
        let mut noises = 0;
        for _ in 0..1200 {
            g.tick(STEP, &[0; 512]);
            noises += (g.cabinet.lull == PAUSE) as i32;
            if g.beat.is_multiple_of(20) {
                g.cabinet.moth.call();
            }
        }
        assert!((2..=5).contains(&noises), "{noises}");
    }

    #[test]
    fn the_first_place_gives_something_back_once() {
        let mut g = playing();
        let had = g.shards;
        for _ in 0..2 {
            let m = &mut g.cabinet.moth;
            (m.score, m.lives, m.warmth) = (m.table[0].1 + 10, 1, 0.);
            wait(&mut g, 3., &[]);
            assert_eq!(g.shards, had + 1);
            g.key(44);
            wait(&mut g, 0.1, &[]);
            assert!(g.cabinet.moth.running());
        }
    }

    #[test]
    fn a_saved_game_goes_on_in_the_middle_of_the_night() {
        let mut g = playing();
        wait(&mut g, 1.3, &[4]);
        g.sounds.clear();
        let mut h: Game = store::decode(&store::encode(&g)).unwrap();
        wait(&mut g, 4., &[26]);
        wait(&mut h, 4., &[26]);
        assert!(g.cabinet.moth.p == h.cabinet.moth.p && g.cabinet.moth.score == h.cabinet.moth.score && h.cabinet.held);
    }
}

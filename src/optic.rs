//! The lens in the mask: hold USE and turn the wheel to look closer, up to eight times.
//!
//! The wheel chooses a step, the glass glides there, and letting go of USE folds it away.
//! Everything that needs both eyes or throws the head about folds it away as well: a cut
//! of the blade, a grip, a climb, a wound, aiming a Glitch, a menu. Firing is allowed and
//! goes exactly where the lens looks.
//!
//! USE has a life of its own, so there is one rule about who gets the key. What only picks
//! something up or moves a door happens at the press, as ever. Everything that puts down,
//! switches, breaks or pays waits until the key comes up, or until it has been down for
//! almost half a second, and does not happen at all if the wheel was turned meanwhile. And
//! a door that this very press has set in motion swings back.
//!
//! `Game::optic` says how far the module is in front of the eye, 0..1. The mask of the
//! body and the arms look only at that number. The picture is oculus.rs.
use super::world::Use;
use super::*;

/// The steps of the wheel.
pub const STEPS: [f32; 8] = [1., 1.5, 2., 3., 4., 5., 6., 8.];
/// The first turn of the wheel goes here at once: less is not worth a lens.
const FIRST: usize = 2;
/// How fast the glass glides, in doublings, on the way in and home.
const GLIDE: (f32, f32) = (15., 24.);
/// Seconds until the module is in front of the eye, and until it is folded away.
const SWING: (f32, f32) = (0.17, 0.20);
/// So long USE can be down before it does what waits.
const PATIENCE: f32 = 0.45;
/// A door that was pushed so many seconds ago still belongs to the same press.
const SECOND_THOUGHT: f32 = 1.;

data! {
    #[derive(Debug, Default)]
    struct Oculus {
        /// The step that is chosen, and how many times closer everything looks now, less one:
        /// so that nothing at all is a plain look.
        step: usize,
        closer: f32,
        /// USE is down since so many seconds, if it is, and the wheel was turned since.
        down: Option<f32>,
        turned: bool,
        /// Something waits for the key to come up.
        later: bool,
        /// The door this press has moved, and how long it wanted to stay open before that.
        door: Option<(usize, f32)>,
        /// Seconds since the last turn, for the display.
        still: f32,
    }
}
impl Oculus {
    /// How many times closer: 1 is the naked eye.
    pub fn power(&self) -> f32 {
        1. + self.closer
    }
    /// On its way back into the mask, or there already.
    pub fn folds(&self) -> bool {
        self.step == 0
    }
    /// Seconds since the wheel last chose another step.
    pub fn still(&self) -> f32 {
        self.still
    }
}

/// Things that wait until the key comes up.
fn waits(what: Use) -> bool {
    !matches!(what, Use::Take(_) | Use::Grasp(_) | Use::Door(_))
}

impl Game {
    /// The key for USE goes down.
    pub fn use_pressed(&mut self) {
        let what = self.target_use();
        self.oculus.down = Some(0.);
        (self.oculus.turned, self.oculus.door) = (false, None);
        self.oculus.later = what.is_some_and(waits);
        if self.oculus.later {
            return;
        }
        if let Some(Use::Door(i)) = what {
            self.oculus.door = Some((i, self.doors[i].hold));
        }
        self.interact();
    }
    /// The wheel, one notch up (1) or down (-1). With USE down it belongs to the lens, and
    /// otherwise it chooses the next round.
    pub fn wheel(&mut self, up: i32) {
        if self.oculus.down.is_none() {
            return if self.cheats.fly { self.change_speed(up) } else { self.cycle(-up) };
        }
        let o = &mut self.oculus;
        (o.turned, o.later) = (true, false);
        if let Some((i, hold)) = o.door.take() {
            if o.down.is_some_and(|t| t < SECOND_THOUGHT) {
                self.doors[i].hold = hold;
            }
        }
        if !self.eye_is_free() {
            return;
        }
        let o = &mut self.oculus;
        let was = o.step;
        o.step = match (up.signum(), was) {
            (1, 0) => FIRST,
            (1, _) => (was + 1).min(STEPS.len() - 1),
            (-1, _) => was.saturating_sub(1),
            _ => was,
        };
        if o.step == was {
            return;
        }
        o.still = 0.;
        self.sounds.push(match (was, o.step) {
            (0, _) => Cue::Optic(true),
            (_, 0) => Cue::Optic(false),
            (_, n) => Cue::Zoom(n),
        });
    }
    /// Is there an eye for the lens? Not while the arms or the whole body are busy.
    fn eye_is_free(&self) -> bool {
        !(self.slash > 0. || self.hit > 0. || self.aim || self.block || self.grab.is_some() || self.pounce.is_some()
            || self.haul.is_some() || self.windup.is_some() || self.mantle.is_some() || self.climber.on.is_some()
            || self.climber.line.is_some() || self.grapple.pulls() || self.remote.is_some() || self.staged() || self.slays()
            || self.at_piano() || self.warp.1 > 0. || self.frozen())
    }
    /// Put the glass away. It takes a moment to fold.
    fn fold(&mut self) {
        if self.oculus.step > 0 {
            self.oculus.step = 0;
            self.sounds.push(Cue::Optic(false));
        }
    }
    /// At once: a menu, or the player is somebody else for a while. Whatever waited for the
    /// key is forgotten with it.
    pub fn fold_now(&mut self) {
        self.oculus = Oculus::default();
        self.optic = 0.;
    }
    /// One step of the player's own time.
    pub fn look_closer(&mut self, dt: f32, keys: &[u8]) {
        if let Some(t) = self.oculus.down {
            let up = keys[8] == 0;
            if self.oculus.later {
                // To put something down is the one thing that has all the time in the world.
                let patient = matches!(self.target_use(), Some(Use::Drop));
                if up || t > PATIENCE && !patient {
                    self.oculus.later = false;
                    self.interact();
                }
            }
            self.oculus.down = if up { None } else { Some(t + dt) };
        }
        if self.oculus.down.is_none() || !self.eye_is_free() {
            self.fold();
        }
        let o = &mut self.oculus;
        o.still += dt;
        let goal = STEPS[o.step];
        let pace = if goal > o.power() { GLIDE.0 } else { GLIDE.1 };
        // Even in doublings: from 1 to 2 looks as far as from 4 to 8.
        let now = o.power();
        let next = now * (goal / now).powf(1. - (-pace * dt).exp());
        o.closer = if (next - goal).abs() < 0.003 * goal { goal - 1. } else { next - 1. };
        // The module stays until the glass is nearly back.
        let there = o.step > 0 || o.closer > 0.35;
        let by = if there { dt / SWING.0 } else { -dt / SWING.1 };
        self.optic = (self.optic + by).clamp(0., 1.);
    }
    /// What the middle of the lens rests on: metres, and who it is.
    pub fn sighted(&self) -> (f32, Option<usize>) {
        let (e, d) = (self.eye(), self.dir());
        let far = wall(&self.scene(), e, d);
        let who = (0..self.guards.len())
            .map(|i| (self.figure(i).ray(e, d), i))
            .filter(|(t, _)| *t < far)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        who.map_or((far, None), |(t, i)| (t, Some(i)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    const USE: usize = 8;

    impl Game {
        /// Time passes with these keys down.
        fn stare(&mut self, seconds: f32, keys: &[usize]) {
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            for _ in 0..(seconds / DT).round() as usize {
                self.tick(DT, &down);
            }
        }
        /// USE goes down and the wheel turns.
        fn closer(&mut self, notches: i32) {
            self.key(8);
            self.stare(0.05, &[USE]);
            (0..notches.abs()).for_each(|_| self.wheel(notches));
            self.stare(1., &[USE]);
        }
    }
    /// Alone in the street, far from anything one could use.
    fn street() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        g.b.p = V(0., 0.02, 8.);
        g.stare(0.3, &[]);
        assert_eq!(g.target_use(), None);
        g
    }

    #[test]
    fn the_wheel_zooms_only_while_use_is_down_and_leaves_the_round_alone() {
        let mut g = street();
        let round = g.round;
        g.wheel(1);
        assert!(g.round != round && g.optic == 0., "without USE it chooses a round");
        let round = g.round;
        g.closer(1);
        assert!(g.oculus.power() == 2. && g.optic == 1. && g.round == round);
        (0..20).for_each(|_| g.wheel(1));
        g.stare(1., &[USE]);
        assert!(g.oculus.power() == 8. && g.round == round);
        // Back to nothing with the wheel alone, and further down there is nothing.
        (0..20).for_each(|_| g.wheel(-1));
        g.stare(1., &[USE]);
        assert!(g.oculus.power() == 1. && g.optic == 0. && g.round == round);
    }

    #[test]
    fn letting_go_of_use_brings_the_naked_eye_back_quickly_and_without_a_jump() {
        let mut g = street();
        g.closer(9);
        let (mut last, mut steps) = (g.oculus.power(), 0);
        while g.optic > 0. {
            g.stare(DT, &[]);
            let now = g.oculus.power();
            assert!(now <= last && last / now < 1.6, "{last} to {now}");
            (last, steps) = (now, steps + 1);
            assert!(steps < 60, "it takes more than half a second");
        }
        assert_eq!(g.oculus.power(), 1.);
    }

    #[test]
    fn a_door_that_was_only_in_the_way_swings_back_and_a_plain_press_opens_it() {
        let door = level().doors.iter().position(|d| d.lock == Lock::Free).unwrap();
        let before = |zoom: bool| {
            let mut g = street();
            let shut = g.doors[door].shut;
            let ahead = if shut.h.0 < shut.h.2 { X } else { Z };
            g.b.p = shut.p - Y * (shut.h.1 - 0.02) + ahead * 1.3;
            let to = (g.doors[door].shut.p - g.eye()).unit();
            (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
            g.stare(DT, &[]);
            assert_eq!(g.target_use(), Some(Use::Door(door)));
            g.key(8);
            assert!(g.doors[door].hold > 0., "a door answers at the press");
            if zoom {
                g.stare(0.2, &[USE]);
                g.wheel(1);
                g.stare(1.2, &[USE]);
                assert!(g.optic == 1.);
            } else {
                g.stare(1.4, &[]);
            }
            g.doors[door].open
        };
        assert!(before(false) > 0.9 && before(true) < 0.05);
    }

    #[test]
    fn whoever_carries_somebody_puts_them_down_with_a_tap_and_not_by_looking_closer() {
        let mut g = street();
        g.guards[0].sleep = true;
        g.carry = Some(0);
        assert_eq!(g.target_use(), Some(Use::Drop));
        g.closer(3);
        assert!(g.optic == 1. && g.carry.is_some());
        g.stare(1., &[]);
        assert!(g.carry.is_some(), "put down by zooming");
        // However long USE is down, nothing falls before it comes up.
        g.key(8);
        g.stare(1., &[USE]);
        assert!(g.carry.is_some());
        g.stare(DT, &[]);
        assert!(g.carry.is_none());
    }

    #[test]
    fn nothing_is_bought_or_switched_while_the_wheel_turns() {
        for zoom in [true, false] {
            let mut g = street();
            let unit = vending::machines().next().unwrap();
            let front = vending::front(unit);
            let away = unit.at(0., 0., 1.) - unit.at(0., 0., 0.);
            g.b.p = V(front.0, unit.at.1 + 0.02, front.2) + away * 1.1;
            let to = (front - g.eye()).unit();
            (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
            g.stare(DT, &[]);
            assert!(matches!(g.target_use(), Some(Use::Vend(_))), "{:?}", g.target_use());
            g.credits = 500;
            g.key(8);
            if zoom {
                g.stare(0.1, &[USE]);
                g.wheel(1);
            }
            g.stare(0.2, &[USE]);
            g.stare(0.5, &[]);
            assert_eq!(g.credits < 500, !zoom);
        }
    }

    #[test]
    fn a_cut_a_wound_a_glitch_a_climb_and_a_menu_fold_the_lens_away() {
        let ends: [(&str, fn(&mut Game)); 6] = [
            ("cut", |g| g.attack(true)),
            ("wound", |g| g.wounded(9., None)),
            ("aim", |g| g.aim = true),
            ("climb", |g| g.mantle = Some((g.b.p + Y, false))),
            ("menu", |g| {
                g.key(41);
                assert!(g.optic == 0. && g.oculus.power() == 1., "at once");
                g.key(41);
            }),
            ("death", |g| g.wounded(999., None)),
        ];
        for (name, end) in ends {
            let mut g = street();
            g.closer(5);
            assert_eq!(g.optic, 1.);
            end(&mut g);
            g.stare(0.6, &[USE]);
            assert!(g.optic == 0. && g.oculus.power() == 1., "{name}: {} {:?}", g.optic, g.oculus);
        }
    }

    #[test]
    fn a_round_fired_through_the_lens_hits_what_is_in_the_middle_of_it() {
        let mut g = street();
        g.closer(9);
        // Half a metre beside the chest of somebody forty metres away, and then on it.
        let to = g.eye() + g.dir() * 30.;
        g.guards[0].b.p = V(to.0, 0.02, to.2);
        for (aside, hit) in [(1.0, false), (0., true)] {
            let q = g.guards[0].b.p + Y * 1.2 + g.right() * aside;
            let d = (q - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
            assert_eq!(g.sighted().1.is_some(), hit);
            let hp = g.guards[0].hp;
            g.cool = 0.;
            g.attack(false);
            assert_eq!(g.guards[0].hp < hp, hit);
            g.stare(DT, &[USE]);
            assert!(g.optic == 1., "firing is allowed");
        }
    }

    #[test]
    fn a_game_saved_behind_the_lens_goes_on_with_it_and_folds_it_without_the_key() {
        let mut g = street();
        g.closer(4);
        g.sounds.clear();
        let mut other: Game = store::decode(&store::encode(&g)).unwrap();
        assert!(other.oculus.power() == g.oculus.power() && other.optic == 1.);
        other.stare(0.6, &[]);
        assert!(other.optic == 0. && other.oculus.power() == 1.);
    }
}

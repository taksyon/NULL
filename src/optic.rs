//! The lens in the mask: hold SPRINT and turn the wheel to look closer, up to eight times.
//!
//! The wheel chooses a step, the glass glides there, and letting go of SPRINT folds it away.
//! Everything that needs both eyes or throws the head about folds it away as well: a cut
//! of the blade, a grip, a climb, a slide, a wound, aiming a Glitch, a menu.
//!
//! It is the scope of the launcher. The middle of the glass is the crosshair: a round goes
//! exactly there, at every step of the wheel and every distance, and firing does not fold
//! the lens. The arm is up already, so the round leaves at once (trigger.rs).
//!
//! Nobody runs while they look through it. Whoever turns the wheel on the run slows down to
//! a stroll, and does not run on before SPRINT has been let go and pressed again.
//!
//! `Game::optic` says how far the module is in front of the eye, 0..1. The mask of the
//! body and the arms look only at that number. The picture is oculus.rs.
use super::*;

/// The steps of the wheel.
pub const STEPS: [f32; 8] = [1., 1.5, 2., 3., 4., 5., 6., 8.];
/// The first turn of the wheel goes here at once: less is not worth a lens.
const FIRST: usize = 2;
/// How fast the glass glides, in doublings, on the way in and home.
const GLIDE: (f32, f32) = (15., 24.);
/// Seconds until the module is in front of the eye, and until it is folded away.
const SWING: (f32, f32) = (0.17, 0.20);
/// Metres per second behind the lens.
pub const STROLL: f32 = 2.6;

data! {
    #[derive(Debug, Default)]
    struct Oculus {
        /// The step that is chosen, and how many times closer everything looks now, less one:
        /// so that nothing at all is a plain look.
        step: usize,
        closer: f32,
        /// SPRINT is down, and it has opened the lens since: it does not make anybody run any
        /// more.
        down: bool,
        spent: bool,
        /// Seconds since the last turn, for the display.
        still: f32,
    }
}
impl Oculus {
    /// How many times closer: 1 is the naked eye.
    pub fn power(&self) -> f32 {
        1. + self.closer
    }
    /// For tests: open, and that many times closer.
    #[cfg(test)]
    pub fn set_to(zoom: f32) -> Self {
        Self { step: 1, closer: zoom - 1., ..Self::default() }
    }
    /// On its way back into the mask, or there already.
    pub fn folds(&self) -> bool {
        self.step == 0
    }
    /// Seconds since the wheel last chose another step.
    pub fn still(&self) -> f32 {
        self.still
    }
    /// SPRINT belongs to the lens until it is let go.
    pub fn walks(&self) -> bool {
        self.spent
    }
    /// Somebody looks through it and takes care not to shake.
    pub fn steady(&self) -> bool {
        self.step > 0
    }
}

impl Game {
    /// The wheel, one notch up (1) or down (-1). With SPRINT down it belongs to the lens, and
    /// otherwise it chooses the next round. At the piano and in flight it has work of its own.
    pub fn wheel(&mut self, up: i32) {
        if self.cheats.fly {
            return self.change_speed(up);
        }
        if self.spyglass.on() {
            // Any key takes the eye off the spyglass, and so does this one. The round stays.
            return self.spy_key();
        }
        if !self.oculus.down || self.at_play() {
            return self.cycle(-up);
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
        (o.still, o.spent) = (0., true);
        self.sounds.push(match (was, o.step) {
            (0, _) => Cue::Optic(true),
            (_, 0) => Cue::Optic(false),
            (_, n) => Cue::Zoom(n),
        });
    }
    /// Is there an eye for the lens? Not while the arms or the whole body are busy. A slide
    /// is the whole body: the head comes down and tilts, and the ground goes by at a run.
    fn eye_is_free(&self) -> bool {
        !(self.slash > 0. || self.hit > 0. || self.aim || self.block || self.grab.is_some() || self.pounce.is_some()
            || self.haul.is_some() || self.windup.is_some() || self.mantle.is_some() || self.climber.on.is_some()
            || self.climber.line.is_some() || self.grapple.pulls() || self.remote.is_some() || self.staged() || self.slays()
            || self.at_play() || self.warp.1 > 0. || self.frozen() || self.slide > 0.)
    }
    /// Put the glass away. It takes a moment to fold.
    fn fold(&mut self) {
        if self.oculus.step > 0 {
            self.oculus.step = 0;
            self.sounds.push(Cue::Optic(false));
        }
    }
    /// At once: a menu, or the player is somebody else for a while. A shot whose fist is not
    /// closed yet is forgotten with it, and so is a cut that waits for its turn.
    pub fn fold_now(&mut self) {
        self.trigger = Default::default();
        self.poise.cuts.asked = false;
        self.oculus = Oculus::default();
        self.optic = 0.;
    }
    /// One step of the player's own time.
    pub fn look_closer(&mut self, dt: f32, keys: &[u8]) {
        self.oculus.down = keys[225] != 0;
        self.oculus.spent &= self.oculus.down;
        if self.spyglass.on() {
            // The spyglass borrows the lens (spyglass.rs).
            self.oculus.step = spyglass::STEP;
        } else if !self.oculus.down || !self.eye_is_free() || self.spyglass.leaves() {
            // The spyglass gives the lens back folded, also to somebody who holds SPRINT.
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
    use super::world::Use;
    use super::*;
    const DT: f32 = 1. / 120.;
    const SPRINT: usize = 225;

    impl Game {
        /// Time passes with these keys down.
        fn stare(&mut self, seconds: f32, keys: &[usize]) {
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            for _ in 0..(seconds / DT).round() as usize {
                self.tick(DT, &down);
            }
        }
        /// SPRINT goes down and the wheel turns.
        fn closer(&mut self, notches: i32) {
            self.stare(0.05, &[SPRINT]);
            (0..notches.abs()).for_each(|_| self.wheel(notches));
            self.stare(1., &[SPRINT]);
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
    fn the_wheel_zooms_only_while_sprint_is_down_and_leaves_the_round_alone() {
        let mut g = street();
        let round = g.round;
        g.wheel(1);
        assert!(g.round != round && g.optic == 0., "without SPRINT it chooses a round");
        let round = g.round;
        g.closer(1);
        assert!(g.oculus.power() == 2. && g.optic == 1. && g.round == round);
        (0..20).for_each(|_| g.wheel(1));
        g.stare(1., &[SPRINT]);
        assert!(g.oculus.power() == 8. && g.round == round);
        // Back to nothing with the wheel alone, and further down there is nothing.
        (0..20).for_each(|_| g.wheel(-1));
        g.stare(1., &[SPRINT]);
        assert!(g.oculus.power() == 1. && g.optic == 0. && g.round == round);
    }

    #[test]
    fn letting_go_of_sprint_brings_the_naked_eye_back_quickly_and_without_a_jump() {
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
    fn use_acts_at_the_press_again_even_with_somebody_on_the_shoulder() {
        let mut g = street();
        g.guards[0].sleep = true;
        g.carry = Some(0);
        assert_eq!(g.target_use(), Some(Use::Drop));
        // Looking closer has nothing to do with it any more.
        g.closer(3);
        assert!(g.optic == 1. && g.carry.is_some());
        g.key(8);
        assert!(g.carry.is_none());
    }

    #[test]
    fn whoever_turns_the_wheel_on_the_run_strolls_until_sprint_is_pressed_anew() {
        const W: usize = 26;
        let mut g = street();
        g.stare(0.8, &[W, SPRINT]);
        let speed = |g: &Game| g.b.v.flat().len();
        assert!(speed(&g) > 7.);
        g.wheel(1);
        g.stare(0.5, &[W, SPRINT]);
        assert!(g.optic == 1. && speed(&g) < STROLL + 0.1, "{}", speed(&g));
        // Back to the naked eye with the wheel alone: at an ordinary pace, not on the run.
        (0..3).for_each(|_| g.wheel(-1));
        g.stare(0.4, &[W, SPRINT]);
        assert!(g.optic == 0. && (4.9..5.2).contains(&speed(&g)), "{}", speed(&g));
        g.stare(DT, &[W]);
        g.stare(0.5, &[W, SPRINT]);
        assert!(speed(&g) > 7.);
    }

    #[test]
    fn in_flight_and_at_the_piano_the_wheel_keeps_its_own_work() {
        let mut g = street();
        g.toggle_fly();
        g.stare(0.1, &[SPRINT]);
        let round = g.round;
        g.wheel(1);
        g.stare(0.3, &[SPRINT]);
        assert!(g.optic == 0. && g.round == round);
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
            g.stare(0.6, &[SPRINT]);
            assert!(g.optic == 0. && g.oculus.power() == 1., "{name}: {} {:?}", g.optic, g.oculus);
        }
    }

    #[test]
    fn the_wheel_does_not_open_the_lens_in_the_middle_of_a_slide_and_the_run_goes_on_after_it() {
        let mut g = street();
        g.stare(0.1, &[SPRINT]);
        g.slide = 0.5;
        g.wheel(1);
        assert!(g.oculus.step == 0 && !g.oculus.spent, "the lens opened in a slide: {:?}", g.oculus);
        g.slide = 0.;
        g.wheel(1);
        assert!(g.oculus.step > 0, "after the slide the wheel opens the lens again");
    }

    /// The middle of the lens in the picture that is drawn: a place and a direction. With the
    /// head at rest this has to be the line of the shot.
    fn middle(g: &Game) -> (V, V) {
        let (e, yaw, pitch, _) = g.sight();
        (e, V(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()))
    }

    #[test]
    fn at_eight_times_every_round_lands_where_the_middle_of_the_lens_points() {
        const CROUCH: usize = 224;
        // Standing, crouched, and leaning to both sides.
        for (pose, keys) in [("standing", &[][..]), ("crouched", &[CROUCH]), ("leaning left", &[29]), ("leaning right", &[27])] {
            for metres in [10., 20., 40., 60., 78.] {
                for round in [0, SEDATIVE] {
                    let mut g = crate::tests::arena();
                    g.b.p = V(0., 0.02, 39.);
                    g.round = round;
                    g.toggle_unseen();
                    let held: Vec<usize> = keys.iter().copied().chain([SPRINT]).collect();
                    g.stare(0.6, &held);
                    (0..9).for_each(|_| g.wheel(1));
                    g.stare(1., &held);
                    assert_eq!((g.oculus.power(), g.optic), (8., 1.));
                    // The edge of a shoulder at that distance: once just on it, once just beside.
                    let far = g.eye() - Z * metres;
                    g.guards[1].b.p = V(far.0, g.b.p.1, far.2);
                    let chest = g.guards[1].b.p + Y * 1.2;
                    let on = |g: &mut Game, aside: f32| {
                        let d = (chest + X * aside - g.eye()).unit();
                        (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
                        g.figure(1).ray(g.eye(), g.dir()) < 81.
                    };
                    let edge = (0..100).map(|i| i as f32 * 0.01).find(|a| !on(&mut g, *a)).unwrap();
                    for (aside, hit) in [(edge + 0.03, false), (edge - 0.03, true)] {
                        on(&mut g, aside);
                        let (e, d) = middle(&g);
                        assert!((e - g.eye()).len() < 1e-4 && d.dot(g.shot()) > 1. - 1e-6, "{pose}: the head has moved");
                        assert_eq!(g.sighted().1.is_some(), hit, "{pose} {metres} m, {aside} aside");
                        let hp = g.guards[1].hp;
                        g.cool = 0.;
                        g.fire();
                        let hurt = g.guards[1].hp < hp || g.guards[1].sleep;
                        assert_eq!(hurt, hit, "{pose}, round {round}, {metres} m, {aside} aside");
                    }
                    g.stare(DT, &held);
                    assert!(g.optic == 1., "firing is allowed");
                }
            }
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

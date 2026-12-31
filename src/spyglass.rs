//! The spyglass in the penthouse: USE puts an eye to it, and any key takes it away again.
//!
//! Voss keeps a telescope at his west window, and it does not point at the stars. Whoever steps up
//! to it and presses USE sees what he looks at in the evenings: the old houses across the alley,
//! window by window. The picture is the one the lens in the mask makes (optic.rs, oculus.rs): the
//! spyglass borrows it, five times closer, and gives it back.
//!
//! The view is fixed. The eye moves to the far end of the tube, just outside the pane, so that the
//! drops on the glass a metre in front of it are not in the picture: a telescope does not see
//! them either. The body stays where it stands and can be seen and shot there, which is why the
//! first hit, the first guard who gives chase or any key ends the look at once.
use crate::level::plans::penthouse::SPYGLASS;
use crate::*;

/// Where the picture is taken from, and where it looks: a little south of west and level, at
/// the lit windows and the lanterns of the houses on the other side of the alley.
pub const EYE: V = V(-11.5, 26.42, -49.6);
pub const VIEW: (f32, f32) = (262., 0.5);
/// The step of the lens that the spyglass uses (optic.rs): five times closer.
pub const STEP: usize = 5;
/// Seconds from the own eyes to the glass.
const LEAN: f32 = 0.3;
pub const LINE: &str = "ACROSS THE ALLEY   /   HE KNOWS WHICH WINDOWS HAVE SOLD ALREADY";

data! {
    /// The player at the spyglass.
    #[derive(Debug, Default)]
    struct Spyglass {
        /// An eye is on it.
        on: bool,
        /// From the own eyes, 0, to the glass, 1.
        lean: f32,
        /// Where the player looked before, and whether from behind.
        gaze: (f32, f32),
        third: bool,
        /// Health at the last look. Less of it ends this.
        hp: f32,
        /// Has anybody looked through it in this mission?
        seen: bool,
    }
}

impl Spyglass {
    pub fn on(&self) -> bool {
        self.on
    }
    /// The eye is on its way back from it.
    pub fn leaves(&self) -> bool {
        !self.on && self.lean > 0.
    }
    pub fn seen(&self) -> bool {
        self.seen
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

impl Game {
    /// Where USE has to aim: the small end of the tube.
    pub fn spyglass_at() -> V {
        SPYGLASS + Y * 1.4
    }
    /// It is offered to empty hands, and not to somebody who is being chased.
    pub fn can_spy(&self) -> bool {
        !self.at_play() && self.carry.is_none() && self.held.is_none() && self.b.ground && self.spyglass.lean <= 0.
    }
    /// USE: put an eye to it.
    pub fn spy(&mut self) {
        if self.hunted() {
            return self.say("NOT NOW   /   SOMEBODY IS AFTER YOU");
        }
        let s = &mut self.spyglass;
        (s.on, s.seen, s.gaze, s.third, s.hp) = (true, true, (self.yaw, self.pitch), self.third, self.hp);
        self.third = false;
        self.hands_down();
        self.say(LINE);
    }
    /// Any key at all, or a button of the mouse: the eyes come back.
    pub fn spy_key(&mut self) {
        if self.spyglass.on {
            self.spyglass.on = false;
            self.third = self.spyglass.third;
            if self.msg == LINE {
                self.timer = self.timer.min(0.4);
            }
        }
    }
    /// One step: towards the glass or back, and the look is held where the tube points.
    pub fn spying(&mut self, dt: f32) {
        if self.spyglass.on && (self.hp < self.spyglass.hp - 0.01 || self.hunted() || self.hp <= 0.) {
            self.spy_key();
        }
        self.spyglass.hp = self.hp;
        let s = &mut self.spyglass;
        if !s.on && s.lean <= 0. {
            return;
        }
        s.lean = (s.lean + if s.on { dt } else { -dt * 1.5 } / LEAN).clamp(0., 1.);
        let t = ease(s.lean);
        // The way round that is shorter from where the player looked.
        let round = std::f32::consts::TAU;
        let to = s.gaze.0 + (VIEW.0.to_radians() - s.gaze.0 + round / 2.).rem_euclid(round) - round / 2.;
        self.yaw = s.gaze.0 + (to - s.gaze.0) * t;
        self.pitch = s.gaze.1 + (VIEW.1.to_radians() - s.gaze.1) * t;
    }
    /// The eyes on the way to the glass, blended with where they would be otherwise.
    pub fn spy_eye(&self, usual: V) -> V {
        // Time stops for the dead, and the last picture is not one from outside the window.
        if self.hp <= 0. {
            return usual;
        }
        usual + (EYE - usual) * ease(self.spyglass.lean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1. / 120.;

    /// The player in front of the spyglass, alone in the penthouse.
    fn stage() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.hushed = true;
        g.guards.truncate(1);
        g.guards[0].b.p = V(0., 0.3, -40.);
        g.b.p = SPYGLASS + X * 0.9;
        let to = Game::spyglass_at() - (g.b.p + Y * 1.62);
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), (to.1 / to.len()).asin());
        wait(&mut g, 0.3);
        g
    }
    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / TICK) as usize {
            g.tick(TICK, &[0; 512]);
        }
    }

    #[test]
    fn use_at_the_spyglass_looks_through_it_and_any_key_gives_the_eyes_back() {
        let mut g = stage();
        assert_eq!(g.target_use(), Some(world::Use::Spy), "nothing to look through at {:?}", g.b.p);
        let (stood, looked) = (g.b.p, (g.yaw, g.pitch));
        g.key(8);
        assert!(g.spyglass.on() && g.at_play() && g.msg == LINE);
        wait(&mut g, 1.2);
        // The lens is out and five times closer, the eye is at the far end of the tube, outside.
        assert!((g.oculus.power() - optic::STEPS[STEP]).abs() < 0.05, "{}", g.oculus.power());
        assert!(g.optic > 0.99 && (g.eye() - EYE).len() < 0.01, "{:?}", g.eye());
        assert!((g.yaw.to_degrees().rem_euclid(360.) - VIEW.0).abs() < 0.1 && (g.pitch.to_degrees() - VIEW.1).abs() < 0.1);
        // The body has not moved, and held keys do not move it: W is down for a second.
        let mut keys = [0; 512];
        keys[26] = 1;
        for _ in 0..120 {
            g.tick(TICK, &keys);
        }
        assert!((g.b.p - stood).len() < 0.01, "walked off to {:?}", g.b.p);
        // Any key ends it: here the one for a jump.
        g.key(44);
        assert!(!g.spyglass.on() && g.spyglass.seen());
        wait(&mut g, 0.6);
        assert!(g.oculus.folds() && g.optic < 0.01 && !g.at_play());
        assert!((g.eye() - (g.b.p + Y * 1.62)).len() < 0.2, "the eyes stayed outside: {:?}", g.eye());
        assert!((g.yaw - looked.0).abs() < 0.01 && (g.pitch - looked.1).abs() < 0.01);
        assert_eq!(g.target_use(), Some(world::Use::Spy));
    }

    #[test]
    fn a_hit_takes_the_eye_off_the_spyglass() {
        let mut g = stage();
        g.key(8);
        wait(&mut g, 0.5);
        g.hp -= 10.;
        wait(&mut g, 0.02);
        assert!(!g.spyglass.on());
    }

    /// The far end of the tube is outside the west pane of the house, above the terrace and
    /// below the edge of its roof, with nothing in front of it for thirty metres.
    #[test]
    fn the_picture_of_the_spyglass_is_taken_outside_the_pane_with_a_free_view() {
        let l = level::level();
        let (yaw, pitch) = (VIEW.0.to_radians(), VIEW.1.to_radians());
        let dir = V(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
        assert!(EYE.0 < -11.2 && EYE.0 > -12.5 && (EYE.2 - SPYGLASS.2).abs() < 1.);
        for i in 0..300 {
            let p = EYE + dir * (i as f32 * 0.1);
            let inside = |b: &Block| (p - b.p).0.abs() < b.h.0 && (p - b.p).1.abs() < b.h.1 && (p - b.p).2.abs() < b.h.2;
            assert!(!l.w.iter().any(inside), "something is in front of the spyglass at {p:?}");
        }
    }

    /// The state goes into the save file like everything else.
    #[test]
    fn a_look_through_the_spyglass_survives_saving() {
        let mut s = Spyglass::default();
        (s.on, s.lean, s.gaze, s.seen) = (true, 0.5, (1., -0.25), true);
        let mut bytes = Vec::new();
        s.put(&mut bytes);
        let back = Spyglass::get(&mut &bytes[..]).expect("it does not load");
        assert!(back.on && back.seen && back.lean == 0.5 && back.gaze == (1., -0.25));
    }
}

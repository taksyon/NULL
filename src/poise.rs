//! What the player's own body is doing, beyond the legs.
//!
//! [`Motion`] picks one act for the whole body, which is enough for a guard. The
//! player can sprint, swing the blade and look up all at once. This file keeps
//! track of those extra layers: when the last cut began, how far the arm is
//! raised, which way the hips point. src/hero.rs turns the numbers into a pose.
//!
//! Like `Motion` this advances once per fixed step and never feeds back into the
//! rules or the physics.
use super::*;

data! {
    /// Timers count up from the moment something happened. Weights ease between
    /// 0 and 1.
    #[derive(Copy)]
    struct Poise {
        /// Seconds of animation played so far.
        clock: f32,
        /// Seconds since the last cut, shot, power and landing.
        swing: f32,
        shot: f32,
        cast: f32,
        landed: f32,
        /// A shot begins with the key, and the round leaves when the fist closes (trigger.rs):
        /// how much of the beginning was left out because the arm was up already, whether there
        /// was no round at all, and the seconds since one really left.
        skip: f32,
        dud: bool,
        fired: f32,
        /// Which power was cast last (0 Glitch, 3 Impulse), and whether it pulled.
        power: usize,
        inward: bool,
        /// What is in the right hand, see righthand.rs.
        hand: RightHand,
        /// Seconds since a bottle or a can left the hand, and since a body was thrown.
        tossed: f32,
        hurled: f32,
        /// Drawing back to throw a body: 0..1.
        heft: f32,
        /// Falling with the blade raised, ready to land on somebody: 0..1.
        dive: f32,
        /// The latest cut went from left to right. They alternate.
        left: bool,
        /// Which cut that was, and what it met (cuts.rs).
        cuts: cuts::Cuts,
        /// How hard the last landing was, 0..1.
        impact: f32,
        /// Weights: blade in hand, blocking, aiming Glitch, body on the shoulder,
        /// victim in a hold.
        armed: f32,
        guard: f32,
        aim: f32,
        carry: f32,
        grab: f32,
        /// How far the left wrist is turned to show the round that was just chosen,
        /// and how many places the launcher's magazine still has to turn.
        look: f32,
        drum: f32,
        /// The same for the pointer of its selector, which a shot does not move.
        dial: f32,
        /// How far the two prongs of the ARC are folded out, 0..1.
        prongs: f32,
        /// How far the carriage of the launcher stands open, because the magazine is empty.
        open: f32,
        /// The left hand, see lefthand.rs. What it was doing when its latest deed began:
        /// the new gesture takes over from there.
        before: Deed,
        /// Seconds since the ARC broke off, and how much it had strained the arm (0..1).
        spent: f32,
        strain: f32,
        /// Seconds since the launcher clicked without a round in it, and how far the arm
        /// is raised for that.
        click: f32,
        dry: f32,
        /// Seconds without anything to do, which small thing the hand does out of
        /// boredom, for how long already, how much of it shows, and how many there were.
        lull: f32,
        whim: usize,
        fidget: f32,
        leisure: f32,
        whims: u32,
        /// Weights of the legs, for the arms: sprinting, sneaking, and hanging on or climbing
        /// something.
        rush: f32,
        crept: f32,
        hung: f32,
        /// Who is or was just in that hold.
        victim: Option<usize>,
        /// Seconds since the feet left the ground, and smoothed vertical speed.
        air: f32,
        /// How much the feet carry the body, 0..1. The arms swing with the steps only as
        /// far as this goes, and do not stop dead at the start of a jump.
        footing: f32,
        /// Seconds since the second jump in midair pulled the knees up.
        tuck: f32,
        rise: f32,
        /// Height of the ledge being climbed, above the feet.
        ledge: f32,
        /// Smoothed horizontal acceleration, m/s², and turning speed, rad/s.
        lean: V,
        turn: f32,
        /// Direction the hips point. When standing they follow the view late, with
        /// a step.
        hips: f32,
        /// Turning on the spot right now, and how much the feet are lifting.
        stepping: bool,
        step: f32,
        /// Last velocity and view direction, to measure changes.
        velocity: V,
        yaw: f32,
    }
}
/// Something that happened long ago.
const PAST: f32 = 99.;

impl Default for Poise {
    fn default() -> Self {
        Self {
            clock: 0.,
            swing: PAST,
            shot: PAST,
            cast: PAST,
            skip: 0.,
            dud: false,
            fired: PAST,
            power: 0,
            inward: false,
            landed: PAST,
            hand: RightHand::default(),
            tossed: PAST,
            hurled: PAST,
            heft: 0.,
            dive: 0.,
            left: false,
            cuts: cuts::Cuts::default(),
            impact: 0.,
            armed: 0.,
            guard: 0.,
            aim: 0.,
            carry: 0.,
            grab: 0.,
            look: 0.,
            drum: 0.,
            dial: 0.,
            prongs: 0.,
            open: 0.,
            before: Deed::NONE,
            spent: PAST,
            strain: 0.,
            click: PAST,
            dry: 0.,
            lull: 0.,
            whim: 0,
            fidget: PAST,
            leisure: 0.,
            whims: 0,
            rush: 0.,
            crept: 0.,
            hung: 0.,
            victim: None,
            air: 0.,
            footing: 1.,
            tuck: PAST,
            rise: 0.,
            ledge: 0.,
            lean: O,
            turn: 0.,
            hips: 0.,
            stepping: false,
            step: 0.,
            velocity: O,
            yaw: 0.,
        }
    }
}

/// The same angle, brought into -PI..PI.
pub fn wrap(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

/// Move `x` towards `to`. Higher rates get there faster.
fn ease(x: &mut f32, to: f32, rate: f32, dt: f32) {
    *x += (to - *x) * (rate * dt).min(1.);
}

/// Pick a gait for a speed in m/s. A little slack around the limits keeps the
/// body from flickering between two of them.
fn gait_for(speed: f32, now: Act) -> Act {
    const STEPS: [(Act, f32); 5] =
        [(Act::Idle, 0.), (Act::Walk, 0.3), (Act::Run, 2.1), (Act::Jog, 4.2), (Act::Sprint, 6.7)];
    let at = STEPS.iter().position(|s| s.0 == now).unwrap_or(0);
    let fits = |i: usize| speed >= STEPS[i].1 * if i <= at { 0.86 } else { 1. };
    STEPS[(0..STEPS.len()).rev().find(|&i| fits(i)).unwrap_or(0)].0
}

impl Game {
    /// Choose the player's act and advance the animation by one step. `moved` is
    /// what the physics allowed.
    pub fn perform(&mut self, moved: V, dt: f32) {
        let facing = self.dir().flat().unit();
        let hanging = self.mantle.is_some() || self.holding();
        let (pronged, empty) = (self.pronged(), self.ammo[self.round] <= 0);
        let p = &mut self.poise;
        p.air = if self.b.ground { 0. } else { p.air + dt };
        // On somebody's shoulders one crouches, although there is no floor.
        let perched = self.staged() && self.floored();
        let leisure = self.at_leisure();
        let p = &mut self.poise;
        let act = if perched {
            Act::Prowl
        } else if hanging {
            Act::Climb
        } else if self.slide > 0. {
            Act::Slide
        } else if p.air > 0.05 {
            Act::Air
        } else if self.crouch {
            Act::Prowl
        } else {
            gait_for(self.motion.speed, self.motion.act)
        };
        ease(&mut p.crept, (act == Act::Prowl) as u8 as f32, 11., dt);
        ease(&mut p.hung, (act == Act::Climb) as u8 as f32, 14., dt);
        if act != Act::Air && self.motion.act == Act::Air {
            p.landed = 0.;
            p.impact = ((-p.rise - 2.5) / 11.).clamp(0.12, 1.);
        }
        self.motion.set(act);
        self.motion.advance(moved, facing, dt);

        for t in [&mut p.swing, &mut p.shot, &mut p.fired, &mut p.cast, &mut p.click, &mut p.landed, &mut p.tossed, &mut p.hurled, &mut p.tuck] {
            *t = (*t + dt).min(PAST);
        }
        p.clock += dt;
        // `picked` counts down from 1.8 s when a round is chosen.
        ease(&mut p.look, (self.picked > 0.75) as u8 as f32, 11., dt);
        ease(&mut p.drum, 0., 12., dt);
        ease(&mut p.dial, 0., 15., dt);
        ease(&mut p.prongs, pronged as u8 as f32, 13., dt);
        ease(&mut p.open, empty as u8 as f32, if empty { 32. } else { 20. }, dt);
        p.idle_hand(self.arc.on, leisure, dt);
        let rush = ((self.motion.speed - 5.6) / 1.6).clamp(0., 1.) * p.footing;
        let rate = if rush > p.rush { 14. } else { 10. };
        ease(&mut p.rush, rush, rate, dt);
        ease(&mut p.footing, (p.air <= 0.) as u8 as f32, 12., dt);
        let velocity = moved * (1. / dt);
        ease(&mut p.rise, velocity.1, 30., dt);
        // A Glitch or a wall changes the speed at once. Do not topple over for it.
        let push = (velocity - p.velocity).flat() * (1. / dt);
        let push = push * (30. / push.len().max(30.));
        p.lean = p.lean + (push - p.lean) * (7. * dt).min(1.);
        p.velocity = velocity;
        ease(&mut p.turn, wrap(self.yaw - p.yaw).clamp(-0.2, 0.2) / dt, 10., dt);
        p.yaw = self.yaw;

        // Blade in hand for as long as a fight is fresh in everyone's memory.
        let busy = self.carry.is_some() || self.grab.is_some() || self.held.is_some();
        let drawn = !busy && (self.menace > 0. || self.block || self.slash > 0. || self.plunge.armed == Some(true) || self.pounce.is_some_and(|p| p.1));
        ease(&mut p.armed, drawn as u8 as f32, if drawn { 16. } else { 7. }, dt);
        // Up at once when the fall begins, and down again a little slower.
        let diving = self.plunge.armed.is_some() || self.pounce.is_some();
        p.dive = (p.dive + dt * if diving { 1. / 0.12 } else { -1. / 0.24 }).clamp(0., 1.);
        ease(&mut p.guard, self.block as u8 as f32, 20., dt);
        ease(&mut p.aim, (self.aim && !busy) as u8 as f32, 14., dt);
        ease(&mut p.carry, self.carry.is_some() as u8 as f32, 8., dt);
        let drawn = self.windup.is_some();
        ease(&mut p.heft, drawn as u8 as f32, if drawn { 24. } else { 11. }, dt);
        ease(&mut p.grab, self.grab.is_some() as u8 as f32, 13., dt);
        if let Some((i, _)) = self.grab {
            p.victim = Some(i);
        } else if p.grab < 0.02 {
            p.victim = None;
        }
        if let Some((goal, _)) = self.mantle {
            p.ledge = (goal.1 - self.b.p.1).max(0.);
        } else {
            ease(&mut p.ledge, 0., 12., dt);
        }

        // Hips: straight ahead while moving. When standing, let the upper body turn
        // alone for a while and then catch up with a step.
        let behind = wrap(self.yaw - p.hips);
        let moving = self.motion.speed > 0.4 || !self.b.ground;
        p.stepping = !moving && (behind.abs() > 0.95 || p.stepping && behind.abs() > 0.12);
        let rate = if moving {
            12.
        } else if p.stepping {
            7.
        } else {
            0.
        };
        // Never twist the waist farther than a person can.
        let left = (behind * (1. - (rate * dt).min(1.))).clamp(-1.25, 1.25);
        p.hips = wrap(self.yaw - left);
        ease(&mut p.step, p.stepping as u8 as f32, 12., dt);
        if p.stepping {
            self.motion.cycle = (self.motion.cycle + dt * 1.5).fract();
        }
        self.change_hands(dt);
    }
    /// The world stands still once the player has died. Let the body finish falling.
    pub fn collapse(&mut self, dt: f32) {
        let facing = self.dir().flat().unit();
        self.motion.set(Act::Fall);
        self.motion.advance(O, facing, dt);
        let p = &mut self.poise;
        p.clock += dt;
        // A cut, a shot or a power runs out, too: the arm, the smear behind the blade and
        // the head would otherwise stop halfway and stay there.
        for t in [&mut p.swing, &mut p.shot, &mut p.fired, &mut p.cast, &mut p.click] {
            *t = (*t + dt).min(PAST);
        }
        p.velocity = O;
        for w in [&mut p.dry, &mut p.armed, &mut p.guard, &mut p.aim, &mut p.carry, &mut p.grab, &mut p.step] {
            ease(w, 0., 9., dt);
        }
        p.lean = O;
        p.turn = 0.;
        // Nobody stays upside down either (tackle.rs).
        if let Some(f) = self.finish.as_mut().filter(|f| f.rolls()) {
            f.over = true;
            f.weight = (f.weight - dt / 0.4).max(0.);
        }
        self.change_hands(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    /// Scancodes of the keys used below.
    const W: usize = 26;
    const SHIFT: usize = 225;
    const CTRL: usize = 224;

    fn street() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g
    }
    fn hold(g: &mut Game, keys: &[usize], seconds: f32) {
        let mut down = [0; 512];
        for &k in keys {
            down[k] = 1;
        }
        for _ in 0..(seconds / DT) as usize {
            g.tick(DT, &down);
        }
    }

    #[test]
    fn keys_pick_the_matching_act() {
        let mut g = street();
        hold(&mut g, &[], 0.5);
        assert_eq!(g.motion.act, Act::Idle);
        hold(&mut g, &[W], 0.5);
        assert_eq!(g.motion.act, Act::Jog);
        hold(&mut g, &[W, SHIFT], 0.5);
        assert_eq!(g.motion.act, Act::Sprint);
        hold(&mut g, &[W, SHIFT, CTRL], 0.1);
        assert_eq!(g.motion.act, Act::Slide);
        hold(&mut g, &[CTRL], 1.);
        assert_eq!(g.motion.act, Act::Prowl);
        hold(&mut g, &[], 0.5);
        assert_eq!(g.motion.act, Act::Idle);
        hold(&mut g, &[44], 0.2);
        assert_eq!(g.motion.act, Act::Air);
        hold(&mut g, &[], 1.);
        assert_eq!(g.motion.act, Act::Idle);
        assert!(g.poise.landed < 1.);
    }

    #[test]
    fn hips_follow_the_view_within_reach_of_the_waist() {
        let mut g = street();
        hold(&mut g, &[], 0.2);
        g.yaw = 0.6;
        hold(&mut g, &[], 1.);
        assert!(g.poise.hips.abs() < 0.01, "a glance leaves the feet alone");
        g.yaw = 3.;
        hold(&mut g, &[], DT * 1.5);
        assert!(wrap(g.yaw - g.poise.hips).abs() <= 1.2501);
        assert!(g.poise.stepping);
        hold(&mut g, &[], 1.);
        assert!(wrap(g.yaw - g.poise.hips).abs() < 0.13 && !g.poise.stepping);
    }

    #[test]
    fn cuts_alternate_and_draw_the_blade() {
        let mut g = street();
        g.attack(true);
        let first = g.poise.left;
        hold(&mut g, &[], 0.5);
        assert!(g.poise.armed > 0.9 && (g.poise.swing - 0.5).abs() < 0.02);
        g.attack(true);
        assert_ne!(first, g.poise.left);
        assert_eq!(g.poise.swing, 0.);
        // It goes back into the sheath once things have calmed down.
        hold(&mut g, &[], 10.);
        assert!(g.poise.armed < 0.05);
    }

    #[test]
    fn gaits_do_not_flicker_at_their_limits() {
        let mut act = Act::Run;
        let mut changes = 0;
        for i in 0..200 {
            let next = gait_for(4.2 + 0.2 * (i as f32).sin(), act);
            changes += (next != act) as usize;
            act = next;
        }
        assert!(changes <= 1);
        assert_eq!(gait_for(0., Act::Sprint), Act::Idle);
    }

    #[test]
    fn death_keeps_falling_after_the_world_stops() {
        let mut g = street();
        g.hp = 0.;
        hold(&mut g, &[], 0.1);
        assert_ne!(g.motion.act, Act::Fall);
        for _ in 0..240 {
            g.collapse(DT);
        }
        assert_eq!(g.motion.act, Act::Fall);
        assert!(g.motion.time > 1.9);
    }
}

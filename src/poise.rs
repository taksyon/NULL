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
        /// How far the blade is flipped to lie back along the forearm, 0..1 at an even pace
        /// ([`FLIP`] seconds for all of it, the arm's way included). At a sprint it is held
        /// that way.
        grip: f32,
        /// How fast that changes at this moment, per second: the smear behind the edge wants
        /// to know where the blade was in the hand a moment ago.
        flips: f32,
        /// A cut took the blade out of that grip, and the hand owes it the way back.
        lent: bool,
        /// Seconds from the press of a cut until the blade may turn back: `BACK` on the feet,
        /// `BACK_SLIDE` in a slide or in the air.
        wait: f32,
        crept: f32,
        hung: f32,
        /// The right hand is down and out of sight for a climb, 0..1. It follows `hung` on the
        /// way down, but comes back by itself: as soon as that hand has let go of a ledge, and
        /// at an even pace (`DRAW`), so that the blade is seen coming up.
        sunk_hand: f32,
        /// Sliding over the floor, 0..1: there within a tenth of a second, gone more slowly.
        /// And the seconds since the latest slide began.
        slid: f32,
        skid: f32,
        /// What head and hands go by in a slide, because neither of the two above may lead
        /// them alone: `skid` falls to 0 when a second slide follows the first while `slid` is
        /// still up, and whatever was multiplied by it would start over in one step.
        /// `sunk` is how far the head is down, 0..1: a fifth of a second in, twice that out,
        /// and from wherever it is when the next slide comes. `lain` are the seconds the arms
        /// have lain in a slide: it only begins again when they have left it altogether.
        /// `slides` is what was left of the slide in the step before: more than that now
        /// means a new one, and not the same one after a ledge was in the way for a moment.
        /// `sinks` is how fast `sunk` changes at this moment, per second: a slide that a wall
        /// ends after a tenth of a second turns the head back half way down, and with a speed
        /// that changed in one step the tilt reversed in one picture.
        sunk: f32,
        sinks: f32,
        lain: f32,
        slides: f32,
        /// How low the body is (`Game.low`), a moment late: what the eyes of the picture follow.
        bowed: f32,
        /// How much the eyes are where crouching alone puts them, 0..1: not in a scene that
        /// leads them, such as a kill from above.
        plain: f32,
        /// Who is or was just in that hold.
        victim: Option<usize>,
        /// A jump from the ground: seconds since the key, and how fast the body ran at that
        /// moment, 0 standing to 1 at a sprint. What the head does with it: headwork.rs `nod_leap`.
        leap: f32,
        spring: f32,
        /// Seconds since the feet left the ground, and smoothed vertical speed.
        air: f32,
        /// How much the feet carry the body, 0..1. The arms swing with the steps only as
        /// far as this goes, and do not stop dead at the start of a jump.
        footing: f32,
        /// How much the right arm is on its way to the bar of a slide while the body falls
        /// with CROUCH held and the blade along the arm, 0..1: it sets off as soon as the key
        /// is down and needs about half a second, so that landing and slide are one movement.
        brace: f32,
        /// Seconds since the second jump in midair pulled the knees up.
        tuck: f32,
        rise: f32,
        /// Height of the ledge being climbed, above the feet.
        ledge: f32,
        /// Smoothed horizontal acceleration, m/s², and turning speed, rad/s.
        lean: V,
        turn: f32,
        /// Seconds since a sprint was stopped dead, how much of that went straight ahead
        /// (0..1), and where the stride was: the body catches itself on the leg that was in
        /// front (`Hero::braced`). Only a picture, the rules stop as they always did.
        halt: f32,
        halted: f32,
        /// Seconds since the feet pushed off hard from standing (`Hero::kick`).
        kick: f32,
        stride: f32,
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
/// Seconds in which the right hand stops being held down after a climb. Short, so that it goes
/// from the ledge straight to where it holds the blade while that slides out: with 0.26 s it
/// dipped out of sight on the way and the blade stood there as suddenly as before.
const DRAW: f32 = 0.12;
/// A sprint stopped dead: how long the body takes to catch itself on one leg and stand up
/// again, the speed from which it counts as one, and how fast that speed has to go (m/s²).
pub const HALT: f32 = 0.62;
/// Pushing off from standing: how long the first step shows it.
pub const KICK: f32 = 0.34;
/// Where in the recording of the stride a start from standing begins, 0..1.
const KICK_PHASE: f32 = 0.02;
const HALT_FROM: f32 = 6.2;
const HALT_LOSS: f32 = 40.;
/// Losing more than this in one step, in m/s, is running into something.
const HALT_WALL: f32 = 2.5;

/// Seconds the blade takes to flip in the hand, from held as always to lying back along the
/// forearm or the other way.
pub const FLIP: f32 = 0.30;
/// How fast the right arm goes to the bar of a slide in a fall with CROUCH held, per second:
/// two thirds of the way in a fifth of a second.
const BRACE: f32 = 5.;
/// The same for a blade that a cut needs in front at once, and for one that a block or
/// another deed needs soon.
const SNAP: f32 = 0.05;
const HASTE: f32 = 0.13;
/// Seconds from the press of a cut until the blade may turn back along the arm. Longer than
/// `cuts::BEAT` and than half a second, so that it stays in front between cuts that follow
/// each other as fast as they can, and between those of somebody who presses a little
/// slower than that: at 0.36 cuts 0.45 s apart had the blade tip back and whip forward
/// again between them, a twitch. A single cut at a sprint has it back along the arm
/// `BACK + AGAIN` after the press.
const BACK: f32 = 0.52;
/// The same in a slide or in the air, where nobody cuts twice and the slide is soon over: the
/// blade has to lie along the arm again while the body still slides.
const BACK_SLIDE: f32 = 0.36;
/// Seconds that way back takes.
const AGAIN: f32 = 0.24;

impl Poise {
    /// How far the blade was flipped `ago` seconds ago, as far as the present tells.
    pub fn gripped(&self, ago: f32) -> f32 {
        (self.grip - self.flips * ago).clamp(0., 1.)
    }
    /// How much a cut keeps the hand from showing the flip of the blade, 0..1: all that the
    /// arm is busy with it, until the blade may turn back (`BACK`). From then on the turn is
    /// the hand's business again although the arm is still on its way home: the blade went
    /// round unseen, low at the edge of the picture, and lay under the forearm until the run
    /// had the arm. Nothing jumps at that moment: the flip has not begun yet (`arms::shown`).
    /// Whether the blade turns back after a cut, or lies there since a moment ago: that flip
    /// is the short one (`AGAIN`), and the hand rises less for it (FLIP_CUT in hero.rs).
    pub fn returns(&self) -> bool {
        self.swing < self.wait + AGAIN + 0.1
    }
    pub fn stroke(&self) -> f32 {
        if self.swing < self.wait { self.cuts.weight(self.swing) } else { 0. }
    }
}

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
            grip: 0.,
            flips: 0.,
            lent: false,
            wait: BACK,
            crept: 0.,
            hung: 0.,
            sunk_hand: 0.,
            slid: 0.,
            skid: PAST,
            sunk: 0.,
            sinks: 0.,
            lain: PAST,
            slides: 0.,
            bowed: 0.,
            plain: 1.,
            victim: None,
            leap: PAST,
            spring: 0.,
            air: 0.,
            footing: 1.,
            brace: 0.,
            tuck: PAST,
            rise: 0.,
            ledge: 0.,
            lean: O,
            turn: 0.,
            halt: PAST,
            kick: PAST,
            halted: 0.,
            stride: 0.,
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
        let pushed = self.ledge.let_go();
        let (pronged, empty) = (self.pronged(), self.ammo[self.round] <= 0);
        let p = &mut self.poise;
        p.air = if self.b.ground { 0. } else { p.air + dt };
        p.leap = (p.leap + dt).min(PAST);
        // On somebody's shoulders one crouches, although there is no floor.
        let perched = self.staged() && self.floored();
        let leisure = self.at_leisure();
        let plain = self.finish.is_none() && !self.slays() && !self.staged() && self.kneeling().max(self.kneel()).max(self.folded()) == 0.;
        let free = plain && !hanging && !self.block && self.carry.is_none() && self.grab.is_none() && self.held.is_none() && self.plunge.armed.is_none() && self.pounce.is_none();
        let p = &mut self.poise;
        let free = free && p.hand.blade && p.hand.low() == 0.;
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
        // Over a ledge the right hand is free before the body has arrived. Waiting for the
        // body left both hands at the bottom edge with no blade, which then stood there
        // upright within two pictures.
        if act == Act::Climb && !pushed {
            p.sunk_hand = p.hung.max(p.sunk_hand);
        } else {
            p.sunk_hand = (p.sunk_hand - dt / DRAW).max(0.);
        }
        // Only a slide that the rules have just begun starts the clock, not the act coming
        // back after something interrupted it for a step.
        if self.slide > p.slides {
            p.skid = 0.;
            if p.slid < 0.02 {
                p.lain = 0.;
            }
        }
        p.slides = self.slide;
        let sinks = if act == Act::Slide { 5. } else { -2.5 };
        // From either end it sets off at full speed, as it always did: `smooth` makes that
        // soft. Only a turn on the way needs time.
        if p.sunk <= 0. || p.sunk >= 1. {
            p.sinks = sinks;
        } else {
            // Slower than this, and the turn meets the tug of a grapple line cast in the
            // same moment and the two add up (doubts17.rs).
            ease(&mut p.sinks, sinks, 45., dt);
        }
        p.sunk += p.sinks * dt;
        // At either end there is no speed left to carry into the way back.
        if p.sunk <= 0. || p.sunk >= 1. {
            (p.sunk, p.sinks) = (p.sunk.clamp(0., 1.), 0.);
        }
        ease(&mut p.bowed, self.low, 40., dt);
        ease(&mut p.plain, plain as u8 as f32, 25., dt);
        ease(&mut p.slid, (act == Act::Slide) as u8 as f32, if act == Act::Slide { 30. } else { 9. }, dt);
        if act != Act::Air && self.motion.act == Act::Air {
            p.landed = 0.;
            p.impact = ((-p.rise - 2.5) / 11.).clamp(0.12, 1.);
        }
        self.motion.set(act);
        self.motion.advance(moved, facing, dt);

        for t in [&mut p.swing, &mut p.shot, &mut p.fired, &mut p.cast, &mut p.click, &mut p.landed, &mut p.tossed, &mut p.hurled, &mut p.tuck, &mut p.skid, &mut p.lain, &mut p.halt, &mut p.kick] {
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
        // The blade has a long way from standing upright to lying low beside the hip: the first
        // two steps of a sprint take it there.
        let rate = if rush > p.rush { 9. } else { 10. };
        // A slide loses speed down to that of a jog, but the arms come out of it as they went
        // in: into the sprint, or from there into whatever follows.
        // A jump out of a slide is the same: while the blade still comes up from lying across
        // (`sunk`), the arms stay those of the sprint, so it swings out to the right and low.
        // Otherwise it would rise straight to the pose of the air, across the crosshair.
        // And a sprint jump that is about to land in a slide (glide.rs): on the way down the
        // arms go back to those of the sprint, the blade low on the right, and the slide takes
        // them from there as it does on the ground. Straight from the pose of the air the blade would
        // sweep across the crosshair as the boots touch.
        if self.glide.ahead && act == Act::Air {
            ease(&mut p.rush, 1., 9., dt);
        } else if act != Act::Slide && !(p.air > 0. && p.sunk > 0.45) {
            ease(&mut p.rush, rush, rate, dt);
        }
        // The blade along the arm: at a sprint, as long as the hand has nothing else to do
        // with it. Off the ground and in a slide it stays as it is, or every hop would flip it
        // twice, and a slide would swing it through the picture on the way in and out.
        // Once there it stays down to the speed where the arms leave the sprint (`rush`): a
        // slide ends slower than it began, and the run goes on from there.
        // Nor while the head still comes up from one (`sunk`): by then the run has its speed again.
        let fast = self.motion.speed > if p.grip > 0.5 { 5.6 } else { 6.4 } || p.grip > 0.5 && p.sunk > 0.;
        // A cut does not wait: the blade whips round to the front while the arm coils, and is
        // there when the edge crosses the picture (`cuts::CROSS`). A block is in a hurry as
        // well.
        // It stays in front until the stroke is through and the next one could have begun
        // (`BACK`), not until the arm has come all the way home: the hand has nothing to do
        // with it in that time, and a sprint waited most of a second for its blade.
        // Only while the blade is in front: a return that has begun keeps its clock.
        if p.grip == 0. || p.swing < BACK_SLIDE {
            p.wait = if p.air > 0. || act == Act::Slide { BACK_SLIDE } else { BACK };
        }
        let cutting = p.cuts.weight(p.swing) > 0. && p.swing < p.wait;
        // A cut in a slide or in the air borrows the blade (`lent`): there the speed does not
        // say where it belongs, so it goes back to where the cut found it. Without this a
        // slide went on with the blade across the picture.
        p.lent = free && (p.lent || cutting && p.grip > 0.5) && (cutting || p.grip < 1. && (p.air > 0. || act == Act::Slide));
        let back = free && if p.air > 0. || act == Act::Slide { p.grip > 0.5 || p.lent } else { fast };
        let back = back && !cutting;
        let was = p.grip;
        // After a cut it goes back faster than it came (`AGAIN`): a slide is soon over.
        let again = if p.returns() { AGAIN } else { FLIP };
        let pace = if back { 1. / again } else if cutting { -1. / SNAP } else if free { -1. / FLIP } else { -1. / HASTE };
        p.grip = (p.grip + pace * dt).clamp(0., 1.);
        p.flips = (p.grip - was) / dt;
        // On the ground the slide itself holds the arm there (`slid`), and this lets go.
        let bracing = p.air > 0. && self.crouch && p.grip > 0.5 && free;
        ease(&mut p.brace, bracing as u8 as f32, if bracing { BRACE } else { 9. }, dt);
        ease(&mut p.footing, (p.air <= 0.) as u8 as f32, 12., dt);
        let velocity = moved * (1. / dt);
        ease(&mut p.rise, velocity.1, 30., dt);
        // A Glitch or a wall changes the speed at once. Do not topple over for it.
        let push = (velocity - p.velocity).flat() * (1. / dt);
        let push = push * (30. / push.len().max(30.));
        p.lean = p.lean + (push - p.lean) * (7. * dt).min(1.);
        // A sprint that is stopped dead: the feet lose more than a walking pace within a
        // twentieth of a second. Faster than any run it was a Glitch, not legs, and all of
        // it gone in one step it was a wall, where no foot can be set down ahead.
        let (was, now) = (p.velocity.flat(), velocity.flat());
        if p.air <= 0. && act != Act::Slide && p.halt > HALT && was.len() > HALT_FROM && was.len() < 12. && was.len() - now.len() > HALT_LOSS * dt && was.len() - now.len() < HALT_WALL {
            let view = V(self.yaw.sin(), 0., -self.yaw.cos());
            p.halt = 0.;
            p.halted = (was.dot(view) / was.len()).max(0.);
            p.stride = self.motion.cycle;
        }
        if p.air <= 0. && act != Act::Slide && p.kick > KICK && was.len() < 1.5 && now.len() - was.len() > HALT_LOSS * dt {
            p.kick = 0.;
            // The stride begins where one foot is on the ground under the hips and about to
            // drive back while the other knee comes through, not wherever the last run left it.
            self.motion.cycle = KICK_PHASE;
        }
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

    /// A cut at speed borrows the blade from along the arm and gives it back: in a slide
    /// while the body still slides, at a sprint well before a second is over, and never
    /// between cuts that follow each other three times a second.
    #[test]
    fn a_cut_at_speed_gives_the_blade_back_to_the_forearm_soon_and_not_between_cuts() {
        let mut g = street();
        hold(&mut g, &[W, SHIFT], 1.2);
        hold(&mut g, &[W, SHIFT, CTRL], 0.2);
        assert_eq!(g.poise.grip, 1.);
        g.attack(true);
        hold(&mut g, &[W, SHIFT, CTRL], 0.06);
        assert_eq!(g.poise.grip, 0., "the blade is in front when the edge crosses");
        hold(&mut g, &[W, SHIFT, CTRL], 0.48);
        assert!(g.slide > 0. && g.poise.grip > 0.6, "{} {}", g.slide, g.poise.grip);
        hold(&mut g, &[W, SHIFT, CTRL], 0.08);
        assert_eq!(g.poise.grip, 1.);
        let mut g = street();
        hold(&mut g, &[W, SHIFT], 1.2);
        for _ in 0..3 {
            g.attack(true);
            hold(&mut g, &[W, SHIFT], 0.1);
            // Cuts 0.45 s apart: the blade never starts back between them.
            for _ in 0..42 {
                hold(&mut g, &[W, SHIFT], DT);
                assert_eq!(g.poise.grip, 0., "{} s after a cut", g.poise.swing);
            }
        }
        // And 0.8 s after the last press it lies along the arm again.
        hold(&mut g, &[W, SHIFT], 0.35);
        assert_eq!(g.poise.grip, 1.);
    }

    /// A slide has the arms within a tenth of a second. It loses speed down to that of a jog,
    /// but the arms do not forget the sprint meanwhile: they go back to it without a detour.
    #[test]
    fn a_slide_takes_the_arms_at_once_and_hands_them_back_to_the_sprint() {
        let mut g = street();
        hold(&mut g, &[W, SHIFT], 1.);
        assert!(g.poise.rush > 0.95 && g.poise.slid == 0., "{} {}", g.poise.rush, g.poise.slid);
        hold(&mut g, &[W, SHIFT, CTRL], 0.1);
        assert!(g.poise.slid > 0.9 && (g.poise.skid - 0.1).abs() < 0.02, "{} {}", g.poise.slid, g.poise.skid);
        hold(&mut g, &[W, SHIFT, CTRL], 0.55);
        assert!(g.slide > 0. && g.motion.speed < 7. && g.poise.rush > 0.95, "{} {} {}", g.slide, g.motion.speed, g.poise.rush);
        hold(&mut g, &[W, SHIFT], 0.6);
        assert_eq!(g.motion.act, Act::Sprint);
        assert!(g.poise.slid < 0.02 && g.poise.rush > 0.9, "{} {}", g.poise.slid, g.poise.rush);
        // Out of a second slide into a crouch: neither is left.
        hold(&mut g, &[W, SHIFT], 0.6);
        hold(&mut g, &[W, SHIFT, CTRL], 0.3);
        hold(&mut g, &[W, CTRL], 1.3);
        assert_eq!(g.motion.act, Act::Prowl);
        assert!(g.poise.slid < 0.01 && g.poise.rush < 0.01 && g.poise.crept > 0.99);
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

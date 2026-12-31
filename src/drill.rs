//! How guards and frightened people carry themselves: how far the weapon is up, where head,
//! chest and muzzle point, and how heavy all of it is.
//!
//! The rules know what somebody thinks (`Mind`). This file turns it into a body that needs time:
//! the head is there first, then the shoulders, then the weapon. Everything hangs on springs.
//! Whoever stops, turns or fires feels the weight of the carbine, and so does the picture.
//!
//! * [`Wits`] is what a mind asks for, set once per step by [`Game::bear`].
//! * [`Drill`] is the body that follows. It is a part of `Motion`, no rule asks for it, and it
//!   is not saved: after loading a game everybody takes hold of their weapon anew.
//! * bearing.rs lays it over the recordings.
use super::*;

/// How much is going on in somebody.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub enum Mood {
    #[default]
    Calm,
    /// Stands still and wonders.
    Wary,
    /// On the way to a place that is suspect.
    Check,
    /// Looks for somebody who must be here.
    Seek,
    /// Runs after somebody.
    Hunt,
    /// Has somebody in front of the muzzle.
    Fight,
}
/// What a mind asks of its body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wits {
    pub mood: Mood,
    /// The direction from the eyes to what holds the attention, in the world.
    pub look: Option<V>,
    /// How much it holds it, 0..1.
    pub keen: f32,
    /// Looks here and there around that direction, as somebody who searches.
    pub scan: bool,
    /// Seconds during which somebody is dazed: parried, shocked, hurt.
    pub daze: f32,
    /// How afraid somebody without a weapon is, 0..1: 1 runs or stares, hands up.
    pub fear: f32,
    /// Seconds between the beginning of a blow and the moment it lands.
    pub windup: f32,
    /// Has somebody to talk to, and whether it is their own turn.
    pub talk: Option<bool>,
    /// A wall in front of the muzzle, 0..1.
    pub wall: f32,
    /// A hand signal, and its direction in the world.
    pub sign: Option<(teamwork::Sign, V)>,
    /// Down beside somebody on the floor, 0..1.
    pub kneel: f32,
}

/// Something heavy on a spring.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pub at: f32,
    pub v: f32,
}
impl Spring {
    /// Move towards `goal`. `w` is how stiff the spring is, in radians per second, and `z` how
    /// damped: 1 arrives without a swing, less than 1 swings past it. This is the exact answer
    /// for a goal that keeps still, so the size of the step makes no difference.
    pub fn pull(&mut self, goal: f32, w: f32, z: f32, dt: f32) {
        let x = self.at - goal;
        let fade = (-z * w * dt).exp();
        let (x, v) = if z < 0.999 {
            let own = w * (1. - z * z).sqrt();
            let (s, c) = (own * dt).sin_cos();
            let b = (self.v + z * w * x) / own;
            (fade * (x * c + b * s), fade * (self.v * c - (z * w * b + own * x) * s))
        } else {
            let b = self.v + w * x;
            (fade * (x + b * dt), fade * (self.v - w * b * dt))
        };
        (self.at, self.v) = (x + goal, v);
    }
}
/// Three of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Springs(pub [Spring; 3]);
impl Springs {
    pub fn pull(&mut self, goal: V, w: f32, z: f32, dt: f32) {
        for (s, goal) in self.0.iter_mut().zip([goal.0, goal.1, goal.2]) {
            s.pull(goal, w, z, dt);
        }
    }
    /// A push that takes no time.
    pub fn kick(&mut self, by: V) {
        for (s, by) in self.0.iter_mut().zip([by.0, by.1, by.2]) {
            s.v += by;
        }
    }
    pub fn at(&self) -> V {
        V(self.0[0].at, self.0[1].at, self.0[2].at)
    }
}

/// Long ago.
const NEVER: f32 = 99.;
/// Shoulders and weapon start so much later than the head when something wakes a guard up.
const SHOULDERS: f32 = 0.09;
const WEAPON: f32 = 0.17;
/// Seconds after the hit until a blow with the weapon has swung out (tools/actor_poses.py).
pub const SWUNG: f32 = 0.85;
/// Seconds a hand stays on a wound.
pub const NURSED: f32 = 3.2;

/// The body that follows. Angles are in radians against the direction somebody faces: the first
/// is the turn to their left, the second downwards. Lengths are metres: left, up, ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drill {
    /// A number for everybody, from 1 on. 0 is somebody who has no part in this: the player.
    pub who: u8,
    pub wits: Wits,
    /// Runs on, whatever somebody does.
    pub clock: f32,
    /// Seconds since the mind became more excited.
    pub roused: f32,
    /// How far the weapon is up: 0 at rest, 1 ready, 2 at the shoulder and low, 3 on the target.
    pub raise: Spring,
    /// Across the chest, for whoever runs.
    pub run: Spring,
    /// The left hand on its way to the weapon, if it was somewhere else.
    pub grab: Spring,
    pub head: [Spring; 2],
    pub chest: [Spring; 2],
    pub muzzle: [Spring; 2],
    /// Where the weapon is against where the arms want it, and how it is turned.
    pub lag: Springs,
    pub tip: Springs,
    /// The back against where it wants to be: down, left, over to the right.
    pub nod: Springs,
    /// How far the knees are bent, in metres.
    pub low: Spring,
    pub daze: Spring,
    pub fear: Spring,
    /// How far the hands are on the way from the chest to the head, for whoever runs from it.
    pub flight: Spring,
    /// How far the left hand has left the weapon to say something, and where it is by now,
    /// against its place in front of the chest: left, up, ahead.
    pub talk: Spring,
    pub wave: Springs,
    /// How far the weapon is pulled in, because there is a wall where the barrel would be.
    pub tuck: Spring,
    /// How far the left hand is on its way to a signal, which one, and how far to the left and
    /// down it points.
    pub sign: Spring,
    pub signs: teamwork::Sign,
    pub points: [Spring; 2],
    pub kneel: Spring,
    /// Seconds since a shot, since a blow began, since a blade stopped it, since a wound.
    pub shot: f32,
    pub swing: f32,
    pub parried: f32,
    pub hurt: f32,
    /// Seconds from the beginning of the blow to the hit.
    pub windup: f32,
    /// Pushed in the back, so they stumble ahead.
    pub forward: bool,
    hp: i32,
    act: Act,
    /// The direction faced and the speed, a moment ago.
    yaw: f32,
    pace: V,
    known: bool,
}
impl Default for Drill {
    fn default() -> Self {
        let none = Spring::default();
        Self {
            who: 0, wits: Wits::default(), clock: 0., roused: NEVER, raise: none, run: none, grab: none, head: [none; 2], chest: [none; 2],
            muzzle: [none; 2], lag: Springs::default(), tip: Springs::default(), nod: Springs::default(), low: none, daze: none,
            fear: none, flight: none, talk: none, wave: Springs::default(), tuck: none, sign: none, signs: teamwork::Sign::Point, points: [none; 2], kneel: none, shot: NEVER, swing: NEVER, parried: NEVER, hurt: NEVER, windup: 0.45, forward: false, hp: 0, act: Act::Idle, yaw: 0.,
            pace: O, known: false,
        }
    }
}

/// A number between 0 and 1 that is always the same for the same person and question.
pub fn luck(who: u8, k: i32, n: u32) -> f32 {
    // Neighbours have neighbouring numbers and must not be alike, so everything is stirred twice.
    let mut x = (who as u32).wrapping_mul(0x9e37_79b9) ^ (k as u32).wrapping_mul(0x85eb_ca6b) ^ n.wrapping_mul(0xc2b2_ae35);
    for _ in 0..2 {
        x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
        x ^= x >> 13;
    }
    (x >> 8) as f32 / (1 << 24) as f32
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// The short way from one direction to another.
fn between(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

/// How long somebody of this kind needs to get a blow going.
pub fn windup(role: Role) -> f32 {
    match role {
        Role::Enforcer => 0.6,
        Role::Hunter => 0.38,
        Role::Protector => 0.4,
        _ => 0.45,
    }
}

impl Drill {
    /// Somebody new: whatever they are at, they have been at it for a while.
    pub fn of(who: u8, wits: Wits) -> Self {
        Self { who, wits, clock: who as f32 * 7.3, ..Self::default() }
    }
    /// A mind has something to say.
    pub fn told(&mut self, wits: Wits) {
        if wits.mood > self.wits.mood && wits.mood != Mood::Hunt || wits.fear > self.wits.fear + 0.5 {
            // Whoever is on guard already does not jump any more.
            let calm = matches!(self.wits.mood, Mood::Calm | Mood::Wary) as u8 as f32;
            let hard = if wits.mood == Mood::Fight { 1. } else { 0.55 } * calm;
            self.roused = if calm > 0. { 0. } else { self.roused };
            // The shoulders jump, the weapon with them, and the head goes back.
            self.nod.kick(V(-1.5, 0., 0.) * hard);
            self.lag.kick(V(0., 0.28, -0.22) * hard);
        }
        self.wits = wits;
    }
    /// The stock hits the shoulder, `hard` times as much as that of a carbine.
    pub fn fired(&mut self, hard: f32) {
        self.shot = 0.;
        let l = |n| luck(self.who, (self.clock * 120.) as i32, n) - 0.5;
        let (a, b) = (l(1), l(2));
        self.lag.kick(V(0.10 * a, 0.20, -2.1) * hard);
        self.tip.kick(V(2.6 * a, -5.6 + b, 1.4 * b) * hard);
        self.nod.kick(V(-1.9, -1.5 + 0.5 * a, 0.35) * hard);
    }
    /// A blow arrives, see reel.rs, which throws chest and head. This is for all that hangs on
    /// them: the weapon is dragged along, the shoulders twist and the knees give way.
    pub fn jolted(&mut self, way: V, yaw: f32) {
        let (s, c) = yaw.sin_cos();
        let (ahead, left) = (way.0 * s + way.2 * c, way.0 * c - way.2 * s);
        self.lag.kick(V(left * 1.3, -0.5 * way.len(), ahead * 1.1));
        self.tip.kick(V(left * 5.5, 3.5 * way.len(), -left * 4.));
        // Nobody is hit exactly in the middle.
        let side = if luck(self.who, self.clock as i32, 6) < 0.5 { 1. } else { -1. };
        self.nod.kick(V(0., 3.4 * left + 1.7 * side * ahead.abs(), 0.));
        self.low.v += 0.75 * way.len();
    }
    /// A blade has stopped the blow, and the weapon flies off to the side.
    pub fn parried(&mut self) {
        (self.parried, self.swing) = (0., NEVER);
        self.nod.kick(V(-2.6, -2.2, 0.8));
    }
    /// Where the eyes of somebody who searches go: a place, a rest, the next place. The answer is
    /// an offset, left and down. Nobody looks through a room in an even sweep.
    fn scan(&self, pause: f32, wide: f32) -> [f32; 2] {
        let k = (self.clock / pause).floor() as i32;
        let l = |k: i32, n| luck(self.who, k, n);
        // Mostly the other side next.
        let side = if (k + self.who as i32) % 2 == 0 { 1. } else { -1. } * if l(k, 3) < 0.2 { -1. } else { 1. };
        [side * wide * (0.35 + 0.65 * l(k, 4)), -0.10 + 0.42 * (l(k, 5) - 0.35)]
    }
    /// One step of the simulation, called by `Motion::advance`.
    pub fn advance(&mut self, step: V, yaw: f32, act: Act, cycle: f32, speed: f32, dt: f32) {
        if self.who == 0 || matches!(act, Act::Fall | Act::Held | Act::Slung) {
            return;
        }
        if !self.known {
            (self.known, self.yaw, self.pace, self.act) = (true, yaw, step.flat() * (1. / dt.max(1e-6)), act);
        }
        for t in [&mut self.clock, &mut self.roused, &mut self.shot, &mut self.swing, &mut self.parried, &mut self.hurt] {
            *t += dt;
        }
        let w = self.wits;
        if act == Act::Strike && self.act != Act::Strike {
            (self.swing, self.windup) = (0., w.windup.max(0.2));
        }
        if self.swing < self.windup - 0.03 && !matches!(act, Act::Strike) || w.daze > 0. {
            // The arm never came to the blow.
            self.swing = NEVER;
        }
        let hit = act == Act::Stagger && self.act != Act::Stagger;
        self.act = act;

        // --- inertia
        let v = step.flat() * (1. / dt.max(1e-6));
        let v = if v.len() > 9. { self.pace } else { v };
        let lead = (dt / 0.09).min(1.);
        let push = (v - self.pace) * (1. / 0.09);
        self.pace = self.pace + (v - self.pace) * lead;
        let spin = (between(self.yaw, yaw) / dt.max(1e-6)).clamp(-9., 9.);
        self.yaw = yaw;
        let (ahead, left) = (V(yaw.sin(), 0., yaw.cos()), V(yaw.cos(), 0., -yaw.sin()));
        let (push, aside) = ((push.dot(ahead) / 12.).clamp(-1., 1.), (push.dot(left) / 12.).clamp(-1., 1.));

        if hit {
            self.forward = v.dot(ahead) > 0.8;
        }

        // --- where to look
        let wake = |late: f32| ease((self.roused - late) / 0.09);
        let mut look = [0f32; 2];
        if let Some(to) = w.look {
            look = [between(yaw, to.0.atan2(to.2)), (-to.1).atan2(to.flat().len().max(0.3))];
        }
        if w.scan {
            let hunting = w.mood >= Mood::Hunt;
            let (pause, wide) = if hunting { (0.55, 0.5) } else { (1.15, 0.85) };
            let s = self.scan(pause, wide);
            look = [look[0] * w.keen + s[0], look[1] * w.keen + s[1]];
        }
        let keen = if w.scan { 1. } else { w.keen };
        // Nobody stares at whom they talk to, and nobody listens without a sign.
        let beat = |long: f32| ((self.clock / long).floor() as i32, (self.clock / long).fract());
        let mut says = 0.;
        if let Some(speaks) = w.talk {
            let (k, t) = beat(1.25);
            let l = |n| luck(self.who, k, n);
            if speaks {
                look[1] += 0.10 * ease(t / 0.2) * ease((0.55 - t) / 0.3);
                says = (l(20) < 0.68) as u8 as f32;
                let wide = V(0.16 * (l(21) - 0.4), 0.20 * (l(22) - 0.35), 0.10 * (l(23) - 0.5));
                // Two strokes for a phrase, the second one smaller.
                let stroke = (t * std::f32::consts::TAU * 1.5).sin() * (1. - t) * 0.05;
                self.wave.pull(wide + V(0.3, 1., 0.4) * stroke, 9.5, 0.75, dt);
            } else if l(24) < 0.42 {
                look[1] += 0.17 * (t * std::f32::consts::TAU * 1.5).sin().max(0.) * ease((0.9 - t) / 0.2);
            }
            if l(25) < 0.22 {
                look[0] += 0.55 * (l(26) - 0.5).signum();
            }
        }
        if let Some((sign, to)) = w.sign {
            self.signs = sign;
            // Across the chest an arm does not get far.
            let left = between(yaw, to.0.atan2(to.2)).clamp(-0.9, 2.);
            self.points[0].pull(left, 16., 0.9, dt);
            self.points[1].pull((-to.1).atan2(to.flat().len().max(0.3)).clamp(-0.9, 1.1), 16., 0.9, dt);
        }
        self.sign.pull(w.sign.is_some() as u8 as f32, if w.sign.is_some() { 10. } else { 7. }, 0.85, dt);
        self.kneel.pull(w.kneel, 5., 0.95, dt);
        self.tuck.pull(w.wall, if w.wall > 0. { 9. } else { 4.5 }, 0.95, dt);
        self.talk.pull(says * (1. - ease(self.raise.at)), 6., 0.95, dt);
        // What is behind somebody they do not look at, or the head would flip from side to side.
        let there = ease((2.9 - look[0].abs()) / 0.5);
        look = [(look[0] * there).clamp(-1.35, 1.35) * keen, look[1].clamp(-0.8, 0.6) * keen];
        // Whoever turns looks there first.
        let turning = (spin * 0.13).clamp(-0.5, 0.5) * (1. - 0.6 * keen);
        let quick = if self.roused < 0.5 { 21. } else if w.mood >= Mood::Hunt { 15. } else { 9.5 };
        self.head[0].pull(look[0] + turning, quick, 0.85, dt);
        self.head[1].pull(look[1], quick, 0.9, dt);
        let share = match w.mood {
            Mood::Calm => 0.18,
            Mood::Wary | Mood::Check => 0.32,
            Mood::Seek | Mood::Hunt => 0.42,
            Mood::Fight => 0.5,
        } * wake(SHOULDERS);
        self.chest[0].pull((look[0] * share).clamp(-0.5, 0.5), if quick > 14. { 11. } else { 6. }, 0.9, dt);
        self.chest[1].pull((look[1] * share * 0.8).clamp(-0.35, 0.25), 6., 1., dt);

        // --- the weapon
        let steady = act == Act::Aim || w.mood == Mood::Fight;
        let raise = match w.mood {
            Mood::Calm => 0.,
            Mood::Wary => 1.,
            Mood::Check => 1.35,
            Mood::Seek => 2.,
            Mood::Hunt => 1.7,
            Mood::Fight => 3.,
        };
        // Down again only after a breath, up as fast as somebody can.
        let up = raise > self.raise.at;
        if !up || self.roused > WEAPON {
            let w = if !up { 3.4 } else if steady { 13. } else { 6.5 };
            self.raise.pull(raise * (1. - 0.75 * self.daze.at), w, 0.88, dt);
        }
        let run = ease((speed - 2.4) / 1.) * (1. - ease((self.raise.at - 2.) / 0.6));
        self.run.pull(run, 7., 0.95, dt);
        // A second fright must not take the hand off a weapon that is already up.
        let both = raise > 0. && (!up || self.roused > SHOULDERS || self.raise.at > 0.3) || run > 0.3;
        self.grab.pull(both as u8 as f32, if steady { 15. } else { 10. }, 1., dt);
        let hold = ease(self.raise.at / 2.);
        self.muzzle[0].pull((look[0] * hold).clamp(-0.4, 0.75), if steady { 15. } else { 5.2 }, 0.82, dt);
        self.muzzle[1].pull((look[1] * hold).clamp(-0.8, 0.55), if steady { 15. } else { 5.2 }, 0.85, dt);

        // Every step goes through the arms: twice down and up, once from side to side. The springs
        // answer late, and that is what makes it look heavy.
        let much = ease(speed / 1.1) * (1. + 0.5 * ease((speed - 2.) / 2.));
        let (once, twice) = ((cycle * std::f32::consts::TAU).sin_cos(), (cycle * 2. * std::f32::consts::TAU).cos());
        let grip = 1. - 0.45 * ease(self.raise.at / 3.);
        let bob = V(0.016 * once.0, 0.017 * twice, 0.007 * once.1) * (much * grip);
        let breath = (self.clock * (1.5 + 1.1 * hold) + self.who as f32).sin();
        let drag = V(-aside * 0.05, 0.010 * push.abs(), -push * 0.075);
        let (stiff, damp) = if steady { (24., 0.62) } else { (12.5, 0.55) };
        self.lag.pull(bob + drag + Y * (0.003 * breath), stiff, damp, dt);
        let swing = V(0.055 * once.0 * much * grip - spin * 0.085, 0.045 * twice * much * grip + push * 0.20 + 0.006 * breath, -0.045 * once.0 * much * grip + spin * 0.03 + aside * 0.1);
        self.tip.pull(V(swing.0.clamp(-0.45, 0.45), swing.1, swing.2), stiff * 0.85, damp, dt);
        // Who sets off leans into it, who stops is carried on by the weight of the vest.
        self.nod.pull(V(push * 0.15, spin * 0.03, aside * 0.08), 11., 0.6, dt);

        // --- the rest
        let low = match w.mood {
            Mood::Calm => 0.,
            // From the other end of a dark hall nothing else tells them apart.
            Mood::Wary => 0.03,
            Mood::Check => 0.055,
            Mood::Seek => 0.088,
            Mood::Hunt => 0.07,
            Mood::Fight => 0.085,
        } + 0.06 * self.daze.at;
        self.low.pull(low, 7., 0.9, dt);
        self.daze.pull((w.daze > 0.35) as u8 as f32, if w.daze > 0.35 { 7. } else { 5. }, 1., dt);
        self.flight.pull(ease((speed - 0.8) / 1.6), 9., 1., dt);
        self.fear.pull(w.fear, if self.roused < 0.6 { 13. } else { 7. }, 0.8, dt);
    }
    /// Seconds into the recorded blow (`strike` in tools/actor_poses.py), whose hit is at
    /// `Act::STRIKE_HIT`, and how much of it is left to see. People wind up more or less slowly.
    pub fn blow(&self) -> Option<(f32, f32)> {
        let past = self.swing - self.windup;
        if self.who == 0 || past > SWUNG {
            return None;
        }
        let t = if past < 0. { Act::STRIKE_HIT * self.swing / self.windup } else { Act::STRIKE_HIT + past };
        Some((t, ease(self.swing / 0.09) * ease((SWUNG - past) / 0.34)))
    }
}

impl Game {
    /// Tell the body of somebody what goes on in their mind. Once per step, just before
    /// `Motion::advance`. Reads the rules and changes only the picture.
    pub fn bear(&mut self, i: usize) {
        let eye = self.eye();
        let g = &self.guards[i];
        if g.machine() || !g.up() {
            return;
        }
        let head = g.b.p + Y * 1.62;
        let armed = g.look.armed();
        let beast = matches!(g.role, Role::Hunter);
        let mut w = Wits { daze: g.stun, windup: windup(g.role), ..Wits::default() };
        let at = |p: V| Some(p - head);
        let coming = || {
            // The corner behind the next one is where somebody could wait.
            let n = g.path.len();
            (n >= 2 && (g.path[n - 1] - g.b.p).flat().len() < 3.2).then(|| g.path[n - 2] + Y * 1.3 - head)
        };
        match g.mind {
            _ if g.turned > 0. => (w.mood, w.look, w.keen) = (Mood::Fight, Some(g.face), 1.),
            Mind::Routine | Mind::Errand if g.alert > 0.06 && g.hostile() => {
                // The corner of the eye has noticed something, the mind has not.
                (w.look, w.keen) = (at(g.focus), ease((g.alert - 0.06) / 0.2) * 0.85);
            }
            Mind::Routine | Mind::Errand if self.partner(i).is_some_and(|p| p.0 != i) => {
                let (other, speaks) = self.partner(i).unwrap_or((i, false));
                (w.look, w.keen, w.talk) = (at(self.guards[other].b.p + Y * 1.6), if armed { 0.9 } else { 0.6 }, Some(speaks));
            }
            Mind::Suspicious => (w.mood, w.look, w.keen) = (Mood::Wary, at(g.focus), 1.),
            Mind::Investigate => {
                let near = (g.known - g.b.p).flat().len() < 1.6;
                (w.mood, w.scan) = (Mood::Check, near || g.path.is_empty());
                (w.look, w.keen) = if w.scan { (None, 0.) } else { (coming().or(at(g.known + Y * 1.2)), 0.8) };
            }
            Mind::Search if g.aloft.is_some() => (w.mood, w.look, w.keen) = (Mood::Seek, at(g.focus), 1.),
            Mind::Search => {
                (w.mood, w.scan) = (Mood::Seek, true);
                (w.look, w.keen) = coming().map_or((None, 0.), |to| (Some(to), 0.7));
            }
            Mind::Combat if g.sees => (w.mood, w.look, w.keen) = (Mood::Fight, at(eye - Y * 0.15), 1.),
            Mind::Combat => (w.mood, w.look, w.keen, w.scan) = (Mood::Hunt, at(g.known + Y * 1.3), 0.6, true),
            Mind::Flee if !g.drill => {
                w.fear = 1.;
                // Standing they stare at it, running they look back now and then.
                let l = (g.since * 0.8 + i as f32 * 0.37).fract();
                w.look = at(g.focus);
                w.keen = if g.path.is_empty() { 1. } else if l > 0.75 { 0.8 } else { 0. };
            }
            _ => {}
        }
        self.posture(i, &mut w);
        if !armed {
            w.mood = if g.hostile() && !beast { w.mood } else { Mood::Calm };
        }
        if g.boss {
            // The hands come up for a moment, and then he is the director again.
            w.fear *= if g.since < ai::START { 0.9 } else { 0.35 };
        }
        if armed {
            // A wall is still there a moment later, so not everybody looks in every step.
            w.wall = g.motion.drill.wits.wall;
            if (self.beat + i as u32).is_multiple_of(10) {
                let long = if w.mood == Mood::Calm { 0.62 } else { 0.95 };
                let room = level().nav.space(g.b.p + Y * 1.2, g.face.flat().unit(), long + 0.2);
                w.wall = 1. - ease((room - long + 0.1) / 0.3);
            }
        }
        let hp = g.hp;
        let who = (i % 255) as u8 + 1;
        let d = &mut self.guards[i].motion.drill;
        if d.who != who {
            *d = Drill::of(who, w);
            d.hp = hp;
        }
        if hp < d.hp {
            d.hurt = 0.;
        }
        d.hp = hp;
        d.told(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 120.;

    fn wits(mood: Mood) -> Wits {
        Wits { mood, look: Some(V(1., 0., 1.)), keen: 1., windup: 0.45, ..Wits::default() }
    }

    #[test]
    fn a_spring_does_not_care_how_long_the_steps_are() {
        for z in [0.3, 0.8, 1.] {
            let run = |steps: usize| {
                let mut s = Spring { at: 0.2, v: -3. };
                (0..steps).for_each(|_| s.pull(1., 14., z, 0.5 / steps as f32));
                s
            };
            let (a, b) = (run(15), run(120));
            assert!((a.at - b.at).abs() < 1e-3 && (a.v - b.v).abs() < 1e-2, "{a:?} {b:?}");
        }
    }

    /// First the head, then the shoulders, then the weapon, and all of it before the first shot.
    #[test]
    fn a_startled_guard_turns_the_head_before_the_shoulders_and_the_weapon() {
        let mut d = Drill::of(3, Wits::default());
        (0..240).for_each(|_| d.advance(O, 0., Act::Idle, 0., 0., DT));
        d.told(wits(Mood::Fight));
        let mut there = [0f32; 3];
        for k in 0..120 {
            let done = [d.head[0].at / 0.785, d.chest[0].at / 0.39, d.raise.at / 3.];
            for (t, done) in there.iter_mut().zip(done) {
                if *t == 0. && done > 0.5 {
                    *t = k as f32 * DT;
                }
            }
            d.advance(O, 0., Act::Aim, 0., 0., DT);
        }
        assert!(there[0] > 0. && there[0] + 0.05 < there[1] && there[1] < there[2] && there[2] < 0.4, "{there:?}");
        assert!(d.raise.at > 2.8, "{}", d.raise.at);
    }

    /// First a sound, then the intruder: the left hand stays where it is.
    #[test]
    fn a_second_fright_does_not_take_the_hand_off_the_weapon() {
        let mut d = Drill::of(1, wits(Mood::Check));
        (0..240).for_each(|_| d.advance(O, 0., Act::Alert, 0., 0., DT));
        assert!(d.grab.at > 0.95, "{}", d.grab.at);
        d.told(wits(Mood::Fight));
        for _ in 0..120 {
            d.advance(O, 0., Act::Aim, 0., 0., DT);
            assert!(d.grab.at > 0.95, "{}", d.grab.at);
        }
    }

    /// The butt arrives when the rules say that it hurts, however slow somebody is.
    #[test]
    fn a_blow_lands_when_it_hurts() {
        for role in [Role::Guard, Role::Enforcer, Role::Protector] {
            let mut d = Drill::of(1, Wits { windup: windup(role), ..wits(Mood::Fight) });
            d.advance(O, 0., Act::Alert, 0., 0., DT);
            for _ in 0..(windup(role) / DT) as usize {
                d.advance(O, 0., Act::Strike, 0., 0., DT);
            }
            let (t, much) = d.blow().unwrap();
            assert!((t - Act::STRIKE_HIT).abs() < 0.02 && much > 0.99, "{role:?} {t} {much}");
            // And it swings out, although the rules are done with it.
            (0..36).for_each(|_| d.advance(O, 0., Act::Alert, 0., 0., DT));
            assert!(d.blow().is_some_and(|(t, much)| t > Act::STRIKE_HIT + 0.25 && much > 0.9));
        }
    }

    /// Nothing here may ever run away, whatever happens to somebody.
    #[test]
    fn no_spring_ever_breaks() {
        let mut d = Drill::of(9, Wits::default());
        for k in 0..120 * 60 {
            let l = |n| luck(9, k / 17, n);
            if k % 17 == 0 {
                let mood = [Mood::Calm, Mood::Wary, Mood::Check, Mood::Seek, Mood::Hunt, Mood::Fight][(l(1) * 5.99) as usize];
                d.told(Wits { mood, look: Some(V(l(2) - 0.5, l(3) - 0.5, l(4) - 0.5)), keen: l(5), scan: l(6) > 0.5, ..Wits::default() });
                if l(7) > 0.8 { d.fired(1.6) }
                if l(8) > 0.95 { d.parried() }
            }
            let v = V(l(9) - 0.5, 0., l(10) - 0.5) * 9.;
            d.advance(v * DT, l(11) * 6., Act::Walk, l(12), v.len(), DT);
            assert!(d.lag.at().len() < 0.32 && d.tip.at().len() < 1.3 && d.nod.at().len() < 0.8, "{k}: {:?} {:?} {:?}", d.lag.at(), d.tip.at(), d.nod.at());
            assert!((-0.6..3.6).contains(&d.raise.at) && d.head[0].at.abs() < 1.9, "{k}: {d:?}");
        }
    }
}

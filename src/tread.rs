//! How everybody walks: a manner of their own, feet that stay where they came down, hips that
//! follow the head.
//!
//! A recording of somebody walking is a body that stays in place above feet that slide back. It
//! looks right only while the real body moves exactly as the recorded one did, and nobody in a
//! game does that: they set off, stop, turn a corner, get pushed. So the feet are kept here. Each
//! remembers where in the world it came down and which way it points, and stays there until its
//! turn comes. While it is in the air it makes up for whatever has gathered meanwhile.
//!
//! * **Walking**: the way covered drives the steps, as before, but the length of a step belongs to
//!   the person and to the pace. `PACES` says what the recordings of gaits.nac do with the feet,
//!   and src/gaits.rs plays those recordings.
//! * **Setting off** starts with the weight on one leg and the other one about to lift. From a
//!   posture at rest it is a recording, and so is a wide turn of somebody calm (footwork.rs).
//! * **Stopping** leaves the feet where they are. The one in the air comes down, then the one
//!   that was left behind is put beside it. Whoever knows where they will stop puts the last two
//!   down right there, and how the body comes to rest is a recording.
//! * **Turning on the spot**: the body twists above the feet until one of them has to follow.
//! * **Stairs**: every foot knows the height of the floor it stands on, and goes from one stair to
//!   another. The body is carried between the two. Whoever walks takes shorter steps there.
//! * **Corners**: the head looks round first, the hips come after it, and the body leans in.
//!
//! The picture is made from it, and one rule asks for it: a step sounds, and glass crunches, when
//! the foot lands. So the feet belong into a save like everything else.
//! Whoever has no manner (`manner == 0`), like the player, is left to motion.rs and soles.rs.
use super::*;
use footwork::{between, Playing};
use std::f32::consts::PI;

/// What one recording does with the feet, as tools/actor_gaits.py measured it, on a body whose
/// pelvis is 0.895 m high. Metres and shares of a double step.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub name: &'static str,
    /// Double steps in the recording. Nobody who limps or sways takes two equal ones.
    pub laps: u8,
    pub speed: f32,
    /// One double step.
    pub stride: f32,
    /// How far ahead of the body the ankle is when the foot lands, and how far beside its middle.
    ahead: f32,
    wide: f32,
    /// How long the foot stays.
    duty: f32,
}
const fn pace(name: &'static str, laps: u8, [speed, stride, ahead, wide, duty]: [f32; 5]) -> Pace {
    Pace { name, laps, speed, stride, ahead, wide, duty }
}
/// Printed by `tools/pack_actors.py -- SOURCE gaits`, in the order of the file.
pub const PACES: [Pace; 35] = [
    pace("m_stroll", 1, [0.693, 1.086, 0.262, 0.086, 0.673]),
    pace("m_slow1", 1, [0.821, 1.204, 0.279, 0.069, 0.582]),
    pace("m_slow2", 1, [0.882, 1.117, 0.276, 0.074, 0.671]),
    pace("m_plain0", 1, [1.402, 1.496, 0.291, 0.057, 0.538]),
    pace("m_plain1", 1, [1.012, 1.214, 0.305, 0.077, 0.645]),
    pace("m_plain2", 1, [1.348, 1.438, 0.318, 0.069, 0.543]),
    pace("m_brisk1", 1, [1.495, 1.595, 0.275, 0.078, 0.535]),
    pace("m_brisk2", 1, [2.003, 1.803, 0.350, 0.052, 0.509]),
    pace("m_cool1", 1, [1.048, 1.327, 0.290, 0.087, 0.572]),
    pace("m_cool2", 1, [1.336, 1.514, 0.299, 0.039, 0.544]),
    pace("m_hurt", 2, [0.713, 0.903, 0.229, 0.080, 0.648]),
    pace("m_drunk", 2, [0.816, 1.020, 0.232, 0.090, 0.656]),
    pace("m_trot1", 1, [2.411, 1.848, 0.194, 0.094, 0.408]),
    pace("m_trot2", 1, [2.539, 2.031, 0.178, 0.037, 0.334]),
    pace("m_run0", 1, [3.075, 2.357, 0.190, 0.024, 0.299]),
    pace("m_run1", 1, [2.880, 2.112, 0.176, 0.071, 0.358]),
    pace("m_race", 1, [5.839, 3.504, 0.299, 0.062, 0.286]),
    pace("f_stroll", 1, [0.926, 1.297, 0.262, 0.060, 0.615]),
    pace("f_slow1", 1, [0.887, 1.331, 0.244, 0.021, 0.587]),
    pace("f_slow2", 1, [0.938, 1.282, 0.244, 0.073, 0.616]),
    pace("f_plain0", 1, [1.295, 1.597, 0.279, 0.013, 0.524]),
    pace("f_plain1", 1, [1.214, 1.457, 0.323, 0.054, 0.580]),
    pace("f_plain2", 1, [1.322, 1.630, 0.289, 0.010, 0.534]),
    pace("f_plain3", 1, [0.935, 1.277, 0.275, 0.063, 0.646]),
    pace("f_brisk1", 1, [1.530, 1.582, 0.272, 0.048, 0.508]),
    pace("f_brisk2", 1, [1.918, 1.790, 0.334, 0.062, 0.513]),
    pace("f_cool1", 1, [0.880, 1.173, 0.296, 0.024, 0.581]),
    pace("f_proud", 1, [1.154, 1.384, 0.277, 0.055, 0.612]),
    pace("f_hurt", 1, [1.305, 1.348, 0.228, 0.085, 0.565]),
    pace("f_drunk", 1, [0.904, 1.176, 0.247, 0.098, 0.647]),
    pace("f_trot1", 1, [2.269, 1.891, 0.095, 0.051, 0.325]),
    pace("f_trot2", 1, [1.906, 1.525, 0.105, 0.045, 0.396]),
    pace("f_run0", 1, [3.157, 2.631, 0.132, 0.012, 0.300]),
    pace("f_run1", 1, [2.765, 2.120, 0.157, 0.048, 0.348]),
    pace("f_race", 1, [5.379, 3.765, 0.175, 0.047, 0.189]),
];
/// The place of a recording in the table, worked out by the compiler.
const fn of(name: &str) -> u8 {
    let mut i = 0;
    while i < PACES.len() {
        let (a, b) = (PACES[i].name.as_bytes(), name.as_bytes());
        let mut k = 0;
        while k < a.len() && k < b.len() && a[k] == b[k] {
            k += 1;
        }
        if k == a.len() && k == b.len() {
            return i as u8;
        }
        i += 1;
    }
    panic!("no recording has this name")
}

/// How somebody walks.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// Recordings from the slowest to the fastest. Between two of them both are mixed.
    row: &'static [u8],
    /// The pace at which they are most themselves, in metres per second.
    pub speed: f32,
    /// How far the arms swing, as a share of the recording.
    pub arms: f32,
    /// Weight: how far the knees give when a foot lands, and how wide the feet stand.
    pub heavy: f32,
}
macro_rules! manner {
    ($speed:literal, $arms:literal, $heavy:literal, $($name:literal)*) => {
        Manner { row: { const ROW: &[u8] = &[$(of($name)),*]; ROW }, speed: $speed, arms: $arms, heavy: $heavy }
    };
}
/// Number 0 stands for nobody in particular.
static MANNERS: [Manner; 18] = [
    manner!(1.35, 1.0, 0.0, "m_slow2" "m_plain2" "m_brisk2" "m_trot1" "m_run0" "m_race"),
    // Men: the usual, a swagger, a slow swagger, a hurry, tired, hurt, drunk.
    manner!(1.32, 0.95, 0.1, "m_slow2" "m_plain2" "m_brisk2" "m_trot1" "m_run0" "m_race"),
    manner!(1.25, 1.0, 0.1, "m_stroll" "m_cool2" "m_brisk2" "m_trot2" "m_run0" "m_race"),
    manner!(1.02, 0.95, 0.2, "m_stroll" "m_cool1" "m_brisk1" "m_brisk2" "m_trot1" "m_run1" "m_race"),
    manner!(1.48, 1.0, 0.0, "m_slow1" "m_plain0" "m_brisk1" "m_brisk2" "m_trot2" "m_run0" "m_race"),
    manner!(0.90, 0.8, 0.5, "m_slow1" "m_plain1" "m_brisk1" "m_brisk2" "m_trot1" "m_run1" "m_race"),
    manner!(0.74, 0.9, 0.4, "m_hurt" "m_plain1" "m_brisk1" "m_brisk2" "m_trot1" "m_run1" "m_race"),
    manner!(0.82, 1.0, 0.2, "m_drunk" "m_plain1" "m_brisk1" "m_brisk2" "m_trot1" "m_run1" "m_race"),
    // Uniforms: a guard on his round, and somebody in twice the armour.
    manner!(1.35, 1.0, 0.8, "m_slow2" "m_plain0" "m_brisk2" "m_trot2" "m_run1" "m_race"),
    manner!(1.15, 1.0, 1.5, "m_slow1" "m_plain1" "m_brisk1" "m_brisk2" "m_trot1" "m_run1" "m_race"),
    // Women: the usual, proud, at leisure, in a hurry, cool, tired, hurt, drunk.
    manner!(1.28, 0.95, 0.0, "f_slow2" "f_plain2" "f_brisk2" "f_trot1" "f_run0" "f_race"),
    manner!(1.17, 1.0, 0.0, "f_slow1" "f_proud" "f_brisk1" "f_brisk2" "f_trot1" "f_run0" "f_race"),
    manner!(1.05, 0.9, 0.1, "f_stroll" "f_plain1" "f_brisk2" "f_trot1" "f_run1" "f_race"),
    manner!(1.45, 1.0, 0.0, "f_slow2" "f_plain0" "f_brisk1" "f_brisk2" "f_trot1" "f_run0" "f_race"),
    manner!(0.95, 0.9, 0.0, "f_cool1" "f_plain1" "f_brisk2" "f_trot1" "f_run1" "f_race"),
    manner!(0.90, 0.8, 0.4, "f_plain3" "f_plain1" "f_brisk1" "f_brisk2" "f_trot1" "f_run1" "f_race"),
    manner!(1.05, 0.9, 0.3, "f_plain3" "f_hurt" "f_brisk1" "f_brisk2" "f_trot1" "f_run1" "f_race"),
    manner!(0.88, 1.0, 0.2, "f_drunk" "f_plain1" "f_brisk1" "f_brisk2" "f_trot1" "f_run1" "f_race"),
];
/// The manners from here on are those of women.
const WOMEN: u8 = 10;

/// The manner of somebody: a matter of who they are, and then of luck. `who` is their number.
pub fn manner(look: Look, who: u8) -> u8 {
    let luck = chance((who as u32).wrapping_mul(0x9e37).wrapping_add(0x51ab));
    let one = |from: &[u8]| from[(luck * from.len() as f32) as usize % from.len()];
    match look {
        // Every third civilian is a woman, see `role` in actor.rs.
        Look::Civilian(n) if n % 3 == 1 => one(&[10, 12, 13, 14, 10, 11, 12, 15, 13, 14, 10, 17, 11, 15, 16]),
        Look::Civilian(_) => one(&[1, 2, 3, 4, 1, 5, 2, 1, 3, 4, 7, 1, 5, 2, 6]),
        Look::Executive(n) if n % 2 == 1 => one(&[11, 13, 11]),
        Look::Executive(_) | Look::Voss => one(&[1, 4]),
        Look::Scientist(n) if n % 2 == 1 => one(&[10, 13, 15]),
        Look::Scientist(_) => one(&[1, 4, 5]),
        Look::Worker(_) | Look::Technician => one(&[1, 3, 5, 2]),
        // Nobody left the ward in good health.
        Look::Subject(_) => one(&[15, 14, 15]),
        Look::Enforcer | Look::Warden => 9,
        Look::Guard | Look::Marksman | Look::Hunter | Look::Protector => 8,
    }
}
/// How fast somebody without orders likes to walk, in metres per second.
pub fn ease(look: Look, who: u8) -> f32 {
    MANNERS[manner(look, who) as usize].speed
}

/// Two recordings, and how much of the second one belongs to a pace.
#[derive(Clone, Copy, Debug)]
pub struct Blend {
    pub of: [usize; 2],
    pub share: f32,
}
impl Blend {
    fn get(&self, what: impl Fn(&Pace) -> f32) -> f32 {
        let [a, b] = self.of.map(|i| what(&PACES[i]));
        a + (b - a) * self.share
    }
}

/// Seconds of a step that does not lead anywhere, and how high it goes.
const STEP: f32 = 0.38;
pub const HEIGHT: f32 = 0.055;
/// So far a body twists above its feet before one has to follow, in radians.
const LIMIT: f32 = 0.50;
/// So far a foot may stand from where it would be comfortable, in metres.
const APART: f32 = 0.09;
/// Less than that is put right as well, but only after a while.
const SLIGHT: [f32; 2] = [0.16, 0.035];
const PATIENCE: f32 = 0.7;
/// No foot is put down in a new place faster than this, in metres per second.
const FLING: f32 = 3.;
/// Or turned faster than this, in radians per second.
const SPIN: f32 = 9.;
/// Farther than this from its place, a foot is taken up at once.
const STRAIN: f32 = 0.17;
/// No hip gives more than that: a foot is dragged along.
const MOST: f32 = 1.15;
const FARTHEST: f32 = 0.42;
/// Below this nobody walks, they only sway. Metres per second.
const CREEP: f32 = 0.12;

/// Ankles in the posture in which everybody stands (habits.nac), left and then right.
const MAN: [V; 2] = [V(0.095, 0., -0.017), V(-0.146, 0., 0.040)];
const WOMAN: [V; 2] = [V(0.045, 0., -0.032), V(-0.119, 0., -0.027)];
/// How far the toes point outwards in that posture, against the feet of somebody who walks.
const TOES: [[f32; 2]; 2] = [[0.17, -0.38], [0.26, -0.20]];
/// The same for whoever fires or has struck: one foot ahead, against the kick of the weapon.
const BRACED: [V; 2] = [V(0.130, 0., 0.170), V(-0.160, 0., -0.170)];

data! {
/// One foot.
#[derive(Copy, Debug, Default)]
struct Foot {
    /// From the middle of the body to the ankle, along the axes of the world.
    at: V,
    /// Where the walk wants it, in the same way.
    should: V,
    /// Where the recording has it, which knows only people who go where their hips point.
    /// What lies between this and `at` is what src/gaits.rs has to bend the leg for.
    drawn: V,
    /// Which way it points in the world, in radians.
    yaw: f32,
    /// Progress through the air, 0 while it stands.
    swing: f32,
    /// How far it is lifted beyond what the recording does, in metres.
    up: f32,
    /// Where it will come down, against the middle of the body as that is now.
    land: V,
    /// The height in the world of the floor it stands on, or of the way through the air from
    /// one stair to another, and of the floor it left.
    base: f32,
    from: f32,
}
}

data! {
/// The legs of one person.
#[derive(Copy, Debug, Default)]
struct Tread {
    /// Place in the list of manners, 0 for none.
    manner: u8,
    known: bool,
    /// Which half of a recording with two double steps it is.
    lap: bool,
    /// The pace the recordings are chosen by. It follows the real one a little later: nobody
    /// changes from a walk to a run in the middle of a step.
    pace: f32,
    /// How far the body has got from standing to walking, 0 to 1.
    going: f32,
    /// How much of the posture is that of somebody who fires, 0 to 1.
    braced: f32,
    feet: [Foot; 2],
    /// Which way the hips point in the world, and how fast they turn.
    hips: f32,
    spin: f32,
    /// How far the way leads aside from where the hips point, for whoever steps to the side.
    aside: f32,
    /// How fast the body turns, smoothed.
    veer: f32,
    /// How far the body leans ahead and to its left, in radians.
    lean: [f32; 2],
    before: [f32; 2],
    /// Seconds since a foot came down, and whether that was in this very step.
    since: f32,
    landed: bool,
    waited: f32,
    /// How much of all this counts, 0 to 1: nothing for whoever crawls or is thrown about.
    hold: f32,
    /// Whether the floor under the feet is known, and the height at which the body is carried:
    /// between its two feet, wherever the box that the rules move has got to.
    floored: bool,
    body: f32,
    /// How much of a flight of stairs this is, 0 to 1.
    steep: f32,
    /// Metres that a lift has carried them up or down.
    ride: f32,
    /// The recorded turn or start they are in the middle of (footwork.rs).
    play: Playing,
    /// How far somebody who is calm still wants to turn, in radians. The rules say so in every
    /// step in which it is true.
    ask: f32,
    /// Metres to the place where they are going to stop, as far as the rules know it. Or 0.
    left: f32,
}
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Turn about the vertical axis, from +Z towards +X.
fn turned(v: V, yaw: f32) -> V {
    let (s, c) = yaw.sin_cos();
    V(v.0 * c + v.2 * s, v.1, v.2 * c - v.0 * s)
}
/// Whether the feet are free to do all this. Whoever sneaks or is hit has other worries.
fn free(act: Act) -> bool {
    act.on_feet() && !matches!(act, Act::Sneak | Act::Prowl | Act::Stagger | Act::Jog | Act::Sprint)
}
/// Whether the recordings are there.
fn recorded() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| assets::has("gaits.nac"))
}

impl Tread {
    /// Give somebody their manner. Without the recordings they walk as everybody always did.
    pub fn suit(&mut self, look: Look, who: u8) {
        if self.manner == 0 && recorded() {
            self.manner = manner(look, who);
        }
    }
    pub fn mannered(&self) -> &'static Manner {
        // A save that was damaged may hold any number.
        &MANNERS[(self.manner as usize).min(MANNERS.len() - 1)]
    }
    pub fn woman(&self) -> bool {
        self.manner >= WOMEN
    }
    /// How much of a full step the legs take, 0 to 1.
    pub fn amount(&self) -> f32 {
        smooth(self.going)
    }
    /// The recordings for a pace.
    pub fn blend(&self) -> Blend {
        let speed = self.pace;
        let row = self.mannered().row;
        let k = row.iter().rposition(|&i| PACES[i as usize].speed <= speed).unwrap_or(0).min(row.len() - 2);
        let of = [row[k] as usize, row[k + 1] as usize];
        let [a, b] = of.map(|i| PACES[i].speed);
        // A mixture of two styles is neither. Most of the way belongs to the closer one.
        Blend { of, share: smooth((speed - a) / (b - a)) }
    }
    /// Where the feet are in the posture everybody stands in, left and then right.
    fn stance(&self) -> [V; 2] {
        let calm = if self.woman() { WOMAN } else { MAN };
        [0, 1].map(|f| calm[f] + (BRACED[f] - calm[f]) * self.braced)
    }
    /// Tell the feet which posture is on its way: the act before, the act now, and how far the
    /// change has got. Whoever raises a weapon takes a step into it.
    pub fn brace(&mut self, last: Act, act: Act, blend: f32) {
        let of = |a: Act| matches!(a, Act::Aim | Act::Strike) as u8 as f32;
        self.braced = of(last) + (of(act) - of(last)) * smooth(blend);
    }
    /// Where the recordings have a foot at a moment of the double step, against the hips.
    fn pictured(&self, foot: usize, phase: f32, blend: Blend) -> V {
        let still = self.stance()[foot];
        let (stride, ahead, duty) = (blend.get(|p| p.stride), blend.get(|p| p.ahead), blend.get(|p| p.duty));
        let side = [1., -1.][foot] * (blend.get(|p| p.wide) + 0.015 * self.mannered().heavy);
        let z = if phase < duty {
            ahead - stride * phase
        } else {
            // From where the foot stood to the next landing. How the ankle rolls ahead over the
            // toes before that is left to the recording.
            let (from, t) = (ahead - stride * duty, (phase - duty) / (1. - duty));
            from + (ahead - from) * smooth(t)
        };
        still + (V(side, 0., z) - still) * self.amount()
    }

    /// One step of the simulation: the way covered, the direction the body looks in, the smoothed
    /// pace and the direction of the way against the body. `cycle` is the place in the double step.
    pub fn advance(&mut self, act: Act, step: V, facing: f32, speed: f32, heading: f32, back: bool, cycle: &mut f32, dt: f32) {
        self.landed = false;
        let (ask, left) = (std::mem::take(&mut self.ask), std::mem::take(&mut self.left));
        let step = step.flat();
        if !self.known || step.len() > 0.5 {
            (self.known, self.hips, self.spin, self.going) = (true, facing, 0., 0.);
            self.play = Playing::default();
            let stance = self.stance();
            for (foot, at) in self.feet.iter_mut().zip(stance) {
                let at = turned(at, facing);
                *foot = Foot { at, should: at, drawn: at, yaw: facing, ..Foot::default() };
            }
            (self.lean, self.before) = ([0.; 2], [0., facing]);
        }
        let ease = |rate: f32| (dt * rate).min(1.);
        self.since += dt;
        self.hold += (free(act) as u8 as f32 - self.hold) * ease(12.);
        self.pace += (speed - self.pace) * ease(8.);
        let blend = self.blend();
        let duty = blend.get(|p| p.duty);
        let slowest = PACES[self.mannered().row[0] as usize].speed;
        let moving = speed > CREEP && free(act);

        // Recordings of what lies between standing and walking.
        let calm = free(act) && act != Act::Run && self.braced < 0.05 && self.hold > 0.9;
        let stopping = if self.play.stops() { self.play.amount() } else { 1. };
        if self.play.turns() {
            self.play.advance(between(self.before[1], facing), ask, dt);
        } else {
            let way = turned(Z, facing);
            self.play.advance(step.dot(way), 0., dt);
        }
        if self.play.stops() && (!calm || back || left == 0. && speed > 0.9) {
            self.play.end();
        }
        if self.play.turns() && (moving || !calm) || self.play.starts() && (!moving || act != Act::Walk || !calm || back || heading.abs() > 0.8) {
            self.play.end();
        }
        let done = !self.play.plays() || self.play.stops() && self.play.settled();
        if calm && self.going < 0.02 && done && footwork::recorded() {
            if !moving && ask.abs() > footwork::LEAST && self.rests(facing, 0.10) {
                self.play.turn(facing, ask, self.woman());
            } else if moving && act == Act::Walk && !self.play.plays() && (left == 0. || left > 0.6) && !back && heading.abs() < 0.5 && self.rests(facing, 0.07) {
                self.play.start(facing, self.reach(), self.woman());
            }
        }

        if self.play.stops() {
            // The foot that has landed for good points where it will point then, and it does not
            // turn on the floor while the picture changes from one recording to the other.
            let more = (self.play.amount() - stopping).max(0.);
            let toes = TOES[self.woman() as usize];
            for (foot, toes) in self.feet.iter_mut().zip(toes).filter(|(f, _)| f.swing <= 0.) {
                foot.yaw -= toes * more;
            }
        }

        // From standing to walking and back.
        let stops = self.play.stops();
        let goal = if moving && !stops { (speed / slowest).sqrt().min(1. - 0.46 * self.steep) } else { 0. };
        if let Some((t, ahead)) = self.play.setting_off() {
            // The walk will take over when the second step is due, at the moment of it at which
            // the right foot is where it really is. A free arm swings by the same clock (bearing.rs).
            // Or as soon as the leg behind cannot reach any farther.
            let far = |f: usize| (self.feet[f].at - turned(self.stance()[f], facing)).flat().len();
            let off = self.play.off() || self.play.settled_first() && far(0) > 0.36;
            let ahead = if off { self.feet[1].at.dot(turned(Z, facing)) } else { ahead };
            let phase = ((blend.get(|p| p.ahead) - ahead) / blend.get(|p| p.stride)).clamp(0., duty) + 0.5;
            *cycle = (phase - 0.3 * (1. - t)).rem_euclid(1.);
            if off {
                self.going = goal;
                self.play.end();
                for f in 0..2 {
                    let own = self.pictured(f, (*cycle + 0.5 * f as f32).rem_euclid(1.), blend);
                    self.feet[f].should = turned(own, self.hips);
                }
            }
        }
        let starts = self.play.starts();
        if moving && self.going < 0.02 && !starts && !stops {
            // The weight goes onto one leg first. The foot that is farther behind sets off.
            let way = turned(Z, facing + heading) * if back { -1. } else { 1. };
            let behind = |f: usize| self.feet[f].at.dot(way) - self.feet[f].swing;
            let first = if (behind(0) - behind(1)).abs() < 0.03 { (*cycle > 0.5) as usize } else { (behind(1) < behind(0)) as usize };
            // The other one is right under the body now, which in the middle of a walk happens a
            // little later. If the steps began at their beginning, it would be left behind.
            let middle = blend.get(|p| p.ahead) / blend.get(|p| p.stride) + 0.5;
            *cycle = (if back { 0.04 } else { duty + (middle - duty).max(0.) * 0.6 } + 0.5 * first as f32).rem_euclid(1.);
        }
        // The first steps are short ones, or the leg that stays would be stretched far behind.
        if !starts {
            self.going += (goal - self.going).clamp(-dt * 2.9, dt * (1.6 + 0.5 * speed));
        }
        let was = *cycle;
        let stride = blend.get(|p| p.stride) * self.amount().max(0.45);
        // Nobody's legs go faster than that. Whoever dashes off is ahead of them for a moment.
        // And nobody lets the first step wait until the body has fallen ahead of it.
        let least = if moving && self.going < 0.9 { 1.15 * dt * smooth(speed / 0.35) } else { 0. };
        let on = (step.len() / stride).max(least).min(2.2 * dt) * if back { -1. } else { 1. };
        if self.going > 0. {
            *cycle = (was + on).rem_euclid(1.);
            self.lap ^= was + on >= 1. || was + on < 0.;
        }

        // The hips come after the head. Standing, they are held between the feet.
        let goal = if moving || self.going > 0.3 {
            facing + heading
        } else if self.play.turns() {
            self.play.hips()
        } else {
            let [a, b] = self.feet.map(|f| between(facing, f.yaw));
            facing + (a + b) * 0.25
        };
        const HASTE: f32 = 13.;
        self.spin += (between(self.hips, goal) * HASTE * HASTE - self.spin * 2. * HASTE) * dt;
        self.hips += self.spin * dt;
        self.hips = facing + between(facing, self.hips).clamp(-1.2, 1.2);

        let off = if moving && step.len() > 0.1 * dt {
            let way = step * if back { -1. } else { 1. };
            between(facing + heading, way.0.atan2(way.2)).clamp(-0.7, 0.7)
        } else {
            0.
        };
        self.aside += (off - self.aside) * ease(10.);

        // Leaning into a corner, and against the push of setting off and stopping.
        let bent = between(self.before[1], facing) / dt.max(1e-6);
        self.veer += (bent - self.veer) * ease(9.);
        let push = (speed - self.before[0]) / dt.max(1e-6);
        self.before = [speed, facing];
        let want = [(push * 0.022).clamp(-0.07, 0.08) + 0.010 * speed.min(3.), (speed * self.veer * 0.045).clamp(-0.13, 0.13) * self.amount()];
        for (lean, want) in self.lean.iter_mut().zip(want) {
            *lean += (want - *lean) * ease(5.);
        }

        let walking = moving && self.going > 0. && !starts && !stops;
        // Where they are going to stand, seen from here.
        let there = turned(Z * if stops { self.play.left() } else { left }, facing + heading);
        let posts = walking && !back && left > 0. && left < 0.8 && calm && footwork::recorded();
        let amount = self.amount();
        let toes = TOES[self.woman() as usize];
        let aloft = self.feet.map(|f| f.swing > 0.);
        for f in 0..2 {
            let phase = (*cycle + 0.5 * f as f32).rem_euclid(1.);
            let own = self.pictured(f, phase, blend);
            let should = turned(own, self.hips + self.aside * amount);
            let stance = self.stance()[f];
            let foot = &mut self.feet[f];
            let gap = foot.at - foot.should;
            let old = foot.swing;
            // Where the feet of somebody who turns quickly will be needed.
            let lead = if walking { self.hips + 0.5 * self.aside + (self.spin * 0.10).clamp(-0.35, 0.35) } else { facing + (self.veer * 0.10).clamp(-0.3, 0.3) };
            // Standing, the foot is put where it will be right when the hips have come round too.
            let gap = if walking { gap } else { foot.at - turned(stance, lead) };
            let aim = if walking { should } else { turned(stance, lead) };
            let away = between(self.hips, foot.yaw);
            let off = (foot.at - foot.should).flat().len();
            let due = self.play.due(f, foot.swing > 0.);
            let (lead, aim) = match due.map(|d| d.to) {
                Some(Some((at, yaw))) if starts => (facing + yaw, turned(at, facing)),
                Some(Some((at, yaw))) => (yaw, at),
                Some(None) => (self.play.goal(), turned(stance, self.play.goal())),
                None => (lead, aim),
            };
            let (lead, aim) = if stops { (facing, turned(stance, facing) + there) } else { (lead, aim) };
            // The last steps are as long as they have to be: one of them ends where the foot
            // is going to stay.
            let post = turned(stance, facing) + there - foot.land;
            let posted = posts && old > 0. && post.flat().len() < 0.20;
            let (lead, aim) = if posted { (lead + toes[f] * smooth(foot.swing * 1.3), aim + post.flat() * smooth(foot.swing)) } else { (lead, aim) };
            let gap = if due.is_some() { foot.at - aim } else { gap };
            let through = if back { (1. - phase) / (1. - duty) } else { (phase - duty) / (1. - duty) };
            if walking && old <= 0. && !aloft[1 - f] && off > STRAIN {
                // Round a sharp corner the leg behind is pulled along before its time.
                foot.swing = 1e-4;
            }
            if walking && phase >= duty {
                // One that set off early waits in the air for the others.
                // And nobody skips the beginning, or the knee would snap.
                foot.swing = through.max(old).min(old + 7. * dt).clamp(1e-4, 0.97);
            } else if let Some(due) = due {
                foot.swing = due.swing.max(old).min(old + 10. * dt);
            } else if old > 0. {
                let hurry = 1. + 0.5 * self.braced + self.veer.abs().min(5.) * 0.2 + (away.abs() - LIMIT).max(0.) * 1.5 + (off - 0.25).max(0.) * 2.;
                foot.swing += dt / STEP * hurry;
                // Walking on, it has to be down when the body comes over it.
                if walking {
                    foot.swing += on.abs() * 3.;
                }
            }
            if foot.swing > 0. {
                // Off the floor first, and then away.
                let left = |t: f32| 1. - smooth((t - 0.13) / 0.70);
                let keep = (left(foot.swing) / left(old).max(1e-4)).clamp(0., 1.);
                let to = aim + gap * keep;
                let by = to - foot.at;
                // Whoever sets off in the middle of a small step takes the foot along, it does
                // not jump to where the longer step would have it by now.
                let most = if walking || due.is_some() { FLING + 1.4 * speed } else { FLING };
                foot.at = foot.at + by * (most * dt / by.len().max(1e-6)).min(1.);
                foot.land = if walking {
                    turned(stance + (V([1., -1.][f] * blend.get(|p| p.wide), 0., blend.get(|p| p.ahead)) - stance) * amount, lead)
                        + step * (1. / on.abs().max(1e-5)).min(400.) * ((1. - duty) * (1. - foot.swing.min(1.)))
                } else {
                    aim
                };
                // Nor does it spin when the hips have another opinion than the head.
                let spin = if due.is_some() { SPIN * 1.6 } else { SPIN } * dt;
                foot.yaw += between(foot.yaw, lead - between(foot.yaw, lead) * keep).clamp(-spin, spin);
                // In the air it may run ahead of the hips, but never point backwards: there the
                // short way round changes its side, and the knee with it.
                foot.yaw = self.hips + between(self.hips, foot.yaw).clamp(-MOST - 0.35, MOST + 0.35);
                // A tiny correction is a shuffle, a long one a stride.
                let far = ((away.abs() / LIMIT).max(off / 0.2) + 0.35).clamp(0.35, 1.);
                // The recording lifts a foot only when it is due.
                let own = if walking && phase >= duty { 1. - self.going } else { 1. };
                // A recording lifts it as well. But boots that only brush over the floor look as if
                // they slid.
                let own = own * (1. - if self.play.turns() || stops { 0.35 } else { 1. } * self.play.amount());
                let up = HEIGHT * (foot.swing.min(1.) * PI).sin().max(0.).sqrt() * far * own.max(0.12);
                foot.up += (up - foot.up) * ease(40.);
                if !walking && (foot.at - aim).len() > 0.02 {
                    // It had almost landed where the next step would have gone. Not yet.
                    foot.swing = foot.swing.min(0.96);
                }
                if foot.swing >= 1. || walking && phase < duty && old > 0.85 {
                    (foot.swing, self.landed) = (0., true);
                }
            } else {
                // It stands. The body moves on above it.
                foot.at = foot.at - step;
                foot.up += (0. - foot.up) * ease(30.);
                let gap = foot.at - should;
                if gap.len() > FARTHEST {
                    foot.at = should + gap.unit() * FARTHEST;
                }
                foot.yaw = self.hips + between(self.hips, foot.yaw).clamp(-MOST, MOST);
            }
            (foot.should, foot.drawn) = (should, turned(own, self.hips));
        }
        if self.landed {
            self.since = 0.;
            let last = (0..2).find(|&f| aloft[f] && self.feet[f].swing <= 0.);
            if let Some(f) = last.filter(|_| posts && !self.play.plays()) {
                let off = self.feet[f].at - turned(self.stance()[f], facing) - there;
                if off.flat().len() < 0.07 && self.feet[1 - f].swing <= 0. {
                    self.play.stop(facing, left, 1 - f, self.woman());
                }
            }
        }

        if walking || !free(act) {
            self.waited = 0.;
        } else if self.play.plays() {
            self.waited = 0.;
        } else if self.feet.iter().all(|f| f.swing <= 0.) {
            // Standing: is a foot in the wrong place?
            let wrong = self.feet.map(|f| [between(facing, f.yaw).abs(), (f.at - f.should).flat().len()]);
            let bad = wrong.map(|[turn, off]| (turn / LIMIT).max(off / APART));
            let slight = wrong.iter().any(|[turn, off]| *turn > SLIGHT[0] || *off > SLIGHT[1]);
            self.waited = if slight { self.waited + dt } else { 0. };
            if bad[0].max(bad[1]) > 1. || self.waited > PATIENCE {
                // Equal feet: the one on the side of the turn goes first, or the legs would cross.
                let first = if (bad[0] - bad[1]).abs() < 0.1 {
                    (between(self.feet[0].yaw, facing) < 0.) as usize
                } else {
                    (bad[1] > bad[0]) as usize
                };
                self.feet[first].swing = 1e-4;
            }
        }
    }

    /// Whether both feet are where they belong while somebody stands. That is where the
    /// recordings begin.
    fn rests(&self, facing: f32, off: f32) -> bool {
        let stance = self.stance();
        (0..2).all(|f| {
            let foot = &self.feet[f];
            foot.swing <= 0. && between(facing, foot.yaw).abs() < 0.35 && (foot.at - turned(stance[f], facing)).flat().len() < off
        })
    }
    /// How long the steps of somebody are, against those of the people who were recorded.
    fn reach(&self) -> f32 {
        let usual = Tread { pace: self.mannered().speed, ..*self };
        (usual.blend().get(|p| p.stride) / 1.5).clamp(0.65, 1.1)
    }
    /// The rules turn somebody who is calm, with `gap` radians left before this step and `rate`
    /// as the fastest they may. Returns how fast it goes.
    pub fn unhurried(&mut self, gap: f32, rate: f32, dt: f32) -> f32 {
        if self.manner == 0 || !footwork::recorded() || self.going > 0.3 {
            return rate;
        }
        // One thing after the other: first both feet on the floor and the
        // body at rest, and then round. But nobody waits for ever because somebody pushes them.
        let busy = self.play.stops() && !self.play.settled() || !self.play.turns() && (self.feet.iter().any(|f| f.swing > 0.) || self.before[0] > CREEP && self.since < 0.7);
        let rate = if busy && gap.abs() > footwork::LEAST { 0. } else { footwork::unhurried(gap, self.veer, rate) };
        self.ask = gap - gap.clamp(-rate * dt, rate * dt);
        rate
    }
    /// Whether somebody is still turning round, and should not walk off yet.
    pub fn turning(&self) -> bool {
        self.play.turns() && !self.play.settled()
    }

    /// Find the floor under the feet. `p` is where the rules have the body, `rise` how far they
    /// moved it up or down in this step.
    pub fn settle(&mut self, nav: &nav::Nav, p: V, rise: f32, dt: f32) {
        let floor = |at: V| nav.ground_within(p + at.flat(), 1.1, 0.8);
        // A shoe that is only half on a stair stands on that stair.
        let under = |at: V, yaw: f32| {
            let [heel, ball] = [0.015, 0.165].map(|z| floor(at + turned(Z * z, yaw)));
            heel.into_iter().chain(ball).reduce(f32::max)
        };
        // Stairs lift somebody all at once, a lift does it bit by bit.
        self.ride = if rise == 0. { 0. } else if rise.abs() < 0.1 { self.ride + rise.abs() } else { self.ride };
        let carried = self.ride > 0.4;
        if !self.floored || self.feet.iter().any(|f| (f.base - p.1).abs() > 1.4) {
            for f in &mut self.feet {
                f.base = under(f.at, f.yaw).unwrap_or(p.1);
                f.from = f.base;
            }
            (self.floored, self.body) = (true, (self.feet[0].base + self.feet[1].base) * 0.5);
        }
        let ease = |rate: f32| (dt * rate).min(1.);
        let moving = self.going > 0.02;
        if moving {
            let way = turned(Z * 0.5, self.hips);
            let [a, b] = [way, way * -1.].map(|w| floor(w).unwrap_or(p.1));
            self.steep += (smooth(((a - b).abs() - 0.32) / 0.15) - self.steep) * ease(6.);
        }
        for f in &mut self.feet {
            let (goal, fast) = if carried {
                (p.1, 4.)
            } else if f.swing > 0. {
                let goal = under(f.land, f.yaw).unwrap_or(f.from);
                let t = f.swing.min(1.);
                // Up first and then ahead, or ahead first and then down.
                let way = if goal > f.from { f.from + (goal - f.from) * smooth(t / 0.42) } else { goal + (f.from - goal) * (1. - smooth((t - 0.3) / 0.65)) };
                // Not through the edge of a stair on the way.
                let edge = if goal == f.from { way } else { under(f.at, f.yaw).unwrap_or(way).min(goal.max(f.from)) };
                (way.max(edge), 4.5)
            } else {
                f.from = f.base;
                if self.since > 0.4 && self.known { (f.base, 1.) } else { (under(f.at, f.yaw).unwrap_or(p.1), 1.5) }
            };
            f.base += (goal - f.base).clamp(-fast * dt, fast * dt);
        }
        let between = (self.feet[0].base + self.feet[1].base) * 0.5;
        self.body += (between - self.body) * ease(if carried { 40. } else { 9. });
    }

    /// How far the hips are pushed over the leg that carries, in metres to the left, while the
    /// other foot takes a step that leads nowhere.
    pub fn shift(&self) -> f32 {
        let [l, r] = self.feet.map(|f| (f.swing.min(1.) * PI).sin());
        (r - l) * 0.035 * (1. - self.amount()) * (1. - self.play.amount())
    }
    /// How far the knees give after a landing, in metres.
    pub fn dip(&self) -> f32 {
        let t = self.since / 0.26;
        if t >= 1. { 0. } else { 0.017 * self.mannered().heavy * (t * PI).sin() * self.amount() }
    }
    /// Everything the picture depends on.
    pub fn numbers(&self) -> [u32; 17] {
        let [a, b] = self.feet;
        [self.going, a.at.0 + a.yaw, a.at.2 + a.up, b.at.0 + b.yaw, b.at.2 + b.up, self.hips, self.lean[0], self.lean[1], self.since.min(1.), self.hold, self.pace, a.swing - b.swing + self.lap as u8 as f32 * 4., a.base, b.base, self.body, self.play.t + self.play.take as f32 * 2. + self.play.share * 0.1, self.play.old_t + self.play.old as f32 * 2. + self.play.old_share * 0.1]
            .map(f32::to_bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    #[test]
    fn everybody_has_a_manner_that_suits_them() {
        for who in 1..=255u8 {
            for n in 0..6 {
                let women = [(Look::Civilian(n), n % 3 == 1), (Look::Executive(n), n % 2 == 1), (Look::Scientist(n), n % 2 == 1), (Look::Subject(n), true), (Look::Worker(n), false), (Look::Guard, false)];
                for (look, woman) in women {
                    let m = manner(look, who);
                    assert!(m > 0 && (m >= WOMEN) == woman, "{look:?} number {who} walks like {m}");
                    assert!((0.7..1.6).contains(&ease(look, who)));
                }
            }
        }
        let crowd: std::collections::HashSet<u8> = (1..60).map(|who| manner(Look::Civilian(0), who)).collect();
        assert!(crowd.len() >= 6, "a crowd walks in {} ways", crowd.len());
        for m in &MANNERS {
            let speeds: Vec<f32> = m.row.iter().map(|&i| PACES[i as usize].speed).collect();
            assert!(speeds.windows(2).all(|w| w[0] < w[1]), "from slow to fast: {speeds:?}");
        }
    }

    #[test]
    fn whoever_stops_puts_the_feet_side_by_side() {
        for stop in 0..12 {
            let mut t = Tread { manner: 1, ..Tread::default() };
            let (mut cycle, mut speed) = (0., 0.);
            for i in 0..600 {
                let v = if i < 240 + stop * 9 { 1.3 } else { 0. };
                speed += (v - speed) * 0.1;
                t.advance(if v > 0. { Act::Walk } else { Act::Idle }, Z * (speed * DT), 0., speed, 0., false, &mut cycle, DT);
            }
            for (foot, at) in t.feet.iter().zip(MAN) {
                assert!((foot.at - at).len() < 0.05 && foot.swing == 0., "stopped at {stop}: {foot:?}");
            }
        }
    }

    /// A push from the front, or a turn towards the player, in the middle of a step.
    #[test]
    fn no_foot_is_put_elsewhere_at_once_when_somebody_is_thrown_back_or_spun_round() {
        for after in 0..40 {
            for (back, spun) in [(-3f32, 0f32), (0., 3.), (-3., -2.5)] {
                let mut t = Tread { manner: 1, ..Tread::default() };
                let (mut cycle, mut facing) = (0., 0f32);
                let mut old: Option<[Foot; 2]> = None;
                for i in 0..360 {
                    let late = i > 120 + after * 3;
                    let v = if late { back * (1. - (i - 120 - after * 3) as f32 / 60.).max(0.) } else { 1.3 };
                    facing += if late { (spun - facing).clamp(-9. * DT, 9. * DT) } else { 0. };
                    let act = if v == 0. { Act::Alert } else { Act::Walk };
                    let step = Z * (v * DT);
                    t.advance(act, step, facing, v.abs(), 0., v < 0., &mut cycle, DT);
                    for (f, was) in t.feet.iter().zip(old.unwrap_or(t.feet)) {
                        let far = (f.at - was.at + step).len();
                        assert!(far < 0.16 && between(f.yaw, was.yaw).abs() < 0.30, "{after} {back} {spun} step {i}: {far} m, {was:?} to {f:?}");
                        assert!(between(t.hips, f.yaw).abs() < MOST + 0.36, "twisted: {f:?}");
                    }
                    old = Some(t.feet);
                }
            }
        }
    }

    #[test]
    fn whoever_turns_on_the_spot_never_has_both_feet_in_the_air() {
        for angle in [-3.0f32, -1.6, -0.7, 0.9, 2.2, 3.1] {
            let mut t = Tread { manner: 1, ..Tread::default() };
            let (mut cycle, mut facing) = (0., 0f32);
            let mut landed = 0;
            for _ in 0..480 {
                facing += (angle - facing).clamp(-3. * DT, 3. * DT);
                t.advance(Act::Alert, O, facing, 0., 0., false, &mut cycle, DT);
                assert!(t.feet.iter().any(|f| f.swing == 0.), "nobody flies");
                landed += t.landed as i32;
            }
            assert!((2..=8).contains(&landed), "{landed} steps for a turn of {angle}");
            assert!(t.feet.iter().all(|f| between(f.yaw, facing).abs() < 0.2), "{angle}: {:?}", t.feet);
        }
    }
}

//! Draws animated people.
//!
//! The pieces, in the order a frame uses them:
//!
//! 1. [`Motion`] (motion.rs) says what a character is doing.
//! 2. [`Library`] turns that into a [`Pose`]: one rotation per bone relative to
//!    its parent, sampled from clips and mixed.
//! 3. [`Body::place`] walks the skeleton from the pelvis outwards using this
//!    avatar's own limb lengths, which gives every bone a place in the world.
//! 4. The vertex shader (actor.vert) moves each vertex with its bones.
//!
//! Retargeting falls out of step 3. Clips hold only rotations, so one walk plays
//! on every avatar. The pelvis height is scaled by leg length, which keeps the
//! feet on the ground.
//!
//! Files come from tools/pack_actors.py, which documents their byte layout.
//! Security characters add rigid plates from armor.rs to the same mesh.
use super::*;
use crate::motion::{Act, Look, Motion};
use std::mem::size_of;

/// The player builds on the same skeletons, clips and shaders.
#[path = "hero.rs"]
pub(super) mod hero;
/// The shape of the arm that carries the launcher.
#[path = "sleeve.rs"]
pub(super) mod sleeve;
/// Limp bodies: from the points of ragdoll.rs to the bones of a person.
#[path = "droop.rs"]
mod droop;
#[path = "cramp.rs"]
mod cramp;
/// The last second of somebody taken from behind.
#[path = "throes.rs"]
mod throes;
#[path = "habit.rs"]
mod habit;
#[path = "gaits.rs"]
mod gaits;
/// Weapon, head and back of people on duty.
#[path = "bearing.rs"]
mod bearing;
#[path = "evening.rs"]
mod evening;
#[cfg(test)]
#[path = "silhouette.rs"]
mod silhouette;
#[path = "roots.rs"]
mod roots;
#[path = "telephone.rs"]
mod telephone;
#[path = "worklight.rs"]
mod worklight;
#[path = "machines.rs"]
pub(super) mod machines;
/// The guards, if their file is there.
#[path = "squad.rs"]
mod squad;
#[path = "thin.rs"]
mod thin;

/// Bones per avatar. The order is BONES in tools/actor_rig.py.
const BONES: usize = 34;
/// Extra matrix after the body bones that positions the held weapon.
pub(super) const WEAPON: usize = BONES;
/// Matrices sent to the GPU: every bone, plus one for the weapon.
const SLOTS: usize = BONES + 1;

/// Indices of the bones that code refers to by name.
#[allow(non_snake_case)]
pub(super) mod Bone {
    pub const SPINE: usize = 1;
    pub const SPINE1: usize = 2;
    pub const CHEST: usize = 3;
    pub const NECK: usize = 4;
    pub const HEAD: usize = 5;
    /// First of clavicle, upper arm, forearm, hand and six finger bones.
    pub const L_ARM: usize = 6;
    pub const R_ARM: usize = 16;
    pub const R_HAND: usize = 19;
    /// First of thigh, calf, foot, toe.
    pub const L_LEG: usize = 26;
    pub const R_LEG: usize = 30;
}

// ------------------------------------------------------------------ rotations

/// A rotation as a unit quaternion (x, y, z, w).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Quat([f32; 4]);

impl Quat {
    /// The rotation that changes nothing.
    const NONE: Quat = Quat([0., 0., 0., 1.]);

    /// Turn about the vertical axis. Positive angles turn +Z towards +X.
    fn yaw(angle: f32) -> Quat {
        let (s, c) = (angle * 0.5).sin_cos();
        Quat([0., s, 0., c])
    }

    /// Apply `b` first, then `self`.
    fn then(self, b: Quat) -> Quat {
        let ([ax, ay, az, aw], [bx, by, bz, bw]) = (self.0, b.0);
        Quat([
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ])
    }

    /// The opposite rotation.
    fn inverse(self) -> Quat {
        let [x, y, z, w] = self.0;
        Quat([-x, -y, -z, w])
    }

    /// The images of the X, Y and Z axes, i.e. the matrix columns.
    fn axes(self) -> [V; 3] {
        let [x, y, z, w] = self.0;
        [
            V(
                1. - 2. * (y * y + z * z),
                2. * (x * y + z * w),
                2. * (x * z - y * w),
            ),
            V(
                2. * (x * y - z * w),
                1. - 2. * (x * x + z * z),
                2. * (y * z + x * w),
            ),
            V(
                2. * (x * z + y * w),
                2. * (y * z - x * w),
                1. - 2. * (x * x + y * y),
            ),
        ]
    }

    /// Turn a vector by this rotation.
    fn rotate(self, v: V) -> V {
        let [x, y, z] = self.axes();
        x * v.0 + y * v.1 + z * v.2
    }

    /// Inverse of [`Quat::axes`], for a right-handed orthonormal frame.
    fn from_axes([x, y, z]: [V; 3]) -> Quat {
        // Four equivalent formulas divide by a different component. Use the one
        // with the largest divisor to avoid losing precision.
        let q = if x.0 + y.1 + z.2 > 0. {
            [y.2 - z.1, z.0 - x.2, x.1 - y.0, 1. + x.0 + y.1 + z.2]
        } else if x.0 > y.1 && x.0 > z.2 {
            [1. + x.0 - y.1 - z.2, x.1 + y.0, z.0 + x.2, y.2 - z.1]
        } else if y.1 > z.2 {
            [x.1 + y.0, 1. - x.0 + y.1 - z.2, y.2 + z.1, z.0 - x.2]
        } else {
            [z.0 + x.2, y.2 + z.1, 1. - x.0 - y.1 + z.2, x.1 - y.0]
        };
        Quat(q).unit()
    }

    /// Rescale to length 1. Only unit quaternions are pure rotations.
    fn unit(self) -> Quat {
        let n = self.0.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9);
        Quat(self.0.map(|v| v / n))
    }

    /// Blend towards `b`. A straight line between nearby rotations, normalised,
    /// is indistinguishable from the exact arc and much cheaper.
    fn mix(self, b: Quat, t: f32) -> Quat {
        let dot: f32 = self.0.iter().zip(b.0).map(|(a, b)| a * b).sum();
        // q and -q are the same rotation. Flip one to take the short way round.
        let sign = if dot < 0. { -t } else { t };
        Quat(std::array::from_fn(|i| {
            self.0[i] * (1. - t) + b.0[i] * sign
        }))
        .unit()
    }
}

/// A rigid placement: rotate, then move.
#[derive(Clone, Copy, Debug)]
struct Frame {
    turn: Quat,
    at: V,
}

impl Frame {
    /// The placement of `b`, given relative to this one.
    fn then(self, b: Frame) -> Frame {
        Frame {
            turn: self.turn.then(b.turn),
            at: self.at + self.turn.rotate(b.at),
        }
    }

    /// The placement that undoes this one: world space back to local space.
    fn inverse(self) -> Frame {
        let turn = self.turn.inverse();
        Frame {
            turn,
            at: turn.rotate(self.at) * -1.,
        }
    }

    /// Blend position and rotation towards `b`, with `t` from 0 to 1.
    fn mix(self, b: Frame, t: f32) -> Frame {
        Frame {
            turn: self.turn.mix(b.turn, t),
            at: self.at * (1. - t) + b.at * t,
        }
    }
}

/// S-curve from 0 to 1 for softer starts and stops.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// ---------------------------------------------------------------------- clips

/// Body shape at one instant: bone rotations relative to their parents, and the
/// pelvis position in metres on the shared animation rig.
///
/// Everybody has the same bones. Only the player's arms in front of the camera have
/// more (arms.rs), so this and the types below exist for any number `N` of them. The
/// names without "Of" are the usual ones.
#[derive(Clone)]
struct PoseOf<const N: usize> {
    root: V,
    turn: [Quat; N],
}
type Pose = PoseOf<BONES>;

impl<const N: usize> PoseOf<N> {
    /// Blend every bone towards `b`. Mixing rotations keeps limbs their full
    /// length, which mixing vertex positions would not.
    fn mix(&self, b: &Self, t: f32) -> Self {
        PoseOf {
            root: self.root * (1. - t) + b.root * t,
            turn: std::array::from_fn(|i| self.turn[i].mix(b.turn[i], t)),
        }
    }
}

impl Pose {

    /// Orientation of the lowest spine bone relative to the actor.
    fn spine(&self) -> Quat {
        self.turn[0].then(self.turn[Bone::SPINE])
    }

    /// Turn the hips by an angle in radians while the chest keeps its direction.
    fn twist(&mut self, angle: f32) {
        let chest = self.spine().then(self.turn[Bone::SPINE1]);
        let yaw = Quat::yaw(angle);
        self.turn[0] = yaw.then(self.turn[0]);
        self.root = yaw.rotate(self.root);
        // Undo the hip turn one bone up, so it does not reach the shoulders.
        self.turn[Bone::SPINE1] = self.spine().inverse().then(chest);
    }

    /// Put `upper`'s chest, arms and head on this pose's legs. The chest keeps
    /// its aim direction instead of inheriting the sway of walking hips.
    fn carry_upper(&mut self, upper: &Pose) {
        let chest = upper.spine().then(upper.turn[Bone::SPINE1]);
        self.turn[Bone::SPINE1..Bone::L_LEG]
            .copy_from_slice(&upper.turn[Bone::SPINE1..Bone::L_LEG]);
        self.turn[Bone::SPINE1] = self.spine().inverse().then(chest);
    }
}

/// One animation, decoded from clips.nac.
#[derive(Clone)]
struct ClipOf<const N: usize> {
    frames: Vec<PoseOf<N>>,
    fps: f32,
    looped: bool,
}
type Clip = ClipOf<BONES>;

impl<const N: usize> ClipOf<N> {
    /// Pose at a frame position that may fall between two stored frames.
    fn at(&self, frame: f32) -> PoseOf<N> {
        let n = self.frames.len();
        let frame = if self.looped {
            frame.rem_euclid(n as f32)
        } else {
            frame.clamp(0., (n - 1) as f32)
        };
        let i = (frame as usize).min(n - 1);
        let next = if self.looped {
            (i + 1) % n
        } else {
            (i + 1).min(n - 1)
        };
        self.frames[i].mix(&self.frames[next], frame - i as f32)
    }

    /// Pose at a time in seconds. Looping clips wrap, others hold the last frame.
    fn seconds(&self, time: f32) -> PoseOf<N> {
        self.at(time * self.fps)
    }

    /// Pose at a fraction of the loop, for clips driven by distance.
    fn cycle(&self, phase: f32) -> PoseOf<N> {
        self.at(phase * self.frames.len() as f32)
    }
}

/// Clip names in the file, in the order of the constants below.
const CLIPS: [&str; 25] = [
    "idle_m", "idle_f", "walk_m", "walk_f", "run_m", "run_f", "talk_m", "talk_f", "sit_m", "sit_f",
    "look", "repair", "carry", "aim", "strike", "stagger", "sneak", "work", "cower", "fall",
    "drop", "held", "slung", "slash", "stumble",
];
// The first five come in pairs: male, then female at the next index.
const IDLE: usize = 0;
const WALK: usize = 2;
const RUN: usize = 4;
const TALK: usize = 6;
const SIT: usize = 8;
const LOOK: usize = 10;
const REPAIR: usize = 11;
const CARRY: usize = 12;
const AIM: usize = 13;
const STRIKE: usize = 14;
const STAGGER: usize = 15;
const SNEAK: usize = 16;
const WORK: usize = 17;
const COWER: usize = 18;
/// Two deaths: forwards, then backwards.
const FALL: usize = 19;
/// In a sleeper hold, and carried over a shoulder.
const HELD: usize = 21;
const SLUNG: usize = 22;
/// The blow of somebody without a carbine, and a push in the back.
const SLASH: usize = 23;
const STUMBLE: usize = 24;

/// Every clip, plus where a carbine sits in the right hand.
struct LibraryOf<const N: usize> {
    parents: [usize; N],
    grip: Frame,
    clips: Vec<ClipOf<N>>,
    /// What people do on the side (habit.rs), if the file is there.
    habits: Option<habit::Habits>,
    /// How they walk and run (gaits.rs), if that file is there.
    gaits: Option<gaits::Gaits>,
}
type Library = LibraryOf<BONES>;

/// Bounds-checked little-endian reader for packed files.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    /// The next `n` bytes, or an error if the file is too short.
    fn take(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
        if n > self.0.len() {
            return Err("file ends early");
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Ok(head)
    }

    /// A u32 that must not exceed `limit`, so a damaged file cannot ask for a
    /// huge allocation.
    /// Triangles: `n` numbers of corners, of which there are `corners`.
    fn indices(&mut self, n: usize, corners: usize) -> Result<Vec<u32>, &'static str> {
        let all: Vec<u32> = self.take(n * 4)?.chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect();
        if n % 3 != 0 || all.iter().any(|&i| i as usize >= corners) {
            return Err("index outside mesh");
        }
        Ok(all)
    }

    fn count(&mut self, limit: usize) -> Result<usize, &'static str> {
        let n = u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize;
        if n == 0 || n > limit {
            return Err("count out of range");
        }
        Ok(n)
    }

    /// `N` floats, all of them finite.
    fn floats<const N: usize>(&mut self) -> Result<[f32; N], &'static str> {
        let bytes = self.take(N * 4)?;
        let values: [f32; N] = std::array::from_fn(|i| {
            f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap())
        });
        if values.iter().any(|v| !v.is_finite() || v.abs() > 1000.) {
            return Err("number out of range");
        }
        Ok(values)
    }

    /// A rotation matrix stored row by row, followed by a position.
    fn frame(&mut self) -> Result<Frame, &'static str> {
        let m = self.floats::<9>()?;
        let axes = std::array::from_fn(|c| V(m[c], m[3 + c], m[6 + c]));
        if axes.iter().any(|a: &V| (a.len() - 1.).abs() > 0.01) {
            return Err("bone axes are not unit length");
        }
        let [x, y, z] = self.floats()?;
        Ok(Frame {
            turn: Quat::from_axes(axes),
            at: V(x, y, z),
        })
    }
}

impl Library {
    /// Parse and check clips.nac. tools/pack_actors.py documents the layout.
    fn read(bytes: &[u8]) -> Result<Self, &'static str> {
        Self::parse(bytes, &CLIPS).or_else(|why| {
            // A copy from before the last two were recorded: everybody strikes with the
            // weapon and staggers backwards, as they always did.
            let mut old = Self::parse(bytes, &CLIPS[..SLASH]).map_err(|_| why)?;
            for like in [STRIKE, STAGGER] {
                old.clips.push(old.clips[like].clone());
            }
            Ok(old)
        })
    }
}

impl<const N: usize> LibraryOf<N> {
    /// The same for any library that holds exactly these clips in this order.
    fn parse(bytes: &[u8], names: &[&str]) -> Result<Self, &'static str> {
        Self::strides(bytes, names).map(|(library, _)| library)
    }
    /// The same, with the metres each clip covers.
    fn strides(bytes: &[u8], names: &[&str]) -> Result<(Self, Vec<f32>), &'static str> {
        let mut strides = Vec::new();
        let mut r = Reader(bytes);
        if r.take(4)? != b"NCL1" {
            return Err("not a clip library");
        }
        if r.count(100)? != names.len() || r.count(100)? != N {
            return Err("unexpected clip or bone count");
        }
        let mut parents = [0; N];
        for (i, &p) in r.take(N.next_multiple_of(4))?[..N]
            .iter()
            .enumerate()
        {
            // Playback fills bones in order, so a parent has to come first.
            if i > 0 && p as usize >= i {
                return Err("bone listed before its parent");
            }
            parents[i] = p as usize;
        }
        let grip = r.frame()?;
        let mut clips = Vec::new();
        for &name in names {
            let label = r.take(12)?;
            if &label[..name.len()] != name.as_bytes()
                || label[name.len()..].iter().any(|&b| b != 0)
            {
                return Err("clips are missing or out of order");
            }
            let count = r.count(4096)?;
            let looped = r.take(4)? != [0; 4];
            let [fps, stride] = r.floats()?;
            if !(1. ..=240.).contains(&fps) {
                return Err("bad frame rate");
            }
            // The simulation advances the legs without seeing this file. If the
            // two disagree about step length, every foot slides.
            let expected = match name {
                "walk_m" | "walk_f" | "sneak" | "walk" => Act::Walk.stride(),
                own if own.contains("_walk") => Act::Walk.stride(),
                "run_m" | "run_f" | "run" => Act::Run.stride(),
                "jog" => Act::Jog.stride(),
                "sprint" => Act::Sprint.stride(),
                "prowl" => Act::Prowl.stride(),
                _ => None,
            };
            strides.push(stride);
            if expected.is_none() && stride != 0. && !name.starts_with(['m', 'f']) {
                return Err("stride does not match motion.rs");
            }
            let expected = expected.unwrap_or(stride);
            if (stride - expected).abs() > 0.04 * expected {
                return Err("stride does not match motion.rs");
            }
            let roots = (0..count)
                .map(|_| r.floats().map(|[x, y, z]| V(x, y, z)))
                .collect::<Result<Vec<_>, _>>()?;
            let mut frames = Vec::with_capacity(count);
            for root in roots {
                let mut turn = [Quat::NONE; N];
                for q in &mut turn {
                    let b = r.take(8)?;
                    let raw = Quat(std::array::from_fn(|i| {
                        i16::from_le_bytes([b[i * 2], b[i * 2 + 1]]) as f32 / 32767.
                    }));
                    let size: f32 = raw.0.iter().map(|v| v * v).sum();
                    if (size - 1.).abs() > 0.01 {
                        return Err("rotation is not unit length");
                    }
                    *q = raw.unit();
                }
                frames.push(PoseOf { root, turn });
            }
            clips.push(ClipOf {
                frames,
                fps,
                looped,
            });
        }
        if !r.0.is_empty() {
            return Err("trailing data");
        }
        Ok((Self {
            parents,
            grip,
            clips,
            habits: None,
            gaits: None,
        }, strides))
    }
}

impl Library {
    /// Pose for a single act, before any fading between acts. `mood` tells one stop from the
    /// next, see `motion::Life`.
    fn act(&self, act: Act, time: f32, m: &Motion, cast: &Role, mood: u16) -> Pose {
        let &Role { armed, female, back, .. } = cast;
        let habits = self.habits.as_ref();
        if let Some((mut pose, own_arms)) = habits.and_then(|h| Some(h.pose(h.doing(act, time, mood, m, cast)?))) {
            if armed && !own_arms {
                self.carry_weapon(&mut pose);
            }
            return pose;
        }
        let own = |i: usize| &self.clips[i + female as usize];
        let stroll = habits.and_then(|h| h.walk(m, cast)).unwrap_or(own(WALK));
        // Legs driven by distance. Barely moving characters settle into standing,
        // so nobody freezes on one leg when blocked.
        let steps = |clip: &Clip, rest: Pose, full: f32| {
            let mut walk = clip.cycle(m.cycle);
            walk.twist(m.heading);
            rest.mix(&walk, smooth(m.speed / full))
        };
        let mut pose = match act {
            Act::Idle => own(IDLE).seconds(time),
            // Their steps come later, on top of everything (gaits.rs).
            // Until then they go on with what they did while they stood.
            Act::Walk | Act::Run if self.walks(m) && m.last == Act::Idle && m.act == act => return self.act(Act::Idle, m.last_time, m, cast, m.life.mood[1]),
            Act::Walk | Act::Run if self.walks(m) => own(IDLE).seconds(time),
            Act::Aim if self.walks(m) => self.clips[AIM].seconds(time),
            Act::Walk => steps(stroll, own(IDLE).seconds(time), 0.5),
            Act::Run | Act::Jog | Act::Sprint => steps(own(RUN), own(IDLE).seconds(time), 0.8),
            // A crouch holds its step when still. Standing up would give it away.
            Act::Sneak | Act::Prowl => {
                let mut p = self.clips[SNEAK].cycle(m.cycle);
                p.twist(m.heading);
                p
            }
            Act::Talk => own(TALK).seconds(time),
            Act::Sit | Act::Write => own(SIT).seconds(time),
            Act::Browse | Act::Pour | Act::Gaze => own(IDLE).seconds(time),
            Act::Desk => {
                let mut p = own(SIT).seconds(time);
                p.carry_upper(&self.clips[WORK].seconds(time));
                p
            }
            Act::Work => self.clips[WORK].seconds(time),
            Act::Alert => self.clips[LOOK].seconds(time),
            Act::Aim => {
                let aim = self.clips[AIM].seconds(time);
                let mut walk = own(WALK).cycle(m.cycle);
                walk.twist(m.heading);
                walk.carry_upper(&aim);
                aim.mix(&walk, smooth(m.speed / 0.5))
            }
            Act::Strike => self.clips[if armed { STRIKE } else { SLASH }].seconds(time),
            Act::Stagger => self.clips[if m.drill.forward { STUMBLE } else { STAGGER }].seconds(time),
            Act::Cower => self.clips[COWER].seconds(time),
            Act::Fall => {
                let back = falls_back(m, back);
                let mut p = self.clips[FALL + back as usize].seconds(time + halfway_down(m.last, back));
                if m.supine < 0 {
                    // Pushed down from behind: the cheek on the floor, the face to
                    // the side, where whoever kneels on them can see it.
                    let turn = Quat([(FACE * 0.5).sin(), 0., 0., (FACE * 0.5).cos()]);
                    p.turn[Bone::HEAD] = p.turn[Bone::HEAD].then(Quat::NONE.mix(turn, smooth((time - 0.6) / 0.5)));
                }
                p
            }
            Act::Repair => self.clips[REPAIR].seconds(time),
            Act::Held => self.clips[HELD].seconds(time),
            Act::Slung => self.clips[SLUNG].seconds(time),
            // Only the player jumps, slides and climbs. See hero.rs.
            Act::Air | Act::Slide | Act::Climb => own(IDLE).seconds(time),
        };
        if armed && in_hands(act) && !matches!(act, Act::Aim | Act::Strike | Act::Stagger) {
            self.carry_weapon(&mut pose);
        }
        pose
    }
    /// How much somebody's eyes belong to a telephone, 0..1 (habit.rs).
    fn absorbed(&self, m: &Motion, cast: &Role) -> f32 {
        self.habits.as_ref().map_or(0., |h| h.absorbed(m, cast))
    }
    /// Both hands on the weapon. Copying the arms relative to the chest means the weapon rides
    /// along with every step and turn.
    fn carry_weapon(&self, pose: &mut Pose) {
        let arms = Bone::L_ARM..Bone::L_LEG;
        pose.turn[arms.clone()].copy_from_slice(&self.clips[CARRY].frames[0].turn[arms]);
    }

    /// Whether somebody walks in a manner of their own.
    fn walks(&self, m: &Motion) -> bool {
        m.tread.manner > 0 && self.gaits.is_some()
    }
    /// Pose for the whole motion: the acts, and the steps on top of them.
    fn pose(&self, m: &Motion, cast: &Role) -> Pose {
        let mut pose = self.posture(m, cast);
        if let Some(gaits) = self.gaits.as_ref().filter(|_| m.tread.manner > 0) {
            gaits.stride(&mut pose, m, cast);
        }
        pose
    }
    /// The act, including the fade from the previous one.
    fn posture(&self, m: &Motion, cast: &Role) -> Pose {
        let now = self.act(m.act, m.time, m, cast, m.life.mood[0]);
        let arms = self.habits.as_ref().and_then(|_| habit::lowering(m));
        if m.blend >= 1. && arms.is_none() {
            return now;
        }
        let mut before = self.act(m.last, m.last_time, m, cast, m.life.mood[1]);
        if m.echo.blend < 1. {
            before = self.act(m.echo.act, m.echo.time, m, cast, m.echo.mood).mix(&before, smooth(m.echo.blend));
        }
        let mut pose = before.mix(&now, smooth(m.blend));
        if let Some(t) = arms {
            for i in Bone::L_ARM..Bone::L_LEG {
                pose.turn[i] = before.turn[i].mix(now.turn[i], t);
            }
        }
        pose
    }
}

/// How far a head turns to the side on the floor, in radians.
const FACE: f32 = 0.6;

/// Whether somebody falls on their back: usually a matter of taste, but not when
/// they were pushed (finisher.rs).
fn falls_back(m: &Motion, usual: bool) -> bool {
    if m.supine == 0 { usual } else { m.supine > 0 }
}
/// Seconds of a fall that whoever crouched or sat has behind them already: until the hips are
/// as low as theirs. Otherwise they would shoot up on their feet to die.
fn halfway_down(from: Act, back: bool) -> f32 {
    match from {
        Act::Cower => if back { 0.56 } else { 0.80 },
        Act::Sit | Act::Desk | Act::Write => if back { 0.48 } else { 0.68 },
        _ => 0.,
    }
}
/// Acts that keep a weapon in both hands. Otherwise it hangs on the back.
fn in_hands(act: Act) -> bool {
    !matches!(
        act,
        Act::Sit | Act::Desk | Act::Write | Act::Browse | Act::Pour | Act::Gaze | Act::Work | Act::Cower | Act::Repair | Act::Fall | Act::Held | Act::Slung
    )
}

// --------------------------------------------------------------------- bodies

/// Interleaved vertex as the GPU sees it.
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    joints: [u8; 4],
    weights: [u8; 4],
    /// Armour colour with alpha 255, or alpha 0 to use the texture.
    tint: [u8; 4],
}

/// One avatar file: mesh, skeleton and compressed textures, still on the CPU.
struct AvatarOf<'a, const N: usize> {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    /// Fewer triangles between the same corners, for whoever stands far away. May be empty.
    coarse: Vec<u32>,
    /// Where each bone sits in the unposed mesh.
    bind: [Frame; N],
    /// Joint position in the parent's frame. These are the limb lengths.
    offset: [V; N],
    /// This avatar's pelvis height relative to the animation rig's.
    hip: f32,
    /// Metres to raise the body so its soles touch the floor.
    lift: f32,
    /// Joints of cloth that hangs from the belt, only on the player.
    chains: Vec<[V; hero::LINKS + 1]>,
    size: (i32, i32),
    mips: usize,
    /// Colour, then surface: BC3 blocks for all mips, largest first.
    images: [&'a [u8]; 2],
}
type Avatar<'a> = AvatarOf<'a, BONES>;

/// Bytes in one BC3 mip level: 16 for each 4x4 block of pixels.
fn level_bytes((w, h): (i32, i32), level: usize) -> usize {
    let blocks = |v: i32| ((v >> level).max(1) as usize).div_ceil(4);
    blocks(w) * blocks(h) * 16
}

impl<'a, const N: usize> AvatarOf<'a, N> {
    /// Parse and check one avatar. tools/pack_actors.py documents the layout.
    fn read(bytes: &'a [u8]) -> Result<Self, &'static str> {
        let mut r = Reader(bytes);
        // The second kind belongs to the player: it adds cloth and vertex colours. The third
        // has a coarser mesh for the distance.
        let (own, rough) = match r.take(4)? {
            b"NAC1" => (false, false),
            b"NAC2" => (true, false),
            b"NAC3" => (false, true),
            _ => return Err("not an avatar"),
        };
        let (nv, ni) = (r.count(65_536)?, r.count(400_000)?);
        if r.count(100)? != N || ni % 3 != 0 {
            return Err("unexpected bone or index count");
        }
        let size = (r.count(8192)? as i32, r.count(8192)? as i32);
        let mips = r.count(12)?;
        let far = if rough { r.count(400_000)? } else { 0 };
        let [hip, lift] = r.floats()?;
        if !(0.5..2.).contains(&hip) || lift.abs() > 0.2 {
            return Err("implausible proportions");
        }
        let mut bind = [Frame {
            turn: Quat::NONE,
            at: O,
        }; N];
        let mut offset = [O; N];
        for i in 0..N {
            bind[i] = r.frame()?;
            let [x, y, z] = r.floats()?;
            offset[i] = V(x, y, z);
        }
        let mut chains = Vec::new();
        if own {
            let mut word = || Ok::<_, &'static str>(u32::from_le_bytes(r.take(4)?.try_into().unwrap()));
            match (word()? as usize, word()? as usize) {
                (0, 0) => {}
                (hero::CHAINS, hero::LINKS) => {
                    for _ in 0..hero::CHAINS {
                        let mut chain = [O; hero::LINKS + 1];
                        for joint in &mut chain {
                            let [x, y, z] = r.floats()?;
                            *joint = V(x, y, z);
                        }
                        chains.push(chain);
                    }
                }
                _ => return Err("unexpected number of cloth bones"),
            }
        }
        let bones = if chains.is_empty() { N } else { hero::HERO_SLOTS };
        let mut vertices = Vec::with_capacity(nv);
        for _ in 0..nv {
            let [x, y, z, a, b, c, u, v] = r.floats()?;
            let joints: [u8; 4] = r.take(4)?.try_into().unwrap();
            let weights: [u8; 4] = r.take(4)?.try_into().unwrap();
            if joints.iter().any(|&j| j as usize >= bones)
                || weights.iter().map(|&w| w as u32).sum::<u32>() != 255
            {
                return Err("bad skin weights");
            }
            let tint = if own { r.take(4)?.try_into().unwrap() } else { [255, 255, 255, 0] };
            vertices.push(Vertex {
                position: [x, y, z],
                normal: [a, b, c],
                uv: [u, v],
                joints,
                weights,
                tint,
            });
        }
        let (indices, coarse) = (r.indices(ni, nv)?, r.indices(far, nv)?);
        let total = (0..mips).map(|l| level_bytes(size, l)).sum();
        let images = [r.take(total)?, r.take(total)?];
        if !r.0.is_empty() {
            return Err("trailing data");
        }
        Ok(Self {
            vertices,
            indices,
            coarse,
            bind,
            offset,
            hip,
            lift,
            chains,
            size,
            mips,
            images,
        })
    }

    /// Hair is a scalp with sheets on it that carry pictures of strands. Strands do not all end
    /// along one line, so the corners at the border of a sheet get no hair (`whole` in
    /// actor.frag). Sheets that are nothing but border keep all of theirs.
    fn fray(&mut self) {
        let beyond = 2. * self.size.1 as f32 / self.size.0 as f32;
        let place = |v: &Vertex| v.position.map(|a| (a * 1e5).round() as i32);
        // Every sheet has a front and a back. Count it once.
        let mut sheets = std::collections::BTreeSet::new();
        for t in self.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| &self.vertices[t[i] as usize]);
            if v[0].uv[0] > beyond {
                let mut t = v.map(place);
                t.sort_unstable();
                sheets.insert(t);
            }
        }
        let mut edges = std::collections::BTreeMap::new();
        for t in &sheets {
            for (a, b) in [(0, 1), (1, 2), (0, 2)] {
                *edges.entry((t[a], t[b])).or_insert(0) += 1;
            }
        }
        let mut rim = std::collections::BTreeSet::new();
        for ((a, b), _) in edges.into_iter().filter(|&(_, n)| n == 1) {
            rim.extend([a, b]);
        }
        for t in sheets.iter().filter(|t| t.iter().all(|p| rim.contains(p))).collect::<Vec<_>>() {
            for p in t {
                rim.remove(p);
            }
        }
        for v in &mut self.vertices {
            if v.uv[0] > beyond && rim.contains(&place(v)) {
                v.tint[3] = roots::BARE;
            }
        }
    }

    /// Append the rigid pieces for a security type.
    fn equip(&mut self, look: Look) {
        let joints: Vec<V> = self.bind.iter().map(|f| f.at).collect();
        self.attach(armor::suit(look, &joints));
    }

    /// Append rigid pieces to the mesh.
    fn attach(&mut self, parts: Vec<armor::Part>) {
        for part in parts {
            let place = |p: V| part.axes[0] * p.0 + part.axes[1] * p.1 + part.axes[2] * p.2;
            let first = self.vertices.len() as u32;
            for (p, n, c) in part.batch.corners() {
                let at = part.origin + place(V(p[0], p[1], p[2]));
                let normal = place(V(n[0], n[1], n[2])).unit();
                self.vertices.push(Vertex {
                    position: [at.0, at.1, at.2],
                    normal: [normal.0, normal.1, normal.2],
                    uv: [0.; 2],
                    joints: [part.bone as u8, 0, 0, 0],
                    weights: [255, 0, 0, 0],
                    tint: c.map(byte),
                });
            }
            // Batches store quads. Split each into two triangles.
            for q in (first..self.vertices.len() as u32).step_by(4) {
                let two = [q, q + 1, q + 3, q + 1, q + 2, q + 3];
                self.indices.extend(two);
                if !self.coarse.is_empty() {
                    self.coarse.extend(two);
                }
            }
        }
    }
}

/// A 0..1 colour channel as a byte.
fn byte(v: f32) -> u8 {
    (v * 255. + 0.5) as u8
}

/// The skeleton half of an avatar, kept after its mesh moves to the GPU.
struct BodyOf<const N: usize> {
    bind: [Frame; N],
    offset: [V; N],
    hip: f32,
    lift: f32,
}
type Body = BodyOf<BONES>;

/// One 3x4 matrix per bone slot, as rows for the shader.
type Palette = [[f32; 4]; SLOTS * 3];

impl<const N: usize> BodyOf<N> {
    /// Forward kinematics: the placement of every bone relative to the actor's
    /// feet. Each bone starts from its parent's result, so a hip rotation reaches
    /// the toes without the clip having to say so.
    fn bones(&self, parents: &[usize; N], pose: &PoseOf<N>) -> [Frame; N] {
        let mut out = [Frame {
            turn: pose.turn[0],
            at: pose.root * self.hip + Y * self.lift,
        }; N];
        for i in 1..N {
            out[i] = out[parents[i]].then(Frame {
                turn: pose.turn[i],
                at: self.offset[i],
            });
        }
        out
    }
}

impl Body {
    /// Put the feet on whatever is really under them: stairs, kerbs, ledges.
    ///
    /// The clips were recorded on a flat floor. On stairs one foot would hang in
    /// the air and the other sink in, so this looks up the floor under each foot,
    /// moves the ankle by the difference and bends the leg to match. `drawn` is the
    /// place the body is drawn at and `floor` the height its rules stand on; see
    /// `Motion::trail` for why they differ.
    fn plant(&self, bones: &mut [Frame; BONES], nav: &nav::Nav, m: &Motion, drawn: V, turn: Quat, scale: f32, floor: f32) {
        // Only for poses that stand on their feet.
        let weight = on_feet(m);
        if weight <= 0. {
            return;
        }
        let under = |at: V| nav.ground(V(at.0, floor, at.2)).unwrap_or(floor) - drawn.1;
        let mut rise = [0f32; 2];
        // Whoever has a manner of walking knows what every foot stands on (tread.rs).
        let known = if m.tread.floored { m.tread.hold * weight } else { 0. };
        for ((rise, leg), foot) in rise.iter_mut().zip([Bone::L_LEG, Bone::R_LEG]).zip(&m.tread.feet) {
            if known > 0.99 {
                *rise = (foot.base - drawn.1) / scale;
                continue;
            }
            let (ankle, toe) = (bones[leg + 2].at, bones[leg + 3].at);
            let place = |q: V| drawn + turn.rotate(q) * scale;
            let ahead = (place(toe) - place(ankle)).flat().unit();
            // A foot on the ground stands on one tread, the highest it touches.
            let planted = under(place(ankle)).max(under(place(toe)));
            // A foot in the air glides over the edges as if they were a ramp.
            let middle = (place(ankle) + place(toe)) * 0.5;
            let samples = [-0.24, -0.12, 0., 0.12, 0.24].map(|s| under(middle + ahead * s));
            let ramp = samples.iter().sum::<f32>() / 5.;
            let steep = samples.iter().fold(0f32, |a, s| a.max((s - ramp).abs()));
            let lift = (ankle.1 - self.bind[leg + 2].at.1).min(toe.1 - self.bind[leg + 3].at.1);
            let t = (lift / 0.07).clamp(0., 1.);
            let air = t * t * (3. - 2. * t);
            *rise = (planted + (ramp + steep * 0.35 - planted) * air) * weight / scale;
            *rise += ((foot.base - drawn.1) / scale - *rise) * known;
        }
        let carried = (m.tread.body - drawn.1) / scale * known;
        if carried.abs() > 0.001 {
            bones.iter_mut().for_each(|b| b.at.1 += carried);
            rise.iter_mut().for_each(|r| *r -= carried);
        }
        if rise.iter().all(|r| r.abs() < 0.004) {
            return;
        }
        // Lower the hips until both legs reach.
        let mut drop = 0f32;
        for (rise, leg) in rise.iter().zip([Bone::L_LEG, Bone::R_LEG]) {
            let (hip, knee, ankle) = (bones[leg].at, bones[leg + 1].at, bones[leg + 2].at);
            let full = (knee - hip).len() + (ankle - knee).len();
            let reach = (ankle - hip).len().clamp(full * 0.97, full * 0.995);
            let to = ankle + Y * *rise - hip;
            let straight = (reach * reach - to.flat().dot(to.flat())).max(0.).sqrt();
            drop = drop.max(-to.1 - straight);
        }
        for bone in bones.iter_mut() {
            bone.at.1 -= drop;
        }
        for (rise, leg) in rise.iter().zip([Bone::L_LEG, Bone::R_LEG]) {
            let goal = bones[leg + 2].at + Y * (*rise + drop);
            stride_to(bones, &self.bind, leg, goal);
        }
    }

    /// Raise the right hand to hold an umbrella over the head, `open` of the way
    /// from what the arm was doing. Returns where the umbrella is.
    fn hold_up(&self, lib: &Library, bones: &mut [Frame; BONES], open: f32) -> Frame {
        const ARM: usize = Bone::R_ARM + 1;
        // The hand a forearm's length in front of the shoulder, and the shaft
        // leaning back so that the middle of the roof is above the head.
        let grip = bones[ARM].at + V(0.045, -0.20, 0.25);
        let shaft = (bones[Bone::HEAD].at + V(0., 0.66, 0.05) - grip).unit();
        let ahead = (Z - shaft * shaft.dot(Z)).unit();
        let side = V(
            shaft.1 * ahead.2 - shaft.2 * ahead.1,
            shaft.2 * ahead.0 - shaft.0 * ahead.2,
            shaft.0 * ahead.1 - shaft.1 * ahead.0,
        );
        let mut umbrella = Frame { turn: Quat::from_axes([side, shaft, ahead]), at: grip };
        // A hand holds this shaft the way it holds the grip of a carbine.
        let hand = umbrella.then(lib.grip.inverse());
        let was = bones[Bone::R_HAND];
        let goal = was.mix(hand, open);
        // Elbow down and a little out to the side.
        bend(bones, ARM, goal.at, V(-0.35, -1., -0.25));
        let wrist = Frame { turn: goal.turn, at: bones[Bone::R_HAND].at };
        // The fingers go wherever the hand goes.
        bones[Bone::R_HAND] = was;
        let change = wrist.then(was.inverse());
        for bone in &mut bones[Bone::R_HAND..Bone::L_LEG] {
            *bone = change.then(*bone);
        }
        umbrella.at = bones[Bone::R_HAND].then(lib.grip).at;
        umbrella
    }

    /// Where the weapon is, relative to the actor's feet.
    fn weapon(&self, lib: &Library, m: &Motion, cast: &Role, bones: &[Frame; BONES]) -> Frame {
        let held = |b: &[Frame; BONES]| b[Bone::R_HAND].then(lib.grip);
        let act = if m.blend < 0.5 { m.last } else { m.act };
        let limp = m.limp.is_some();
        if m.limp.is_some_and(|d| d.grip) {
            return held(bones);
        }
        if m.act == Act::Fall && !limp {
            // Let go at the moment of death. The weapon falls from wherever it
            // was held and settles on its side next to the body.
            let before = Motion {
                act: m.last,
                blend: 1.,
                ..*m
            };
            let start = self.last_held(lib, &before, m.last_time - m.time, cast);
            let floor = Frame {
                turn: Quat::from_axes([V(0., 1., 0.), V(-0.86, 0., 0.5), V(0.5, 0., 0.86)]),
                at: V(-0.46, 0.028, 0.34),
            };
            // Distance fallen grows with time squared.
            let t = (m.time / 0.46).min(1.);
            return start.mix(floor, t * t);
        }
        if in_hands(act) && !limp {
            return held(bones);
        }
        // Slung diagonally across the back, moving with the chest.
        let sling = Frame {
            turn: Quat::from_axes([V(0., 0., -1.), V(0.80, 0.60, 0.), V(0.60, -0.80, 0.)]),
            at: V(-0.10, 1.40, -0.29),
        };
        bones[Bone::CHEST]
            .then(self.bind[Bone::CHEST].inverse())
            .then(sling)
    }

    /// Bone matrices that take the unposed mesh into the world.
    ///
    /// Undoing the bind placement expresses a vertex relative to its bone. The
    /// posed placement then carries it along. `scale` enlarges the whole actor.
    /// With `nav` the feet follow the floor of the level.
    fn place(&self, lib: &Library, m: &Motion, cast: &Role, p: V, facing: V, nav: Option<&nav::Nav>) -> Palette {
        let armed = cast.armed;
        let mut pose = lib.pose(m, cast);
        let yaw = facing.0.atan2(facing.2);
        habit::bearing(m, &lib.parents, &mut pose, cast);
        let [side, down] = habit::gaze(m, cast, p, yaw, lib.absorbed(m, cast)).head;
        let free = 1. - bearing::attentive(m);
        let (side, down) = (side * free, down * free);
        for (bone, share) in [(Bone::CHEST, 0.12), (Bone::NECK, 0.35), (Bone::HEAD, 0.53)] {
            pose.bend(&lib.parents, bone, Quat::yaw(side * share).then(Quat::about(X, down * share)));
        }
        let busy = bearing::before(lib, &mut pose, m, cast);
        evening::before(lib, &mut pose, m);
        // The feet stay where they are while the body turns above them (soles.rs).
        // Whoever has a manner of walking has feet that remember more (tread.rs).
        let treads = lib.walks(m);
        let feet = m.soles.feet(yaw).map(|(turn, up)| if treads { (0., 0.) } else { (turn * on_feet(m), up * on_feet(m)) });
        let hips = (feet[0].0 + feet[1].0) * 0.5;
        if treads {
            gaits::follow(m, &lib.parents, &mut pose, yaw);
        } else if hips != 0. {
            pose.twist(hips);
        }
        if let Some(d) = &m.limp {
            // Somebody without strength: the joints decide, not the clips (droop.rs).
            let hang = self.hang(lib, d, Quat::yaw(facing.0.atan2(facing.2)), cast.scale);
            pose = pose.mix(&hang, d.share);
            if let Some(e) = &m.dying {
                throes::fists(lib, &mut pose, e);
            }
            if d.knee > 0. {
                // Getting up. The hands do not go over the head, they are needed.
                let still = Motion { limp: None, ..*m };
                let stand = lib.act(Act::Alert, 0., &still, cast, 0);
                let mut knee = lib.act(Act::Cower, 0., &still, cast, 0);
                let arms = Bone::L_ARM..Bone::L_LEG;
                knee.turn[arms.clone()].copy_from_slice(&stand.turn[arms]);
                for b in [Bone::SPINE, Bone::NECK, Bone::HEAD] {
                    knee.turn[b] = knee.turn[b].mix(stand.turn[b], 0.5);
                }
                pose = pose.mix(&knee, d.knee).mix(&stand, d.stand);
            }
        }
        let open = if armed { 0. } else { smooth(m.umbrella) };
        if open > 0. {
            // Fingers closed, as around the handle of a weapon.
            let fist = &lib.clips[CARRY].frames[0];
            for i in Bone::R_HAND + 1..Bone::L_LEG {
                pose.turn[i] = pose.turn[i].mix(fist.turn[i], open);
            }
        }
        if m.cramp > 0. && !armed {
            let fist = &lib.clips[CARRY].frames[0];
            for i in (Bone::L_ARM + 4..Bone::R_ARM).chain(Bone::R_HAND + 1..Bone::L_LEG) {
                pose.turn[i] = pose.turn[i].mix(fist.turn[i], cramp::fists(m));
            }
        }
        let world = Quat::yaw(yaw);
        // A blow throws the chest and then the head (reel.rs).
        let [chest, head] = m.reeling();
        let way = world.inverse().rotate(m.blow.flat());
        if way.len() > 0.01 && (chest != 0. || head != 0.) {
            let axis = V(way.2, 0., -way.0).unit();
            // The legs hang from the lowest bone of the spine, and they stay where they are.
            for (bone, by) in [(Bone::SPINE1, chest * 0.5), (Bone::CHEST, chest * 0.5), (Bone::HEAD, head)] {
                pose.bend(&lib.parents, bone, Quat::about(axis, by * way.len()));
            }
        }
        let mut bones = self.bones(&lib.parents, &pose);
        if treads {
            gaits::ground(m, &mut bones, &self.bind, yaw, self.hip, cast.scale);
        }
        self.arms(lib, &mut bones, m, cast, busy);
        self.chores(&mut bones, m);
        for ((turn, up), leg) in feet.into_iter().zip([Bone::L_LEG, Bone::R_LEG]) {
            step(&mut bones, leg, Quat::yaw(turn - hips), up / cast.scale);
        }
        cramp::seize(&mut bones, &lib.parents, m, armed);
        let umbrella = (open > 0.).then(|| {
            // Whoever is taken from behind lets go of it, and the arm sinks from there.
            let held = self.hold_up(lib, &mut bones, open * m.dying.map_or(1., |_| 1. - m.limp.map_or(0., |d| d.share)));
            m.dying.as_ref().and_then(|e| {
                let mut start = self.bones(&lib.parents, &lib.act(m.last, m.last_time - m.time, &Motion { act: m.last, limp: None, ..*m }, cast, m.life.mood[1]));
                throes::umbrella(e, self.hold_up(lib, &mut start, open), world, cast.scale)
            }).unwrap_or(held)
        });
        let floor = p.1;
        let p = p + Y * m.trail;
        if let Some(nav) = nav {
            self.plant(&mut bones, nav, m, p, world, cast.scale, floor);
        }
        let mut out = [[0.; 4]; SLOTS * 3];
        for slot in 0..SLOTS {
            let mut size = cast.scale;
            let f = if slot < BONES {
                bones[slot].then(self.bind[slot].inverse())
            } else if armed {
                let dropped = m.dying.as_ref().and_then(|e| {
                    let held = Motion { act: m.last, limp: None, ..*m };
                    throes::weapon(e, self.last_held(lib, &Motion { dying: None, ..held }, m.last_time - m.time, cast), world, cast.scale)
                });
                dropped.unwrap_or_else(|| self.weapon(lib, m, cast, &bones))
            } else if let Some(f) = umbrella {
                // Unfolds as the arm goes up.
                size *= open;
                f
            } else {
                break;
            };
            let [x, y, z] = world.then(f.turn).axes().map(|a| a * size);
            let t = p + world.rotate(f.at) * cast.scale;
            out[slot * 3] = [x.0, y.0, z.0, t.0];
            out[slot * 3 + 1] = [x.1, y.1, z.1, t.1];
            out[slot * 3 + 2] = [x.2, y.2, z.2, t.2];
        }
        out
    }
}

/// The small things nobody decides to do: metres the chest is raised by breathing,
/// how far the eyes are shut (0..1), and where they point, right and down.
/// Only the picture knows about them. `who` keeps people from doing it in unison, and `eyes`
/// is where they look on purpose (habit.rs).
fn alive(m: &Motion, who: usize, eyes: [f32; 2]) -> [f32; 4] {
    if matches!(m.act, Act::Fall | Act::Slung) {
        // Dead or asleep. The eyes close during the fall.
        // Whoever was only knocked over keeps them half open.
        if let Some(e) = &m.dying {
            return [0., throes::eyes(e), 0., 0.];
        }
        return [0., m.limp.map_or((m.time * 2.5).min(1.), |d| if d.awake { 0.4 * (1. - d.stand) } else { 1. }), 0., 0.];
    }
    let t = m.time + who as f32 * 1.37;
    // Out of breath when running: fade from a slow breath to a fast one. Changing the
    // pace of a single one would make the chest tremble whenever the speed changes.
    let effort = m.speed.clamp(0., 5.) / 5.;
    let breath = 0.0035 * ((t * 1.5).sin() * (1. - effort) + (t * 4.).sin() * 1.75 * effort);
    // One blink per stretch of time, at a different moment in each of them.
    const EVERY: f32 = 3.7;
    let turn = (t / EVERY).floor();
    let luck = |k: f32| ((turn * 12.9898 + who as f32 * 3.1 + k).sin() * 43_758.547).rem_euclid(1.);
    let since = t - turn * EVERY - 0.3 - luck(0.) * 2.8;
    let shut = (1. - (since - 0.09).abs() / 0.09).max(0.);
    // Eyes jump from one point to the next and rest there.
    let glance = (t / 1.3 + luck(1.) * 0.4).floor();
    let jump = |k: f32| ((glance * 78.233 + who as f32 * 1.7 + k).sin() * 43_758.547).rem_euclid(1.) - 0.5;
    // An iris moves across this much of the picture for every radian that the ball turns.
    const BALL: f32 = 0.040;
    [breath, smooth(shut), jump(0.) * 0.010 + eyes[0] * BALL, jump(2.) * 0.005 + eyes[1] * BALL * 0.7]
}

/// A moment at which somebody's eyes are shut, for the pictures of the tour.
pub(super) fn a_blink(who: usize) -> f32 {
    let at = |i: i32| i as f32 / 120.;
    (0..1200).map(at).find(|&time| alive(&Motion { time, ..Motion::default() }, who, [0.; 2])[1] > 0.9).unwrap_or(0.)
}

/// The next number, from `first` on, of somebody who has a telephone in the hand after `time`
/// seconds. For the pictures of the tour as well.
pub(super) fn a_caller(look: Look, first: u8, time: f32) -> u8 {
    let Some(habits) = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok()) else { return first };
    let holds = |who: &u8| {
        let m = Motion { time, blend: 1., life: motion::Life { who: *who, ..Default::default() }, ..Motion::default() };
        habits.telephone(&m, &role(look))
    };
    (first..200).find(holds).unwrap_or(first)
}

/// Somebody who carries the weapon the way with this number and keeps to it for a while: who, and
/// at which moment of `Drill::clock`. For the films of drillshots.rs.
pub(super) fn a_carrier(way: usize) -> (u8, f32) {
    bearing::a_carrier(way)
}

/// Somebody at `p` who has just noticed whoever is at `guest`, in the moment in which the eyes
/// are there and the head is not: their number, and the seconds they have been waiting.
pub(super) fn a_look(look: Look, p: V, facing: V, guest: V) -> (u8, f32) {
    let (role, yaw) = (role(look), facing.0.atan2(facing.2));
    let of = |who: u8, time: f32| {
        let life = motion::Life { who, guest: Some(guest), ..Default::default() };
        habit::gaze(&Motion { time, blend: 1., life, ..Motion::default() }, &role, p, yaw, 0.)
    };
    let to = guest - p;
    let side = habit::turned(to.0.atan2(to.2), yaw);
    (1..60)
        .flat_map(|who| (0..600).map(move |i| (who, i as f32 / 60.)))
        .find(|&(who, time)| {
            let g = of(who, time);
            (g.head[0] + g.eyes[0] - side).abs() < 0.03 && g.head[0].abs() < 0.06
        })
        .unwrap_or((1, 0.))
}

/// Arms, legs, trunk and head as thick lines for the vertex shader, which uses them
/// to darken what they cover: two ends each, the thickness in the first one.
fn limbs(body: &Body, palette: &[[f32; 4]]) -> [[f32; 4]; 20] {
    // From this joint to that one, and the radius in metres.
    const LIST: [(usize, usize, f32); 10] = [
        (7, 8, 0.055),
        (8, 9, 0.045),
        (17, 18, 0.055),
        (18, 19, 0.045),
        (26, 27, 0.085),
        (27, 28, 0.06),
        (30, 31, 0.085),
        (31, 32, 0.06),
        (Bone::SPINE, Bone::CHEST, 0.14),
        (Bone::HEAD, Bone::HEAD, 0.10),
    ];
    let place = |bone: usize, up: f32| {
        let q = body.bind[bone].at + Y * up;
        let row = |r: usize| {
            let m = palette[bone * 3 + r];
            m[0] * q.0 + m[1] * q.1 + m[2] * q.2 + m[3]
        };
        [row(0), row(1), row(2)]
    };
    let mut out = [[0.; 4]; 20];
    for (i, (from, to, thick)) in LIST.into_iter().enumerate() {
        let head = from == to;
        let [x, y, z] = place(from, if head { 0.05 } else { 0. });
        out[i * 2] = [x, y, z, thick];
        let [x, y, z] = place(to, if head { 0.14 } else { 0. });
        out[i * 2 + 1] = [x, y, z, 0.];
    }
    out
}

/// Where a point of the unposed mesh ends up when it is glued to one bone.
fn carried(palette: &[[f32; 4]], slot: usize, p: V) -> V {
    let row = |n: usize| palette.get(slot * 3 + n).map_or(0., |r| r[0] * p.0 + r[1] * p.1 + r[2] * p.2 + r[3]);
    V(row(0), row(1), row(2))
}

/// Shadow rods of a posed body, the big ones first: low quality stops after seven.
/// A thickness below zero marks a joint where the next rod goes on (shades.glsl).
fn rods(palette: &[[f32; 4]], joint: &[V; BONES]) -> Vec<shades::Rod> {
    let at = |bone: usize| carried(palette, bone, joint[bone]);
    let past = |bone: usize, by: V| carried(palette, bone, joint[bone] + by);
    let (l, r) = (Bone::L_LEG, Bone::R_LEG);
    let (left, right) = (Bone::L_ARM, Bone::R_ARM);
    let neck = at(Bone::NECK);
    let hips = (at(l) + at(r)) * 0.5;
    let mut out = vec![
        [(hips, 0.155), (at(Bone::CHEST), 0.165)],
        [(at(left + 1), 0.085), (at(right + 1), 0.085)],
        [(neck, 0.06), (past(Bone::HEAD, V(0., 0.11, 0.025)), 0.108)],
    ];
    for leg in [l, r] {
        out.push([(at(leg), 0.088), (at(leg + 1), -0.062)]);
        out.push([(at(leg + 1), -0.06), (at(leg + 2), 0.045)]);
    }
    for leg in [l, r] {
        out.push([(at(leg + 2) - Y * 0.02, 0.045), (past(leg + 3, Z * 0.05), 0.036)]);
    }
    for arm in [left, right] {
        out.push([(at(arm + 1), 0.062), (at(arm + 2), -0.046)]);
        out.push([(at(arm + 2), -0.045), (at(arm + 6), 0.036)]);
    }
    out
}

/// How much somebody stands on their feet, 0..1, as opposed to sitting, lying or flying.
fn on_feet(m: &Motion) -> f32 {
    let [now, before] = [m.act, m.last].map(|a| a.on_feet() as u8 as f32);
    before + (now - before) * m.blend
}

/// How dark the lights on somebody's armour are, 0..1. After a fall they stutter
/// twice and go out.
fn dying(m: &Motion) -> f32 {
    // Whoever was thrown had been lying there for a while. Knocked over is not dead. Whoever
    // still holds a weapon was struck from above, and alive until then.
    if let Some(e) = &m.dying {
        return throes::dark(e);
    }
    if let Some(d) = m.limp {
        return if d.awake { 0. } else if d.grip { crate::finisher::last_light(d.age, lamps::calm()) } else { 0.96 };
    }
    if m.act != Act::Fall {
        return 0.;
    }
    let t = m.time - 1.12;
    let stutter = if (0.10..0.17).contains(&t) || (0.26..0.36).contains(&t) { 0.35 } else { 1. };
    (t / 0.05).clamp(0., 1.).min(if t < 0.36 { stutter } else { 1. }) * 0.96
}

/// Turn a foot around the middle of the body and lift it, for a step on the spot.
fn step(bones: &mut [Frame; BONES], leg: usize, turn: Quat, up: f32) {
    if turn == Quat::NONE && up == 0. {
        return;
    }
    let goal = turn.rotate(bones[leg + 2].at) + Y * up;
    reach(bones, leg, goal);
    let ankle = bones[leg + 2].at;
    bones[leg + 3].at = ankle + turn.rotate(bones[leg + 3].at - ankle);
    for bone in &mut bones[leg + 2..leg + 4] {
        bone.turn = turn.then(bone.turn);
    }
}

/// Bend a leg so that its ankle arrives at `goal`. Bones keep their length, the
/// knee keeps pointing the way it did, and the foot keeps its angle to the floor.
fn reach(bones: &mut [Frame; BONES], leg: usize, goal: V) {
    let front = (bones[leg + 3].at - bones[leg + 2].at).flat().unit();
    reach_ahead(bones, leg, goal, front * 0.03);
}
/// The same for a leg that may be stretched or far behind, where a foot on its toes does not tell
/// which way is ahead. The front of the thigh does.
fn stride_to(bones: &mut [Frame; BONES], bind: &[Frame; BONES], leg: usize, goal: V) {
    let front = bones[leg].turn.rotate(bind[leg].turn.inverse().rotate(Z));
    reach_ahead(bones, leg, goal, front * 0.15);
}
fn reach_ahead(bones: &mut [Frame; BONES], leg: usize, goal: V, front: V) {
    let (hip, knee, ankle) = (bones[leg].at, bones[leg + 1].at, bones[leg + 2].at);
    // The knee's direction, measured from the straight line between hip and
    // ankle. A leg that was almost straight has none, so lean towards the front
    // of the foot, which is the way knees bend.
    let was = (ankle - hip).unit();
    let out = (knee - hip) - was * (knee - hip).dot(was) + front;
    let toe = bones[leg + 3].at;
    bend(bones, leg, goal, out);
    bones[leg + 3].at = toe + bones[leg + 2].at - ankle;
}

/// Bring the end of a chain of two bones to `goal`, with the joint in the middle
/// pointing towards `out`. The last bone keeps its direction.
fn bend(bones: &mut [Frame], leg: usize, goal: V, out: V) {
    let (hip, knee, ankle) = (bones[leg].at, bones[leg + 1].at, bones[leg + 2].at);
    let (upper, lower) = ((knee - hip).len(), (ankle - knee).len());
    let line = goal - hip;
    let far = line.len().clamp((upper - lower).abs() + 0.05, (upper + lower) * 0.9995);
    let line = line.unit();
    let out = (out - line * out.dot(line)).unit();
    // Law of cosines: how far along the line the knee is, and how far beside it.
    let along = (upper * upper - lower * lower + far * far) / (2. * far);
    let aside = (upper * upper - along * along).max(0.).sqrt();
    let bent = hip + line * along + out * aside;
    let end = hip + line * far;
    bones[leg].turn = Quat::arc(knee - hip, bent - hip).then(bones[leg].turn);
    bones[leg + 1].turn = Quat::arc(ankle - knee, end - bent).then(bones[leg + 1].turn);
    bones[leg + 1].at = bent;
    bones[leg + 2].at = end;
}

/// How a [`Look`] is played: which model, and small differences.
struct Role {
    look: Look,
    model: usize,
    female: bool,
    armed: bool,
    /// Falls backwards rather than forwards.
    back: bool,
    scale: f32,
    /// Multiplies the clothing colour.
    dye: V,
}

/// Avatar files. Security types reuse the trooper with different armour.
const MODELS: [(&str, Option<Look>); 19] = [
    ("voss", None),
    ("exec_m", None),
    ("exec_f", None),
    ("doctor_m", None),
    ("doctor_f", None),
    ("civilian_a", None),
    ("civilian_b", None),
    ("civilian_c", None),
    ("worker", None),
    ("subject", None),
    ("trooper", Some(Look::Guard)),
    ("trooper", Some(Look::Enforcer)),
    ("trooper", Some(Look::Marksman)),
    ("trooper", Some(Look::Warden)),
    ("trooper", Some(Look::Hunter)),
    ("exec_m", Some(Look::Protector)),
    ("civilian_d", None),
    ("civilian_e", None),
    ("civilian_f", None),
];
/// From here on: the second half of the crowd, which an older set of files does not have.
const LATER: usize = 16;

/// Whether all six civilians are there, or only the first three.
fn crowded() -> bool {
    static ALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALL.get_or_init(|| MODELS[LATER..].iter().all(|(name, _)| assets::has(&format!("{name}.nac"))))
}

/// Choose the body, colour and weapon handling for a look.
fn role(look: Look) -> Role {
    const PLAIN: V = V(1., 1., 1.);
    // Repeat bodies in new colours before a crowd starts to look cloned.
    const DYES: [V; 7] = [
        PLAIN,
        V(0.62, 0.70, 0.86),
        V(0.88, 0.70, 0.62),
        V(0.52, 0.56, 0.55),
        V(0.42, 0.40, 0.46),
        V(0.78, 0.74, 0.56),
        V(0.58, 0.74, 0.70),
    ];
    let dyed = |n: u8, kinds: u8| DYES[(n / kinds) as usize % DYES.len()];
    // What people on the street wear above the belt. Numbers next to each other stand next to
    // each other, and so do those of a crowd (crowd.rs), which are five apart.
    const TOPS: [V; 9] = [
        PLAIN,
        V(0.50, 0.58, 0.82),
        V(0.90, 0.68, 0.50),
        V(0.46, 0.47, 0.50),
        V(0.66, 0.72, 0.52),
        V(0.72, 0.82, 0.90),
        V(0.82, 0.48, 0.48),
        V(1., 0.88, 0.68),
        V(0.48, 0.70, 0.70),
    ];
    let top = |n: u8| TOPS[(n as usize * 2 + n as usize / 5) % TOPS.len()];
    // Four men and two women. Whoever stands in the second row is not the one in front of him.
    let one_of_six = |n: u8| {
        let (group, place) = (n as usize / 3, n as usize % 3);
        if place == 1 {
            return [6, 17][(group + group / 10) % 2];
        }
        let i = group * 2 + place / 2;
        [5, 7, 16, 18][(i + i / 20 * 2) % 4]
    };
    let (model, female, dye) = match look {
        Look::Voss => (0, false, PLAIN),
        Look::Executive(n) => (1 + n as usize % 2, n % 2 == 1, dyed(n, 2)),
        Look::Scientist(n) => (3 + n as usize % 2, n % 2 == 1, PLAIN),
        // Every third is a woman, whoever has files or not: her voice is chosen by it as well.
        Look::Civilian(n) if crowded() => (one_of_six(n), n % 3 == 1, top(n)),
        Look::Civilian(n) => (5 + n as usize % 3, n % 3 == 1, top(n)),
        Look::Worker(n) => (8, false, dyed(n, 1)),
        Look::Technician => (8, false, V(0.50, 0.58, 0.72)),
        Look::Subject(n) => (9, true, dyed(n, 1)),
        Look::Guard => (10, false, PLAIN),
        Look::Enforcer => (11, false, V(1.05, 0.95, 0.88)),
        Look::Marksman => (12, false, V(0.85, 0.85, 1.)),
        Look::Warden => (13, false, V(1.3, 1.35, 1.4)),
        Look::Hunter => (14, false, V(0.40, 0.36, 0.30)),
        Look::Protector => (15, false, V(0.17, 0.17, 0.20)),
    };
    Role {
        look,
        model,
        female,
        armed: look.armed(),
        back: matches!(look, Look::Voss | Look::Enforcer | Look::Scientist(_)),
        scale: match look {
            Look::Enforcer | Look::Hunter => 1.07,
            // People come in different heights.
            Look::Civilian(n) => [1., 0.96, 1.03, 0.94, 1.05][(n as usize + n as usize / 5) % 5],
            _ => 1.,
        },
        dye,
    }
}

// ------------------------------------------------------------------------ GPU

const ARRAY: u32 = 0x8892;
const ELEMENT: u32 = 0x8893;
const FLOAT: u32 = 0x1406;
const UBYTE: u32 = 0x1401;
/// GL_COMPRESSED_RGBA_S3TC_DXT5_EXT, the GL name for BC3.
const BC3: u32 = 0x83f3;
extern "C" {
    fn glGenVertexArrays(n: i32, ids: *mut u32);
    fn glBindVertexArray(id: u32);
    fn glGenBuffers(n: i32, ids: *mut u32);
    fn glBindBuffer(target: u32, id: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glDrawElements(mode: u32, count: i32, kind: u32, indices: *const c_void);
    fn glEnableVertexAttribArray(index: u32);
    fn glVertexAttribPointer(
        index: u32,
        size: i32,
        kind: u32,
        normalized: u8,
        stride: i32,
        ptr: *const c_void,
    );
    fn glUniform4fv(location: i32, count: i32, values: *const [f32; 4]);
    fn glUniform2f(location: i32, x: f32, y: f32);
    fn glActiveTexture(unit: u32);
    fn glCompressedTexImage2D(
        target: u32,
        level: i32,
        format: u32,
        w: i32,
        h: i32,
        border: i32,
        size: i32,
        data: *const u8,
    );
}

/// Vertex inputs in slot order: name, components, type, byte offset.
pub(super) const INPUTS: [(&[u8], i32, u32, usize); 6] = [
    (b"position\0", 3, FLOAT, 0),
    (b"normal\0", 3, FLOAT, 12),
    (b"uv\0", 2, FLOAT, 24),
    (b"joints\0", 4, UBYTE, 32),
    (b"weights\0", 4, UBYTE, 36),
    (b"tint\0", 4, UBYTE, 40),
];

/// The shaders of everybody.
pub(super) fn text() -> (String, String) {
    (include_str!("actor.vert").into(), lit(include_str!("actor.frag")))
}

/// A linked shader and the uniforms that change per actor.
struct Program {
    id: u32,
    bones: i32,
    eye: i32,
    dye: i32,
    torn: i32,
    alive: i32,
    limbs: i32,
    fingers: i32,
    lantern: i32,
    lantern_color: i32,
    scan: i32,
    weather: i32,
    rim: i32,
}

impl Program {
    /// Compile and link the shaders, then look up their inputs once.
    unsafe fn build(vertex: &str, fragment: &str) -> Self {
        // Both programs share one list of corners, so every input has its place.
        let id = loading::program(vertex, fragment, &INPUTS.map(|i| i.0));
        Self {
            id,
            bones: glGetUniformLocation(id, b"bones\0".as_ptr()),
            eye: glGetUniformLocation(id, b"eye\0".as_ptr()),
            dye: glGetUniformLocation(id, b"dye\0".as_ptr()),
            torn: glGetUniformLocation(id, b"torn\0".as_ptr()),
            alive: glGetUniformLocation(id, b"alive\0".as_ptr()),
            limbs: glGetUniformLocation(id, b"limbs\0".as_ptr()),
            fingers: glGetUniformLocation(id, b"fingers\0".as_ptr()),
            lantern: glGetUniformLocation(id, b"lantern\0".as_ptr()),
            lantern_color: glGetUniformLocation(id, b"lanternColor\0".as_ptr()),
            scan: glGetUniformLocation(id, b"scan\0".as_ptr()),
            weather: glGetUniformLocation(id, b"weather\0".as_ptr()),
            rim: glGetUniformLocation(id, b"rim\0".as_ptr()),
        }
    }
}

/// One avatar after upload: GPU handles and what is needed to pose it.
struct Model {
    body: Body,
    vao: u32,
    count: i32,
    /// Colour and surface texture names.
    maps: [u32; 2],
    /// Where the body map ends in U, so the dye skips faces and hair.
    clothes: f32,
    /// The light below its umbrella, if it carries one.
    lantern: Option<u32>,
}

/// Whether people are drawn with all they carry, or only as the plain figures of mesh.rs.
static MODELLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(super) fn modelled() -> bool {
    MODELLED.load(std::sync::atomic::Ordering::Relaxed)
}

/// All characters, ready to draw.
pub(super) struct Cast {
    main: Program,
    shadow: Program,
    /// For what a lamp nearby sees of one body (ownshade.rs), and whether that is being drawn.
    lamp: Program,
    for_lamp: std::cell::Cell<bool>,
    library: Library,
    /// The light of the telephone of the next person that is drawn, and its colour.
    display: std::cell::Cell<Option<(V, u32)>>,
    models: Vec<Model>,
    /// The player, if the files are there.
    hero: Option<hero::Hero>,
    /// What the gear of guards needs besides, by the name of their mesh.
    kits: Vec<(u32, squad::Kit)>,
    /// What the director holds in his own rooms (evening.rs).
    things: Vec<(evening::Prop, u32, i32)>,
    /// And where bottle and glass stand while he does not.
    table: std::cell::OnceCell<Vec<(evening::Prop, evening::Rows)>>,
    /// Cameras, sentry guns and drones, if the file is there.
    machines: Option<machines::Machines>,
    /// Status lights of everybody drawn since `halos` was last called.
    shining: std::cell::RefCell<Vec<beacon::Light>>,
    /// Where they stand, and where the glass of their flashlight is.
    lenses: std::cell::RefCell<Vec<(V, V)>>,
    halo: beacon::Halos,
    /// Everybody's pose in this picture. The sun, the lamps, mirrors and the picture itself
    /// ask for it one after the other, and looking it up is quicker than bending 34 joints.
    poses: std::cell::RefCell<Vec<(Stand, Palette)>>,
}

/// Who stands where, and how: while all of this is the same, the pose is the same.
type Stand = (Look, [Act; 3], motion::Life, [u32; 17], [u32; 17], crate::drill::Drill);

/// Texture unit where steady.rs leaves the average of the last pictures.
const BEFORE: i32 = steady::PAST_UNIT as i32;
/// First texture name. This renderer names its textures by hand from 1 upwards.
const FIRST_MAP: u32 = 200;
/// Texture units borrowed while drawing, and what surface.rs keeps bound there.
const UNITS: [(u32, u32); 2] = [(14, 15), (15, 16)];

/// Send the compressed colour and surface maps, with their mips, to the GPU.
unsafe fn upload_maps<const N: usize>(avatar: &AvatarOf<N>, first: u32) -> [u32; 2] {
    glActiveTexture(33984 + UNITS[0].0);
    for (image, name) in avatar.images.iter().zip(first..) {
        glBindTexture(3553, name);
        let mut rest = *image;
        for level in 0..avatar.mips {
            let (data, tail) = rest.split_at(level_bytes(avatar.size, level));
            rest = tail;
            glCompressedTexImage2D(
                3553,
                level as i32,
                BC3,
                avatar.size.0 >> level,
                avatar.size.1 >> level,
                0,
                data.len() as i32,
                data.as_ptr(),
            );
        }
        glTexParameteri(3553, 0x813d, avatar.mips as i32 - 1); // TEXTURE_MAX_LEVEL
        glTexParameteri(3553, 10241, 9987);
        glTexParameteri(3553, 10240, 9729);
    }
    glBindTexture(3553, UNITS[0].1);
    glActiveTexture(33984);
    [first, first + 1]
}

/// Upload an avatar's mesh, the coarser ones for the distance behind it.
unsafe fn upload_all(a: &Avatar) -> (u32, thin::Levels) {
    let (indices, levels) = thin::Levels::of(a);
    (upload_mesh(&a.vertices, &indices), levels)
}

/// Send a mesh to the GPU once. Returns a vertex array that remembers its layout.
unsafe fn upload_mesh(vertices: &[Vertex], indices: &[u32]) -> u32 {
    let mut vao = 0;
    let mut buffers = [0; 2];
    glGenVertexArrays(1, &mut vao);
    glGenBuffers(2, buffers.as_mut_ptr());
    glBindVertexArray(vao);
    glBindBuffer(ARRAY, buffers[0]);
    glBufferData(
        ARRAY,
        size_of_val(vertices) as isize,
        vertices.as_ptr().cast(),
        0x88e4,
    );
    glBindBuffer(ELEMENT, buffers[1]);
    glBufferData(
        ELEMENT,
        size_of_val(indices) as isize,
        indices.as_ptr().cast(),
        0x88e4,
    );
    for (slot, &(name, size, kind, offset)) in INPUTS.iter().enumerate() {
        // Weights and colours are fractions of 255. Bone numbers stay whole.
        let fraction = kind == UBYTE && name != b"joints\0";
        glEnableVertexAttribArray(slot as u32);
        glVertexAttribPointer(
            slot as u32,
            size,
            kind,
            fraction as u8,
            size_of::<Vertex>() as i32,
            offset as *const c_void,
        );
    }
    glBindVertexArray(0);
    glBindBuffer(ARRAY, 0);
    vao
}

/// The files [`Cast::load`] reads, as far as they are large.
pub(super) fn files() -> impl Iterator<Item = String> {
    let mut names: Vec<&str> = MODELS.iter().map(|(name, _)| *name).collect();
    names.dedup();
    ["security", "suit", "clips"].into_iter().chain(names).map(|name| format!("{name}.nac"))
}

impl Cast {
    /// Read, check and upload every avatar, and build the armoured versions.
    /// Panics on a damaged file, like the other asset loaders.
    pub(super) unsafe fn load() -> Cast {
        let mut library = Library::read(&assets::read("clips.nac")).expect("invalid clips.nac");
        // A copy that lacks this file still starts, with calmer people.
        library.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        library.gaits = gaits::Gaits::packed();
        let vertex = include_str!("actor.vert");
        let main = Program::build(vertex, &text().1);
        let shadow = Program::build(
            &vertex.replacen(
                "#version 120",
                concat!(
                    "#version 120\n#define SUN_PASS\n",
                    include_str!("shadow.glsl")
                ),
                1,
            ),
            "#version 120\nvoid main(){}",
        );
        let lamp = Program::build(
            &vertex.replacen("#version 120", concat!("#version 120\n#define SUN_PASS\n#define LAMP_PASS\n", include_str!("ownshade.glsl")), 1),
            "#version 120\nvoid main(){}",
        );
        glUseProgram(main.id);
        surface::sampler(main.id, "paint", UNITS[0].0 as i32);
        surface::sampler(main.id, "finish", UNITS[1].0 as i32);
        surface::sampler(main.id, "wear", 1);
        surface::sampler(main.id, "before", BEFORE);
        let mut models: Vec<Model> = Vec::new();
        let mut kits = Vec::new();
        let bytes = assets::find("security.nac").unwrap_or_default();
        let mut squad = if bytes.is_empty() { Vec::new() } else { squad::read(&bytes, &squad::NAMES).unwrap_or_else(|e| panic!("security.nac: {e}")) };
        let uniform = squad.first().map(|(_, a)| upload_maps(a, FIRST_MAP + 60));
        for (i, (name, armor)) in MODELS.into_iter().enumerate() {
            if i >= LATER && !crowded() {
                break;
            }
            let mut gear = None;
            if let (Some(k), Some(maps)) = (squad.iter().position(|(look, _)| armor == Some(*look)), uniform) {
                let (look, avatar) = squad.swap_remove(k);
                let (vao, mesh) = upload_all(&avatar);
                let (lamps, torch) = (squad::lamps(&avatar), squad::torch(&avatar));
                if squad::on_top(look) {
                    gear = Some((lamps, (vao, maps, mesh)));
                } else {
                    kits.push((vao, squad::Kit { lamps, torch, mesh, gear: None, phone: None, worklight: None }));
                    models.push(Model {
                        vao,
                        count: mesh.near,
                        maps,
                        clothes: squad::CLOTHES,
                        lantern: None,
                        body: Body { bind: avatar.bind, offset: avatar.offset, hip: avatar.hip, lift: avatar.lift },
                    });
                    continue;
                }
            }
            let bytes = assets::read(&format!("{name}.nac"));
            let mut avatar = Avatar::read(&bytes).unwrap_or_else(|e| panic!("{name}.nac: {e}"));
            // Consecutive security types share the trooper's textures.
            let maps = match models.last() {
                Some(m) if i > 0 && MODELS[i - 1].0 == name && m.clothes != squad::CLOTHES => m.maps,
                _ => upload_maps(&avatar, FIRST_MAP + i as u32 * 2),
            };
            if gear.is_some() {
                // The head lies under the hood. It has its own square of the picture.
                let border = avatar.size.1 as f32 / avatar.size.0 as f32;
                let keep = |t: &&[u32]| avatar.vertices[t[0] as usize].uv[0] <= border;
                let bare = |all: &[u32]| all.chunks_exact(3).filter(keep).flatten().copied().collect();
                let (near, far) = (bare(&avatar.indices), bare(&avatar.coarse));
                (avatar.indices, avatar.coarse) = (near, far);
            } else if let Some(look) = armor {
                avatar.equip(look);
            } else {
                avatar.fray();
                roots::grow(&mut avatar);
            }
            // The street and the better sort of people bring umbrellas.
            let umbrella = match name {
                "exec_m" | "exec_f" if armor.is_none() => Some(i + 2),
                "civilian_a" | "civilian_b" | "civilian_c" => Some(i - 5),
                "civilian_d" | "civilian_e" | "civilian_f" => Some(i - LATER + 2),
                _ => None,
            };
            if let Some(kind) = umbrella {
                avatar.attach(armor::umbrella(kind));
            }
            let (vao, mesh) = upload_all(&avatar);
            let (lamps, gear) = gear.map_or((Vec::new(), None), |(lamps, g)| (lamps, Some(g)));
            let phone = umbrella.map(|_| {
                let (vertices, indices) = telephone::mesh(avatar.bind[Bone::R_HAND], matches!(name, "exec_f" | "civilian_b" | "civilian_e"));
                (upload_mesh(&vertices, &indices), indices.len() as i32)
            });
            // Technicians wear the overalls of the workers, and a lamp on them.
            let (torch, worklight) = match name {
                "worker" => {
                    let (vertices, indices, lamp) = worklight::mesh(&avatar);
                    (Some(lamp), Some((upload_mesh(&vertices, &indices), indices.len() as i32)))
                }
                _ => (None, None),
            };
            kits.push((vao, squad::Kit { lamps, torch, mesh, gear, phone, worklight }));
            models.push(Model {
                vao,
                count: avatar.indices.len() as i32,
                maps,
                clothes: avatar.size.1 as f32 / avatar.size.0 as f32,
                lantern: umbrella.map(|_| armor::BELOW),
                body: Body {
                    bind: avatar.bind,
                    offset: avatar.offset,
                    hip: avatar.hip,
                    lift: avatar.lift,
                },
            });
        }
        let hero = hero::Hero::load().map(|(hero, mesh)| {
            kits.push((hero.vao(), squad::Kit { lamps: Vec::new(), torch: None, mesh, gear: None, phone: None, worklight: None }));
            hero
        });
        let machines = machines::Machines::load(FIRST_MAP + 62);
        let things = evening::PROPS.map(|prop| {
            let (vertices, indices) = evening::mesh(prop);
            (prop, upload_mesh(&vertices, &indices), indices.len() as i32)
        });
        let things = things.to_vec();
        MODELLED.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(glGetError(), 0, "character upload failed");
        Cast {
            main,
            shadow,
            lamp,
            for_lamp: Default::default(),
            library,
            display: Default::default(),
            models,
            hero,
            kits,
            things,
            table: Default::default(),
            machines,
            shining: Default::default(),
            lenses: Default::default(),
            halo: beacon::Halos::load(),
            poses: Default::default(),
        }
    }

    fn kit(&self, model: &Model) -> Option<&squad::Kit> {
        self.kits.iter().find(|(vao, _)| *vao == model.vao).map(|(_, k)| k)
    }

    /// The status lights on a model.
    fn lamps(&self, model: &Model) -> &[squad::Lamp] {
        self.kit(model).map_or(&[], |k| &k.lamps)
    }

    /// The halos around the status lights and flashlights of everybody drawn since the last
    /// call. This comes once per picture, after the people, so their poses are forgotten here.
    pub(super) unsafe fn halos(&self, g: &Game, camera: &hall::Camera, plain: bool) {
        self.poses.borrow_mut().clear();
        let lenses = self.lenses.take();
        let torches: Vec<_> = g
            .beams()
            .map(|b| {
                let v = &g.guards[b.who];
                // The glass on the shoulder of whoever stands where this guard is.
                let own = lenses.iter().map(|(p, at)| ((*p - v.b.p).len(), *at)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|(off, _)| *off < 0.3);
                let at = match own {
                    _ if v.role == crate::Role::Drone && machines::ready() => machines::searchlight(v, g.clock),
                    Some((_, at)) => at,
                    None => b.p + b.dir * 0.05,
                };
                beacon::Glare { at, out: b.dir, on: b.power }
            })
            .collect();
        self.halo.draw(&self.shining.take(), &torches, camera, plain);
    }

    /// The bones of somebody in this picture.
    fn posed(&self, look: Look, role: &Role, m: &Motion, p: V, facing: V) -> Palette {
        let numbers = [m.time, m.last_time, m.blend, m.cycle, m.heading, m.speed, m.trail, m.umbrella, m.cramp, m.blown];
        let mut place = [0; 17];
        for (to, from) in place.iter_mut().zip(numbers.into_iter().chain([p.0, p.1, p.2, facing.0, facing.2, m.echo.time, m.echo.blend])) {
            *to = from.to_bits();
        }
        let stand = (look, [m.act, m.last, m.echo.act], m.life, place, m.tread.numbers(), m.drill);
        if let Some((_, palette)) = self.poses.borrow().iter().find(|(s, _)| *s == stand) {
            return *palette;
        }
        let palette = self.models[role.model].body.place(&self.library, m, role, p, facing, Some(&level().nav));
        let mut poses = self.poses.borrow_mut();
        // Views without lamps never ask for the lights.
        if poses.len() >= 200 {
            poses.clear();
        }
        poses.push((stand, palette));
        palette
    }

    /// The lit program, so the caller can set the shared lighting uniforms.
    pub(super) fn program(&self) -> u32 {
        self.main.id
    }

    /// The depth-only program of the shadow pass.
    pub(super) fn shadow_program(&self) -> u32 {
        self.shadow.id
    }

    /// The same for what a lamp nearby sees of one body (ownshade.rs).
    pub(super) fn lamp_program(&self) -> u32 {
        self.lamp.id
    }
    /// Draw somebody the way that lamp sees them: with the same mesh as in the picture, or
    /// the body would lie half inside of its own shadow.
    pub(super) unsafe fn draw_for_lamp(&self, a: &stage::Actor, eye: V) {
        self.for_lamp.set(true);
        self.draw(a.look, &a.motion, a.p, a.facing, eye, true);
        self.for_lamp.set(false);
    }

    /// How long the game has been running, for the drops that run down on people, and how hard
    /// it rains. Once per picture.
    pub(super) unsafe fn weather(&self, seconds: f32, rain: f32) {
        glUseProgram(self.main.id);
        glUniform2f(self.main.weather, seconds % 600., rain);
    }
    /// The next people drawn carry this number in the picture's fourth channel (steady.rs).
    pub(super) unsafe fn number(&self, number: f32) {
        glUseProgram(self.main.id);
        glUniform3f(glGetUniformLocation(self.main.id, b"number\0".as_ptr()), number - 1., 0., 0.);
    }
    /// The next people drawn have bled: where on the unposed body, and how much (gash.glsl).
    pub(super) unsafe fn wounded(&self, at: [f32; 4]) {
        glUseProgram(self.main.id);
        glUniform4fv(glGetUniformLocation(self.main.id, b"wound\0".as_ptr()), 1, &at);
    }
    pub(super) unsafe fn draw(
        &self,
        look: Look,
        motion: &Motion,
        p: V,
        facing: V,
        eye: V,
        shadow: bool,
    ) {
        let role = role(look);
        let model = &self.models[role.model];
        let palette = self.posed(look, &role, motion, p, facing);
        let dark = dying(motion).max(cramp::dark(motion));
        // From afar the lamps on a uniform are lost in the dark, and so is what they shine on.
        let worn = beacon::Reach::Worn(motion.life.alarm);
        let uniform = !shadow && (role.armed || !self.lamps(model).is_empty());
        let left = if uniform { beacon::presence(worn, (p + Y * 1.6 - eye).len()) } else { 1. };
        // Nobody sees in a shadow where the eyes look.
        let eyes = if shadow { [0.; 2] } else { habit::gaze(motion, &role, p, facing.0.atan2(facing.2), self.library.absorbed(motion, &role)).eyes };
        let eyes = alive(motion, role.model + motion.life.who as usize * 7, eyes);
        if !shadow {
            let on = (1. - dark).clamp(0., 1.);
            self.shining.borrow_mut().extend(self.lamps(model).iter().map(|l| {
                let at = carried(&palette, l.bone, l.at);
                beacon::Light { at, out: (carried(&palette, l.bone, l.at + l.out) - at).unit(), color: l.color, on, reach: worn }
            }));
        }
        let own = self.kit(model).filter(|_| !shadow);
        let worklight = own.and_then(|k| k.worklight).filter(|_| look == Look::Technician);
        if let Some(t) = own.filter(|k| k.worklight.is_some() == worklight.is_some()).and_then(|k| k.torch) {
            self.lenses.borrow_mut().push((p, carried(&palette, t.bone, t.at)));
        }
        let phone = own.and_then(|k| k.phone);
        let phone = phone.filter(|_| self.library.habits.as_ref().is_some_and(|h| h.telephone(motion, &role)));
        self.display.set(phone.map(|_| telephone::light(model.body.bind[Bone::R_HAND], role.female, &palette, motion.life.who)));
        self.submit(model, &palette, role.dye, eye, shadow, [motion.flicker, motion.time, 1. - (1. - dark) * left], cramp::eyes(motion, eyes));
        for (vao, count) in [phone, worklight].into_iter().flatten() {
            glUniform4fv(self.main.lantern, 1, [0f32; 4].as_ptr().cast());
            glBindVertexArray(vao);
            meter::drew(1, count);
            glDrawElements(4, count, 0x1405, std::ptr::null());
            glBindVertexArray(0);
        }
        if shadow || role.armed {
            return;
        }
        let table: &[_] = if look == Look::Voss { self.table() } else { &[] };
        self.things(&model.body.holds(motion, &palette, table), &palette);
    }
    /// Draw what somebody in this pose holds, with the program and the light that are set.
    unsafe fn things(&self, held: &[(evening::Prop, evening::Rows)], palette: &Palette) {
        for (prop, rows) in held {
            // Each has the place where others have a weapon.
            let mut palette = *palette;
            palette[WEAPON * 3..].copy_from_slice(rows);
            glUniform4fv(self.main.bones, palette.len() as i32, palette.as_ptr().cast());
            glUniform4fv(self.main.lantern, 1, [0f32; 4].as_ptr().cast());
            for &(_, vao, count) in self.things.iter().filter(|t| t.0 == *prop) {
                glBindVertexArray(vao);
                meter::drew(1, count);
                glDrawElements(4, count, 0x1405, std::ptr::null());
            }
            glBindVertexArray(0);
        }
    }

    /// The place where the director pours himself a drink, and which way he looks there.
    fn kitchen() -> Option<(V, V)> {
        level().cast.first()?.route.iter().find(|p| p.act == Act::Pour).map(|p| (p.p, p.face))
    }
    fn table(&self) -> &[(evening::Prop, evening::Rows)] {
        self.table.get_or_init(|| {
            let role = role(Look::Voss);
            let model = &self.models[role.model];
            let role = &role;
            let stand = |p: V, face: V| move |m: &Motion| model.body.place(&self.library, m, role, p, face, Some(&level().nav));
            let mut all = Self::kitchen().map_or(Vec::new(), |(p, face)| model.body.table(p.1, stand(p, face)));
            // The book in the shelf and the pen on the desk.
            for act in [Act::Browse, Act::Write] {
                let Some(post) = level().cast.first().and_then(|c| c.route.iter().find(|p| p.act == act)) else { continue };
                let (p, face) = level().seats.iter().find(|q| q.post == post.p).map_or((post.p, post.face), |q| (q.p, q.face));
                // The top of the desk is the highest thing in front of his chest.
                let on = p + face.flat().unit() * 0.45;
                let tops = level().w.iter().filter(|b| (b.p.0 - on.0).abs() < b.h.0 && (b.p.2 - on.2).abs() < b.h.2).map(|b| b.top());
                let desk = tops.filter(|y| (0.55..1.0).contains(&(y - p.1))).fold(p.1 + 0.78, f32::max);
                all.extend(model.body.rests(act, face, desk, super::looks::book_on_the_row, stand(p, face)));
            }
            all
        })
    }
    /// Where his things are when nobody holds them: bottle and glass, the book, the pen. For the
    /// light on them, and only the places that are near enough to `eye` to be seen.
    pub(super) fn drinks(&self, eye: V) -> Vec<V> {
        let mut all: Vec<V> = Vec::new();
        for (_, rows) in self.table() {
            let at = V(rows[0][3], rows[1][3], rows[2][3]);
            if (at - eye).len() < 25. && all.iter().all(|p| (*p - at).len() > Self::APART) {
                all.push(at);
            }
        }
        all
    }
    /// Things that are closer together than this are in the same place and share their light.
    const APART: f32 = 1.5;
    /// Whatever of the director's things is at `place` and not in his hands: bottle and glass on
    /// the kitchen island, the book in its row, the pen on the desk.
    pub(super) unsafe fn draw_drinks(&self, director: Option<&Motion>, eye: V, place: V) {
        let role = role(Look::Voss);
        let model = &self.models[role.model];
        let Some((p, face)) = Self::kitchen() else { return };
        // The pose only fills the places of the bones: these things hang from none of them.
        let still = Motion::default();
        let palette = self.posed(Look::Voss, &role, &still, p, face);
        let held = director.map_or(Vec::new(), |m| model.body.holds(m, &palette, &[]));
        let here = |t: &(evening::Prop, evening::Rows)| (V(t.1[0][3], t.1[1][3], t.1[2][3]) - place).len() <= Self::APART;
        let free: Vec<_> = self.table().iter().copied().filter(|t| here(t) && held.iter().all(|h| h.0 != t.0)).collect();
        if free.is_empty() {
            return;
        }
        glUseProgram(self.main.id);
        glUniform3f(self.main.torn, 0., 0., 1.);
        glUniform4fv(self.main.alive, 1, [0f32; 4].as_ptr().cast());
        glUniform3f(self.main.eye, eye.0, eye.1, eye.2);
        glUniform3f(self.main.fingers, 0., 0., 0.);
        // Nobody stands there who could keep the light away.
        let limbs: [[f32; 4]; 20] = std::array::from_fn(|i| [0., -1000. - (i % 2) as f32, 0., 0.05]);
        glUniform4fv(self.main.limbs, limbs.len() as i32, limbs.as_ptr().cast());
        glUniform4fv(self.main.dye, 1, [role.dye.0, role.dye.1, role.dye.2, model.clothes].as_ptr().cast());
        self.things(&free, &palette);
    }

    /// The body as a few rods, for its shadow (shades.rs).
    pub(super) fn rods(&self, a: &stage::Actor) -> Vec<shades::Rod> {
        let role = role(a.look);
        let model = &self.models[role.model];
        let palette = self.posed(a.look, &role, &a.motion, a.p, a.facing);
        let mut rods = rods(&palette, &model.body.bind.map(|f| f.at));
        if role.armed {
            // From the stock to the muzzle, see `carbine` in armor.rs.
            let at = |z: f32| carried(&palette, WEAPON, V(0., 0.07, z));
            rods.push([(at(-0.22), 0.05), (at(0.2), 0.05)]);
            rods.push([(at(0.2), 0.025), (at(0.5), 0.02)]);
        } else if a.motion.umbrella > 0.02 {
            let at = |y: f32| carried(&palette, WEAPON, V(0., y, 0.));
            rods.push([(at(0.), 0.015), (at(0.8), 0.015)]);
        }
        rods
    }

    /// Draw a character as a scan, for seeing somebody through walls. `how` is
    /// explained in scan.glsl. The caller sets up blending, and a depth test that
    /// passes behind things. Returns the ends of all larger bones.
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn scan(&self, look: Look, motion: &Motion, p: V, facing: V, eye: V, ink: V, how: [f32; 4]) -> Vec<(V, V)> {
        let role = role(look);
        let model = &self.models[role.model];
        let palette = self.posed(look, &role, motion, p, facing);
        glUseProgram(self.main.id);
        glUniform4fv(self.main.scan, 1, &how);
        // A brightness below zero cannot be a dye, so it says "scan" (actor.frag).
        self.submit(model, &palette, ink * -1., eye, false, [0.; 3], [0.; 4]);
        // The matrix of a bone takes its place in the unposed body into the world.
        let joint = |i: usize| {
            let at = model.body.bind[i].at;
            let [x, y, z] = [0, 1, 2].map(|r| palette[i * 3 + r]);
            let row = |m: [f32; 4]| m[0] * at.0 + m[1] * at.1 + m[2] * at.2 + m[3];
            V(row(x), row(y), row(z))
        };
        let finger = |i: usize| (Bone::L_ARM + 4..Bone::R_ARM).contains(&i) || (Bone::R_HAND + 1..Bone::L_LEG).contains(&i);
        let mut bones: Vec<_> = (1..BONES).filter(|&i| !finger(i)).map(|i| (joint(self.library.parents[i]), joint(i))).collect();
        // The last joint of the head is at its base.
        let (neck, head) = (joint(Bone::NECK), joint(Bone::HEAD));
        bones.push((head, head + (head - neck).unit() * 0.15));
        bones
    }

    /// Draw a mesh whose bones are already in place. `torn` is how far the person
    /// has come apart in the middle of a jump, a number that keeps changing, and how
    /// far the lights on their armour have gone out.
    unsafe fn submit(&self, model: &Model, palette: &[[f32; 4]], dye: V, eye: V, shadow: bool, torn: [f32; 3], alive: [f32; 4]) {
        let near = self.for_lamp.get();
        let program = if near { &self.lamp } else if shadow { &self.shadow } else { &self.main };
        glUseProgram(program.id);
        glUniform4fv(program.bones, palette.len() as i32, palette.as_ptr());
        glUniform3f(program.torn, torn[0], torn[1], torn[2]);
        glUniform4fv(program.alive, 1, &alive);
        if !shadow {
            glUniform3f(program.eye, eye.0, eye.1, eye.2);
            let limbs = limbs(&model.body, palette);
            glUniform4fv(program.limbs, limbs.len() as i32, limbs.as_ptr());
            // Only the arms in front of the camera have more fingers after the usual bones.
            let real = palette.len() == hero::arms::JOINTS * 3;
            glUniform3f(program.fingers, real as u8 as f32, 0., 0.);
            let dye = [dye.0, dye.1, dye.2, model.clothes];
            glUniform4fv(program.dye, 1, &dye);
            // The shaft of an open umbrella, taken from the matrix that places it.
            let [x, y, z] = [0, 1, 2].map(|r| palette.get(WEAPON * 3 + r).copied().unwrap_or([0.; 4]));
            let open = V(x[1], y[1], z[1]).len();
            let color = model.lantern.filter(|_| open > 0.);
            let half = |r: [f32; 4]| r[1] * 0.55 + r[3];
            glUniform4fv(program.lantern, 1, &[half(x), half(y), half(z), if color.is_some() { open } else { 0. }]);
            // The first lamp of a guard is the one on the helmet. It shines on its owner, from
            // a little in front of the glass.
            let small = self.lamps(model).first().map(|l| (carried(palette, l.bone, l.at + l.out * 0.022), l.color));
            if let Some((at, _)) = small {
                glUniform4fv(program.lantern, 1, &[at.0, at.1, at.2, -0.0011]);
            }
            // And a telephone on whoever reads it.
            let display = self.display.take();
            if let Some((at, _)) = display {
                glUniform4fv(program.lantern, 1, &[at.0, at.1, at.2, telephone::SHARE]);
            }
            if let Some(c) = color.or(small.map(|s| s.1)).or(display.map(|d| d.1)) {
                let [r, g, b] = [16, 8, 0].map(|s| ((c >> s & 255) as f32 / 255.).powf(2.2));
                glUniform3f(program.lantern_color, r, g, b);
            }
            for ((unit, _), map) in UNITS.into_iter().zip(model.maps) {
                glActiveTexture(33984 + unit);
                glBindTexture(3553, map);
            }
        }
        // A coarser mesh is enough for the moon's shadows and for whoever stands far away.
        let kit = self.kit(model);
        // The player exists only once and may keep all plates for twice as many steps.
        let share = if model.clothes == hero::SUIT { 0.5 } else { 1. };
        let away = if shadow && !near { thin::SHADOW } else { closer::looks((carried(palette, 0, model.body.bind[0].at) - eye).len()) * share };
        let mesh = |vao: u32, (first, count): (i32, i32)| {
            glBindVertexArray(vao);
            meter::drew(1, count);
            glDrawElements(4, count, 0x1405, (first as usize * 4) as *const c_void);
        };
        mesh(model.vao, kit.map_or((0, model.count), |k| k.mesh.choose(away)));
        if let Some((vao, maps, levels)) = kit.and_then(|k| k.gear) {
            if !shadow {
                // What is seen through a wall keeps its mark, everything else its own colours.
                let V(r, g, b) = if dye.0 < 0. { dye } else { V(1., 1., 1.) };
                glUniform4fv(program.dye, 1, &[r, g, b, squad::CLOTHES]);
                for ((unit, _), map) in UNITS.into_iter().zip(maps) {
                    glActiveTexture(33984 + unit);
                    glBindTexture(3553, map);
                }
            }
            mesh(vao, levels.choose(away));
        }
        glBindVertexArray(0);
        if !shadow {
            for (unit, usual) in UNITS {
                glActiveTexture(33984 + unit);
                glBindTexture(3553, usual);
            }
            glActiveTexture(33984);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    const LOOKS: [Look; 20] = [
        Look::Voss,
        Look::Executive(0),
        Look::Executive(1),
        Look::Scientist(0),
        Look::Scientist(1),
        Look::Civilian(0),
        Look::Civilian(1),
        Look::Civilian(2),
        Look::Civilian(3),
        Look::Civilian(4),
        Look::Civilian(5),
        Look::Worker(0),
        Look::Subject(0),
        Look::Guard,
        Look::Enforcer,
        Look::Marksman,
        Look::Warden,
        Look::Hunter,
        Look::Protector,
        Look::Technician,
    ];

    pub(super) fn library() -> Library {
        Library::read(&assets::read("clips.nac")).unwrap()
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn whoever_is_interrupted_twice_goes_on_from_the_pose_he_is_in() {
        let lib = library();
        let role = role(Look::Guard);
        let acts = [Act::Idle, Act::Walk, Act::Stagger, Act::Aim, Act::Cower, Act::Talk, Act::Work, Act::Run];
        let step = |m: &mut Motion, seconds: f32| (0..(seconds / DT) as i32).for_each(|_| m.advance(O, Z, DT));
        let mut worst = (0f32, String::new());
        for a in acts {
            for b in acts {
                for c in acts {
                    for wait in [0.02, 0.05, 0.09, 0.14] {
                        let mut m = Motion { act: a, last: a, blend: 1., ..Motion::default() };
                        step(&mut m, 0.5);
                        m.set(b);
                        step(&mut m, wait);
                        let was = lib.posture(&m, &role);
                        m.set(c);
                        let is = lib.posture(&m, &role);
                        for i in 0..BONES {
                            let (p, q) = (was.turn[i], is.turn[i]);
                            let same = [X, Y, Z].map(|v| (p.rotate(v) - q.rotate(v)).len()).into_iter().fold(0., f32::max);
                            if same > worst.0 {
                                worst = (same, format!("{a:?} {b:?} {c:?} after {wait} s, bone {i}"));
                            }
                        }
                    }
                }
            }
        }
        assert!(worst.0 < 0.01, "{worst:?}");
    }

    /// Run a test with each avatar's file loaded.
    pub(super) fn each(mut test: impl FnMut(Look, &Role, &Avatar, &Body)) {
        for look in LOOKS {
            let role = role(look);
            let bytes = assets::read(&format!("{}.nac", MODELS[role.model].0));
            let a = Avatar::read(&bytes).unwrap();
            let body = Body {
                bind: a.bind,
                offset: a.offset,
                hip: a.hip,
                lift: a.lift,
            };
            test(look, &role, &a, &body);
        }
    }

    /// The vertex shader's arithmetic, on the CPU.
    pub(super) fn skin(palette: &Palette, v: &Vertex) -> V {
        let [x, y, z] = v.position;
        let row = |r: usize| {
            (0..4)
                .map(|k| {
                    let m = palette[v.joints[k] as usize * 3 + r];
                    (m[0] * x + m[1] * y + m[2] * z + m[3]) * v.weights[k] as f32 / 255.
                })
                .sum::<f32>()
        };
        V(row(0), row(1), row(2))
    }

    /// Height of the lowest point of the body.
    fn lowest(a: &Avatar, palette: &Palette) -> f32 {
        a.vertices
            .iter()
            .map(|v| skin(palette, v).1)
            .fold(f32::MAX, f32::min)
    }

    /// A character that has already been doing something at a steady speed.
    fn moving(act: Act, speed: f32) -> Motion {
        let mut m = Motion::default();
        m.set(act);
        for _ in 0..120 {
            m.advance(Z * (speed * DT), Z, DT);
        }
        m
    }

    #[test]
    fn people_blink_and_breathe_and_the_fallen_do_neither() {
        let mut m = Motion { act: Act::Idle, ..Motion::default() };
        for who in 0..8 {
            let (mut shut, mut was, mut blinks) = (0, 0f32, 0);
            for i in 0..120 * 60 {
                m.time = i as f32 / 120.;
                let [breath, lid, x, y] = alive(&m, who, [0.; 2]);
                assert!(breath.abs() < 0.008 && (0. ..=1.).contains(&lid));
                assert!(x.abs() < 0.008 && y.abs() < 0.004, "the iris leaves the eye");
                shut += (lid > 0.5) as i32;
                blinks += (lid > 0.5 && was <= 0.5) as i32;
                was = lid;
            }
            assert!((12..=18).contains(&blinks), "{blinks} blinks in a minute");
            assert!(shut < 120 * 60 / 20, "eyes shut for too long");
        }
        m.act = Act::Fall;
        m.time = 3.;
        assert_eq!(alive(&m, 0, [0.; 2])[..2], [0., 1.]);
    }
    /// A hand from behind, or a blade, in the middle of a step: the body goes on from where it
    /// was. Weapon, stride and feet once fell away from it within a single picture.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn whoever_is_taken_while_walking_does_not_jump_into_another_pose() {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        lib.gaits = gaits::Gaits::packed();
        let mut game = Game::new();
        game.menu = false;
        let keys = [0u8; 512];
        for look in [Look::Guard, Look::Enforcer] {
            let mut g = game.clone();
            let i = (0..g.guards.len()).find(|&i| g.guards[i].look == look && level().cast[g.guards[i].spawn].route.len() > 1).unwrap();
            for _ in 0..120 * 60 {
                (g.b.p, g.b.v, g.b.ground) = (V(0., 60., 60.), O, true);
                g.tick(DT, &keys);
                let m = &g.guards[i].motion;
                if m.act == Act::Walk && m.time > 1.5 && m.speed > 0.7 {
                    break;
                }
            }
            let role = role(look);
            let bytes = assets::read(&format!("{}.nac", MODELS[role.model].0));
            let a = Avatar::read(&bytes).unwrap();
            let body = Body { bind: a.bind, offset: a.offset, hip: a.hip, lift: a.lift };
            let joints = |g: &Game| -> Vec<V> {
                let all = stage::people(g, true);
                let a = &all[g.guards[..i].iter().filter(|b| stage::is_person(b)).count()];
                let palette = body.place(&lib, &a.motion, &role, a.p, a.facing, None);
                (0..BONES).map(|b| carried(&palette, b, body.bind[b].at)).collect()
            };
            let (p, f) = (g.guards[i].b.p, g.guards[i].face.flat().unit());
            g.b = crate::body(p - f * 0.9 + Y * 0.02);
            g.b.ground = true;
            let d = (p + Y * 1.3 - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
            for blade in [false, true] {
                let mut g = g.clone();
                let mut before = joints(&g);
                if blade { assert!(g.assassinate()) } else { g.choke() }
                assert!(blade || g.grab.is_some());
                for k in 0..12 {
                    let mut keys = keys;
                    keys[10] = !blade as u8;
                    g.tick(DT, &keys);
                    let now = joints(&g);
                    for (bone, (a, b)) in before.iter().zip(&now).enumerate() {
                        assert!((*a - *b).len() < 0.19, "{look:?}, blade {blade}: bone {bone} jumps {} m in step {k}", (*a - *b).len());
                    }
                    before = now;
                }
            }
        }
    }

    /// Whoever updates the game and not the assets has a file without the last two.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_file_from_before_the_latest_clips_still_moves_everybody() {
        let mut b = assets::read("clips.nac");
        // Header, parents and grip, then clip after clip: name, length, a flag, two numbers.
        let mut at = 12 + BONES.next_multiple_of(4) + 48;
        for _ in 0..SLASH {
            let frames = u32::from_le_bytes(b[at + 12..at + 16].try_into().unwrap()) as usize;
            at += 28 + frames * (12 + 8 * BONES);
        }
        b.truncate(at);
        b[4..8].copy_from_slice(&(SLASH as u32).to_le_bytes());
        let old = Library::read(&b).unwrap();
        assert_eq!(old.clips.len(), CLIPS.len());
        assert_eq!(old.clips[SLASH].frames.len(), old.clips[STRIKE].frames.len());
        assert_eq!(old.clips[STUMBLE].frames.len(), old.clips[STAGGER].frames.len());
        // One that ends anywhere else is still refused.
        assert!(Library::read(&b[..b.len() - 1]).is_err());
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn every_file_is_valid_and_damage_is_rejected() {
        let clips = assets::read("clips.nac");
        for bad in [&clips[..clips.len() - 1], &clips[1..], b"NCL1", b""] {
            assert!(Library::read(bad).is_err());
        }
        let mut b = clips.clone();
        *b.last_mut().unwrap() ^= 0x7f; // The last rotation loses its unit length.
        assert!(Library::read(&b).is_err());
        each(|_, _, a, _| assert!(a.vertices.len() > 1000));
        let file = assets::read("voss.nac");
        assert!(Avatar::read(&file[..file.len() - 1]).is_err());
        let vertex = if file.starts_with(b"NAC3") { 40 } else { 36 } + 60 * BONES;
        for (at, value) in [
            (0, 0u8),                   // Magic.
            (12, 200),                  // Bone count.
            (vertex + 3, 0x7f),         // Position far outside the body.
            (vertex + 32, BONES as u8), // Bone index out of range.
            (vertex + 36, 0),           // Weights no longer total 255.
        ] {
            let mut b = file.clone();
            b[at] = value;
            assert!(Avatar::read(&b).is_err(), "byte {at}");
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn feet_stay_on_the_floor() {
        let lib = library();
        each(|look, role, a, body| {
            for (act, speed) in [
                (Act::Idle, 0.),
                (Act::Walk, 1.4),
                (Act::Sneak, 1.1),
                (Act::Aim, 0.),
            ] {
                let mut m = moving(act, speed);
                for i in 0..16 {
                    m.cycle = i as f32 / 16.;
                    let low = lowest(a, &body.place(&lib, &m, role, O, Z, None));
                    assert!(low.abs() < 0.03, "{look:?} {act:?} {i}: {low}");
                }
            }
            // Running has a flight phase, but must not sink.
            let mut m = moving(Act::Run, 3.5);
            let mut landed = false;
            for i in 0..16 {
                m.cycle = i as f32 / 16.;
                let low = lowest(a, &body.place(&lib, &m, role, O, Z, None));
                assert!((-0.035..0.12).contains(&low), "{look:?} run {i}: {low}");
                landed |= low < 0.03;
            }
            assert!(landed);
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn planted_feet_do_not_skate() {
        let lib = library();
        each(|look, role, _, body| {
            for (act, speed) in [(Act::Walk, 1.4), (Act::Run, 3.4)] {
                let mut m = moving(act, speed);
                let mut z = 0.;
                let (mut slip, mut last) = (0., None);
                let frames = 240;
                for _ in 0..frames {
                    z += speed * DT;
                    m.advance(Z * (speed * DT), Z, DT);
                    let pose = lib.pose(&m, role);
                    let bones = body.bones(&lib.parents, &pose);
                    // The ball of the lower foot carries the weight.
                    let (l, r) = (bones[Bone::L_LEG + 3].at, bones[Bone::R_LEG + 3].at);
                    let left = l.1 < r.1;
                    let toe = if left { l } else { r };
                    let at = toe.2 + z;
                    if let Some((side, before)) = last {
                        if side == left && toe.1 < 0.03 {
                            slip += f32::abs(at - before);
                        }
                    }
                    last = Some((left, at));
                }
                let rate = slip / (frames as f32 * DT) / speed;
                assert!(rate < 0.1, "{look:?} {act:?} slides at {rate} of its speed");
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn bones_stay_rigid_in_every_act_and_fade() {
        let lib = library();
        each(|look, role, _, body| {
            for from in Act::ALL {
                for to in Act::ALL {
                    let mut m = moving(from, 0.9);
                    m.set(to);
                    for _ in 0..3 {
                        m.advance(X * 0.004, Z, DT * 4.);
                        let p = body.place(&lib, &m, role, V(3., 4., 5.), X, None);
                        let used = if role.armed { SLOTS } else { BONES };
                        for row in &p[..used * 3] {
                            let n = V(row[0], row[1], row[2]).len();
                            assert!((n - role.scale).abs() < 1e-3, "{look:?} {from:?} {to:?}");
                            assert!(row[3].is_finite() && row[3].abs() < 9.);
                        }
                    }
                }
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn feet_find_the_stairs() {
        // Walk everyone up and down the stairwell and measure from the outside:
        // soles never deep inside a tread, and one of them always near one.
        let mut lib = library();
        lib.gaits = gaits::Gaits::packed();
        let nav = &level().nav;
        each(|look, role, _, body| {
            if role.scale < 0.5 {
                return;
            }
            // Everybody as they always walked, and with a manner of their own.
            let own = if lib.gaits.is_some() { crate::tread::manner(look, 7) } else { 0 };
            for (way, act, speed, manner) in [0, own].into_iter().flat_map(|m| [(1., Act::Walk, 1.4, m), (-1., Act::Walk, 1.4, m), (1., Act::Run, 3.8, m)]) {
                // The lower flight climbs towards the north from z = -64.
                let mut z = if way > 0. { -63.9 } else { -67.3 };
                let mut m = moving(act, speed);
                m.tread.manner = manner;
                let mut p = V(-16.4, 0., z);
                p.1 = nav.ground(V(p.0, if way > 0. { 0.3 } else { 2.6 }, z)).unwrap();
                let (mut worst, mut hover) = (0f32, 0f32);
                let (mut bad, mut all) = (0, 0);
                while (-67.35..=-63.85).contains(&z) {
                    z -= way * speed * DT;
                    let next = nav.ground(V(p.0, p.1, z)).unwrap_or(p.1);
                    let step = V(0., next - p.1, -way * speed * DT);
                    m.advance(step, Z * -way, DT);
                    p = p + step;
                    if manner > 0 {
                        m.tread.settle(nav, p, step.1, DT);
                    }
                    let out = body.place(&lib, &m, role, p, Z * -way, Some(nav));
                    let (mut low, mut deep) = (9f32, 0f32);
                    for leg in [Bone::L_LEG, Bone::R_LEG] {
                        let slot = |bone: usize| {
                            let q = body.bind[bone].at;
                            let row = |r: usize| {
                                let a = out[bone * 3 + r];
                                a[0] * q.0 + a[1] * q.1 + a[2] * q.2 + a[3]
                            };
                            V(row(0), row(1) - q.1 * role.scale, row(2))
                        };
                        for bone in [leg + 2, leg + 3] {
                            let sole = slot(bone);
                            let [down, up] = if manner > 0 { [1.1, 0.8] } else { [0.4, 0.32] };
                            let above = sole.1 - nav.ground_within(V(sole.0, p.1, sole.2), down, up).unwrap_or(sole.1);
                            deep = deep.min(above);
                            low = low.min(above);
                        }
                    }
                    (worst, hover) = (worst.min(deep), hover.max(low));
                    (bad, all) = (bad + (deep < -0.08 || low > 0.08) as i32, all + 1);
                }
                if manner > 0 {
                    // They really take the stairs one after the other. A toe may meet an edge on the
                    // way for a moment, or a heel hang over it, but no more than that.
                    let share = bad as f32 / all as f32;
                    assert!(share < if act == Act::Run { 0.42 } else { 0.2 }, "{look:?} {manner} {act:?} {way}: {share} of the time beside the stairs, {worst} {hover}");
                    continue;
                }
                assert!(worst > -0.12, "{look:?} {manner} {act:?} {way} sinks {worst} into a stair");
                assert!(hover < 0.16, "{look:?} {manner} {act:?} {way} floats {hover} above the stairs");
            }
        });
    }

    /// Whoever crouches or sits when it happens falls from there.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn nobody_gets_up_first_in_order_to_fall_over() {
        let lib = library();
        each(|look, role, _, body| {
            let head = |m: &Motion| body.bones(&lib.parents, &lib.pose(m, role))[Bone::HEAD].at.1;
            for (act, supine) in [Act::Cower, Act::Sit, Act::Desk].into_iter().flat_map(|a| [(a, -1), (a, 1)]) {
                let mut m = moving(act, 0.);
                let (before, mut high) = (head(&m), 0f32);
                m.supine = supine;
                m.set(Act::Fall);
                for _ in 0..180 {
                    m.advance(O, Z, DT);
                    high = high.max(head(&m));
                }
                // From bent forwards onto the back it swings over the hips. Standing would be 0.7 higher.
                assert!(high < before + 0.25, "{look:?} {act:?} {supine}: the head goes from {before} to {high}");
                assert!(head(&m) < 0.5, "{look:?} {act:?} {supine}: still up");
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn nobody_floats_or_sinks_while_waiting() {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        each(|look, role, _, body| {
            if role.armed || matches!(look, Look::Hunter | Look::Protector) {
                return;
            }
            for (act, who, k) in [Act::Idle, Act::Talk, Act::Work].iter().flat_map(|a| (0..20u8).flat_map(move |w| (0..60).map(move |k| (*a, w, k)))) {
                let time = k as f32 * 1.37;
                let life = motion::Life { who, ..Default::default() };
                let m = Motion { act, last: act, time, last_time: time, blend: 1., life, ..Motion::default() };
                let out = body.place(&lib, &m, role, O, Z, None);
                let foot = |bone: usize| carried(&out, bone, body.bind[bone].at).1 - body.bind[bone].at.1 * role.scale;
                let low = [Bone::L_LEG, Bone::R_LEG].map(|leg| foot(leg + 2).min(foot(leg + 3)));
                let low = low[0].min(low[1]);
                assert!((-0.03..0.05).contains(&low), "{look:?} {act:?}, number {who} after {time} s: {low}");
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn umbrellas_are_held_by_a_hand_and_cover_the_head() {
        let lib = library();
        each(|look, role, _, body| {
            if !matches!(look, Look::Civilian(_) | Look::Executive(_)) {
                return;
            }
            for (act, speed) in [(Act::Idle, 0.), (Act::Walk, 1.2), (Act::Talk, 0.)] {
                let mut m = moving(act, speed);
                m.umbrella = 1.;
                let pose = lib.pose(&m, role);
                let before = body.bones(&lib.parents, &pose);
                let mut bones = before;
                let u = body.hold_up(&lib, &mut bones, 1.);
                // The arm is as long as it was.
                for i in [Bone::R_ARM + 2, Bone::R_ARM + 3] {
                    let long = |b: &[Frame; BONES]| (b[i].at - b[i - 1].at).len();
                    assert!((long(&bones) - long(&before)).abs() < 1e-3, "{look:?} {act:?}");
                }
                let palm = (bones[Bone::R_HAND].at - u.at).len();
                assert!(palm < 0.16, "{look:?} {act:?} {palm}");
                let top = u.at + u.turn.rotate(Y * 0.96);
                let head = bones[Bone::HEAD].at;
                assert!((top - head).flat().len() < 0.2, "{look:?} {act:?} {top:?} {head:?}");
                assert!(top.1 - head.1 > 0.45, "{look:?} {act:?} {top:?} {head:?}");
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn shadow_rods_stay_inside_the_body() {
        let lib = library();
        each(|look, role, a, body| {
            for (act, speed) in [(Act::Idle, 0.), (Act::Walk, 1.4), (Act::Fall, 0.)] {
                let palette = body.place(&lib, &moving(act, speed), role, O, Z, None);
                let skin: Vec<V> = a.vertices.iter().map(|v| skin(&palette, v)).collect();
                // From the middle of a rod it is never far to the surface of the body, and
                // the shadow is as tall as its owner.
                let rods = rods(&palette, &body.bind.map(|f| f.at));
                for (p, _) in rods.iter().flatten() {
                    let gap = skin.iter().map(|q| (*q - *p).len()).fold(9., f32::min);
                    assert!(gap < 0.2, "{look:?} {act:?}: a rod ends {gap} m outside");
                }
                let top = |it: &mut dyn Iterator<Item = f32>| it.fold(-9., f32::max);
                let (tall, shade) = (top(&mut skin.iter().map(|q| q.1)), top(&mut rods.iter().flatten().map(|(p, r)| p.1 + r.abs())));
                assert!((tall - shade).abs() < 0.2, "{look:?} {act:?}: {tall} m tall, shadow {shade}");
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn both_hands_reach_the_weapon() {
        let lib = library();
        each(|look, role, _, body| {
            if !role.armed {
                return;
            }
            for (act, speed) in [
                (Act::Idle, 0.),
                (Act::Walk, 1.4),
                (Act::Aim, 0.),
                (Act::Aim, 1.4),
            ] {
                let m = moving(act, speed);
                let pose = lib.pose(&m, role);
                let bones = body.bones(&lib.parents, &pose);
                let gun = body.weapon(&lib, &m, role, &bones);
                // The wrist sits a palm's length from the foregrip.
                let fore = gun.at + gun.turn.rotate(V(0., 0.035, 0.27));
                let gap = (bones[Bone::L_ARM + 3].at - fore).len();
                assert!(gap < 0.12, "{look:?} {act:?}: {gap}");
                if act == Act::Aim {
                    assert!(
                        gun.turn.rotate(Z).dot(Z) > 0.99,
                        "{look:?} barrel off target"
                    );
                }
            }
        });
    }
}

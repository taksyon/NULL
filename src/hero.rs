//! NULL, the player: one skinned body for the third person and the shadow, and a
//! pair of arms for the first person.
//!
//! A frame goes through these steps:
//!
//! 1. `Hero::pose` starts with the act of the whole body from motion.rs.
//! 2. It lays the busy parts on top: blade arm, launcher arm, both for a hold.
//!    poise.rs says how much of each. The head and chest follow the view.
//! 3. [`Body::bones`] places the skeleton, exactly as for everyone else.
//! 4. [`Coat::hang`] swings the coat tails: a few chains of points that fall, drag
//!    behind and stay out of the legs.
//! 5. The resulting matrices are kept in [`Figure`] and used by both the shadow
//!    and the main pass, so the body is posed only once per frame.
//!
//! Files come from tools/pack_player.py. Without them [`Hero::load`] returns
//! nothing and render.rs draws the older simple body.
use super::*;
use crate::cuts::Stroke;
use crate::poise;
#[path = "shove.rs"]
mod shove;
#[path = "hem.rs"]
mod hem;
/// Keeps the sliding body out of the crate beside it.
#[path = "aside.rs"]
mod aside;
#[path = "gloves.rs"]
mod gloves;

/// The same body, seen by its owner looking down.
#[path = "ownbody.rs"]
mod ownbody;

/// Hands on a victim: the drop assassinations.
#[path = "clinch.rs"]
mod clinch;
/// Hands on the keys of the piano.
#[path = "keywork.rs"]
mod keywork;
/// Heaving a body off the shoulder.
#[path = "heft.rs"]
mod heft;
/// The blade raised in a fall, and the cut at the end of it.
#[path = "raised.rs"]
mod raised;
// The left arm on the line of the grapple.
#[path = "towed.rs"]
mod towed;

/// The hold around somebody's throat.
#[path = "headlock.rs"]
mod headlock;
/// Hands and steel for somebody taken from behind.
#[path = "knifework.rs"]
mod knifework;

/// The arms in front of the camera, with five real fingers per hand.
#[path = "arms.rs"]
pub(in super::super) mod arms;
/// Hands and feet on rungs and ledges.
#[path = "grasp.rs"]
mod grasp;
use arms::{arm_bones, Arms, JOINTS, LEFT, RIGHT};

/// Order of the clips in null_clips.nac.
#[derive(Clone, Copy)]
enum Play {
    Idle,
    Walk,
    Run,
    Jog,
    Sprint,
    Prowl,
    Lurk,
    Rise,
    Drop,
    Land,
    Slide,
    Climb,
    Armed,
    /// The cuts of cuts.rs.
    Down,
    Back,
    Sweep,
    Up,
    Over,
    Cross,
    Thrust,
    Guard,
    Aim,
    Cast,
    Fire,
    Choke,
    Carry,
    Flinch,
    /// The blade arm of a sprint.
    Dash,
}
/// The clip of the whole body for a cut.
fn swing(s: Stroke) -> Play {
    match s {
        Stroke::Down => Play::Down,
        Stroke::Back => Play::Back,
        Stroke::Over => Play::Over,
        Stroke::Up => Play::Up,
        Stroke::Thrust => Play::Thrust,
        Stroke::Sweep => Play::Sweep,
        Stroke::Cross => Play::Cross,
    }
}
const NAMES: [&str; 28] = [
    "idle", "walk", "run", "jog", "sprint", "prowl", "lurk", "rise", "drop", "land", "slide",
    "climb", "armed", "cut_a", "cut_b", "cut_c", "cut_d", "cut_e", "cut_f", "thrust", "guard", "aim", "cast", "fire", "choke", "carry", "flinch", "dash",
];
/// Cloth colour. The maps are stored brighter than they should look, because texture
/// compression has only a handful of steps close to black.
const DYE: V = V(0.46, 0.48, 0.50);
/// Seconds an attack or power keeps the arm busy, including the way back.
const FIRE: f32 = 0.60;
const CAST: f32 = 0.55;
/// How long the launcher stays level after a shot, so quick shots flow together.
const LEVEL: f32 = 1.1;
/// Ledge height of the first frame of the climbing clip. LEDGE in player_poses.py.
const LEDGE: f32 = 1.9;
/// Where the camera sits on the shared rig. EYE in player_poses.py.
const EYE: V = V(0., 1.62, 0.09);

/// Bones of the coat: chains of links, hanging from the belt. The packed file has
/// to match, see `Coat` in tools/player_shapes.py.
pub(super) const CHAINS: usize = 8;
pub(super) const LINKS: usize = 3;
/// The turret with the three lenses on the mask. Its bone comes after those of the coat.
const TURRET: usize = SLOTS + CHAINS * LINKS;
/// Matrices for the player: body, blade, coat, turret.
pub(super) const HERO_SLOTS: usize = TURRET + 1;
/// Where the turret sits on the unposed mask, and the axis it turns about. `seat()` in
/// tools/suit_mask.py works both out, and a test below compares them with the mesh.
const TURRET_SEAT: (V, V) = (V(-0.03318, 1.612, 0.13571), V(-0.23092, 0.01525, 0.97285));
/// Size of the cells that make up the coarser mesh of the player, in metres (thin.rs).
const COARSE: f32 = 0.014;
/// How far the forearm with the blade swings out half way between the sprint and the pose of
/// the air, in radians: to the right (which is negative here), and down.
const ROUND: (f32, f32) = (-0.65, 0.1);
/// How far it turns when the optic goes from its widest to its narrowest lens, in radians.
const TURRET_SWEEP: f32 = -2.16;
/// Passed to actor.frag in place of the border between body and head: the player's suit has
/// materials of its own (suit.glsl).
pub(super) const SUIT: f32 = 3.;
type Chains = [[V; LINKS + 1]; CHAINS];

/// How much of the left arm a shot may have on the body as others see it: none of it while it
/// carries, holds somebody, or blocks, and on a ladder no longer than the hand is off the rung
/// (holds.rs).
fn shot_share(p: &Poise) -> f32 {
    1. - p.carry.max(p.grab).max(p.guard).max(p.hung * smooth((p.shot - 0.30) / 0.10))
}
/// Shorthand for the weight of an action: in quickly, out over the last part.
fn pulse(t: f32, attack: f32, length: f32, release: f32) -> f32 {
    smooth(t / attack) * (1. - smooth((t - length + release) / release))
}

impl Quat {
    /// Turn about any axis of length 1.
    pub(super) fn about(axis: V, angle: f32) -> Quat {
        let (s, c) = (angle * 0.5).sin_cos();
        Quat([axis.0 * s, axis.1 * s, axis.2 * s, c])
    }
    /// The shortest turn that takes direction `a` to direction `b`.
    pub(super) fn arc(a: V, b: V) -> Quat {
        let (a, b) = (a.unit(), b.unit());
        let c = V(
            a.1 * b.2 - a.2 * b.1,
            a.2 * b.0 - a.0 * b.2,
            a.0 * b.1 - a.1 * b.0,
        );
        Quat([c.0, c.1, c.2, 1.0001 + a.dot(b)]).unit()
    }
}

impl<const N: usize> PoseOf<N> {
    /// Direction a bone points, relative to the actor.
    fn facing(&self, parents: &[usize; N], bone: usize) -> Quat {
        let mut q = self.turn[bone];
        let mut i = bone;
        while i > 0 {
            i = parents[i];
            q = self.turn[i].then(q);
        }
        q
    }
    /// Turn a bone, and everything hanging from it, about its own joint.
    pub(super) fn bend(&mut self, parents: &[usize; N], bone: usize, by: Quat) {
        if bone == 0 {
            self.turn[0] = by.then(self.turn[0]);
            return;
        }
        let parent = self.facing(parents, parents[bone]);
        self.turn[bone] = parent.inverse().then(by).then(parent).then(self.turn[bone]);
    }
}

impl Pose {
    /// Lay the upper body of another pose over this one. `spine` is how much of the
    /// torso and head to take, `arms` how much of the left and right arm.
    fn layer(&mut self, over: &Pose, spine: f32, arms: [f32; 2]) {
        if spine > 0.001 {
            let mut whole = self.clone();
            whole.carry_upper(over);
            for b in [Bone::SPINE1, Bone::CHEST, Bone::NECK, Bone::HEAD] {
                self.turn[b] = self.turn[b].mix(whole.turn[b], spine);
            }
        }
        for (arm, w) in [(LEFT, arms[0]), (RIGHT, arms[1])] {
            self.lay(over, arm, w);
        }
    }
}

/// Write one bone matrix as three rows for the shader.
fn put(out: &mut [[f32; 4]], slot: usize, f: Frame, size: f32) {
    let [x, y, z] = f.turn.axes().map(|a| a * size);
    out[slot * 3] = [x.0, y.0, z.0, f.at.0];
    out[slot * 3 + 1] = [x.1, y.1, z.1, f.at.1];
    out[slot * 3 + 2] = [x.2, y.2, z.2, f.at.2];
}

// ----------------------------------------------------------------------- coat

/// The coat tails: chains of points, moved like beads on a string.
///
/// Positions are relative to the player's feet but do not turn with the body. A
/// Glitch across the street therefore leaves the cloth hanging quietly, while
/// running shows up as wind from the front.
#[derive(Default)]
struct Coat {
    at: Chains,
    was: Chains,
    ready: bool,
}

impl Coat {
    /// Longest and shortest step of the simulation, in seconds.
    const STEP: f32 = 1. / 120.;

    /// Move the cloth on by `dt` seconds. `rest` is where it would hang on a body
    /// standing still, `legs` the capsules it must stay out of.
    fn hang(&mut self, rest: &Chains, legs: &[(V, V, f32)], walls: &[Block], speed: V, clock: f32, dt: f32) {
        let mut steps = (dt / Self::STEP).round() as usize;
        if !self.ready || dt > 0.3 {
            // Start from the resting shape and let it settle into the wind.
            self.at = *rest;
            self.was = *rest;
            self.ready = true;
            steps = 90;
        }
        for i in 0..steps.min(90) {
            self.step(rest, legs, walls, speed, clock + i as f32 * Self::STEP);
        }
    }

    fn step(&mut self, rest: &Chains, legs: &[(V, V, f32)], walls: &[Block], speed: V, clock: f32) {
        const H: f32 = Coat::STEP;
        let mut wind = speed * (-(speed.len().min(6.5)) / speed.len().max(0.01));
        // In a fall the tails should float, not fly over the player's head.
        wind.1 = wind.1.clamp(-2.4, 2.4);
        let gust = 0.16 + 0.75 * wind.len();
        for c in 0..CHAINS {
            self.at[c][0] = rest[c][0];
            for l in 1..=LINKS {
                let (x, before) = (self.at[c][l], self.was[c][l]);
                let v = (x - before) * (1. / H);
                // Cloth remembers its cut near the belt and is free at the hem.
                let shape = [0., 34., 15., 8.][l];
                let phase = clock * 9. + c as f32 * 1.9 + l as f32 * 1.1;
                let flutter = V(phase.sin(), 0., (phase * 0.83 + 1.).cos()) * gust;
                let force = Y * -9.8 + (wind - v) * 2.6 + (rest[c][l] - x) * shape + flutter;
                self.was[c][l] = x;
                self.at[c][l] = x + v * (H * 0.985) + force * (H * H);
            }
        }
        for _ in 0..3 {
            for c in 0..CHAINS {
                for l in 1..=LINKS {
                    for &(a, b, r) in legs {
                        let along = b - a;
                        let t = ((self.at[c][l] - a).dot(along) / along.dot(along)).clamp(0., 1.);
                        let off = self.at[c][l] - (a + along * t);
                        if off.len() < r {
                            self.at[c][l] = a + along * t + off.unit() * r;
                        }
                    }
                    self.at[c][l].1 = self.at[c][l].1.max(0.02);
                    // Neighbours are the same piece of cloth. The panels meet at
                    // the back but are not sewn together.
                    if c % (CHAINS / 2) > 0 {
                        let wide = (rest[c][l] - rest[c - 1][l]).len();
                        let d = self.at[c][l] - self.at[c - 1][l];
                        let fix = d.len() - d.len().clamp(wide * 0.75, wide * 1.2);
                        let push = d.unit() * (fix * 0.5);
                        self.at[c][l] = self.at[c][l] - push;
                        self.at[c - 1][l] = self.at[c - 1][l] + push;
                    }
                }
            }
            // Last, because a link that changes length shows the most.
            for c in 0..CHAINS {
                for l in 1..=LINKS {
                    let long = (rest[c][l] - rest[c][l - 1]).len();
                    let d = (self.at[c][l] - self.at[c][l - 1]).unit();
                    self.at[c][l] = self.at[c][l - 1] + d * long;
                    // Not into a wall or a desk (hem.rs): along it instead, at the same length.
                    for _ in 0..if walls.is_empty() { 0 } else { 2 } {
                        let free = hem::outside(walls, self.at[c][0], self.at[c][l]);
                        self.at[c][l] = self.at[c][l - 1] + (free - self.at[c][l - 1]).unit() * long;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------- sway

/// The weight of the blade: a point on a spring that follows the view, always late and
/// always a little too far. Also remembers how far the blade has slid out, how far it is
/// put away for a climb, and how far it has folded to make room for a bottle.
struct Sway {
    at: V,
    speed: V,
    clock: f32,
    out: f32,
    stow: f32,
    fold: f32,
}
impl Default for Sway {
    fn default() -> Self {
        Self { at: O, speed: O, clock: -1., out: 1., stow: 0., fold: 0. }
    }
}
impl Sway {
    /// Move on to the game's present moment. Returns how far the arm hangs behind:
    /// to the side and up, in radians.
    fn follow(&mut self, g: &Game, share: f32) -> V {
        let p = &g.poise;
        let dt = p.clock - self.clock;
        self.clock = p.clock;
        let free = g.unburdened();
        let (stow, fold) = (g.climber.stow, smooth(p.hand.fold));
        if !(0.0..0.3).contains(&dt) {
            *self = Self { clock: p.clock, out: free as u8 as f32, stow, fold, ..Self::default() };
            return O;
        }
        (self.stow, self.fold) = (stow, fold);
        self.out = if free { (self.out + dt / 0.24).min(1.) } else { 0. };
        let push = Quat::yaw(g.dir().0.atan2(g.dir().2)).inverse().rotate(p.lean);
        let goal = V(
            (p.turn * 0.030 - push.0 * 0.0016).clamp(-0.16, 0.16),
            (p.rise * -0.012 - push.2 * 0.0014).clamp(-0.10, 0.10),
            0.,
        );
        let steps = (dt * 240.).ceil().max(1.);
        let h = dt / steps;
        for _ in 0..steps as usize {
            self.speed = self.speed + ((goal - self.at) * 130. - self.speed * 13.) * h;
            self.at = self.at + self.speed * h;
        }
        self.at * share
    }
}

// --------------------------------------------------------------------- figure

/// The player as posed for the current frame.
pub(in super::super) struct Figure {
    /// What throws the player's shadow in lamp light.
    rods: Vec<shades::Rod>,
    palette: [[f32; 4]; HERO_SLOTS * 3],
    /// The matrices of the hands with five fingers, for the view from outside (gloves.rs).
    /// Empty without the arms.
    gloves: Vec<[f32; 4]>,
    coat: Coat,
    clock: f32,
    sway: Sway,
    /// Where the blade and the launcher arm are. The blade only for the first person.
    pub(in super::super) blade: [f32; 16],
    pub(in super::super) launcher: [f32; 16],
    /// The stiff parts of the arms in front of the camera (wrists.rs).
    pub(in super::super) parts: [wrists::Part; wrists::PARTS],
    /// The grip of the right hand, for the third person.
    pub(in super::super) hand: [f32; 16],
    /// Where the edge was during the last few hundredths of a second (streak.rs). Empty
    /// when the blade is not cutting.
    pub(in super::super) streak: Vec<streak::Row>,
    /// The same for the whole body, seen from outside.
    pub(in super::super) wake: Vec<streak::Row>,
    /// Whoever the player lands on right now (clinch.rs).
    marks: Option<clinch::Marks>,
    /// Whoever stands in the player's hold (headlock.rs).
    throat: Option<headlock::Throat>,
    /// Whoever is being assassinated (knifework.rs).
    held: Option<knifework::Held>,
    /// When the trial of all fingers began, one after the other. Only for the pictures of
    /// portrait.rs, never in play.
    pub(in super::super) trial: Option<f32>,
}
impl Figure {
    /// The body as a few rods, for its shadow (shades.rs).
    pub(in super::super) fn rods(&self) -> Vec<shades::Rod> {
        self.rods.clone()
    }
    /// Roughly where the left and the right hand of the body are, seen from outside.
    pub(in super::super) fn fists(&self) -> [V; 2] {
        // The lower arms, see `rods` in actor.rs.
        [10, 12].map(|i| self.rods.get(i).map_or(O, |r| r[1].0))
    }
    /// The same for the arms in front of the camera, where they were drawn last.
    pub(in super::super) fn hands(&self) -> [V; 2] {
        let at = |m: &[f32; 16]| V(m[12], m[13], m[14]);
        [at(&self.launcher), at(&self.blade)]
    }
}
impl Default for Figure {
    fn default() -> Self {
        Self {
            rods: Vec::new(),
            palette: [[0.; 4]; HERO_SLOTS * 3],
            gloves: Vec::new(),
            coat: Coat::default(),
            clock: -1.,
            sway: Sway::default(),
            blade: [0.; 16],
            launcher: [0.; 16],
            parts: [wrists::Part::default(); wrists::PARTS],
            hand: [0.; 16],
            streak: Vec::new(),
            wake: Vec::new(),
            marks: None,
            throat: None,
            held: None,
            trial: None,
        }
    }
}

impl Figure {
    /// How far each of the blade's three parts still has to slide out, in metres. They
    /// snap out one after the other when the hand is free again.
    pub(in super::super) fn folded(&self) -> [f32; 3] {
        // Folding for a climb takes the first part of putting it away.
        let out = self.sway.out.min(1. - self.sway.stow / 0.42).max(0.);
        let part = |i: usize| {
            let t = ((out * 1.6 - 0.3 * i as f32).clamp(0., 1.) - 1.).powi(3) + 1.;
            arsenal::FOLDED[i] * (1. - t).max(self.sway.fold)
        };
        [0., part(1), part(2)]
    }
}

/// Everything about the player that is loaded once.
pub(in super::super) struct Hero {
    body: Model,
    /// Nothing if their files are missing or do not fit. The player then sees the simple
    /// hands that render.rs draws.
    arms: Option<Arms>,
    clips: Library,
    /// Bind position of every coat joint.
    chains: Chains,
}

/// A frame as the 4x4 matrix OpenGL expects, column by column.
fn matrix(f: Frame) -> [f32; 16] {
    let [x, y, z] = f.turn.axes();
    let p = f.at;
    [x.0, x.1, x.2, 0., y.0, y.1, y.2, 0., z.0, z.1, z.2, 0., p.0, p.1, p.2, 1.]
}

/// Which way the launcher faces on the unposed left forearm: +Z towards the hand and
/// +Y out of the inside of the wrist, where the palm is. Its origin is the wrist.
pub(in super::super) fn mount(joint: &[V]) -> [V; 3] {
    let arm = Bone::L_ARM;
    let (elbow, wrist) = (joint[arm + 2], joint[arm + 3]);
    let (index, middle) = (joint[arm + 6], joint[arm + 8]);
    let z = (wrist - elbow).unit();
    let palm = armor::cross(middle - wrist, index - middle);
    let y = (palm - z * z.dot(palm)).unit();
    [armor::cross(y, z), y, z]
}

impl Hero {
    /// The mesh of the body on the graphics card, by which its coarser versions are found.
    pub(super) fn vao(&self) -> u32 {
        self.body.vao
    }
    /// Read the player's files. Nothing if they are missing or damaged.
    pub(super) unsafe fn load() -> Option<(Hero, thin::Levels)> {
        let clips = assets::find("null_clips.nac")?;
        let clips = Library::parse(&clips, &NAMES)
            .map_err(|e| eprintln!("null_clips.nac: {e}"))
            .ok()?;
        let bytes = assets::find("suit.nac")?;
        let mut avatar = Avatar::read(&bytes).map_err(|e| eprintln!("suit.nac: {e}")).ok()?;
        let chains = std::mem::take(&mut avatar.chains).try_into().ok()?;
        let joints: Vec<V> = avatar.bind.iter().map(|f| f.at).collect();
        avatar.attach(armor::kit_of_null(&joints));
        ownbody::scarf(&mut avatar);
        // Screws and bevels are for whoever stands next to the player. Shadows and pictures
        // from more than seven metres away get fewer triangles.
        avatar.coarse = coarse(&avatar);
        let maps = upload_maps(&avatar, FIRST_MAP + 40);
        let (vao, mesh) = upload_all(&avatar);
        let body = Model {
            vao,
            count: mesh.near,
            maps,
            clothes: SUIT,
            lantern: None,
            body: Body { bind: avatar.bind, offset: avatar.offset, hip: avatar.hip, lift: avatar.lift },
        };
        Some((Hero { body, arms: Arms::load(), clips, chains }, mesh))
    }

    fn clip(&self, p: Play) -> &Clip {
        &self.clips.clips[p as usize]
    }

    /// Pose of the whole body for a single act.
    fn act(&self, lib: &Library, act: Act, time: f32, g: &Game) -> Pose {
        let (m, p) = (&g.motion, &g.poise);
        // Steps driven by distance, settling into `rest` when standing.
        let steps = |clip: Play, rest: Pose, full: f32| {
            let mut walk = self.clip(clip).cycle(m.cycle);
            walk.twist(m.heading);
            rest.mix(&walk, smooth(m.speed / full))
        };
        let idle = || self.clip(Play::Idle).seconds(time);
        match act {
            Act::Walk => steps(Play::Walk, idle(), 0.6),
            Act::Run => steps(Play::Run, idle(), 0.8),
            Act::Jog => steps(Play::Jog, idle(), 1.),
            Act::Sprint => steps(Play::Sprint, idle(), 1.),
            Act::Prowl => steps(Play::Prowl, self.clip(Play::Lurk).seconds(time), 0.7),
            Act::Air => {
                // From pushing off to bracing for the ground.
                let mut fall = self
                    .clip(Play::Rise)
                    .at(0.)
                    .mix(&self.clip(Play::Drop).at(0.), smooth((2.5 - p.rise) / 6.));
                let paddle = (p.clock * 5.).sin() * 0.07 * smooth(p.air * 2.);
                fall.turn[Bone::L_LEG] = Quat::about(X, paddle).then(fall.turn[Bone::L_LEG]);
                fall.turn[Bone::R_LEG] = Quat::about(X, -paddle).then(fall.turn[Bone::R_LEG]);
                // AIR STEP: knees up at once, then down again for the landing.
                let tuck = smooth(p.tuck / 0.1) * (1. - smooth((p.tuck - 0.16) / 0.4));
                if tuck > 0.001 {
                    for (leg, k) in [(Bone::L_LEG, 1.), (Bone::R_LEG, 0.7)] {
                        fall.turn[leg] = Quat::about(X, -0.9 * k * tuck).then(fall.turn[leg]);
                        fall.turn[leg + 1] = fall.turn[leg + 1].then(Quat::about(X, 1.1 * k * tuck));
                    }
                }
                fall
            }
            // The slide itself is laid over this in `slid`, by weights that never jump. Under
            // it is the drop: low, so that nobody stands up on the way in or out.
            // Under a slide the legs go on as they ran. `slid` lays the slide over them, part by
            // part. A pose of its own here would pull the whole body into it at once, as a plank,
            // and throw the rear foot ahead at 30 m/s.
            Act::Slide => steps(Play::Sprint, idle(), 1.),
            Act::Climb if g.holding() => self.hanging(g),
            Act::Climb => {
                // The frame whose hands are at the height of the ledge.
                let clip = self.clip(Play::Climb);
                let mut climb = clip.at((1. - p.ledge / LEDGE).clamp(0., 1.) * (clip.frames.len() - 1) as f32);
                // The chest goes over the edge first, flat behind the hands. It comes up
                // when the hips are over.
                let l = &g.ledge;
                let flat = smooth((l.up - 0.35) / 0.5) * (1. - smooth((l.over - 0.45) / 0.55)) * if l.high() { 1. } else { 0.5 };
                for (bone, angle) in [(0, 0.22), (Bone::SPINE1, 0.30), (Bone::CHEST, 0.22), (Bone::HEAD, -0.40)] {
                    climb.bend(&self.clips.parents, bone, Quat::about(X, angle * flat));
                }
                climb
            }
            Act::Fall => lib.clips[FALL].seconds(time),
            _ => {
                let mut stand = idle();
                if p.step > 0.01 {
                    // Turning on the spot: lift the feet a little.
                    stand = stand.mix(&self.clip(Play::Walk).cycle(m.cycle), 0.55 * p.step);
                }
                stand
            }
        }
    }

    /// A sprint stopped dead. The rules take the speed away within a tenth of a second, and
    /// legs that only follow the speed are side by side and upright before anybody saw a
    /// stop. So the body catches itself: the leg that was in front is planted ahead, nearly
    /// straight, the other folds under hips that sit back and down, the back leans against
    /// the way for a moment, and while that lean eases out the rear foot is already lifted and
    /// set down beside the other: nothing is held.
    fn braced(&self, g: &Game, base: Pose, down: f32) -> Pose {
        let p = &g.poise;
        let w = self.brace(g);
        if w < 0.001 {
            return base;
        }
        let bones = &self.clips.parents;
        let idle = self.clip(Play::Idle).at(0.);
        // Legs as they stand, hips back and down. `planted` puts the feet where they belong.
        let mut stance = idle.clone();
        stance.root = stance.root + V(0., -BRACE_SIT.0, -BRACE_SIT.1);
        // The back and the arms leave the run with the planting, not a tenth of a second
        // later when the legs are drawn as slow: until then a runner stood on braced legs.
        let early = p.halted * pulse(p.halt, BRACE_BACK.0, poise::HALT, BRACE_OUT) * (1. - down) * p.footing;
        let mut pose = staged(&base, &stance, w, w, BRACE_BACK.1 * early, &idle);
        // Lean back against the way and the chest stays over the feet. The lean comes over
        // seven pictures and goes at once: swung back within two and then held, the figure
        // snapped and stood like a statue.
        let lean = BRACE_LEAN * p.halted * pulse(p.halt, BRACE_EASE.0, BRACE_EASE.0 + BRACE_EASE.1, BRACE_EASE.1) * (1. - down) * p.footing;
        pose.turn[0] = Quat::about(X, -lean).then(pose.turn[0]);
        pose.bend(bones, Bone::SPINE1, Quat::about(X, 0.4 * lean));
        pose
    }
    /// How much of that stance shows at this moment, 0..1. Running on at a lower pace is no
    /// stop: it comes as the feet come to rest.
    fn brace(&self, g: &Game) -> f32 {
        let (m, p) = (&g.motion, &g.poise);
        let slow = 1. - smooth((m.speed - 1.5) / 3.);
        p.halted * pulse(p.halt, BRACE_IN, poise::HALT, BRACE_OUT) * slow * (1. - smooth(g.glide.down)) * p.footing
    }
    /// How much of the push-off from standing into a sprint shows, 0..1: it opens over six
    /// pictures, as a first step does, and only at a pace that walking off never reaches.
    fn kick(&self, g: &Game) -> f32 {
        let (m, p) = (&g.motion, &g.poise);
        // The pace as it is in this step decides. The one the legs are drawn by is smoothed
        // over a twelfth of a second, and going by that the body stood upright for four
        // pictures and then leaned with both legs still together.
        let now = smooth((p.velocity.flat().len() - KICK_PACE.0) / KICK_PACE.1);
        pulse(p.kick - KICK_WAIT, KICK_IN, poise::KICK - KICK_WAIT, 0.2) * now.max(smooth((m.speed - 5.) / 2.)) * (1. - smooth(g.glide.down)) * p.footing
    }
    /// The legs of that push-off: the one behind the hips drives farther back, the one ahead
    /// of them comes up higher. Both by where the foot is, so nothing changes sides at once.
    fn driven(&self, g: &Game, bones: &mut [Frame; BONES]) {
        let k = self.kick(g);
        if k < 0.001 {
            return;
        }
        // The foot that drives stays flat on the floor until it has pushed, and only then
        // trails as in a run.
        let held = 1. - smooth((g.poise.kick - KICK_PUSH.0) / KICK_PUSH.1);
        let press = KICK_PRESS * k + (1. - KICK_PRESS * k) * held;
        let mut goals = [Bone::L_LEG, Bone::R_LEG].map(|leg| {
            let (hip, ankle) = (bones[leg].at, bones[leg + 2].at);
            let ahead = ankle.2 - hip.2;
            let back = smooth(-ahead / 0.25);
            let fore = smooth(ahead / 0.25);
            let mut goal = ankle + V(0., KICK_KNEE * fore * k - (ankle.1 - KICK_FLOOR).max(0.) * back * press, (KICK_KNEE * fore - KICK_DRIVE * back) * k);
            // No farther behind the hips than a leg is long, or the foot hangs in the air.
            goal.2 += (hip.2 - KICK_REACH - goal.2).max(0.) * held;
            // The front foot comes down on the floor, not into it.
            goal.1 += (KICK_FLOOR * 0.7 - goal.1).max(0.) * k;
            goal
        });
        // A first step is shorter than a stride at full pace: what the feet are apart beyond
        // that is taken from both.
        let wide = goals[0].2 - goals[1].2;
        let over = (wide.abs() - KICK_STRIDE).max(0.) * 0.5 * wide.signum() * k;
        goals[0].2 -= over;
        goals[1].2 += over;
        for (leg, goal) in [Bone::L_LEG, Bone::R_LEG].into_iter().zip(goals) {
            stride_to(bones, &self.body.body.bind, leg, goal);
        }
    }
    /// The feet of that stance: the one that was in front when the stop came stands ahead, the
    /// other behind, on its way back lifted off the floor.
    fn planted(&self, g: &Game, bones: &mut [Frame; BONES]) {
        let w = self.brace(g);
        if w < 0.001 {
            return;
        }
        let p = &g.poise;
        let then = self.body.body.bones(&self.clips.parents, &self.clip(Play::Sprint).cycle(p.stride));
        let left = then[Bone::L_LEG + 2].at.2 > then[Bone::R_LEG + 2].at.2;
        let (lead, rear) = if left { (Bone::L_LEG, Bone::R_LEG) } else { (Bone::R_LEG, Bone::L_LEG) };
        let back = ((p.halt - (poise::HALT - BRACE_OUT)) / BRACE_OUT).clamp(0., 1.);
        let lift = (back * std::f32::consts::PI).sin() * BRACE_LIFT;
        for (leg, ahead, up) in [(lead, BRACE_FEET.0, 0.), (rear, -BRACE_FEET.1, lift)] {
            let ankle = bones[leg + 2].at;
            stride_to(bones, &self.body.body.bind, leg, ankle + V(0., up, ahead * w));
        }
    }

    /// The slide over whatever the legs did: down through the drop, lying back for as long as
    /// it lasts, and up through one of two poses (glide.rs has the weights). Five pictures of
    /// the clip: lying back at speed, sitting up when slow, the drop, up into the run, up
    /// into the crouch.
    fn slid(&self, g: &Game, base: Pose) -> Pose {
        let (s, m) = (&g.glide, &g.motion);
        if s.down <= 0. {
            return base;
        }
        let clip = self.clip(Play::Slide);
        // With the blade drawn and turned in the hand (as it is after a sprint) the right arm
        // comes from the second five pictures: there the blade lies back along the outside of
        // the forearm. With the wrist of the first five it pointed ahead like a lance.
        let turned = g.poise.armed * arms::carried(g.poise.grip);
        let picture = |t: f32| {
            let mut a = clip.at(t);
            a.lay(&clip.at(t + 5.), RIGHT, turned);
            a
        };
        // The faster, the flatter: the body sits up as the slide runs out.
        let settle = 1. - smooth((m.speed - 4.6) / 3.4);
        let mut lying = picture(settle);
        // The hand on the floor is dragged and shaken by it, the faster the more, and the
        // hips ride over what the floor is made of. Never a rhythm one could count.
        let t = g.poise.clock;
        let rough = (m.speed / 8.).min(1.);
        let shake = ((t * 43.).sin() * (t * 17.3).sin() + 0.5 * (t * 71.).sin()) * rough;
        lying.turn[Bone::L_ARM + 1] = lying.turn[Bone::L_ARM + 1].then(Quat::about(X, 0.035 * shake));
        lying.turn[Bone::L_ARM + 2] = lying.turn[Bone::L_ARM + 2].then(Quat::about(X, -0.05 * shake));
        lying.root = lying.root + Y * (0.006 * (t * 29.).sin() * (t * 11.7).sin() * rough);
        let mut via = picture(2.).mix(&picture(4. - s.run), smooth(s.leave));
        // Feet first along the way it goes, wherever the eyes look.
        let way = m.heading.clamp(-1.3, 1.3);
        lying.twist(way);
        via.twist(way);
        // Not as one plank: the legs are first, the hips fall behind them, and the back
        // gives way last. On the way up it is the other way round, the back comes up first.
        let d = s.down;
        let rest = self.clip(Play::Idle).at(0.);
        let part = staged(&base, &via, smooth(d / 0.5), smooth((d - 0.08) / 0.7), smooth((d - 0.3) / 0.6), &rest);
        let w = smooth((d - 0.3) / 0.7);
        let mut out = part.mix(&lying, w);
        steady(&mut out, &part, &lying, w, &rest);
        out
    }

    /// Everything the player is doing, as one pose. +Z is the view direction. `ago` is how many
    /// seconds in the past to look at a cut, for the smear behind the edge.
    fn pose(&self, lib: &Library, g: &Game, ago: f32) -> Pose {
        let (m, p) = (&g.motion, &g.poise);
        let bones = &self.clips.parents;
        let mut pose = self.act(lib, m.act, m.time, g);
        if m.blend < 1. {
            let mut before = self.act(lib, m.last, m.last_time, g);
            if m.echo.blend < 1. {
                before = self.act(lib, m.echo.act, m.echo.time, g).mix(&before, smooth(m.echo.blend));
            }
            pose = before.mix(&pose, smooth(m.blend));
        }
        if m.act == Act::Fall {
            return pose;
        }
        pose = self.slid(g, pose);
        let down = smooth(g.glide.down);
        pose = self.braced(g, pose, down);
        // Pushing off, the legs stride at once: mixed in from standing over a fifth of a
        // second, they were still side by side when the body was at full speed.
        let kick = self.kick(g);
        if kick > 0.001 {
            let mut run = self.clip(Play::Sprint).cycle(m.cycle);
            run.twist(m.heading);
            pose = staged(&pose, &run, kick, 0., 0., &self.clip(Play::Idle).at(0.));
        }
        if g.slaughter() > 0. {
            // No walking on the spot while both hands are on somebody.
            pose = pose.mix(&self.clip(Play::Idle).at(0.), g.slaughter());
        }
        // Knees give way on landing, less so when running on.
        let deep = p.impact * pulse(p.landed, 0.07, 0.42, 0.32) * (1. - 0.6 * (m.speed / 5.).min(1.));
        let deep = deep.max(g.kneel());
        if deep > 0.001 {
            pose = pose.mix(&self.clip(Play::Land).at(0.), deep);
        }
        // Hips lag behind the view when turning on the spot.
        let behind = poise::wrap(g.yaw - p.hips) * (1. - g.climber.grip);
        if behind.abs() > 0.001 {
            // Yaw grows to the right, and the rig turns to the left.
            pose.twist(behind);
        }

        // Upper body, from the least to the most urgent.
        let hands_free = !matches!(m.act, Act::Climb);
        let calm = 1. - 0.45 * smooth((m.speed - 2.) / 4.);
        if hands_free {
            // Sliding, the blade lies back along the thigh (the slide has it in its own poses).
            pose.layer(&self.clip(Play::Armed).at(0.), 0., [0., p.armed * calm * (1. - 0.85 * down)]);
            // At a sprint it is held the other way round, along the forearm (`Poise.grip`).
            let rush = smooth((m.speed - 6.2) / 1.4) * (1. - down) * p.footing;
            let along = p.armed * arms::carried(p.grip) * (1. - down);
            pose.layer(&self.clip(Play::Dash).at(0.), 0.25 * p.armed * rush, [0., 0.3 * along]);
            // The hand sits on the forearm as that pose has it, all of it: the blade lies
            // back along the arm, which pumps as the recording of the run does. A slide has
            // wrists of its own for this (`slid`), made for where its arm lies.
            pose.lay_from(&self.clip(Play::Dash).at(0.), RIGHT, 3, p.armed * arms::carried(p.grip) * (1. - down));
        }
        let guard = p.guard;
        pose.layer(&self.clip(Play::Guard).at(0.), guard * 0.8, [guard; 2]);
        // A shot: the chest goes along, and the arm does what it does in the first person,
        // from the thrust at the target to the fist that closes.
        let level = pulse(p.shot - p.skip, 0.05, LEVEL, 0.3);
        let own = self.arms.as_ref().map(|a| a.shot_outside(p));
        let fire = self.clip(Play::Fire).seconds((p.shot - crate::trigger::REACH).clamp(0., FIRE));
        pose.layer(&fire, level * 0.75, [if own.is_some() { 0. } else { level }, 0.]);
        if let Some((over, w)) = &own {
            pose.lay(over, LEFT, *w);
        }
        // Stretched out for as long as the electric arc burns.
        let arc = smooth(g.arc.on.max(g.grapple.arm));
        pose.layer(&self.clip(Play::Fire).seconds(0.12), arc * 0.75, [arc, 0.]);
        pose.layer(&self.clip(Play::Aim).at(0.), p.aim * 0.7, [p.aim, 0.]);
        // Impulse has a gesture of its own, further down.
        let shoves = p.power == 3;
        let cast = pulse(p.cast, 0.05, CAST, 0.2) * !shoves as u8 as f32;
        // Overclock, Ghostwire and Blackout have the same gestures as in the first person.
        let own = self.arms.as_ref().and_then(|a| a.power_outside(p));
        let (arm, cast) = own.as_ref().map_or((cast, cast), |(_, w)| (0., *w));
        pose.layer(&self.clip(Play::Cast).seconds(p.cast.min(CAST)), if own.is_some() { 0. } else { cast * 0.8 }, [arm, 0.]);
        if let Some((over, w)) = &own {
            pose.lay(over, LEFT, *w);
        }
        for (cut, moment, w) in p.cuts.layers(p.swing - ago) {
            pose.layer(&self.clip(swing(cut.stroke)).seconds(moment), w * 0.9, [w * 0.8, w]);
        }
        let cut = p.cuts.weight(p.swing);
        pose.layer(&self.clip(Play::Carry).at(0.), p.carry * 0.5, [p.carry, 0.]);
        pose.layer(&self.clip(Play::Choke).seconds(p.clock), p.grab * 0.8, [p.grab; 2]);
        let hurt = smooth(g.hit / 0.25) * 0.55;
        pose.layer(&self.clip(Play::Flinch).at(0.), hurt, [hurt * 0.7; 2]);

        // Look where the camera looks. Arms that aim need the chest to do most of it.
        let aiming = level.max(p.aim).max(cast).max(cut).max(guard);
        let up = -g.pitch.clamp(-1.2, 1.2);
        let chest = up * (0.20 + 0.45 * aiming);
        for (bone, share) in [(Bone::SPINE1, 0.5), (Bone::CHEST, 0.5)] {
            pose.bend(bones, bone, Quat::about(X, chest * share));
        }
        if shoves && p.cast < shove::SHOVE {
            let open = self.clip(Play::Cast).seconds(0.2);
            let eye = self.body.body.bones(bones, &pose)[Bone::HEAD].at + V(0., 0.06, 0.10);
            pose = shove::shove(&self.body.body, bones, &pose, &open, eye, -up, p.cast, p.inward);
        }
        if heft::weight(p) > 0.001 {
            heft::sway(bones, &mut pose, p);
            let open = [&self.clip(Play::Cast).seconds(0.2), &self.clip(Play::Choke).at(0.)];
            let eye = self.body.body.bones(bones, &pose)[Bone::HEAD].at + V(0., 0.06, 0.06);
            pose = heft::heft(&self.body.body, bones, &pose, open, eye, -up, 0., p);
        }
        let nod = (up - chest).clamp(-0.75, 0.62) * (0.8 - 0.4 * down);
        pose.bend(bones, Bone::HEAD, Quat::about(X, nod));

        // Lean into speeding up, stopping and curves, and around corners.
        let view = Quat::yaw(self.heading(g)).inverse();
        let push = view.rotate(p.lean);
        let curve = p.turn * m.speed * if g.b.ground { 0.010 } else { 0. };
        let ahead = (push.2 * 0.006).clamp(-0.13, 0.13);
        let aside = (push.0 * 0.005 - curve).clamp(-0.13, 0.13);
        // Hard pushes, as into a sprint and out of one, are more than a lean. Setting off, the
        // body is thrown ahead over a deep first step. Stopping, the hips sit back and down
        // against the way, and the chest stays over the feet. Walking off never pushes that hard.
        let drive = smooth((push.2 - 7.) / 12.) * (1. - down);
        let brake = smooth((-push.2 - 7.) / 12.) * (1. - down);
        // The lean above grows over a fifth of a second, and by then a sprint from standing
        // is at full speed with the body still upright. The push-off has a lean of its own
        // that is there in the second picture, and the head stays up to see the way.
        let kick = self.kick(g);
        let drive = drive * (1. - (1. - KICK_EASE) * pulse(g.poise.kick, 0.001, poise::KICK + 0.2, 0.3));
        // A sprint stopped dead has a stance of its own (`braced`) that sits back and leans
        // back by itself. With the whole of this lean on top, the back swung from the run to
        // far behind within three pictures and the hips dropped twice as deep as the stance.
        let halt = p.halted * pulse(p.halt, 0.001, poise::HALT, BRACE_OUT) * p.footing;
        let brake = brake * (1. - (1. - HALT_EASE) * halt);
        let ahead = ahead + 0.24 * drive - 0.17 * brake + KICK_LEAN * kick;
        let tilt = Quat::about(X, ahead).then(Quat::about(Z, -aside));
        pose.turn[0] = tilt.then(pose.turn[0]);
        pose.root = tilt.rotate(pose.root) - Y * (0.07 * drive + 0.10 * brake + KICK_SINK * kick);
        if kick > 0.001 {
            pose.bend(bones, Bone::HEAD, Quat::about(X, -0.5 * KICK_LEAN * kick));
        }
        if brake > 0.001 {
            pose.bend(bones, Bone::SPINE1, Quat::about(X, 0.16 * brake));
        }
        if g.lean.abs() > 0.01 {
            pose.bend(bones, Bone::SPINE1, Quat::about(Z, g.lean * 0.38));
            pose.bend(bones, Bone::HEAD, Quat::about(Z, g.lean * -0.20));
            pose.root = pose.root + X * (g.lean * -0.06);
        }
        raised::body(g, bones, &mut pose);
        clinch::stoop(g, bones, &mut pose);
        clinch::tuck(g, bones, &mut pose, &self.clip(Play::Idle).at(0.), &self.clip(Play::Land).at(0.));
        pose
    }

    /// Rotation of the actor about the vertical axis: +Z becomes the view direction.
    fn heading(&self, g: &Game) -> f32 {
        let f = g.dir();
        // On a pipe the body faces the wall, wherever the eyes look.
        f.0.atan2(f.2) - g.climber.turn
    }

    /// Pose the body in the world, and the coat with it.
    fn stand(&self, lib: &Library, g: &Game, out: &mut Figure) {
        let body = &self.body.body;
        let mut pose = self.pose(lib, g, 0.);
        self.clench(g, &mut pose);
        let mut bones = body.bones(&self.clips.parents, &pose);
        let turn = Quat::yaw(self.heading(g));
        let mut world = Frame { turn, at: g.b.p + Y * g.motion.trail };
        // Diving at somebody and rolling over with them (tackle.rs) is not done upright.
        let sprawl = g.sprawl();
        if let Some(([feet, left, up, front], w)) = sprawl {
            world = world.mix(Frame { turn: Quat::from_axes([left, up, front]), at: feet }, w);
        }
        // In the air and on ledges the clips know best. On the ground the feet
        // look for the floor.
        if g.b.ground && sprawl.is_none_or(|s| s.1 < 0.05) {
            body.plant(&mut bones, &level().nav, &g.motion, world.at, turn, 1., g.b.p.1);
        }
        self.planted(g, &mut bones);
        self.driven(g, &mut bones);
        self.cling(g, world, &mut bones);
        let gripped = out.marks.map(|m| clinch::arms(g, &m, world, clinch::gaze(g), self.clips.grip, &body.bind, &mut bones, true));
        let gripped = out.held.as_ref().map(|h| {
            knifework::stance(g, h, world, &body.bind, &mut bones);
            knifework::arms(g, h, [world; 2], self.clips.grip, &body.bind, &mut bones, true)
        }).or(gripped);
        if g.arc.on > 0. {
            // The launcher points at what the arc burns.
            let hit = world.turn.inverse().rotate(g.arc.at - world.at);
            point_at(&mut bones, hit, smooth(g.arc.on));
        } else if let Some(w) = self.arms.as_ref().map(|a| a.shot_outside(&g.poise).1).filter(|w| *w > 0.001) {
            // The thrust goes at what the round is meant for, wherever the chest looks. The blow
            // that throws the forearm up is in the gesture.
            let way = world.turn.inverse().rotate(g.shot());
            swing_at(&mut bones, way, w * shot_share(&g.poise), g.poise.fired);
        }
        towed::body(g, world, &mut bones);
        if g.glide.down > 0. {
            // Between running and lying the poses are mixed, and a mixed leg is as long as ever
            // while the hips are already low: the boot that swings through went 19 cm under
            // the street. So a boot that would sink is lifted, and the knee bends for it.
            if sprawl.is_none() {
                for leg in [Bone::L_LEG, Bone::R_LEG] {
                    let (ankle, toe) = (bones[leg + 2].at, bones[leg + 3].at);
                    let sunk = (ANKLE_UP - ankle.1).max(-toe.1);
                    if sunk > 0. {
                        stride_to(&mut bones, &body.bind, leg, ankle + Y * sunk);
                    }
                }
            }
            // Lying back on one arm takes more room than the rules give (aside.rs).
            let base = g.b.p + Y * g.motion.trail;
            let mut joints: Vec<V> = bones.iter().map(|b| world.at - base + world.turn.rotate(b.at)).collect();
            // The handle of the blade stands out over the right shoulder, farther than any joint.
            let handle = self.razor(g, &bones).0;
            for along in [0., -0.14] {
                joints.push(world.at - base + world.turn.rotate(handle.at + handle.turn.rotate(Y) * along));
            }
            // Going down and getting up, the body moves over and back without a jerk.
world.at = world.at + aside::shift(&hem::around(g, base), &joints) * smooth(g.glide.down);
        }
        for (slot, bone) in bones.iter().enumerate() {
            put(&mut out.palette, slot, world.then(bone.then(body.bind[slot].inverse())), 1.);
        }
        let (mut blade, size) = self.razor(g, &bones);
        if let (Some(b), true) = (gripped, g.poise.armed > 0.5) {
            blade = b;
        }
        put(&mut out.palette, WEAPON, world.then(blade), size);
        out.wake = self.wake(lib, g, world, blade);
        out.hand = matrix(world.then(bones[Bone::R_HAND].then(self.clips.grip)));
        // The launcher, for its lights in the third person. `raise` puts it on the other arm.
        let joints = body.bind.map(|f| f.at);
        let seat = Frame { turn: Quat::from_axes(mount(&joints)), at: joints[Bone::L_ARM + 3] };
        out.launcher = matrix(world.then(bones[Bone::L_ARM + 2].then(body.bind[Bone::L_ARM + 2].inverse()).then(seat)));
        let (at, axis) = TURRET_SEAT;
        let spin = Quat::about(axis, TURRET_SWEEP * smooth(optic(g)));
        let lenses = Frame { turn: spin, at: at - spin.rotate(at) };
        put(&mut out.palette, TURRET, world.then(bones[Bone::HEAD].then(body.bind[Bone::HEAD].inverse()).then(lenses)), 1.);
        // The coat swings around the place where the player is, however the body lies there.
        let base = g.b.p + Y * g.motion.trail;
        self.drape(g, &bones, Frame { turn: world.turn, at: world.at - base }, out);
        // The launcher on the other arm, where the electric arc begins.
        let joints: Vec<V> = body.bind.iter().map(|f| f.at).collect();
        let (elbow, arm) = (body.bind[Bone::L_ARM + 2], bones[Bone::L_ARM + 2]);
        let seat = Frame { turn: Quat::from_axes(mount(&joints)), at: joints[Bone::L_ARM + 3] };
        out.launcher = matrix(world.then(arm.then(elbow.inverse()).then(seat)));
        out.rods = super::rods(&out.palette, &body.bind.map(|f| f.at));
        // The coat: its cloth as it hangs right now, in four strips from belt to hem. One
        // thick rod would throw a round spot under every lamp.
        for pair in out.coat.at.chunks_exact(2) {
            let end = |n: usize| base + (pair[0][n] + pair[1][n]) * 0.5;
            out.rods.push([(end(0), 0.075), (end(LINKS), 0.10)]);
        }
    }

    /// Where the edge was during the last moments of a cut, seen from outside, the present first
    /// (streak.rs). `blade` is where it is now. Nothing when there is no cut.
    fn wake(&self, lib: &Library, g: &Game, world: Frame, blade: Frame) -> Vec<streak::Row> {
        let p = &g.poise;
        if !g.third || p.swing > 0.25 || !p.hand.blade || p.tossed < 0.5 || g.slays() {
            return Vec::new();
        }
        let at = |ago: f32| self.body.body.bones(&self.clips.parents, &self.pose(lib, g, ago))[Bone::R_HAND].then(self.clips.grip).then(arms::turned(g.poise.gripped(ago)));
        // Feet that look for the floor have moved the whole body a little.
        let off = blade.at - at(0.).at;
        let mut rows: Vec<streak::Row> = streak::moments(p.swing)
            .map(|ago| {
                let b = world.then(at(ago));
                let point = |q: V| b.at + world.turn.rotate(off) + b.turn.rotate(q);
                streak::Row { low: point(streak::LOW), tip: point(streak::TIP), fast: Arms::edge(p.swing - ago), ago }
            })
            .collect();
        streak::only_fast(&mut rows);
        rows
    }

    /// Where the blade is: in the fist, or in its sheath.
    fn razor(&self, g: &Game, bones: &[Frame; BONES]) -> (Frame, f32) {
        let w = if g.held.is_some() { 0. } else { g.poise.armed.max(g.poise.guard) };
        if w > 0.5 {
            // It unfolds as it is drawn, which also hides the jump from the back.
            return (bones[Bone::R_HAND].then(self.clips.grip).then(arms::turned(g.poise.grip)), 0.4 + 0.6 * smooth((w - 0.5) * 3.));
        }
        let [x, y, z] = armor::SHEATH.1;
        let sheath = Frame { turn: Quat::from_axes([x, y, z]), at: armor::SHEATH.0 };
        let chest = self.body.body.bind[Bone::CHEST].inverse();
        (bones[Bone::CHEST].then(chest).then(sheath), 1.)
    }

    /// Swing the coat and write its bones. `body` is how the body stands or lies, seen from
    /// the player's feet.
    fn drape(&self, g: &Game, bones: &[Frame; BONES], body: Frame, out: &mut Figure) {
        let bind = &self.body.body.bind;
        let turn = Quat::yaw(self.heading(g));
        let hips = bones[0].then(bind[0].inverse());
        // The belt moves with the hips. Below it the cloth hangs straight down, so
        // only the direction of the hips counts, not their tilt.
        let front = hips.turn.rotate(Z);
        let square = turn.then(Quat::yaw(front.0.atan2(front.2)));
        // Whoever lies on the street has the coat along the legs, or it would stand up from
        // the belt like a flag (tackle.rs).
        let lying = g.sprawl().map_or(0., |([_, _, up, _], w)| w * ((1. - up.1) * 1.6).clamp(0., 1.));
        let square = square.mix(body.turn.then(hips.turn), lying);
        let mut rest = [[O; LINKS + 1]; CHAINS];
        for (to, from) in rest.iter_mut().zip(&self.chains) {
            let belt = body.at + body.turn.rotate(hips.at + hips.turn.rotate(from[0]));
            *to = from.map(|j| belt + square.rotate(j - from[0]));
        }
        let at = |bone: usize| body.at + body.turn.rotate(bones[bone].at);
        let mut legs = [(O, O, 0.); 5];
        for (i, leg) in [Bone::L_LEG, Bone::R_LEG].into_iter().enumerate() {
            legs[i * 2] = (at(leg), at(leg + 1), 0.112);
            legs[i * 2 + 1] = (at(leg + 1), at(leg + 2), 0.092);
        }
        legs[4] = (at(Bone::L_LEG), at(Bone::R_LEG), 0.135);
        let dt = g.poise.clock - out.clock;
        out.clock = g.poise.clock;
        let dt = if dt < 0. { 9. } else { dt };
        let walls = hem::around(g, g.b.p + Y * g.motion.trail);
        out.coat.hang(&rest, &legs, &walls, g.poise.velocity, g.poise.clock, dt);
        for c in 0..CHAINS {
            for l in 0..LINKS {
                let joint = self.chains[c][l];
                let was = square.rotate(self.chains[c][l + 1] - joint);
                let now = out.coat.at[c][l + 1] - out.coat.at[c][l];
                let link = Frame { turn: Quat::arc(was, now).then(square), at: g.b.p + Y * g.motion.trail + out.coat.at[c][l] };
                let undo = Frame { turn: Quat::NONE, at: joint * -1. };
                put(&mut out.palette, SLOTS + c * LINKS + l, link.then(undo), 1.);
            }
        }
    }

    /// Hang the arms in front of the camera. What they do is decided in arm_right.rs,
    /// arm_left.rs and arm_climb.rs. This only moves them along with the head.
    fn raise(&self, arms: &Arms, g: &Game, eye: V, out: &mut Figure) {
        let (m, p) = (&g.motion, &g.poise);
        let body = &arms.body;
        let arms::Raised { pose, holds, grips } = arms.pose(g, out.trial.map(|start| p.clock - start));
        let [_, climb] = holds;
        let music = keywork::playing(g);
        let pose = if music { keywork::open(arms) } else { pose };
        let mut bones = body.bones(arms.parents(), &pose);
        let head = arms.head();
        let cut = p.cuts.weight(p.swing);
        // The arms trail the view, bob with the steps and dip on landing.
        let calm = 1. - 0.75 * p.aim.max(p.guard);
        let step = m.cycle * std::f32::consts::TAU;
        let pace = (m.speed / 8.).min(1.) * p.footing * calm * arms::strides(p);
        let breath = (p.clock * 1.7).sin() * 0.0022;
        let dip = p.impact * pulse(p.landed, 0.06, 0.40, 0.32);
        let bob = V(
            step.sin() * 0.018 * pace,
            (step * 2.).cos() * 0.013 * pace + breath - dip * 0.055 + (p.rise * -0.004).clamp(-0.03, 0.04),
            step.cos() * 0.010 * pace,
        );
        let lag = Quat::yaw((p.turn * 0.022).clamp(-0.10, 0.10))
            .then(Quat::about(X, dip * 0.10))
            .then(Quat::about(Z, g.lean * 0.10 + step.sin() * 0.018 * pace));
        let ahead = g.dir();
        let view = Quat::yaw(ahead.0.atan2(ahead.2)).then(Quat::about(X, -g.pitch)).then(Quat::about(Z, g.upset())).then(lag);
        // A blade has weight. Its arm swings from the elbow half a beat after the step,
        // and drags behind when the view turns or the body speeds up.
        let late = step - 0.9;
        let drag = out.sway.follow(g, calm * (1. - cut));
        // Even an arm at rest is never quite still.
        let [up, aside] = arms::drift(p.clock, 0.).map(|a| a * 0.011 * (1. - pace) * (1. - cut) * calm);
        let heavy = Quat::about(X, (late * 2.).cos() * 0.030 * pace + breath * 2.2 - drag.1 + up)
            .then(Quat::yaw(late.sin() * 0.035 * pace + drag.0 + aside))
            .then(Quat::about(Z, late.sin() * 0.030 * pace + drag.0 * 0.6))
            // A blow against steel rings through the wrist.
            .then(Quat::about(X, p.cuts.ringing(p.swing) * 0.075));
        // A jump out of a sprint or a slide: between the blade lying low and pointing ahead and
        // the pose of the air, which holds it upright, a plain mix carries the point straight up through the middle of the
        // picture, over the crosshair. So half way the forearm swings out to the right and the
        // point goes round the outside.
        let dash = smooth(p.rush);
        // Not while the hand is down to take something else: there it has to stay out of sight.
        // Off the ground, and on it when a sprint ends: coming up from the sprint to rest the
        // point crossed the crosshair in the same way (`stops` is 1 while the feet are slower
        // than the arms still show). The first steps of a sprint take the blade down fast
        // enough as they are, so nothing is added on the way in.
        let wanted = ((m.speed - 5.6) / 1.6).clamp(0., 1.) * p.footing;
        let stops = ((p.rush - wanted) * 4.).clamp(0., 1.) * (1. - smooth(p.slid).max(smooth(p.sunk)));
        // Not with the blade along the arm: there is no point up front that could cross anything.
        let round = 4. * dash * (1. - dash) * (1. - cut) * (1. - p.hand.low()) * (1. - p.footing * p.footing * (1. - stops)) * (1. - arms::carried(p.grip));
        let heavy = heavy.then(Quat::yaw(round * ROUND.0)).then(Quat::about(X, round * ROUND.1));
        // A hand on a rung stays where it is.
        let heavy = Quat::NONE.mix(heavy, 1. - climb);
        let elbow = bones[RIGHT + 2].at;
        for i in arm_bones::<JOINTS>(RIGHT, 2) {
            let b = bones[i];
            bones[i] = Frame { turn: heavy.then(b.turn), at: elbow + heavy.rotate(b.at - elbow) };
        }
        // Each arm hangs on the eyes, or on the body if its hand holds on to something:
        // the shoulders face the wall, wherever the eyes look.
        let square = if g.ledge.tall > 0. { g.ledge.ahead.0.atan2(g.ledge.ahead.2) } else { self.heading(g) };
        let [left, right] = holds.map(|w| {
            let turn = view.mix(Quat::yaw(square), w);
            Frame { turn, at: eye + turn.rotate(bob * (1. - w) - head) }
        });
        // The left arm keeps the balance during a cut. A hand that aims a Glitch stays up, but
        // leaves some room for the blade.
        let room = V(0.050, 0.030, -0.040) * (p.cuts.opened(p.swing) * smooth(p.aim));
        let shift = (p.cuts.balance(p.swing) * arms.spare(g) + room) * (1. - holds[0].max(p.grab));
        // Jogging, the fists take turns in front. In a sprint the clips do that.
        let jog = V(0., 0.005, 0.021) * ((step - arms::FRONT).cos() * pace * (1. - smooth(p.rush)) * (1. - cut));
        let left = Frame { at: left.at + view.rotate(shift - jog * (1. - holds[0].max(p.grab))), ..left };
        let left = towed::arm(g, left, eye);
        // Down to take something else, and up again with it. There nothing of the hand and
        // of what it holds is in the picture, not even at the smallest SIZE OF YOUR HANDS.
        let fetch = V(0., -0.29, -0.05) * p.hand.low();
        // The flip of the blade is for the eye: the hand comes in and up for it (FLIP_AT), far
        // enough in that the blade whirls above the forearm and not behind it.
        // Sneaking it stays lower and further out (FLIP_LOW): after a slide that ended in a
        // crouch the blade turns back, and nothing bright should pass near the crosshair of
        // somebody who is hiding.
        const FLIP_AT: V = V(0.11, 0.06, 0.04);
        const FLIP_LOW: V = V(0.04, 0.01, 0.04);
        // A sprint that a wall stops dead: the feet stand, and a hand that rose all that way
        // before the blade turns back read as one more pump of the run. It rises less there
        // (FLIP_STOP), still far enough in for the whirl to be seen beside the forearm.
        const FLIP_STOP: V = V(0.075, 0.02, 0.04);
        let high = FLIP_AT + (FLIP_STOP - FLIP_AT) * arms::stood(m.speed);
        // The blade on its way back after a cut at a sprint or in a slide (`Poise::returns`):
        // a small flip, over sooner, and the hand rises only part of the way (FLIP_CUT), enough
        // for the blade to be seen turning beside the forearm and landing on it.
        const FLIP_CUT: f32 = 0.5;
        let high = high * if p.returns() { FLIP_CUT } else { 1. };
        let flip = (high + (FLIP_LOW - high) * smooth(p.crept)) * (arms::shown(p.grip) * (1. - p.stroke()));
        let right = Frame { at: right.at + view.rotate((jog + fetch + flip) * (1. - climb.max(p.grab))), ..right };
        // Caught, the blade would lie under the forearm and be gone from the picture. So for the
        // flip the whole arm turns about the wrist: rolled about the forearm (FLIP_ROLL), which
        // brings the blade to its outer edge with the broad side to the eye, and the elbow down
        // and out (FLIP_ELBOW), so that the forearm covers less.
        const FLIP_ROLL: f32 = 120.;
        const FLIP_ELBOW: (f32, f32) = (-25., 30.);
        let show = arms::rolled(p.grip) * (1. - p.stroke()) * (1. - climb.max(p.grab));
        let wrist = bones[Bone::R_HAND].at;
        let along = (bones[RIGHT + 2].at - wrist).unit();
        let whole = Quat::about(Y, FLIP_ELBOW.1.to_radians()).then(Quat::about(X, FLIP_ELBOW.0.to_radians())).then(Quat::about(along, FLIP_ROLL.to_radians()));
        let whole = Quat::NONE.mix(whole, show);
        for i in arm_bones::<JOINTS>(RIGHT, 0) {
            let b = bones[i];
            bones[i] = Frame { turn: whole.then(b.turn), at: wrist + whole.rotate(b.at - wrist) };
        }
        let [left, right] = if music { [keywork::seat(eye, head); 2] } else { [left, right] };
        if music {
            keywork::hands(g, left, &body.bind, &mut bones);
        }
        for (hand, world) in [left, right].into_iter().enumerate().filter(|_| !music) {
            grasp::hang(&grips[hand], world, &body.bind, &mut bones, [LEFT, RIGHT][hand], 0.24);
        }
        if let Some(t) = &out.throat {
            headlock::hold(g, t, [left, right], &body.bind, &mut bones);
        }
        // The blade may be held the other way round, or be on its way there.
        let held = arms.grip().then(Frame { turn: Quat::NONE, at: X * Arms::thicker(g) });
        let grip = held.then(arms::turned(p.grip));
        let blade = match (&out.held, out.marks) {
            (Some(h), _) => knifework::arms(g, h, [left, right], grip, &body.bind, &mut bones, false),
            (_, Some(m)) => clinch::arms(g, &m, right, clinch::view(g), grip, &body.bind, &mut bones, false),
            _ => bones[Bone::R_HAND].then(grip),
        };
        // The same arm a moment ago, for the smear behind the edge.
        out.streak = arms.streak(g, |bones, ago| {
            let fist = bones[Bone::R_HAND];
            let elbow = bones[RIGHT + 2].at;
            let fist = Frame { turn: heavy.then(fist.turn), at: elbow + heavy.rotate(fist.at - elbow) };
            right.then(fist.then(held.then(arms::turned(p.gripped(ago)))))
        });
        if out.streak.is_empty() {
            out.streak = clinch::smear(g);
        }
        for (slot, bone) in bones.iter().enumerate() {
            let world = if arm_bones::<JOINTS>(LEFT, 0).any(|b| b == slot) { left } else { right };
            put(&mut out.palette, slot, world.then(bone.then(body.bind[slot].inverse())), 1.);
        }
        // On the way to a rung the folded blade slips along the wrist into the sleeve, and
        // only there it is gone.
        let away = ((out.sway.stow - 0.25) / 0.75).clamp(0., 1.);
        let [elbow, wrist] = [2, 3].map(|k| bones[RIGHT + k].at);
        let along = (elbow - wrist).unit();
        let sleeve = Frame { turn: Quat::arc(blade.turn.rotate(Y), along).then(blade.turn), at: wrist + along * 0.13 };
        let slip = smooth(away);
        let blade = Frame { turn: blade.turn.mix(sleeve.turn, slip), at: blade.at.mix(sleeve.at, slip) };
        out.blade = matrix(right.then(blade));
        for v in &mut out.blade[..12] {
            *v *= (1. - 0.45 * slip) * if away < 1. && !music { 1. } else { 0.001 };
        }
        let elbow = body.bind[Bone::L_ARM + 2];
        let joints: Vec<V> = body.bind.iter().map(|f| f.at).collect();
        let seat = Frame { turn: Quat::from_axes(mount(&joints)), at: joints[Bone::L_ARM + 3] };
        out.launcher = matrix(left.then(bones[Bone::L_ARM + 2].then(elbow.inverse()).then(seat)));
        // Every part from its own joint to the next one.
        let part = |side: Frame, bone: usize, next: usize| {
            let end = bones[bone].inverse().then(bones[next]).at;
            wrists::Part { place: matrix(side.then(bones[bone])), line: [O, end] }
        };
        out.parts = [
            part(left, LEFT + 2, LEFT + 3),
            part(left, LEFT + 3, LEFT + 6),
            part(right, RIGHT + 2, RIGHT + 3),
            wrists::Part { place: out.blade, line: [Y * -0.08, Y * 0.62] },
        ];
    }
}

/// The player's mesh from a few steps away. A face gets finer cells than the rest in thin.rs, and
/// so would everything on the neck: collar and hoses, which need them least.
fn coarse(a: &Avatar) -> Vec<u32> {
    let mut skin = a.vertices.to_vec();
    skin.iter_mut().filter(|v| v.joints[0] as usize == Bone::NECK).for_each(|v| v.joints[0] = Bone::CHEST as u8);
    thin::thin_out(&skin, &a.indices, COARSE)
}

/// How far the optic over the right eye is turned in, from 0 (wide) to 1 (narrow): the same
/// number that swings the lens in front of the player's own eye (optic.rs), and the turret goes
/// on turning while the glass glides closer.
fn optic(g: &Game) -> f32 {
    let closer = (g.oculus.power().log2() / 3.).clamp(0., 1.);
    g.optic * (0.45 + 0.55 * closer)
}

/// Turn the stretched left arm in the shoulder until the forearm points along `way`. `fired` is
/// how long ago the round left: the kick belongs to the gesture and is not taken away.
fn swing_at(bones: &mut [Frame; BONES], way: V, share: f32, fired: f32) {
    let arm = Bone::L_ARM + 1;
    let shoulder = bones[arm].at;
    let was = (bones[arm + 2].at - bones[arm + 1].at).unit();
    let kick = (fired / 0.03).min(1.) * (-fired * 11.).exp() * 0.30;
    let way = (way + Y * kick).unit();
    let axis = armor::cross(was, way);
    let sine = axis.len();
    if sine < 1e-4 {
        return;
    }
    let turn = Quat::about(axis * (1. / sine), sine.atan2(was.dot(way)) * share);
    for bone in bones.iter_mut().take(Bone::R_ARM).skip(arm) {
        *bone = Frame { turn: turn.then(bone.turn), at: shoulder + turn.rotate(bone.at - shoulder) };
    }
}

/// Stretch the left arm towards a place, elbow down, the hand in line with the forearm.
fn point_at(bones: &mut [Frame; BONES], hit: V, share: f32) {
    let arm = Bone::L_ARM + 1;
    let (shoulder, wrist) = (bones[arm].at, bones[arm + 2].at);
    // Not across the chest and not behind the back.
    let way = (hit - shoulder).unit();
    let way = V(way.0.clamp(-0.45, 0.8), way.1, way.2.max(0.3)).unit();
    let was = bones[arm + 1];
    super::bend(bones, arm, wrist.mix(shoulder + way * 0.50, share), V(0.45, -1., 0.));
    let moved = bones[arm + 1].then(was.inverse());
    for (n, bone) in bones.iter_mut().enumerate().take(Bone::R_ARM).skip(arm + 2) {
        // `bend` has moved the wrist already, but not turned it.
        let old = if n == arm + 2 { Frame { at: wrist, ..*bone } } else { *bone };
        *bone = moved.then(old);
    }
}

impl Cast {
    /// Pose the player for this frame: the whole body, for the shadow and the third
    /// person.
    pub(in super::super) fn pose_player(&self, g: &Game, figure: &mut Figure) {
        if let Some(hero) = &self.hero {
            figure.marks = self.marks(g);
            figure.throat = self.throat(g);
            figure.held = self.held(g);
            hero.stand(&self.library, g, figure);
            figure.gloves = match hero.arms.as_ref().filter(|a| a.hands.is_some()) {
                Some(arms) => gloves::wear(arms, &arms.pose(g, None).pose, &hero.body.body.bind, &figure.palette),
                None => Vec::new(),
            };
        }
    }
    /// Find out where the launcher is in this picture, before the arms are drawn.
    pub(in super::super) fn aim_launcher(&self, g: &Game, figure: &mut Figure, eye: V) {
        if let Some((hero, arms)) = self.hero.as_ref().and_then(|h| Some((h, h.arms.as_ref()?))) {
            let body = figure.palette;
            hero.raise(arms, g, eye, figure);
            figure.palette = body;
        }
    }
    /// A ball around the arms in front of the camera, for ownshade.rs. The end of the blade
    /// sticks out of it, but its shadow never falls on the arms.
    pub(in super::super) fn arms_ball(&self, g: &Game, figure: &mut Figure, camera: &hall::Camera) -> (V, f32) {
        self.aim_launcher(g, figure, camera.eye);
        let hands = figure.hands();
        let elbow = |side: f32| camera.eye + camera.right * (0.2 * side) - Y * 0.32;
        let all = [hands[0], hands[1], elbow(-1.), elbow(1.)];
        let mid = (all[0] + all[1] + all[2] + all[3]) * 0.25;
        (mid, all.iter().map(|p| (*p - mid).len()).fold(0., f32::max).min(0.75) + 0.2)
    }
    /// The arms as a lamp sees them (ownshade.rs). Leaves the pose of the body as it is.
    pub(in super::super) unsafe fn draw_arms_for_lamp(&self, g: &Game, figure: &mut Figure, eye: V) {
        if let Some((hero, arms)) = self.hero.as_ref().and_then(|h| Some((h, h.arms.as_ref()?))) {
            let body = figure.palette;
            hero.raise(arms, g, eye, figure);
            self.for_lamp.set(true);
            self.submit(&arms.model, &figure.palette[..JOINTS * 3], DYE, eye, true, [0.; 3], [0.; 4]);
            self.for_lamp.set(false);
            figure.palette = body;
        }
    }
    /// And the whole body.
    pub(in super::super) unsafe fn draw_player_for_lamp(&self, figure: &Figure, eye: V) {
        self.for_lamp.set(true);
        self.draw_player(figure, eye, true);
        self.for_lamp.set(false);
    }
    /// Whether the player's own files were found.
    pub(in super::super) fn has_player(&self) -> bool {
        self.hero.is_some()
    }
    /// Draw the body posed by [`Cast::pose_player`].
    pub(in super::super) unsafe fn draw_player(&self, figure: &Figure, eye: V, shadow: bool) {
        let Some(hero) = &self.hero else { return };
        match hero.arms.as_ref().and_then(|a| a.hands.as_ref()).filter(|_| !figure.gloves.is_empty()) {
            // The hands with five fingers, and the old gloves out of the way (gloves.rs).
            // The shadow is thrown by the same pair, or a spread hand would have a fist for one.
            Some(hands) => {
                let mut palette = figure.palette;
                gloves::fold(&hero.body.body.bind, &mut palette);
                self.submit(&hero.body, &palette, DYE, eye, shadow, [0.; 3], [0.; 4]);
                self.submit(hands, &figure.gloves, DYE, eye, shadow, [0.; 3], [0.; 4]);
            }
            None => self.submit(&hero.body, &figure.palette, DYE, eye, shadow, [0.; 3], [0.; 4]),
        }
    }
    /// Whether the arms in front of the camera were found.
    pub(in super::super) fn has_arms(&self) -> bool {
        self.hero.as_ref().is_some_and(|h| h.arms.is_some())
    }
    /// Pose and draw the first-person arms. This reuses the matrices in `figure`,
    /// so it has to come after the body has been drawn.
    pub(in super::super) unsafe fn draw_arms(&self, g: &Game, figure: &mut Figure, eye: V) {
        if let Some((hero, arms)) = self.hero.as_ref().and_then(|h| Some((h, h.arms.as_ref()?))) {
            hero.raise(arms, g, eye, figure);
            // The fist that drove the blade in is wet as well (less than 0: see gash.glsl).
            let [elbow, wrist] = [2, 3].map(|k| arms.model.body.bind[Bone::R_ARM + k].at);
            let fist = wrist + (wrist - elbow).unit() * 0.07;
            self.wounded([fist.0, fist.1, fist.2, if splatter::shown() { -0.26 * g.smear.blade() } else { 0. }]);
            self.submit(&arms.model, &figure.palette[..JOINTS * 3], DYE, eye, false, [0.; 3], [0.; 4]);
            self.wounded([0.; 4]);
        }
    }
}

/// Catching a sprint that was stopped dead (`Hero::braced`): seconds into the stance and out
/// of it, how far ahead and behind the two feet stand and how high the rear one is lifted on
/// its way back, in metres, how far the hips sit down and back in metres, and how far the back leans, in
/// radians.
const BRACE_IN: f32 = 0.08;
const BRACE_OUT: f32 = 0.50;
const BRACE_FEET: (f32, f32) = (0.40, 0.22);
const BRACE_LIFT: f32 = 0.07;
const BRACE_SIT: (f32, f32) = (0.10, 0.10);
const BRACE_LEAN: f32 = 0.20;
/// How much of the general lean and sink against a hard stop (`brake` in `Hero::pose`) is
/// left while that stance carries the stop, 0..1.
const HALT_EASE: f32 = 0.25;
/// Seconds over which that lean comes, and over which it goes again straight after.
const BRACE_EASE: (f32, f32) = (0.12, 0.36);
/// Seconds after the stop until the back leans and the arms have left the run, and how much
/// of the run the back and the arms give up for standing, 0..1.
const BRACE_BACK: (f32, f32) = (0.04, 0.6);
/// Pushing off from standing into a sprint (`Hero::kick`): seconds until it shows, how far the
/// body leans into it in radians and sinks in metres, how much farther back the rear foot
/// drives and how much higher and farther ahead the front foot comes, in metres.
const KICK_IN: f32 = 0.10;
/// Seconds the pace needs to get there after the key. Counted from then, or the first
/// picture of the step would already hold a third of it.
const KICK_WAIT: f32 = 0.03;
/// The pace in m/s above which it shows, and over how many m/s more it grows to its whole:
/// just above the fastest walk, which a sprint passes four hundredths of a second after the key.
const KICK_PACE: (f32, f32) = (5.05, 0.6);
const KICK_LEAN: f32 = 0.16;
const KICK_SINK: f32 = 0.02;
const KICK_DRIVE: f32 = 0.06;
const KICK_KNEE: f32 = 0.10;
/// The rear foot of the push-off presses against the floor instead of trailing in the air as
/// in the recording of a run at full pace: the height of an ankle that stands, in metres,
/// and how much of what it has above that is taken away.
const KICK_FLOOR: f32 = 0.10;
const KICK_PRESS: f32 = 0.75;
/// Until how many seconds after the start that foot stays flat on the floor, and over how
/// many more it comes off. And how far apart the ankles are at most in that first step, in
/// metres: a stride at full pace measures 1.2.
const KICK_PUSH: (f32, f32) = (0.11, 0.06);
const KICK_STRIDE: f32 = 0.85;
/// How far behind the hips the foot that stays on the floor can stand, in metres.
const KICK_REACH: f32 = 0.36;
/// How much of the deep lean of a hard push ahead is left while the first step shows, 0..1:
/// with all of it the hips were a third of a metre ahead of the feet and a hand lower.
const KICK_EASE: f32 = 0.40;
/// How far above the floor the ankle of a sliding body stays at least: a boot lying on its side.
const ANKLE_UP: f32 = 0.04;

/// Mix the arms of two poses once more, so that they never flip. The blade arm of a slide lies
/// half a circle away from where the arm of a runner is, and the usual mixing takes the short
/// way round: which way is short changes from one step to the next while the runner's arm
/// swings, and the hand jumped by 40 cm. Here both poses are counted from the arm at rest,
/// so the way round is always the same.
fn steady(out: &mut Pose, a: &Pose, b: &Pose, t: f32, rest: &Pose) {
    for i in Bone::L_ARM..Bone::L_LEG {
        let side = |q: Quat| {
            let dot: f32 = q.0.iter().zip(rest.turn[i].0).map(|(x, y)| x * y).sum();
            if dot < 0. { Quat(q.0.map(|x| -x)) } else { q }
        };
        let (qa, qb) = (side(a.turn[i]), side(b.turn[i]));
        let q: [f32; 4] = std::array::from_fn(|k| qa.0[k] * (1. - t) + qb.0[k] * t);
        // Two arms exactly opposite each other have no way in between. Leave what was mixed.
        if q.iter().map(|x| x * x).sum::<f32>() > 0.02 {
            out.turn[i] = Quat(q).unit();
        }
    }
}

/// Two poses mixed in three parts with a weight each: the legs, the hips with the place of
/// the body, and everything above them. Thighs and back are mixed as they stand in the room,
/// not as they hang on the hips, so that hips which tip early do not take them along.
fn staged(a: &Pose, b: &Pose, legs: f32, hips: f32, back: f32, rest: &Pose) -> Pose {
    let mut p = a.mix(b, back);
    steady(&mut p, a, b, back, rest);
    p.root = a.root * (1. - hips) + b.root * hips;
    p.turn[0] = a.turn[0].mix(b.turn[0], hips);
    let home = p.turn[0].inverse();
    let room = |bone: usize, t: f32| home.then(a.turn[0].then(a.turn[bone]).mix(b.turn[0].then(b.turn[bone]), t));
    p.turn[Bone::SPINE] = room(Bone::SPINE, back);
    for leg in [Bone::L_LEG, Bone::R_LEG] {
        p.turn[leg] = room(leg, legs);
        for i in leg + 1..leg + 4 {
            p.turn[i] = a.turn[i].mix(b.turn[i], legs);
        }
    }
    p
}

/// Both hands at once.
#[cfg(test)]
#[path = "together.rs"]
mod together;

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    /// Scancodes of the keys used below.
    const W: usize = 26;
    const D: usize = 7;
    const SHIFT: usize = 225;
    const CTRL: usize = 224;

    /// The player's files without a graphics card, and the vertices of the body.
    pub(super) fn hero() -> (Hero, Vec<Vertex>) {
        let clips = Library::parse(&assets::read("null_clips.nac"), &NAMES).unwrap();
        let model = |bytes: &[u8]| {
            let a = Avatar::read(bytes).unwrap();
            let body = Body { bind: a.bind, offset: a.offset, hip: a.hip, lift: a.lift };
            (Model { vao: 0, count: 0, maps: [0; 2], clothes: SUIT, lantern: None, body }, a.chains, a.vertices)
        };
        let (body, chains, skin) = model(&assets::read("suit.nac"));
        (Hero { body, arms: Some(arms::tests::arms().0), clips, chains: chains.try_into().ok().unwrap() }, skin)
    }
    pub(super) fn library() -> Library {
        Library::read(&assets::read("clips.nac")).unwrap()
    }
    pub(super) fn street() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.pitch = 0.;
        g
    }
    pub(super) fn hold(g: &mut Game, keys: &[usize], seconds: f32, mut each: impl FnMut(&Game)) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        for _ in 0..(seconds / DT) as usize {
            g.tick(DT, &down);
            each(g);
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn impulse_moves_the_palm_and_nothing_jumps() {
        let hero = hero().0;
        let arms = hero.arms.as_ref().unwrap();
        let (body, parents) = (&arms.body, arms.parents());
        let mut g = street();
        let rest = arms.pose(&g, None).pose;
        g.poise.aim = 1.;
        let (open, eye) = (arms.pose(&g, None).pose, arms.head());
        let palm = |t: f32, pull: bool| {
            let p = shove::shove(body, parents, &rest, &open, eye, 0., t, pull);
            body.bones(parents, &p)[Bone::L_ARM + 3].at - eye
        };
        // Back, out, and back again; the pull the other way round.
        assert!(palm(0.115, false).2 > palm(0.06, false).2 + 0.12);
        assert!(palm(0.115, false).2 > palm(0.16, false).2 + 0.03, "recoil: {:?} {:?}", palm(0.115, false), palm(0.16, false));
        assert!(palm(0.09, true).2 > palm(0.38, true).2 + 0.10);
        for pull in [false, true] {
            for i in 0..90 {
                let (a, b) = (palm(i as f32 / 120., pull), palm((i + 1) as f32 / 120., pull));
                assert!((a - b).len() < 0.09, "{pull} {i} {}", (a - b).len());
            }
            let home = body.bones(parents, &rest)[Bone::L_ARM + 3].at - eye;
            assert!((palm(shove::SHOVE, pull) - home).len() < 0.001);
        }
    }

    /// What is held disappears together with the fist around it.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_right_fist_is_around_what_it_holds() {
        let (hero, g) = (hero().0, street());
        let mut figure = Figure::default();
        hero.stand(&library(), &g, &mut figure);
        let [left, right] = figure.fists();
        let held = V(figure.hand[12], figure.hand[13], figure.hand[14]);
        assert!((right - held).len() < 0.2 && (left - held).len() > 0.3, "{left:?} {right:?} {held:?}");
    }

    /// The hologram spreads from the left hand of the unposed body (actor.frag).
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_veil_begins_at_the_left_hand() {
        let hero = hero().0;
        // The arms in front of the camera are bound in the same pose.
        for bind in [&hero.body.body.bind, &hero.arms.as_ref().unwrap().model.body.bind] {
            let hand = bind[Bone::L_ARM + 6].at;
            assert!((hand - V(0.63, 0.97, 0.13)).len() < 0.03, "{hand:?}");
        }
        assert!(include_str!("actor.frag").contains("length(local-vec3(.63,.97,.13))"));
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn damaged_player_files_are_rejected() {
        let file = assets::read("suit.nac");
        assert!(Avatar::read(&file[..file.len() - 1]).is_err());
        let clips = assets::read("null_clips.nac");
        assert!(Library::parse(&clips[..clips.len() - 1], &NAMES).is_err());
        // The guards' library has other clips in another order.
        assert!(Library::parse(&assets::read("clips.nac"), &NAMES).is_err());
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_lenses_turn_about_the_seat_they_were_built_on() {
        let skin = hero().1;
        let (at, axis) = TURRET_SEAT;
        assert!((axis.len() - 1.).abs() < 0.001);
        let rotor: Vec<V> = skin.iter().filter(|v| v.joints[0] as usize == TURRET).map(|v| V(v.position[0], v.position[1], v.position[2])).collect();
        assert!(rotor.len() > 200, "{} corners turn", rotor.len());
        // Off the axis and it would wobble out of its housing: the furthest corners are equally
        // far away on all sides, and nothing is further than the housing is wide.
        let mut reach = [0f32; 6];
        let up = (V(0., 1., 0.) - axis * axis.1).unit();
        let side = V(axis.1 * up.2 - axis.2 * up.1, axis.2 * up.0 - axis.0 * up.2, axis.0 * up.1 - axis.1 * up.0);
        for v in &rotor {
            let d = *v - at;
            let flat = d - axis * d.dot(axis);
            let turn = flat.dot(up).atan2(flat.dot(side)).rem_euclid(std::f32::consts::TAU);
            let slice = &mut reach[(turn / std::f32::consts::TAU * 6.) as usize % 6];
            *slice = slice.max(flat.len());
        }
        let (least, most) = (reach.iter().copied().fold(1., f32::min), reach.iter().copied().fold(0., f32::max));
        assert!(most < 0.030 && most - least < 0.003, "{reach:?}");
        // A corner that belongs to the turret and to the head as well would be torn in two.
        assert!(skin.iter().all(|v| v.joints[0] as usize == TURRET || (0..4).all(|k| v.weights[k] == 0 || v.joints[k] as usize != TURRET)));
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_shader_knows_every_material_of_the_suit() {
        // The list is in tools/suit_shapes.py and in suit.glsl. An old file in the folder with
        // the assets would show up here before anybody wonders about odd colours.
        let known = |code: u8| matches!(code, 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80);
        let odd = |skin: &[Vertex]| skin.iter().map(|v| v.tint[3]).find(|&c| !known(c));
        assert_eq!(odd(&hero().1), None, "suit.nac");
        let file = assets::read("suit_arms.nac");
        let arms = AvatarOf::<{ arms::JOINTS }>::read(&file).unwrap();
        assert_eq!(odd(&arms.vertices), None, "suit_arms.nac");
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn from_afar_the_suit_costs_half_and_keeps_its_lights() {
        let file = assets::read("suit.nac");
        let a = Avatar::read(&file).unwrap();
        let coarse = coarse(&a);
        // The broken line across the mask is what one knows the player by, so no light goes out.
        let lit = |mesh: &[u32]| mesh.chunks_exact(3).filter(|t| matches!(a.vertices[t[0] as usize].tint[3], 70 | 80)).count();
        assert!(lit(&coarse) > 100 && lit(&coarse) == lit(&a.indices), "{} of {} are lit", lit(&coarse), lit(&a.indices));
        assert!(coarse.len() * 2 < a.indices.len(), "{} of {}", coarse.len() / 3, a.indices.len() / 3);
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn planted_feet_stay_put_at_every_pace() {
        let (hero, _) = hero();
        let lib = library();
        for keys in [&[W][..], &[W, SHIFT], &[W, CTRL]] {
            let mut g = street();
            hold(&mut g, keys, 0.7, |_| {});
            let start = g.b.p;
            let (mut slip, mut last) = (0., None);
            hold(&mut g, keys, 0.8, |g| {
                let bones = hero.body.body.bones(&hero.clips.parents, &hero.pose(&lib, g, 0.));
                let turn = Quat::yaw(hero.heading(g));
                let (l, r) = (bones[Bone::L_LEG + 3].at, bones[Bone::R_LEG + 3].at);
                let left = l.1 < r.1;
                let toe = if left { l } else { r };
                let at = (g.b.p + turn.rotate(toe)).flat();
                if let Some((side, before)) = last {
                    if side == left && toe.1 < 0.035 {
                        slip += (at - before).len();
                    }
                }
                last = Some((left, at));
            });
            let way = (g.b.p - start).len();
            assert!(way > 1.5 && slip < way * 0.12, "{keys:?}: {slip} m on {way} m");
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn body_and_coat_hold_together_in_every_move() {
        let (hero, _) = hero();
        let lib = library();
        let mut g = street();
        let mut figure = Figure::default();
        let mut n = 0;
        let mut check = |g: &Game| {
            n += 1;
            if n % 3 > 0 {
                return;
            }
            hero.stand(&lib, g, &mut figure);
            for (i, row) in figure.palette.iter().enumerate() {
                let size = V(row[0], row[1], row[2]).len();
                let whole = i / 3 == WEAPON && size > 0.3;
                assert!(whole || (size - 1.).abs() < 2e-3, "slot {} is {size}", i / 3);
            }
            for (chain, bind) in figure.coat.at.iter().zip(&hero.chains) {
                for l in 0..LINKS {
                    let (now, cut) = (chain[l + 1] - chain[l], bind[l + 1] - bind[l]);
                    assert!((now.len() - cut.len()).abs() < 0.002, "cloth stretched");
                    assert!(chain[l + 1].len() < 2.5, "cloth flew away");
                }
            }
        };
        hold(&mut g, &[W], 0.5, &mut check);
        hold(&mut g, &[W, D, SHIFT], 0.5, &mut check);
        hold(&mut g, &[W, SHIFT, CTRL], 0.4, &mut check);
        hold(&mut g, &[CTRL], 0.3, &mut check);
        hold(&mut g, &[44], 0.4, &mut check);
        g.attack(true);
        hold(&mut g, &[], 0.5, &mut check);
        g.aim = true;
        g.pitch = 1.2;
        hold(&mut g, &[], 0.3, &mut check);
        g.aim = false;
        g.guard_up(true);
        g.pitch = -1.2;
        g.yaw = 2.5;
        hold(&mut g, &[], 0.4, &mut check);
        // A Glitch is a jump in space. The coat must not be dragged along.
        g.b.p = g.b.p + V(9., 3., 0.);
        hold(&mut g, &[], 0.6, &mut check);
    }

    /// Lying across somebody on the street, the coat is still on the hips and along the legs.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_coat_rolls_over_with_the_player() {
        let (hero, _) = hero();
        let lib = library();
        let mut g = crate::finisher::tests::above(4.5);
        assert!(g.pounce(false));
        let mut figure = Figure::default();
        let (mut last, mut seen) = (None, 0);
        for _ in 0..400 {
            g.tick(1. / 120., &[0; 512]);
            hero.stand(&lib, &g, &mut figure);
            // Where the skeleton takes a point near the belt, and where the coat begins.
            let place = |slot: usize, q: V| {
                let row = |k: usize| { let m = figure.palette[slot * 3 + k]; m[0] * q.0 + m[1] * q.1 + m[2] * q.2 + m[3] };
                V(row(0), row(1), row(2))
            };
            for (c, chain) in hero.chains.iter().enumerate() {
                let gap = (place(SLOTS + c * LINKS, chain[0]) - place(0, chain[0])).len();
                assert!(gap < 0.02, "the coat hangs {gap} m beside the hips");
            }
            if let Some(f) = g.rolling().filter(|f| (0.3..0.8).contains(&f.t)) {
                seen += 1;
                let hem = figure.coat.at.iter().map(|c| c[LINKS].1).fold(f32::MIN, f32::max);
                assert!(hem < 0.85, "the coat stands up {hem} m at {}", f.t);
            }
            last = g.finish.map(|f| f.t).or(last);
        }
        assert!(seen > 30 && last.is_some(), "{seen} {last:?}");
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn soles_touch_the_ground_and_never_sink() {
        let (hero, skin) = hero();
        let lib = library();
        let lowest = |f: &Figure| {
            let mut low = f32::MAX;
            for v in &skin {
                let [x, y, z] = v.position;
                low = low.min(
                    (0..4)
                        .map(|k| {
                            let m = f.palette[v.joints[k] as usize * 3 + 1];
                            (m[0] * x + m[1] * y + m[2] * z + m[3]) * v.weights[k] as f32 / 255.
                        })
                        .sum::<f32>(),
                );
            }
            low
        };
        for (keys, float) in [(&[][..], 0.02), (&[W], 0.10), (&[W, SHIFT], 0.11), (&[W, CTRL], 0.03)] {
            let mut g = street();
            let mut figure = Figure::default();
            let (mut n, mut best) = (0, f32::MAX);
            hold(&mut g, keys, 1.2, |g| {
                n += 1;
                if n > 60 && n % 6 == 0 {
                    hero.stand(&lib, g, &mut figure);
                    let low = lowest(&figure) - g.b.p.1;
                    assert!((-0.045..float).contains(&low), "{keys:?}: {low}");
                    best = best.min(low.abs());
                }
            });
            assert!(best < 0.02, "{keys:?} never lands: {best}");
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_blade_is_sheathed_until_it_is_needed() {
        let (hero, _) = hero();
        let lib = library();
        let mut g = street();
        hold(&mut g, &[], 0.3, |_| {});
        let place = |g: &Game| {
            let bones = hero.body.body.bones(&hero.clips.parents, &hero.pose(&lib, g, 0.));
            let (blade, size) = hero.razor(g, &bones);
            (blade.at, bones[Bone::R_HAND].at, size)
        };
        let (blade, _, size) = place(&g);
        // On the back, whole, with the handle near the right shoulder.
        assert!(blade.2 < -0.1 && blade.1 > 1.3 && size == 1.);
        g.attack(true);
        hold(&mut g, &[], 0.25, |_| {});
        let (blade, hand, _) = place(&g);
        assert!((blade - hand).len() < 0.12);
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn first_person_arms_follow_the_view() {
        let (hero, _) = hero();
        let arms = hero.arms.as_ref().unwrap();
        let mut g = street();
        let mut figure = Figure::default();
        hold(&mut g, &[], 0.3, |_| {});
        for (yaw, pitch) in [(0., 0.), (1., 0.9), (-2.4, -1.3)] {
            (g.yaw, g.pitch) = (yaw, pitch);
            let eye = g.eye();
            hero.raise(arms, &g, eye, &mut figure);
            for m in [figure.blade, figure.launcher] {
                let at = V(m[12], m[13], m[14]) - eye;
                let ahead = at.dot(g.dir());
                assert!((0.02..0.8).contains(&ahead) && at.len() < 0.9, "{at:?}");
            }
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_launcher_shows_its_lights_and_shots_leave_from_it() {
        let (hero, _) = hero();
        let arms = hero.arms.as_ref().unwrap();
        let mut g = street();
        let mut figure = Figure::default();
        hold(&mut g, &[], 0.3, |_| {});
        for (yaw, pitch) in [(0., 0.), (2.1, 0.6)] {
            (g.yaw, g.pitch) = (yaw, pitch);
            hero.raise(arms, &g, g.eye(), &mut figure);
            let m = figure.launcher;
            let (out, ahead) = (V(m[4], m[5], m[6]), V(m[8], m[9], m[10]));
            let wrist = V(m[12], m[13], m[14]);
            // The palm side is turned to the eye, the barrel away from it.
            assert!(out.dot((g.eye() - wrist).unit()) > 0.4, "{out:?}");
            assert!(ahead.dot(g.dir()) > 0.7, "{ahead:?}");
            let barrel = arsenal::MUZZLE;
            let end = wrist + out * barrel.1 + ahead * barrel.2;
            assert!((g.muzzle() - end).len() < 0.13, "{:?} {end:?}", g.muzzle() - end);
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_trail_of_a_shot_starts_at_the_port() {
        let (hero, _) = hero();
        let mut g = street();
        let mut figure = Figure::default();
        hold(&mut g, &[], 0.3, |_| {});
        g.attack(false);
        hold(&mut g, &[], 0.03, |_| {});
        hero.raise(hero.arms.as_ref().unwrap(), &g, g.eye(), &mut figure);
        let m = figure.launcher;
        let port = V(m[12], m[13], m[14]) + V(m[4], m[5], m[6]) * arsenal::MUZZLE.1 + V(m[8], m[9], m[10]) * arsenal::MUZZLE.2;
        // Places on the screen, in half its height. The arms are seen through a lens of
        // their own, see SLOPE in render.rs.
        let (d, r) = (g.dir(), g.right());
        let spot = |p: V, slope: f32| {
            let p = p - g.eye();
            let k = p.dot(d) * slope;
            (p.dot(r) / k, p.dot(armor::cross(r, d)) / k)
        };
        let world = (Settings::default().fov.to_radians() * 0.5).tan();
        let (hand, trail) = (spot(port, 0.58), spot(g.muzzle(), world));
        let off = (hand.0 - trail.0).hypot(hand.1 - trail.1);
        assert!(off < 0.2, "Game::muzzle in combat.rs should be at {hand:?} on the screen, not at {trail:?}");
        // Seen from outside it is simply where the port of the body is, however high it aims.
        for pitch in [-0.4, 0., 0.4] {
            let mut g = street();
            (g.third, g.pitch) = (true, pitch);
            hold(&mut g, &[], 0.4, |_| {});
            g.fire();
            hold(&mut g, &[], 0.075, |_| {});
            hero.stand(&library(), &g, &mut figure);
            let m = figure.launcher;
            let port = V(m[12], m[13], m[14]) + V(m[4], m[5], m[6]) * arsenal::MUZZLE.1 + V(m[8], m[9], m[10]) * arsenal::MUZZLE.2;
            let gap = g.muzzle() - port;
            let (d, r) = (g.dir(), g.right());
            assert!(gap.len() < 0.16, "at {pitch} the port is {:.2} ahead, {:.2} right, {:.2} up of the muzzle", -gap.dot(d), -gap.dot(r), -gap.dot(armor::cross(r, d)));
            assert!(V(m[8], m[9], m[10]).dot(d) > 0.9, "at {pitch} the arm points {:?}", V(m[8], m[9], m[10]));
        }
    }

    #[test]
    fn choosing_a_round_turns_the_magazine_and_the_wrist() {
        let mut g = street();
        g.cycle(1);
        assert_eq!(g.poise.drum, 1.);
        hold(&mut g, &[], 0.5, |_| {});
        assert!(g.poise.drum < 0.01 && g.poise.look > 0.9);
        hold(&mut g, &[], 1.5, |_| {});
        assert!(g.poise.look < 0.01);
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_blade_drags_behind_and_snaps_out() {
        let (hero, _) = hero();
        let arms = hero.arms.as_ref().unwrap();
        let mut g = street();
        let mut figure = Figure::default();
        hold(&mut g, &[], 0.3, |g| hero.raise(arms, g, g.eye(), &mut figure));
        assert!(figure.sway.at.len() < 0.01 && figure.folded() == [0.; 3]);
        // Turning right leaves the blade behind on the left. It calms down again.
        let mut most: f32 = 0.;
        for _ in 0..24 {
            g.yaw += 0.03;
            hold(&mut g, &[], DT * 1.5, |g| hero.raise(arms, g, g.eye(), &mut figure));
            most = most.max(figure.sway.at.0);
        }
        assert!((0.02..0.3).contains(&most), "{most}");
        hold(&mut g, &[], 1.5, |g| hero.raise(arms, g, g.eye(), &mut figure));
        assert!(figure.sway.at.len() < 0.01);
        // Hands full: folded. Hands free: out within a quarter of a second.
        g.held = g.bits.first().copied();
        hold(&mut g, &[], 0.1, |g| hero.raise(arms, g, g.eye(), &mut figure));
        assert!(figure.folded()[2] > 0.3);
        g.held = None;
        hold(&mut g, &[], 0.3, |g| hero.raise(arms, g, g.eye(), &mut figure));
        assert_eq!(figure.folded(), [0.; 3]);
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_hand_on_a_rung_is_where_the_rung_is() {
        let (hero, _) = hero();
        let arms = hero.arms.as_ref().unwrap();
        let bind = &arms.body.bind;
        for id in [0, 1, 8] {
            let r = &pipes::ROUTES[id];
            let mut g = street();
            g.b = body(r.hang(r.foot.1 + 1.) + r.out * 0.1);
            (g.yaw, g.pitch) = ((-r.out.0).atan2(r.out.2), 0.2);
            hold(&mut g, &[W], 0.6, |_| {});
            let mut figure = Figure::default();
            let mut worst: f32 = 0.;
            for keys in [&[W][..], &[22], &[]] {
                hold(&mut g, keys, 1.5, |g| {
                    hero.raise(arms, g, g.sight().0, &mut figure);
                    for (hand, arm) in [LEFT, RIGHT].into_iter().enumerate() {
                        let Some(grip) = g.grips(hand)[0].filter(|grip| grip.w >= 1.) else { continue };
                        let m = &figure.palette[(arm + 3) * 3..];
                        let p = bind[arm + 3].at;
                        let row = |i: usize| m[i][0] * p.0 + m[i][1] * p.1 + m[i][2] * p.2 + m[i][3];
                        let miss = (V(row(0), row(1), row(2)) - grasp::wrist(bind, arm, &grip).at).len();
                        worst = worst.max(miss);
                    }
                });
            }
            assert!(worst < 0.05, "{id}: {worst} m off");
        }
    }

    /// `cargo test --release -- --ignored --nocapture posing_time`
    #[test]
    #[ignore]
    fn posing_time() {
        let (hero, _) = hero();
        let raised = hero.arms.as_ref().unwrap();
        let lib = library();
        let mut g = street();
        let mut figure = Figure::default();
        let (mut body, mut arms, mut n) = (0., 0., 0.);
        hold(&mut g, &[W], 2., |g| {
            let start = std::time::Instant::now();
            hero.stand(&lib, g, &mut figure);
            let middle = std::time::Instant::now();
            hero.raise(raised, g, g.eye(), &mut figure);
            body += (middle - start).as_secs_f64();
            arms += middle.elapsed().as_secs_f64();
            n += 1.;
        });
        println!("body {:.1} us, arms {:.1} us", body / n * 1e6, arms / n * 1e6);
    }

    /// The legs as they are drawn: ankles and hips of both sides, z ahead of the body.
    fn legs(hero: &Hero, lib: &Library, g: &Game) -> [Frame; BONES] {
        let body = &hero.body.body;
        let mut bones = body.bones(&hero.clips.parents, &hero.pose(lib, g, 0.));
        let turn = Quat::yaw(hero.heading(g));
        body.plant(&mut bones, &level().nav, &g.motion, g.b.p + Y * g.motion.trail, turn, 1., g.b.p.1);
        hero.planted(g, &mut bones);
        hero.driven(g, &mut bones);
        bones
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn a_sprint_begins_with_a_step_and_not_with_a_split() {
        let (hero, _) = hero();
        let lib = library();
        let mut g = street();
        hold(&mut g, &[], 0.3, |_| {});
        // A row for each picture of 1/60 s: how far apart the ankles are, and how high the hips.
        let mut n = 0;
        let mut rows = Vec::new();
        let mut row = |g: &Game| {
            n += 1;
            if n % 2 == 0 {
                let b = legs(&hero, &lib, g);
                rows.push(((b[Bone::L_LEG + 2].at.2 - b[Bone::R_LEG + 2].at.2).abs(), b[0].at.1));
            }
        };
        hold(&mut g, &[W, SHIFT], 0.9, &mut row);
        hold(&mut g, &[], 0.6, &mut row);
        let stride = rows[30..54].iter().map(|r| r.0).fold(0., f32::max);
        for i in 1..20 {
            // Later the legs pass each other, which opens them as fast as a run does.
            let (gap, hips) = rows[i];
            assert!(gap <= stride, "picture {i}: {gap} m apart, a stride at full pace is {stride}");
            assert!(i > 8 || gap - rows[i - 1].0 < 0.35, "picture {i}: the legs fly open, {} to {gap}", rows[i - 1].0);
            assert!(i > 8 || rows[0].1 - hips < 0.09, "picture {i}: the hips drop to {hips}");
        }
        // Stopping, the feet come together without a pause: from a quarter of a second after
        // the key they are closer in every twentieth of a second.
        for i in [69, 72, 75] {
            assert!(rows[i + 3].0 < rows[i].0 - 0.02, "picture {i}: the stance is held, {} then {}", rows[i].0, rows[i + 3].0);
        }
    }
}

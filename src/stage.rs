//! `--cast`: photographs the characters for visual checks.
//!
//! `--benchmark --crowd` measures the same renderer with 25 people on screen.
//!
//! Each shot places a few [`Actor`]s on the street at the start of the level,
//! plays them for a while at the normal simulation rate, and writes one raw
//! 1280x720 RGBA frame named cast<N>.rgba to the current directory.
use super::*;
use crate::motion::{Act, Life, Look, Motion};

/// Something to walk for the camera. Everybody else walks on the spot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Drill {
    #[default]
    None,
    /// Stand, set off, stop again.
    Start,
    /// Turn round on the spot, by a little and by a lot.
    Spot,
    /// Round a corner, as somebody on patrol does.
    Corner,
    /// From standing to a run and back to walking.
    Rush,
}

/// A character to draw. The simulation can fill `Targets::actors` with these.
pub(super) struct Actor {
    pub look: Look,
    pub motion: Motion,
    /// Position of the feet.
    pub p: V,
    pub facing: V,
    /// Casts a shadow but stays out of the picture.
    pub hidden: bool,
    /// Where they bleed, see `Cast::wounded`.
    pub wound: [f32; 4],
    /// What somebody on the stage has to walk (folk.rs), and for how long already.
    pub drill: (Drill, f32),
    pub pace: V,
}

impl Actor {
    /// Lying over the player's shoulder.
    pub fn slung(&self) -> bool {
        self.motion.act == Act::Slung
    }
}

/// Whether a guard entry has a human body. Drones and turrets are machines and
/// keep their own geometry.
pub(super) fn is_person(b: &Guard) -> bool {
    !matches!(b.role, Role::Drone | Role::Turret)
}

/// Everyone in the mission who should be drawn as a person this frame. `seen` says
/// whether the player's own body is in the picture.
pub(super) fn people(g: &Game, seen: bool) -> Vec<Actor> {
    let ahead = g.dir().flat().unit();
    g.guards
        .iter()
        .enumerate()
        .filter(|(_, b)| is_person(b))
        .map(|(i, b)| {
            let mut actor = Actor {
                drill: Default::default(),
                pace: O,
                look: b.look,
                motion: b.motion,
                p: b.b.p,
                facing: b.face,
                hidden: false,
                wound: g.wound_on(i),
            };
            // Whoever the player holds has to touch the player. The rules only keep
            // them close, so place them exactly for the picture.
            if g.carry == Some(i) {
                actor.motion = Motion { trail: g.motion.trail, ..still(Act::Slung, g.poise.clock) };
                actor.p = g.b.p;
                actor.facing = ahead;
                if !seen {
                    // Through the player's eyes there is a leg at the edge of the picture,
                    // under the left hand. It comes up into view when somebody is lifted,
                    // and farther up just before they are thrown.
                    let (up, _) = g.poise.throw();
                    let lifted = g.poise.carry * g.poise.carry * (3. - 2. * g.poise.carry);
                    let rest = Y * -0.045 - ahead * 0.04;
                    actor.p = actor.p - rest * (1. - up) - Y * (0.5 * (1. - lifted) + 0.62 * g.low) + shoulder(g);
                }
            } else if g.poise.victim == Some(i) {
                let w = g.poise.grab;
                let own = b.motion;
                // Everything else stays theirs: weapon, stride and feet let go of them bit by bit.
                // The rules let them stagger from the first moment on. The picture goes straight
                // from what they did before to the hold, or they would jump into a third pose.
                let (last, last_time) = if own.act == Act::Stagger { (own.last, own.last_time) } else { (own.act, own.time) };
                actor.motion = Motion { act: Act::Held, time: g.poise.clock, last, last_time, blend: w, trail: 0., ..own };
                // Through the player's eyes a head this close would fill the view and hide the
                // arms. The eyes cannot lean back instead: there may be a wall behind them.
                let reach = if seen { HOLD } else { HOLD + 0.27 };
                actor.p = b.b.p + (g.b.p + ahead * reach - b.b.p) * w;
                actor.facing = (b.face + (ahead - b.face) * w).unit();
            } else if let Some(d) = g.drooping(i) {
                actor.motion.trail = 0.;
                if !seen && g.poise.hurled < 0.3 && g.limp(i).is_some_and(|l| l.from.is_some()) {
                    // It must not hide everything while it passes the eyes.
                    let t = 1. - g.poise.hurled / 0.3;
                    actor.p = actor.p + shoulder(g) * (t * t * (3. - 2. * t));
                }
                actor.motion.limp = Some(d);
                actor.motion.dying = g.last(i);
            }
            // Everybody has habits of their own, and some notice who comes by (habit.rs).
            let held = actor.motion.act == Act::Held && b.motion.act != Act::Held;
            let own = b.motion.life.mood;
            actor.motion.life = Life {
                who: (i % 255) as u8 + 1,
                mood: if held { [0, own[(b.motion.act == Act::Stagger) as usize]] } else { own },
                guest: (b.civilian() && b.mind == Mind::Routine && g.cloak <= 0.).then_some(g.b.p + Y * 1.6),
                alarm: match b.mind {
                    Mind::Combat | Mind::Search => 1.,
                    Mind::Suspicious | Mind::Investigate => 0.6,
                    _ => 0.,
                },
            };
            actor
        })
        .collect()
}
/// Remembers who is behind a wall, so that nobody is drawn for nothing. Looking
/// takes longer than drawing would for some, so each person is checked only every
/// few frames, in turns. `in_sight` allows for the steps made in between.
#[derive(Default)]
pub(super) struct Lookout {
    seen: Vec<bool>,
    eye: V,
    frame: usize,
    /// The walls and floors big enough to hide a whole person.
    walls: Vec<Block>,
}
impl Lookout {
    const TURNS: usize = 6;
    /// Call once per frame with the camera's place.
    pub fn look(&mut self, g: &Game, eye: V, people: &[Actor]) {
        // After a jump of the camera nothing from before counts.
        let fresh = self.seen.len() != people.len() || (eye - self.eye).len() > 0.6;
        self.eye = eye;
        self.frame += 1;
        self.seen.resize(people.len(), true);
        // Doors and lifts move, so the list is made again a few times per second.
        if fresh || self.frame.is_multiple_of(Self::TURNS * 2) {
            self.walls.clear();
            self.walls.extend(g.w.iter().filter(|b| {
                !b.kind.clear() && b.h.0.max(b.h.2) > 1. && (b.h.1 > 0.9 || b.h.0.min(b.h.2) > 0.9)
            }));
            // Close ones first: they hide the most, and one is enough.
            let far = |b: &Block| {
                let d = (b.p - eye).abs() - b.h;
                V(d.0.max(0.), d.1.max(0.), d.2.max(0.)).len()
            };
            self.walls.sort_by_cached_key(|b| (far(b) * 100.) as i32);
        }
        for (i, a) in people.iter().enumerate() {
            if fresh || (i + self.frame).is_multiple_of(Self::TURNS) {
                let far = (a.p - eye).len();
                self.seen[i] = far < 9. || far < 90. && in_sight(&self.walls, eye, a.p);
            }
        }
    }
    pub fn sees(&self, i: usize) -> bool {
        self.seen.get(i).copied().unwrap_or(true)
    }
}
/// Could any part of a person at `p` be seen from `eye`? Tries points a little
/// outside the body, so that nobody pops up late behind a corner.
fn in_sight(walls: &[Block], eye: V, p: V) -> bool {
    let to = (p - eye).flat().unit();
    let side = V(-to.2, 0., to.0) * 0.8;
    [Y * 2.1, Y * 1.3 + side, Y * 1.3 - side, Y * 0.2 + side, Y * 0.2 - side, Y * 0.9]
        .into_iter()
        .any(|q| clear(walls, eye, p + q))
}
/// Where a body on the shoulder is shown to the player, compared to where it really is:
/// a little further down, to the left and ahead, or it would fill half of the picture.
/// Looking up or down takes it along, because the hand that holds it moves with the view.
fn shoulder(g: &Game) -> V {
    let (right, ahead) = (g.right(), g.dir().flat().unit());
    let (sin, cos) = g.pitch.sin_cos();
    // The thigh under the hand, seen from the eyes.
    let (down, far) = (-0.20, 0.30);
    let tilt = Y * (down * cos + far * sin - down) + ahead * (far * cos - down * sin - far);
    // Looking up, the hips behind that thigh would come into view. Out of the way with them.
    let high = sin.max(0.);
    ahead * 0.12 - right * (0.15 + 0.10 * high) - Y * (0.03 + 0.26 * high) + tilt
}
/// How far in front of the player somebody in a sleeper hold stands.
const HOLD: f32 = 0.34;

/// An act that has been going on for a while.
fn still(act: Act, time: f32) -> Motion {
    Motion { act, last: act, time, last_time: time, blend: 1., ..Motion::default() }
}

/// 25 people in view of the benchmark camera, for `--benchmark --crowd`.
pub(super) fn crowd() -> Vec<Actor> {
    const LOOKS: [Look; 9] = [
        Look::Guard,
        Look::Civilian(0),
        Look::Enforcer,
        Look::Executive(1),
        Look::Marksman,
        Look::Scientist(0),
        Look::Voss,
        Look::Warden,
        Look::Civilian(1),
    ];
    const ACTS: [Act; 4] = [Act::Walk, Act::Idle, Act::Aim, Act::Run];
    (0..25)
        .map(|i| {
            let mut motion = Motion::default();
            motion.set(ACTS[i % ACTS.len()]);
            for _ in 0..60 + i * 7 {
                motion.advance(Z * 0.012, Z, 1. / 120.);
            }
            Actor {
                drill: Default::default(),
                pace: O,
                look: LOOKS[i % LOOKS.len()],
                motion,
                p: V((i % 5) as f32 * 1.7 - 3.4, 0., (i / 5) as f32 * 1.6 + 7.),
                facing: Z,
                hidden: false,
                wound: [0.; 4],
            }
        })
        .collect()
}

/// One frame to capture.
struct Shot {
    /// Camera position, and the point it looks at.
    eye: V,
    look_at: V,
    /// Who to show, what they do, where they stand and which way they face.
    actors: Vec<(Look, Act, V, V)>,
    /// Seconds of the act to play first, and the walking speed in m/s.
    seconds: f32,
    speed: f32,
}

/// Actors start with an idle second, so every shot also exercises a real fade.
fn play(shot: &Shot) -> Vec<Actor> {
    const DT: f32 = 1. / 120.;
    shot.actors
        .iter()
        .map(|&(look, act, p, facing)| {
            let mut motion = Motion::default();
            for _ in 0..120 {
                motion.advance(O, facing, DT);
            }
            motion.set(act);
            for _ in 0..(shot.seconds / DT) as usize {
                motion.advance(facing * (shot.speed * DT), facing, DT);
            }
            Actor {
                drill: Default::default(),
                pace: O,
                look,
                motion,
                p,
                facing,
                hidden: false,
                wound: [0.; 4],
            }
        })
        .collect()
}

/// The pictures to take: lineups first, then one for each act.
fn shots() -> Vec<Shot> {
    use Act::*;
    use Look::*;
    let line = |looks: &[Look], act: Act, gap: f32| -> Vec<(Look, Act, V, V)> {
        let mid = (looks.len() as f32 - 1.) * 0.5;
        looks
            .iter()
            .enumerate()
            .map(|(i, &l)| (l, act, V((i as f32 - mid) * gap, 0., 14.2), Z))
            .collect()
    };
    let shot = |eye: V, look_at: V, actors, seconds, speed| Shot {
        eye,
        look_at,
        actors,
        seconds,
        speed,
    };
    let civil = [
        Voss,
        Executive(0),
        Executive(1),
        Scientist(0),
        Scientist(1),
        Civilian(0),
        Civilian(1),
        Civilian(2),
    ];
    let guards = [
        Guard,
        Enforcer,
        Marksman,
        Warden,
        Technician,
        Worker(0),
        Subject(0),
    ];
    let wide = V(0., 1.35, 17.6);
    let mid = V(0., 0.95, 14.2);
    let solo = |look: Look, act: Act, facing: V| vec![(look, act, V(0., 0., 14.2), facing.unit())];
    let quarter = V(0.55, 0., 0.85);
    vec![
        shot(wide, mid, line(&civil, Idle, 0.72), 2., 0.),
        shot(wide, mid, line(&guards, Idle, 0.85), 2., 0.),
        shot(
            V(0., 1.5, 15.3),
            V(0., 1.45, 14.2),
            solo(Voss, Idle, Z),
            1.,
            0.,
        ),
        shot(
            V(-0.9, 1.5, 15.9),
            V(0., 1.1, 14.2),
            solo(Guard, Aim, quarter),
            1.5,
            0.,
        ),
        shot(
            V(2.6, 1.2, 14.9),
            mid,
            line(&[Guard, Civilian(1), Voss], Walk, 1.1),
            1.3,
            1.4,
        ),
        shot(
            V(2.6, 1.2, 14.9),
            mid,
            line(&[Guard, Executive(1), Enforcer], Run, 1.2),
            1.3,
            3.2,
        ),
        shot(
            wide,
            mid,
            line(&[Guard, Voss, Civilian(0), Scientist(1)], Fall, 1.5),
            2.,
            0.,
        ),
        shot(
            wide,
            mid,
            line(&[Guard, Voss, Civilian(0), Scientist(1)], Fall, 1.5),
            0.6,
            0.,
        ),
        shot(
            wide,
            mid,
            line(
                &[Civilian(1), Scientist(0), Subject(0), Executive(0)],
                Cower,
                1.,
            ),
            2.,
            0.,
        ),
        shot(
            wide,
            mid,
            line(&[Executive(1), Voss, Civilian(2), Guard], Sit, 1.),
            2.,
            0.,
        ),
        shot(
            wide,
            mid,
            line(&[Guard, Civilian(2), Warden], Sneak, 1.2),
            1.1,
            1.1,
        ),
        shot(
            wide,
            mid,
            line(&[Scientist(1), Technician, Voss, Executive(1)], Work, 1.),
            1.7,
            0.,
        ),
        shot(
            wide,
            mid,
            line(&[Technician, Worker(1), Scientist(0)], Repair, 1.),
            4.,
            0.,
        ),
        shot(
            wide,
            mid,
            line(&[Guard, Enforcer, Warden], Strike, 1.4),
            Act::STRIKE_HIT,
            0.,
        ),
        shot(
            wide,
            mid,
            line(&[Guard, Voss, Enforcer], Stagger, 1.4),
            0.14,
            0.,
        ),
        shot(
            V(1.2, 1.5, 12.3),
            V(0., 1.1, 14.2),
            line(&[Guard, Enforcer, Marksman], Alert, 0.95),
            1.,
            0.,
        ),
        shot(
            V(0.5, 1.62, 15.0),
            V(0., 1.55, 14.2),
            solo(Guard, Idle, Z),
            1.,
            0.,
        ),
        shot(
            V(0., 1.5, 15.2),
            V(0., 1.45, 14.2),
            solo(Executive(1), Talk, Z),
            1.6,
            0.,
        ),
    ]
}

/// Render every shot and write it to disk.
pub(super) unsafe fn capture(win: Ptr, id: u32, model: u32, post: u32, scene: &Scene) {
    let mut g = Game::new();
    g.menu = false;
    g.guards.truncate(1); // The mission code expects Voss to exist.
    let mut targets = Targets {
        photo: true,
        staged: true,
        ..Targets::default()
    };
    for (i, shot) in shots().iter().enumerate() {
        targets.actors = play(shot);
        let view = (shot.look_at - shot.eye).unit();
        g.yaw = view.0.atan2(-view.2);
        g.pitch = view.1.asin();
        g.b.p = shot.eye - Y * 1.62; // The camera sits 1.62 m above the feet.
        g.clock = i as f32 * 0.4;
        let (mut w, mut h) = (0, 0);
        SDL_GL_GetDrawableSize(win, &mut w, &mut h);
        draw(&mut targets, &g, &View::default(), w, h, id, post, model, scene);
        assert_eq!(glGetError(), 0, "GL error while drawing the cast");
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
        std::fs::write(format!("cast{i}.rgba"), pixels).unwrap();
        SDL_GL_SwapWindow(win);
    }
    // The player from all sides and in every act.
    portrait::capture(win, id, model, post, scene, &[]);
}

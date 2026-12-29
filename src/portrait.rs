//! Portraits of the player, for visual checks. Part of `--tour` and `--cast`.
//!
//! Every shot plays a short scene with real key presses, so what is seen here is
//! what the game does: the same physics, timers and fades. The pictures are named
//! tour-hero-<name>.rgba (seen from outside) and tour-hands-<name>.rgba (through
//! the player's eyes). `python3 tools/tour.py OUTPUT hero hands` takes them all.
use super::*;

/// Scancodes of the keys used below.
const W: usize = 26;
const S: usize = 22;
const D: usize = 7;
const SHIFT: usize = 225;
const CTRL: usize = 224;
const SPACE: usize = 44;
/// A lit piece of the street with room to run north, away from the camera of the
/// other tour pictures. People are kept out of it.
const SPOT: V = V(0., 0., 14.);

/// Where to start for a longer run.
const RUN_UP: V = V(0., 0., 20.);

/// Where the camera is, seen from the player.
#[derive(Clone, Copy)]
struct From {
    /// Degrees around the player: 0 in front, 90 on their left, 180 behind.
    around: f32,
    distance: f32,
    /// Height of the camera, and of the point it looks at, above the feet.
    height: f32,
    target: f32,
}
const fn from(around: f32, distance: f32, height: f32, target: f32) -> From {
    From { around, distance, height, target }
}

struct Shot {
    name: &'static str,
    /// Nothing: look through the player's own camera.
    camera: Option<From>,
    /// Vertical field of view in degrees.
    fov: f32,
    /// What happens before the picture is taken.
    play: fn(&mut Scenery),
}

/// The mission during a shot, and what is needed to let the coat swing along.
struct Scenery<'a> {
    g: Game,
    scene: &'a Scene,
    targets: &'a mut Targets,
}

impl Scenery<'_> {
    /// Hold some keys for a while.
    fn hold(&mut self, keys: &[usize], seconds: f32) {
        let mut down = [0; 512];
        for &k in keys {
            down[k] = 1;
        }
        for i in 0..(seconds * 120.).round() as usize {
            // Nobody sees the player, so nobody interferes.
            self.g.cloak = 9.;
            self.g.tick(1. / 120., &down);
            if let (0, Some(cast)) = (i % 2, &self.scene.cast) {
                cast.pose_player(&self.g, &mut self.targets.figure);
            }
        }
    }
    /// Put the first guard in front of the player, looking the same way.
    fn guard(&mut self, ahead: f32) {
        let g = &mut self.g;
        let f = g.dir().flat().unit();
        g.guards[1].b.p = g.b.p + f * ahead;
        g.guards[1].face = f;
    }
}

/// Shots of the whole body.
fn outside() -> Vec<Shot> {
    let shot = |name, camera, play| Shot { name, camera: Some(camera), fov: 44., play };
    let stand: fn(&mut Scenery) = |s| s.hold(&[], 1.);
    let armed: fn(&mut Scenery) = |s| {
        s.g.menace = 8.;
        s.hold(&[], 1.)
    };
    vec![
        shot("hero-back", from(180., 2.9, 1.35, 0.95), stand),
        shot("hero-front", from(0., 2.9, 1.35, 0.95), stand),
        shot("hero-left", from(90., 2.9, 1.35, 0.95), stand),
        shot("hero-right", from(-90., 2.9, 1.35, 0.95), stand),
        shot("hero-quarter", from(145., 2.6, 1.7, 1.0), stand),
        shot("hero-face", from(22., 0.95, 1.62, 1.56), stand),
        shot("hero-shoulders", from(200., 1.25, 1.75, 1.35), stand),
        shot("hero-armed", from(-35., 2.7, 1.3, 0.95), armed),
        shot("hero-walk", from(90., 3.2, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            s.g.block = true;
            s.hold(&[W], 1.4)
        }),
        shot("hero-jog", from(90., 3.4, 1.2, 0.9), |s| s.hold(&[W], 1.)),
        shot("hero-jog-back", from(200., 3.4, 1.6, 0.9), |s| s.hold(&[W], 1.1)),
        shot("hero-sprint", from(90., 3.4, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.9)
        }),
        shot("hero-sprint-back", from(165., 3.4, 1.7, 0.9), |s| s.hold(&[W, SHIFT], 0.8)),
        shot("hero-strafe", from(0., 3.4, 1.4, 0.9), |s| s.hold(&[W, D], 0.7)),
        shot("hero-backwards", from(120., 3.2, 1.3, 0.9), |s| s.hold(&[S], 0.6)),
        shot("hero-crouch", from(60., 2.9, 1.2, 0.6), |s| s.hold(&[CTRL], 1.)),
        shot("hero-sneak", from(90., 3., 1.1, 0.6), |s| s.hold(&[W, CTRL], 1.5)),
        shot("hero-sneak-back", from(200., 3., 1.5, 0.6), |s| s.hold(&[W, CTRL], 1.3)),
        shot("hero-slide", from(75., 3.3, 1., 0.5), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.3)
        }),
        shot("hero-jump", from(75., 3.3, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.6);
            s.hold(&[W, SHIFT, SPACE], 0.2)
        }),
        shot("hero-fall", from(75., 3.3, 0.8, 0.9), |s| {
            s.g.b.p = SPOT + Y * 9.;
            s.g.b.ground = false;
            s.hold(&[], 0.75)
        }),
        shot("hero-land", from(75., 3.1, 1.2, 0.7), |s| {
            s.g.b.p = SPOT + Y * 3.;
            s.g.b.ground = false;
            s.hold(&[], 0.6);
            while !s.g.b.ground {
                s.hold(&[], 1. / 120.);
            }
            s.hold(&[], 0.09)
        }),
        shot("hero-climb", from(110., 3.3, 1.5, 0.9), |s| {
            s.g.boxes[0].p = SPOT + V(0., 0.55, -1.2);
            s.g.boxes[1].p = SPOT + V(0., 1.66, -1.2);
            s.hold(&[], 0.2);
            for _ in 0..150 {
                s.hold(&[W, SPACE], 1. / 120.);
                if s.g.mantle.is_some_and(|(m, _)| m.1 - s.g.b.p.1 < 0.8) {
                    break;
                }
            }
        }),
        shot("hero-aim", from(35., 2.7, 1.4, 1.0), |s| {
            s.g.aim = true;
            s.hold(&[], 0.5)
        }),
        shot("hero-aim-run", from(70., 3.2, 1.4, 1.0), |s| {
            s.g.aim = true;
            s.hold(&[W], 0.8)
        }),
        shot("hero-aim-up", from(80., 3., 1.2, 1.1), |s| {
            s.g.aim = true;
            s.g.pitch = 0.8;
            s.hold(&[], 0.5)
        }),
        shot("hero-look-down", from(80., 2.8, 1.3, 1.0), |s| {
            s.g.pitch = -0.9;
            s.hold(&[], 0.5)
        }),
        shot("hero-fire", from(50., 2.8, 1.4, 1.0), |s| {
            s.g.attack(false);
            s.hold(&[], 0.09)
        }),
        shot("hero-cast", from(30., 2.8, 1.4, 1.0), |s| {
            s.g.power(3);
            s.hold(&[], 0.13)
        }),
        shot("hero-cut-a0", from(20., 3., 1.4, 1.0), |s| {
            s.g.poise.left = true;
            s.g.attack(true);
            s.hold(&[], 0.05)
        }),
        shot("hero-cut-a1", from(20., 3., 1.4, 1.0), |s| {
            s.g.poise.left = true;
            s.g.attack(true);
            s.hold(&[], 0.13)
        }),
        shot("hero-cut-a2", from(20., 3., 1.4, 1.0), |s| {
            s.g.poise.left = true;
            s.g.attack(true);
            s.hold(&[], 0.22)
        }),
        shot("hero-cut-b", from(20., 3., 1.4, 1.0), |s| {
            s.g.attack(true);
            s.hold(&[], 0.13)
        }),
        shot("hero-block", from(25., 2.8, 1.4, 1.0), |s| {
            s.g.guard_up(true);
            s.hold(&[], 0.4)
        }),
        shot("hero-hurt", from(40., 2.8, 1.4, 1.0), |s| {
            s.hold(&[], 0.2);
            s.g.wounded(20., None);
            s.hold(&[], 0.06)
        }),
        shot("hero-takedown", from(60., 2.9, 1.5, 1.0), |s| {
            s.guard(0.9);
            s.g.choke();
            s.hold(&[], 0.7)
        }),
        shot("hero-carry", from(35., 3., 1.5, 1.0), |s| {
            s.guard(0.9);
            s.g.subdue(1);
            s.hold(&[], 0.3);
            s.g.carry = Some(1);
            s.hold(&[W], 0.9)
        }),
        shot("hero-carry-back", from(205., 3., 1.7, 1.0), |s| {
            s.guard(0.9);
            s.g.subdue(1);
            s.hold(&[], 0.3);
            s.g.carry = Some(1);
            s.hold(&[W], 0.6)
        }),
        shot("hero-bottle", from(-40., 1.7, 1.2, 0.9), |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            s.hold(&[], 0.5)
        }),
        shot("hero-turn", from(150., 2.9, 1.4, 0.95), |s| {
            s.hold(&[], 0.4);
            s.g.yaw = 0.8;
            s.hold(&[], 0.3)
        }),
        shot("hero-dead", from(70., 3.6, 2., 0.3), |s| {
            s.hold(&[], 0.4);
            s.g.hp = 0.;
            for _ in 0..50 {
                s.g.collapse(0.05);
            }
        }),
    ]
}

/// Shots through the player's eyes.
fn inside() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    let rest: fn(&mut Scenery) = |s| s.hold(&[], 0.6);
    vec![
        shot("hands-rest", rest),
        Shot { name: "hands-narrow", camera: None, fov: 56., play: rest },
        Shot { name: "hands-wide", camera: None, fov: 100., play: rest },
        shot("hands-walk", |s| s.hold(&[W], 0.8)),
        shot("hands-sprint", |s| s.hold(&[W, SHIFT], 0.8)),
        shot("hands-fire", |s| {
            s.g.attack(false);
            s.hold(&[], 0.05)
        }),
        shot("hands-reload", |s| {
            s.g.attack(false);
            s.hold(&[], 0.34)
        }),
        shot("hands-cut-a", |s| {
            s.g.poise.left = true;
            s.g.attack(true);
            s.hold(&[], 0.1)
        }),
        shot("hands-cut-b", |s| {
            s.g.attack(true);
            s.hold(&[], 0.1)
        }),
        shot("hands-block", |s| {
            s.g.guard_up(true);
            s.hold(&[], 0.4)
        }),
        shot("hands-aim", |s| {
            s.g.aim = true;
            s.hold(&[], 0.4)
        }),
        shot("hands-cast", |s| {
            s.g.power(3);
            s.hold(&[], 0.12)
        }),
        shot("hands-choke", |s| {
            s.guard(0.9);
            s.g.choke();
            s.hold(&[], 0.6)
        }),
        shot("hands-carry", |s| {
            s.guard(0.9);
            s.g.subdue(1);
            s.hold(&[], 0.3);
            s.g.carry = Some(1);
            s.hold(&[W], 0.7)
        }),
        shot("hands-bottle", |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            s.hold(&[], 0.4)
        }),
        shot("hands-lit", |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            s.g.light_up();
            s.hold(&[], 0.4)
        }),
        shot("hands-can", |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Can).copied();
            s.hold(&[], 0.4)
        }),
        shot("hands-throw", |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            s.hold(&[], 0.3);
            s.g.attack(true);
            s.hold(&[], 0.12)
        }),
        shot("hands-down", |s| {
            s.g.pitch = -1.1;
            s.hold(&[], 0.4)
        }),
    ]
}

/// Take every picture whose name contains one of `wanted`, or all of them.
pub(super) unsafe fn capture(
    win: Ptr,
    id: u32,
    model: u32,
    post: u32,
    scene: &Scene,
    wanted: &[String],
) {
    let mut calm = Game::new();
    calm.menu = false;
    calm.pitch = 0.;
    calm.b.p = SPOT;
    // Leave only Voss, whom the rules expect, and one guard to be handled.
    calm.guards.truncate(2);
    calm.guards[1].b.p = SPOT + V(-30., 0., 0.);
    let (mut w, mut h) = (0, 0);
    SDL_GL_GetDrawableSize(win, &mut w, &mut h);
    for shot in outside().into_iter().chain(inside()) {
        if !wanted.is_empty() && !wanted.iter().any(|w| shot.name.contains(w.as_str())) {
            continue;
        }
        let mut targets = Targets { photo: shot.camera.is_some(), ..Targets::default() };
        let mut set = Scenery { g: calm.clone(), scene, targets: &mut targets };
        (shot.play)(&mut set);
        let mut g = set.g;
        g.cloak = 0.;
        g.timer = 0.;
        g.sounds.clear();
        if let Some(c) = shot.camera {
            let (sin, cos) = c.around.to_radians().sin_cos();
            let (f, r) = (g.dir().flat().unit(), g.right());
            let eye = g.b.p + (f * cos - r * sin) * c.distance + Y * c.height;
            let view = (g.b.p + Y * c.target - eye).unit();
            targets.lens = Some((eye, view.0.atan2(-view.2), view.1.asin()));
        }
        let mut view = View::default();
        view.settings.fov = shot.fov;
        // A second time for the clock: the first frame may include uploads.
        draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        glFinish();
        let start = Instant::now();
        draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        glFinish();
        println!("{:18} {:6.2} ms", shot.name, start.elapsed().as_secs_f32() * 1000.);
        assert_eq!(glGetError(), 0, "GL error at {}", shot.name);
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
        std::fs::write(format!("tour-{}.rgba", shot.name), pixels).unwrap();
        SDL_GL_SwapWindow(win);
    }
}

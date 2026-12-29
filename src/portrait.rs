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
const LEAN: usize = 27;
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
    /// What the player saw just before a Glitch. Drawn first, because the effect
    /// keeps pieces of the last picture.
    before: Option<Game>,
    /// The keys held last.
    down: Vec<usize>,
}

impl Scenery<'_> {
    /// Hold some keys for a while.
    fn hold(&mut self, keys: &[usize], seconds: f32) {
        self.down = keys.to_vec();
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
    /// Leap from `up` metres onto somebody and stop `when` seconds after the landing,
    /// or that long before it if negative.
    fn drop(&mut self, look: Look, role: Role, up: f32, toward: bool, lethal: bool, when: f32) {
        let g = &mut self.g;
        let f = g.dir().flat().unit();
        g.guards[1].b.p = g.b.p + f * 1.7;
        g.guards[1].face = f * if toward { -1. } else { 1. };
        g.guards[1].wait = 99.;
        (g.guards[1].look, g.guards[1].role) = (look, role);
        g.b.p.1 += up;
        g.b.ground = false;
        g.pitch = -1.1;
        if lethal { g.attack(true) } else { g.choke() }
        if when < 0. {
            return self.hold(&[], -when);
        }
        for _ in 0..400 {
            if self.g.finish.is_some_and(|x| x.t >= when) {
                break;
            }
            if self.g.finish.is_none() {
                self.g.guards[1].face = f * if toward { -1. } else { 1. };
            }
            self.hold(&[], 1. / 120.);
        }
    }
    /// The same with a second guard standing next to the first.
    fn pair(&mut self, when: f32) {
        let mut other = self.g.guards[1].clone();
        let (f, r) = (self.g.dir().flat().unit(), self.g.right());
        (other.b.p, other.face, other.wait) = (self.g.b.p + f * 2.5 - r * 0.9, f, 99.);
        (other.look, other.role) = (Look::Guard, Role::Guard);
        self.g.guards.push(other);
        self.drop(Look::Guard, Role::Guard, 4., false, true, when);
    }
    /// Pull a guard off a roof and finish them on the ground.
    fn haul(&mut self, when: f32) {
        let g = &mut self.g;
        let f = g.dir().flat().unit();
        g.w.push(Block::new(g.b.p + f * 3.2 + Y * 2.35, V(2.5, 0.25, 2.)));
        g.guards[1].b.p = g.b.p + f * 1.5 + Y * 2.6;
        g.guards[1].b.ground = true;
        (g.guards[1].face, g.guards[1].wait) = (f * -1., 99.);
        g.pitch = 0.9;
        g.attack(true);
        if when < 0. {
            return self.hold(&[], -when);
        }
        for _ in 0..400 {
            if self.g.finish.is_some_and(|x| x.t >= when) {
                break;
            }
            self.hold(&[], 1. / 120.);
        }
    }
    /// Swing the blade, from the right or from the left, and stop in the middle.
    fn cut(&mut self, right: bool, seconds: f32) {
        self.hold(&[], 0.3);
        self.g.poise.left = right;
        self.g.attack(true);
        self.hold(&[], seconds);
    }
    /// Put the first guard in front of the player, looking the same way.
    fn guard(&mut self, ahead: f32) {
        let g = &mut self.g;
        let f = g.dir().flat().unit();
        g.guards[1].b.p = g.b.p + f * ahead;
        g.guards[1].face = f;
    }
}

/// A jump from a run with the jump key held, until some time after the second one.
fn air_step(s: &mut Scenery, after: f32) {
    s.g.b.p = RUN_UP - X * 2.;
    s.g.owned[Upgrade::AirStep as usize] = true;
    s.hold(&[W], 0.6);
    while !s.g.stepped {
        s.hold(&[W, SPACE], 1. / 120.);
    }
    s.hold(&[W, SPACE], after);
}

/// A killing in front of a wall in the laboratories, this long ago. `pitch` is where the
/// player looks afterwards.
fn killing(s: &mut Scenery, ago: f32, pitch: f32) {
    let g = &mut s.g;
    (g.b, g.yaw, g.pitch) = (body(V(-14., 10., -61.2)), std::f32::consts::PI, 0.);
    g.guards[1].b = body(V(-14., 10., -59.8));
    (g.guards[1].face, g.guards[1].wait) = (Z, 99.);
    s.hold(&[], 0.3);
    s.g.attack(true);
    s.hold(&[], ago.min(0.4));
    s.g.pitch = pitch;
    s.hold(&[], (ago - 0.4).max(0.));
}

/// Impulse, this long ago. Crouched with the upgrade it pulls.
fn impulse(s: &mut Scenery, ago: f32, pull: bool) {
    let keys: &[usize] = if pull { &[CTRL] } else { &[] };
    if pull {
        s.g.owned[Upgrade::Pull as usize] = true;
    }
    s.hold(keys, 0.4);
    s.g.power(3);
    s.hold(keys, ago);
}
/// In front of a pipe on the tower side of the approach, climbing for a while.
fn climbing(s: &mut Scenery, route: usize, seconds: f32) {
    let r = &pipes::ROUTES[route];
    s.g.b.p = r.hang(r.foot.1 + 0.02) + r.out * 0.2;
    s.g.yaw = (-r.out.0).atan2(r.out.2);
    s.g.pitch = 0.25;
    s.hold(&[W], seconds);
}

/// Halfway down one of the ropes of lines.rs.
fn riding(s: &mut Scenery) {
    let (a, b) = lines::LINES[1];
    let way = (b - a).unit();
    s.g.b.p = a + way * 1. - Y * 2.05;
    s.g.b.ground = false;
    s.g.yaw = way.0.atan2(-way.2);
    s.g.pitch = -0.1;
    s.hold(&[W], 0.9);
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
        shot("hero-pipe-1", from(150., 2.9, 1.5, 1.0), |s| climbing(s, 0, 1.4)),
        shot("hero-pipe-2", from(150., 2.9, 1.5, 1.0), |s| climbing(s, 0, 1.6)),
        shot("hero-pipe-3", from(100., 2.7, 1.2, 1.0), |s| climbing(s, 16, 0.9)),
        shot("hero-pipe-4", from(180., 2.9, 1.5, 1.0), |s| climbing(s, 16, 1.0)),
        shot("hero-line", from(110., 3.2, 1.6, 1.2), riding),
        shot("hero-back", from(180., 2.9, 1.35, 0.95), stand),
        shot("hero-front", from(0., 2.9, 1.35, 0.95), stand),
        shot("hero-left", from(90., 2.9, 1.35, 0.95), stand),
        shot("hero-right", from(-90., 2.9, 1.35, 0.95), stand),
        shot("hero-quarter", from(145., 2.6, 1.7, 1.0), stand),
        shot("hero-face", from(22., 0.95, 1.62, 1.56), stand),
        shot("hero-shoulders", from(200., 1.25, 1.75, 1.35), stand),
        shot("hero-armed", from(-35., 2.7, 1.3, 0.95), armed),
        shot("hero-fist", from(-50., 1.1, 1.15, 0.90), armed),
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
        // AIR STEP: right after the second jump, and a moment later.
        shot("hero-airstep", from(75., 3., 0.9, 0.5), |s| air_step(s, 0.06)),
        shot("hero-airstep-late", from(75., 3.4, 1.2, 0.6), |s| air_step(s, 0.16)),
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
        // The launcher under the wrist, from close by.
        shot("hero-launcher", from(-25., 1.3, 1.75, 1.35), |s| {
            s.g.attack(false);
            s.hold(&[], 0.35)
        }),
        shot("hero-cast", from(30., 2.8, 1.4, 1.0), |s| {
            s.g.power(3);
            s.hold(&[], 0.13)
        }),
        // Impulse from behind, the way the third person sees it.
        shot("hero-impulse-0", from(155., 3.0, 1.75, 1.2), |s| impulse(s, 0.07, false)),
        shot("hero-impulse-1", from(155., 3.0, 1.75, 1.2), |s| impulse(s, 0.16, false)),
        shot("hero-impulse-2", from(60., 2.8, 1.4, 1.0), |s| impulse(s, 0.12, false)),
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
        shot("hero-quiet-drop-1", from(75., 3., 1.4, 0.7), |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.7)),
        shot("hero-quiet-drop-2", from(75., 3., 1.4, 0.7), |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 1.15)),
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
        shot("hero-drop-0", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, -0.3)),
        shot("hero-drop-1", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.04)),
        shot("hero-drop-2", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.18)),
        shot("hero-drop-3", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.5)),
        shot("hero-drop-4", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.85)),
        shot("hero-drop-5", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 1.2)),
    ]
}

/// Shots through the player's eyes.
fn inside() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    let rest: fn(&mut Scenery) = |s| s.hold(&[], 0.6);
    vec![
        shot("hands-pipe-1", |s| climbing(s, 0, 1.4)),
        shot("hands-pipe-2", |s| climbing(s, 0, 1.6)),
        shot("hands-pipe-3", |s| climbing(s, 16, 0.9)),
        shot("hands-pipe-4", |s| climbing(s, 16, 1.0)),
        shot("hands-pipe-5", |s| {
            climbing(s, 1, 2.);
            s.g.pitch = 0.9;
            s.hold(&[W], 0.3)
        }),
        shot("hands-line", riding),
        shot("hands-rest", rest),
        // Flying through the front of the tower (cheats.rs), for a film.
        shot("hands-cheat-fly", |s| {
            (s.g.b.p, s.g.pitch, s.g.yaw) = (V(3., 1.5, -29.), 0.05, 0.);
            s.g.toggle_fly();
            s.hold(&[W], 0.3)
        }),
        // One breath of the glow around a camera takes three seconds (glow.rs).
        shot("hands-camglow", |s| {
            (s.g.b.p, s.g.pitch, s.g.yaw) = (V(2.4, 0.3, -40.4), 0.15, -0.55);
            s.hold(&[], 0.02)
        }),
        Shot { name: "hands-narrow", camera: None, fov: 56., play: rest },
        Shot { name: "hands-wide", camera: None, fov: 100., play: rest },
        shot("hands-walk", |s| s.hold(&[W], 0.8)),
        shot("hands-sprint", |s| s.hold(&[W, SHIFT], 0.8)),
        shot("hands-fire", |s| {
            s.g.attack(false);
            s.hold(&[], 0.05)
        }),
        // The shot and the way back, moment by moment.
        shot("hands-shot-1", |s| {
            s.hold(&[], 0.3);
            s.g.attack(false);
            s.hold(&[], 0.017)
        }),
        // The same flash for eyes that cannot take flashes.
        shot("hands-shot-calm", |s| {
            s.hold(&[], 0.3);
            s.g.attack(false);
            s.hold(&[], 0.017)
        }),
        shot("hands-shot-2", |s| {
            s.g.attack(false);
            s.hold(&[], 0.12)
        }),
        shot("hands-shot-3", |s| {
            s.g.attack(false);
            s.hold(&[], 0.21)
        }),
        // Choosing a round, while the magazine turns and once it rests.
        shot("hands-round-1", |s| {
            s.g.cycle(1);
            s.hold(&[], 0.06)
        }),
        shot("hands-round-2", |s| {
            s.g.cycle(1);
            s.hold(&[], 0.5)
        }),
        // Raising the hand for a Glitch.
        shot("hands-raise-1", |s| {
            s.g.aim = true;
            s.hold(&[], 0.06)
        }),
        shot("hands-raise-2", |s| {
            s.g.aim = true;
            s.hold(&[], 0.12)
        }),
        shot("hands-reload", |s| {
            s.g.attack(false);
            s.hold(&[], 0.34)
        }),
        shot("hands-sneak", |s| s.hold(&[W, CTRL], 1.2)),
        shot("hands-crouch", |s| s.hold(&[CTRL], 1.)),
        shot("hands-ready", |s| {
            s.g.menace = 8.;
            s.hold(&[], 1.)
        }),
        shot("hands-cut-a", |s| s.cut(true, 0.1)),
        shot("hands-cut-b", |s| s.cut(false, 0.1)),
        // The same two cuts as a strip of pictures.
        shot("hands-cuts-a1", |s| s.cut(true, 0.04)),
        shot("hands-cuts-a2", |s| s.cut(true, 0.075)),
        shot("hands-cuts-a3", |s| s.cut(true, 0.13)),
        shot("hands-cuts-a4", |s| s.cut(true, 0.20)),
        shot("hands-cuts-a5", |s| s.cut(true, 0.25)),
        shot("hands-cuts-a6", |s| s.cut(true, 0.32)),
        shot("hands-cuts-a7", |s| s.cut(true, 0.39)),
        shot("hands-cuts-b1", |s| s.cut(false, 0.04)),
        shot("hands-cuts-b2", |s| s.cut(false, 0.075)),
        shot("hands-cuts-b3", |s| s.cut(false, 0.13)),
        shot("hands-cuts-b4", |s| s.cut(false, 0.20)),
        shot("hands-cuts-b5", |s| s.cut(false, 0.32)),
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
        // Impulse from the first moment to the last, then the pull.
        shot("hands-impulse-0", |s| impulse(s, 0.04, false)),
        shot("hands-impulse-1", |s| impulse(s, 0.075, false)),
        shot("hands-impulse-2", |s| impulse(s, 0.115, false)),
        shot("hands-impulse-3", |s| impulse(s, 0.16, false)),
        shot("hands-impulse-4", |s| impulse(s, 0.24, false)),
        shot("hands-impulse-5", |s| impulse(s, 0.42, false)),
        shot("hands-impulse-6", |s| impulse(s, 0.54, false)),
        shot("hands-inverted-0", |s| impulse(s, 0.09, true)),
        shot("hands-inverted-1", |s| impulse(s, 0.24, true)),
        shot("hands-inverted-2", |s| impulse(s, 0.37, true)),
        shot("hands-inverted-3", |s| impulse(s, 0.44, true)),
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
        shot("hands-airstep", |s| {
            s.g.pitch = -0.6;
            air_step(s, 0.05)
        }),
        shot("hands-down", |s| {
            s.g.pitch = -1.1;
            s.hold(&[], 0.4)
        }),
        // What a blade leaves behind.
        shot("hands-blood-spray", |s| killing(s, 0.10, 0.)),
        shot("hands-blood-wall", |s| killing(s, 5., 0.)),
        shot("hands-blood-pool", |s| killing(s, 22., -0.62)),
        // The player's own body, looking down at it.
        shot("body-stand", |s| {
            s.g.pitch = -1.3;
            s.hold(&[], 0.6)
        }),
        shot("body-stand-half", |s| {
            s.g.pitch = -0.8;
            s.hold(&[], 0.6)
        }),
        shot("body-straight", |s| {
            s.g.pitch = -1.5;
            s.hold(&[], 0.6)
        }),
        Shot { name: "body-straight-wide", camera: None, fov: 100., play: |s| {
            s.g.pitch = -1.5;
            s.hold(&[], 0.6)
        } },
        Shot { name: "body-straight-narrow", camera: None, fov: 56., play: |s| {
            s.g.pitch = -1.5;
            s.hold(&[], 0.6)
        } },
        shot("body-cut", |s| {
            s.g.pitch = -1.2;
            s.g.attack(true);
            s.hold(&[], 0.12)
        }),
        Shot { name: "body-stand-wide", camera: None, fov: 100., play: |s| {
            s.g.pitch = -1.0;
            s.hold(&[], 0.6)
        } },
        Shot { name: "body-level-wide", camera: None, fov: 100., play: |s| s.hold(&[W, SHIFT], 0.7) },
        shot("body-walk-1", |s| stroll(s, 1.40)),
        shot("body-walk-2", |s| stroll(s, 1.65)),
        shot("body-walk-3", |s| stroll(s, 1.90)),
        shot("body-walk-4", |s| stroll(s, 2.15)),
        shot("body-run", |s| dash(s, 0.95)),
        shot("body-run-2", |s| dash(s, 1.05)),
        shot("body-run-3", |s| dash(s, 1.15)),
        shot("body-strafe", |s| {
            s.g.pitch = -1.1;
            s.hold(&[D], 0.7)
        }),
        shot("body-back", |s| {
            s.g.pitch = -1.1;
            s.hold(&[S], 0.6)
        }),
        shot("body-crouch", |s| {
            s.g.pitch = -1.0;
            s.hold(&[CTRL], 1.)
        }),
        shot("body-sneak", |s| {
            s.g.pitch = -1.0;
            s.hold(&[W, CTRL], 1.3)
        }),
        shot("body-slide", |s| {
            s.g.b.p = RUN_UP;
            s.g.pitch = -0.8;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.3)
        }),
        shot("body-jump", |s| {
            s.g.b.p = RUN_UP;
            s.g.pitch = -1.0;
            s.hold(&[W, SHIFT], 0.6);
            s.hold(&[W, SHIFT, SPACE], 0.2)
        }),
        shot("body-land", |s| {
            s.g.b.p = SPOT + Y * 3.;
            s.g.b.ground = false;
            s.g.pitch = -1.1;
            s.hold(&[], 0.6);
            while !s.g.b.ground {
                s.hold(&[], 1. / 120.);
            }
            s.hold(&[], 0.09)
        }),
        shot("body-climb", |s| {
            s.g.boxes[0].p = SPOT + V(0., 0.55, -1.2);
            s.g.boxes[1].p = SPOT + V(0., 1.66, -1.2);
            s.g.pitch = -0.9;
            s.hold(&[], 0.2);
            for _ in 0..150 {
                s.hold(&[W, SPACE], 1. / 120.);
                if s.g.mantle.is_some_and(|(m, _)| m.1 - s.g.b.p.1 < 0.8) {
                    break;
                }
            }
        }),
        shot("body-pipe", |s| {
            climbing(s, 0, 1.6);
            s.g.pitch = -1.1;
            s.hold(&[], 0.4)
        }),
        shot("body-ladder", |s| {
            climbing(s, 1, 2.);
            s.g.pitch = -1.1;
            s.hold(&[], 0.4)
        }),
        shot("body-ride", |s| {
            riding(s);
            s.g.pitch = -1.1;
            s.hold(&[W], 0.1)
        }),
        shot("body-ledge", |s| {
            // The west roof, toes over the edge above the street.
            s.g.b.p = V(-16., 25., -34.6);
            s.g.b.ground = false;
            s.g.yaw = std::f32::consts::PI;
            s.g.pitch = -1.05;
            s.hold(&[], 1.)
        }),
        shot("body-stairs", |s| {
            // On the first flight of the stairwell, going up.
            s.g.b.p = V(-16.4, 0.7, -64.6);
            s.g.pitch = -0.95;
            s.hold(&[W], 0.3)
        }),
        shot("body-lean", |s| {
            s.g.pitch = -1.0;
            s.hold(&[LEAN], 0.7)
        }),
        shot("body-turn", |s| {
            s.g.pitch = -1.1;
            s.hold(&[], 0.4);
            s.g.yaw = 0.8;
            s.hold(&[], 0.3)
        }),
        shot("body-block", |s| {
            s.g.pitch = -1.0;
            s.g.guard_up(true);
            s.hold(&[], 0.4)
        }),
        shot("body-carry", |s| {
            s.guard(0.9);
            s.g.pitch = -1.0;
            s.g.subdue(1);
            s.hold(&[], 0.3);
            s.g.carry = Some(1);
            s.hold(&[W], 0.7)
        }),
        shot("body-choke", |s| {
            s.guard(0.9);
            s.g.choke();
            s.g.pitch = -0.9;
            s.hold(&[], 0.6)
        }),
        shot("drop-0", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, -0.3)),
        shot("drop-1", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.02)),
        shot("drop-2", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.1)),
        shot("drop-3", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.18)),
        shot("drop-4", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.45)),
        shot("drop-5", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.6)),
        shot("drop-6", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.8)),
        shot("drop-7", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.98)),
        shot("drop-8", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 1.1)),
        shot("drop-9", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 1.3)),
        shot("front-drop-0", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.04)),
        shot("front-drop-1", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.18)),
        shot("front-drop-2", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.5)),
        shot("front-drop-3", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.95)),
        shot("high-drop-0", |s| {
            s.g.b.p = RUN_UP;
            s.drop(Look::Guard, Role::Guard, 9., true, true, 0.03)
        }),
        shot("high-drop-1", |s| {
            s.g.b.p = RUN_UP;
            s.drop(Look::Guard, Role::Guard, 9., true, true, 0.80)
        }),
        shot("pair-drop-0", |s| s.pair(0.1)),
        shot("pair-drop-1", |s| s.pair(0.36)),
        shot("pair-drop-2", |s| s.pair(0.44)),
        shot("pair-drop-3", |s| s.pair(0.7)),
        shot("haul-drop-0", |s| s.haul(-0.15)),
        shot("haul-drop-1", |s| s.haul(-0.4)),
        shot("haul-drop-2", |s| s.haul(0.02)),
        shot("haul-drop-3", |s| s.haul(0.18)),
        shot("haul-drop-4", |s| s.haul(0.5)),
        shot("haul-drop-5", |s| s.haul(1.0)),
        shot("quiet-drop-0", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.1)),
        shot("quiet-drop-1", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.6)),
        shot("quiet-drop-2", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 1.1)),
        shot("quiet-drop-3", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 1.4)),
        shot("armour-drop-0", |s| s.drop(Look::Enforcer, Role::Enforcer, 4., false, true, 0.1)),
        shot("armour-drop-1", |s| s.drop(Look::Enforcer, Role::Enforcer, 4., false, true, 0.2)),
        shot("armour-drop-2", |s| s.drop(Look::Enforcer, Role::Enforcer, 4., false, true, 0.32)),
    ]
}

/// One Glitch, stopped `MS` thousandths of a second after the press. `PLACE` is 0 for
/// the street, 1 for the lobby and 2 for the street in third person, `VISITOR` is who shows up (see rift.rs).
fn jump<const MS: u32, const PLACE: u32, const VISITOR: u32>(s: &mut Scenery) {
    if PLACE == 1 {
        s.g.b.p = V(3., 0.3, -37.);
        s.g.yaw = -0.48;
    }
    s.g.third = PLACE == 2;
    s.guard(6.5);
    s.g.pitch = -0.04;
    s.hold(&[], 0.4);
    s.g.aim = true;
    s.hold(&[], 0.3);
    s.g.aim = false;
    s.before = Some(s.g.clone());
    s.g.power(0);
    s.g.rift.visitor = VISITOR;
    s.g.rift.word = [2, 1, 3, 0][VISITOR as usize];
    s.hold(&[], MS as f32 / 1000.);
}
/// Two jumps in a row, the second one before the first is over.
fn twice<const MS: u32>(s: &mut Scenery) {
    jump::<200, 1, 0>(s);
    s.before = Some(s.g.clone());
    s.g.yaw = -1.2;
    s.g.energy = 100.;
    s.g.power(0);
    s.hold(&[], MS as f32 / 1000.);
}
/// A jump in eight moments, in two places, and every visitor once.
fn jumps() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    vec![
        shot("glitch-run-0", jump::<17, 0, 0>),
        shot("glitch-run-1", jump::<42, 0, 0>),
        shot("glitch-run-2", jump::<75, 0, 0>),
        shot("glitch-run-3", jump::<100, 0, 0>),
        shot("glitch-run-4", jump::<133, 0, 0>),
        shot("glitch-run-5", jump::<183, 0, 0>),
        shot("glitch-run-6", jump::<217, 0, 0>),
        shot("glitch-run-7", jump::<300, 0, 0>),
        shot("glitch-hall-0", jump::<17, 1, 3>),
        shot("glitch-hall-1", jump::<42, 1, 3>),
        shot("glitch-hall-2", jump::<75, 1, 3>),
        shot("glitch-hall-3", jump::<100, 1, 3>),
        shot("glitch-hall-4", jump::<133, 1, 3>),
        shot("glitch-hall-5", jump::<183, 1, 3>),
        shot("glitch-hall-6", jump::<217, 1, 3>),
        shot("glitch-hall-7", jump::<300, 1, 3>),
        shot("glitch-face", jump::<133, 0, 1>),
        shot("glitch-word", jump::<133, 1, 2>),
        shot("glitch-calm-1", jump::<42, 0, 1>),
        shot("glitch-calm-2", jump::<100, 0, 1>),
        shot("glitch-calm-3", jump::<133, 0, 1>),
        shot("glitch-calm-4", jump::<200, 0, 1>),
        shot("glitch-third-1", jump::<33, 2, 3>),
        shot("glitch-third-2", jump::<75, 2, 3>),
        shot("glitch-third-3", jump::<200, 2, 3>),
        shot("glitch-twice-1", twice::<33>),
        shot("glitch-twice-2", twice::<75>),
        shot("glitch-twice-3", twice::<200>),
        shot("glitch-crowd", jump::<133, 0, 3>),
    ]
}

/// Walk slowly for a while, looking down at the feet.
fn stroll(s: &mut Scenery, seconds: f32) {
    s.g.b.p = RUN_UP;
    s.g.pitch = -1.1;
    s.g.block = true;
    s.hold(&[W], seconds - 0.3);
    s.g.block = false;
    s.g.poise.guard = 0.;
    s.g.pitch = -1.1;
    s.hold(&[W, CTRL], 0.);
    s.hold(&[W], 0.3)
}

/// Sprint for a while, looking down.
fn dash(s: &mut Scenery, seconds: f32) {
    s.g.b.p = RUN_UP;
    s.g.pitch = -1.0;
    s.hold(&[W, SHIFT], seconds)
}

/// Take every picture whose name contains one of `wanted`, or all of them.
///
/// `film=hands-cut-a,0.0167,12` takes one shot twelve times, each 0.0167 seconds later
/// than the one before, to judge a movement. The keys held last stay down meanwhile.
/// Together with `--alive` it looks as it does in play, averaging included.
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
    // One picture per shot, or one shot many times.
    let mut plan: Vec<(Shot, Option<(f32, usize)>)> = Vec::new();
    for shot in outside().into_iter().chain(inside()).chain(jumps()) {
        let film = wanted.iter().find_map(|w| {
            let mut parts = w.strip_prefix("film=")?.split(',');
            let (name, step, count) = (parts.next()?, parts.next()?.parse::<f32>().ok()?, parts.next()?.parse::<usize>().ok()?);
            (name == shot.name).then_some((step, count))
        });
        if film.is_none() && !wanted.is_empty() && !wanted.iter().any(|w| tour::fits(shot.name, w)) {
            continue;
        }
        match film {
            Some((step, count)) => plan.extend((0..count).map(|i| (Shot { ..shot }, Some((step * i as f32, i))))),
            None => plan.push((shot, None)),
        }
    }
    for (shot, later) in plan {
        let mut targets = Targets { photo: shot.camera.is_some(), ..Targets::default() };
        let mut set = Scenery { g: calm.clone(), scene, targets: &mut targets, before: None, down: Vec::new() };
        (shot.play)(&mut set);
        if let Some((seconds, _)) = later {
            let keys = set.down.clone();
            // With --alive the last steps before each picture are drawn too, as in play, so
            // that one can see what steady.rs makes of the movement.
            let alive = shot.camera.is_none() && std::env::args().any(|a| a == "--alive");
            let steps = if alive { (seconds * 120.).min(16.) as usize } else { 0 };
            set.hold(&keys, seconds - steps as f32 / 120.);
            for _ in 0..steps {
                set.hold(&keys, 1. / 120.);
                draw(set.targets, &set.g, &View::default(), w, h, id, post, model, scene);
            }
        }
        let (mut g, before) = (set.g, set.before);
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
        view.settings.flashes = !shot.name.contains("calm");
        if let Some(mut before) = before {
            before.cloak = 0.;
            draw(&mut targets, &before, &view, w, h, id, post, model, scene);
        }
        // A second time for the clock: the first frame may include uploads.
        draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        glFinish();
        let start = Instant::now();
        draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        glFinish();
        let name = match later {
            Some((_, i)) => format!("{}+{i:02}", shot.name),
            None => shot.name.to_string(),
        };
        println!("{name:18} {:6.2} ms", start.elapsed().as_secs_f32() * 1000.);
        assert_eq!(glGetError(), 0, "GL error at {name}");
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
        std::fs::write(format!("tour-{name}.rgba"), pixels).unwrap();
        SDL_GL_SwapWindow(win);
    }
}

//! Portraits of the player, for visual checks. Part of `--tour` and `--cast`.
//!
//! Every shot plays a short scene with real key presses, so what is seen here is
//! what the game does: the same physics, timers and fades. The pictures are named
//! tour-hero-<name>.rgba (seen from outside) and tour-hands-<name>.rgba (through
//! the player's eyes). `python3 tools/tour.py OUTPUT hero hands` takes them all.
use super::*;
#[path = "arcshots.rs"]
mod arcshots;
#[path = "gearshots.rs"]
mod gearshots;
use crate::cuts::{self, Met, Stroke};

/// Both hands at once.
#[path = "duet.rs"]
mod duet;
#[path = "breakage.rs"]
mod breakage;
/// Assassinations from behind.
#[path = "ambush.rs"]
mod ambush;
#[path = "folk.rs"]
mod folk;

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

/// A slide through the eyes along a row of three crates, `side` metres to the right of the
/// way (negative: to the left), looking `pitch` radians down.
fn crates_beside(s: &mut Scenery, side: f32, pitch: f32) {
    s.g.b.p = RUN_UP;
    s.g.pitch = pitch;
    s.hold(&[W, SHIFT], 0.7);
    let way = s.g.dir().flat().unit();
    let right = V(-way.2, 0., way.0);
    for k in 0..s.g.boxes.len().min(3) {
        s.g.boxes[k].p = s.g.b.p + right * side + way * (0.9 + 1.1 * k as f32) + Y * 0.55;
        s.g.boxes[k].v = O;
    }
    s.hold(&[W, SHIFT, CTRL], 0.3)
}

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
    /// Leave the veil to the rules, for the shots that are about it.
    honest: bool,
    /// Press the key of the blade again as soon as the last cut is this many seconds old.
    mash: Option<f32>,
    /// What else happens during a film: so many seconds from now, and what.
    then: Vec<(f32, fn(&mut Scenery))>,
    /// Where a camera beside the player stays, and which way is ahead for it, when the
    /// player moves and turns too much to follow.
    anchor: Option<(V, V)>,
}

impl Scenery<'_> {
    /// Hold some keys for a while.
    fn hold(&mut self, keys: &[usize], seconds: f32) {
        self.down = keys.to_vec();
        for i in 0..(seconds * 120.).round() as usize {
            for (when, _) in &mut self.then {
                *when -= 1. / 120.;
            }
            while let Some(k) = self.then.iter().position(|(when, _)| *when < 0.) {
                let (_, what) = self.then.remove(k);
                what(self);
            }
            let mut down = [0; 512];
            for &k in &self.down {
                down[k] = 1;
            }
            // Nobody sees the player, so nobody interferes.
            if !self.honest {
                self.g.cloak = 9.;
            }
            if self.mash.is_some_and(|pause| self.g.poise.swing >= pause) {
                self.g.attack(true);
            }
            self.g.tick(1. / 120., &down);
            if self.targets.staged {
                folk::advance(&mut self.targets.actors, self.g.clock, 1. / 120.);
            }
            if let (0, Some(cast)) = (i % 2, &self.scene.cast) {
                cast.pose_player(&self.g, &mut self.targets.figure);
            }
        }
    }
    /// Leap from `up` metres onto somebody and stop `when` seconds after the impact. A
    /// negative number counts from the press of the key instead.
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
            if self.g.finish.is_some_and(|x| x.since >= when) {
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
            if self.g.finish.is_some_and(|x| x.since >= when) {
                break;
            }
            self.hold(&[], 1. / 120.);
        }
    }
    /// Take a sleeper on the shoulder and hold FIRE for `held` seconds, then let go and
    /// watch for `after` seconds more. A second guard stands `ahead` metres in the way.
    fn heave(&mut self, look: Look, held: f32, after: f32, ahead: f32) {
        let g = &mut self.g;
        let f = g.dir().flat().unit();
        if ahead > 0. {
            let mut other = g.guards[1].clone();
            (other.b.p, other.face, other.wait) = (g.b.p + f * ahead, f, 99.);
            (other.look, other.role) = (Look::Guard, Role::Guard);
            g.guards.push(other);
        }
        g.guards[1].look = look;
        g.guards[1].sleep = true;
        g.carry = Some(1);
        self.hold(&[], 0.5);
        self.g.attack(false);
        if held > 0. {
            self.hold(&[keys::FIRE as usize], held);
        }
        if after > 0. {
            self.hold(&[], after);
        }
    }
    /// Swing the blade in a certain way and stop some time after the press. It meets
    /// nothing, a body or a wall.
    fn cut(&mut self, stroke: Stroke, met: Met, seconds: f32) {
        self.g.menace = 8.;
        self.hold(&[], 0.6);
        if met == Met::Flesh {
            self.guard(1.5);
            // Somebody who knows of nothing would be assassinated instead.
            let g = &mut self.g.guards[1];
            (g.wait, g.alert, g.face, g.mind, g.hp) = (99., 1., g.face * -1., Mind::Combat, 40);
        }
        self.g.attack(true);
        self.g.cut_as(stroke);
        self.g.poise.cuts.age = 99.;
        self.g.cut_meets(met, 0.);
        self.g.poise.cuts.wet = met == Met::Flesh;
        if met == Met::Flesh {
            self.g.cut_jolts(1);
        }
        self.hold(&[], seconds);
    }
    /// From here on one cut after the other, `pause` seconds apart. The rules allow `cuts::BEAT`.
    fn combo(&mut self, pause: f32) {
        self.g.menace = 8.;
        self.hold(&[], 0.6);
        self.mash = Some(pause);
    }
    /// Put the first guard in front of the player, looking the same way.
    fn guard(&mut self, ahead: f32) {
        let g = &mut self.g;
        let f = g.dir().flat().unit();
        g.guards[1].b.p = g.b.p + f * ahead;
        g.guards[1].face = f;
        // Whoever was in the middle of a fall would die of it here.
        g.guards[1].b.v = O;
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

/// Out of the fifth metre onto a guard with bare hands: the roll. The picture is taken right
/// before the impact.
fn tackle(s: &mut Scenery, toward: bool) {
    s.g.b.p = V(0., 0., 17.);
    s.anchor = Some((s.g.b.p + s.g.dir().flat().unit() * 2.4, s.g.dir().flat().unit()));
    s.drop(Look::Guard, Role::Guard, 5., toward, false, -0.05);
    while s.g.pounce.is_some_and(|_| s.g.plunge.left > 0.10) {
        // Whoever hears something turns round.
        s.g.guards[1].face = s.g.dir().flat().unit() * if toward { -1. } else { 1. };
        s.g.guards[1].stun = 0.5;
        s.hold(&[], 1. / 120.);
    }
}

/// Off a deck `up` metres high with some keys held, and BLADE pressed in the air, `after`
/// seconds past the edge. The picture is taken at that moment, so a film shows all that
/// follows. A guard stands `gap` metres from the edge, or nobody at all.
fn plunge(s: &mut Scenery, up: f32, keys: &[usize], after: f32, gap: Option<f32>, toward: bool) {
    let g = &mut s.g;
    /// Nothing overhead here, neither bridges nor pipes.
    const OPEN: V = V(0., 0., 21.4);
    let f = g.dir().flat().unit();
    // The deck is as invisible as the one of `haul`. Its edge is at the usual spot.
    g.w.push(Block::new(OPEN - f * 5. + Y * (up - 0.25), V(5., 0.25, 5.)));
    g.b.p = OPEN - f * 1.3 + Y * up;
    g.b.ground = true;
    g.pitch = -0.55;
    if let Some(gap) = gap {
        g.guards[1].b.p = OPEN + f * gap;
        g.guards[1].face = f * if toward { -1. } else { 1. };
        g.guards[1].wait = 99.;
        (g.guards[1].look, g.guards[1].role) = (Look::Guard, Role::Guard);
    }
    let jumps = keys.contains(&SPACE);
    let run: Vec<usize> = keys.iter().copied().filter(|&k| k != SPACE).collect();
    for _ in 0..400 {
        // Jump right at the edge.
        let near = (OPEN - s.g.b.p).dot(f) < 0.12;
        s.hold(if jumps && near { keys } else { &run }, 1. / 120.);
        if !s.g.b.ground {
            break;
        }
    }
    s.hold(&run, after);
    s.g.attack(true);
    s.hold(&run, 0.);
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

/// What a drop kill leaves behind, `when` seconds after the blow. The victim stands at `at`
/// and looks along `yaw`, the player leaps from `up` metres above. The picture is taken from
/// `eye` and shows `to`, both seen from the victim: right, up, ahead.
fn gore(s: &mut Scenery, at: V, yaw: f32, up: f32, when: f32, eye: V, to: V) {
    let (f, r) = (V(yaw.sin(), 0., -yaw.cos()), V(yaw.cos(), 0., yaw.sin()));
    killed(s, at, yaw, up, when);
    let g = &mut s.g;
    let place = |q: V| at + r * q.0 + Y * q.1 + f * q.2;
    let d = place(to) - place(eye);
    g.b.p = g.b.p + place(eye) - g.eye();
    (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.atan2(d.flat().len()));
}

/// The same without looking at it: a guard at `at` has been dropped on from `up` metres
/// above, `when` seconds ago.
fn killed(s: &mut Scenery, at: V, yaw: f32, up: f32, when: f32) {
    let f = V(yaw.sin(), 0., -yaw.cos());
    (s.g.b, s.g.yaw) = (body(at - f * 1.7), yaw);
    // Late enough for the card with the keys and the first call to be over.
    s.g.clock = 100.;
    s.drop(Look::Guard, Role::Guard, up, false, true, when.min(0.8));
    s.hold(&[], (when - 0.8).max(0.));
}

/// Every outline a mark can have, laid out on the floor of the offices.
fn chart(s: &mut Scenery) {
    use stains::{Form, Mark, Spill, Stain};
    let mid = V(-12., 5., -40.);
    let mut marks = Vec::new();
    let mut put = |form: Form, x: f32, z: f32, wide: f32, ratio: f32| {
        let luck = (x * 7.31 + z * 3.17 + ratio).fract().abs();
        marks.push(Mark { form, p: mid + V(x, 0., z), n: Y, way: X, wide, long: wide * ratio, born: 0., luck });
    };
    for k in 0..6 {
        let x = -0.80 + k as f32 * 0.32;
        put(Form::Drop, x, -0.42, 0.004 + 0.003 * k as f32, 1.);
        put(Form::Drop, x, -0.30, 0.016, 1. + 0.7 * k as f32);
        put(Form::Burst, x, -0.08, 0.03 + 0.012 * k as f32, 1. + 0.15 * k as f32);
        put(Form::Burst, x, 0.22, 0.11, 1. + 0.15 * (k % 3) as f32);
        put(Form::Run, x, 0.44, 0.0026 + 0.0005 * k as f32, 60.);
    }
    s.g.stains.push(Stain { nr: 1, kind: Spill::Floor, p: mid, marks, edge: [0.; 4], age: 4., left: 1., rain: false, from: None, who: None, cut: O, much: 0. });
    s.g.b = body(mid + Z * 0.28);
    (s.g.yaw, s.g.pitch) = (0., -1.40);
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
/// The left hand makes the gesture of a power. The rest of the power does not happen, so
/// that nothing hides the hand.
fn gesture(s: &mut Scenery, power: usize) {
    s.hold(&[], 0.4);
    s.g.poise.casts(power, false);
}
/// The left hand has nothing to do and starts to play (lefthand.rs).
fn fidget(s: &mut Scenery, what: usize) {
    s.g.poise.leisure = 1.;
    s.hold(&[], 0.4);
    (s.g.poise.whim, s.g.poise.fidget) = (what, 0.);
}
/// In front of a pipe on the tower side of the approach, climbing for a while.
fn climbing(s: &mut Scenery, route: usize, seconds: f32) {
    let r = &pipes::ROUTES[route];
    s.g.b.p = r.hang(r.foot.1 + 0.02) + r.out * 0.2;
    s.g.yaw = (-r.out.0).atan2(r.out.2);
    s.g.pitch = 0.25;
    s.hold(&[W], seconds);
}

/// On a route: `up` metres above its foot, looking `pitch` up, holding `keys` for a while.
/// Start here for a film of the hands.
fn hanging(s: &mut Scenery, route: usize, up: f32, pitch: f32, keys: &[usize], seconds: f32) {
    let r = &pipes::ROUTES[route];
    s.g.b.p = r.hang(r.foot.1 + up) + r.out * 0.1;
    s.g.b.ground = false;
    s.g.yaw = (-r.out.0).atan2(r.out.2);
    s.g.pitch = pitch.max(-0.4);
    s.hold(&[W], 0.35);
    s.g.pitch = pitch;
    s.hold(keys, seconds);
}
/// Jump onto a route from the ground, up to the moment of the catch.
fn leaping(s: &mut Scenery, route: usize, pitch: f32) {
    let r = &pipes::ROUTES[route];
    s.g.b.p = r.hang(r.foot.1 + 0.02) + r.out * 1.6;
    s.g.yaw = (-r.out.0).atan2(r.out.2);
    s.g.pitch = pitch;
    s.hold(&[], 0.3);
    for _ in 0..200 {
        if s.g.climber.on.is_some() {
            break;
        }
        s.hold(&[W, SPACE], 1. / 120.);
    }
    s.hold(&[W], 0.);
}
/// Run and jump at a crate whose top is `tall` metres up, until the hands are on it.
fn ledge(s: &mut Scenery, tall: f32, pitch: f32) {
    s.g.b.p = RUN_UP;
    // Low ones are out of the way of a good jump. The player comes down on them.
    let at = RUN_UP - Z * if tall < 1.2 { 4.9 } else { 2.6 };
    s.g.w.push(Block::new(at + Y * (tall - 1.1 - 0.5), V(0.5, 0.5, 0.5)));
    s.g.boxes[0].p = at + Y * (tall - 0.55);
    s.g.pitch = pitch;
    s.hold(&[], 0.3);
    s.g.jump_buffer = 0.;
    for i in 0..200 {
        if s.g.mantle.is_some() {
            break;
        }
        s.hold(if i < 30 { &[W] } else { &[W, SPACE] }, 1. / 120.);
    }
    s.hold(&[W], 0.);
}

/// Standing in the white light of the lobby, facing the street.
fn indoors(s: &mut Scenery) {
    s.g.b.p = V(0., 0.3, -40.);
    s.g.yaw = std::f32::consts::PI;
    s.hold(&[], 1.)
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
        shot("hero-ladder", from(125., 2.6, 1.5, 1.1), |s| hanging(s, 12, 0.4, 0.1, &[W], 0.4)),
        shot("hero-ladder-rest", from(125., 2.6, 1.5, 1.1), |s| hanging(s, 12, 1.2, 0.1, &[], 1.5)),
        shot("hero-ladder-down", from(125., 2.6, 1.5, 1.1), |s| hanging(s, 12, 2.4, 0.1, &[S], 0.2)),
        shot("hero-ladder-impulse", from(125., 2.6, 1.5, 1.1), |s| {
            hanging(s, 12, 1.2, 0.1, &[], 1.5);
            s.g.power(3);
            s.hold(&[], 0.)
        }),
        shot("hero-scale", from(125., 2.6, 1.5, 1.1), |s| hanging(s, 0, 3., 0.1, &[W], 0.6)),
        shot("hero-top", from(100., 3.2, 2.2, 1.4), |s| hanging(s, 0, 9.2, 0.1, &[W], 0.5)),
        shot("hero-ledge-10", from(100., 3.0, 1.5, 0.9), |s| ledge(s, 1.0, 0.)),
        shot("hero-ledge-15", from(100., 3.0, 1.5, 0.9), |s| ledge(s, 1.5, 0.)),
        shot("hero-ledge-20", from(100., 3.0, 1.5, 0.9), |s| ledge(s, 2.0, 0.)),
        shot("hero-back", from(180., 2.9, 1.35, 0.95), stand),
        shot("hero-front", from(0., 2.9, 1.35, 0.95), stand),
        shot("hero-left", from(90., 2.9, 1.35, 0.95), stand),
        shot("hero-right", from(-90., 2.9, 1.35, 0.95), stand),
        shot("hero-quarter", from(145., 2.6, 1.7, 1.0), stand),
        shot("hero-face", from(22., 0.95, 1.62, 1.56), stand),
        // The mask from close by, from both sides, across a street and in white light.
        shot("hero-mask-near", from(4., 0.62, 1.62, 1.60), stand),
        shot("hero-mask-right", from(-52., 0.70, 1.62, 1.58), stand),
        shot("hero-mask-left", from(62., 0.70, 1.62, 1.58), stand),
        shot("hero-mask-four", from(-14., 4., 1.55, 1.15), stand),
        shot("hero-mask-fifteen", from(8., 15., 1.6, 1.1), stand),
        shot("hero-lobby", from(-18., 2.6, 1.45, 1.0), indoors),
        shot("hero-lobby-near", from(-10., 0.85, 1.62, 1.52), indoors),
        shot("hero-lobby-back", from(158., 2.6, 1.7, 1.0), indoors),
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
        // The slide as a movement, for films: the drop into it (`dev/film hero-slide-in 0.03 16`),
        // up into the run with SPRINT held, onto the feet in a crouch without, and from behind.
        shot("hero-slide-in", from(75., 3.3, 1., 0.5), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            s.then.push((0.03, |s| s.down = vec![W, SHIFT, CTRL]));
        }),
        shot("hero-slide-run", from(-75., 3.3, 1., 0.5), |s| {
            // West of the middle: on this side of the street a camera beside the usual run-up
            // goes through a stack of crates.
            s.g.b.p = RUN_UP + V(-1.5, 0., 0.);
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.1);
            s.hold(&[W, SHIFT], 0.5)
        }),
        shot("hero-slide-crouch", from(75., 3.3, 1., 0.5), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.1);
            s.hold(&[CTRL], 1.7)
        }),
        // Out of the landing of a sprint jump (`dev/film hero-land-slide 0.03 16`).
        shot("hero-land-slide", from(-75., 3.3, 1., 0.5), |s| {
            duet::land_slide(s, &[W, SHIFT]);
            // Where no stack of crates stands between the camera and the landing.
            s.g.b.p.0 -= 1.5;
        }),
        shot("hero-slide-back", from(205., 3.1, 1.3, 0.5), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.35)
        }),
        // The first steps of a sprint, and the last (`dev/film hero-sprint-start 0.03 16`).
        shot("hero-sprint-start", from(90., 3.4, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[], 0.3);
            s.then.push((0.03, |s| s.down = vec![W, SHIFT]));
        }),
        shot("hero-sprint-stop", from(90., 3.4, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.9);
            s.then.push((0.03, |s| s.down = Vec::new()));
        }),
        // The blade out at a sprint: low behind the hip.
        shot("hero-sprint-armed", from(120., 3.2, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            s.g.menace = 5.;
            s.hold(&[W, SHIFT], 0.9)
        }),
        // The blade arm of a sprint from its own side, close: the blade lies back along the
        // forearm. Then the same in a slide, and after a slide that ended in a crouch.
        shot("hero-dash-right", from(-70., 2.3, 1.2, 1.0), |s| {
            s.g.b.p = RUN_UP + V(-1.5, 0., 0.);
            s.g.menace = 5.;
            s.hold(&[W, SHIFT], 0.9)
        }),
        shot("hero-dash-slide", from(-70., 2.6, 0.9, 0.5), |s| {
            s.g.b.p = RUN_UP + V(-1.5, 0., 0.);
            s.g.menace = 5.;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.3)
        }),
        // The slide lasts 0.9 s from full speed, so the picture is taken well after it, and
        // from farther east than the other two, where nothing stands behind the camera.
        shot("hero-dash-crouch", from(-70., 2.6, 0.9, 0.5), |s| {
            s.g.b.p = RUN_UP + V(0.8, 0., 0.);
            s.g.menace = 5.;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.1);
            s.hold(&[CTRL], 1.7)
        }),
        // The spray of a slide on the wet street, from the side it is thrown to (skid.rs).
        shot("hero-slide-spray", from(40., 2.6, 0.7, 0.4), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.22)
        }),
        // The dust of a slide on the dry stone of the lobby. The hall is too full for a
        // run-up, so the slide is put there as it is a tenth of a second after its start.
        shot("hero-slide-dust", from(40., 2.6, 0.7, 0.4), |s| {
            s.g.b.p = cheats::PLACES.iter().find(|p| p.0 == "LOBBY").map_or(RUN_UP, |p| p.1 - Z * 2.);
            s.g.yaw = 0.;
            s.hold(&[], 0.2);
            (s.g.b.v, s.g.slide, s.g.crouch, s.g.knelt) = (V(0., 0., -8.), skid::LASTS - 0.05, true, true);
            s.hold(&[W, SHIFT, CTRL], 0.2)
        }),
        // The same from behind, where the two sides of it show as a V.
        shot("hero-spray-behind", from(180., 3.0, 0.9, 0.3), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.22)
        }),
        // The hands from close by: five fingers, as in the first person (gloves.rs).
        shot("hero-hands-right", from(-50., 1.0, 1.0, 0.95), stand),
        shot("hero-hands-left", from(50., 1.0, 1.0, 0.95), stand),
        shot("hero-hands-back", from(180., 1.2, 1.1, 0.9), stand),
        shot("hero-hands-push", from(60., 1.3, 1.5, 1.3), |s| impulse(s, 0.14, false)),
        // Along a row of crates: the coat lies against them (hem.rs).
        shot("hero-slide-crates", from(150., 2.4, 0.9, 0.4), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            let way = s.g.dir().flat().unit();
            let side = V(-way.2, 0., way.0);
            for k in 0..s.g.boxes.len().min(3) {
                s.g.boxes[k].p = s.g.b.p + side * 0.88 + way * (0.9 + 1.1 * k as f32) + Y * 0.55;
                s.g.boxes[k].v = O;
            }
            s.hold(&[W, SHIFT, CTRL], 0.3)
        }),
        // The same from above, and with the row on the other side, where the hand is on the floor.
        shot("hero-slide-crates-top", from(178., 1.5, 2.6, 0.3), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            let way = s.g.dir().flat().unit();
            let side = V(-way.2, 0., way.0);
            for k in 0..s.g.boxes.len().min(3) {
                s.g.boxes[k].p = s.g.b.p + side * 0.88 + way * (0.9 + 1.1 * k as f32) + Y * 0.55;
                s.g.boxes[k].v = O;
            }
            s.hold(&[W, SHIFT, CTRL], 0.3)
        }),
        shot("hero-slide-crates-left", from(178., 1.5, 2.6, 0.3), |s| {
            s.g.b.p = RUN_UP;
            s.hold(&[W, SHIFT], 0.7);
            let way = s.g.dir().flat().unit();
            let side = V(-way.2, 0., way.0);
            for k in 0..s.g.boxes.len().min(3) {
                s.g.boxes[k].p = s.g.b.p + side * -0.88 + way * (0.9 + 1.1 * k as f32) + Y * 0.55;
                s.g.boxes[k].v = O;
            }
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
            s.g.fire();
            s.hold(&[], 0.10)
        }),
        // The same from the key on: `film hero-shot 0.0167 12`.
        shot("hero-shot", from(60., 2.3, 1.5, 1.2), |s| {
            s.hold(&[], 0.4);
            s.g.fire()
        }),
        shot("hero-shot-back", from(200., 2.6, 1.8, 1.2), |s| {
            s.hold(&[], 0.4);
            s.g.fire()
        }),
        // The launcher under the wrist, from close by.
        shot("hero-launcher", from(-25., 1.3, 1.75, 1.35), |s| {
            s.g.attack(false);
            s.hold(&[], 0.35)
        }),
        // The same arm from the front and from above, held out.
        shot("hero-launcher-front", from(20., 1.1, 1.35, 1.2), |s| {
            s.g.attack(false);
            s.hold(&[], 0.09)
        }),
        shot("hero-launcher-top", from(75., 1.0, 1.9, 1.25), |s| {
            s.g.attack(false);
            s.hold(&[], 0.12)
        }),
        shot("hero-launcher-prongs", from(75., 1.0, 1.9, 1.25), |s| {
            loaded(s, SHOCK, 4);
            s.g.attack(false);
            s.hold(&[], 0.12);
            s.g.poise.prongs = 1.;
            s.g.arc.on = 1.
        }),
        shot("hero-cast", from(30., 2.8, 1.4, 1.0), |s| {
            s.g.power(3);
            s.hold(&[], 0.13)
        }),
        // Impulse from behind, the way the third person sees it.
        shot("hero-impulse-0", from(155., 3.0, 1.75, 1.2), |s| impulse(s, 0.07, false)),
        shot("hero-impulse-1", from(155., 3.0, 1.75, 1.2), |s| impulse(s, 0.16, false)),
        shot("hero-impulse-2", from(60., 2.8, 1.4, 1.0), |s| impulse(s, 0.12, false)),
        // Overclock, Ghostwire and Blackout at their clearest moment.
        shot("hero-overclock", from(35., 2.5, 1.5, 1.2), |s| {
            gesture(s, 1);
            s.hold(&[], 0.20)
        }),
        shot("hero-ghostwire", from(60., 2.5, 1.5, 1.2), |s| {
            gesture(s, 2);
            s.hold(&[], 0.16)
        }),
        shot("hero-blackout", from(20., 2.5, 1.5, 1.2), |s| {
            gesture(s, 4);
            s.hold(&[], 0.28)
        }),
        shot("hero-cut-a0", from(20., 3., 1.4, 1.0), |s| {
            s.cut(Stroke::Down, Met::Air, 0.05)
        }),
        shot("hero-cut-a1", from(20., 3., 1.4, 1.0), |s| {
            s.cut(Stroke::Down, Met::Air, 0.10)
        }),
        shot("hero-cut-a2", from(20., 3., 1.4, 1.0), |s| {
            s.cut(Stroke::Down, Met::Air, 0.22)
        }),
        // The five cuts: "film hero-cut-a 0.03 16" and so on.
        shot("hero-cut-a", from(20., 3., 1.4, 1.0), |s| s.cut(Stroke::Down, Met::Air, 0.)),
        shot("hero-cut-b", from(20., 3., 1.4, 1.0), |s| s.cut(Stroke::Back, Met::Air, 0.)),
        shot("hero-cut-c", from(20., 3., 1.4, 1.0), |s| s.cut(Stroke::Sweep, Met::Air, 0.)),
        shot("hero-cut-d", from(20., 3., 1.4, 1.0), |s| s.cut(Stroke::Up, Met::Air, 0.)),
        shot("hero-cut-e", from(20., 3., 1.4, 1.0), |s| s.cut(Stroke::Over, Met::Air, 0.)),
        shot("hero-cut-f", from(20., 3., 1.4, 1.0), |s| s.cut(Stroke::Cross, Met::Air, 0.)),
        shot("hero-thrust", from(60., 3., 1.4, 1.0), |s| s.cut(Stroke::Thrust, Met::Air, 0.)),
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
        shot("throw-hero", from(80., 5.2, 1.6, 1.0), |s| s.heave(Look::Guard, 0.3, 0., 0.)),
        shot("throw-far", from(110., 7., 2.0, 0.6), |s| {
            s.g.b.p = RUN_UP;
            s.g.owned[Upgrade::Strength as usize] = true;
            s.heave(Look::Civilian(0), 0.6, 0.02, 0.)
        }),
        shot("throw-fly", from(-80., 3.4, 1.5, 0.8), |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Civilian(1), 0.4, 0.01, 0.)
        }),
        shot("throw-fly-guard", from(-70., 3.0, 1.5, 0.8), |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Guard, 0.6, 0.01, 0.)
        }),
        // On the floor, and up again.
        shot("throw-rise", from(-70., 3.4, 1.5, 0.7), |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Civilian(1), 0.6, 1.2, 2.6);
            s.hold(&[], 2.4)
        }),
        shot("throw-lay", from(60., 3.6, 1.6, 0.7), |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Civilian(1), 0., 0., 0.);
            s.g.windup = None;
            s.g.interact()
        }),
        // Off a balcony of the atrium, over its railing.
        shot("throw-rail", from(120., 4.5, 1.7, 0.7), |s| {
            (s.g.b.p, s.g.yaw) = (V(0., 5., -44.3), 0.);
            s.heave(Look::Worker(0), 0.6, 0.02, 0.)
        }),
        // Down the stairs of the station.
        shot("throw-fly-stairs", from(170., 3.0, 2.0, 0.4), |s| {
            (s.g.b.p, s.g.yaw) = (V(-26.5, 0., 13.4), 0.);
            s.g.pitch = -0.2;
            s.heave(Look::Guard, 0.6, 0.02, 0.)
        }),
        // Through a pane.
        shot("throw-glass", from(70., 4.6, 1.6, 0.9), |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            let at = s.g.b.p + s.g.dir().flat() * 2. + Y * 1.2;
            s.g.w.push(Block { kind: Kind::Glass, ..Block::new(at, V(1.5, 1.2, 0.02)) });
            s.heave(Look::Scientist(0), 0.6, 0.02, 0.)
        }),
        shot("throw-hit", from(70., 4.6, 1.6, 0.8), |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Executive(0), 0.6, 0.02, 2.6)
        }),
        shot("hero-bottle", from(-40., 1.7, 1.2, 0.9), |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            s.hold(&[], 0.5)
        }),
        shot("hero-plunge-step", from(75., 3.6, 1.3, 0.8), |s| plunge(s, 3., &[W], 0.12, Some(1.7), false)),
        shot("hero-plunge-run", from(75., 3.6, 1.3, 0.8), |s| plunge(s, 3.5, &[W, SHIFT], 0.05, Some(3.2), false)),
        shot("hero-plunge-high", from(75., 3.6, 1.3, 0.8), |s| plunge(s, 8., &[W], 0.1, Some(2.5), true)),
        shot("hero-plunge-jump", from(75., 3.6, 1.3, 0.8), |s| plunge(s, 1.5, &[W, SPACE], 0.15, Some(2.2), false)),
        shot("hero-plunge-empty", from(75., 3.6, 1.3, 0.8), |s| plunge(s, 3., &[W], 0.1, None, false)),
        shot("hero-quiet-drop-1", from(75., 3., 1.4, 0.7), |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.2)),
        shot("hero-quiet-drop-2", from(75., 3., 1.4, 0.7), |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.45)),
        shot("hero-tackle", from(75., 3.4, 1.2, 0.5), |s| tackle(s, false)),
        shot("hero-tackle-front", from(-60., 4.6, 1.5, 0.7), |s| tackle(s, true)),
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
        shot("hero-drop-1", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.03)),
        shot("hero-drop-2", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.12)),
        shot("hero-drop-3", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.3)),
        shot("hero-drop-4", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.48)),
        shot("hero-drop-5", from(75., 3.4, 1.6, 0.9), |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.75)),
        // All that a drop kill leaves behind, seen from above.
        shot("hero-gore-street", from(-35., 2.6, 3.6, 0.1), |s| killed(s, V(0., 0., 18.), 0., 4., 2.5)),
        shot("hero-gore-lobby", from(-35., 2.6, 3.6, 0.1), |s| killed(s, V(3.6, 0.3, -49.4), -0.5, 4., 3.)),
        shot("hero-gore-office", from(-35., 2.6, 3.0, 0.1), |s| killed(s, V(-12., 5., -40.), 0., 2.2, 3.)),
        shot("hero-haul-0", from(75., 3.4, 1.6, 0.9), |s| s.haul(-0.25)),
        shot("hero-haul-1", from(75., 3.4, 1.6, 0.9), |s| s.haul(0.03)),
        shot("hero-haul-2", from(75., 3.4, 1.6, 0.9), |s| s.haul(0.15)),
        shot("hero-haul-3", from(75., 3.4, 1.6, 0.9), |s| s.haul(0.30)),
        shot("hero-haul-4", from(75., 3.4, 1.6, 0.9), |s| s.haul(0.50)),
        shot("hero-haul-5", from(75., 3.4, 1.6, 0.9), |s| s.haul(0.70)),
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
        // Strips for climbing, for example `film climb-ladder 0.0333 24`.
        shot("climb-ladder", |s| hanging(s, 1, 3., 0.25, &[W], 0.6)),
        shot("climb-ladder-level", |s| hanging(s, 1, 3., 0., &[W], 0.6)),
        shot("climb-ladder-high", |s| hanging(s, 1, 3., 0.8, &[W], 0.6)),
        shot("climb-ladder-low", |s| hanging(s, 1, 3., -0.5, &[W], 0.6)),
        shot("climb-ladder-down", |s| hanging(s, 1, 9., -0.4, &[S], 0.6)),
        shot("climb-ladder-feet", |s| hanging(s, 1, 3., -1.1, &[S], 0.6)),
        shot("climb-ladder-rest", |s| hanging(s, 1, 3., 0.1, &[], 2.)),
        shot("climb-pipe", |s| hanging(s, 0, 3., 0.25, &[W], 0.6)),
        shot("climb-pipe-rest", |s| hanging(s, 0, 3., 0.1, &[], 2.)),
        shot("climb-bundle-rest", |s| hanging(s, 3, 3., 0.1, &[], 2.)),
        shot("climb-chain-rest", |s| hanging(s, 8, 3., 0.1, &[], 2.)),
        shot("climb-chain", |s| hanging(s, 8, 3., 0.25, &[W], 0.6)),
        shot("climb-catch", |s| leaping(s, 1, 0.15)),
        shot("climb-catch-pipe", |s| leaping(s, 0, 0.15)),
        shot("climb-top", |s| hanging(s, 1, 13.2, 0.1, &[W], 0.4)),
        shot("climb-top-pipe", |s| hanging(s, 0, 9.2, -0.2, &[W], 0.4)),
        shot("climb-aside", |s| {
            hanging(s, 1, 3., 0., &[], 1.);
            s.g.yaw += 1.3;
            s.hold(&[], 0.3)
        }),
        shot("climb-behind", |s| {
            hanging(s, 1, 3., 0., &[], 1.);
            s.g.yaw += 2.8;
            s.hold(&[], 0.3)
        }),
        shot("climb-aim", |s| {
            hanging(s, 1, 3., 0.1, &[], 1.);
            s.g.aim = true;
            s.hold(&[], 0.)
        }),
        shot("climb-blade", |s| {
            hanging(s, 1, 3., 0.1, &[], 1.);
            s.g.attack(true);
            s.hold(&[], 0.)
        }),
        shot("climb-shoot", |s| {
            hanging(s, 1, 3., 0.1, &[], 1.);
            s.g.fire();
            s.hold(&[], 0.)
        }),
        shot("climb-impulse", |s| {
            hanging(s, 1, 3., 0.1, &[], 1.);
            s.g.power(3);
            s.hold(&[], 0.)
        }),
        shot("climb-ledge-10", |s| ledge(s, 1.0, 0.)),
        shot("climb-ledge-15", |s| ledge(s, 1.5, 0.)),
        shot("climb-ledge-20", |s| ledge(s, 2.0, 0.)),
        shot("climb-ledge-26", |s| ledge(s, 2.6, 0.2)),
        shot("climb-ledge-10-low", |s| ledge(s, 1.0, -0.7)),
        shot("climb-ledge-15-low", |s| ledge(s, 1.5, -0.7)),
        shot("climb-ledge-20-low", |s| ledge(s, 2.0, -0.7)),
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
        // One finger after the other, to see that there are five: `film hands-wave 0.1 24`.
        shot("hands-wave", |s| {
            s.hold(&[], 0.3);
            s.targets.figure.trial = Some(s.g.poise.clock);
        }),
        shot("hands-wave-half", |s| {
            s.hold(&[], 0.3);
            s.targets.figure.trial = Some(s.g.poise.clock);
            s.hold(&[], 0.80)
        }),
        Shot { name: "hands-narrow", camera: None, fov: 56., play: rest },
        Shot { name: "hands-wide", camera: None, fov: 100., play: rest },
        shot("hands-walk", |s| s.hold(&[W], 0.8)),
        shot("hands-sprint", |s| s.hold(&[W, SHIFT], 0.8)),
        // The whole slide through the eyes, from the key on: `dev/film hands-slide 0.0667 16`.
        shot("hands-slide", |s| duet::slide(s, &[W, CTRL])),
        // The same spray through the eyes, which look a little down as one does in a slide.
        shot("eyes-slide-spray", |s| {
            s.g.b.p = RUN_UP;
            s.g.pitch = -0.3;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.22)
        }),
        // A slide seen from outside, as T shows it: the camera comes down with the body (boom.rs), or the
        // body would lie at the very bottom behind the row of powers. `dev/film slide-third 0.05 16`
        // shows the way down and up again. Then the same looking back over the shoulder.
        shot("slide-third", |s| {
            s.g.third = true;
            s.g.b.p = RUN_UP;
            s.g.pitch = 0.;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.3);
            s.down = vec![W, SHIFT, CTRL];
        }),
        shot("slide-third-back", |s| {
            s.g.third = true;
            s.g.b.p = RUN_UP;
            s.g.pitch = 0.;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.2);
            s.g.yaw += 2.6;
            s.hold(&[W, SHIFT, CTRL], 0.15);
            s.down = vec![W, SHIFT, CTRL];
        }),
        // And looking straight ahead: nothing of it may lie across the picture.
        shot("eyes-spray-level", |s| {
            s.g.b.p = RUN_UP;
            s.g.pitch = 0.;
            s.hold(&[W, SHIFT], 0.7);
            s.hold(&[W, SHIFT, CTRL], 0.22)
        }),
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
        // For films of the left hand: each begins just before the key is pressed, so that
        // the first pictures show the rest. `film hands-left-shot 0.0167 24`.
        shot("hands-left-shot", |s| {
            s.hold(&[], 0.4);
            s.g.fire()
        }),
        // The same in a narrow and in a wide picture.
        Shot { name: "shot-narrow", camera: None, fov: 56., play: |s| { s.g.fire(); s.hold(&[], 0.10) } },
        Shot { name: "shot-wide", camera: None, fov: 100., play: |s| { s.g.fire(); s.hold(&[], 0.10) } },
        // A second shot in the middle of the ready position, and one as early as possible.
        shot("hands-left-again", |s| {
            s.hold(&[], 0.4);
            s.g.fire();
            s.hold(&[], 0.64);
            s.g.fire()
        }),
        shot("hands-left-overclock", |s| gesture(s, 1)),
        shot("hands-left-ghostwire", |s| gesture(s, 2)),
        shot("hands-left-blackout", |s| gesture(s, 4)),
        shot("hands-left-glitch", |s| {
            s.g.aim = true;
            s.hold(&[], 0.4);
            s.g.aim = false;
            s.g.poise.casts(0, false)
        }),
        shot("hands-left-round", |s| {
            s.hold(&[], 0.4);
            s.g.cycle(1)
        }),
        // The ARC burns for a moment and breaks off (arc.rs does the same with the trigger).
        shot("hands-left-arc", |s| {
            s.hold(&[], 0.4);
            for i in 0..60 {
                s.g.arc.on = (i as f32 / 12.).min(1.);
                s.hold(&[], 1. / 120.);
            }
        }),
        shot("hands-left-arc-off", |s| {
            s.hold(&[], 0.4);
            for i in (0..40).rev() {
                s.g.arc.on = (i as f32 / 12.).min(1.);
                s.hold(&[], 1. / 120.);
            }
        }),
        // Nothing left to fire.
        shot("hands-left-empty", |s| {
            s.hold(&[], 0.4);
            s.g.ammo[s.g.round] = 0;
            s.g.fire()
        }),
        // A shot in a sprint.
        shot("hands-left-dash-shot", |s| {
            s.hold(&[W, SHIFT], 0.8);
            s.g.fire()
        }),
        // Shooting on the heels of a Glitch, before its gesture is over.
        shot("hands-left-glitch-shot", |s| {
            s.g.aim = true;
            s.hold(&[], 0.4);
            s.g.aim = false;
            s.g.poise.casts(0, false);
            s.hold(&[], 0.05);
            s.g.fire()
        }),
        shot("hands-left-roll", |s| fidget(s, 0)),
        shot("hands-left-stretch", |s| fidget(s, 1)),
        shot("hands-left-rub", |s| fidget(s, 2)),
        shot("hands-left-glance", |s| fidget(s, 3)),
        shot("hands-left-walk", |s| s.hold(&[W], 0.8)),
        shot("hands-left-dash", |s| s.hold(&[W, SHIFT], 0.8)),
        shot("hands-left-creep", |s| s.hold(&[W, CTRL], 1.2)),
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
        // The other rounds, one shot each, and a launcher that is empty.
        shot("hands-round-emp", |s| loaded(s, EMP, 4)),
        shot("hands-round-blast", |s| loaded(s, BLAST, 2)),
        shot("hands-round-lure", |s| loaded(s, LURE, 1)),
        shot("hands-round-empty", |s| loaded(s, SHOCK, 0)),
        // The last round: the carriage stays open.
        shot("hands-shot-last", |s| {
            s.g.ammo[s.g.round] = 1;
            s.g.attack(false);
            s.hold(&[], 0.03)
        }),
        // The prongs of the ARC, out. In a film they fold in again.
        shot("hands-prongs", |s| {
            loaded(s, SHOCK, 4);
            s.g.poise.prongs = 1.
        }),
        shot("hands-prongs-lit", |s| {
            loaded(s, SHOCK, 4);
            s.g.poise.prongs = 1.;
            s.g.arc.on = 1.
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
        // Every cut from the press of the key: "film hands-cut-a 0.0167 24".
        shot("hands-cut-a", |s| s.cut(Stroke::Down, Met::Air, 0.)),
        shot("hands-cut-b", |s| s.cut(Stroke::Back, Met::Air, 0.)),
        shot("hands-cut-c", |s| s.cut(Stroke::Sweep, Met::Air, 0.)),
        shot("hands-cut-d", |s| s.cut(Stroke::Up, Met::Air, 0.)),
        shot("hands-cut-e", |s| s.cut(Stroke::Over, Met::Air, 0.)),
        shot("hands-cut-f", |s| s.cut(Stroke::Cross, Met::Air, 0.)),
        shot("hands-thrust", |s| s.cut(Stroke::Thrust, Met::Air, 0.)),
        // Into a body, against a wall.
        shot("hands-cut-flesh", |s| s.cut(Stroke::Down, Met::Flesh, 0.)),
        shot("hands-blood", |s| s.cut(Stroke::Down, Met::Flesh, 1.4)),
        shot("hands-cut-steel", |s| s.cut(Stroke::Down, Met::Steel, 0.)),
        Shot { name: "hands-cut-wide", camera: None, fov: 100., play: |s| s.cut(Stroke::Down, Met::Air, 0.) },
        Shot { name: "hands-cut-narrow", camera: None, fov: 56., play: |s| s.cut(Stroke::Down, Met::Air, 0.) },
        // The same with everything the rules do: against a wall, and at a heavy guard who
        // looks this way.
        shot("hands-real-wall", |s| {
            s.g.menace = 8.;
            s.hold(&[], 0.6);
            s.g.yaw += 1.57;
            let ahead = s.g.dir().flat().unit();
            let far = wall(&s.g.scene(), s.g.eye(), ahead);
            s.g.b.p = s.g.b.p + ahead * (far - 1.3);
            s.hold(&[], 0.1);
            s.g.key(9);
        }),
        // Every cut into somebody who looks this way and survives it, and one that kills.
        shot("hands-reel", |s| {
            s.g.guards[1].hp = 40;
            s.combo(0.5);
            s.guard(2.1);
            let me = s.g.b.p;
            let g = &mut s.g.guards[1];
            (g.wait, g.alert, g.face) = (99., 1., (me - g.b.p).flat().unit());
        }),
        shot("hands-real-heavy", |s| {
            s.g.menace = 8.;
            s.hold(&[], 0.6);
            s.guard(1.6);
            let me = s.g.b.p;
            let g = &mut s.g.guards[1];
            (g.role, g.look, g.hp) = (Role::Enforcer, Look::Enforcer, 5);
            (g.wait, g.alert, g.face) = (99., 1., (me - g.b.p).flat().unit());
            s.g.key(9);
        }),
        // The middle of each, as a single picture.
        shot("hands-mid-a", |s| s.cut(Stroke::Down, Met::Air, cuts::CROSS)),
        shot("hands-mid-b", |s| s.cut(Stroke::Back, Met::Air, cuts::CROSS)),
        shot("hands-mid-c", |s| s.cut(Stroke::Sweep, Met::Air, cuts::CROSS)),
        shot("hands-mid-d", |s| s.cut(Stroke::Up, Met::Air, cuts::CROSS)),
        shot("hands-mid-e", |s| s.cut(Stroke::Over, Met::Air, cuts::CROSS)),
        shot("hands-mid-f", |s| s.cut(Stroke::Cross, Met::Air, cuts::CROSS)),
        // One cut after the other: "film hands-combo 0.0333 64".
        shot("hands-combo", |s| s.combo(0.)),
        // Somebody who takes their time: "film hands-slow 0.05 48".
        shot("hands-slow", |s| s.combo(0.65)),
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
        // The same with somebody in heavy armour, and with a bare head.
        shot("hands-choke-heavy", |s| {
            s.guard(0.9);
            (s.g.guards[1].role, s.g.guards[1].look) = (Role::Enforcer, Look::Enforcer);
            s.g.choke();
            s.hold(&[], 0.6)
        }),
        shot("hands-choke-bare", |s| {
            s.guard(0.9);
            (s.g.guards[1].role, s.g.guards[1].look) = (Role::Civilian, Look::Executive(1));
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
        shot("throw-hands", |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Guard, 0.3, 0.01, 0.)
        }),
        shot("throw-wind-up", |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.g.carry = Some(1);
            s.g.guards[1].sleep = true;
            s.hold(&[], 0.4);
            s.g.attack(false);
            s.hold(&[keys::FIRE as usize], 0.01)
        }),
        // Walking around with somebody, looking up, down, and crouching.
        shot("throw-walk", |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            (s.g.guards[1].sleep, s.g.carry) = (true, Some(1));
            s.hold(&[W], 0.5)
        }),
        shot("throw-walk-down", |s| {
            (s.g.b.p, s.g.yaw, s.g.pitch) = (V(4., 0.3, -40.), -0.2, -0.9);
            (s.g.guards[1].sleep, s.g.carry) = (true, Some(1));
            s.hold(&[], 0.5)
        }),
        shot("throw-walk-up", |s| {
            (s.g.b.p, s.g.yaw, s.g.pitch) = (V(4., 0.3, -40.), -0.2, 0.7);
            (s.g.guards[1].sleep, s.g.carry) = (true, Some(1));
            s.hold(&[], 0.5)
        }),
        shot("throw-walk-low", |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            (s.g.guards[1].sleep, s.g.carry) = (true, Some(1));
            s.hold(&[CTRL], 0.8)
        }),
        shot("throw-hands-full", |s| s.heave(Look::Guard, 0.62, 0., 0.)),
        shot("throw-hands-hit", |s| {
            (s.g.b.p, s.g.yaw) = (V(4., 0.3, -40.), -0.2);
            s.heave(Look::Civilian(1), 0.6, 0.01, 3.)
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
            s.hold(&[], 0.06)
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
        // What a leap leaves behind: rain and neon, marble, a wall, furniture, no light.
        shot("gore-street", |s| gore(s, V(0., 0., 18.), 0., 4., 2.5, V(0.9, 1.7, -1.9), V(0.3, 0.1, 0.7))),
        shot("gore-street-low", |s| gore(s, V(0., 0., 18.), 0., 4., 2.5, V(1.8, 0.45, -0.6), V(0.2, 0.05, 1.2))),
        shot("gore-chart", chart),
        // The last moment of a fall, and the same place just after the blow, with and
        // without blood in the eyes (which has to make no difference in the middle).
        shot("gore-fall", |s| s.drop(Look::Guard, Role::Guard, 9., false, true, -0.70)),
        shot("gore-eyes", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.35)),
        shot("gore-eyes-dry", |s| {
            s.drop(Look::Guard, Role::Guard, 4., false, true, 0.35);
            s.g.smear.eyes = 99.;
        }),
        // With an option changed: nothing sudden (calm), no blood (dry), no head movement.
        shot("gore-calm-fall", |s| s.drop(Look::Guard, Role::Guard, 9., false, true, -0.70)),
        shot("gore-calm-blow", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.12)),
        shot("gore-dry-blow", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.12)),
        shot("gore-dry-crash", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.32)),
        shot("gore-dry-tear", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.49)),
        shot("gore-dry-after", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.75)),
        // In the open, where the rain has left water for them to fall into.
        shot("gore-dry-rain", |s| {
            s.g.b.p = V(0., 0., 20.6);
            s.drop(Look::Guard, Role::Guard, 4., false, true, 0.28)
        }),
        shot("gore-still-fall", |s| {
            s.g.nodding = 0.;
            s.drop(Look::Guard, Role::Guard, 9., false, true, -0.70)
        }),
        shot("gore-still-blow", |s| {
            s.g.nodding = 0.;
            s.drop(Look::Guard, Role::Guard, 4., false, true, 0.12)
        }),
        shot("gore-lobby", |s| gore(s, V(3.6, 0.3, -49.4), -0.5, 4., 3., V(0.9, 1.7, -1.7), V(0.2, 0.1, 0.9))),
        shot("gore-wall", |s| gore(s, V(-12.5, 10., -59.7), std::f32::consts::PI, 1.7, 3., V(-0.9, 1.6, -1.6), V(0.3, 0.7, 1.))),
        shot("gore-office", |s| gore(s, V(-12., 5., -40.), 0., 2.2, 3., V(1.1, 1.7, -1.6), V(0.3, 0.1, 0.8))),
        shot("gore-dark", |s| {
            s.g.power[Circuit::Offices as usize] = false;
            gore(s, V(-12., 5., -40.), 0., 2.2, 3., V(1.1, 1.7, -1.6), V(0.3, 0.1, 0.8))
        }),
        shot("gore-pool", |s| gore(s, V(3.6, 0.3, -49.4), -0.5, 4., 20., V(0.9, 1.7, -1.7), V(0.2, 0.1, 0.9))),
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
        // Indoors, on a polished floor under many lamps.
        shot("body-indoors", |s| {
            (s.g.b.p, s.g.pitch) = (V(2.5, 0.2, -48.), -1.1);
            s.hold(&[W], 0.7)
        }),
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
        // The slide beside a row of crates, looking down: the body moves away from them
        // (aside.rs) and the legs part from the crosshair (ownbody.rs), both at once.
        shot("body-slide-crates", |s| crates_beside(s, 0.88, -0.6)),
        shot("body-slide-crates-left", |s| crates_beside(s, -0.88, -0.6)),
        shot("body-slide-crates-level", |s| crates_beside(s, 0.88, -0.26)),
        shot("body-slide-crates-left-level", |s| crates_beside(s, -0.88, -0.26)),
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
        shot("plunge-step", |s| plunge(s, 3., &[W], 0.12, Some(1.7), false)),
        shot("plunge-run", |s| plunge(s, 3.5, &[W, SHIFT], 0.05, Some(3.2), false)),
        shot("plunge-high", |s| plunge(s, 8., &[W], 0.1, Some(2.5), true)),
        shot("plunge-jump", |s| plunge(s, 1.5, &[W, SPACE], 0.15, Some(2.2), false)),
        shot("plunge-empty", |s| plunge(s, 3., &[W], 0.1, None, false)),
        shot("plunge-shot", |s| {
            plunge(s, 8., &[W], 0.1, None, false);
            s.hold(&[], 0.25);
            s.g.cool = 0.;
            s.g.attack(false);
        }),
        shot("plunge-third", |s| {
            s.g.third = true;
            plunge(s, 3.5, &[W, SHIFT], 0.05, Some(3.2), false)
        }),
        shot("plunge-quiet", |s| {
            plunge(s, 3., &[W], 0.12, Some(1.7), false);
            // The same with bare hands.
            s.g.pounce = s.g.pounce.map(|p| (p.0, false));
        }),
        shot("plunge-late", |s| {
            plunge(s, 1.6, &[W], 0.1, None, false);
            s.g.plunge.armed = None;
            while !s.g.b.ground {
                s.hold(&[W], 1. / 120.);
            }
            s.guard(1.2);
            s.g.attack(true);
            s.hold(&[], 0.);
        }),
        shot("drop-0", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, -0.3)),
        shot("drop-1", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.01)),
        shot("drop-2", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.045)),
        shot("drop-3", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.12)),
        shot("drop-4", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.2)),
        shot("drop-5", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.32)),
        shot("drop-6", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.44)),
        shot("drop-7", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.49)),
        shot("drop-8", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.6)),
        shot("drop-9", |s| s.drop(Look::Guard, Role::Guard, 4., false, true, 0.85)),
        shot("front-drop-0", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.04)),
        shot("front-drop-1", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.16)),
        shot("front-drop-2", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.35)),
        shot("front-drop-3", |s| s.drop(Look::Guard, Role::Guard, 4., true, true, 0.6)),
        shot("high-drop-0", |s| {
            s.g.b.p = RUN_UP;
            s.drop(Look::Guard, Role::Guard, 9., true, true, 0.03)
        }),
        shot("high-drop-1", |s| {
            s.g.b.p = RUN_UP;
            s.drop(Look::Guard, Role::Guard, 9., true, true, 0.5)
        }),
        shot("pair-drop-0", |s| s.pair(0.1)),
        shot("pair-drop-1", |s| s.pair(0.28)),
        shot("pair-drop-2", |s| s.pair(0.34)),
        shot("pair-drop-3", |s| s.pair(0.55)),
        shot("haul-drop-0", |s| s.haul(-0.15)),
        shot("haul-drop-1", |s| s.haul(-0.4)),
        shot("haul-drop-2", |s| s.haul(0.02)),
        shot("haul-drop-3", |s| s.haul(0.14)),
        shot("haul-drop-4", |s| s.haul(0.34)),
        shot("haul-drop-5", |s| s.haul(0.6)),
        shot("quiet-drop-0", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.04)),
        shot("quiet-drop-1", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.2)),
        shot("quiet-drop-2", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.4)),
        shot("quiet-drop-3", |s| s.drop(Look::Guard, Role::Guard, 4., false, false, 0.6)),
        shot("tackle-street", |s| tackle(s, false)),
        shot("tackle-front", |s| tackle(s, true)),
        shot("tackle-calm", |s| {
            s.g.nodding = 0.;
            tackle(s, false)
        }),
        shot("tackle-third", |s| {
            s.g.third = true;
            tackle(s, false)
        }),
        shot("tackle-civilian", |s| {
            tackle(s, false);
            s.g.guards[1].look = Look::Civilian(1)
        }),
        shot("armour-drop-0", |s| s.drop(Look::Enforcer, Role::Enforcer, 4., false, true, 0.02)),
        shot("armour-drop-1", |s| s.drop(Look::Enforcer, Role::Enforcer, 4., false, true, 0.08)),
        shot("armour-drop-2", |s| s.drop(Look::Enforcer, Role::Enforcer, 4., false, true, 0.16)),
    ]
}

/// Look at the launcher with this round in it, and so many left.
fn loaded(s: &mut Scenery, round: usize, left: i32) {
    s.g.round = round - 1;
    s.g.ammo[round] = left;
    s.g.cycle(1);
    s.hold(&[], 0.6)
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
    s.g.rift.word = [2, 1, 3, 0].get(VISITOR as usize).copied().unwrap_or(0);
    (s.g.rift.tear, s.g.rift.join, s.g.rift.world, s.g.rift.heed) = (0, 0, 0, 0.);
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
/// The same with a certain way to fall apart and to come together (see rift.rs). `HEED`
/// is how awake the program is, in hundredths. Meant for films.
fn torn<const MS: u32, const PLACE: u32, const VISITOR: u32, const TEAR: u32, const JOIN: u32, const HEED: u32>(s: &mut Scenery) {
    jump::<0, PLACE, VISITOR>(s);
    (s.g.rift.tear, s.g.rift.join, s.g.rift.heed) = (TEAR, JOIN, HEED as f32 / 100.);
    s.hold(&[], MS as f32 / 1000.);
}
/// What the world is made of (rift::WORLDS), at a moment and for a film.
fn made<const MS: u32, const PLACE: u32, const WORLD: u32, const HEED: u32>(s: &mut Scenery) {
    jump::<0, PLACE, 3>(s);
    (s.g.rift.world, s.g.rift.heed) = (WORLD, HEED as f32 / 100.);
    s.hold(&[], MS as f32 / 1000.);
}
/// Nothing arranged: so many real jumps, to and fro, half a second apart. The film shows
/// the last one as the game has picked it.
fn played<const JUMPS: u32, const PLACE: u32>(s: &mut Scenery) {
    jump::<0, PLACE, 0>(s);
    for _ in 1..JUMPS {
        s.hold(&[], 0.5);
        s.g.yaw += std::f32::consts::PI;
        s.g.energy = 100.;
        s.before = Some(s.g.clone());
        s.g.power(0);
    }
    s.hold(&[], 0.008);
}
/// A message, `WORD` of rift::WORDS, to an attentive program's taste.
fn said<const WORD: u32>(s: &mut Scenery) {
    jump::<0, 1, 2>(s);
    (s.g.rift.word, s.g.rift.heed, s.g.rift.streak, s.g.rift.jumps) = (WORD, 0.8, 4, 37);
    s.hold(&[], 0.133);
}
/// The walker, so many jumps into the mission.
fn walker<const JUMPS: u32>(s: &mut Scenery) {
    jump::<0, 0, 0>(s);
    (s.g.rift.jumps, s.g.rift.visitor) = (JUMPS, if JUMPS == 36 { 13 } else { 2 });
    s.hold(&[], if JUMPS == 36 { 0.133 } else { 0.092 });
}
/// Long after a landing, in the middle of an aftershock of the kind `SLIP`.
fn after<const SLIP: u32, const PLACE: u32>(s: &mut Scenery) {
    jump::<450, PLACE, 0>(s);
    if PLACE == 3 {
        // Back towards the street, where the signs and the sky are.
        (s.g.yaw, s.g.pitch) = (std::f32::consts::PI + 0.25, 0.2);
    }
    if PLACE == 4 {
        // Up on the roofs, where there is nothing but sky.
        s.g.b.p = V(-9., 12., 1.);
        (s.g.yaw, s.g.pitch) = (0.9, 0.15);
    }
    let f = s.g.dir().flat().unit();
    s.g.guards[1].b.p = s.g.b.p + f * 5.5 + s.g.right() * 2.4;
    s.g.guards[1].b.v = O;
    let mut r = s.g.rift.clone();
    for seed in 1..4000 {
        (r.seed, r.age) = (seed, rift::LENGTH);
        while r.age < rift::QUIET {
            r.age += 0.02;
            if r.slip(false).is_some_and(|(kind, left, _)| kind as u32 == SLIP && left > 0.55 && left != 1. || kind as u32 == SLIP && SLIP != 5) {
                s.g.rift = r;
                return;
            }
        }
    }
}
/// The echo of the player at the place that was left, seen after turning round.
fn echo<const MS: u32>(s: &mut Scenery) {
    jump::<0, 0, 0>(s);
    // It keeps away from guards.
    s.g.guards.clear();
    s.hold(&[], MS as f32 / 1000.);
    s.g.yaw += std::f32::consts::PI;
}
/// What falls off the player just after a jump.
fn shed<const MS: u32>(s: &mut Scenery) {
    jump::<0, 0, 0>(s);
    s.g.guards.clear();
    s.hold(&[], MS as f32 / 1000.);
    s.g.pitch = -0.5;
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
        // Everybody and everything else, once in the street and once indoors.
        shot("glitch-who-4", jump::<133, 0, 4>),
        shot("glitch-who-hall-4", jump::<133, 1, 4>),
        shot("glitch-who-5", jump::<133, 0, 5>),
        shot("glitch-who-hall-5", jump::<133, 1, 5>),
        shot("glitch-who-6", jump::<133, 0, 6>),
        shot("glitch-who-hall-6", jump::<133, 1, 6>),
        shot("glitch-who-7", jump::<133, 0, 7>),
        shot("glitch-who-hall-7", jump::<133, 1, 7>),
        shot("glitch-who-8", jump::<133, 0, 8>),
        shot("glitch-who-hall-8", jump::<133, 1, 8>),
        shot("glitch-who-9", jump::<133, 0, 9>),
        shot("glitch-who-hall-9", jump::<133, 1, 9>),
        shot("glitch-who-10", jump::<133, 0, 10>),
        shot("glitch-who-hall-10", jump::<133, 1, 10>),
        shot("glitch-who-11", jump::<133, 0, 11>),
        shot("glitch-who-hall-11", jump::<133, 1, 11>),
        shot("glitch-who-12", jump::<133, 0, 12>),
        shot("glitch-who-hall-12", jump::<133, 1, 12>),
        shot("glitch-who-13", jump::<133, 0, 13>),
        shot("glitch-who-hall-13", jump::<133, 1, 13>),
        shot("glitch-tear-1", torn::<8, 0, 3, 1, 0, 0>),
        shot("glitch-tear-hall-1", torn::<8, 1, 3, 1, 0, 0>),
        shot("glitch-tear-2", torn::<8, 0, 3, 2, 0, 0>),
        shot("glitch-tear-hall-2", torn::<8, 1, 3, 2, 0, 0>),
        shot("glitch-tear-3", torn::<8, 0, 3, 3, 0, 0>),
        shot("glitch-tear-hall-3", torn::<8, 1, 3, 3, 0, 0>),
        shot("glitch-tear-4", torn::<8, 0, 3, 4, 0, 0>),
        shot("glitch-tear-hall-4", torn::<8, 1, 3, 4, 0, 0>),
        shot("glitch-tear-5", torn::<8, 0, 3, 5, 0, 0>),
        shot("glitch-tear-hall-5", torn::<8, 1, 3, 5, 0, 0>),
        shot("glitch-tear-6", torn::<8, 0, 3, 6, 0, 0>),
        shot("glitch-tear-hall-6", torn::<8, 1, 3, 6, 0, 0>),
        shot("glitch-tear-7", torn::<8, 0, 3, 7, 0, 0>),
        shot("glitch-tear-hall-7", torn::<8, 1, 3, 7, 0, 0>),
        shot("glitch-tear-8", torn::<8, 0, 3, 8, 0, 0>),
        shot("glitch-tear-hall-8", torn::<8, 1, 3, 8, 0, 0>),
        shot("glitch-played-3", played::<3, 0>),
        shot("glitch-played-5", played::<5, 0>),
        shot("glitch-played-7", played::<7, 0>),
        shot("glitch-played-hall-4", played::<4, 1>),
        shot("glitch-played-hall-6", played::<6, 1>),
        shot("glitch-world-1", made::<85, 0, 1, 0>),
        shot("glitch-world-hall-1", made::<85, 1, 1, 0>),
        shot("glitch-world-late-1", made::<165, 1, 1, 0>),
        shot("glitch-world-2", made::<85, 0, 2, 0>),
        shot("glitch-world-hall-2", made::<85, 1, 2, 0>),
        shot("glitch-world-late-2", made::<165, 1, 2, 0>),
        shot("glitch-world-3", made::<85, 0, 3, 0>),
        shot("glitch-world-hall-3", made::<85, 1, 3, 0>),
        shot("glitch-world-late-3", made::<165, 1, 3, 0>),
        shot("glitch-world-awake", made::<85, 0, 1, 100>),
        shot("glitch-calm-world-1", made::<85, 0, 1, 0>),
        shot("glitch-calm-world-3", made::<85, 0, 3, 0>),
        shot("glitch-join-1", torn::<150, 0, 3, 0, 1, 0>),
        shot("glitch-join-hall-1", torn::<150, 1, 3, 0, 1, 0>),
        shot("glitch-join-2", torn::<150, 0, 3, 0, 2, 0>),
        shot("glitch-join-hall-2", torn::<150, 1, 3, 0, 2, 0>),
        shot("glitch-join-3", torn::<150, 0, 3, 0, 3, 0>),
        shot("glitch-join-hall-3", torn::<150, 1, 3, 0, 3, 0>),
        shot("glitch-join-4", torn::<150, 0, 3, 0, 4, 0>),
        shot("glitch-join-hall-4", torn::<150, 1, 3, 0, 4, 0>),
        shot("glitch-join-5", torn::<150, 0, 3, 0, 5, 0>),
        shot("glitch-join-hall-5", torn::<150, 1, 3, 0, 5, 0>),
        shot("glitch-join-6", torn::<150, 0, 3, 0, 6, 0>),
        shot("glitch-join-hall-6", torn::<150, 1, 3, 0, 6, 0>),
        shot("glitch-join-7", torn::<150, 0, 3, 0, 7, 0>),
        shot("glitch-join-hall-7", torn::<150, 1, 3, 0, 7, 0>),
        shot("glitch-awake-0", torn::<142, 0, 0, 0, 0, 100>),
        shot("glitch-awake-1", torn::<142, 0, 1, 0, 0, 100>),
        shot("glitch-awake-3", torn::<142, 0, 3, 0, 0, 100>),
        shot("glitch-awake-4", torn::<142, 0, 4, 0, 0, 100>),
        shot("glitch-awake-5", torn::<142, 0, 5, 0, 0, 100>),
        shot("glitch-awake-6", torn::<142, 0, 6, 0, 0, 100>),
        shot("glitch-awake-10", torn::<142, 0, 10, 0, 0, 100>),
        shot("glitch-awake-12", torn::<142, 0, 12, 0, 0, 100>),
        shot("glitch-awake-film", torn::<8, 0, 10, 2, 4, 100>),
        shot("glitch-said-8", said::<8>),
        shot("glitch-said-9", said::<9>),
        shot("glitch-said-10", said::<10>),
        shot("glitch-said-11", said::<11>),
        shot("glitch-said-12", said::<12>),
        shot("glitch-said-13", said::<13>),
        shot("glitch-said-14", said::<14>),
        shot("glitch-said-15", said::<15>),
        shot("glitch-said-16", said::<16>),
        shot("glitch-said-17", said::<17>),
        shot("glitch-said-18", said::<18>),
        shot("glitch-said-19", said::<19>),
        shot("glitch-walker-5", walker::<5>),
        shot("glitch-walker-18", walker::<18>),
        shot("glitch-walker-28", walker::<28>),
        shot("glitch-walker-34", walker::<34>),
        shot("glitch-walker-36", walker::<36>),
        shot("glitch-after-roof-1", after::<1, 4>),
        shot("glitch-after-roof-4", after::<4, 4>),
        shot("glitch-after-back-0", after::<0, 3>),
        shot("glitch-after-back-1", after::<1, 3>),
        shot("glitch-after-back-2", after::<2, 3>),
        shot("glitch-after-back-3", after::<3, 3>),
        shot("glitch-after-back-4", after::<4, 3>),
        shot("glitch-after-0", after::<0, 0>),
        shot("glitch-after-hall-0", after::<0, 1>),
        shot("glitch-after-1", after::<1, 0>),
        shot("glitch-after-hall-1", after::<1, 1>),
        shot("glitch-after-2", after::<2, 0>),
        shot("glitch-after-hall-2", after::<2, 1>),
        shot("glitch-after-3", after::<3, 0>),
        shot("glitch-after-hall-3", after::<3, 1>),
        shot("glitch-after-4", after::<4, 0>),
        shot("glitch-after-hall-4", after::<4, 1>),
        shot("glitch-after-5", after::<5, 0>),
        shot("glitch-after-hall-5", after::<5, 1>),
        shot("glitch-shed-1", shed::<400>),
        shot("glitch-shed-2", shed::<550>),
        shot("glitch-echo-1", echo::<200>),
        shot("glitch-echo-2", echo::<700>),
        shot("glitch-echo-3", echo::<1000>),
        shot("glitch-calm-tear-1", torn::<67, 0, 3, 1, 0, 0>),
        shot("glitch-calm-tear-2", torn::<67, 0, 3, 2, 0, 0>),
        shot("glitch-calm-tear-3", torn::<67, 0, 3, 3, 0, 0>),
        shot("glitch-calm-tear-4", torn::<67, 0, 3, 4, 0, 0>),
        shot("glitch-calm-tear-5", torn::<67, 0, 3, 5, 0, 0>),
        shot("glitch-calm-tear-7", torn::<67, 0, 3, 7, 0, 0>),
        shot("glitch-calm-tear-8", torn::<67, 0, 3, 8, 0, 0>),
        shot("glitch-calm-who-10", jump::<133, 0, 10>),
        shot("glitch-calm-who-12", jump::<133, 0, 12>),
        shot("glitch-calm-who-5", jump::<133, 0, 5>),
        shot("glitch-third-tear-0", torn::<58, 2, 3, 0, 0, 0>),
        shot("glitch-third-join-0", torn::<192, 2, 3, 0, 0, 0>),
        shot("glitch-third-tear-1", torn::<58, 2, 3, 1, 1, 0>),
        shot("glitch-third-join-1", torn::<192, 2, 3, 1, 1, 0>),
        shot("glitch-third-tear-4", torn::<58, 2, 3, 4, 6, 0>),
        shot("glitch-third-join-4", torn::<192, 2, 3, 4, 6, 0>),
        shot("glitch-third-tear-5", torn::<58, 2, 3, 5, 5, 0>),
        shot("glitch-third-join-5", torn::<192, 2, 3, 5, 5, 0>),
    ]
}

/// Blackout, this long ago. Upgrades keep it alive during attacks.
fn veiled(s: &mut Scenery, keys: &[usize], ago: f32) {
    s.hold(keys, 0.4);
    s.g.energy = 100.;
    s.g.power(4);
    s.hold(keys, ago)
}
/// The same in a dark corner, with a sign behind the player for whoever looks from the front.
fn by_the_sign(s: &mut Scenery) {
    s.g.b.p = V(3.4, 0., 9.5);
    s.g.yaw = std::f32::consts::FRAC_PI_2;
}
/// The hologram at rest and at work, coming, going and burnt away by an attack. The names
/// with "film" begin at the first moment, for `dev/film`.
fn veils() -> Vec<Shot> {
    let own = |name, play| Shot { name, camera: None, fov: 74., play };
    let shot = |name, camera, play| Shot { name, camera: Some(camera), fov: 44., play };
    let still: fn(&mut Scenery) = |s| veiled(s, &[], 1.3);
    let strike: fn(&mut Scenery) = |s| {
        s.g.owned[Upgrade::VeilStrike as usize] = true;
        veiled(s, &[], 1.);
        s.g.poise.left = true;
        s.g.attack(true);
        s.hold(&[], 0.1)
    };
    vec![
        own("veil-rest", still),
        own("veil-calm-rest", still),
        own("veil-cut", strike),
        own("veil-fire", |s| {
            s.g.owned[Upgrade::VeilStrike as usize] = true;
            veiled(s, &[], 1.);
            s.g.attack(false);
            s.hold(&[], 0.03)
        }),
        own("veil-down", |s| {
            s.g.pitch = -1.2;
            veiled(s, &[], 1.3)
        }),
        own("veil-down-walk", |s| {
            s.g.b.p = RUN_UP;
            s.g.pitch = -1.;
            veiled(s, &[W], 1.1)
        }),
        own("veil-bottle", |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            veiled(s, &[], 1.)
        }),
        own("veil-bottle-lit", |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            if let Some(b) = &mut s.g.held {
                b.lit = 9.;
            }
            veiled(s, &[], 1.)
        }),
        // Seen through a stolen camera, the one above the lobby doors.
        own("veil-camera", |s| {
            let lobby = |c: &level::Cam| (c.p - V(0., 2.75, -44.3)).len() < 1.;
            if let Some(c) = s.g.cams.iter().position(lobby) {
                let p = s.g.cams[c].p;
                s.g.b.p = p.flat() + s.g.cams[c].face.flat().unit() * 3.5;
                veiled(s, &[], 1.3);
                (s.g.cams[c].mine, s.g.remote) = (9., Some(c));
                let way = (s.g.b.p + Y * 1. - p).unit();
                (s.g.yaw, s.g.pitch) = (way.0.atan2(-way.2), way.1.asin());
                s.hold(&[], 0.05)
            }
        }),
        own("veil-sign", |s| {
            by_the_sign(s);
            veiled(s, &[], 1.3)
        }),
        // A slide towards the tall mirror under the roof: the glass has to show the body as
        // everybody else sees it, lying low, and never the legs that are raised for the own eyes.
        own("eyes-slide-mirror", |s| {
            (s.g.b.p, s.g.yaw) = (V(-4.9, 25., -62.6), std::f32::consts::PI);
            s.hold(&[], 0.2);
            (s.g.b.v, s.g.slide, s.g.crouch, s.g.knelt) = (V(0., 0., 8.), skid::LASTS - 0.05, true, true);
            s.hold(&[W, SHIFT, CTRL], 0.2)
        }),
        own("veil-mirror", |s| {
            (s.g.b.p, s.g.yaw) = (V(-4.9, 25., -59.7), std::f32::consts::PI);
            veiled(s, &[], 1.3)
        }),
        // With somebody on the shoulder, and on somebody's shoulders.
        own("veil-carry", |s| {
            s.guard(0.9);
            s.g.subdue(1);
            s.hold(&[], 0.3);
            s.g.carry = Some(1);
            veiled(s, &[W], 0.9)
        }),
        shot("veil-carry-out", from(205., 3., 1.7, 1.0), |s| {
            s.guard(0.9);
            s.g.subdue(1);
            s.hold(&[], 0.3);
            s.g.carry = Some(1);
            veiled(s, &[W], 0.9)
        }),
        own("veil-drop", |s| {
            s.g.owned[Upgrade::VeilStrike as usize] = true;
            veiled(s, &[], 0.6);
            s.drop(Look::Guard, Role::Guard, 4., false, true, 0.45)
        }),
        shot("veil-front", from(15., 2.7, 1.45, 1.0), still),
        shot("veil-back", from(195., 2.7, 1.45, 1.0), still),
        shot("veil-far", from(200., 7., 2.2, 1.0), still),
        shot("veil-face", from(25., 1.2, 1.6, 1.45), still),
        shot("veil-run", from(90., 3.4, 1.2, 0.9), |s| {
            s.g.b.p = RUN_UP;
            veiled(s, &[W, SHIFT], 0.9)
        }),
        shot("veil-crouch", from(60., 2.7, 1.2, 0.6), |s| veiled(s, &[CTRL], 1.)),
        shot("veil-sign-front", from(0., 2.7, 1.4, 1.0), |s| {
            by_the_sign(s);
            veiled(s, &[], 1.3)
        }),
        shot("veil-sign-back", from(180., 2.7, 1.4, 1.0), |s| {
            by_the_sign(s);
            veiled(s, &[], 1.3)
        }),
        // The moments that move.
        own("veil-film-come", |s| veiled(s, &[], 0.008)),
        own("veil-film-go", |s| veiled(s, &[], 4.95)),
        own("veil-film-stutter", |s| veiled(s, &[], 3.55)),
        own("veil-film-burn", |s| {
            veiled(s, &[], 1.);
            s.g.attack(false);
            s.hold(&[], 0.008)
        }),
        own("veil-film-calm-come", |s| veiled(s, &[], 0.008)),
        own("veil-film-calm-go", |s| veiled(s, &[], 3.5)),
        shot("veil-film-out-bottle", from(330., 1.6, 1.3, 1.0), |s| {
            s.g.held = s.g.bits.iter().find(|b| b.kind == toss::Junk::Bottle).copied();
            veiled(s, &[], 0.008)
        }),
        shot("veil-film-out-come", from(15., 2.7, 1.45, 1.0), |s| veiled(s, &[], 0.008)),
        shot("veil-film-out-go", from(195., 2.7, 1.45, 1.0), |s| veiled(s, &[], 4.95)),
        shot("veil-film-out-burn", from(15., 2.7, 1.45, 1.0), |s| {
            veiled(s, &[], 1.);
            s.g.attack(false);
            s.hold(&[], 0.008)
        }),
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
    let extra = breakage::shots().into_iter().chain(folk::shots());
    for shot in outside().into_iter().chain(inside()).chain(duet::shots()).chain(ambush::shots()).chain(jumps()).chain(veils()).chain(arcshots::all()).chain(gearshots::all()).chain(gearshots::lenses()).chain(extra) {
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
        let mut set = Scenery {
            g: calm.clone(),
            scene,
            targets: &mut targets,
            before: None,
            down: Vec::new(),
            honest: shot.name.starts_with("veil"),
            mash: None,
            then: Vec::new(),
            anchor: None,
        };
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
        let (mut g, before, anchor) = (set.g, set.before, set.anchor);
        if !shot.name.starts_with("veil") {
            (g.cloak, g.veil) = (0., Veil::default());
        }
        g.timer = 0.;
        g.sounds.clear();
        if let Some(c) = shot.camera {
            let (sin, cos) = c.around.to_radians().sin_cos();
            let (mut f, mut r) = (g.dir().flat().unit(), g.right());
            // The pictures called throw-fly go along with the body.
            let flying = g.limp(1).filter(|_| shot.name.starts_with("throw-fly"));
            let mut at = flying.map_or(g.b.p, |l| l.joints.core() - Y * 0.5);
            // And this one stays with whoever was hit.
            if shot.name == "throw-rise" {
                at = g.guards.last().map_or(at, |b| b.b.p);
            }
            if let Some((spot, ahead)) = anchor {
                (at, f, r) = (spot, ahead, V(-ahead.2, 0., ahead.0));
            }
            let eye = at + (f * cos - r * sin) * c.distance + Y * c.height;
            let view = (at + Y * c.target - eye).unit();
            targets.lens = Some((eye, view.0.atan2(-view.2), view.1.asin()));
        }
        let mut view = View::default();
        view.settings.fov = shot.fov;
        view.settings.flashes = !shot.name.contains("calm");
        view.settings.blood = !shot.name.starts_with("gore-dry") && !shot.name.contains("bloodless");
        if let Some(mut before) = before {
            (before.cloak, before.veil) = (0., Veil::default());
            draw(&mut targets, &before, &view, w, h, id, post, model, scene);
        }
        // A second time for the clock: the first frame may include uploads.
        draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        glFinish();
        // The best of a few, or other programs on the same card would count as well. More of
        // them with --stare=60, and with --meter also how long every part takes.
        let mut best = f32::MAX;
        let metered = std::env::args().any(|a| a == "--meter");
        meter::switch(metered);
        for _ in 0..std::env::args().find_map(|a| a.strip_prefix("--stare=")?.parse().ok()).unwrap_or(if metered { 40 } else { 6 }) {
            let start = Instant::now();
            draw(&mut targets, &g, &view, w, h, id, post, model, scene);
            glFinish();
            meter::collect();
            best = best.min(start.elapsed().as_secs_f32() * 1000.);
            meter::collect();
        }
        meter::report(shot.name);
        meter::switch(false);
        let name = match later {
            Some((_, i)) => format!("{}+{i:02}", shot.name),
            None => shot.name.to_string(),
        };
        println!("{name:18} {best:6.2} ms");
        // With NULL_COST=1: what a Glitch, the streaks of a leap, broken glass, all blood and an
        // assassination cost here. The same picture with and without them, in turn, the best of forty each.
        if std::env::var_os("NULL_COST").is_some() {
            let mut quiet = ambush::idle(&shot, &calm, scene, later.map_or(0., |l| l.0)).unwrap_or_else(|| g.clone());
            (quiet.rift.age, quiet.leap) = (9., 0.);
            quiet.breaks.clear();
            let mut clean = View::default();
            (clean.settings.fov, clean.settings.flashes, clean.settings.blood) = (shot.fov, view.settings.flashes, false);
            let mut least = [f32::MAX; 2];
            // The first picture after a change brings new things to the card, so only the
            // second one counts, and the first is told separately.
            let mut change = f32::MAX;
            for i in 0..160 {
                let start = Instant::now();
                let (g, view) = if i / 2 % 2 == 0 { (&quiet, &clean) } else { (&g, &view) };
                draw(&mut targets, g, view, w, h, id, post, model, scene);
                glFinish();
                let took = start.elapsed().as_secs_f32() * 1000.;
                match i % 4 {
                    1 => least[0] = least[0].min(took),
                    2 => change = change.min(took),
                    3 => least[1] = least[1].min(took),
                    _ => {}
                }
            }
            println!("    without {:.2} ms, with {:.2} ms: {:+.2} ms, the first time {:+.2} ms", least[0], least[1], least[1] - least[0], change - least[0]);
            if !g.breaks.is_empty() {
                let mut quiet = Targets { lens: targets.lens, photo: targets.photo, ..Targets::default() };
                breakage::story(&g, |g, which| {
                    let start = Instant::now();
                    draw(if which == 0 { &mut quiet } else { &mut targets }, g, &view, w, h, id, post, model, scene);
                    glFinish();
                    start.elapsed().as_secs_f32() * 1000.
                });
            }
            draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        }
        assert_eq!(glGetError(), 0, "GL error at {name}");
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
        std::fs::write(format!("tour-{name}.rgba"), pixels).unwrap();
        SDL_GL_SwapWindow(win);
    }
}

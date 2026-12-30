//! The mist at the target of a Glitch: the player, already on the way there, and nobody can
//! read them yet. Small squares in the colours of the jump rise fast from the mark on the floor
//! and are gone where the head will be.
//!
//! It says three things that the mark alone cannot say from every side: where exactly, how
//! high a body stands there, and what will become of the feet ([`Bed`]):
//!
//! | Place                | The mist                                                        |
//! |----------------------|-----------------------------------------------------------------|
//! | a floor              | rises from it and dissolves at the height of a head             |
//! | under a low ceiling  | the same, but only as high as somebody who crouches             |
//! | up on an edge        | streams up the wall beside the arrows, over the edge and on     |
//! | a pipe or a ladder   | runs up along it                                                |
//! | midair               | is thin, and trickles away below: nothing will carry the feet   |
//! | not enough Flux      | there is none, only the red X                                   |
//!
//! It moves like data and not like smoke: in whole squares, sixty times a second, in columns
//! that each have a pace of their own. mist.frag decides which squares are lit. When the
//! signal breaks through (cipher.rs), the mist surges and a [`filament`] as thin as a hair jumps from
//! square to square, for a picture or three.
//!
//! The player is busy with something else, so it keeps out of the way ([`Clear`]): never at the
//! crosshair, never in front of somebody who might shoot, less of it at the edge of the picture,
//! close by, and while the head turns. Most of what stands behind it can be seen at any time.
//!
//! When the button comes up it is sucked up into the tearing of the picture ([`Mist::flung`]), and on
//! the other side the last of it falls off the player ([`Mist::shed`]).
use super::*;
use std::f32::consts::TAU;
extern "C" {
    fn glActiveTexture(unit: u32);
    fn glUniform2f(at: i32, x: f32, y: f32);
    fn glUniform4f(at: i32, x: f32, y: f32, z: f32, w: f32);
}
/// The unit for the picture of what stands behind the marker.
pub(super) const BEHIND: u32 = slots::MARKER.unit;

/// Hand over the picture of what stands behind, unless there is none (0).
pub(super) unsafe fn bind(behind: u32) {
    if behind != 0 {
        glActiveTexture(33984 + BEHIND);
        glBindTexture(3553, behind);
        glActiveTexture(33984);
    }
}

/// How high the mist is over a floor: somebody who stands, and somebody who crouches.
const STANDS: f32 = 1.80;
const CROUCHES: f32 = 1.10;
/// See [`Column::grain`].
const DUST: f32 = 0.6;
const HAZE: f32 = 4.;
/// Half its width at the feet.
const WIDE: f32 = 0.30;
/// Metres it rises in the first second after the button went down. It has to be there at once.
const RUSH: f32 = 9.;
/// Seconds for which the last of it falls off the player after a jump, and when that begins: as
/// soon as the lower half of the picture has been put together again.
const SHED: f32 = 0.55;
const SHAKE: f32 = 0.24;
/// Half the size of the crosshair with a little room around it, in units of the display, which
/// is 720 of them high.
const AIM: f32 = 11.5;

/// What the mist rises from.
#[derive(Clone, Copy)]
pub(super) enum Bed {
    Floor { low: bool },
    /// The point on the edge, the way its wall faces, and whether there is a low ceiling.
    Edge { lip: V, face: V, low: bool },
    /// The middle of a pipe at the height of the feet, and the way from the wall.
    Pipe { axis: V, out: V },
    Air,
}

/// A narrow strip of squares.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Column {
    /// Where it begins, whether it goes up (1) or down (-1), and how far.
    foot: V,
    way: f32,
    long: f32,
    /// How many squares lie side by side.
    wide: u32,
    /// Metres per second.
    pace: f32,
    dense: f32,
    /// 0 ice, 1 acid, 2 pink.
    hue: f32,
    seed: u32,
    /// How large its squares are, compared with the usual ones: dust, squares, and large pale
    /// blocks that are no more than a breath of colour.
    grain: f32,
}

/// Which places have to stay free, as the camera sees them.
struct Clear {
    eye: V,
    forward: V,
    right: V,
    up: V,
    /// Left, bottom, right, top in tangents, and how far away whatever is there is: what
    /// stands in front of it hides nothing.
    holes: Vec<([f32; 4], f32)>,
}

impl Clear {
    fn new(g: &Game, c: &hall::Camera, feet: V) -> Self {
        let r = AIM / 360. * c.tall;
        let mut all = Self { eye: c.eye, forward: c.forward, right: c.right, up: c.up(), holes: vec![([-r, -r, r, r], f32::MAX)] };
        let far = (feet - c.eye).flat().len();
        for b in g.guards.iter().filter(|b| b.up()) {
            let size = b.size();
            let to = b.b.p + Y * size.1 - c.eye;
            // The depth of the picture sees to those who stand in front of it.
            if to.len() > 30. || to.flat().len() < far - 0.4 || to.dot(c.forward) < 0.3 {
                continue;
            }
            let z = to.dot(c.forward);
            let (x, y) = (to.dot(c.right) / z, to.dot(all.up) / z);
            let (w, h) = ((size.0 + 0.10) / z, (size.1 + 0.08) / z);
            // Only who is near the mist. To find out about walls takes longer than all the rest.
            let mid = feet + Y * 0.8 - c.eye;
            let away = mid.dot(c.forward).max(0.3);
            let (dx, dy) = (mid.dot(c.right) / away - x, mid.dot(all.up) / away - y);
            if dx.abs() > w + 0.5 / away || dy.abs() > h + 1.6 / away {
                continue;
            }
            // Nobody can be hidden who is behind a wall anyway.
            if wall(&g.w, c.eye, to.unit()) > to.len() - 0.4 {
                all.holes.push(([x - w, y - h, x + w, y + h], to.flat().len()));
            }
        }
        all
    }
    /// How much of the mist may be at this place, from 0 to 1. `room` is how far
    /// what is drawn reaches from there: nothing of it may be in a hole either.
    fn left(&self, p: V, room: f32) -> f32 {
        let to = p - self.eye;
        let z = to.dot(self.forward);
        if z < 0.05 {
            return 0.;
        }
        let (x, y) = (to.dot(self.right) / z, to.dot(self.up) / z);
        // Whatever moves at the edge of the picture catches the eye.
        let mut left = 1. - 0.75 * ((x.hypot(y) - 0.42) / 0.40).clamp(0., 1.);
        for ([l, b, r, t], far) in &self.holes {
            if to.flat().len() > far + 0.4 {
                continue;
            }
            // How far outside it is. The one around the crosshair is round.
            let (a, b) = ((l - x).max(x - r), (b - y).max(y - t));
            let out = if *far == f32::MAX { x.hypot(y) - r } else { a.max(b) };
            left = left.min(((out - room / z) / 0.005).clamp(0., 1.));
        }
        left
    }
    /// Whether nothing at all is in the way between two places, one straight above the other.
    /// This is asked first, for it is true of most of the mist.
    fn free(&self, a: V, b: V, room: f32) -> bool {
        let seen = |p: V| {
            let to = p - self.eye;
            let z = to.dot(self.forward);
            (to.dot(self.right) / z, to.dot(self.up) / z, z)
        };
        let (p, q) = (seen(a), seen(b));
        let z = p.2.min(q.2);
        if z < 0.05 || p.0.hypot(p.1).max(q.0.hypot(q.1)) > 0.42 {
            return false;
        }
        let room = room / z + 0.005;
        self.holes.iter().all(|([l, b, r, t], _)| p.0.min(q.0) > r + room || p.0.max(q.0) < l - room || p.1.min(q.1) > t + room || p.1.max(q.1) < b - room)
    }
}

/// How large a square is that seems to be so far away: two or three lines of a display that has
/// 900 of them. In steps rather than smoothly, so that nothing crawls while the player walks.
fn square(far: f32) -> f32 {
    let step = (far.max(0.1) / 3.).log(1.3).round();
    0.0125 * 1.3f32.powf(step.clamp(-3., 6.))
}

/// How much of the mist is left at this distance. It gets weaker when it stands close and
/// fills the picture, not stronger.
fn apart(far: f32) -> f32 {
    ((far - 1.1) / 2.6).clamp(0., 1.)
}

/// All columns that rise from a bed. Always the same for the same place, except that they
/// change sides with the player: ice is on the left and pink on the right, as in the mark.
fn columns(bed: Bed, feet: V, side: V, size: f32, few: bool) -> Vec<Column> {
    // Larger squares fill the same room with fewer columns. Yet far away, where it is small, it
    // may be a little denser.
    let room = (0.0165 / size).powf(0.4).min(1.) * if few { 0.6 } else { 1. };
    let mut all = Vec::new();
    let mut add = |n: f32, haze: bool, make: &dyn Fn(&dyn Fn(u32) -> f32) -> Column| {
        let first = all.len() as u32;
        for i in 0..(n * room).round().max(4.) as u32 {
            let seed = first + i;
            let luck = |k: u32| chance(seed.wrapping_mul(131).wrapping_add(k + 7));
            let mut c = make(&luck);
            // Signs are three squares wide, and there are only a few.
            c.wide = if haze { 1 + (luck(90) * 2.) as u32 } else { [1, 1, 1, 2, 2, 3][(luck(90) * 5.999) as usize] };
            let across = (c.foot - feet).dot(side) / WIDE;
            let pink = 0.5 + 0.42 * (across * 1.8).clamp(-1., 1.);
            c.hue = if luck(91) < 0.05 { 1. } else if luck(92) < pink { 2. } else { 0. };
            // Most are quick, some are in a hurry.
            c.pace = (if haze { 0.6 } else { 1.0 }) + 3.0 * luck(93).powf(1.6);
            (c.seed, c.grain) = (seed + 1, if haze { HAZE } else if c.wide < 3 && luck(94) < 0.4 { DUST } else { 1. });
            all.push(c);
        }
    };
    let blank = Column { foot: feet, way: 1., long: 1., wide: 1, pace: 1., dense: 0., hue: 0., seed: 0, grain: 1. };
    // Around the feet: most of them close to the middle, and those reach highest.
    let around = |luck: &dyn Fn(u32) -> f32, wide: f32, tall: f32, dense: f32| {
        let out = luck(1).powf(0.75);
        let (s, c) = (luck(2) * TAU).sin_cos();
        let long = tall * (1. - 0.38 * out * out) * (0.86 + 0.14 * luck(3));
        Column { foot: feet + V(c, 0., s) * (wide * out), long, dense: dense * (1.05 - 0.4 * out), ..blank }
    };
    match bed {
        Bed::Floor { low } => {
            let tall = if low { CROUCHES } else { STANDS };
            add(52., false, &|l| around(l, WIDE, tall, 0.55));
            add(7., true, &|l| around(l, WIDE, tall * 0.8, 0.55));
        }
        Bed::Edge { lip, face, low } => {
            let tall = if low { CROUCHES } else { STANDS };
            let along = V(face.2.abs(), 0., face.0.abs());
            // Up the wall on both sides of the arrows, which have to stay as clear as they are.
            add(34., false, &|l| {
                let x = if l(2) < 0.5 { -1. } else { 1. } * (0.20 + 0.16 * l(1));
                let down = 0.25 + 0.55 * l(3);
                Column { foot: lip + face * (0.04 + 0.05 * l(4)) + along * x - Y * down, long: down + 0.15 + 0.75 * tall * l(5) * l(5), dense: 0.60, ..blank }
            });
            add(44., false, &|l| around(l, WIDE, tall, 0.55));
            add(6., true, &|l| around(l, WIDE, tall * 0.8, 0.55));
        }
        Bed::Pipe { axis, out } => {
            let along = V(out.2.abs(), 0., out.0.abs());
            // As close to it as hands and boots will be.
            let hug = |l: &dyn Fn(u32) -> f32, wide: f32, dense: f32| {
                let x = (l(1) - l(2)) * wide;
                let foot = axis + along * x + out * (0.07 + 0.13 * l(4));
                Column { foot: V(foot.0, feet.1, foot.2) - Y * (0.15 * l(5)), long: STANDS * (0.62 + 0.38 * l(3)) * (1. - 0.5 * x.abs() / wide), dense, ..blank }
            };
            add(44., false, &|l| hug(l, 0.24, 0.60));
            add(5., true, &|l| hug(l, 0.18, 0.50));
        }
        Bed::Air => {
            add(34., false, &|l| around(l, WIDE * 0.9, STANDS, 0.50));
            // Nothing holds it.
            add(30., false, &|l| {
                let c = around(l, WIDE * 0.7, 1.4, 0.66);
                Column { way: -1., foot: c.foot + Y * 0.04, ..c }
            });
        }
    }
    all
}

/// The corners of a filament: from the floor beside the feet up through the mist, from square
/// to square, never straight. `luck` is another one in every picture.
fn filament(feet: V, side: V, tall: f32, luck: impl Fn(u32) -> f32) -> Vec<V> {
    let ahead = V(-side.2, 0., side.0);
    let mut x = (luck(0) - 0.5) * 2. * WIDE;
    let mut y = tall * 0.55 * luck(1);
    let depth = (luck(2) - 0.5) * WIDE;
    let mut way = if x > 0. { -1. } else { 1. };
    let mut all = Vec::new();
    for i in 0..5 + (luck(3) * 4.) as u32 {
        all.push(feet + side * x + ahead * depth + Y * y);
        // Long steps up and short ones across, or the other way round.
        let (a, b) = (0.02 + 0.09 * luck(10 + i * 3), 0.02 + 0.10 * luck(11 + i * 3));
        x += way * a;
        y = (y + if luck(12 + i * 3) < 0.82 { b } else { -b * 0.4 }).abs();
        way = if x.abs() > WIDE { -x.signum() } else if luck(40 + i) < 0.45 { -way } else { way };
        if y > tall * 0.95 {
            break;
        }
    }
    all
}

/// Everything about one picture of it that is not a matter of where it rises.
struct Mood<'a> {
    stream: &'a mut geometry::Stream,
    legacy: bool,
    clear: Clear,
    eye: V,
    size: (i32, i32),
    behind: u32,
    plain: bool,
    calm: bool,
    clock: f32,
    surge: f32,
}

pub(super) struct Mist {
    program: u32,
}

impl Mist {
    pub unsafe fn load(ink: impl Fn(&str) -> String) -> Self {
        let program = compile(include_str!("marker.vert"), &ink(include_str!("mist.frag")));
        glUseProgram(program);
        surface::sampler(program, "behind", BEHIND as i32);
        glUseProgram(0);
        Self { program }
    }

    unsafe fn begin(&self, m: &Mood) {
        glUseProgram(self.program);
        let at = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        // In whole steps, sixty a second. With thirty the quick ones skipped five squares at a time, and
        // that looked like flickering rather than like rising.
        let clock = if m.calm { m.clock * 0.09 } else { (m.clock * 60.).floor() / 60. };
        glUniform4f(at(b"beat\0"), clock, m.calm as u8 as f32, m.plain as u8 as f32, m.surge);
        glUniform2f(at(b"dot_\0"), 1. / m.size.0 as f32, 1. / m.size.1 as f32);
        bind(m.behind);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
    }
    unsafe fn end(&self, m: &mut Mood) {
        m.stream.flush(m.legacy);
        glDepthMask(1);
        glUseProgram(0);
    }

    /// While a jump is being aimed. `far` is how far away the place seems to be.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, feet: V, bed: Bed, far: f32, behind: u32) {
        let (c, eye) = (&g.cipher, f.camera.eye);
        let real = (feet + Y * 0.9 - eye).len();
        // Whoever looks at it through a lens wants to see it, however large it gets.
        let much = apart(far).max(0.45 * apart(real));
        // While hand or feet move there is less of it, but it does not go away.
        let much = much.max(0.12) * (0.55 + 0.45 * c.rest);
        // Behind a menu time stands still, and a filament would stay for good.
        let burst = c.burst().filter(|_| !g.frozen() && !f.calm);
        let side = V(f.camera.right.0, 0., f.camera.right.2).unit();
        let clear = Clear::new(g, &f.camera, feet);
        let size = square(far);
        let mut m = Mood { stream, legacy: scene.legacy, clear, eye, size: f.size, behind, plain: f.plain, calm: f.calm, clock: g.poise.clock % 600., surge: burst.is_some() as u8 as f32 };
        self.begin(&m);
        for k in columns(bed, feet, side, size, f.plain) {
            let mut k = k;
            let shift = |n: u32| (chance(n.wrapping_mul(577).wrapping_add(k.seed)) * 5.).floor() - 2.;
            if !f.calm {
                // Now and then a column goes on beside its place, and in a surge many do.
                k.foot = k.foot + side * (size * 0.5 * shift((m.clock * 2.5 + chance(k.seed) * 3.) as u32));
                if let Some(b) = burst.filter(|b| chance(b.number.wrapping_add(k.seed * 7)) < 0.4) {
                    k.foot = k.foot + side * (size * 1.5 * shift(b.number + (b.since * 30.) as u32));
                }
            }
            // It is there within a fifth of a second. For calm eyes it fades in instead.
            let (long, there) = if f.calm { (k.long, (c.age / 0.5).min(1.)) } else { (k.long.min(c.age * RUSH), 1.) };
            column(&mut m, &k, 0., long, size, much * there);
        }
        if let Some(b) = burst.filter(|_| !f.plain) {
            let tall = match bed {
                Bed::Floor { low: true } | Bed::Edge { low: true, .. } => CROUCHES,
                _ => STANDS,
            };
            let step = (b.since * 30.) as u32;
            // Those that everybody sees are the stronger ones.
            for i in 0..1 + (b.sure || chance(b.number.wrapping_mul(13)) < 0.3) as u32 {
                let seed = b.number.wrapping_mul(61).wrapping_add(step * 17 + i * 5);
                let corners = filament(feet, side, tall, |k| chance(seed.wrapping_mul(97).wrapping_add(k)));
                let hue = if (b.number + i) % 3 == 1 { 2. } else { 0. };
                spark(&mut m, &corners, hue, far, much.max(0.3) * if step == 0 { 1. } else { 0.7 });
            }
        }
        self.end(&mut m);
    }

    /// The button came up, `t` of the way (0 to 1) into the first pictures of the jump: the floor
    /// lets go of the mist, and all of it shoots up and out of the picture that begins to tear.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn flung(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, feet: V, bed: Bed, far: f32, behind: u32, t: f32) {
        let side = V(f.camera.right.0, 0., f.camera.right.2).unit();
        let size = square(far);
        let clear = Clear { holes: Vec::new(), ..Clear::new(g, &f.camera, feet) };
        let mut m = Mood { stream, legacy: scene.legacy, clear, eye: f.camera.eye, size: f.size, behind, plain: f.plain, calm: f.calm, clock: g.poise.clock % 600., surge: 1. };
        self.begin(&m);
        for k in columns(bed, feet, side, size, f.plain) {
            // For calm eyes it only fades.
            let (from, to, left) = if f.calm { (0., k.long, 1. - t) } else { (k.long * 0.85 * t, k.long * (1. + 0.9 * t), 1.) };
            // Longer than before, or its upper end would be as thin as it is at rest.
            column(&mut m, &Column { long: k.long * (1. + 1.6 * t), way: 1., ..k }, from, to, size, left * apart(far));
        }
        self.end(&mut m);
    }

    /// A few pink squares that trickle onto the head of whoever can be hit from above.
    pub unsafe fn prey(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, feet: V, behind: u32) {
        let c = &f.camera;
        let far = (feet + Y * 2. - c.eye).len() * lens(c);
        let size = square(far);
        // The arrows are right where one looks, so this may be there as well.
        let clear = Clear { holes: Vec::new(), ..Clear::new(g, c, feet) };
        let mut m = Mood { stream, legacy: scene.legacy, clear, eye: c.eye, size: f.size, behind, plain: f.plain, calm: f.calm, clock: g.clock % 600., surge: 0. };
        self.begin(&m);
        for i in 0..if f.plain { 6 } else { 14u32 } {
            let luck = |k: u32| chance(i * 11 + k + 5000);
            let (s, co) = (luck(0) * TAU).sin_cos();
            let long = 0.30 + 0.35 * luck(1);
            let foot = feet + V(co, 0., s) * (0.17 * luck(2)) + Y * (1.92 + long);
            column(&mut m, &Column { foot, way: -1., long: long * 1.3, wide: 1, pace: 0.6 + luck(3), dense: 0.55, hue: 2., seed: i + 1, grain: DUST }, 0., long, size, 0.8);
        }
        self.end(&mut m);
    }

    /// Where the jump began, somebody has just stopped being: what is left of them stands there for a
    /// moment, sinks back into the floor, and its colours part.
    pub unsafe fn echo(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, behind: u32) {
        let (r, c) = (&g.rift, &f.camera);
        // A real hologram (AFTERIMAGE) takes its place.
        if !(rift::LANDING..rift::ECHO).contains(&r.age) || g.decoy.is_some() || !c.sees(r.from + Y, 1.6) {
            return;
        }
        let t = (r.age - rift::LANDING) / (rift::ECHO - rift::LANDING);
        let real = (r.from + Y * 0.9 - c.eye).len();
        // After a very short jump the player would stand in the middle of it.
        let near = ((real - 1.6) / 1.4).clamp(0., 1.);
        if near == 0. {
            return;
        }
        // Whole for a moment, then faster and faster.
        let sink = ((t - 0.15) / 0.85).max(0.).powf(1.6);
        let side = V(c.right.0, 0., c.right.2).unit();
        let size = square(real * lens(c));
        let mut clear = Clear::new(g, c, r.from);
        // Nobody is aiming at it.
        clear.holes.remove(0);
        let mut m = Mood { stream, legacy: scene.legacy, clear, eye: c.eye, size: f.size, behind, plain: f.plain, calm: f.calm, clock: g.poise.clock % 600., surge: 0. };
        self.begin(&m);
        for k in columns(Bed::Floor { low: r.squat }, r.from, side, size, f.plain) {
            let apart = side * ((k.hue - 1.) * 0.28 * sink * (0.4 + 1.2 * chance(k.seed * 31)));
            // It runs back down into the floor.
            let k = Column { foot: k.foot + apart, pace: -k.pace, dense: k.dense * 1.2, ..k };
            let to = if f.calm { k.long } else { k.long * (1. - sink) };
            column(&mut m, &k, 0., to, size, near * 1.7 * (1. - t).powf(0.5));
        }
        self.end(&mut m);
    }

    /// Just after a jump: a handful of squares that came along drop off the player's coat. They
    /// fall beside the view and never through the middle of it.
    pub unsafe fn shed(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, behind: u32) {
        let t = (g.rift.age - SHAKE) / SHED;
        if !(0. ..1.).contains(&t) || g.frozen() {
            return;
        }
        let c = &f.camera;
        let side = V(c.right.0, 0., c.right.2).unit();
        let ahead = V(side.2, 0., -side.0);
        let mut clear = Clear::new(g, c, g.b.p);
        // Whoever has just arrived wants to see where.
        clear.holes[0] = ([-0.42 * c.wide, -0.34 * c.tall, 0.42 * c.wide, 2. * c.tall], 9.);
        let size = if f.seen { square((g.b.p - c.eye).len()) } else { 0.0075 };
        let mut m = Mood { stream, legacy: scene.legacy, clear, eye: c.eye, size: f.size, behind, plain: f.plain, calm: f.calm, clock: g.poise.clock % 600., surge: 0. };
        self.begin(&m);
        for i in 0..if f.plain { 14 } else { 26u32 } {
            let luck = |k: u32| chance(g.rift.seed.wrapping_mul(389).wrapping_add(i * 11 + k));
            // All around somebody who is seen from outside, and in front of one's own eyes.
            let turn = if f.seen { luck(0) * TAU } else { (luck(0) - 0.5) * 2.6 };
            let out = 0.42 + 0.34 * luck(1);
            let foot = g.b.p + (side * turn.sin() + ahead * turn.cos()) * out;
            let from = 0.35 + 0.75 * luck(2);
            let long = 0.40 + 0.30 * luck(3);
            // It falls as things fall, and the first of it is gone first.
            let fell = if f.calm { 0. } else { 1.5 * t * t };
            let k = Column { foot: foot + Y * (from + long - fell), way: -1., long, wide: 1 + (luck(4) * 1.6) as u32, pace: 0.6, dense: 0.55, hue: if luck(5) < 0.5 { 0. } else { 2. }, seed: i + 1, grain: 1. };
            let floor = (from + long - fell).max(0.);
            column(&mut m, &k, 0., long.min(floor), size, 1.3 * (1. - t));
        }
        self.end(&mut m);
    }
}

/// The part of a column from `from` to `to` metres, in pieces, so that it can fade wherever it
/// would be in the way.
fn column(m: &mut Mood, k: &Column, from: f32, to: f32, size: f32, much: f32) {
    if to - from < size || much < 0.01 {
        return;
    }
    let size = size * k.grain;
    let far = (k.foot - m.eye).len();
    let step = (0.004 * far).clamp(0.02, 0.05);
    let n = ((to - from) / step).ceil().min(120.);
    let side = armor::cross((k.foot - m.eye).flat().unit(), Y).unit();
    let half = size * k.wide as f32 * 0.5;
    let step = (to - from) / n;
    let place = |i: f32| k.foot + Y * (k.way * (from + step * i));
    let left = |i: f32| much * m.clear.left(place(i), step + half);
    let batch = &mut m.stream.batch;
    let (mut i, mut a) = (0., left(0.));
    while i < n {
        // As long as nothing changes, one piece will do.
        let (mut j, mut b) = (i + 1., 0.);
        while a == much && j + 7. < n && m.clear.free(place(j - 1.), place(j + 7.), step + half) {
            (j, b) = (j + 8., much);
        }
        if b == 0. {
            b = left(j);
        }
        while j < n && b == a && left(j + 1.) == a {
            j += 1.;
            b = left(j);
        }
        if a > 0. || b > 0. {
            batch.tint([k.seed as f32, k.pace, k.long, k.dense]);
            for (s, t, much) in [(-1., i, a), (1., i, a), (1., j, b), (-1., j, b)] {
                batch.normal((k.grain == HAZE) as u8 as f32, k.hue, much);
                batch.tag([size * k.wide as f32 * (s * 0.5 + 0.5), from + step * t, size, k.wide as f32]);
                batch.vertex(place(t) + side * (half * s));
            }
        }
        (i, a) = (j, b);
    }
}

/// Lines from corner to corner, each as wide as its glow.
fn spark(m: &mut Mood, corners: &[V], hue: f32, far: f32, much: f32) {
    // Six lines of a display with 900 of them to each side.
    let room = 0.010 * far;
    for w in corners.windows(2) {
        let (a, b) = (w[0], w[1]);
        let long = (b - a).len();
        let across = armor::cross((b - a).unit(), (m.eye - a).unit()).unit() * room;
        let [p, q] = [a, b].map(|v| much * m.clear.left(v, long));
        if p <= 0. && q <= 0. {
            continue;
        }
        let batch = &mut m.stream.batch;
        batch.tint([0.5, 0., 1., 0.]);
        for (v, s, much) in [(a, -1., p), (a, 1., p), (b, 1., q), (b, -1., q)] {
            batch.normal(2., hue, much);
            batch.tag([room * s, 0., 1., 1.]);
            batch.vertex(v + across * s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(eye: V, to: V, zoom: f32) -> hall::Camera {
        let way = (to - eye).unit();
        let tall = (Settings::default().fov.to_radians() * 0.5).tan() / zoom;
        hall::Camera::new(eye, way.0.atan2(-way.2), way.1.asin(), 1.6, tall)
    }
    /// All pieces of the mist on a bed: the four corners of each, and how strong it is there.
    fn drawn(g: &Game, c: &hall::Camera, feet: V, bed: Bed) -> Vec<[(V, f32); 4]> {
        let mut stream = geometry::Stream::default();
        let far = (feet + Y * 0.9 - c.eye).len();
        let size = square(far);
        let mut m = Mood { stream: &mut stream, legacy: false, clear: Clear::new(g, c, feet), eye: c.eye, size: (1600, 900), behind: 0, plain: false, calm: false, clock: 0., surge: 0. };
        for k in columns(bed, feet, V(c.right.0, 0., c.right.2).unit(), size, false) {
            column(&mut m, &k, 0., k.long, size, 1.);
        }
        let all: Vec<_> = stream.batch.corners().map(|c| (V(c.0[0], c.0[1], c.0[2]), c.1[2])).collect();
        all.chunks(4).map(|q| [q[0], q[1], q[2], q[3]]).collect()
    }
    /// Places all over a piece, and how strong it is at each.
    fn spots(q: &[(V, f32); 4]) -> impl Iterator<Item = (V, f32)> + '_ {
        (0..=8).flat_map(move |i| [0., 1.].map(|s| {
            let t = i as f32 / 8.;
            let at = |a: (V, f32), b: (V, f32), t: f32| (a.0.mix(b.0, t), a.1 + (b.1 - a.1) * t);
            at(at(q[0], q[1], s), at(q[3], q[2], s), t)
        }))
    }
    const FLOOR: Bed = Bed::Floor { low: false };

    /// Whoever aims looks at the crosshair, so nothing rises there. Yet beside it, above it and
    /// below it there is enough left to be seen.
    #[test]
    fn nothing_rises_at_the_crosshair() {
        let mut g = Game::new();
        g.guards.clear();
        let eye = V(0., 1.6, 0.);
        for feet in [V(0., 0., -3.), V(0., 0., -5.), V(1.2, 0., -8.), V(-0.4, 1., -12.)] {
            for high in [0., 0.5, 1.2] {
                let c = camera(eye, feet + Y * high, 1.);
                let r = AIM / 360. * c.tall;
                let all = drawn(&g, &c, feet, FLOOR);
                for (p, much) in all.iter().flat_map(spots) {
                    let to = p - eye;
                    let z = to.dot(c.forward);
                    let near = (to.dot(c.right) / z).hypot(to.dot(c.up()) / z);
                    assert!(near > r || much < 1e-3, "{much} at {near}, the hole is {r}");
                }
                let high = |all: &[[(V, f32); 4]]| all.iter().map(|q| (q[2].0 - q[1].0).len() * (q[1].1 + q[2].1) * 0.5).sum::<f32>();
                let whole: f32 = columns(FLOOR, feet, X, square((feet + Y * 0.9 - eye).len()), false).iter().map(|k| k.long).sum();
                assert!(high(&all) > 0.33 * whole, "{feet:?}: only {} of {whole} m are left", high(&all));
            }
        }
    }

    /// `dev/test -v what_it_costs` says how long the processor works on it for one picture.
    #[test]
    fn what_it_costs() {
        let g = Game::new();
        let feet = V(1.5, 0., 12.5);
        let c = camera(V(0., 1.6, 19.), feet, 1.);
        let mut best = f32::MAX;
        for _ in 0..200 {
            let start = std::time::Instant::now();
            assert!(!drawn(&g, &c, feet, FLOOR).is_empty());
            best = best.min(start.elapsed().as_secs_f32() * 1e6);
        }
        println!("{best:.0} microseconds, {} pieces", drawn(&g, &c, feet, FLOOR).len());
    }

    /// Whoever might shoot must not disappear behind a decoration.
    #[test]
    fn the_mist_leaves_room_for_people_behind_it() {
        let mut g = Game::new();
        g.guards.truncate(1);
        g.w.clear();
        let c = camera(V(0., 1.6, 0.), V(3., 1.6, -6.), 1.);
        let feet = V(0., 0., -6.);
        let mut much = |p: V| {
            g.guards[0].b.p = p;
            drawn(&g, &c, feet, FLOOR).iter().flat_map(spots).filter(|(p, _)| p.1 > 0.35).map(|s| s.1).fold(0., f32::max)
        };
        // Right behind it, in front of it, and far beside it.
        assert!(much(V(0., 0., -6.8)) < 0.35, "{}", much(V(0., 0., -6.8)));
        assert!(much(V(0., 0., -3.)) > 0.7);
        assert!(much(V(6., 0., -9.)) > 0.7);
    }

    /// One look at the upper end says whether one will stand there or crouch.
    #[test]
    fn it_is_as_high_as_the_body_that_will_stand_there() {
        let feet = V(1., 2., 3.);
        let lip = feet + Z * 0.4;
        for (low, tall) in [(false, STANDS), (true, CROUCHES)] {
            for bed in [Bed::Floor { low }, Bed::Edge { lip, face: Z, low }] {
                let top = columns(bed, feet, X, 0.016, false).iter().map(|k| k.foot.1 + k.long - feet.1).fold(0., f32::max);
                assert!((tall * 0.85..=tall + 0.01).contains(&top), "{top} instead of {tall}");
            }
        }
    }

    /// From every side ice is on the left and pink on the right, as in the mark below it.
    #[test]
    fn its_colours_are_on_the_same_sides_as_those_of_the_mark() {
        for i in 0..12 {
            let (s, c) = (i as f32 * TAU / 12.).sin_cos();
            let side = V(c, 0., s);
            let all = columns(FLOOR, O, side, 0.016, false);
            let mean = |hue: f32| {
                let of: Vec<f32> = all.iter().filter(|k| k.hue == hue).map(|k| k.foot.dot(side)).collect();
                (of.iter().sum::<f32>() / of.len() as f32, of.len())
            };
            let ((ice, a), (pink, b), (_, acid)) = (mean(0.), mean(2.), mean(1.));
            assert!(ice < -0.02 && pink > 0.02 && a > 12 && b > 12, "ice at {ice}, pink at {pink}");
            assert!(acid * 8 < a + b, "acid green is rare");
        }
    }

    /// On a wall the arrows are what one climbs by. The mist runs beside them, over the edge.
    #[test]
    fn the_arrows_up_a_wall_stay_free() {
        let (lip, feet) = (V(0., 3., 0.), V(0., 3., -0.4));
        let all = columns(Bed::Edge { lip, face: Z, low: false }, feet, X, 0.016, false);
        let wall: Vec<&Column> = all.iter().filter(|k| k.foot.1 < 2.9).collect();
        assert!(wall.len() > 15 && wall.iter().all(|k| k.foot.0.abs() > 0.19 && k.foot.2 > 0.));
        assert!(wall.iter().all(|k| k.foot.1 + k.long > lip.1), "it ends below the edge");
    }

    /// On a pipe it runs along the pipe, and in midair part of it falls.
    #[test]
    fn it_follows_what_the_hands_hold_and_falls_where_nothing_does() {
        for r in &pipes::ROUTES {
            let p = r.hang(r.foot.1 + 1.);
            let axis = V(r.foot.0, p.1, r.foot.2) + r.out * pipes::OFF;
            for k in columns(Bed::Pipe { axis, out: r.out }, p, X, 0.016, false) {
                let off = (k.foot - axis).flat();
                assert!(k.way == 1. && off.len() < 0.36 && off.dot(r.out) > 0.05, "{off:?}");
            }
        }
        let air = columns(Bed::Air, O, X, 0.016, false);
        let down = air.iter().filter(|k| k.way < 0.).count();
        assert!(down > 10 && air.len() - down > 10);
    }

    /// Seen through a lens or from far away, a square is always two to five lines high on a
    /// display that has 900 of them: large enough to be a square, and never a tile.
    #[test]
    fn its_squares_have_the_same_size_at_every_distance() {
        let tall = (Settings::default().fov.to_radians() * 0.5).tan();
        for zoom in [1., 2., 4., 8.] {
            for i in 3..30 {
                let real = i as f32 * 0.5 * zoom;
                let dots = square(real / zoom) / (real / zoom) * 450. / tall;
                assert!((1.6..5.).contains(&dots), "{dots} lines at {real} m, {zoom} times");
            }
        }
        // It gets weaker when it fills the picture, not stronger.
        assert_eq!((apart(1.1), apart(5.)), (0., 1.));
    }

    /// A filament stays inside the mist, and it is never a straight line.
    #[test]
    fn filaments_are_jagged_and_stay_in_the_mist() {
        for n in 0..2000u32 {
            let all = filament(O, X, STANDS, |k| chance(n * 97 + k));
            assert!(all.len() > 1 && all.iter().all(|p| p.0.abs() < WIDE + 0.12 && (0.0..STANDS).contains(&p.1)), "{all:?}");
            let turns = all.windows(3).filter(|w| ((w[1] - w[0]).unit() - (w[2] - w[1]).unit()).len() > 0.05).count();
            assert!(turns * 2 + 3 >= all.len(), "{all:?}");
        }
    }
}

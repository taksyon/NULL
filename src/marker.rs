//! The Glitch marker: what one has to know about the place where a jump would end.
//!
//! It has two halves. The signs drawn here are thin. They are there from the first moment and
//! follow the aim without delay, because the player aims with them:
//!
//! | Sign                                     | Meaning                                  |
//! |------------------------------------------|------------------------------------------|
//! | four corners and a cross on the floor    | the feet will be here                    |
//! | the same, faint, and a hair-thin upright | here, and something stands in front of it |
//! | a lid above them                         | there is only room to crouch             |
//! | arrows up a wall, a line on its edge     | up there, over the edge                  |
//! | two brackets around a pipe or a ladder   | holding on to it                         |
//! | a dotted line down to a smaller mark     | in midair, and this is what lies below   |
//! | red, a large X, and nothing is broken    | not enough Flux                          |
//!
//! They belong to the jump that will follow, so they look like it: the same three colours
//! (glitchink.glsl), come apart at every edge, loose ends that sit a step beside their place,
//! and shards that break off, fly out and snap back. fault.rs says what is broken and when.
//! The tips of the corners, the cross and the ends of every line never are: they are the
//! aim. When the button comes up, all of it flies apart ([`Marker::burst`]), and that is what
//! the tearing of the picture begins with.
//!
//! Every line has a dark seam, so it can be read on white tiles as well as on wet
//! asphalt. The mark lies on what will carry the feet and ends where that ends: on a
//! railing it is no more than a line along the railing. Its cross is left out where the
//! crosshair is, one of them is enough.
//!
//! All sizes follow the size on the display and not the distance alone ([`Pen::far`]). Seen
//! through a lens that brings everything closer, the lines stay as thin as they are.
//!
//! The other half is the figure that stands there and does not (cryptogram.rs, cipher.rs). Two more bodies belong to the
//! jump itself: the one at the target in its first pictures (`solved`), and the ghost that
//! stays where it began (`echo`, afterimage.rs).
use super::*;
use actor::hero::afterimage::{Arrival, Shade};
use cryptogram::{Cryptogram, Sitter};
use fault::Fault;
use std::cell::Cell;
#[path = "fault.rs"]
mod fault;
#[path = "cryptogram.rs"]
mod cryptogram;
extern "C" {
    fn glPushAttrib(bits: u32);
    fn glPopAttrib();
}

/// Seconds after the button is let go in which somebody stands at the target for real, and
/// how close the eye may have come to them.
const SOLVED: f32 = 0.060;
const CLOSE: f32 = 2.2;
/// Seconds for which the marker flies apart after that, and how close the eye may be to it.
const FLUNG: f32 = 0.085;
const FACE: f32 = 1.3;
/// Arrows on a wall at the same time, and the distance between two of them.
const ARROWS: usize = 3;
const PITCH: f32 = 0.26;
/// From here on to the tip of a corner nothing of the mark ever breaks: 1 is the tip, and the
/// lines of a corner begin at 0.58.
const HOME: f32 = 0.79;
/// Half the width of the mark on the floor, up to six metres away. Farther away it grows, and
/// right in front of the player it is smaller, or it would be the largest thing in the picture.
const MARK: f32 = 0.20;
/// Something that is less than twice as wide as this is no floor but a railing or a pipe.
const NARROW: f32 = 0.16;
/// Room around a sign for its seam and its colours when they are farthest apart, at a distance
/// of one metre.
const MARGIN: f32 = 0.012;
/// How many times larger things look through this lens than through the usual one.
fn lens(c: &hall::Camera) -> f32 {
    static USUAL: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    c.tall / USUAL.get_or_init(|| (Settings::default().fov.to_radians() * 0.5).tan())
}

/// What a quad of marker.frag shows.
#[derive(Clone, Copy)]
enum Sign {
    /// Four corners with a cross in the middle, lying on the floor.
    Spot,
    /// A straight line from the lower to the upper end of the quad.
    Line,
    /// An arrowhead that points up.
    Arrow,
    /// The same as `Spot` for a jump that is too expensive.
    Dead,
    /// A splinter that has broken off.
    Shard,
}

/// Loaded once.
pub(super) struct Marker {
    signs: u32,
    figure: Cryptogram,
    ghost: Shade,
}

impl Marker {
    pub(super) unsafe fn load() -> Self {
        let ink = |s: &str| s.replace("// SHARED_INK", include_str!("glitchink.glsl"));
        let signs = compile(include_str!("marker.vert"), &ink(include_str!("marker.frag")));
        glUseProgram(signs);
        surface::sampler(signs, "behind", cryptogram::BEHIND as i32);
        glUseProgram(0);
        Self { signs, figure: Cryptogram::load(), ghost: Shade::load(&ink(include_str!("marker.glsl"))) }
    }

    /// Draw it over the finished people and rooms. `behind` is the texture with the picture
    /// as it is without it, or 0. Leaves blending on and no program.
    pub(super) unsafe fn draw(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, r: &Reach, f: &Frame, behind: u32) {
        let eye = f.camera.eye;
        // On a pipe the body holds on and faces the wall. Elsewhere it looks ahead.
        let hold = held(r);
        let how = match r {
            _ if hold.is_some() => Arrival::Hanging,
            _ if r.low => Arrival::Crouched,
            _ if r.ground => Arrival::Landing,
            _ => Arrival::Falling,
        };
        if g.energy >= g.glitch_cost() {
            let who = Sitter { how, feet: r.p, way: hold.map_or(g.dir().flat().unit(), |h| h.out * -1.) };
            self.figure.draw(stream, scene, g, f, &who, behind, lens(&f.camera));
        }
        let fault = if g.energy < g.glitch_cost() { Fault::none() } else { Fault::now(&g.cipher, f.calm, g.frozen()) };
        let pen = Pen::new(g, &f.camera, fault);
        let cover = Cover::new(g, eye, r.p);
        // The second time only what the first time was covered by a desk, or by the leaves
        // of a plant. Seen from outside, what the player's own back covers stays covered.
        self.print(stream, scene, f, behind, &pen, !f.seen || cover.any(), |batch| signs(batch, g, r, hold, &pen, &cover));
    }

    /// Send signs to the graphics card: all of them, and if `twice` also what of them is
    /// hidden behind something, faintly.
    #[allow(clippy::too_many_arguments)]
    unsafe fn print(&self, stream: &mut geometry::Stream, scene: &Scene, f: &Frame, behind: u32, pen: &Pen, twice: bool, draw: impl Fn(&mut Batch)) {
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        glUseProgram(self.signs);
        let at = |name: &[u8]| glGetUniformLocation(self.signs, name.as_ptr());
        cryptogram::bind(behind);
        glPushAttrib(0x100);
        for hidden in [false, true] {
            if hidden && !twice {
                break;
            }
            glDepthFunc(if hidden { 516 } else { 513 });
            glUniform3f(at(b"mode\0"), f.plain as u8 as f32, 1. / f.size.0 as f32, 1. / f.size.1 as f32);
            glUniform3f(at(b"hidden\0"), hidden as u8 as f32, pen.fault.split(), 0.);
            pen.count.set(0);
            pen.covered.set(hidden);
            draw(&mut stream.batch);
            stream.flush(scene.legacy);
            glUseProgram(self.signs);
        }
        glPopAttrib();
        glUseProgram(0);
        glDepthMask(1);
    }

    /// The button came up: the marker flies apart. This is part of the scene, like the body
    /// next to it (`solved`), so the picture tears together with it and the shards are what
    /// the tearing begins with. With LIGHTNING / SOFT it only fades.
    pub(super) unsafe fn burst(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, behind: u32) {
        let r = &g.rift;
        let far = (r.at + Y * 0.4 - f.camera.eye).len();
        if r.age >= FLUNG || f.seen || g.frozen() || far < FACE {
            return;
        }
        let fault = if f.calm { Fault::now(&g.cipher, true, false) } else { Fault::flung(r.seed) };
        let pen = Pen::new(g, &f.camera, fault);
        // In whole steps, like everything else that flies.
        let step = (r.age * 30.).floor();
        let left = if f.calm { 1. - r.age / FLUNG } else { 1. - 0.22 * step };
        self.print(stream, scene, f, behind, &pen, false, |batch| pen.flung(batch, r.at, step, left, f.calm));
    }

    /// The button was let go and the key fits: for a few pictures somebody stands at the
    /// target, whole and right, and the eye flies towards them. This body is part of the
    /// scene, so it falls apart together with it (nightmare.rs).
    pub(super) unsafe fn solved(&self, scene: &Scene, g: &Game, f: &Frame) {
        let r = &g.rift;
        // Seen from outside, the player is there already.
        if r.age >= SOLVED || f.calm || f.seen || g.frozen() || (r.at + Y * 0.9 - f.camera.eye).len() < CLOSE {
            return;
        }
        let hold = if g.b.ground { None } else { route(r.at) };
        let how = match () {
            _ if hold.is_some() => Arrival::Hanging,
            _ if g.low > 0.5 => Arrival::Crouched,
            _ if g.b.ground => Arrival::Landing,
            _ => Arrival::Falling,
        };
        let way = hold.map_or(V(r.yaw.sin(), 0., -r.yaw.cos()), |h| h.out * -1.);
        glDisable(3042);
        cryptogram::stand(scene, g, &Sitter { how, feet: r.at, way }, f.camera.eye);
        glEnable(3042);
    }

    /// The echo of the player's body at the place a Glitch left: it stands there for a
    /// second, comes apart sideways and is gone.
    pub(super) unsafe fn echo(&self, cast: &actor::Cast, g: &Game, f: &Frame) {
        let (r, camera) = (&g.rift, &f.camera);
        // A real hologram (AFTERIMAGE) takes its place.
        if !(rift::LANDING..rift::ECHO).contains(&r.age) || g.decoy.is_some() || !camera.sees(r.from + Y, 1.6) {
            return;
        }
        let t = (r.age - rift::LANDING) / (rift::ECHO - rift::LANDING);
        // Whole for a moment, then pulled apart faster and faster.
        let pull = ((t - 0.25) / 0.75).max(0.).powi(2);
        let far = (r.from + Y - camera.eye).len();
        // After a very short jump the player would stand in the middle of it.
        let near = ((far - 1.6) / 1.4).clamp(0., 1.);
        if near == 0. {
            return;
        }
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        self.ghost.bind();
        glUniform3f(self.ghost.beat, g.clock % 600., f.calm as u8 as f32, 0.);
        glUniform3f(self.ghost.light, (1.5 + 0.04 * far.min(20.)) * (1. - t).powf(0.7) * near, f.plain as u8 as f32, pull * 2.4);
        let how = if r.squat { Arrival::Crouched } else { Arrival::Landing };
        let way = V(r.yaw.sin(), 0., -r.yaw.cos());
        // Its slices grow with the distance, or they would melt into a grey blur. In three
        // steps rather than smoothly, so that nothing crawls while the player walks.
        let coarse = match far {
            f if f < 6. => 1.,
            f if f < 11. => 1.4,
            _ => 1.7,
        };
        cast.afterimage(&self.ghost, how, r.from, way, g, camera.eye, coarse, 0.02 + 0.002 * far + 0.10 * pull);
        glUseProgram(0);
        glDepthMask(1);
        glBlendFunc(770, 771);
    }
}

/// The pipe or ladder that a body with its feet at `p` holds on to.
fn route(p: V) -> Option<&'static pipes::Route> {
    Game::route_at(p)?;
    pipes::ROUTES.iter().find(|r| (r.hang(p.1) - p).len() < 0.01)
}
/// The same for the end of a jump.
pub(super) fn held(r: &Reach) -> Option<&'static pipes::Route> {
    if r.ground || r.ledge.is_some() { None } else { route(r.p) }
}

/// Every solid that touches a box, crates included.
fn nearby(g: &Game, zone: Block) -> Vec<Block> {
    g.w.iter().copied().chain(g.boxes.iter().map(|b| bounds(b.p, BOX))).filter(|b| b.overlaps(zone)).collect()
}
/// What stands between the eye and the place where the feet will be.
struct Cover {
    eye: V,
    feet: V,
    solids: Vec<Block>,
}

impl Cover {
    fn new(g: &Game, eye: V, feet: V) -> Self {
        let half = (feet + Y * 0.9 - eye) * 0.5;
        let zone = Block { p: eye + half, h: half.abs() + V(0.3, 0.95, 0.3), kind: Kind::Body };
        Self { eye, feet, solids: nearby(g, zone) }
    }
    fn hides(&self, p: V) -> bool {
        let to = p - self.eye;
        wall(&self.solids, self.eye, to.unit()) < to.len() - 0.06
    }
    /// Whether any part of the mark is hidden.
    fn any(&self) -> bool {
        [O, X * MARK, X * -MARK, Z * MARK, Z * -MARK].iter().any(|d| self.hides(self.feet + *d + Y * 0.04))
    }
    /// If the middle of the mark is hidden: how high above the feet something can be seen again.
    /// No higher than a person.
    fn top(&self) -> Option<f32> {
        let hidden = |y: f32| self.hides(self.feet + Y * y);
        if !hidden(0.04) {
            return None;
        }
        let (mut low, mut high) = (0.04, 1.8);
        if hidden(high) {
            return Some(high);
        }
        for _ in 0..12 {
            let mid = (low + high) * 0.5;
            if hidden(mid) { low = mid } else { high = mid }
        }
        Some(high)
    }
}

/// All signs for a target. Where they are follows from the place alone and not from the time,
/// except for the arrows, which climb the wall. What of them is broken is up to `pen.fault`.
fn signs(batch: &mut Batch, g: &Game, r: &Reach, hold: Option<&pipes::Route>, pen: &Pen, cover: &Cover) {
    let far = pen.far(r.p + Y * 0.9);
    if r.ground {
        pen.spot(batch, g, r.p, 1.);
        // Above an edge there are the arrows already, see below.
        if let Some(top) = cover.top().filter(|_| r.ledge.is_none()) {
            pen.upright(batch, r.p, top, far);
        }
    }
    if r.low {
        pen.lid(batch, r.p, far);
    }
    if let Some((lip, face)) = r.ledge {
        pen.climb(batch, lip, face, g.poise.clock % 600.);
        pen.shards(batch, lip + face * 0.06, 0.26 * (far * 0.12).clamp(0.85, 2.), |_| true);
    } else if let Some(route) = hold {
        pen.brackets(batch, r.p, route, far);
    } else if !r.ground {
        pen.plumb(batch, g, r.p, far);
    }
}

/// What the feet would stand on: every solid that ends at their height near them.
struct Footing(Vec<Block>);

impl Footing {
    fn new(g: &Game, p: V) -> Self {
        let mut all = nearby(g, Block { p, h: V(0.7, 0.05, 0.7), kind: Kind::Body });
        all.retain(|b| (b.top() - p.1).abs() < 0.05);
        Self(all)
    }
    /// Is there something under this place? If nothing at all was found, somebody else knows
    /// better, and it counts as a floor.
    fn carries(&self, q: V) -> bool {
        self.0.is_empty() || self.0.iter().any(|b| (q.0 - b.p.0).abs() < b.h.0 + 0.015 && (q.2 - b.p.2).abs() < b.h.2 + 0.015)
    }
    /// If it is no wider than a railing: the place on it next to `p`, and the way along it as
    /// far as half the mark reaches there.
    fn narrow(&self, p: V, wide: f32) -> Option<(V, V)> {
        let off = |b: &Block| (((p.0 - b.p.0).abs() - b.h.0).max(0.)).hypot(((p.2 - b.p.2).abs() - b.h.2).max(0.));
        let b = self.0.iter().min_by(|a, b| off(a).total_cmp(&off(b)))?;
        let (along, across, long, half) = if b.h.0 > b.h.2 { (X, Z, b.h.0, b.h.2) } else { (Z, X, b.h.2, b.h.0) };
        let mid = b.p + along * (p - b.p).dot(along).clamp(-long, long);
        let mid = V(mid.0, p.1, mid.2);
        // A plank next to a plank is a floor.
        if half > NARROW || [-1., 1.].iter().any(|s| self.carries(mid + across * (s * (half + 0.06)))) {
            return None;
        }
        // Near its end the mark moves back until all of it is on it.
        let room = wide.min(long);
        let mid = mid + along * ((mid - b.p).dot(along).clamp(room - long, long - room) - (mid - b.p).dot(along));
        Some((mid, along * room))
    }
}

/// Draws signs that face the player.
struct Pen {
    eye: V,
    /// To the right as the camera sees it, and ahead on the floor.
    side: V,
    ahead: V,
    /// The jump is too expensive.
    dead: bool,
    /// The way the player looks.
    aim: V,
    /// What is broken at the moment.
    fault: Fault,
    /// See [`lens`], and half the height of the picture at a distance of one metre.
    lens: f32,
    tall: f32,
    /// How many lines there have been so far, so that each is broken in its own way.
    count: Cell<u32>,
    /// On which side of the sign the next lines are, for their colour: -1 left, 1 right, and 0 for
    /// a line that crosses the middle and has a half of each.
    hand: Cell<f32>,
    /// This time only what is hidden behind something is drawn.
    covered: Cell<bool>,
}

impl Pen {
    fn new(g: &Game, c: &hall::Camera, fault: Fault) -> Self {
        Self {
            eye: c.eye,
            side: g.right(),
            ahead: g.dir().flat().unit(),
            dead: g.energy < g.glitch_cost(),
            aim: g.dir(),
            fault,
            lens: lens(c),
            tall: c.tall,
            count: Cell::new(0),
            hand: Cell::new(0.),
            covered: Cell::new(false),
        }
    }
    /// How far away something seems to be: a lens that makes it four times as large brings it
    /// four times closer.
    fn far(&self, p: V) -> f32 {
        (p - self.eye).len() * self.lens
    }
    /// Is this so close to the crosshair that nothing may fly past there?
    fn aimed(&self, p: V) -> bool {
        let to = p - self.eye;
        let ahead = to.dot(self.aim);
        ahead > 0. && (to - self.aim * ahead).len() < ahead * self.tall * 0.05
    }
    /// A quad with a sign in it. `u` and `v` are the way from its middle to the right and
    /// to the upper edge, `size` their lengths in the units of the sign, and `shape` whatever
    /// that sign has to know. `part` is the piece of it that is wanted, from -1 to 1.
    #[allow(clippy::too_many_arguments)]
    fn piece(&self, batch: &mut Batch, sign: Sign, p: V, u: V, v: V, size: [f32; 2], shape: [f32; 4], strength: f32, part: [f32; 4]) {
        // While it flies apart it is no longer a question of Flux.
        batch.normal(sign as u8 as f32, (self.dead && self.fault.whole) as u8 as f32, strength);
        batch.tint(shape);
        for (a, b) in [(part[0], part[1]), (part[2], part[1]), (part[2], part[3]), (part[0], part[3])] {
            batch.tag([a * size[0], b * size[1], 0., 1.]);
            batch.vertex(p + u * a + v * b);
        }
    }
    fn quad(&self, batch: &mut Batch, sign: Sign, p: V, u: V, v: V, size: [f32; 2], shape: [f32; 4], strength: f32) {
        self.piece(batch, sign, p, u, v, size, shape, strength, [-1., -1., 1., 1.]);
    }
    /// A thin line from `a` to `b`. A piece of it may have slipped out of its middle.
    fn line(&self, batch: &mut Batch, a: V, b: V, thick: f32, strength: f32) {
        let i = self.count.replace(self.count.get() + 1);
        let far = self.far(a.mix(b, 0.5));
        let long = (b - a).len();
        // Too short, and nobody could tell what is broken and what is whole.
        let Some((from, to, slip)) = self.fault.cut(i).filter(|_| long > 0.012 * far) else {
            return self.stroke(batch, a, b, thick, strength);
        };
        let (from, to) = (a.mix(b, from), a.mix(b, to));
        let across = armor::cross((b - a).unit(), (self.eye - a).unit()).unit() * (slip * (0.0065 * far).min(0.12 * long).min(0.05));
        // Three pieces, and each keeps the colour it has in the whole line.
        let hand = self.hand.get();
        let middle = a.mix(b, 0.5);
        for (a, b) in [(a, from), (from + across, to + across), (to, b)] {
            let (off, half) = ((a.mix(b, 0.5) - middle).dot(self.side), (b - a).dot(self.side).abs() * 0.5);
            self.hand.set(if hand == 0. && off.abs() > half * 0.5 { off.signum() } else { hand });
            self.stroke(batch, a, b, thick, strength);
        }
        self.hand.set(hand);
    }
    /// The same, always whole.
    fn stroke(&self, batch: &mut Batch, a: V, b: V, thick: f32, strength: f32) {
        let (mid, half) = (a.mix(b, 0.5), (b - a) * 0.5);
        let long = half.len().max(1e-4);
        let along = half * (1. / long);
        // Turned so that it shows its broad side.
        let across = armor::cross(along, (self.eye - mid).unit()).unit();
        // Room for the seam, and for lines that would be thinner than a dot far away.
        let far = self.far(mid);
        // Close by a line is thinner than the thing it is drawn on would have it.
        let thick = thick.min(0.0030 * far);
        let room = thick * 0.5 + MARGIN * far;
        self.quad(batch, Sign::Line, mid, across * room, along * (long + room), [room, long + room], [thick * 0.5, long, 0., self.hand(along)], strength);
    }
    /// The colour of a line, see `hand`. One that stands upright in the middle is ice.
    fn hand(&self, along: V) -> f32 {
        match self.hand.get() {
            0. if along.1.abs() > 0.7 => -1.,
            hand => hand,
        }
    }
    /// Splinters that have broken off the sign around `p`, which reaches `wide` metres to each
    /// side. `room` says where one of them may be.
    fn shards(&self, batch: &mut Batch, p: V, wide: f32, room: impl Fn(V) -> bool) {
        let f = &self.fault;
        let far = self.far(p);
        // Whatever hides the marker may be somebody who shoots. The mark itself shines through
        // faintly, but nothing flies about in front of him.
        if self.covered.get() {
            return;
        }
        for i in 0..f.shards() {
            let luck = |k: u32| f.luck(400 + i * 11 + k);
            // From one end or the other, never from the middle, where the aim is.
            let way = if (i % 2 == 0) == (f.luck(399) < 0.5) { 1. } else { -1. };
            let away = f.away(i);
            let x = way * (wide * (1.22 + 0.95 * away) + 0.004 * far);
            let y = 0.026 * far.min(9.) * (0.25 + 1.1 * away * luck(0));
            let mid = p + self.side * x + self.ahead * (wide * 0.8 * (luck(1) - 0.5)) + Y * y;
            if self.aimed(mid) || !room(mid) {
                continue;
            }
            let long = (0.0065 + 0.0055 * luck(2)) * far;
            self.shard(batch, mid, long, 0.20 + 0.16 * luck(3), luck(4) * 6.28, ((i + f.number(3)) % 3) as f32, 1.);
        }
    }
    /// One splinter that faces the player: half its length, how wide it is for that, which way it
    /// points, and which of the three colours it has.
    #[allow(clippy::too_many_arguments)]
    fn shard(&self, batch: &mut Batch, mid: V, long: f32, slim: f32, turn: f32, color: f32, strength: f32) {
        let (s, c) = turn.sin_cos();
        let up = armor::cross(self.side, (mid - self.eye).unit()).unit();
        let (u, v) = (self.side * c + up * s, up * c - self.side * s);
        let room = 0.004 * self.far(mid);
        let half = [long * slim, long];
        self.quad(batch, Sign::Shard, mid, u * (half[0] + room), v * (half[1] + room), [half[0] + room, half[1] + room], [half[0], half[1], color, 0.], strength);
    }
    /// What is left of the marker in the first pictures of a jump: its four corners, each on
    /// its way out, and splinters between them. `step` counts from 0.
    fn flung(&self, batch: &mut Batch, p: V, step: f32, strength: f32, calm: bool) {
        let far = self.far(p);
        let wide = MARK * (far / 6.).clamp(0.6, 2.4);
        let thick = 0.012 * (far / 6.);
        let out = if calm { 0. } else { 0.35 + 0.75 * step };
        for (i, (sx, sz)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].into_iter().enumerate() {
            let luck = |k: u32| if calm { 0. } else { self.fault.luck(500 + i as u32 * 7 + k) };
            let tip = p + (self.side * sx + self.ahead * sz) * (wide * (1. + out * (0.7 + 0.6 * luck(0)))) + Y * (0.02 + wide * out * luck(1));
            self.stroke(batch, tip, tip - self.side * (sx * wide * 0.42), thick, strength);
            self.stroke(batch, tip, tip - self.ahead * (sz * wide * 0.42) + Y * (0.2 * wide * out * luck(2)), thick, strength);
        }
        for i in 0..if calm { 0 } else { 9u32 } {
            let luck = |k: u32| self.fault.luck(600 + i * 11 + k);
            let (s, c) = (i as f32 * 0.7 + luck(0)).sin_cos();
            let mid = p + (self.side * c + self.ahead * s) * (wide * (0.8 + 2.2 * out * luck(1))) + Y * (0.05 + wide * (0.4 + 2.6 * out) * luck(2));
            self.shard(batch, mid, (0.010 + 0.016 * luck(3)) * far, 0.12 + 0.2 * luck(4), luck(5) * 6.28, (i % 3) as f32, strength);
        }
    }
    /// An X that faces the player: nobody can go there.
    fn no(&self, batch: &mut Batch, mid: V, far: f32) {
        let half = 0.014 * far;
        let up = armor::cross(self.side, (mid - self.eye).unit()).unit();
        for s in [-1., 1.] {
            let way = (self.side * s + up) * half;
            self.stroke(batch, mid - way, mid + way, 0.0022 * far, 1.);
        }
    }
    /// Where the feet will be. It grows with the distance, and a little deeper than wide
    /// where one looks along the floor, or it would shrink to a dash.
    fn spot(&self, batch: &mut Batch, g: &Game, p: V, strength: f32) {
        let to = p - self.eye;
        let far = self.far(p);
        // Nobody can see what lies on a floor above the eyes. The arrows have to do.
        if to.1 > -0.12 {
            return;
        }
        let steep = (to.1.abs() / to.len().max(0.1)).max(0.05);
        let close = 0.60 + 0.40 * ((far - 1.2) / 2.8).clamp(0., 1.);
        let wide = MARK * close * (far / 6.).clamp(1., 2.4);
        let deep = wide * (0.26 / steep).clamp(1., 1.25);
        // As thick as a hair, however close it is.
        let thick = 0.0055 * (far / 6.).max(0.2);
        let (u, v) = (wide * 1.35 + MARGIN * far, deep * 1.35 + MARGIN * far / steep);
        // From afar the depth of the floor and of this get too similar.
        let lift = Y * (0.012 + 0.0018 * to.len());
        let sign = if self.dead { Sign::Dead } else { Sign::Spot };
        let floor = Footing::new(g, p);
        if let Some((mid, along)) = floor.narrow(p, wide) {
            // Two pieces with a short one between them: what the mark looks like from far away.
            // Closer to the eye instead of higher up, or it would hang above something so thin.
            let near = |t: f32| {
                let q = mid + along * t + Y * 0.002;
                self.eye + (q - self.eye) * (1. - (0.03 / to.len()).min(0.1))
            };
            for (from, to) in [(-1., -0.5), (-0.14, 0.14), (0.5, 1.)] {
                self.line(batch, near(from), near(to), thick * 2., strength);
            }
            return;
        }
        // Where the crosshair is, there is a cross already.
        let there = to.dot(self.aim) > to.len() * (1. - 0.0005 * self.lens * self.lens);
        let (shape, size) = ([wide, deep, thick, there as u8 as f32], [u, v]);
        // Even so it would be nothing but a line on something as high as the eyes. There its far
        // edge rises a little. From here that looks like a floor seen from higher up.
        let rise = Y * (wide * 0.30 - deep * steep).max(0.);
        let lift = lift + rise;
        let (x, y) = (self.side * u, self.ahead * v + rise * (v / deep));
        let carried = |a: f32, b: f32| floor.carries(p + x * a + y * b);
        let edge = [wide / u, deep / v];
        self.shards(batch, p + lift, wide, |q| floor.carries(q));
        if [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].iter().all(|(a, b)| carried(a * edge[0], b * edge[1])) {
            if self.fault.whole {
                self.quad(batch, sign, p + lift, x, y, size, shape, strength);
                return;
            }
            // Cut along lines that no stroke crosses except the loose ends of the corners.
            // Those may lie a step beside their place. The tips and the cross stay.
            let cuts = |e: f32| [-1., -e * HOME, -e * 0.4, e * 0.4, e * HOME, 1.];
            let (a, b) = (cuts(edge[0]), cuts(edge[1]));
            for i in 0..5 {
                for j in 0..5 {
                    // In between there is nothing to see.
                    if !matches!((i, j), (2, 2)) && (i == 2 || j == 2) {
                        continue;
                    }
                    let part = [a[i], b[j], a[i + 1], b[j + 1]];
                    let (dx, dy) = self.loose((part[0] + part[2]) * 0.5 / edge[0], (part[1] + part[3]) * 0.5 / edge[1]);
                    self.piece(batch, sign, p + lift + x * (dx * edge[0]) + y * (dy * edge[1]), x, y, size, shape, strength, part);
                }
            }
            return;
        }
        // It lies at an edge, and nothing of it may hang in the air. So it is laid out in
        // tiles, and only those that lie on something count.
        const TILES: usize = 14;
        let at = |i: usize| i as f32 / TILES as f32 * 2. - 1.;
        for i in 0..TILES {
            for j in 0..TILES {
                let part = [at(i), at(j), at(i + 1), at(j + 1)];
                let (a, b) = ((part[0] + part[2]) * 0.5, (part[1] + part[3]) * 0.5);
                let (dx, dy) = self.loose(a / edge[0], b / edge[1]);
                let (dx, dy) = (dx * edge[0], dy * edge[1]);
                // Loose or not, it lies on something.
                if carried(a, b) && carried(a + dx, b + dy) {
                    self.piece(batch, sign, p + lift + x * dx + y * dy, x, y, size, shape, strength, part);
                }
            }
        }
    }
    /// How far a part of the mark is off its place. `a` and `b` say which part, with the
    /// corners at 1. There are eight loose ends, two at each corner.
    fn loose(&self, a: f32, b: f32) -> (f32, f32) {
        let corner = (a > 0.) as u32 * 2 + (b > 0.) as u32 * 4;
        let (x, y) = (a.abs(), b.abs());
        let between = 0.4..HOME;
        match () {
            _ if between.contains(&x) && y > HOME => (0., self.fault.end(corner).unwrap_or(0.)),
            _ if between.contains(&y) && x > HOME => (self.fault.end(corner + 1).unwrap_or(0.), 0.),
            _ => (0., 0.),
        }
    }
    /// The mark is behind something. This stands on it and rises until it can be seen, with
    /// a short bar at its end.
    fn upright(&self, batch: &mut Batch, p: V, top: f32, far: f32) {
        let size = (far / 6.).clamp(0.8, 2.);
        let end = p + Y * (top + 0.10 * size);
        self.line(batch, p, end, 0.005 * size, 0.75);
        let bar = self.side * (0.05 * size);
        self.line(batch, end - bar, end + bar, 0.006 * size, 0.9);
    }
    /// There is something above the head: only a crouched body fits.
    fn lid(&self, batch: &mut Batch, p: V, far: f32) {
        let size = (far / 6.).clamp(1., 2.);
        let (half, tick) = (0.21 * size, 0.07 * size);
        let top = p + Y * 1.12;
        let (l, r) = (top - self.side * half, top + self.side * half);
        for (a, b) in [(l, r), (l, l - Y * tick), (r, r - Y * tick)] {
            // The bar has both colours, each end the one of its side.
            self.hand.set(if a.1 == b.1 { 0. } else { (a - top).dot(self.side).signum() });
            self.line(batch, a, b, 0.011 * size, 1.);
        }
        self.hand.set(0.);
    }
    /// Hands around a pipe or a ladder: around the thing itself, not around the body that
    /// will hang half a metre in front of it. From the side these are two different places.
    fn brackets(&self, batch: &mut Batch, p: V, route: &pipes::Route, far: f32) {
        let size = (far / 6.).clamp(1., 2.);
        let axis = V(route.foot.0, p.1, route.foot.2) + route.out * pipes::OFF;
        // Drawn a little closer to the eye along the line of sight. It looks the same, but
        // no wall next to the pipe cuts anything off.
        let near = |q: V| self.eye + (q - self.eye) * (1. - (0.4 / far).min(0.4));
        let side = self.side;
        let half = if route.make == pipes::Make::Ladder { 0.30 } else { 0.15 } * (0.7 + 0.3 * size);
        let mid = axis + Y * 1.35;
        for s in [-1., 1.] {
            self.hand.set(s);
            let edge = mid + side * (s * half);
            let (up, inward) = (Y * (0.16 * size), side * (-s * 0.055 * size));
            self.line(batch, near(edge - up), near(edge + up), 0.009 * size, 1.);
            for end in [edge - up, edge + up] {
                self.line(batch, near(end), near(end + inward), 0.009 * size, 1.);
            }
        }
        self.hand.set(0.);
        if self.dead {
            self.no(batch, near(mid), far);
        } else {
            self.shards(batch, near(mid), half, |_| true);
        }
        // And a short line across it down where the feet are.
        self.line(batch, near(axis - side * half), near(axis + side * half), 0.009 * size, 0.8);
    }
    /// Up the wall and over its edge.
    fn climb(&self, batch: &mut Batch, lip: V, face: V, clock: f32) {
        let side = V(face.2.abs(), 0., face.0.abs());
        let far = (lip - self.eye).len();
        // Far away they would be too small to read, so they grow with distance.
        let size = (far * 0.12).clamp((far * 0.35).min(0.85), 2.);
        // Nothing moves when nothing is going to happen. Otherwise they climb in small steps,
        // because nothing about this is smooth.
        let glide = if self.dead { 0.5 } else { ((clock * 0.9).fract() * 10.).floor() / 10. + 0.05 };
        let (wing, drop) = (0.17 * size, 0.12 * size);
        for i in 0..ARROWS {
            // 0 at the bottom of the run, 1 at the edge.
            let t = (i as f32 + glide) / ARROWS as f32;
            let swell = (t * 2.6).min((1. - t) * 4.).clamp(0., 1.);
            let tip = lip + face * 0.05 + Y * ((t - 1.) * ARROWS as f32 * PITCH * size + 0.10);
            let room = 0.02 * size + MARGIN * far;
            let (u, v) = (wing + room, drop * 0.5 + room);
            let mid = tip - Y * (drop * 0.5);
            let shape = [wing, drop * 0.5, (0.0085 * size).min(0.0011 * far), 0.];
            // The end of a wing may have broken off. The point never does.
            let cut = wing * 0.55 / u;
            let slip = |k: u32| self.fault.end(i as u32 * 2 + k).map_or(O, |by| Y * (by * 0.30 * size));
            for (from, to, off) in [(-1., -cut, slip(0)), (-cut, cut, O), (cut, 1., slip(1))] {
                self.piece(batch, Sign::Arrow, mid + off, side * u, Y * v, [u, v], shape, swell, [from, -1., to, 1.]);
            }
        }
        // The edge itself, where the hands would go.
        let half = 0.26 * size;
        let edge = lip + face * 0.03 + Y * 0.012;
        self.line(batch, edge - side * half, edge + side * half, 0.012 * size, 1.);
        if self.dead {
            self.no(batch, edge + Y * (0.10 * size + 0.016 * far), far);
        }
    }
    /// In midair: a line down to whatever lies below, and the mark there.
    fn plumb(&self, batch: &mut Batch, g: &Game, p: V, far: f32) {
        let floor = below(g, p);
        let drop = p.1 - floor;
        let size = (far / 6.).clamp(1., 2.2);
        if self.dead {
            self.no(batch, p + Y * (0.02 * far), far);
        }
        self.shards(batch, p, 0.23 * size, |_| true);
        for s in [-1., 1.] {
            self.hand.set(s);
            self.line(batch, p + self.side * (s * 0.07 * size), p + self.side * (s * 0.23 * size), 0.012 * size, 1.);
        }
        self.hand.set(0.);
        // Dots that get further apart, so that a deep drop has no more of them than it needs.
        let (mut y, mut gap) = (0.10 * size, 0.16 * size);
        while y < drop - 0.05 && y < 30. {
            let long = (0.05 * size).min(drop - y);
            self.line(batch, p - Y * y, p - Y * (y + long), 0.010 * size, 0.85 * (1. - y / 34.));
            y += gap;
            gap *= 1.06;
        }
        // Deep drops have no landing worth showing.
        if drop < 29. {
            self.spot(batch, g, V(p.0, floor, p.2), 0.8);
        }
    }
}

/// Height of the floor straight below the feet, ignoring anything the body would miss.
fn below(g: &Game, p: V) -> f32 {
    let me = bounds(p, HUMAN);
    g.w.iter()
        .filter(|b| {
            (b.p.0 - me.p.0).abs() < b.h.0 + me.h.0
                && (b.p.2 - me.p.2).abs() < b.h.2 + me.h.2
                && b.top() <= p.1 + 0.01
        })
        .map(|b| b.top())
        .fold(p.1 - 30., f32::max)
}

/// Two arrows sinking onto the head of whoever can be hit from above.
pub(super) fn prey(batch: &mut Batch, g: &Game, feet: V) {
    let side = g.right();
    batch.color(RED, 1.);
    batch.normal(0., 0., 1.);
    for i in 0..2 {
        let t = (g.clock * 1.4 + i as f32 * 0.5).fract();
        let tip = feet + Y * (2.35 - 0.4 * t);
        let thick = 0.055 * (t * 4.).min((1. - t) * 4.).clamp(0., 1.);
        for s in [-1., 1.] {
            let wing = tip + side * (s * 0.17) + Y * 0.12;
            for q in [tip, tip + Y * thick, wing + Y * thick, wing] {
                batch.vertex(q);
            }
            for q in [wing, wing + Y * thick, tip + Y * thick, tip] {
                batch.vertex(q);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A target on a pipe is recognised as one, and a spot next to it isn't.
    #[test]
    fn pipes_are_held_on_to() {
        for r in &pipes::ROUTES {
            let p = r.hang(r.foot.1 + 1.);
            assert!(Game::route_at(p).is_some());
            assert!(Game::route_at(p + r.out * 0.5).is_none());
        }
    }

    type Corner = ([f32; 3], [f32; 3], [f32; 4]);
    fn pen(g: &Game, eye: V, fault: Fault, zoom: f32) -> Pen {
        let tall = (Settings::default().fov.to_radians() * 0.5).tan() / zoom;
        Pen::new(g, &hall::Camera::new(eye, g.yaw, g.pitch, 1.6, tall), fault)
    }
    /// The signs for a target, seen from the start of the street, with nothing broken.
    fn drawn(g: &Game, r: &Reach) -> Vec<Corner> {
        broken(g, r, Fault::none())
    }
    fn broken(g: &Game, r: &Reach, fault: Fault) -> Vec<Corner> {
        let mut batch = Batch::default();
        let eye = V(0., 1.6, 19.);
        signs(&mut batch, g, r, held(r), &pen(g, eye, fault, 1.), &Cover::new(g, eye, r.p));
        batch.corners().collect()
    }
    /// All the ways to be broken in ten minutes of aiming.
    fn faults() -> Vec<Fault> {
        let mut c = Cipher::default();
        let mut all: Vec<Fault> = Vec::new();
        for _ in 0..120 * 600 {
            c.follow(true, 0., 0., O, 1. / 120.);
            let now = Fault::now(&c, false, false);
            if all.last() != Some(&now) {
                all.push(now);
            }
        }
        all
    }
    fn target() -> Reach {
        Reach { p: V(1., 0., 12.), ground: true, low: false, ledge: None }
    }

    /// Where the feet will be has to be exact and calm: always there, never flickering.
    #[test]
    fn the_mark_on_the_floor_is_at_the_feet_and_holds_still() {
        let mut g = Game::new();
        g.aim = true;
        let r = target();
        let first = drawn(&g, &r);
        let middle = |k: usize| first.iter().map(|c| c.0[k]).sum::<f32>() / first.len() as f32;
        assert!((middle(0) - r.p.0).abs() < 0.01 && (middle(2) - r.p.2).abs() < 0.01, "{} {}", middle(0), middle(2));
        // Its far edge may rise a little, see `spot`.
        assert!(first.iter().all(|c| (0.0..0.08).contains(&(c.0[1] - r.p.1))), "it floats");
        for _ in 0..200 {
            g.tick(1. / 120., &[0; 512]);
            assert_eq!(drawn(&g, &r), first);
        }
    }

    /// Whatever flies about, the tips of the four corners and the cross stay where they are, in
    /// every single picture. And nothing flies across the place where the player is looking.
    #[test]
    fn however_broken_it_is_the_aim_never_moves() {
        let mut g = Game::new();
        g.aim = true;
        let r = target();
        let whole = drawn(&g, &r);
        assert_eq!(whole.len(), 4);
        let spot = |c: &Corner| c.1[0] == Sign::Spot as u8 as f32;
        let all = faults();
        assert!(all.len() > 1000);
        let mut moved = 0;
        for fault in all {
            let now = broken(&g, &r, fault);
            let has = |p: V| now.iter().filter(|c| spot(c)).any(|c| (V(c.0[0], c.0[1], c.0[2]) - p).len() < 1e-4);
            assert!(whole.iter().all(|c| has(V(c.0[0], c.0[1], c.0[2]))), "a tip has moved");
            // The piece with the cross in it.
            let mid = |q: &[Corner]| q.iter().fold(O, |a, c| a + V(c.0[0], c.0[1], c.0[2])) * 0.25;
            assert!(now.chunks(4).any(|q| spot(&q[0]) && (mid(q) - mid(&whole)).len() < 1e-4), "the cross has moved");
            // All that flies is small and low: nobody can be hidden behind it.
            let shards: Vec<V> = now.iter().filter(|c| c.1[0] == Sign::Shard as u8 as f32).map(|c| V(c.0[0], c.0[1], c.0[2])).collect();
            assert!(shards.iter().all(|p| p.1 < r.p.1 + 0.55 && (*p - r.p).len() < 1.2), "a shard is far away");
            moved += (now != whole) as u32;
            // Whoever looks right there sees nothing fly past.
            let eye = V(0., 1.6, 19.);
            let to = (r.p + Y * 0.1 - eye).unit();
            (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
            let pen = pen(&g, eye, fault, 1.);
            let mut batch = Batch::default();
            pen.shards(&mut batch, r.p, 0.2, |_| true);
            for q in batch.corners().collect::<Vec<_>>().chunks(4) {
                assert!(!pen.aimed(mid(q)));
            }
            (g.yaw, g.pitch) = (0., 0.);
        }
        assert!(moved > 1000);
    }

    /// A lens that brings everything closer makes no line thicker: what counts is the size on
    /// the display.
    #[test]
    fn through_a_lens_the_lines_stay_thin() {
        let mut g = Game::new();
        g.w.clear();
        let eye = V(0., 1.6, 19.);
        let ledge = Reach { ledge: Some((V(1., 3., 11.), Z)), ..target() };
        let air = Reach { p: V(1., 4., 12.), ground: false, ..target() };
        for r in [&ledge, &air] {
            // How thick the thickest line is on a display with 900 lines.
            let thick = |zoom: f32| {
                let mut batch = Batch::default();
                let pen = pen(&g, eye, Fault::none(), zoom);
                signs(&mut batch, &g, r, None, &pen, &Cover::new(&g, eye, r.p));
                let lines = batch.corners().filter(|c| c.1[0] == Sign::Line as u8 as f32);
                lines.map(|c| c.2[0] * 2. / (V(c.0[0], c.0[1], c.0[2]) - eye).len() * 450. / pen.tall).fold(0., f32::max)
            };
            for zoom in [1., 2., 4., 8.] {
                assert!((0.3..2.6).contains(&thick(zoom)), "{zoom} times: {}", thick(zoom));
            }
        }
    }

    /// All corners of what is drawn for a target when only `solids` stand around.
    fn among(solids: Vec<Block>, r: &Reach) -> Vec<V> {
        let mut g = Game::new();
        g.w = solids;
        g.boxes.clear();
        drawn(&g, r).iter().map(|c| V(c.0[0], c.0[1], c.0[2])).collect()
    }
    fn floor() -> Block {
        Block::new(V(0., -0.1, 12.), V(8., 0.1, 8.))
    }

    /// The end of a jump behind a desk is no secret: something thin rises from the mark until
    /// it can be seen above the desk, and no higher.
    #[test]
    fn behind_a_desk_something_shows_where_the_jump_ends() {
        let r = target();
        let (eye, high) = (V(0., 1.6, 19.), |all: &[V]| all.iter().fold(0f32, |a, p| a.max(p.1)));
        assert!(high(&among(vec![floor()], &r)) < 0.2);
        let desk = |top: f32| Block::new(V(0.9, top * 0.5, 13.), V(1.2, top * 0.5, 0.4));
        let mut last = 0.;
        for top in [0.6f32, 0.9, 1.2] {
            let all = among(vec![floor(), desk(top)], &r);
            // The line of sight over the edge of the desk, at the place of the feet.
            let over = eye.1 + (top - eye.1) * (r.p - eye).len() / (V(0.9, 0., 12.6) - V(eye.0, 0., eye.2)).len();
            assert!((over..over + 0.35).contains(&high(&all)), "{top}: {} and {over}", high(&all));
            assert!(high(&all) > last);
            last = high(&all);
        }
        // A wall hides everything. Then it is as high as somebody who stands there.
        let wall = Block::new(V(0.9, 2., 13.), V(3., 2., 0.2));
        assert!((1.7..2.1).contains(&high(&among(vec![floor(), wall], &r))));
    }

    /// The mark lies on what carries the feet, and nothing of it hangs in the air.
    #[test]
    fn on_railings_and_at_edges_no_part_of_the_mark_hangs_in_the_air() {
        let r = target();
        // The lines are drawn on strips a little wider than themselves.
        let room = 0.11;
        for half in [0.02, 0.05, 0.12] {
            let rail = Block::new(r.p - Y * 0.05, V(3., 0.05, half));
            let all = among(vec![rail], &r);
            assert!(!all.is_empty() && all.iter().all(|p| (p.2 - r.p.2).abs() < half + room), "railing {half}");
            assert!(all.iter().any(|p| p.0 < r.p.0 - 0.1) && all.iter().any(|p| p.0 > r.p.0 + 0.1));
        }
        // Close to the edge of a roof, which is ten centimetres to the right of the feet.
        let roof = Block::new(V(r.p.0 + 0.1 - 2., -1., 12.), V(2., 1., 6.));
        let all = among(vec![roof], &r);
        let right = all.iter().fold(f32::MIN, |a, p| a.max(p.0));
        assert!(right < r.p.0 + 0.1 + room && all.iter().any(|p| p.0 < r.p.0 - 0.2), "it reaches {right}");
        // Not even what has broken off.
        let mut g = Game::new();
        g.w = vec![roof];
        g.boxes.clear();
        for fault in faults().into_iter().take(400) {
            let all = broken(&g, &r, fault);
            assert!(all.iter().all(|c| c.0[0] < r.p.0 + 0.1 + room), "{fault:?}");
        }
        // On a floor made of planks it is whole, and one piece.
        let planks = (0..40).map(|i| Block::new(V(0., -0.1, 9. + i as f32 * 0.15), V(4., 0.1, 0.075))).collect();
        assert_eq!(among(planks, &r).len(), 4);
    }

    /// The body will hang half a metre in front of the pipe. From the side that is another
    /// place, and what the hands need is the pipe.
    #[test]
    fn the_brackets_are_around_the_pipe() {
        let g = Game::new();
        for route in &pipes::ROUTES {
            let p = route.hang(route.foot.1 + 1.);
            let r = Reach { p, ground: false, low: false, ledge: None };
            // From both sides, along the wall and away from it.
            for s in [-1., 1.] {
                let along = V(route.out.2, 0., route.out.0) * s;
                let eye = p + along * 4. + route.out * 2.5 + Y * 0.8;
                let mut batch = Batch::default();
                signs(&mut batch, &g, &r, held(&r), &pen(&g, eye, Fault::none(), 1.), &Cover::new(&g, eye, r.p));
                let axis = V(route.foot.0, p.1, route.foot.2) + route.out * pipes::OFF;
                let ahead = (axis - eye).flat().unit();
                let side = V(-ahead.2, 0., ahead.0);
                // How far to the side of the pipe everything is, at its distance.
                let aside: Vec<f32> = batch.corners().map(|c| {
                    let to = V(c.0[0], c.0[1], c.0[2]) - eye;
                    to.dot(side) / to.dot(ahead) * (axis - eye).flat().len()
                }).collect();
                let (low, high) = aside.iter().fold((9f32, -9f32), |(l, h), x| (l.min(*x), h.max(*x)));
                assert!((low + high).abs() < 0.06 && high < 0.45, "{:?}: from {low} to {high}", route.foot);
            }
        }
    }

    /// Floor, low ceiling, edge, pipe, midair and too little Flux look different.
    #[test]
    fn every_target_has_signs_of_its_own() {
        let mut g = Game::new();
        g.w.clear();
        let pipe = pipes::ROUTES[0].hang(pipes::ROUTES[0].foot.1 + 1.);
        let all = [
            target(),
            Reach { low: true, ..target() },
            Reach { ledge: Some((V(1., 3., 11.), Z)), ..target() },
            Reach { p: pipe, ground: false, ..target() },
            Reach { p: V(1., 4., 12.), ground: false, ..target() },
        ];
        // Which signs there are, in order, and how many of each. Never drawn in the same way.
        let kinds = |g: &Game, r: &Reach| drawn(g, r).chunks(4).map(|q| (q[0].1[0] as u32, q[0].1[1] as u32)).collect::<Vec<_>>();
        let seen: Vec<_> = all.iter().map(|r| kinds(&g, r)).collect();
        for (i, a) in seen.iter().enumerate() {
            assert!(!a.is_empty() && a.iter().all(|k| k.1 == 0));
            assert!(seen[..i].iter().all(|b| b != a), "target {i} looks like another one");
        }
        g.energy = 0.;
        for r in &all {
            assert!(kinds(&g, r).iter().all(|k| k.1 == 1), "all of it is red without Flux");
        }
    }

    /// Arrows that move say that something is going to happen.
    #[test]
    fn arrows_stop_when_the_jump_is_too_expensive() {
        let mut g = Game::new();
        let r = Reach { ledge: Some((V(1., 3., 11.), Z)), ..target() };
        let glides = |g: &mut Game| {
            let before = drawn(g, &r);
            g.poise.clock += 0.2;
            drawn(g, &r) != before
        };
        assert!(glides(&mut g));
        g.energy = 0.;
        assert!(!glides(&mut g));
    }
}

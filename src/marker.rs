//! The Glitch marker: what one has to know about the place where a jump would end.
//!
//! It has two halves that are opposites of each other. The signs drawn here are thin and
//! calm. They are there from the first moment, follow the aim without delay and never
//! flicker, because the player aims with them:
//!
//! | Sign                                     | Meaning                                  |
//! |------------------------------------------|------------------------------------------|
//! | four corners and a cross on the floor    | the feet will be here                    |
//! | the same, faint, and a hair-thin upright | here, and something stands in front of it |
//! | a lid above them                         | there is only room to crouch             |
//! | arrows up a wall, a line on its edge     | up there, over the edge                  |
//! | two brackets around a pipe or a ladder   | holding on to it                         |
//! | a dotted line down to a smaller mark     | in midair, and this is what lies below   |
//! | dark red, an X instead of the cross      | not enough Flux                          |
//!
//! Every line has a dark seam, so it can be read on white tiles as well as on wet
//! asphalt. The mark lies on what will carry the feet and ends where that ends: on a
//! railing it is no more than a line along the railing. Its cross is left out where the
//! crosshair is, one of them is enough.
//!
//! The other half is the figure that stands there and does not (cryptogram.rs, cipher.rs).
//! It can come and go as it likes, because nobody needs it. Two more bodies belong to the
//! jump itself: the one at the target in its first pictures (`solved`), and the ghost that
//! stays where it began (`echo`, afterimage.rs).
use super::*;
use actor::hero::afterimage::{Arrival, Shade};
use cryptogram::{Cryptogram, Sitter};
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
/// Arrows on a wall at the same time, and the distance between two of them.
const ARROWS: usize = 3;
const PITCH: f32 = 0.26;
/// Half the width of the mark on the floor, up to six metres away. Farther away it grows, and
/// right in front of the player it is smaller, or it would be the largest thing in the picture.
const MARK: f32 = 0.20;
/// Something that is less than twice as wide as this is no floor but a railing or a pipe.
const NARROW: f32 = 0.16;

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
}

/// Loaded once.
pub(super) struct Marker {
    signs: u32,
    figure: Cryptogram,
    ghost: Shade,
}

impl Marker {
    pub(super) unsafe fn load() -> Self {
        let signs = compile(include_str!("marker.vert"), include_str!("marker.frag"));
        glUseProgram(signs);
        surface::sampler(signs, "behind", cryptogram::BEHIND as i32);
        glUseProgram(0);
        Self { signs, figure: Cryptogram::load(), ghost: Shade::load(include_str!("marker.glsl")) }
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
            self.figure.draw(stream, scene, g, f, &who, behind);
        }
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        glUseProgram(self.signs);
        let at = |name: &[u8]| glGetUniformLocation(self.signs, name.as_ptr());
        cryptogram::bind(behind);
        glPushAttrib(0x100);
        let cover = Cover::new(g, eye, r.p);
        for hidden in [false, true] {
            // The second time only what the first time was covered by a desk, or by the leaves
            // of a plant. Seen from outside, what the player's own back covers stays covered.
            if hidden && f.seen && !cover.any() {
                break;
            }
            glDepthFunc(if hidden { 516 } else { 513 });
            glUniform3f(at(b"mode\0"), f.plain as u8 as f32, 1. / f.size.0 as f32, 1. / f.size.1 as f32);
            glUniform3f(at(b"hidden\0"), hidden as u8 as f32, 0., 0.);
            signs(&mut stream.batch, g, r, hold, eye, &cover);
            stream.flush(scene.legacy);
            glUseProgram(self.signs);
        }
        glPopAttrib();
        glUseProgram(0);
        glDepthMask(1);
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

/// All signs for a target. They follow from the place alone and not from the time, except
/// for the arrows, which glide up the wall.
fn signs(batch: &mut Batch, g: &Game, r: &Reach, hold: Option<&pipes::Route>, eye: V, cover: &Cover) {
    let far = (r.p + Y * 0.9 - eye).len();
    let pen = Pen { eye, side: g.right(), ahead: g.dir().flat().unit(), dead: g.energy < g.glitch_cost(), aim: g.dir() };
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
}

impl Pen {
    /// A quad with a sign in it. `u` and `v` are the way from its middle to the right and
    /// to the upper edge, `size` their lengths in the units of the sign, and `shape` whatever
    /// that sign has to know. `part` is the piece of it that is wanted, from -1 to 1.
    #[allow(clippy::too_many_arguments)]
    fn piece(&self, batch: &mut Batch, sign: Sign, p: V, u: V, v: V, size: [f32; 2], shape: [f32; 4], strength: f32, part: [f32; 4]) {
        batch.normal(sign as u8 as f32, self.dead as u8 as f32, strength);
        batch.tint(shape);
        for (a, b) in [(part[0], part[1]), (part[2], part[1]), (part[2], part[3]), (part[0], part[3])] {
            batch.tag([a * size[0], b * size[1], 0., 1.]);
            batch.vertex(p + u * a + v * b);
        }
    }
    fn quad(&self, batch: &mut Batch, sign: Sign, p: V, u: V, v: V, size: [f32; 2], shape: [f32; 4], strength: f32) {
        self.piece(batch, sign, p, u, v, size, shape, strength, [-1., -1., 1., 1.]);
    }
    /// A thin line from `a` to `b`.
    fn line(&self, batch: &mut Batch, a: V, b: V, thick: f32, strength: f32) {
        let (mid, half) = (a.mix(b, 0.5), (b - a) * 0.5);
        let long = half.len().max(1e-4);
        let along = half * (1. / long);
        // Turned so that it shows its broad side.
        let across = armor::cross(along, (self.eye - mid).unit()).unit();
        // Room for the seam, and for lines that would be thinner than a dot far away.
        let far = (mid - self.eye).len();
        let room = thick * 0.5 + 0.0045 * far.max(1.);
        self.quad(batch, Sign::Line, mid, across * room, along * (long + room), [room, long + room], [thick * 0.5, long, 0., 0.], strength);
    }
    /// Where the feet will be. It grows with the distance, and a little deeper than wide
    /// where one looks along the floor, or it would shrink to a dash.
    fn spot(&self, batch: &mut Batch, g: &Game, p: V, strength: f32) {
        let to = p - self.eye;
        let far = to.len();
        // Nobody can see what lies on a floor above the eyes. The arrows have to do.
        if to.1 > -0.12 {
            return;
        }
        let steep = (to.1.abs() / far.max(0.1)).max(0.05);
        let close = 0.60 + 0.40 * ((far - 1.2) / 2.8).clamp(0., 1.);
        let wide = MARK * close * (far / 6.).clamp(1., 2.4);
        let deep = wide * (0.26 / steep).clamp(1., 1.25);
        // As thick as a hair, however close it is.
        let thick = 0.0055 * (far / 6.).max(0.2);
        let (u, v) = (wide * 1.35 + 0.0045 * far, deep * 1.35 + 0.0045 * far / steep);
        // From afar the depth of the floor and of this get too similar.
        let lift = Y * (0.012 + 0.0018 * far);
        let sign = if self.dead { Sign::Dead } else { Sign::Spot };
        let floor = Footing::new(g, p);
        if let Some((mid, along)) = floor.narrow(p, wide) {
            // Two pieces with a short one between them: what the mark looks like from far away.
            // Closer to the eye instead of higher up, or it would hang above something so thin.
            let near = |t: f32| {
                let q = mid + along * t + Y * 0.002;
                self.eye + (q - self.eye) * (1. - (0.03 / far).min(0.1))
            };
            for (from, to) in [(-1., -0.5), (-0.14, 0.14), (0.5, 1.)] {
                self.line(batch, near(from), near(to), thick * 2., strength);
            }
            return;
        }
        // Where the crosshair is, there is a cross already.
        let there = to.dot(self.aim) > far * 0.9995;
        let (shape, size) = ([wide, deep, thick, there as u8 as f32], [u, v]);
        // Even so it would be nothing but a line on something as high as the eyes. There its far
        // edge rises a little. From here that looks like a floor seen from higher up.
        let rise = Y * (wide * 0.30 - deep * steep).max(0.);
        let lift = lift + rise;
        let (x, y) = (self.side * u, self.ahead * v + rise * (v / deep));
        let carried = |a: f32, b: f32| floor.carries(p + x * a + y * b);
        let edge = [wide / u, deep / v];
        if [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].iter().all(|(a, b)| carried(a * edge[0], b * edge[1])) {
            self.quad(batch, sign, p + lift, x, y, size, shape, strength);
            return;
        }
        // It lies at an edge, and nothing of it may hang in the air. So it is laid out in
        // tiles, and only those that lie on something count.
        const TILES: usize = 14;
        let at = |i: usize| i as f32 / TILES as f32 * 2. - 1.;
        for i in 0..TILES {
            for j in 0..TILES {
                let part = [at(i), at(j), at(i + 1), at(j + 1)];
                if carried((part[0] + part[2]) * 0.5, (part[1] + part[3]) * 0.5) {
                    self.piece(batch, sign, p + lift, x, y, size, shape, strength, part);
                }
            }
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
            self.line(batch, a, b, 0.011 * size, 1.);
        }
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
            let edge = mid + side * (s * half);
            let (up, inward) = (Y * (0.16 * size), side * (-s * 0.055 * size));
            self.line(batch, near(edge - up), near(edge + up), 0.009 * size, 1.);
            for end in [edge - up, edge + up] {
                self.line(batch, near(end), near(end + inward), 0.009 * size, 1.);
            }
        }
        // And a short line across it down where the feet are.
        self.line(batch, near(axis - side * half), near(axis + side * half), 0.009 * size, 0.8);
    }
    /// Up the wall and over its edge.
    fn climb(&self, batch: &mut Batch, lip: V, face: V, clock: f32) {
        let side = V(face.2.abs(), 0., face.0.abs());
        let far = (lip - self.eye).len();
        // Far away they would be too small to read, so they grow with distance.
        let size = (far * 0.12).clamp(0.85, 2.);
        // Nothing moves when nothing is going to happen.
        let glide = if self.dead { 0.5 } else { (clock * 0.9).fract() };
        let (wing, drop) = (0.17 * size, 0.12 * size);
        for i in 0..ARROWS {
            // 0 at the bottom of the run, 1 at the edge.
            let t = (i as f32 + glide) / ARROWS as f32;
            let swell = (t * 2.6).min((1. - t) * 4.).clamp(0., 1.);
            let tip = lip + face * 0.05 + Y * ((t - 1.) * ARROWS as f32 * PITCH * size + 0.10);
            let room = 0.02 * size + 0.0045 * far;
            let (u, v) = (wing + room, drop * 0.5 + room);
            let mid = tip - Y * (drop * 0.5);
            self.quad(batch, Sign::Arrow, mid, side * u, Y * v, [u, v], [wing, drop * 0.5, 0.0085 * size, 0.], swell);
        }
        // The edge itself, where the hands would go.
        let half = 0.26 * size;
        let edge = lip + face * 0.03 + Y * 0.012;
        self.line(batch, edge - side * half, edge + side * half, 0.012 * size, 1.);
    }
    /// In midair: a line down to whatever lies below, and the mark there.
    fn plumb(&self, batch: &mut Batch, g: &Game, p: V, far: f32) {
        let floor = below(g, p);
        let drop = p.1 - floor;
        let size = (far / 6.).clamp(1., 2.2);
        for s in [-1., 1.] {
            self.line(batch, p + self.side * (s * 0.07 * size), p + self.side * (s * 0.23 * size), 0.012 * size, 1.);
        }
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

    /// The signs for a target, seen from the start of the street.
    fn drawn(g: &Game, r: &Reach) -> Vec<([f32; 3], [f32; 3], [f32; 4])> {
        let mut batch = Batch::default();
        let eye = V(0., 1.6, 19.);
        signs(&mut batch, g, r, held(r), eye, &Cover::new(g, eye, r.p));
        batch.corners().collect()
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
        assert!((1.7..2.).contains(&high(&among(vec![floor(), wall], &r))));
    }

    /// The mark lies on what carries the feet, and nothing of it hangs in the air.
    #[test]
    fn on_railings_and_at_edges_no_part_of_the_mark_hangs_in_the_air() {
        let r = target();
        // The lines are drawn on strips a little wider than themselves.
        let room = 0.08;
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
                signs(&mut batch, &g, &r, held(&r), eye, &Cover::new(&g, eye, r.p));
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

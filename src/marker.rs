//! The Glitch marker: the player's own afterimage, arriving before the player does.
//!
//! A hologram of NULL stands at the target, cut into slices that jump sideways, in
//! cyan, acid green and hot pink copies that are out of step (afterimage.rs). Around it
//! come the pieces built here: a broken light on the floor where the feet will be, bits
//! of data that fall off the body, chevrons on a ledge that can be climbed, and a line
//! down to the ground when the jump ends in midair.
//!
//! Only the substance glitches. The place itself never moves, because the player aims
//! with it. Time runs in steps, which is what makes it look digital.
use super::*;
use actor::hero::afterimage::{Arrival, Shade};

/// Chevrons on a ledge at the same time.
const CHEVRONS: usize = 4;
/// Distance between two of them.
const PITCH: f32 = 0.24;
/// Bits falling off the body at the same time.
const BITS: u32 = 44;

/// The two programs, loaded once.
pub(super) struct Marker {
    shade: Shade,
    pieces: u32,
    beat: i32,
    light: i32,
    lip: i32,
    face: i32,
    coarse: i32,
}

impl Marker {
    pub(super) unsafe fn load() -> Self {
        let common = include_str!("marker.glsl");
        let pieces = compile(include_str!("world.vert"), &include_str!("marker.frag").replacen("// SHARED_MARKER", common, 1));
        let find = |name: &[u8]| glGetUniformLocation(pieces, name.as_ptr());
        Self {
            shade: Shade::load(common),
            pieces,
            beat: find(b"beat\0"),
            light: find(b"light\0"),
            lip: find(b"lip\0"),
            face: find(b"face\0"),
            coarse: find(b"coarse\0"),
        }
    }

    /// Draw it over the finished people and rooms. `low` is the mode without a last
    /// full-screen step. Leaves blending on and no program.
    pub(super) unsafe fn draw(&self, stream: &mut geometry::Stream, legacy: bool, cast: Option<&actor::Cast>, g: &Game, r: &Reach, eye: V, calm: bool, low: bool) {
        let far = (r.p + Y - eye).len();
        let look = Look { calm, far, size: coarse(far), side: g.right() };
        let dead = g.energy < g.glitch_cost();
        // On a pipe the body holds on and faces the wall. Elsewhere it looks ahead.
        let wall = if r.ground || r.ledge.is_some() { None } else { Game::route_at(r.p) };
        let how = match r {
            _ if wall.is_some() => Arrival::Hanging,
            _ if r.low => Arrival::Crouched,
            _ if r.ground => Arrival::Landing,
            _ => Arrival::Falling,
        };
        // The shaders lose precision with large numbers.
        let clock = g.clock % 600.;
        // Bloom does the rest of the glowing, but only from a certain brightness on.
        let strength = 1. + 0.05 * far.min(20.);
        // It gathers while the arm comes up. The place can be read from the start.
        // Hands that carry something never come up, so there it is complete at once.
        let busy = g.carry.is_some() || g.grab.is_some() || g.held.is_some();
        let gather = if busy { 0. } else { 1. - g.poise.aim.clamp(0., 1.) };
        let strength = strength * (1. - 0.45 * gather * gather);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        for (program, beat, light) in [(None, self.shade.beat, self.shade.light), (Some(self.pieces), self.beat, self.light)] {
            match program {
                Some(p) => glUseProgram(p),
                None => self.shade.bind(),
            }
            glUniform3f(beat, clock, calm as u8 as f32, dead as u8 as f32);
            // The body gives way to people behind it. The light on the floor stays.
            let strength = if program.is_none() { strength * (1. - 0.4 * covered(g, eye, r.p)) } else { strength };
            glUniform3f(light, strength, low as u8 as f32, gather * gather);
        }
        // Far beyond any level: no edge to stop at.
        let (lip, face) = r.ledge.unwrap_or((Y * -9999., Y * -1.));
        glUniform3f(self.lip, lip.0, lip.1, lip.2);
        glUniform3f(self.face, face.0, face.1, face.2);
        glUniform3f(self.coarse, look.size, 0., 0.);
        let batch = &mut stream.batch;
        if r.ground {
            carpet(batch, g, r.p, 1., 1.);
        }
        if cast.is_none_or(|c| !c.has_player()) {
            stand_in(batch, &look, r, clock);
        }
        if !dead {
            crumbs(batch, &look, r, clock);
        }
        aura(batch, &look, r);
        if let Some((lip, face)) = r.ledge {
            climb(batch, &look, lip, face, clock);
        } else if !r.ground && wall.is_none() {
            plumb(batch, g, &look, r.p, clock);
        }
        stream.flush(legacy);
        if let Some(cast) = cast {
            cast.afterimage(&self.shade, how, r.p, wall.map_or(g.dir(), |out| out * -1.), g, eye, look.size, 0.015 + 0.0022 * far);
        }
        glUseProgram(0);
        glDepthMask(1);
    }

    /// The echo of the player's body at the place a Glitch left: it stands there for a
    /// second, comes apart sideways and is gone. The same body as the marker's.
    pub(super) unsafe fn echo(&self, cast: &actor::Cast, g: &Game, camera: &hall::Camera, calm: bool, low: bool) {
        let r = &g.rift;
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
        self.shade.bind();
        glUniform3f(self.shade.beat, g.clock % 600., calm as u8 as f32, 0.);
        glUniform3f(self.shade.light, (1.5 + 0.04 * far.min(20.)) * (1. - t).powf(0.7) * near, low as u8 as f32, pull * 2.4);
        let how = if r.squat { Arrival::Crouched } else { Arrival::Landing };
        let way = V(r.yaw.sin(), 0., -r.yaw.cos());
        cast.afterimage(&self.shade, how, r.from, way, g, camera.eye, coarse(far), 0.02 + 0.002 * far + 0.10 * pull);
        glUseProgram(0);
        glDepthMask(1);
        glBlendFunc(770, 771);
    }
}

/// What all pieces need to know.
struct Look {
    calm: bool,
    /// Distance from the camera.
    far: f32,
    /// How coarse the pieces are.
    size: f32,
    /// To the right as the camera sees it.
    side: V,
}

/// Pieces grow with the distance, or they would melt into a grey blur. In three steps
/// rather than smoothly, so that nothing crawls while the player walks.
fn coarse(far: f32) -> f32 {
    match far {
        f if f < 6. => 1.,
        f if f < 11. => 1.4,
        _ => 1.7,
    }
}

/// How much the body at `p` stands in front of somebody, 0 to 1. Whoever might shoot
/// must not disappear behind a decoration.
fn covered(g: &Game, eye: V, p: V) -> f32 {
    let middle = p + Y - eye;
    let far = middle.len().max(0.1);
    let ahead = middle * (1. / far);
    g.guards
        .iter()
        .filter(|b| b.up())
        .map(|b| {
            let to = b.b.p + Y - eye;
            let depth = to.dot(ahead);
            if depth < far - 0.3 || depth > 25. {
                return 0.;
            }
            // How far beside the body they appear, measured where the body stands.
            let beside = (to - ahead * depth).flat().len() * far / depth;
            let cover = ((0.95 - beside) / 0.5).clamp(0., 1.);
            // Nobody can be hidden who is behind a wall anyway.
            if cover > 0. && wall(&g.w, eye, to.unit()) < to.len() - 0.4 {
                return 0.;
            }
            cover
        })
        .fold(0., f32::max)
}

/// The time as a piece with this number sees it: it runs in 12 to 20 steps a second,
/// or smoothly when flashing is switched off. Also returns the number of the step.
fn stepped(clock: f32, key: u32, calm: bool) -> (f32, u32) {
    let rate = 12. + 8. * chance(key * 7 + 3);
    let step = (clock * if calm { 2. } else { rate }).floor();
    (if calm { clock } else { step / rate }, step as u32)
}

/// One glowing piece. `n` picks the colour, 0 to 2. The normal lies flat, which tells
/// marker.frag that this isn't the light on the floor.
fn piece(batch: &mut Batch, corners: [V; 4], n: u32, strength: f32) {
    batch.color([0x000000, 0x800000, 0xff0000][n as usize % 3], strength);
    batch.normal(0., 0., 1.);
    for q in corners {
        batch.vertex(q);
    }
}
/// An upright piece that faces the camera: middle, half width, half height.
fn chip(batch: &mut Batch, look: &Look, p: V, w: f32, h: f32, n: u32, strength: f32) {
    let (x, y) = (look.side * w, Y * h);
    piece(batch, [p - x - y, p + x - y, p + x + y, p - x + y], n, strength);
}

/// The broken light on a floor. marker.frag draws the dashes.
fn carpet(batch: &mut Batch, g: &Game, p: V, size: f32, strength: f32) {
    let (x, z) = (g.right(), g.dir().flat().unit());
    batch.color(0, strength);
    batch.normal(0., 1., 0.);
    const HALF: f32 = 0.8;
    // From afar the depth of the floor and of this get too similar.
    let q = p + Y * (0.015 + 0.0018 * (p - g.eye()).len());
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        batch.tex(a * HALF, b * HALF, 0.);
        batch.vertex(q + (x * a + z * b) * (HALF * size));
    }
    batch.tex(0., 0., 0.);
}

/// A broken glow around the body, so that it's found at once from afar. Up close the
/// body is large enough and this is gone.
fn aura(batch: &mut Batch, look: &Look, r: &Reach) {
    let strength = 0.17 * ((look.far - 5.) / 10.).clamp(0., 1.);
    if strength <= 0. {
        return;
    }
    let tall = if r.low { 0.7 } else { 1.1 };
    let middle = r.p + Y * (tall * 0.82);
    batch.color(0, strength);
    batch.normal(0., 0., -1.);
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        batch.tex(a, b, 0.);
        batch.vertex(middle + look.side * (a * 0.95) + Y * (b * tall));
    }
    batch.tex(0., 0., 0.);
}

/// Bits of data coming off the body and dropping to the floor.
fn crumbs(batch: &mut Batch, look: &Look, r: &Reach, clock: f32) {
    let tall = if r.low { 1. } else { 1.6 };
    for i in 0..if look.calm { BITS / 2 } else { BITS } {
        let (t, _) = stepped(clock, i, look.calm);
        let pace = 0.5 + 0.6 * chance(i * 5 + 1);
        let life = t * pace + chance(i * 5 + 2);
        // Each round starts somewhere else.
        let k = i * 131 + (life.floor() as u32 % 997) * 17;
        let life = life.fract();
        let y = tall * chance(k) - life * life * 1.1;
        if r.ground && y < 0.02 {
            continue;
        }
        let across = (chance(k + 1) - 0.5) * 0.75;
        let deep = (chance(k + 2) - 0.5) * 0.3;
        let p = r.p + Y * y + look.side * across + V(look.side.2, 0., -look.side.0) * deep;
        let w = (0.009 + 0.032 * chance(k + 3).powi(3)) * look.size;
        chip(batch, look, p, w, 0.009 * look.size, k % 3, 1.2 * (1. - life));
    }
}

/// Without the packed files there is no body to show, so a stack of bars has to do.
fn stand_in(batch: &mut Batch, look: &Look, r: &Reach, clock: f32) {
    let tall = if r.low { 1.1 } else { 1.75 };
    for i in 0..20u32 {
        let (_, k) = stepped(clock, i, look.calm);
        let h = (i as f32 + 0.5) / 20.;
        // Legs, shoulders, head.
        let w = if h < 0.5 { 0.13 } else if h < 0.84 { 0.22 } else { 0.09 };
        for n in 0..3 {
            let off = (chance(k * 11 + i * 3 + n) - 0.5) * 0.12;
            chip(batch, look, r.p + Y * (h * tall) + look.side * off, w, tall / 60., n, 0.3);
        }
    }
}

/// Arrows gliding up the wall and over its edge, in the same three broken colours.
fn climb(batch: &mut Batch, look: &Look, lip: V, face: V, clock: f32) {
    let side = V(face.2.abs(), 0., face.0.abs());
    // Far away they'd be too small to read, so they grow with distance.
    let size = (look.far * 0.12).clamp(0.85, 2.);
    // All arrows share the steps, so that their distances stay even.
    let glide = (if look.calm { clock } else { (clock * 18.).floor() / 18. } * 1.7).fract();
    let (wing, drop, thick) = (0.21 * size, 0.15 * size, 0.07 * size);
    for i in 0..CHEVRONS {
        // 0 at the bottom of the run, 1 at the edge.
        let t = (i as f32 + glide) / CHEVRONS as f32;
        // Light up from nothing and vanish over the edge.
        let swell = (t * 3.).min((1. - t) * 5.).clamp(0., 1.);
        let tip = lip + face * 0.05 + Y * ((t - 1.) * CHEVRONS as f32 * PITCH * size + 0.12);
        for n in 0..3u32 {
            for (s, arm) in [(-1., 0u32), (1., 1)] {
                // Each arm is cut into pieces that slip out of line on their own.
                const CUTS: u32 = 4;
                for c in 0..CUTS {
                    let key = i as u32 * 97 + n * 31 + arm * 13 + c;
                    let (_, k) = stepped(clock, key, look.calm);
                    let luck = |what: u32| chance(k * 53 + key * 7 + what);
                    if luck(0) < 0.12 {
                        continue;
                    }
                    let far_out = if luck(1) > 0.88 && !look.calm { 0.12 } else { 0.012 };
                    let slip = (n as f32 - 1.) * (0.022 + 0.0030 * look.far) + (luck(2) - 0.5) * far_out * size;
                    let at = |f: f32| tip + side * (s * wing * f + slip) - Y * (drop * f) + face * (0.004 * n as f32);
                    let (a, b) = (at(c as f32 / CUTS as f32), at((c as f32 + 0.9) / CUTS as f32));
                    let down = Y * thick;
                    // One colour leads, as in the slices of the body.
                    let (_, turn) = stepped(clock, key - n * 31 + 1000, look.calm);
                    let lead = if (turn / 3 + c + i as u32) % 3 == n { 1.1 } else { 0.22 };
                    piece(batch, [a, a - down, b - down, b], n, swell * lead);
                }
            }
        }
    }
    // The edge itself lights up where the hands would go.
    let count = 14;
    for i in 0..count {
        let (_, k) = stepped(clock, i + 500, look.calm);
        let luck = |what: u32| chance(k * 53 + i * 7 + what);
        if luck(0) < 0.2 {
            continue;
        }
        let x = ((i as f32 + 0.5) / count as f32 - 0.5) * 0.95 * size;
        let half = (0.012 + 0.03 * luck(1)) * size;
        let p = lip + face * 0.03 + side * x;
        let (u, v) = (side * half, Y * (0.010 * size));
        piece(batch, [p - u - v, p + u - v, p + u + v, p - u + v], k + i, 0.9);
    }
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

/// Pieces running down to whatever lies below a midair target.
fn plumb(batch: &mut Batch, g: &Game, look: &Look, p: V, clock: f32) {
    let me = bounds(p, HUMAN);
    // Straight below the feet, ignoring anything the body would miss.
    let floor = g
        .w
        .iter()
        .filter(|b| {
            (b.p.0 - me.p.0).abs() < b.h.0 + me.h.0
                && (b.p.2 - me.p.2).abs() < b.h.2 + me.h.2
                && b.top() <= p.1 + 0.01
        })
        .map(|b| b.top())
        .fold(p.1 - 30., f32::max);
    let drop = p.1 - floor;
    const EVERY: f32 = 0.22;
    let pieces = (drop / EVERY).ceil().min(60.) as u32;
    let glide = (if look.calm { clock } else { (clock * 16.).floor() / 16. } * 6.).fract();
    for i in 0..pieces {
        let y = (i as f32 + glide) * EVERY;
        let (_, k) = stepped(clock, i, look.calm);
        let luck = |what: u32| chance(k * 53 + i * 7 + what);
        if y > drop || luck(0) < 0.1 {
            continue;
        }
        // The line stays straight. Only a few pieces slip.
        let slip = if luck(1) > 0.86 { (luck(2) - 0.5) * 0.16 } else { 0. };
        let long = 0.05 + 0.03 * luck(3);
        chip(batch, look, p - Y * y + look.side * slip, 0.013 * look.size, long, (i + k / 3) % 3, 0.85);
    }
    // A broken line right under the feet, because there is no floor to light up.
    for i in 0..9u32 {
        let (_, k) = stepped(clock, i + 700, look.calm);
        let luck = |what: u32| chance(k * 53 + i * 7 + what);
        if luck(0) < 0.2 {
            continue;
        }
        let x = ((i as f32 + 0.5) / 9. - 0.5) * 0.8;
        chip(batch, look, p + look.side * x, 0.02 + 0.03 * luck(1), 0.009 * look.size, k + i, 0.9);
    }
    // Deep drops have no landing worth showing.
    if drop < 29. {
        carpet(batch, g, V(p.0, floor, p.2), 0.8, 0.9);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(far: f32) -> Look {
        Look { calm: false, far, size: coarse(far), side: X }
    }

    /// Whatever glitches, the marker stays around the spot it marks.
    #[test]
    fn the_marker_stays_where_it_is() {
        let p = V(3., 1., -4.);
        let r = Reach { p, ground: true, low: false, ledge: None };
        for i in 0..400 {
            let mut batch = Batch::default();
            crumbs(&mut batch, &look(9.), &r, i as f32 * 0.037);
            stand_in(&mut batch, &look(9.), &r, i as f32 * 0.037);
            for (q, _, _) in batch.corners() {
                let d = V(q[0], q[1], q[2]) - p;
                assert!(d.flat().len() < 0.6 && (-0.02..1.85).contains(&d.1), "{d:?}");
            }
        }
    }

    /// Time moves in steps, and with flashing switched off without any.
    #[test]
    fn time_is_stepped_unless_calm() {
        for key in 0..50 {
            let steps = |calm| {
                let mut all: Vec<f32> = (0..1200).map(|i| stepped(i as f32 / 1200., key, calm).0).collect();
                all.dedup();
                all.len()
            };
            assert!((12..=21).contains(&steps(false)), "{}", steps(false));
            assert_eq!(steps(true), 1200);
        }
    }

    /// A target on a pipe is recognised as one, and a spot next to it isn't.
    #[test]
    fn pipes_are_held_on_to() {
        for r in &pipes::ROUTES {
            let p = r.hang(r.foot.1 + 1.);
            assert!(Game::route_at(p).is_some());
            assert!(Game::route_at(p + r.out * 0.5).is_none());
        }
    }

    /// Only people behind the marker make it fade, not those in front or beside it.
    #[test]
    fn the_body_fades_in_front_of_people() {
        let mut g = Game::new();
        g.guards.truncate(1);
        g.w.clear();
        let eye = V(0., 1.6, 0.);
        let mut at = |p: V| {
            g.guards[0].b.p = p;
            covered(&g, eye, V(0., 0., -6.))
        };
        assert_eq!(at(V(0., 0., -9.)), 1.);
        assert_eq!(at(V(0., 0., -3.)), 0.);
        assert_eq!(at(V(4., 0., -9.)), 0.);
    }

    /// The arrows climb: seen a moment later they are higher up.
    #[test]
    fn chevrons_rise() {
        let top = |clock: f32| {
            let mut batch = Batch::default();
            climb(&mut batch, &Look { calm: true, ..look(5.) }, O, Z, clock);
            // Only the lowest arrow, which is far from the edge.
            batch.corners().map(|c| c.0[1]).fold(9., f32::min)
        };
        assert!(top(0.3) > top(0.1) + 0.05);
    }
}

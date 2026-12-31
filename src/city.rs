//! Puts the city around the platform together and draws it: towers, low roofs, bridges,
//! struts, cables, and the motorways far below.
//!
//! `outskirts.rs` decides where things are, `skyline.rs` and `rooftops.rs` give them a surface,
//! `cityglow.rs` works out the light on them, and `traffic.rs` brings the whole thing to life.
//! Everything a camera on the platform could never see is left out.
use super::skyline::{lattice, truss, work_lamp, Mason, Mirrored, Skin, Wall, BLACK, CONCRETE, DARK, PLASTER, PLATE, RUST, SHEET, STEEL};
use super::*;
use super::cityglow::{Glow, Shine};
use crate::outskirts::{self, Span, DECK_EDGE, DEPTHS};
use std::cell::RefCell;

extern "C" {
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glFrontFace(mode: u32);
    fn glBlendColor(r: f32, g: f32, b: f32, a: f32);
}

pub(super) struct City {
    program: u32,
    eye: i32,
    weather: i32,
    /// Everything that stands still in blocks, so that those out of sight can be left out.
    still: geometry::Depot,
    bounds: Vec<(V, V)>,
    /// From how far away each block is drawn. Railings and washing are left out earlier than
    /// the walls they hang on.
    reach: Vec<f32>,
    /// Which pieces are the thick shapes of cables, which only low quality draws (`wires`).
    twin: Vec<bool>,
    hidden: hidden::Hidden,
    watches: [RefCell<hidden::Watch>; 2],
    glow: Glow,
    halos: halos::Halos,
    traffic: traffic::Traffic,
}
/// Width of such a block in metres.
const BLOCK: f32 = 34.;
/// Beams and ledges are drawn from this close, small things from here, and thin ones, which would
/// not fill a dot of the screen any further away.
const SLIM: f32 = 150.;
const FINE: f32 = 72.;
const THIN: f32 = 34.;
impl City {
    /// `looks` describes the materials that hall.rs has loaded. The signs on the
    /// towers are added to `signs`.
    pub unsafe fn load(legacy: bool, looks: &[[f32; 4]; 12], signs: &mut Vec<neon::Hung>) -> Self {
        let program = compile(include_str!("city.vert"), &lit(include_str!("city.frag")));
        glUseProgram(program);
        surface::sampler(program, "wear", 1);
        surface::sampler(program, "paints", hall::PAINTS as i32);
        surface::sampler(program, "fall", cityglow::UNIT as i32);
        surface::sampler(program, "pictures", ledwall::UNIT as i32);
        halos::Halos::tell(program);
        ledwall::load();
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        glUniform4fv(find(b"looks\0"), 12, looks.as_ptr());
        let styles = skyline::styles();
        glUniform4fv(find(b"style\0"), styles.len() as i32, styles.as_ptr());
        glUseProgram(0);

        // Every place a camera can be. The one below the road, which draws the mirror in the
        // puddles, counts too.
        let solid = level().w.iter().filter(|b| b.kind != Kind::City);
        let (low, high) = solid.fold((O, O), |(a, z), b| {
            let (p, q) = (b.p - b.h, b.p + b.h);
            (V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2)), V(z.0.max(q.0), z.1.max(q.1), z.2.max(q.2)))
        });
        let more = V(6., 6., 6.);
        let mut m = Mason::new((V(low.0, low.1.min(-high.1), low.2) - more, high + more));
        still(&mut m);
        let built = m.build();
        built.map.upload();
        built.glow.tell(program);
        glUseProgram(0);
        signs.extend(built.signs);

        let mut depot = geometry::Depot::new(legacy, false);
        let (mut bounds, mut reach) = (Vec::new(), Vec::new());
        let [far_twins, near_twins] = built.twins;
        let mut twin = Vec::new();
        let all = [(built.coarse, BLOCK, f32::INFINITY), (built.slim, BLOCK, SLIM), (built.fine, 20., FINE), (built.thin, 20., THIN), (far_twins, BLOCK, SLIM), (near_twins, 20., THIN)];
        for (n, (mut batch, side, far)) in all.into_iter().enumerate() {
            // A tower that reaches into Lethe House must not show up in the rooms.
            batch.clear_out(|p| crate::homes::inside(p) && p.1 > -0.5 && p.1 < 19.7);
            for part in batch.split(side) {
                bounds.push(part.bounds());
                reach.push(far);
                twin.push(n >= 4);
                depot.add(part);
            }
        }
        depot.finish();
        let traffic = traffic::Traffic::load(legacy, &built.wet);
        built.glow.tell(traffic.program());
        glUseProgram(0);
        Self {
            program,
            eye: find(b"eye\0"),
            weather: find(b"weather\0"),
            still: depot,
            watches: std::array::from_fn(|_| RefCell::new(hidden::Watch::new(bounds.len()))),
            hidden: hidden::Hidden::load(legacy, include_str!("hall.vert"), bounds.clone()),
            bounds,
            reach,
            twin,
            halos: halos::Halos::load(&built.glow),
            glow: built.glow,
            traffic,
        }
    }
    pub fn program(&self) -> u32 {
        self.program
    }
    /// The sky has the same halos in it as the air between the towers.
    pub unsafe fn tell(&self, program: u32) {
        self.glow.tell(program);
        halos::Halos::tell(program);
    }
    /// Whatever moves out there. `plain`: LOW quality.
    pub unsafe fn life(&self, g: &Game, camera: &hall::Camera, plain: bool) {
        glUseProgram(self.traffic.program());
        glUniform3f(glGetUniformLocation(self.traffic.program(), b"quality\0".as_ptr()), !plain as u8 as f32, 0., 0.);
        self.traffic.draw(g, camera, false);
    }
    /// `who`: the player's camera, or the one below the road.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, who: hall::Eye) {
        let eye = camera.eye;
        let mirror = matches!(who, hall::Eye::Road);
        self.halos.paint(g.clock, camera, if mirror { 0.5 } else { 1. }, self.program);
        glUniform3f(self.eye, eye.0, eye.1, eye.2);
        glUniform3f(self.weather, g.clock, 0., 0.);
        let mut list: Vec<(f32, usize)> = (self.bounds.iter().enumerate())
            .map(|(i, (low, high))| ((*low + *high) * 0.5, (*high - *low).len() * 0.5, i))
            .filter(|(mid, radius, i)| !self.twin[*i] && camera.sees(*mid, *radius))
            .map(|(mid, radius, i)| (closer::looks(((mid - eye).len() - radius).max(0.)), i))
            // In a puddle nobody makes out a railing on the other side of the gap.
            .filter(|(far, i)| *far < if mirror { self.reach[*i] * 0.2 } else { self.reach[*i] })
            .collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        let list: Vec<usize> = list.into_iter().map(|(_, i)| i).collect();
        let watch = &self.watches[mirror as usize];
        // Whether there is a view at all is asked with the boxes of the large blocks. Whatever is
        // small hangs on one of them.
        let large: Vec<usize> = list.iter().copied().filter(|i| self.reach[*i] == f32::INFINITY).collect();
        self.hidden.all_or_none(&mut watch.borrow_mut(), eye, &large, || {
            glUseProgram(self.program);
            // The two sides of a tower that face away would be painted for nothing. In a puddle
            // the world stands on its head, and with it the way the corners go round.
            glFrontFace(if mirror { 0x0900 } else { 0x0901 });
            glEnable(0x0B44);
            self.still.open(geometry::Form::Full);
            self.still.draw_all(&list);
            self.still.close();
            glDisable(0x0B44);
            glFrontFace(0x0901);
        });
    }
    /// Low quality only, after `draw`: cables far away get their thick, pale shapes over
    /// them, so that they do not fall apart into dashes (farlines.rs). Nothing averages the
    /// pictures there. How pale is the same for a whole piece.
    pub unsafe fn wires(&self, g: &Game, camera: &hall::Camera) {
        let eye = camera.eye;
        let mut begun = false;
        for i in (0..self.bounds.len()).filter(|i| self.twin[*i]) {
            let (low, high) = self.bounds[i];
            let far = closer::looks(lamps::gap(eye, low, high));
            let pale = farlines::opacity(far, farlines::REACH);
            if pale <= 0.02 || far >= self.reach[i] || !camera.sees((low + high) * 0.5, (high - low).len() * 0.5) {
                continue;
            }
            if !begun {
                begun = true;
                glUseProgram(self.program);
                glUniform3f(self.eye, eye.0, eye.1, eye.2);
                glUniform3f(self.weather, g.clock, 0., 0.);
                glEnable(3042);
                glBlendFunc(0x8003, 0x8004);
                glDepthMask(0);
                self.still.open(geometry::Form::Full);
            }
            glBlendColor(0., 0., 0., pale);
            self.still.draw_all(&[i]);
        }
        if begun {
            self.still.close();
            glDepthMask(1);
            glDisable(3042);
            glBlendFunc(1, 771);
        }
    }
    /// The same as a window mirrors it. That it is in view is known already (outlook.rs).
    pub unsafe fn pale(&self, g: &Game, camera: &hall::Camera) {
        glUseProgram(self.program);
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.weather, g.clock, 0., 0.);
        let seen = |(low, high): &(V, V)| camera.sees((*low + *high) * 0.5, (*high - *low).len() * 0.5);
        let list: Vec<usize> = (0..self.bounds.len()).filter(|i| !self.twin[*i] && seen(&self.bounds[*i])).collect();
        self.still.open(geometry::Form::Full);
        self.still.draw_all(&list);
        self.still.close();
        // Of the cars only the lights.
        self.traffic.draw(g, camera, true);
    }
}

fn still(m: &mut Mason) {
    skyline::still(m);
    rooftops::yards(m);
    for s in outskirts::spans().iter().filter(|s| !s.open) {
        span(m, s);
    }
    ties(m);
    lines(m);
    columns(m);
    edge(m);
    roads(m);
    viaduct(m);
    platform(m);
}

/// The lamps and signs of the platform itself. Their light crosses the gap and falls on the
/// neighbours: where, how strong, and about how wide the thing is that shines.
fn platform(m: &mut Mason) {
    for (p, light, wide) in [
        // The market, the noodle bar, the workshops.
        (V(-13., 7., 20.), V(9., 4.4, 1.7), 6.),
        (V(14., 7., 20.), V(8., 3.4, 2.0), 6.),
        (V(26., 5., 2.), V(1.8, 6.4, 7.0), 4.),
        (V(27., 5., -14.), V(8.4, 1.8, 4.4), 4.),
        (V(-26., 4., -20.), V(4.4, 2.2, 0.9), 4.),
        (V(26., 4., -60.), V(5.4, 2.4, 1.0), 4.),
        (V(-25., 4., -44.), V(3.6, 1.9, 0.9), 4.),
        // The name of the headquarters.
        (V(19., 19., -35.6), V(1.6, 6.6, 6.2), 4.),
        (V(-19., 19., -35.6), V(1.6, 6.6, 6.2), 4.),
        (V(0., 21., -72.), V(4.6, 4.8, 5.4), 5.),
    ] {
        m.shines.push(Shine { p, light, wide, out: O, halo: 0. });
    }
    // Where the avenue ends, the districts behind it shine through the rain. They are too far
    // away to light anything here, but every tower in between stands dark against them.
    for (x, light) in [(-268., V(1., 0.47, 0.36)), (268., V(0.92, 0.58, 0.34))] {
        m.shines.push(Shine { p: V(x, -14., 14.), light: light * 0.001, wide: 62., out: O, halo: 90000. });
    }
}

/// A closed bridge: floor and roof slabs, a band of windows, girders below.
fn span(m: &mut Mason, s: &Span) {
    let (d, side) = (s.along(), s.across());
    let long = (s.b - s.a).len();
    let half = s.wide * 0.5;
    let at = |along: f32, across: f32, y: f32| s.a + d * along + side * across + Y * y;
    let slab = |m: &mut Mason, p: V, q: V, skin: Skin| m.block(p, q, skin);
    slab(m, at(0., -half, -0.5), at(long, half, 0.), Skin(CONCRETE, 0x5a5d62, 0.));
    slab(m, at(0., -half - 0.12, s.tall - 0.35), at(long, half + 0.12, s.tall), Skin(PLATE, 0x40464e, 0.9));
    // Inside it is dark, with lamps along the ceiling.
    slab(m, at(0.2, -half + 0.5, 0.), at(long, half - 0.5, s.tall - 0.4), Skin(PLATE, 0x181b20, 0.));
    let n = (long / 2.) as i32;
    let warm = if s.gate { 0xffb36b } else { 0xbfe0ea };
    for k in [-1., 1.] {
        slab(m, at(0., k * half, 0.), at(long, k * (half - 0.14), 1.05), Skin(RIBBED, 0x4e555e, 0.));
        slab(m, at(0., k * half, s.tall - 0.95), at(long, k * (half - 0.14), s.tall - 0.3), Skin(PLATE, 0x4a515a, 0.));
        for i in 0..=n {
            let u = long * i as f32 / n as f32;
            slab(m, at(u - 0.08, k * (half + 0.05), 0.), at(u + 0.08, k * (half - 0.16), s.tall - 0.3), DARK);
            // One lamp in three still works.
            if i < n && i % 3 == 0 {
                let (a, z) = (at(u + 0.3, k * (half - 0.48), s.tall - 1.10), at(u + 1.5, k * (half - 0.42), s.tall - 1.03));
                m.lamp((a + z) * 0.5, (z - a).abs(), warm, 0.9, 0., 0.);
                m.shines.push(Shine { p: at(u + 0.9, k * (half - 0.2), s.tall - 1.2), light: lamps::linear(warm) * 0.5, wide: 0.5, out: O, halo: 0. });
            }
        }
        // Girders below, as deep as a storey, resting on the tower.
        truss(m, at(0.4, k * (half - 0.3), -2.7), at(long, k * (half - 0.3), -2.7), Y * 2.1, 0.13, Skin(PLATE, 0x54463f, 0.));
    }
    for i in 0..=(long / 4.) as i32 {
        let u = 0.4 + i as f32 * 4.;
        m.rod(at(u, half - 0.3, -2.7), at(u, 0.3 - half, -2.7), 0.09, RUST);
        m.rod(at(u, half - 0.3, -2.7), at(u, 0.3 - half, -0.6), 0.07, RUST);
    }
    // Pipes and cables ride along on the roof and below the floor.
    for (across, r, skin) in [(-0.9, 0.16, RUST), (-0.5, 0.1, STEEL), (0.8, 0.22, Skin(PLATE, 0x5d5347, 0.))] {
        m.pipe(at(0.3, across, s.tall + r + 0.1), at(long, across, s.tall + r + 0.1), r, r, 16, skin);
        for i in 0..(long / 3.) as i32 {
            let u = 1.2 + i as f32 * 3.;
            m.pipe(at(u, across, s.tall + r + 0.1), at(u + 0.12, across, s.tall + r + 0.1), r * 1.25, r * 1.25, 16, DARK);
            m.block(at(u + 0.5, across - r, s.tall), at(u + 0.62, across + r, s.tall + 0.12), DARK);
        }
    }
    m.block(at(long * 0.5 - 0.16, -0.16, s.tall), at(long * 0.5 + 0.16, 0.16, s.tall + 0.06), DARK);
    m.beacon(at(long * 0.5, 0., s.tall), 0.5, 0.09, 0.3, 0.);
}

/// Lattice struts from the towers up to the rim, and the mains that come over with them.
fn ties(m: &mut Mason) {
    let [west, east, north, south] = DECK_EDGE;
    // (rim, foot at the tower). The station sticks out below the west alley, so some start
    // further down.
    for (a, z) in [
        (V(west, -1.2, 5.), V(-46., -19., 5.)),
        (V(west, -1.2, 20.), V(-46., -19., 20.)),
        (V(-38., -6.4, -11.), V(-46., -21., -11.)),
        (V(-38., -6.4, -25.), V(-46., -21., -25.)),
        (V(west, -1.2, -38.), V(-46., -19., -38.)),
        (V(west, -1.2, -56.), V(-46., -19., -56.)),
        (V(west, -1.2, -67.), V(-46., -19., -67.)),
        (V(east, -1.2, 7.), V(46., -19., 7.)),
        (V(east, -1.2, 22.), V(46., -19., 22.)),
        (V(east, -1.2, -12.), V(46., -19., -12.)),
        (V(east, -1.2, -36.), V(46., -19., -36.)),
        (V(east, -1.2, -52.), V(46., -19., -52.)),
        (V(east, -1.2, -69.), V(46., -19., -69.)),
        (V(-19., -1.2, south), V(-19., -19., 40.)),
        (V(-6., -1.2, south), V(-6., -19., 40.)),
        (V(11., -1.2, south), V(11., -19., 40.)),
        (V(27., -1.2, south), V(27., -19., 40.)),
        (V(-23., -1.2, north), V(-23., -19., -88.)),
        (V(-4., -7., -70.), V(-4., -21., -88.)),
        (V(10., -7., -70.), V(10., -21., -88.)),
        (V(21., -1.2, north), V(21., -19., -88.)),
    ] {
        let side = (z - a).flat().unit();
        let side = V(-side.2, 0., side.0) * 0.9;
        let skin = Skin(PLATE, 0x4a4441, 0.);
        truss(m, a - side, z - side, Y * -2.2, 0.24, skin);
        truss(m, a + side, z + side, Y * -2.2, 0.24, skin);
        // Foot on the wall of the tower.
        m.block(z - V(1.6, 3.6, 1.6), z + V(1.6, 1., 1.6), Skin(CONCRETE, 0x55575a, 0.6));
        // A work lamp at the rim, in a housing, that lights the first metres of the strut.
        m.block(a - Y * 0.32 - V(0.2, 0., 0.2), a - Y * 0.2 + V(0.2, 0., 0.2), DARK);
        m.lamp(a - Y * 0.35, V(0.3, 0.06, 0.3), 0xff9a3c, 1.1, 0., 0.);
        m.shines.push(Shine { p: a - Y * 0.7, light: V(1.5, 0.62, 0.13), wide: 0.5, out: O, halo: 0. });
    }
    // Mains: water, steam and data between the buildings. Where there is only a low roof on
    // the other side, they bend down onto it.
    for (a, d, long, down) in [
        (V(west, -1.9, 13.), X * -1., 17., true),
        (V(west, -1.9, -61.5), X * -1., 16., false),
        (V(east, -1.9, 14.), X, 16., true),
        (V(east, -1.9, -58.), X, 15., false),
        (V(16., -1.9, south), Z, 16., false),
        (V(-13., -1.9, south), Z, 16., false),
    ] {
        let across = V(-d.2, 0., d.0);
        for (k, (u, r, tint)) in [(-1.1, 0.42, 0x6a5040), (0., 0.3, 0x59616a), (0.8, 0.2, 0x6a5040), (1.4, 0.2, 0x4f605d)].into_iter().enumerate() {
            let p = a + across * u;
            let skin = Skin(PLATE, tint, 0.);
            let far = long + if down { k as f32 * 0.7 } else { 0. };
            m.pipe(p, p + d * far, r, r, 16, skin);
            if down {
                let e = p + d * far;
                m.pipe(e - d * (r * 1.1), e + d * (r * 1.1), r * 1.35, r * 1.35, 10, DARK);
                m.rod(e, V(e.0, -13.4, e.2), r, skin);
                m.pipe(V(e.0, -13.7, e.2), V(e.0, -13.2, e.2), r * 1.6, r * 1.3, 10, Skin(CONCRETE, 0x55575a, 0.));
            }
            for j in 0..4 {
                let q = p + d * (1. + j as f32 * 4.4);
                m.pipe(q, q + d * 0.25, r * 1.25, r * 1.25, 16, DARK);
            }
        }
        for k in 0..3 {
            let q = a + d * (2.5 + k as f32 * 5.);
            m.block(q - across.abs() * 1.9 - V(0.12, 0.62, 0.12), q + across.abs() * 1.9 + V(0.12, -0.45, 0.12), DARK);
        }
    }
}

/// Power lines overhead, from the roofs of the headquarters and from masts in the streets.
fn lines(m: &mut Mason) {
    let (west, east) = (rooftops::WEST_MAST, rooftops::EAST_MAST);
    let mut seed = 0;
    for (a, z, sag) in [
        (V(18., 24.6, -38.), V(64., 38., -30.), 4.5),
        (V(18., 24.6, -39.), V(64., 36., -36.), 5.2),
        (V(18., 14., -50.), V(46., 17., -52.), 3.),
        (V(18., 13.6, -50.5), V(46., 15., -54.), 3.8),
        (V(18., 9., -36.), V(44., 9.5, -16.), 2.6),
        (V(18., 9., -66.), V(46., 12., -70.), 2.8),
        (V(-18., 24.6, -37.), V(-46., 28., -38.), 3.5),
        (V(-18., 24.6, -58.), V(-46., 33., -52.), 4.),
        (V(-18., 13., -36.), V(-46., 11., -27.), 2.6),
        (V(-18., 12.6, -36.4), V(-46., 9.6, -28.), 3.4),
        (V(-18., 9., -66.), V(-46., 13., -66.), 2.8),
        (V(18.5, 16., 0.), east + V(-2.6, -1., 0.), 3.2),
        (V(18.5, 7.4, -7.), V(44., 9., -12.), 2.4),
        (V(-18.5, 15.6, -5.), west + V(2.6, -1., 0.), 3.2),
        (V(-20.6, 7.4, 9.4), west + V(2.2, -9., 0.), 2.8),
        (V(-10., 24.6, -70.), V(-18., 30., -88.), 2.),
        (V(12., 24.6, -70.), V(20., 27., -88.), 2.),
        // Across the low roofs to the towers behind them.
        (west + V(-2.6, -1., 0.), V(-76., 26., 32.), 4.),
        (west + V(-2.2, -5., 0.), V(-72., 24., -16.), 3.),
        (east + V(2.6, -1., 0.), V(77., 24., 40.), 4.),
        (east + V(2.2, -5., 0.), V(64., 20., -8.), 2.),
    ] {
        seed += 1;
        m.cable(a, z, sag, 0.032);
        m.cable(a - Y * 0.4, z - Y * 0.9, sag * 1.15, 0.022);
        if seed == 8 || seed == 14 {
            // Somebody hung lanterns on it: a wire cage with paper around it, and a bulb.
            for k in 1..8 {
                let t = k as f32 / 8.;
                if (seed * 5 + k) % 6 == 0 {
                    continue;
                }
                let p = a + (z - a) * t - Y * (sag * 4. * t * (1. - t) + 0.24);
                let color = if seed % 2 == 0 { 0xff6a3a } else { 0xffa24a };
                m.pipe(p + Y * 0.24, p, 0.012, 0.012, 4, BLACK);
                m.pipe(p + Y * 0.02, p - Y * 0.03, 0.07, 0.07, 8, BLACK);
                m.lantern(p - Y * 0.20, 0.13, 0.17, color, 0.62);
                m.pipe(p - Y * 0.37, p - Y * 0.41, 0.07, 0.07, 8, BLACK);
                m.shines.push(Shine { p: p - Y * 0.2, light: lamps::linear(color) * 0.5, wide: 0.3, out: O, halo: 0. });
            }
        }
    }
}

/// Columns down to the old city.
fn columns(m: &mut Mason) {
    for (x, z) in [
        (-29., 14.), (-29., -40.), (-29., -64.), (30., 14.), (30., -14.), (30., -44.), (30., -66.),
        (-14., 23.), (15., 23.), (-12., -69.), (13., -69.), (-36., -14.),
    ] {
        // Three of them end below rooms: the lobby, the station and the maintenance corridor.
        let top = if x == -36. || z == -69. || z == -40. { -7. } else { -1. };
        m.block(V(x - 1.8, DEPTHS, z - 1.8), V(x + 1.8, top, z + 1.8), Skin(CONCRETE, 0x6a6c6e, 0.));
        for y in [-14., -30., -46.] {
            m.block(V(x - 2.1, y, z - 2.1), V(x + 2.1, y + 1., z + 2.1), Skin(PLATE, 0x44474c, 0.7));
            // A lamp in a cage on every side, for whoever climbs down there.
            for (out, right) in [(X, Z * -1.), (X * -1., Z), (Z, X), (Z * -1., X * -1.)] {
                let w = Wall { from: V(x, 0., z) + out * 1.8 - right * 1.8, right, out, wide: 3.6 };
                work_lamp(m, &w, 1.8, y + 2.7, 0xff9636);
            }
        }
        // A ladder with hoops up one side.
        let w = Wall { from: V(x - 1.8, 0., z + 1.8), right: X, out: Z, wide: 3.6 };
        for u in [0.5, 0.95] {
            m.rod(w.at(u, -60., 0.2), w.at(u, top, 0.2), 0.025, RUST);
        }
    }
}

/// The edge of the deck: a steel beam below the kerb, warning lights on it.
fn edge(m: &mut Mason) {
    let [west, east, north, south] = DECK_EDGE;
    for (a, z, out) in [
        (V(west, 0., north), V(west, 0., south), X * -1.),
        (V(east, 0., north), V(east, 0., south), X),
        (V(west, 0., south), V(east, 0., south), Z),
        (V(west, 0., north), V(-18., 0., north), Z * -1.),
        (V(18., 0., north), V(east, 0., north), Z * -1.),
    ] {
        let beam = Skin(PLATE, 0x3f454d, 0.8);
        m.block(a - Y * 0.45 - out * 0.1, z - Y * 0.02 + out * 0.3, beam);
        // The station hangs below the west alley. There the lower beam and its cables would run
        // through its vaults.
        let vault = |p: V| p.0 == west && p.2 > -30.6 && p.2 < 1.;
        let parts = if vault(a.mix(z, 0.6)) { vec![(a, V(west, 0., -30.6)), (V(west, 0., 1.), z)] } else { vec![(a, z)] };
        for (a, z) in parts {
            m.block(a - Y * 1.5 - out * 0.1, z - Y * 1.2 + out * 0.3, beam);
            // Cables in a tray along the beam.
            for (d, r) in [(0.42, 0.05), (0.52, 0.035), (0.6, 0.05)] {
                m.rod(a - Y * 1.12 + out * d, z - Y * 1.12 + out * d, r, BLACK);
            }
        }
        let along = (z - a).unit();
        let n = ((z - a).len() / 6.) as i32;
        for i in 0..=n {
            let p = a + along * ((z - a).len() * i as f32 / n as f32);
            m.block(p - along.abs() * 0.12 - Y * if vault(p) { 0.45 } else { 1.5 }, p + along.abs() * 0.12 + out * 0.4, STEEL);
            if i % 2 == 0 {
                // A lamp behind thick glass in an iron ring, lighting the beam below it.
                m.block(p + out * 0.38 - Y * 0.36 - along.abs() * 0.1, p + out * 0.46 - Y * 0.14 + along.abs() * 0.1, DARK);
                m.lamp(p + out * 0.47 - Y * 0.25, V(0.1, 0.12, 0.1), 0xffa030, 0.9, 0.12, i as f32 * 0.37);
                m.shines.push(Shine { p: p + out * 0.8 - Y * 0.3, light: V(0.30, 0.11, 0.01), wide: 0.25, out: O, halo: 0. });
            }
        }
    }
}

/// Motorways between the towers, far below: mid, direction, width.
pub(super) const ROADS: [(V, V, f32); 4] = [
    (V(0., -40., 32.), X, 9.),
    (V(0., -52., -80.), X, 9.),
    (V(-39., -60., -24.), Z, 8.),
    (V(39., -46., -24.), Z, 8.),
];
fn roads(m: &mut Mason) {
    for (n, &(mid, along, wide)) in ROADS.iter().enumerate() {
        let across = V(along.2, 0., along.0);
        let (a, z) = (mid - along * 200., mid + along * 200.);
        m.block(a - across * (wide * 0.5) - Y * 1.4, z + across * (wide * 0.5), Skin(CONCRETE, 0x4a4a4c, 1.));
        for i in -4..=4 {
            let p = mid + along * (i as f32 * 46. + 11.);
            m.block(V(p.0 - 1.4, DEPTHS, p.2 - 1.4), V(p.0 + 1.4, p.1 - 1.3, p.2 + 1.4), Skin(CONCRETE, 0x55575a, 0.));
        }
        // What is left of the paint between the lanes. Any closer to the road it would flicker.
        for i in -22..22 {
            let p = mid + along * (i as f32 * 8.5) + Y * 0.06;
            m.sheet(p - across * 0.07, along * 3., across * 0.14, Y, Skin(PLASTER, 0x8d8a80, 0.6));
        }
        for s in [-1., 1.] {
            let k = across * (s * wide * 0.5);
            m.block(a + k, z + k + across * 0.3 + Y, Skin(CONCRETE, 0x5a5b5e, 0.));
            for i in -9..=9 {
                let p = mid + along * (i as f32 * 21. + s * 5.) + k;
                let inward = k.unit() * -1.;
                m.rod(p, p + Y * 6.3, 0.09, DARK);
                m.rod(p + Y * 6.2, p + Y * 6.6 + inward * 1.5, 0.06, DARK);
                let head = p + Y * 6.6 + inward * 1.6;
                m.block(head - along * 0.2 - inward * 0.45, head + along * 0.2 + inward * 0.45 + Y * 0.14, DARK);
                // Every tenth has burnt out.
                if (n as i32 * 7 + i * 3 + s as i32).rem_euclid(10) != 4 {
                    m.lamp(head - Y * 0.03, (along * 0.3 + inward * 0.75 + Y * 0.06).abs(), 0xff9a42, 2.2, 0., 0.);
                    m.shines.push(Shine { p: head - Y * 1., light: V(9., 3.7, 0.8), wide: 1.4, out: O, halo: 0. });
                    let (p, q) = (a - across * (wide * 0.5), z + across * (wide * 0.5));
                    let area = [p.0.min(q.0), p.0.max(q.0), p.2.min(q.2), p.2.max(q.2)];
                    m.wet.push(Mirrored { lamp: head, light: V(4.5, 1.9, 0.4), ground: mid.1, area });
                }
            }
        }
    }
}

/// The railway that crosses the avenue in the east, on its own columns. traffic.rs sends the
/// train over it.
pub(super) const RAILS: (f32, f32) = (81., 7.);
fn viaduct(m: &mut Mason) {
    let (x, y) = RAILS;
    let (from, to) = (-150., 150.);
    let grey = Skin(CONCRETE, 0x6a6c6e, 0.5);
    m.block(V(x - 2.6, y - 1.7, from), V(x + 2.6, y - 0.4, to), grey);
    for s in [-1., 1.] {
        m.block(V(x + s * 2.6, y - 0.6, from), V(x + s * 2.85, y + 0.5, to), grey);
        m.rod(V(x + s * 0.72, y - 0.34, from), V(x + s * 0.72, y - 0.34, to), 0.06, STEEL);
    }
    let mut z = from + 8.;
    while z < to {
        m.block(V(x - 1.1, DEPTHS, z - 1.3), V(x + 1.1, y - 2.6, z + 1.3), grey);
        m.block(V(x - 2.5, y - 2.7, z - 1.5), V(x + 2.5, y - 1.7, z + 1.5), grey);
        // Masts that hold the wire.
        m.rod(V(x + 2.4, y - 0.4, z), V(x + 2.4, y + 6.2, z), 0.12, DARK);
        m.rod(V(x + 2.4, y + 5.8, z), V(x - 0.4, y + 5.8, z), 0.07, DARK);
        m.rod(V(x + 2.4, y + 4.6, z), V(x + 0.2, y + 5.8, z), 0.05, DARK);
        m.cable(V(x, y + 5.6, z), V(x, y + 5.6, (z + 22.).min(to)), 0.5, 0.025);
        z += 22.;
    }
    for i in 0..6 {
        // Signals and work lamps.
        let z = -120. + i as f32 * 47.;
        let w = Wall { from: V(x - 2.6, 0., z), right: Z, out: X * -1., wide: 4. };
        work_lamp(m, &w, 0., y - 0.75, 0xffb060);
    }
    // Steps up to the wire where the avenue is widest: a frame with signals over the track.
    lattice(m, V(x + 4.2, y - 6., 24.), 16., 0.8, 0.5, &[]);
}

/// Sheet metal with a different name, so that everything here gets it from one place.
const RIBBED: f32 = SHEET.0;

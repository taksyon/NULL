//! Life between the towers: cars on the motorways and above them, a train, drones, a few
//! birds, warning lights that breathe, and steam.
//!
//! All of it is laid out once and never changes. traffic.vert works out from the clock where
//! everything is, so there is nothing to simulate, to save or to load, and nothing out there
//! can touch the game. It is drawn after the averaging of pictures (steady.rs), or it would
//! leave trails: solid shapes first, then their light, which only adds to what is there.
use super::city::RAILS;
use super::skyline::chance;
use super::*;

extern "C" {
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
}

/// Kinds of solid faces, and of light, see traffic.vert.
const PAINT: f32 = 0.;
const PANE: f32 = 1.;
const SHINE: f32 = 2.;
const WING: f32 = 3.;
const LAMP: f32 = 0.;
const BEAM: f32 = 1.;
const TRAIL: f32 = 2.;
const WET: f32 = 3.;
const STILL: f32 = 4.;
const PUFF: f32 = 5.;

/// Who is on a lane.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    /// On wheels.
    Road,
    /// Above the roofs.
    Sky,
    Train,
    Drone,
    Birds,
    /// The landing pad's own fittings, and the car that waits beside it. Neither moves.
    Pad,
    Lift,
    /// Somebody at a lit window across the west alley, for whoever looks through the spyglass.
    Neighbour,
}
struct Lane {
    from: V,
    way: V,
    /// Where it bends, how many metres from its beginning, and where to.
    bend: Option<(f32, V)>,
    long: f32,
    /// Metres that each one keeps to its own side and height.
    sway: f32,
    /// Metres per second, and how many of them.
    pace: f32,
    count: i32,
    who: Who,
}
const MOST: usize = 34;

fn lanes() -> Vec<Lane> {
    let mut all = Vec::new();
    let west = X * -1.;
    let north = Z * -1.;
    // Two lanes each way on every motorway. Lorries keep to the outer one.
    for (n, &(mid, along, wide)) in city::ROADS.iter().enumerate() {
        let across = V(along.2, 0., along.0);
        for (k, side) in [-0.36, -0.13, 0.13, 0.36].into_iter().enumerate() {
            let way = along * if side < 0. { 1. } else { -1. };
            let slow = k == 0 || k == 3;
            all.push(Lane {
                from: mid + across * (side * wide) - way * 200.,
                way,
                bend: None,
                long: 400.,
                sway: 0.,
                pace: if slow { 13. } else { 19. } + n as f32 * 0.7,
                count: if slow { 9 } else { 7 },
                who: Who::Road,
            });
        }
    }
    let fly = |from: V, way: V, bend, pace, count| Lane { from, way, bend, long: 460., sway: 1.6, pace, count, who: Who::Sky };
    all.extend([
        // Out of the avenue towards the deck, and away between the towers to the south.
        fly(V(262., 24., 19.), west, Some((223., Z)), 21., 5),
        fly(V(-262., 30., 12.), X, Some((223., Z)), 19., 4),
        // Up from the south, and out along the avenue.
        fly(V(39., 37., 246.), north, Some((232., X)), 22., 4),
        fly(V(-39., 21., 250.), north, Some((228., west)), 20., 4),
        // High over the deck.
        fly(V(-230., 47., 4.), X, None, 26., 4),
        fly(V(230., 58., -79.), west, None, 29., 4),
        // Along its sides, over the motorways.
        fly(V(-41., 45., -230.), Z, None, 24., 4),
        fly(V(40., 52., 230.), north, None, 27., 4),
        // Deep below it.
        fly(V(-230., -23., 31.5), X, None, 20., 5),
        fly(V(38.5, -26., -230.), Z, None, 18., 5),
        // The train comes by every minute and a half.
        Lane { from: V(RAILS.0, RAILS.1, -900.), way: Z, bend: None, long: 1980., sway: 0., pace: 22., count: 1, who: Who::Train },
    ]);
    // Drones that deliver, or watch, or both.
    let drone = |from: V, way: V, pace: f32| Lane { from, way, bend: None, long: 260., sway: 1.2, pace, count: 1, who: Who::Drone };
    all.extend([drone(V(-42., 17.5, -120.), Z, 4.2), drone(V(140., 17., 27.), west, 5.0)]);
    // Something startles the pigeons every four minutes.
    all.push(Lane { from: V(-300., 23., 34.), way: V(0.96, 0., -0.28), bend: None, long: 2700., sway: 2.2, pace: 11., count: 9, who: Who::Birds });
    // The way out. A length below zero means: it stays where it is (traffic.vert). The car hovers off the
    // south edge of the pad, its side to whoever arrives, where nobody can walk into it.
    let stays = |from: V, sway: f32, who: Who| Lane { from, way: X, bend: None, long: -1., sway, pace: 0., count: 1, who };
    all.extend([stays(EXIT, 0., Who::Pad), Lane { way: west, ..stays(HOVER, SWAY, Who::Lift) }]);
    // A length of -2: it stays, and what sways it only goes from side to side. That is a walk to and fro.
    all.push(Lane { long: -2., ..stays(NEIGHBOUR, 2.6, Who::Neighbour) });
    assert!(all.len() <= MOST, "{} lanes", all.len());
    all
}
use crate::departure::HOVER;
/// How far the waiting car drifts in the air, and its number in the shader's dice.
const SWAY: f32 = 0.6;
const LUCK: f32 = 0.5;
/// Where the waiting car is at this moment, measured from `HOVER`: the same sum as in traffic.vert, so
/// that the car garage.rs draws stays on top of the glow drawn here.
pub fn bob(clock: f32) -> V {
    V(0., SWAY * 0.10 * (clock * 0.83 + LUCK * 47.).sin(), -SWAY * 0.12 * (clock * 0.61 + LUCK * 31.).sin())
}
/// The sill of the lit window that the spyglass looks at (spyglass.rs). A metre in front of the wall:
/// the fronts of that house stand out so far, and anything closer to it is hidden.
pub const NEIGHBOUR: V = V(-44.9, 26.8, -44.95);
/// The lamp on the pad's mast, high enough to be seen over the house north of it from the tower's roof.
pub const MAST: V = V(-1.3, 6.9, -1.8);

pub(super) struct Traffic {
    program: u32,
    solid: Mesh,
    light: Mesh,
}
impl Traffic {
    /// `wet`: lamps that stand still over wet ground.
    pub unsafe fn load(legacy: bool, wet: &[skyline::Mirrored]) -> Self {
        let program = compile(include_str!("traffic.vert"), &lit(include_str!("traffic.frag")));
        glUseProgram(program);
        surface::sampler(program, "wear", 1);
        let (mut from, mut way, mut turn) = ([[0f32; 4]; MOST], [[0f32; 4]; MOST], [[0f32; 4]; MOST]);
        let lanes = lanes();
        for (i, l) in lanes.iter().enumerate() {
            from[i] = [l.from.0, l.from.1, l.from.2, l.long];
            way[i] = [l.way.0, l.way.1, l.way.2, l.sway];
            if let Some((far, to)) = l.bend {
                turn[i] = [to.0, to.1, to.2, far];
            }
        }
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        glUniform4fv(find(b"from\0"), MOST as i32, from.as_ptr());
        glUniform4fv(find(b"way\0"), MOST as i32, way.as_ptr());
        glUniform4fv(find(b"turn\0"), MOST as i32, turn.as_ptr());
        glUseProgram(0);
        let (mut solid, mut light) = (Batch::default(), Batch::default());
        for (n, lane) in lanes.iter().enumerate() {
            for i in 0..lane.count {
                let r = |k: i32| chance(n as i32 * 1013 + i * 37 + k);
                // Never in step: some follow close behind each other, then there is a gap.
                let start = lane.long * (i as f32 + 0.8 * r(0)) / lane.count as f32;
                let tag = [n as f32, start, lane.pace * (0.95 + 0.10 * r(1)), 0.02 + 0.96 * r(2)];
                let mut car = Car { solid: &mut solid, light: &mut light, tag };
                match lane.who {
                    Who::Road if r(3) > 0.86 => car.bus(r(4)),
                    Who::Road if r(3) > 0.66 => car.van(r(4)),
                    Who::Road => car.saloon(r(4), false),
                    Who::Sky if r(3) > 0.80 => {
                        car.van(r(4));
                        car.lift(r(5));
                    }
                    Who::Sky => {
                        car.saloon(r(4), true);
                        car.lift(r(5));
                    }
                    Who::Train => car.train(),
                    Who::Drone => car.drone(),
                    Who::Birds => car.bird(),
                    Who::Pad => car.pad(),
                    Who::Neighbour => car.neighbour(),
                    Who::Lift => {
                        car.tag[3] = LUCK;
                        car.waiting();
                    }
                }
            }
        }
        for w in wet {
            let [west, east, north, south] = w.area;
            light.tag([w.ground, west, east, north]);
            light.tint([w.light.0, w.light.1, w.light.2, WET]);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                light.normal(x, y, south);
                light.vertex(w.lamp);
            }
        }
        warnings(&mut light);
        steam(&mut light);
        Self {
            program,
            solid: Mesh::build(legacy, |b| *b = solid),
            light: Mesh::build(legacy, |b| *b = light),
        }
    }
    pub fn program(&self) -> u32 {
        self.program
    }
    /// `mirror`: in the puddles of the road. `calm` is for eyes that do not take flicker well.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, mirror: bool) {
        let (eye, right, up) = (camera.eye, camera.right, camera.up());
        glUseProgram(self.program);
        let find = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        glUniform3f(find(b"eye\0"), eye.0, eye.1, eye.2);
        glUniform3f(find(b"weather\0"), g.clock, 0., 0.);
        glUniform3f(find(b"right\0"), right.0, right.1, right.2);
        glUniform3f(find(b"up\0"), up.0, up.1, up.2);
        glUniform1f(find(b"air\0"), 0.);
        glDisable(3042);
        if !mirror {
            self.solid.draw();
        }
        glUniform1f(find(b"air\0"), 1.);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        self.light.draw();
        glDepthMask(1);
        glBlendFunc(770, 771);
        if mirror {
            glDisable(3042);
        }
    }
}

/// Colours that never were bright, or no longer are.
const PAINTS: [u32; 9] = [0x2a2d33, 0x8d9094, 0x1c1f24, 0x5a1c1a, 0xa8a69c, 0x23384a, 0x6a6258, 0x34402f, 0x8a6a22];

/// One vehicle on its lane. Forward is z, its middle stands on the lane.
struct Car<'a> {
    solid: &'a mut Batch,
    light: &'a mut Batch,
    tag: [f32; 4],
}
impl Car<'_> {
    fn face(&mut self, q: [V; 4], color: V, kind: f32) {
        let n = cross(q[1] - q[0], q[3] - q[0]).unit();
        self.solid.tag(self.tag);
        self.solid.tint([color.0, color.1, color.2, kind]);
        self.solid.normal(n.0, n.1, n.2);
        for p in q {
            self.solid.vertex(p);
        }
    }
    /// A body from its cross-sections, from back to front: z, half its width at the bottom and
    /// at the top, lower and upper edge.
    fn loft(&mut self, parts: &[(f32, f32, f32, f32, f32)], color: V, kind: f32) {
        let ring = |(z, w, t, y0, y1): (f32, f32, f32, f32, f32)| [V(-w, y0, z), V(w, y0, z), V(t, y1, z), V(-t, y1, z)];
        for pair in parts.windows(2) {
            let (a, b) = (ring(pair[0]), ring(pair[1]));
            for k in 0..4 {
                let j = (k + 1) % 4;
                self.face([a[k], a[j], b[j], b[k]], color, kind);
            }
        }
        let (a, b) = (ring(parts[0]), ring(parts[parts.len() - 1]));
        self.face([a[1], a[0], a[3], a[2]], color, kind);
        self.face([b[0], b[1], b[2], b[3]], color, kind);
    }
    fn block(&mut self, low: V, high: V, color: V, kind: f32) {
        let (w, m) = ((high.0 - low.0) * 0.5, (high.0 + low.0) * 0.5);
        let at = |z: f32, k: usize| {
            let (x, y) = [(-w, low.1), (w, low.1), (w, high.1), (-w, high.1)][k];
            V(m + x, y, z)
        };
        for k in 0..4 {
            let j = (k + 1) % 4;
            self.face([at(low.2, k), at(low.2, j), at(high.2, j), at(high.2, k)], color, kind);
        }
        self.face([at(low.2, 1), at(low.2, 0), at(low.2, 3), at(low.2, 2)], color, kind);
        self.face([at(high.2, 0), at(high.2, 1), at(high.2, 2), at(high.2, 3)], color, kind);
    }
    /// A point of light. `face` 1: shines ahead, -1: to the back, 0: to all sides.
    fn lamp(&mut self, p: V, r: f32, light: V, face: f32) {
        let tag = [self.tag[0], self.tag[1], self.tag[2], self.tag[3] + 1. + face];
        self.light.tag(tag);
        self.light.tint([light.0, light.1, light.2, LAMP]);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            self.light.normal(x, y, r);
            self.light.vertex(p);
        }
    }
    /// Its trail on the wet road.
    fn trail(&mut self, p: V, light: V, face: f32) {
        self.light.tag([self.tag[0], self.tag[1], self.tag[2], self.tag[3] + 1. + face]);
        self.light.tint([light.0, light.1, light.2, TRAIL]);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            self.light.normal(x, y, 0.);
            self.light.vertex(V(p.0, 0.06, p.2));
        }
    }
    /// A cone of lit rain from `p`, towards `d`.
    fn beam(&mut self, p: V, d: V, long: f32, (r0, r1): (f32, f32), light: V) {
        let u = cross(d, if d.1.abs() < 0.9 { Y } else { X }).unit();
        let v = cross(d, u);
        self.light.tag(self.tag);
        const ROUND: i32 = 10;
        const ALONG: i32 = 4;
        let ring = |i: i32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / ROUND as f32).sin_cos();
            u * c + v * s
        };
        for i in 0..ROUND {
            for k in 0..ALONG {
                for (i, k) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] {
                    let t = (k as f32 / ALONG as f32).powi(2);
                    let n = ring(i);
                    self.light.tint([light.0, light.1, light.2, BEAM + t * 0.98]);
                    self.light.normal(n.0, n.1, n.2);
                    self.light.vertex(p + d * (long * t) + n * (r0 + (r1 - r0) * t));
                }
            }
        }
    }
    /// The four lamps of a car, and what they do in the rain.
    fn lamps(&mut self, (w, front, back): (f32, f32, f32), y: f32, luck: f32) {
        let white = [V(1., 0.80, 0.55), V(1., 0.90, 0.74), V(0.74, 0.88, 1.), V(1., 0.70, 0.36)][(luck * 13.) as usize % 4];
        let road = self.tag[0] < 16.;
        // One in nine has a lamp that is broken.
        let broken = (luck * 97.).fract() < 0.11;
        for s in [-1., 1.] {
            if !(broken && s > 0.) {
                self.lamp(V(s * w * 0.76, y, front), 0.55, white * 7., 1.);
                if road {
                    self.trail(V(s * w * 0.76, y, front), white * 0.9, 1.);
                }
            }
            self.lamp(V(s * w * 0.78, y + 0.12, back), 0.34, V(2.6, 0.10, 0.05), -1.);
            if road {
                self.trail(V(s * w * 0.78, y, back), V(0.36, 0.012, 0.006), -1.);
            }
            // The strip of glass around it.
            let x = s * w * 0.72;
            self.block(V(x - 0.2, y + 0.04, back - 0.02), V(x + 0.2, y + 0.16, back), V(0.55, 0.02, 0.01), SHINE);
        }
        let tilt = if road { -0.05 } else { -0.09 };
        self.beam(V(0., y, front + 0.1), V(0., tilt, 1.).unit(), if road { 12. } else { 17. }, (w * 0.8, if road { 2.2 } else { 3.2 }), white * if road { 0.07 } else { 0.042 });
    }
    fn saloon(&mut self, luck: f32, flies: bool) {
        let paint = lamps::linear(PAINTS[(luck * 8.99) as usize]);
        self.loft(
            &[(-2.35, 0.74, 0.70, 0.46, 0.82), (-2.05, 0.90, 0.84, 0.28, 0.96), (-0.9, 0.95, 0.88, 0.22, 0.95), (1., 0.95, 0.88, 0.22, 0.86), (1.95, 0.90, 0.80, 0.26, 0.70), (2.35, 0.72, 0.64, 0.40, 0.60)],
            paint,
            PAINT,
        );
        self.loft(&[(-1.75, 0.70, 0.62, 0.90, 0.95), (-0.95, 0.82, 0.62, 0.92, 1.36), (0.15, 0.82, 0.62, 0.88, 1.38), (1.15, 0.74, 0.70, 0.82, 0.88)], V(0.012, 0.014, 0.018), PANE);
        self.lamps((0.88, 2.30, -2.34), 0.56, luck);
        if (luck * 41.).fract() > 0.74 {
            // For hire.
            let color = if luck > 0.5 { V(0.9, 0.42, 0.06) } else { V(0.12, 0.62, 0.58) };
            self.block(V(-0.28, 1.37, -0.5), V(0.28, 1.54, -0.28), color, SHINE);
        }
        if !flies {
            for (x, z) in [(-0.8, -1.45), (0.8, -1.45), (-0.8, 1.45), (0.8, 1.45)] {
                self.block(V(x - 0.12, 0.02, z - 0.32), V(x + 0.12, 0.62, z + 0.32), V(0.004, 0.004, 0.005), PAINT);
            }
        }
    }
    fn van(&mut self, luck: f32) {
        let paint = lamps::linear(PAINTS[(luck * 8.99) as usize]) * 0.8;
        self.loft(&[(-2.9, 0.98, 0.94, 0.34, 2.12), (-2.8, 1.02, 0.96, 0.28, 2.2), (1.3, 1.02, 0.96, 0.28, 2.2), (2.2, 0.98, 0.86, 0.28, 1.35), (2.75, 0.90, 0.80, 0.36, 1.05)], paint, PAINT);
        self.loft(&[(1.36, 0.90, 0.86, 1.42, 2.06), (2.10, 0.86, 0.80, 1.36, 1.40)], V(0.012, 0.014, 0.018), PANE);
        self.lamps((0.94, 2.72, -2.92), 0.66, luck);
    }
    fn bus(&mut self, luck: f32) {
        let paint = lamps::linear(PAINTS[(luck * 8.99) as usize]) * 0.7;
        self.block(V(-1.22, 0.3, -5.), V(1.22, 3.05, 5.), paint, PAINT);
        // Rows of windows with tired light in them, and a number above the driver.
        for s in [-1., 1.] {
            for k in 0..6 {
                let z = -4.6 + 1.55 * k as f32;
                let light = if luck > 0.35 { V(0.30, 0.25, 0.15) * (0.6 + 0.5 * chance((luck * 999.) as i32 + k)) } else { V(0.012, 0.012, 0.014) };
                self.block(V(s * 1.225 - 0.01, 1.45, z), V(s * 1.225 + 0.01, 2.45, z + 1.32), light, SHINE);
            }
        }
        self.block(V(-0.8, 2.55, 5.), V(0.8, 2.85, 5.02), V(0.75, 0.32, 0.05), SHINE);
        self.lamps((1.12, 5.02, -5.02), 0.72, luck);
    }
    /// What keeps the others in the air: a cold glow under the floor, and a light that tells
    /// where they are.
    fn lift(&mut self, luck: f32) {
        let glow = [V(0.10, 0.34, 0.52), V(0.30, 0.18, 0.52), V(0.50, 0.24, 0.08)][(luck * 2.99) as usize];
        for x in [-0.78, 0.78] {
            self.block(V(x - 0.03, 0.20, -1.5), V(x + 0.03, 0.24, 1.5), glow * 0.30, SHINE);
        }
        self.lamp(V(0., -0.15, -0.9), 1.5, glow * 0.12, 0.);
        self.lamp(V(0., -0.15, 0.9), 1.5, glow * 0.12, 0.);
        self.lamp(V(0., 1.5, -0.6), 0.28, if luck > 0.5 { V(1.8, 0.14, 0.08) } else { V(1.3, 1.3, 1.5) }, 0.);
    }
    /// The car beside the pad. Its body is a real one (garage.rs); here is only what shines: the cold
    /// glow that holds it up, its lamps at half power, and a little of the rain in front of it.
    fn waiting(&mut self) {
        let glow = V(0.10, 0.34, 0.52);
        for x in [-0.62, 0.62] {
            self.block(V(x - 0.035, 0.13, -1.25), V(x + 0.035, 0.17, 1.25), glow * 1.6, SHINE);
        }
        for z in [-1.1, 0., 1.1] {
            self.lamp(V(0., -0.05, z), 1.25, glow * 0.16, 0.);
        }
        let white = V(1., 0.90, 0.74);
        for s in [-1., 1.] {
            self.lamp(V(s * 0.68, 0.66, 2.16), 0.16, white * 0.8, 1.);
            self.lamp(V(s * 0.70, 0.74, -2.18), 0.16, V(1.5, 0.06, 0.03), -1.);
        }
        self.beam(V(0., 0.66, 2.3), V(0., -0.07, 1.).unit(), 9., (0.7, 1.7), white * 0.03);
    }
    /// Seven carriages. All of them have the same place on the lane, so they cannot drift apart.
    fn train(&mut self) {
        const LONG: f32 = 19.;
        self.tag[3] = 0.5;
        for c in 0..7 {
            let z = -LONG * c as f32;
            let steel = V(0.10, 0.11, 0.12);
            self.loft(&[(z - LONG + 0.5, 1.40, 1.12, 0.05, 3.3), (z - LONG + 1., 1.45, 1.16, 0., 3.4), (z - 0.5, 1.45, 1.16, 0., 3.4), (z, 1.40, if c == 0 { 0.8 } else { 1.12 }, 0.05, 3.2)], steel, PAINT);
            for s in [-1., 1.] {
                // Windows between the doors. The light in the last carriage has given up.
                for k in 0..9 {
                    let q = z - LONG + 1.5 + 1.95 * k as f32;
                    let r = |i: i32| chance(c * 997 + k * 31 + i + if s > 0. { 400 } else { 0 });
                    let power = if c == 6 { 0.03 } else { 0.40 + 0.25 * chance(c * 31) + 0.12 * r(0) };
                    // A piece of what one sees through the pane: along it, height, and colour.
                    let mut part = |(a, b): (f32, f32), (low, high): (f32, f32), out: f32, light: V| {
                        let at = |u: f32, y: f32| V(s * (1.405 - 0.0955 * (y - 1.35) + out), y, q + u);
                        let (a, b) = if s > 0. { (b, a) } else { (a, b) };
                        self.face([at(a, low), at(b, low), at(b, high), at(a, high)], light, SHINE);
                    };
                    let pale = V(0.86, 0.92, 0.78) * power;
                    if k % 3 == 2 {
                        // The door has two narrow panes.
                        for a in [0.42, 0.88] {
                            part((a, a + 0.28), (1.45, 2.25), 0., pale * 0.55);
                        }
                        continue;
                    }
                    // Seats, the far wall, the ceiling with its strip of light.
                    part((0., 1.6), (1.35, 1.62), 0., pale * 0.28);
                    part((0., 1.6), (1.62, 2.12), 0., pale * (0.62 + 0.2 * r(1)));
                    part((0., 1.6), (2.12, 2.45), 0., pale * 0.45);
                    part((0., 1.6), (2.22, 2.29), 0.004, pale * 3.4);
                    // Whoever is on the way home at this hour, sitting or on their feet.
                    for i in 0..3 {
                        if r(10 + i) > 0.55 {
                            continue;
                        }
                        let (u, feet) = (0.2 + 0.42 * i as f32 + 0.2 * r(20 + i), r(30 + i) > 0.6);
                        let top = if feet { 1.98 + 0.14 * r(40 + i) } else { 1.62 + 0.1 * r(40 + i) };
                        let dark = V(0.05, 0.05, 0.045) * power;
                        part((u - 0.085, u + 0.085), (top - 0.21, top - 0.03), 0.008, dark);
                        part((u - 0.055, u + 0.055), (top - 0.25, top), 0.009, dark);
                        part((u - 0.21, u + 0.21), (1.35, (top - 0.31).max(1.4)), 0.008, dark);
                        part((u - 0.13, u + 0.13), (1.35, (top - 0.25).max(1.42)), 0.009, dark);
                    }
                    part((0.78, 0.815), (1.35, 2.45), 0.012, V(0.02, 0.02, 0.02) * power);
                }
                self.lamp(V(s * 1.0, 3.3, z - LONG * 0.5), 0.3, V(0.5, 0.25, 0.05), 0.);
            }
            // Sparks of dirt between shoe and wire are too quick to be nice: only a glow.
            self.lamp(V(0., 1.9, z - LONG * 0.5), 5.5, V(0.045, 0.045, 0.036), 0.);
        }
        for s in [-1., 1.] {
            self.lamp(V(s * 0.9, 1.0, 0.05), 0.7, V(8., 7., 5.4), 1.);
            self.lamp(V(s * 0.9, 1.0, -LONG * 7.), 0.45, V(2.8, 0.1, 0.05), -1.);
        }
        self.beam(V(0., 1.0, 0.2), V(0., -0.02, 1.).unit(), 30., (1., 4.), V(0.11, 0.10, 0.072));
    }
    fn drone(&mut self) {
        let dark = V(0.012, 0.013, 0.015);
        self.block(V(-0.22, -0.08, -0.30), V(0.22, 0.10, 0.30), dark, PAINT);
        for (x, z) in [(-0.45, -0.4), (0.45, -0.4), (-0.45, 0.4), (0.45, 0.4)] {
            self.block(V(x - 0.18, 0.08, z - 0.18), V(x + 0.18, 0.12, z + 0.18), dark, PAINT);
            self.block(V(x.min(0.) - 0.01, 0.02, z - 0.02), V(x.max(0.) + 0.01, 0.06, z + 0.02), dark, PAINT);
        }
        // A box somebody has ordered.
        self.block(V(-0.17, -0.36, -0.2), V(0.17, -0.10, 0.2), V(0.10, 0.07, 0.04), PAINT);
        self.lamp(V(-0.5, 0.08, 0.), 0.16, V(1.5, 0.06, 0.04), 0.);
        self.lamp(V(0.5, 0.08, 0.), 0.16, V(0.05, 1.1, 0.25), 0.);
        self.lamp(V(0., -0.02, 0.32), 0.25, V(2.4, 2.4, 2.2), 1.);
        self.beam(V(0., -0.02, 0.34), V(0., -0.34, 1.).unit(), 8., (0.05, 1.3), V(0.07, 0.07, 0.065));
    }
    /// What says "landing place": a low lamp at each corner of the slab and one on a mast against the wall.
    /// All of them are steady, so LIGHTNING / SOFT needs nothing else. Across, up, east from the middle.
    fn pad(&mut self) {
        let (dark, ice) = (V(0.012, 0.013, 0.015), V(0.35, 1.25, 1.5));
        for (x, z) in [(-1.3, -1.8), (1.3, -1.8), (-1.3, 1.8), (1.3, 1.8)] {
            self.block(V(x - 0.07, 0., z - 0.07), V(x + 0.07, 0.16, z + 0.07), dark, PAINT);
            self.block(V(x - 0.05, 0.16, z - 0.05), V(x + 0.05, 0.22, z + 0.05), ice * 0.5, SHINE);
            self.lamp(V(x, 0.2, z), 0.30, ice * 0.55, 0.);
        }
        self.block(V(MAST.0 - 0.04, 0., MAST.2 - 0.04), V(MAST.0 + 0.04, MAST.1, MAST.2 + 0.04), dark, PAINT);
        self.block(V(MAST.0 - 0.09, MAST.1, MAST.2 - 0.09), V(MAST.0 + 0.09, MAST.1 + 0.2, MAST.2 + 0.09), ice * 0.6, SHINE);
        self.lamp(MAST + Y * 0.1, 0.9, ice, 0.);
    }
    /// Head and shoulders against the light of a room, cut off by the sill: somebody who cannot sleep and
    /// walks up and down behind the window. Only a dark shape, which is all one sees from across an alley.
    fn neighbour(&mut self) {
        let dark = V(0.004, 0.004, 0.005);
        self.block(V(-0.23, 0., -0.02), V(0.23, 0.40, 0.02), dark, PAINT);
        self.block(V(-0.17, 0.40, -0.02), V(0.17, 0.47, 0.02), dark, PAINT);
        self.block(V(-0.05, 0.47, -0.02), V(0.05, 0.53, 0.02), dark, PAINT);
        self.block(V(-0.095, 0.52, -0.02), V(0.095, 0.70, 0.02), dark, PAINT);
        self.block(V(-0.075, 0.70, -0.02), V(0.075, 0.75, 0.02), dark, PAINT);
    }
    fn bird(&mut self) {
        let grey = V(0.030, 0.032, 0.038);
        self.loft(&[(-0.17, 0.02, 0.02, 0., 0.02), (0.02, 0.055, 0.04, -0.04, 0.05), (0.16, 0.02, 0.02, 0., 0.04)], grey, PAINT);
        for s in [-1., 1.] {
            for (a, b) in [(0.03, 0.17), (0.17, 0.33)] {
                let sweep = |x: f32| 0.06 - 0.35 * (x - 0.17).max(0.);
                let q = [V(s * a, 0.02, sweep(a) + 0.02), V(s * b, 0.02, sweep(b) + 0.01), V(s * b, 0.02, sweep(b) - 0.09), V(s * a, 0.02, sweep(a) - 0.13)];
                let back = [q[3], q[2], q[1], q[0]];
                self.face(q, grey, WING);
                self.face(back, grey, WING);
            }
        }
    }
}

/// Red lights on whatever is tall enough to be flown into. Slow, like something that sleeps.
fn warnings(b: &mut Batch) {
    let mut put = |p: V, r: f32, light: V, beat: f32, start: f32| {
        b.tag([beat, start, r, 0.]);
        b.tint([light.0, light.1, light.2, STILL]);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            b.normal(x, y, 1.);
            b.vertex(p);
        }
    };
    for (i, (p, beat, start)) in skyline::beacons().into_iter().enumerate() {
        let r = if i < 40 { 1.1 } else { 0.9 };
        put(p, r, V(1.7, 0.10, 0.05), beat, start);
    }
    // Lamps that do not breathe have a glow all the same.
    for (p, color, strong) in rooftops::floods() {
        put(p - Y * 0.1, 2.3, lamps::linear(color) * (0.25 + 0.010 * strong), 0., 0.25);
    }
    for (top, foot) in [(rooftops::WEST_MAST, -14.), (rooftops::EAST_MAST, -14.)] {
        put(top + Y * 0.3, 0.8, V(2., 0.12, 0.06), 0.21, 0.4);
        put(V(top.0, foot + (top.1 - foot) * 0.55, top.2 + 0.7), 0.6, V(1.4, 0.09, 0.05), 0.21, 0.4);
    }
}

/// Steam from chillers, exhausts and grates.
fn steam(b: &mut Batch) {
    // Where, how large, how long a puff lives, how high it gets, how far the wind carries it,
    // light on it, how many.
    let mut plume = |p: V, size: f32, life: f32, rise: f32, wind: f32, light: V, count: i32| {
        for i in 0..count {
            b.tag([i as f32 / count as f32 + chance((p.0 * 7. + p.2 * 13.) as i32), life, rise, wind]);
            b.tint([light.0, light.1, light.2, PUFF]);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.normal(x, y, size);
                b.vertex(p);
            }
        }
    };
    for (p, size, tall) in rooftops::vents() {
        plume(p, size, 5. + size, tall, 2.4 * size, V(0.050, 0.040, 0.038), 8);
    }
    // Large ones on the roofs of a few towers, against the clouds.
    for (p, light) in skyline::chimneys() {
        plume(p, 4.6, 14., 19., 13., light, 9);
    }
    // Out of the streets, lit from below.
    for (x, z) in [(-38., 4.), (39., 12.), (-12., 32.), (37., -56.), (-37., -78.)] {
        plume(V(x, -47., z), 6.5, 19., 27., 4., V(0.075, 0.036, 0.016), 9);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where somebody on the lane is after `s` metres: the same as `path` in traffic.vert.
    fn at(l: &Lane, s: f32) -> V {
        const ROUND: f32 = 15.;
        let Some((far, b)) = l.bend else { return l.from + l.way * s };
        let d = s - (far - ROUND);
        if d <= 0. {
            return l.from + l.way * s;
        }
        let t = (d / ROUND).min(1.5708);
        l.from + l.way * (far - ROUND) + (l.way * t.sin() + b * (1. - t.cos())) * ROUND + b * (d - ROUND * 1.5708).max(0.)
    }
    #[test]
    fn the_neighbour_stands_near_the_middle_of_what_the_spyglass_shows() {
        let to = (NEIGHBOUR + Y * 0.4 - crate::spyglass::EYE).unit();
        let (yaw, pitch) = crate::spyglass::VIEW;
        let middle = V(yaw.to_radians().sin() * pitch.to_radians().cos(), pitch.to_radians().sin(), -yaw.to_radians().cos() * pitch.to_radians().cos());
        // Five times closer the picture is about a dozen degrees wide.
        assert!(to.dot(middle) > 2f32.to_radians().cos(), "{} degrees off", to.dot(middle).acos().to_degrees());
        // Each thing that waits has a lane of its own, and all of them fit into the shader's table.
        assert!(lanes().iter().filter(|l| l.long < 0.).count() == 3 && lanes().len() <= MOST);
    }
    #[test]
    fn nobody_flies_through_a_house_or_close_to_the_deck() {
        let solids: Vec<Block> = outskirts_boxes();
        for (n, l) in lanes().iter().enumerate().filter(|(_, l)| l.who != Who::Birds) {
            for i in 0..(l.long / 2.) as i32 {
                let p = at(l, i as f32 * 2.) + Y;
                let near = p.0.abs() < 31. && p.2 > -72. && p.2 < 24.;
                assert!(!near || p.1 > 40. || p.1 < -15., "lane {n} is too close to the deck at {p:?}");
                for b in &solids {
                    let r = V(1.4, 1.5, 1.4);
                    let inside = (p - b.p).abs();
                    let hit = inside.0 < b.h.0 + r.0 && inside.1 < b.h.1 + r.1 && inside.2 < b.h.2 + r.2;
                    assert!(!hit, "lane {n} runs into something at {p:?}: {:?} {:?}", b.p, b.h);
                }
            }
        }
    }
    fn outskirts_boxes() -> Vec<Block> {
        let towers = crate::outskirts::towers().into_iter().flat_map(|t| t.tiers());
        towers
            .chain(crate::outskirts::yards())
            .map(|(low, high)| Block { p: (low + high) * 0.5, h: (high - low) * 0.5, kind: Kind::City })
            .chain(crate::outskirts::spans().iter().map(crate::outskirts::Span::solid))
            .collect()
    }
}

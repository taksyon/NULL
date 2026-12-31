//! Draws everything on wheels in the streets: wet paint, glass one can look through, rust.
//!
//! motor.rs says where the vehicles stand, tools/vehicles.py where they come from. What they
//! need and other furniture does not is a mirror. Paint at night shows little colour of its
//! own and a lot of the street: neon, windows, lamps, the wet road. So for every painted car
//! the street is drawn around it once, in six small pictures from the middle of the car, like
//! the inside of a box (`Round`). car.frag then finds in that box what each spot of the paint
//! would mirror. It is drawn one side per picture when the player comes near, which nobody
//! notices, and one side is renewed now and then, so that a lamp that goes out also goes out
//! on the bonnet.
//!
//! Low quality has no such pictures. There the paint answers only to the lamps.
use super::*;
use crate::clutter::Piece;
use std::cell::Cell;

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glGenerateMipmap(k: u32);
    fn glActiveTexture(unit: u32);
    fn glDepthRange(min: f64, max: f64);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform2f(loc: i32, x: f32, y: f32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
const FBO: u32 = 0x8d40;
const CUBE: u32 = 0x8513;
/// Names of the distance picture and of the boxes behind it, and the unit car.frag reads.
const DEPTH: u32 = slots::GARAGE.name;
const FIRST: u32 = DEPTH + 1;
const UNIT: u32 = slots::GARAGE.unit;
/// Width of one side of such a box, and up to where a car gets one.
const SIDE: i32 = 256;
const NEAR: f32 = 48.;
/// One side of the closest box is drawn again every so many pictures.
const AGAIN: u32 = 20;
/// The six sides in the order of OpenGL: where they look, and what is up there.
const SIDES: [(V, V); 6] = [
    (X, V(0., -1., 0.)),
    (V(-1., 0., 0.), V(0., -1., 0.)),
    (Y, Z),
    (V(0., -1., 0.), V(0., 0., -1.)),
    (Z, V(0., -1., 0.)),
    (V(0., 0., -1.), V(0., -1., 0.)),
];

/// The street around a car, as six pictures.
struct Round {
    /// Where they were taken, and the walls they show.
    heart: V,
    low: V,
    high: V,
    /// How many sides are ready, and which one is next.
    ready: Cell<usize>,
    next: Cell<usize>,
}
/// One vehicle, with everything known about it that does not change.
struct Ride {
    item: Piece,
    p: V,
    turn: f32,
    shape: usize,
    mid: V,
    radius: f32,
    spot: Option<lamps::Spot>,
    /// Its alarm, if it has one (motor.rs).
    motor: Option<usize>,
    dye: V,
    round: Option<usize>,
    /// The car for the way out (departure.rs): in the air, engine running, nothing to bump into.
    waits: bool,
}
/// The program for one kind of surface, and where its numbers go.
struct Paint {
    program: u32,
    slots: lamps::Slots,
    at: [i32; 14],
    ready: i32,
}
impl Paint {
    unsafe fn new(solid: bool) -> Self {
        let mut fragment = lit(include_str!("car.frag"));
        if solid {
            fragment = fragment.replacen("#define GLOSSY", "#define GLOSSY\n#define SOLID", 1);
        }
        let program = compile(include_str!("car.vert"), &fragment);
        glUseProgram(program);
        surface::sampler(program, "wear", 1);
        surface::sampler(program, "bigColour", 22);
        surface::sampler(program, "bigFinish", 23);
        surface::sampler(program, "surround", UNIT as i32);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        Self { program, slots: lamps::Slots::find(program), at: NAMES.map(find), ready: find(b"ready\0") }
    }
}
/// Only how far away the solid parts are.
const BARE: &str = "#version 120
#extension GL_EXT_texture_array : require
varying vec3 uv;
uniform sampler2DArray bigColour;
void main(){
    float a=texture2DArray(bigColour,vec3(uv.xy,floor(uv.z+.5))).a;
    if(a>.35&&a<.65)discard;
    gl_FragColor=vec4(0.);
}";
pub(super) struct Garage {
    /// For everything solid, and for windows and shadows.
    solid: Paint,
    thin: Paint,
    /// For the distances, with its `place`, `stretch` and `roll`.
    bare: (u32, [i32; 3]),
    rides: Vec<Ride>,
    rounds: Vec<Round>,
    /// Boxes with wheels, for copies of the game without the models.
    plain: Option<Vec<(Piece, Mesh)>>,
    shade: Mesh,
    fb: Cell<u32>,
    pictures: Cell<u32>,
}
const NAMES: [&[u8]; 14] = [
    b"eye\0", b"place\0", b"stretch\0", b"roll\0", b"bulk\0", b"layer_\0", b"dye\0", b"blink\0", b"rain\0", b"cabinAt\0", b"cabinHalf\0", b"heart\0", b"boxLow\0", b"boxHigh\0",
];

/// The room behind the windows: its middle and half its size. Only the saloon has windows one
/// can look through, the scans carry their own darkness.
fn cabin(item: Piece) -> (V, V) {
    match item {
        Piece::Saloon => (V(-0.02, 0.80, -0.36), V(0.80, 0.50, 1.22)),
        _ => (O, O),
    }
}
/// Does it have paint or glass that is worth a picture?
fn shiny(item: Piece) -> bool {
    matches!(item, Piece::Saloon | Piece::Sedan | Piece::Minivan | Piece::Scooter | Piece::Moped)
}
/// What the paint of a wreck is mixed with: the scan of the van was taken in the sun.
fn weathered(item: Piece) -> V {
    match item {
        Piece::Minivan => V(0.42, 0.45, 0.44),
        _ => V(1., 1., 1.),
    }
}
/// How far it leans over on its stand or against the wall.
fn lean(item: Piece) -> f32 {
    match item {
        Piece::Scooter => 0.10,
        Piece::Moped => 0.12,
        Piece::Bicycle => 0.17,
        _ => 0.,
    }
}

/// How far the walls are from a spot in the street, up to a limit.
fn walls(p: V) -> (V, V) {
    let far = |d: V| {
        let hit = |h: f32| {
            let from = V(p.0, h, p.2);
            level().w.iter().filter(|b| b.kind.floor() && b.h.1 > 0.9).map(|b| b.ray(from, d)).fold(16., f32::min)
        };
        hit(2.6).max(hit(1.7)).clamp(1.6, 16.)
    };
    (V(p.0 - far(X * -1.), 0., p.2 - far(Z * -1.)), V(p.0 + far(X), 9., p.2 + far(Z)))
}

/// What the wrecks stand on, since somebody took the wheels: hollow blocks and short planks,
/// put there in a hurry.
pub(super) fn blocks(b: &mut fittings::Builder) {
    use carpenter::*;
    use fittings::{skin::*, Paint};
    let stone = |k: i32| Paint(CONCRETE, [0x5f605c, 0x54534e, 0x686660][k as usize % 3], 0.9);
    const PLANK: Paint = Paint(WOOD, 0x4a3b2b, 0.9);
    for (n, &(item, p, degrees)) in motor::WRECKS.iter().enumerate() {
        // Where the jack points are, and how high the sill is there.
        let (side, ends, high): (&[f32], [f32; 2], f32) = match item {
            Piece::Sedan => (&[-0.64, 0.64], [-1.32, 1.30], 0.33),
            Piece::Minivan => (&[-0.30, 1.18], [-1.42, 1.30], 0.36),
            _ => continue,
        };
        for (k, (&x, z)) in side.iter().flat_map(|x| ends.map(|z| (x, z))).enumerate() {
            let k = (n * 4 + k) as i32;
            let mut w = Bench::new(b, V(p.0, 0., p.2), degrees);
            let mut w = w.part(V(x, 0., z), rand(k * 7) * 24. - 12., 0.);
            // A hollow block is 39 by 19 by 19 centimetres, with two holes.
            let mut left = high;
            let mut y = 0.;
            while left > 0.06 {
                let tall = if left > 0.17 { 0.17 } else { 0.045 };
                let turn = if y > 0. { rand(k * 7 + 1) * 0.03 } else { 0. };
                if tall > 0.1 {
                    for s in [-1., 1.] {
                        w.board(V(turn, y + tall * 0.5, s * 0.080), V(0.39, tall, 0.030), 0.004, stone(k));
                    }
                    for s in [-1., 0., 1.] {
                        w.board(V(turn + s * 0.178, y + tall * 0.5, 0.), V(0.032, tall, 0.135), 0.003, stone(k));
                    }
                } else {
                    w.board(V(turn, y + tall * 0.5, 0.), V(0.44, tall, 0.17), 0.004, PLANK);
                }
                y += tall;
                left -= tall;
            }
        }
    }
}

impl Garage {
    /// Has to run after the light was baked and the furniture's pictures were loaded.
    pub unsafe fn load(legacy: bool, whole: bool) -> Self {
        let (solid, thin) = (Paint::new(true), Paint::new(false));
        let program = compile(include_str!("car.vert"), BARE);
        glUseProgram(program);
        surface::sampler(program, "bigColour", slots::LITTER.unit as i32);
        let bare = (program, [NAMES[1], NAMES[2], NAMES[3]].map(|name| glGetUniformLocation(program, name.as_ptr())));
        let mut rounds: Vec<Round> = Vec::new();
        let mut rides: Vec<Ride> = (level().things.iter())
            .filter(|t| t.item.rides())
            .map(|t| {
                let size = t.item.size();
                let mid = t.p + Y * (size.1 * 0.5);
                let motor = (0..motor::CARS.len()).find(|&i| (motor::spot(i) - t.p).flat().len() < 0.5);
                let heart = t.p.flat() + Y * 0.95;
                let round = shiny(t.item).then(|| {
                    // Neighbours share one.
                    rounds.iter().position(|r| (r.heart - heart).len() < 5.).unwrap_or_else(|| {
                        let (low, high) = walls(heart);
                        rounds.push(Round { heart, low, high, ready: Cell::new(0), next: Cell::new(0) });
                        rounds.len() - 1
                    })
                });
                let (w, l) = (size.0 * 0.5 + 0.06, size.2 * 0.5 + 0.06);
                let (s, c) = t.turn.sin_cos();
                let around = |x: f32, y: f32, z: f32| t.p + V(c * x + s * z, y, c * z - s * x);
                let points = [
                    around(0., size.1 + 0.05, 0.),
                    around(w, 0.8, 0.),
                    around(-w, 0.8, 0.),
                    around(0., 0.9, l),
                    around(0., 0.9, -l),
                    around(w, 1.0, l * 0.6),
                    around(-w, 1.0, -l * 0.6),
                ];
                Ride {
                    item: t.item,
                    p: t.p,
                    turn: t.turn,
                    shape: Piece::ALL.iter().position(|p| *p == t.item).unwrap(),
                    mid,
                    radius: size.len() * 0.5,
                    spot: lamps::Spot::measure(mid, V(w, size.1 * 0.5, l), &points),
                    motor,
                    dye: motor.map_or_else(|| weathered(t.item), motor::dye),
                    round,
                    waits: false,
                }
            })
            .collect();
        // The car that waits beside the landing pad. It is no thing of the level, so nobody collides
        // with it, and it mirrors the open sky above the roofs instead of a street.
        {
            let (item, p) = (Piece::Saloon, departure::HOVER);
            let size = item.size();
            let mid = p + Y * (size.1 * 0.5);
            let heart = p + Y * 0.95;
            rounds.push(Round { heart, low: heart - V(16., 1.3, 16.), high: heart + V(16., 9., 16.), ready: Cell::new(0), next: Cell::new(0) });
            rides.push(Ride {
                item,
                p,
                turn: departure::BONNET,
                shape: Piece::ALL.iter().position(|p| *p == item).unwrap(),
                mid,
                radius: size.len() * 0.5,
                spot: None,
                motor: None,
                dye: V(0.30, 0.36, 0.45),
                round: Some(rounds.len() - 1),
                waits: true,
            });
        }
        let plain = (!whole).then(|| {
            let all = Piece::ALL.iter().filter(|p| p.rides());
            all.map(|p| (*p, Mesh::build(legacy, |b| stand_in(b, *p)))).collect()
        });
        let shade = Mesh::build(legacy, |b| {
            b.normal(0., 1., 0.);
            b.quad(V(-0.5, 0., -0.5), Z, X);
        });
        glUseProgram(0);
        Self { solid, thin, bare, rides, rounds, plain, shade, fb: Cell::new(0), pictures: Cell::new(0) }
    }
    /// Everything that wants to know about lamps and shadows.
    pub fn programs(&self) -> [u32; 2] {
        [self.solid.program, self.thin.program]
    }

    /// The pictures a car mirrors, all of them empty at first.
    unsafe fn prepare(&self) {
        let mut fb = 0;
        glGenFramebuffers(1, &mut fb);
        self.fb.set(fb);
        glBindFramebuffer(FBO, fb);
        glBindTexture(3553, DEPTH);
        for (key, value) in [(10240, 9728), (10241, 9728), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
        glTexImage2D(3553, 0, 0x81a6, SIDE, SIDE, 0, 6402, 5126, std::ptr::null());
        glFramebufferTexture2D(FBO, 0x8d00, 3553, DEPTH, 0);
        glBindTexture(3553, 1);
        glActiveTexture(33984 + UNIT);
        for i in 0..self.rounds.len() as u32 {
            glBindTexture(CUBE, FIRST + i);
            for (key, value) in [(10240, 9729), (10241, 9987), (10242, 33071), (10243, 33071), (0x8072, 33071)] {
                glTexParameteri(CUBE, key, value);
            }
            for side in 0..6 {
                glTexImage2D(0x8515 + side, 0, 0x881a, SIDE, SIDE, 0, 6408, 5126, std::ptr::null());
            }
            glGenerateMipmap(CUBE);
        }
        glActiveTexture(33984);
        assert_eq!(glGetError(), 0, "the pictures around the cars");
    }

    /// Draw one side of what the closest car mirrors, if one is missing or due. Leaves its own
    /// target bound. Only for high quality, where colours are still light.
    pub unsafe fn look_around(&self, scene: &Scene, g: &Game, camera: &hall::Camera, stream: &mut geometry::Stream) {
        let count = self.pictures.get().wrapping_add(1);
        self.pictures.set(count);
        let away = |r: &Round| (r.heart - camera.eye).len();
        let close = self.rounds.iter().enumerate().filter(|(_, r)| away(r) < NEAR);
        let new = close.clone().filter(|(_, r)| r.ready.get() < 6).min_by(|a, b| away(a.1).total_cmp(&away(b.1)));
        let due = || close.min_by(|a, b| away(a.1).total_cmp(&away(b.1))).filter(|(_, r)| count % AGAIN == 0 && away(r) < 25.);
        let Some((i, round)) = new.or_else(due) else { return };
        if self.fb.get() == 0 {
            self.prepare();
        }
        // After a loaded game or a lift there is no time to be polite: all six at once.
        let sides = if round.ready.get() < 6 && away(round) < 16. { 6 - round.ready.get() } else { 1 };
        for _ in 0..sides {
            self.one_side(scene, g, i, round, stream);
        }
        if round.ready.get() == 6 {
            glActiveTexture(33984 + UNIT);
            glBindTexture(CUBE, FIRST + i as u32);
            glGenerateMipmap(CUBE);
            glActiveTexture(33984);
        }
    }
    unsafe fn one_side(&self, scene: &Scene, g: &Game, i: usize, round: &Round, stream: &mut geometry::Stream) {
        let side = round.next.get();
        round.next.set((side + 1) % 6);
        let (f, u) = SIDES[side];
        let r = V(f.1 * u.2 - f.2 * u.1, f.2 * u.0 - f.0 * u.2, f.0 * u.1 - f.1 * u.0);
        let e = round.heart;
        let view = hall::Camera { eye: e, forward: f, right: r, wide: 1., tall: 1. };
        glBindFramebuffer(FBO, self.fb.get());
        glFramebufferTexture2D(FBO, 0x8ce0, 0x8515 + side as u32, FIRST + i as u32, 0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "one side of the street around a car");
        glViewport(0, 0, SIDE, SIDE);
        glDepthRange(0., 1.);
        glClearColor(0.010, 0.012, 0.020, 1.);
        glClear(16640);
        glMatrixMode(5889);
        glPushMatrix();
        glLoadIdentity();
        glFrustum(-0.1, 0.1, -0.1, 0.1, 0.1, 160.);
        glMatrixMode(5888);
        glPushMatrix();
        glLoadIdentity();
        glMultMatrixf([r.0, u.0, -f.0, 0., r.1, u.1, -f.1, 0., r.2, u.2, -f.2, 0., 0., 0., 0., 1.].as_ptr());
        glTranslatef(-e.0, -e.1, -e.2);
        scene.hall.draw(g, &view, hall::Eye::Glass(0.), stream);
        scene.paving.draw(g, &scene.hall, &view, (SIDE, SIDE, false));
        props::draw(scene.props.as_ref(), g, &view);
        // The city remembers what it hid from each camera. This one borrows the road's memory.
        scene.outside.draw(g, &view, hall::Eye::Road);
        scene.neon.draw(g, e, false);
        glPopMatrix();
        glMatrixMode(5889);
        glPopMatrix();
        glMatrixMode(5888);
        glUseProgram(0);
        round.ready.set((round.ready.get() + 1).min(6));
    }

    unsafe fn shape(&self, litter: &litter::Litter, r: &Ride) {
        match &self.plain {
            Some(all) => all.iter().find(|(p, _)| *p == r.item).unwrap().1.draw(),
            None => litter.shape(r.shape).draw(),
        }
    }

    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, litter: &litter::Litter, fine: bool) {
        let mut seen: Vec<(f32, &Ride)> = (self.rides.iter())
            .map(|r| (camera.away(r.mid), r))
            .filter(|(d, r)| *d < 95. && (*d < 45. || r.radius > 1.5) && camera.eye.1 > -1. && camera.sees(r.mid, r.radius))
            .collect();
        if seen.is_empty() {
            return;
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        let three = |to: i32, v: V| glUniform3f(to, v.0, v.1, v.2);
        let put = |r: &Ride, [place, stretch, roll]: [i32; 3]| {
            // The one in the air rises and sinks with the glow beneath it (traffic.rs).
            let p = if r.waits { r.p + traffic::bob(g.clock) } else { r.p };
            glUniform4f(place, p.0, p.1, p.2, r.turn);
            three(stretch, V(1., 1., 1.));
            glUniform1f(roll, lean(r.item));
        };
        // First only how far away everything solid is. After that the light is worked out once
        // for every dot of the picture, and not for seats and floors behind the paint.
        glUseProgram(self.bare.0);
        glColorMask(0, 0, 0, 0);
        for (_, r) in &seen {
            put(r, self.bare.1);
            self.shape(litter, r);
        }
        glColorMask(1, 1, 1, 1);
        let set = |r: &Ride, paint: &Paint| {
            let [_, place, stretch, roll, _, _, dye, blink, rain, cabin_at, cabin_half, heart, low, high] = paint.at;
            let light = r.spot.as_ref().map_or_else(|| lamps::at(g, r.mid), |s| s.now(g));
            paint.slots.set(g, &light);
            put(r, [place, stretch, roll]);
            three(dye, r.dye);
            // 2: lamps and cabin light are on, somebody is waiting in it.
            glUniform1f(blink, if r.waits { 2. } else { r.motor.is_some_and(|i| g.motors[i].flash()) as u8 as f32 });
            glUniform2f(rain, 1. - light.shelter * 0.8, g.clock);
            let (mid, half) = if self.plain.is_some() { (O, O) } else { cabin(r.item) };
            three(cabin_at, mid);
            three(cabin_half, half);
            let round = r.round.map(|i| (i, &self.rounds[i])).filter(|(_, around)| fine && around.ready.get() == 6);
            glUniform1f(paint.ready, round.is_some() as u8 as f32);
            if let Some((i, around)) = round {
                three(heart, around.heart);
                three(low, around.low);
                three(high, around.high);
                glActiveTexture(33984 + UNIT);
                glBindTexture(CUBE, FIRST + i as u32);
                glActiveTexture(33984);
            }
        };
        glUseProgram(self.solid.program);
        three(self.solid.at[0], camera.eye);
        glDepthFunc(514); // exactly as far away
        glDepthMask(0);
        for (_, r) in &seen {
            set(r, &self.solid);
            self.shape(litter, r);
        }
        glDepthFunc(513);
        glEnable(3042);
        glUseProgram(self.thin.program);
        let [eye, place, stretch, roll, bulk, layer, ..] = self.thin.at;
        three(eye, camera.eye);
        // What they keep from the ground.
        glBlendFunc(770, 771);
        glUniform1f(layer, 2.);
        glUniform1f(roll, 0.);
        for (_, r) in seen.iter().filter(|(d, r)| *d < 60. && !r.waits) {
            let size = r.item.size();
            let slim = size.0 < 0.8;
            let wide = if slim { 0.34 } else if r.item == Piece::Minivan { 1.9 } else { size.0.min(1.8) };
            glUniform4f(place, r.p.0, 0.012, r.p.2, r.turn);
            glUniform4f(bulk, wide, size.1, size.2, if slim { 0.62 } else { 0.95 });
            three(stretch, V(size.0 + 0.7, 1., size.2 + 0.7));
            self.shade.draw();
        }
        // The windows, farthest first.
        if self.plain.is_none() {
            glBlendFunc(1, 771);
            glUniform1f(layer, 1.);
            for (_, r) in seen.iter().rev().filter(|(d, r)| *d < 70. && r.item == Piece::Saloon) {
                set(r, &self.thin);
                self.shape(litter, r);
            }
        }
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }
}

/// A vehicle of a few boxes.
fn stand_in(b: &mut Batch, item: Piece) {
    b.tag([0.5, 0.5, 0., 1.]);
    let size = item.size();
    if size.0 < 0.8 {
        // A frame between two wheels.
        for z in [-0.36, 0.36] {
            box_faces(b, V(0., 0.28, size.2 * z), V(0.09, 0.56, 0.56));
        }
        box_faces(b, V(0., 0.62, -size.2 * 0.14), V(0.22, 0.30, size.2 * 0.5));
        box_faces(b, V(0., 0.90, size.2 * 0.26), V(0.5, 0.06, 0.06));
        return;
    }
    let (w, h, l) = (size.0.min(1.86), size.1, size.2);
    box_faces(b, V(0., h * 0.42, 0.), V(w, h * 0.46, l));
    box_faces(b, V(0., h * 0.82, -l * 0.05), V(w * 0.80, h * 0.34, l * 0.5));
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        box_faces(b, V(x * (w * 0.5 - 0.12), 0.31, z * l * 0.30), V(0.2, 0.62, 0.62));
    }
}

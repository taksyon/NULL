//! Draws the headquarters, the streets around it and the undercity.
//!
//! Three kinds of things go through here, all with the same shader:
//! * scenery that never changes, uploaded once in chunks (fittings.rs),
//! * things that move or break: doors, lifts, grilles, devices, drones, turrets,
//!   fires. They are rebuilt every frame, which is cheap for a few hundred quads,
//! * glass and water, blended over the finished picture at the end.
use super::fittings::{self, skin, storey, Paint};
use super::lamps::{self, Light, Slots};
use super::*;
use std::{cell::RefCell, sync::OnceLock};

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage3D(
        k: u32, l: i32, f: i32, w: i32, h: i32, d: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glTexSubImage3D(
        k: u32, l: i32, x: i32, y: i32, z: i32, w: i32, h: i32, d: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glGenerateMipmap(k: u32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform1fv(loc: i32, count: i32, data: *const f32);
    fn glUniform2fv(loc: i32, count: i32, data: *const [f32; 2]);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
    fn glBlendFuncSeparate(a: u32, b: u32, c: u32, d: u32);
    fn glBlendColor(r: f32, g: f32, b: f32, a: f32);
}
const ARRAY: u32 = 0x8c1a;
pub(super) const PAINTS: u32 = slots::PAINTS.unit;
const FINISHES: u32 = PAINTS + 1;
/// Also used by the wet road, see render.rs.
pub(super) const LIGHTMAP: u32 = slots::LIGHTMAP.unit;
const HEIGHTS: u32 = slots::HEIGHTS.unit;

/// Photographed materials: file, metres per repeat, how much of the original
/// colour survives the tint, and relief strength.
const MATERIALS: [(&str, f32, f32, f32); 12] = [
    ("concrete_wall_008", 2.7, 0.5, 1.0),
    ("painted_plaster_wall", 2.4, 0.2, 0.6),
    ("marble_01", 1.5, 0.25, 0.5),
    ("dirty_carpet", 0.9, 0.15, 1.0),
    ("smoked_walnut_veneer", 1.2, 0.8, 0.7),
    ("marble_tiles", 2.0, 0.3, 0.9),
    ("long_white_tiles", 1.3, 0.4, 1.0),
    ("brick_wall_10", 1.9, 0.7, 1.0),
    ("metal_grate_rusty", 0.7, 0.2, 1.0),
    ("metal_plate_02", 2.0, 0.3, 0.8),
    ("leather_white", 0.5, 0.2, 0.9),
    ("corrugated_iron_02", 1.6, 0.4, 1.0),
];
/// How far their deepest joints lie below the surface, in metres. hall.frag moves
/// the picture accordingly, so that bricks and ribs stand out.
const DEEP: [f32; 12] = [0.012, 0., 0., 0., 0., 0.008, 0.009, 0.026, 0.022, 0.006, 0., 0.032];

/// Bricks and tiles come right after everything else that surfaces are made of.
const MASONRY: &str = concat!("// SHARED_SURFACES\n", include_str!("masonry.glsl"));

/// Position and field of view of the camera, for leaving out what it cannot see.
#[derive(Clone, Copy)]
pub(super) struct Camera {
    pub eye: V,
    pub forward: V,
    pub right: V,
    /// Tangents of half the horizontal and vertical field of view.
    pub wide: f32,
    pub tall: f32,
}
impl Camera {
    pub fn new(eye: V, yaw: f32, pitch: f32, aspect: f32, slope: f32) -> Self {
        let (s, c) = pitch.sin_cos();
        Self {
            eye,
            forward: V(yaw.sin() * c, s, -yaw.cos() * c),
            right: V(yaw.cos(), 0., yaw.sin()),
            wide: slope * aspect,
            tall: slope,
        }
    }
    /// The same camera with its head tilted to the right, in radians.
    pub fn rolled(mut self, roll: f32) -> Self {
        let (s, c) = roll.sin_cos();
        self.right = self.right * c - self.up() * s;
        self
    }
    /// The camera on the other side of the wet road, which sees the world upside down.
    pub fn below(&self) -> Self {
        let flip = |v: V| V(v.0, -v.1, v.2);
        Self { eye: flip(self.eye), forward: flip(self.forward), right: flip(self.right), ..*self }
    }
    /// How much of the picture lies below the horizon, from 0 to 1. The road is never above.
    pub fn horizon(&self) -> f32 {
        let up = self.up().1 * self.tall;
        if up < 0.05 {
            return 1.;
        }
        // With a tilted head it is higher on one side.
        let top = (self.right.1.abs() * self.wide - self.forward.1) / up;
        (top * 0.5 + 0.5).clamp(0., 1.)
    }
    /// Up in the picture.
    pub fn up(&self) -> V {
        armor::cross(self.right, self.forward)
    }
    /// Is the camera below the street, and nothing of the world above in the picture?
    pub fn buried(&self) -> bool {
        level::plans::under::buried(self.eye, |p, radius| self.sees(p, radius))
    }
    /// Could any part of this sphere be in the picture?
    pub fn sees(&self, p: V, radius: f32) -> bool {
        let to = p - self.eye;
        let depth = to.dot(self.forward);
        if depth < -radius {
            return false;
        }
        let (r, up) = (self.right, self.up());
        let inside = |axis: V, slope: f32| {
            to.dot(axis).abs() <= depth * slope + radius * (1. + slope * slope).sqrt()
        };
        inside(r, self.wide) && inside(up, self.tall)
    }
}

struct Chunk {
    bounds: (V, V),
    mid: V,
    radius: f32,
    lamps: Vec<usize>,
    /// Everything in it has a place on the lightmap.
    baked: bool,
    circuit: Circuit,
    storey: i32,
    /// Only small things (wiring.rs, scraps.rs), not worth drawing from afar.
    fine: bool,
    /// How far away it is still drawn, in metres.
    reach: f32,
    /// See-through things that are blended over the rest (prints.rs).
    over: bool,
    /// Thick shapes of thin rods, which only low quality draws (farlines.rs).
    far: bool,
}
/// Paved ground outside the original street, drawn by the wet road shader.
struct Pavement {
    mesh: Mesh,
    /// Lids and litter on it, with soft edges.
    lids: Option<Mesh>,
    mid: V,
    radius: f32,
    lamps: Vec<usize>,
}

/// The cameras that look at the scenery: the player's, the one behind the wet road,
/// and the one behind a mirror on the wall.
#[derive(Clone, Copy)]
pub(super) enum Eye {
    Player,
    Road,
    /// It stands this many metres behind the glass and sees nothing before that.
    Glass(f32),
}
impl Eye {
    fn number(self) -> usize {
        match self {
            Eye::Player => 0,
            Eye::Road => 1,
            Eye::Glass(_) => 2,
        }
    }
}

pub(super) struct Hall {
    legacy: bool,
    /// Scale, colour and brightness of the materials, also used by city.rs.
    pub looks: [[f32; 4]; 12],
    program: u32,
    slots: Slots,
    eye: i32,
    weather: i32,
    power: i32,
    place: i32,
    chunks: Vec<Chunk>,
    /// The shapes of the chunks, in the same order.
    depot: geometry::Depot,
    hidden: hidden::Hidden,
    /// Which wall hid which chunk from the player the last time (behind.rs).
    behind: behind::Behind,
    /// What was hidden the last time, for each of the three cameras.
    watches: [RefCell<hidden::Watch>; 3],
    pavement: Vec<Pavement>,
    /// The big fans of the approach, each with the lamps around it, and their
    /// blades.
    fans: Vec<(stacks::Fan, Light)>,
    /// Signs of the platform, until neon.rs takes them.
    pub signs: Vec<neon::Hung>,
    blades: Mesh,
    roll: i32,
    /// The light bar of the door that is drawn next, see lampglass.glsl.
    bar: [i32; 2],
    lean: i32,
    /// The loads on cables, in the order of `loads::RIGS`.
    gear: Vec<rigging::Gear>,
    /// The crates of freight.rs, out in the rain and below a roof: six parts, and the simple one.
    crates: [Vec<Mesh>; 2],
    /// Washing, lanterns and door cloths that move in the wind.
    hanging: Vec<(breeze::Hanging, Mesh)>,
    drone: Mesh,
    rotor: Mesh,
    turret: Mesh,
    gun: Mesh,
    /// The door of the vault (rooms/look_vault.rs).
    gate: Vec<(looks::Side, Mesh)>,
    glasses: looks::Glasses,
}

/// The circuit that feeds a place, for screens and lamps that go dark with it.
pub(super) fn circuit(p: V, shelter: f32) -> Circuit {
    if level::homes::inside(p) {
        return Circuit::Homes;
    }
    // So do the rooms of the buildings along the approach.
    if (shelter < 0.5 && p.1 < 24.) || (p.2 > -20. && p.1 > -0.5) {
        return Circuit::Street;
    }
    match storey(p.1) {
        -1 => Circuit::Station,
        0 => Circuit::Lobby,
        1 => Circuit::Offices,
        2 => Circuit::Labs,
        3 => Circuit::Archive,
        4 => Circuit::Garden,
        _ => Circuit::Penthouse,
    }
}

/// The shaders of the scenery.
pub(super) fn text() -> (String, String) {
    let fragment = lit(&include_str!("hall.frag").replace("// SHARED_SURFACES", MASONRY))
        .replace("// SHARED_ECHO", include_str!("echo.glsl"))
        .replace("// SHARED_SURFACES", include_str!("surfaces.glsl"))
        .replace("// SHARED_LAID", include_str!("laid.glsl"))
        .replace("// SHARED_PRINTS", include_str!("prints.glsl"));
    (include_str!("hall.vert").into(), fragment)
}

impl Hall {
    pub unsafe fn load(legacy: bool, imported: bool) -> Self {
        let l = level();
        let mut scenery = loading::part("building", || fittings::scenery(l));
        let mut light = loading::part("light", || bake::run(&mut scenery));
        lightmap(&light);
        let (mut chunks, mut around, mut pavement) = (Vec::new(), Vec::new(), Vec::new());
        let mut depot = geometry::Depot::new(legacy, true);
        let fans = std::mem::take(&mut scenery.fans)
            .into_iter()
            .map(|f| {
                let reach = V(1., 1., 1.) * f.r;
                let lamps = lamps::candidates(f.p - reach, f.p + reach);
                (f, Light { lamps, ..Light::default() })
            })
            .collect();
        let signs = std::mem::take(&mut scenery.signs);
        for (mut key, cell) in scenery.cells {
            let (low, high) = (cell.low, cell.high);
            let mid = (low + high) * 0.5;
            let radius = (high - low).len() * 0.5;
            let lamps = light.lamps.remove(&key).unwrap_or_default();
            let (bounds, baked) = (cell.batch.bounds(), !cell.batch.unbaked());
            if key.1 == fittings::STREET {
                let mut ground = cell.batch;
                let lids = ground.cut_off(paving::lids(&ground));
                let lids = (lids.count() > 0).then(|| Mesh::build(legacy, |b| *b = lids));
                pavement.push(Pavement { mesh: Mesh::build(legacy, |b| *b = ground), lids, mid, radius, lamps });
                continue;
            }
            let far = key.1 >= fittings::FAR - 1;
            let over = key.1 >= prints::OVER - 1 && !far;
            let (storey, reach) = fittings::reach(key.1);
            key.1 = storey;
            let shelter = 1. - l.zones.iter().find(|z| z.holds(mid)).map_or(1., |z| z.open);
            let floor = if key.1 < 0 { UNDER } else { FLOOR[key.1 as usize] };
            let circuit = circuit(V(mid.0, floor + 1., mid.2), shelter);
            around.push(bounds);
            // Small things are not drawn from afar anyway.
            if reach < 1e9 || over {
                depot.add(cell.batch);
            } else {
                depot.add_large(cell.batch, cell.patches);
            }
            chunks.push(Chunk { bounds, mid, radius, lamps, baked, circuit, storey: key.1, fine: reach < 1e9, reach, over, far });
        }
        loading::part("shapes", || depot.finish());
        // The driver has had all this time for the shaders.
        let (vertex, fragment) = text();
        let program = compile(&vertex, &fragment);
        glUseProgram(program);
        surface::sampler(program, "wear", 1);
        surface::sampler(program, "paints", PAINTS as i32);
        surface::sampler(program, "finishes", FINISHES as i32);
        surface::sampler(program, "lightmap", LIGHTMAP as i32);
        surface::sampler(program, "heights", HEIGHTS as i32);
        for (name, unit) in [("skins", skins::SKINS), ("bumps", skins::BUMPS), ("soils", skins::SOILS)] {
            surface::sampler(program, name, unit as i32);
        }
        echo::Echo::sampler(program);
        prints::load(program, imported);
        let looks = materials(imported);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let coats = loading::part("materials", || skins::load(imported));
        glUniform2fv(find(b"coats\0"), coats.len() as i32, coats.as_ptr());
        glUniform4fv(find(b"looks\0"), 12, looks.as_ptr());
        let deep = if heights(imported) { DEEP } else { [0.; 12] };
        glUniform1fv(find(b"deep\0"), 12, deep.as_ptr());
        let slots = Slots::find(program);
        Self {
            glasses: looks::Glasses::load(legacy, scenery.clear),
            depot,
            signs,
            legacy,
            looks,
            slots,
            eye: find(b"eye\0"),
            weather: find(b"weather\0"),
            power: find(b"power\0"),
            place: find(b"place\0"),
            program,
            watches: std::array::from_fn(|_| RefCell::new(hidden::Watch::new(chunks.len()))),
            behind: behind::Behind::default(),
            hidden: hidden::Hidden::load(legacy, include_str!("hall.vert"), around),
            chunks,
            pavement,
            fans,
            blades: Mesh::build(legacy, stacks::rotor),
            roll: find(b"roll\0"),
            bar: [find(b"doorBar\0"), find(b"doorLight\0")],
            lean: find(b"lean\0"),
            gear: rigging::gear(legacy),
            crates: [0., 1.].map(|shade| {
                let near = |k: usize| Mesh::build(legacy, |b| freight::part(b, shade, true, k));
                (0..6).map(near).chain([Mesh::build(legacy, |b| freight::far(b, shade))]).collect()
            }),
            hanging: eastfront::hanging(l)
                .into_iter()
                .map(|mut h| {
                    let batch = std::mem::take(&mut h.batch);
                    (h, Mesh::build(legacy, |b| *b = batch))
                })
                .collect(),
            drone: Mesh::build(legacy, drone),
            rotor: Mesh::build(legacy, rotor),
            turret: Mesh::build(legacy, turret),
            gun: Mesh::build(legacy, gun),
            gate: looks::gate().into_iter().map(|(side, batch)| (side, Mesh::build(legacy, |b| *b = batch))).collect(),
        }
    }

    pub fn program(&self) -> u32 {
        self.program
    }

    /// Depth only, for the sun's shadow map.
    pub unsafe fn casters(&self, focus: V) {
        // Nothing below the street can shade it.
        let near = |c: &Chunk| c.storey >= 0 && !c.fine && (c.mid - focus).flat().len() < 52. + c.radius;
        let list: Vec<usize> = (0..self.chunks.len()).filter(|i| near(&self.chunks[*i])).collect();
        self.depot.look(focus, 0.);
        self.depot.open(geometry::Form::Bare);
        self.depot.draw_all(&list);
        self.depot.close();
    }

    /// Mirror image for the wet road, drawn with `program`. Any simple shader will do.
    /// `camera` is the one below the road.
    pub unsafe fn mirrored(&self, camera: &Camera, program: u32) {
        let list = self.sorted(camera, |c| (0..3).contains(&c.storey) && !c.fine);
        self.depot.look(camera.eye, 0.);
        self.hidden.sift(&mut self.watches[Eye::Road.number()].borrow_mut(), camera, 0., &list, program, geometry::Form::Plain, &self.depot);
    }
    /// Numbers of all chunks in the picture that fit, nearest first.
    fn sorted(&self, camera: &Camera, fits: impl Fn(&Chunk) -> bool) -> Vec<usize> {
        let mut seen: Vec<(f32, usize)> = (self.chunks.iter().enumerate())
            .filter(|(_, c)| camera.sees(c.mid, c.radius) && fits(c))
            .map(|(i, c)| ((c.mid - camera.eye).len() - c.radius, i))
            .collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.into_iter().map(|(_, i)| i).collect()
    }

    /// Could any part of the wet road be in the picture?
    pub fn road_in_view(&self, camera: &Camera) -> bool {
        self.pavement.iter().any(|c| camera.sees(c.mid, c.radius))
    }
    /// The new streets, with the program and textures of the original road.
    pub unsafe fn streets(&self, g: &Game, camera: &Camera, road: &Slots) {
        // Where a floor of the hall lies in the same plane, the street wins.
        glDepthFunc(515);
        let light = |c: &Pavement| road.set(g, &Light { lamps: c.lamps.clone(), mid: c.mid, wide: c.radius, ..Light::default() });
        for c in self.pavement.iter().filter(|c| camera.sees(c.mid, c.radius)) {
            light(c);
            c.mesh.draw();
        }
        // Lids and litter only cover the ground, so the picture stays as solid as it was.
        glEnable(3042);
        glBlendFuncSeparate(770, 771, 0, 1);
        glDepthMask(0);
        for c in self.pavement.iter().filter(|c| camera.sees(c.mid, c.radius)) {
            if let Some(lids) = &c.lids {
                light(c);
                lids.draw();
            }
        }
        glDepthMask(1);
        glDisable(3042);
        glDepthFunc(513);
        road.set(g, &Light::default());
    }

    /// Light for the next object drawn with the hall program.
    unsafe fn begin(&self, g: &Game, light: &Light, circuit: Circuit) {
        self.slots.set(g, light);
        glUniform3f(self.power, g.live(circuit) as u8 as f32, 0., 0.);
    }
    unsafe fn begin_at(&self, g: &Game, p: V) {
        let light = lamps::at(g, p);
        let c = circuit(p, light.shelter);
        self.begin(g, &light, c);
    }

    /// One chunk, with its light. Chunks in a row that need the very same light wait in `row`
    /// and go to the card in one call: that is every chunk without a lamp, and there are many.
    /// `None` sends what waits.
    unsafe fn chunk(&self, g: &Game, i: Option<usize>, row: &mut (Vec<usize>, f32)) {
        let Some(i) = i else {
            if !row.0.is_empty() {
                self.depot.draw_all(&row.0);
            }
            return row.0.clear();
        };
        let c = &self.chunks[i];
        let mut light = Light { glow: lamps::glow(g, c.mid, &c.lamps), mid: c.mid, wide: c.radius, block: Some(c.bounds), ..Light::default() };
        let power = g.live(c.circuit) as u8 as f32;
        let (depot, mut waiting) = (&self.depot, std::mem::take(&mut row.0));
        // Whatever waits has to be drawn before the light changes.
        let mut first = || {
            if !waiting.is_empty() {
                depot.draw_all(&waiting);
                waiting.clear();
            }
        };
        if power != row.1 {
            first();
        }
        if c.baked {
            self.slots.set_baked(g, &light, &c.lamps, &mut first);
        } else {
            light.lamps = c.lamps.clone();
            self.slots.set_after(g, &light, &mut first);
        }
        if power != row.1 || waiting.is_empty() {
            glUniform3f(self.power, power, 0., 0.);
        }
        waiting.push(i);
        *row = (waiting, power);
    }
    /// Is this chunk out of sight for `who`, as far as is known? The answer is a picture or two
    /// old, so it is only good enough for things that nobody misses for so long.
    pub fn hides(&self, who: Eye, chunk: usize) -> bool {
        self.watches[who.number()].borrow().hides(chunk)
    }
    /// The boxes around all chunks, in their order. None for those with small things in them.
    pub fn boxes(&self) -> Vec<Option<(V, V)>> {
        self.chunks.iter().map(|c| (!c.fine).then_some(c.bounds)).collect()
    }
    /// The rooms as a window mirrors them (mirrored.rs): only the chunks in `seen`, which
    /// were found with rays, and what moves there up to `far` metres away.
    pub unsafe fn pale(&self, g: &Game, camera: &Camera, seen: &[usize], far: f32, stream: &mut geometry::Stream) {
        let away = |i: &usize| (self.chunks[*i].mid - camera.eye).len() - self.chunks[*i].radius;
        let mut list: Vec<usize> = seen.iter().copied().filter(|i| camera.sees(self.chunks[*i].mid, self.chunks[*i].radius)).collect();
        list.sort_by(|a, b| away(a).total_cmp(&away(b)));
        glUseProgram(self.program);
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.weather, g.clock, 0., 0.);
        glUniform4f(self.place, 0., 0., 0., 0.);
        self.depot.look(camera.eye, 0.);
        self.depot.open(geometry::Form::Full);
        let mut row = (Vec::new(), 0.);
        for i in list {
            self.chunk(g, Some(i), &mut row);
        }
        self.chunk(g, None, &mut row);
        self.depot.close();
        self.moving(g, camera, far, stream);
        self.machines(g, camera);
        glTexCoord3f(0., 0., 0.);
        glUseProgram(0);
    }

    /// Everything solid. `who` is looking: what was hidden is remembered for each.
    pub unsafe fn draw(&self, g: &Game, camera: &Camera, who: Eye, stream: &mut geometry::Stream) {
        // Nearest first, so that as much as possible is hidden behind what is there.
        let below = camera.eye.1 < -1.;
        let mut list = self.sorted(camera, |c| {
            let far = camera.away(c.mid);
            // The ground hides one world from the other, except near stairs.
            let (low, high) = c.bounds;
            !c.over && !c.far && far < c.reach + c.radius && ((c.storey < 0) == below || (c.mid - camera.eye).len() < 22.)
                && !storeys::hides(camera.eye, (low + high) * 0.5, (high - low) * 0.5)
        });
        // Rooms behind a blank wall need no question at all (behind.rs). Only what the card
        // has called hidden before is tried, and a mirror cuts its own wall open.
        if let Eye::Player = who {
            let watch = self.watches[who.number()].borrow();
            self.behind.sift(camera.eye, &mut list, |i| self.chunks[i].bounds, |i| watch.hides(i));
        }
        meter::mark("walls, distance");
        self.depot.look(camera.eye, camera.wide);
        let cut = if let Eye::Glass(away) = who { away } else { 0. };
        let sorted = self.hidden.lay(&mut self.watches[who.number()].borrow_mut(), camera, cut, &list, &self.depot);
        meter::mark("walls");
        glUseProgram(self.program);
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.weather, g.clock, lamps::calm() as u8 as f32, 0.);
        glUniform4f(self.place, 0., 0., 0., 0.);
        prints::pace(self.program);
        self.depot.open(geometry::Form::Full);
        let mut row = (Vec::new(), 0.);
        sorted.paint(|i| self.chunk(g, i, &mut row));
        self.depot.close();
        self.hidden.done();
        meter::mark("walls, moving");
        self.moving(g, camera, 60., stream);
        self.loads(g, camera);
        self.crates(g, camera);
        self.hanging(g, camera);
        self.fans(g, camera);
        self.machines(g, camera);
        glTexCoord3f(0., 0., 0.);
        glUseProgram(0);
    }

    /// Doors, lifts, grilles, devices and flames, up to `far` metres away.
    unsafe fn moving(&self, g: &Game, camera: &Camera, far: f32, stream: &mut geometry::Stream) {
        let near = |p: V, r: f32| camera.away(p) < far && camera.sees(p, r);
        for d in &g.doors {
            let b = g.w[d.block];
            if b.kind == Kind::Vault && near(b.p, b.h.len()) {
                let sunk = b.p - d.shut.p;
                self.begin_at(g, V(0., 22.3, if camera.eye.2 > b.p.2 { -19.3 } else { -22.2 }));
                glUniform4f(self.place, sunk.0, sunk.1, sunk.2, 0.);
                for (side, mesh) in &self.gate {
                    if side.shows(camera.eye - b.p) {
                        mesh.draw();
                    }
                }
                glUniform4f(self.place, 0., 0., 0., 0.);
            } else if near(b.p, b.h.len()) {
                // Some doors are models (rooms/doorways.rs), then only their lamps are left to draw.
                if !looks::doorways::lamps(&mut stream.batch, g, d, camera.eye) {
                    door(&mut stream.batch, g, d, b);
                }
                // Measure the light in front of the door, on the visible side.
                let n = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
                let side = (camera.eye - d.shut.p).dot(n).signum();
                self.begin_at(g, d.shut.p + n * (side * 0.45) + V(0., 0.3, 0.));
                // A little in front of the leaf, whichever side of it is seen.
                let (at, half, c) = bar(g, d, b);
                let at = at + n * ((camera.eye - b.p).dot(n).signum() * 0.046);
                glUniform4f(self.bar[0], at.0, at.1, at.2, if n == Z { half } else { -half });
                glUniform3f(self.bar[1], c.0, c.1, c.2);
                stream.flush(self.legacy);
            }
        }
        glUniform4f(self.bar[0], 0., 0., 0., 0.);
        for l in &g.lifts {
            let b = g.w[l.block];
            if near(b.p, 4.) {
                // Gondolas hang from a beam above their last stop.
                let hook = l.auto.then(|| l.stops.last().unwrap() + 2.7);
                lift(&mut stream.batch, b, hook);
                self.begin_at(g, b.p + Y * 1.4);
                stream.flush(self.legacy);
            }
        }
        if near(piano::HEART, 1.2) && looks::grand::action(&mut stream.batch, g, camera.eye) {
            self.begin_at(g, looks::grand::LAP);
            stream.flush(self.legacy);
        }
        if near(cabinet::GLASS, 1.) && looks::tube::show(&mut stream.batch, g, camera.eye) {
            self.begin_at(g, cabinet::GLASS - Z * 0.3);
            stream.flush(self.legacy);
        }
        // The rest is too small for the mirror picture in a window, which does not look far.
        if far < 30. {
            return;
        }
        for i in 0..g.radios.len() {
            if near(radio::heart(i), 0.5) && looks::dial::show(&mut stream.batch, g, i, camera.eye) {
                self.begin_at(g, radio::heart(i));
                stream.flush(self.legacy);
            }
        }
        for b in g.w.iter().filter(|b| b.kind == Kind::Vent) {
            if near(b.p, 1.) {
                vent(&mut stream.batch, *b);
                let n = if b.h.0 > b.h.2 { Z } else { X };
                let side = (camera.eye - b.p).dot(n).signum();
                self.begin_at(g, b.p + n * (side * 0.4));
                stream.flush(self.legacy);
            }
        }
        for d in &level().devices {
            if near(d.p, 0.6) {
                device(&mut stream.batch, g, d);
                self.begin_at(g, d.p);
                stream.flush(self.legacy);
            }
        }
    }

    /// What hangs on cables, and what is left of it (loads.rs, rigging.rs).
    unsafe fn loads(&self, g: &Game, camera: &Camera) {
        use crate::loads::{Hold, RIGS};
        let near = |p: V, r: f32| camera.away(p) < 75. && camera.sees(p, r);
        for ((rig, gear), s) in RIGS.iter().zip(&self.gear).zip(&g.slings) {
            let dangles = s.hold == Hold::Hangs;
            // The rope as it hangs now. The load tilts only half as far, so that whoever
            // stands on it does not stand in the air.
            let top = if dangles { g.w[s.block].p + Y * rig.half.1 } else { rig.hook - Y * rig.long };
            let along = (top - rig.hook).unit();
            let half = (along - Y).unit();
            let put = |p: V, lean: V, mesh: &Mesh| {
                glUniform4f(self.place, p.0, p.1, p.2, 0.);
                glUniform3f(self.lean, lean.0, lean.1, lean.2);
                mesh.draw();
            };
            let mid = (top + rig.hook) * 0.5;
            if near(mid, rig.long * 0.5 + 0.5) {
                self.begin_at(g, if rig.long > 6. { mid } else { top });
                put(rig.hook, along, if dangles || !s.cut { &gear.rope } else { &gear.stub });
                if let Some(m) = gear.magnet.as_ref().filter(|_| dangles || !s.cut) {
                    put(top, half, m);
                }
            }
            match s.hold {
                Hold::Hangs | Hold::Falls => {
                    let p = g.w[s.block].p;
                    if near(p, rig.half.len() + 0.6) {
                        self.begin_at(g, p);
                        if !dangles && rig.what == crate::loads::Load::Chandelier {
                            glUniform3f(self.power, 0., 0., 0.);
                        }
                        // On its way down it goes on turning the way it was swinging.
                        let lean = if dangles { half } else { (s.v.flat() * 0.05 + s.off * 0.04 - Y).unit() };
                        put(p + Y * rig.half.1, lean, &gear.body);
                    }
                }
                Hold::Down => {
                    if near(s.wreck, 2.6) {
                        self.begin_at(g, s.wreck + Y * 0.5);
                        put(s.wreck, Y * -1., &gear.wreck);
                    }
                }
            }
        }
        glUniform4f(self.place, 0., 0., 0., 0.);
        glUniform3f(self.lean, 0., 0., 0.);
    }

    /// What Impulse pushes about (freight.rs).
    unsafe fn crates(&self, g: &Game, camera: &Camera) {
        glUniform3f(self.lean, 0., -1., 0.);
        for b in &g.boxes {
            let p = b.p + Y * BOX.1;
            let dist = camera.away(p);
            if dist < 60. && camera.sees(p, BOX.len()) {
                self.begin_at(g, b.p + Y * 0.6);
                glUniform4f(self.place, p.0, p.1, p.2, 0.);
                let parts = &self.crates[(fittings::shelter(p) > 0.5) as usize];
                if dist > freight::NEAR {
                    parts[6].draw();
                } else {
                    freight::order(camera.eye - p).into_iter().for_each(|k| parts[k].draw());
                }
            }
        }
        glUniform4f(self.place, 0., 0., 0., 0.);
        glUniform3f(self.lean, 0., 0., 0.);
    }

    /// What the wind moves (breeze.rs).
    unsafe fn hanging(&self, g: &Game, camera: &Camera) {
        for (h, mesh) in &self.hanging {
            let far = camera.away(h.mid);
            if far > 60. || !camera.sees(h.mid, h.radius + 0.1) || far > 6. && level::eastside::hides(camera.eye, h.mid, h.radius) {
                continue;
            }
            self.begin_at(g, h.mid);
            let lean = h.lean(g.clock, g.b.p + Y * 1.2, g.b.v);
            glUniform4f(self.place, h.hook.0, h.hook.1, h.hook.2, 0.);
            glUniform3f(self.lean, lean.0, lean.1, lean.2);
            mesh.draw();
        }
        glUniform4f(self.place, 0., 0., 0., 0.);
        glUniform3f(self.lean, 0., 0., 0.);
    }

    /// The blades of the big fans. Each turns at its own speed, and unevenly:
    /// the bearings are old.
    unsafe fn fans(&self, g: &Game, camera: &Camera) {
        for (i, (f, light)) in self.fans.iter().enumerate() {
            if !camera.sees(f.p, f.r) || camera.away(f.p) > 95. {
                continue;
            }
            let light = Light { glow: lamps::glow(g, f.p, &light.lamps), ..light.clone() };
            self.begin(g, &light, Circuit::Street);
            let wobble = 0.12 * (g.clock * 0.7 + i as f32).sin();
            glUniform3f(self.roll, g.clock * f.speed + i as f32 + wobble, f.r, 0.);
            glUniform4f(self.place, f.p.0, f.p.1, f.p.2, f.out.0.atan2(f.out.2));
            self.blades.draw();
        }
        glUniform3f(self.roll, 0., 0., 0.);
        glUniform4f(self.place, 0., 0., 0., 0.);
    }

    /// Drones and turrets: whole machines placed by a uniform.
    unsafe fn machines(&self, g: &Game, camera: &Camera) {
        if actor::machines::ready() {
            return;
        }
        for v in &g.guards {
            if !matches!(v.role, Role::Drone | Role::Turret) || !camera.sees(v.b.p, 1.6) {
                continue;
            }
            self.begin_at(g, v.b.p + Y * 0.6);
            // A dead machine goes dark. One hacked by the player keeps shining.
            glUniform3f(self.power, v.up() as u8 as f32, 0., 0.);
            let turn = v.face.0.atan2(v.face.2);
            let p = v.b.p;
            if v.role == Role::Drone {
                let bob = if v.up() { (g.clock * 2.3 + p.0).sin() * 0.04 } else { 0. };
                glUniform4f(self.place, p.0, p.1 + 0.3 + bob, p.2, turn);
                self.drone.draw();
                for (i, (x, z)) in [(-0.46, -0.38), (0.46, -0.38), (-0.46, 0.38), (0.46, 0.38)].into_iter().enumerate() {
                    let (s, c) = turn.sin_cos();
                    let spin = if v.up() { g.clock * 31. * if i % 2 == 0 { 1. } else { -1. } } else { 0. };
                    glUniform4f(self.place, p.0 + c * x + s * z, p.1 + 0.37 + bob, p.2 + c * z - s * x, spin);
                    self.rotor.draw();
                }
            } else {
                glUniform4f(self.place, p.0, p.1, p.2, 0.);
                self.turret.draw();
                glUniform4f(self.place, p.0, p.1, p.2, turn);
                self.gun.draw();
            }
        }
        glUniform4f(self.place, 0., 0., 0., 0.);
    }

    /// Standing water, blended over the picture. It does not write depth, so ambient
    /// occlusion ignores it.
    pub unsafe fn pools(&self, g: &Game, camera: &Camera, stream: &mut geometry::Stream) {
        glUseProgram(self.program);
        glEnable(3042);
        glBlendFunc(1, 771); // colour is already multiplied by its opacity
        glDepthMask(0);
        // Perforated doors and stains first: they lie on something solid.
        let over = self.sorted(camera, |c| c.over && camera.away(c.mid) < c.reach + c.radius);
        if !over.is_empty() {
            self.depot.open(geometry::Form::Full);
            let mut row = (Vec::new(), 0.);
            over.iter().rev().for_each(|i| self.chunk(g, Some(*i), &mut row));
            self.chunk(g, None, &mut row);
            self.depot.close();
        }
        self.begin(g, &lamps::at(g, camera.eye), Circuit::Street);
        for (i, (low, high)) in level().pools.iter().enumerate() {
            let mid = (*low + *high) * 0.5;
            if !camera.sees(mid, (*high - *low).len() * 0.5) {
                continue;
            }
            // A long one, like the track in the station, in pieces: each has its own lamps to mirror.
            let size = *high - *low;
            let along = if size.2 > size.0 { Z } else { X };
            let n = (size.dot(along) / 7.).ceil();
            let part = size - along * (size.dot(along) * (1. - 1. / n));
            for k in 0..n as i32 {
                let from = *low + along * (part.dot(along) * k as f32);
                let mid = from + part * 0.5;
                if !camera.sees(mid, part.len() * 0.5) {
                    continue;
                }
                self.begin_at(g, V(mid.0, high.1 + 0.5, mid.2));
                let b = &mut stream.batch;
                b.tex(skin::WATER, 1., 0.);
                // Red: live. Green: without flicker. Blue: how much of the charge is left. And how deep it is.
                let live = (g.charged[i] * 1.6).min(1.);
                b.color(if live > 0. { 0xff0000 | (lamps::calm() as u32 * 0xff00) | (live * 255.) as u32 } else { 0 }, size.1.min(1.));
                b.normal(0., 1., 0.);
                b.quad(V(from.0, high.1, from.2), X * part.0, Z * part.2);
                stream.flush(self.legacy);
            }
        }
        glDepthMask(1);
        glUseProgram(0);
    }
    /// Steam. It comes after the panes of windows (panes.rs).
    pub unsafe fn steam(&self, g: &Game, camera: &Camera, stream: &mut geometry::Stream) {
        glUseProgram(self.program);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        self.begin(g, &lamps::at(g, camera.eye), Circuit::Street);
        let b = &mut stream.batch;
        plumes::draw(g, camera, b);
        stream.flush(self.legacy);
        for (mid, mesh) in self.glasses.near(camera) {
            self.begin_at(g, mid);
            mesh.draw();
        }
        glDepthMask(1);
        glUseProgram(0);
    }
    /// The haze around lamps, for low quality alone (see `halos`).
    pub unsafe fn hazy(&self, g: &Game, camera: &Camera, stream: &mut geometry::Stream) {
        glUseProgram(self.program);
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        self.begin(g, &lamps::at(g, camera.eye), Circuit::Street);
        halos(g, camera, &mut stream.batch);
        stream.flush(self.legacy);
        // Cables and railings far away: thicker and paler, so that they do not fall apart
        // into dashes (farlines.rs). The paleness is the same for a whole chunk.
        let list = self.sorted(camera, |c| c.far && camera.away(c.mid) < c.reach + c.radius);
        if !list.is_empty() {
            glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
            glUniform4f(self.place, 0., 0., 0., 0.);
            glBlendFunc(0x8003, 0x8004);
            self.depot.open(geometry::Form::Full);
            let mut row = (Vec::new(), 0.);
            for i in list.into_iter().rev() {
                let (low, high) = self.chunks[i].bounds;
                let pale = farlines::opacity(lamps::gap(camera.eye, low, high), self.chunks[i].reach);
                if pale > 0.02 {
                    glBlendColor(0., 0., 0., pale);
                    self.chunk(g, Some(i), &mut row);
                    self.chunk(g, None, &mut row);
                }
            }
            self.depot.close();
        }
        glBlendFunc(1, 771);
        glDepthMask(1);
        glUseProgram(0);
    }
    /// Everything that glows and moves fast. It comes after the averaging of steady.rs,
    /// which would only make it paler.
    pub unsafe fn glowing(&self, g: &Game, camera: &Camera, stream: &mut geometry::Stream) {
        glUseProgram(self.program);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        self.begin(g, &lamps::at(g, camera.eye), Circuit::Street);
        self.flares(g, camera, &mut stream.batch);
        stream.flush(self.legacy);
        glDepthMask(1);
        glUseProgram(0);
    }

    /// The burning rag of a bottle in the player's hand, with its root at `at`.
    pub unsafe fn wick(&self, g: &Game, camera: &Camera, at: V, stream: &mut geometry::Stream) {
        glUseProgram(self.program);
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        self.begin(g, &lamps::at(g, camera.eye), Circuit::Street);
        flames::wick(&mut stream.batch, camera.right, at, 0.15, g.clock);
        stream.flush(self.legacy);
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
    }

    /// Flames, bolts in flight and the hologram left by Glitch.
    fn flares(&self, g: &Game, camera: &Camera, b: &mut Batch) {
        flames::tongues(g, camera, b);
        flames::water(g, camera, b);
        plumes::flames(g, camera, b);
        looks::fires(g, camera, b);
        plumes::signals(g, camera, b);
        blasts::draw(g, camera, b);
        // The glass of a flashlight, white-hot from the front and a glint from the side, and
        // around it the glare that arises in whoever looks into it. That one covers a part of
        // the picture and not of the world, about ten degrees to each side, near or far.
        // Where people have been modelled, beacon.rs knows better where the lamp is.
        for beam in g.beams().filter(|_| !actor::modelled()) {
            let to = camera.eye - beam.p;
            let front = to.unit().dot(beam.dir);
            if camera.away(beam.p) > 90. || front < 0.03 || !camera.sees(beam.p, 0.4) {
                continue;
            }
            let size = (to.len() * 0.18).clamp(0.15, 5.);
            // In front of the weapon it is fixed to, or that would cut into the glare.
            let at = beam.p + beam.dir * 0.05 + to.unit() * (0.35 * ((front - 0.3) / 0.4).clamp(0., 1.));
            b.tex(skin::FLARE, 3.25, 0.);
            let hot = beam.power * (0.6 + 26. * front.powi(4));
            b.tint([0.80 * hot, 0.93 * hot, hot, 0.9 * beam.power * front.powi(8) / hot]);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.normal(x, y, size);
                b.vertex(at + camera.right * (x * size) + camera.up() * (y * size));
            }
        }
        // Sparks and debris: a thin streak along the way each one flies. They
        // shrink towards the end of their life and right in front of the eye.
        for (p, v, left, tint) in &g.fx {
            let to = *p - camera.eye;
            let near = ((to.len() - 0.35) / 1.2).clamp(0., 1.);
            let size = 0.030 * (left / 0.25).min(1.) * near;
            if size < 0.002 {
                continue;
            }
            let flight = *v * 0.022 + v.unit() * 0.02;
            let across = V(
                flight.1 * to.2 - flight.2 * to.1,
                flight.2 * to.0 - flight.0 * to.2,
                flight.0 * to.1 - flight.1 * to.0,
            );
            let side = across.unit() * size;
            // A soft glow drawn out into a line, thin at both ends.
            b.tex(skin::FLARE, 3., 0.);
            b.color(*tint, 1.4);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.normal(x, y, 0.);
                b.vertex(*p + flight * (x * 1.3) + side * y);
            }
        }
        for bolt in &g.bolts {
            let d = bolt.v.unit();
            let side = V(-d.2, 0., d.0).unit() * 0.02;
            b.tex(skin::FLARE, 1., 0.);
            b.color(if bolt.friendly { ICE } else { 0xff5a3c }, 1.);
            b.quad(bolt.p - d * 0.7 - side, d * 0.9, side * 2.);
            b.quad(bolt.p - d * 0.7 - Y * 0.02, d * 0.9, Y * 0.04);
        }
        if let Some((p, left)) = g.decoy {
            // A ghost of scan lines in the shape of a person.
            let fade = (left * 0.7).min(0.5);
            for i in 0..34 {
                let y = i as f32 * 0.053;
                let wide = if y > 1.5 { 0.13 } else if y > 0.85 { 0.27 } else { 0.17 };
                let jitter = (g.clock * 40. + i as f32 * 1.7).sin() * 0.02;
                b.tex(skin::FLARE, 1., 0.);
                b.color(ICE, fade * (0.6 + 0.4 * (g.clock * 9. + i as f32).sin()));
                b.quad(p + Y * y + camera.right * (jitter - wide), camera.right * (wide * 2.), Y * 0.018);
            }
        }
    }
}

/// Haze around lamps in low quality, which has no second look at the picture as murk.rs
/// needs it: a soft patch of light per lamp that always faces the camera. The shader finds
/// out from the place on it (the normal, in metres) how close the line of sight passes.
fn halos(g: &Game, camera: &Camera, b: &mut Batch) {
    const WIDE: f32 = 2.6;
    let up = camera.up();
    for (i, lamp) in lamps::drawn().iter().enumerate() {
        let far = camera.away(lamp.p);
        if far > 40. || !g.lit(i) || !camera.sees(lamp.p, WIDE) {
            continue;
        }
        // Seen from close by it would lie over the whole picture like milk.
        let near = ((far - 0.4) / 2.6).clamp(0., 1.);
        let half = lamps::tube(lamp).unwrap_or(O);
        let light = lamps::shine(g, i) * (0.0021 * near * (1. - far / 40.));
        let most = light.0.max(light.1).max(light.2);
        if most < 1e-5 {
            continue;
        }
        // How the tube lies in the picture, and whether there is a shade above the lamp.
        let along = V(half.dot(camera.right), half.dot(up), 0.);
        b.tex(skin::BEAM, if matches!(lamp.form, Form::Bulb | Form::Glow) { 0. } else { 1. }, 0.);
        b.tint([light.0, light.1, light.2, 1.]);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let at = V(x * (WIDE + along.0.abs()), y * WIDE, 0.);
            b.normal(at.0, at.1, along.0);
            // A little in front of the lamp, so that its own housing does not cut into it.
            let to = (camera.eye - lamp.p).unit() * 0.25;
            b.vertex(lamp.p + to + camera.right * at.0 + up * at.1);
        }
    }
}

/// Hand the baked light to the graphics card.
unsafe fn lightmap(light: &bake::Light) {
    glActiveTexture(33984 + LIGHTMAP);
    glBindTexture(ARRAY, slots::LIGHTMAP.name);
    let (w, h) = (bake::WIDTH as i32, light.height as i32);
    glTexImage3D(ARRAY, 0, 0x8058, w, h, light.layers.len() as i32, 0, 6408, 5121, std::ptr::null());
    for (i, layer) in light.layers.iter().enumerate() {
        glTexSubImage3D(ARRAY, 0, 0, 0, i as i32, w, h, 1, 6408, 5121, layer.as_ptr());
    }
    // Blended between texels, but no smaller copies: those would mix surfaces
    // that merely happen to be next to each other on the texture.
    for k in [10240, 10241] {
        glTexParameteri(ARRAY, k, 9729);
    }
    for k in [10242, 10243] {
        glTexParameteri(ARRAY, k, 0x812f); // clamp
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "lightmap failed to upload");
}

/// Load the photographed materials into two texture arrays. Returns the numbers
/// hall.frag needs to use them. Without imported assets (--procedural), plain
/// grey stands in for all of them.
unsafe fn materials(imported: bool) -> [[f32; 4]; 12] {
    const SIZE: i32 = 1024;
    // The older materials use fixed texture names from 1 up. Stay well clear.
    let ids = [slots::PAINTS.name, slots::PAINTS.name + 1];
    for (i, unit) in [PAINTS, FINISHES].into_iter().enumerate() {
        glActiveTexture(33984 + unit);
        glBindTexture(ARRAY, ids[i]);
        glTexImage3D(ARRAY, 0, 0x8058, SIZE, SIZE, 12, 0, 6408, 5121, std::ptr::null());
    }
    let looks = std::array::from_fn(|i| {
        let (name, repeat, color, relief) = MATERIALS[i];
        let bytes = if imported {
            assets::read(&format!("{name}.nmt"))
        } else {
            let texels = (SIZE * SIZE) as usize;
            let mut plain = b"NMT1".to_vec();
            plain.extend(SIZE.to_le_bytes());
            plain.extend([128, 128, 128, 255].repeat(texels));
            plain.extend([128, 128, 160, 0].repeat(texels));
            plain
        };
        let m = assets::material(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(m.size, SIZE, "{name} must be packed at 1024");
        for (layer, unit) in m.layers.iter().zip([PAINTS, FINISHES]) {
            glActiveTexture(33984 + unit);
            glTexSubImage3D(ARRAY, 0, 0, 0, i as i32, SIZE, SIZE, 1, 6408, 5121, layer.as_ptr());
        }
        // Average brightness, so that the tint decides the final colour.
        let sum: u64 = m.layers[0]
            .chunks_exact(4)
            .step_by(61)
            .map(|p| p[0] as u64 * 30 + p[1] as u64 * 59 + p[2] as u64 * 11)
            .sum();
        let count = (m.layers[0].len() / 4).div_ceil(61) as f32;
        let mean = sum as f32 / count / 100. / 255.;
        [repeat, color, 1. / mean.max(0.05), relief]
    });
    for unit in [PAINTS, FINISHES] {
        glActiveTexture(33984 + unit);
        glGenerateMipmap(ARRAY);
        glTexParameteri(ARRAY, 10241, 9987); // trilinear
        glTexParameteri(ARRAY, 10240, 9729);
        glTexParameteri(ARRAY, 0x84fe, 8); // floors stay sharp at a slant
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "interior materials failed to upload");
    looks
}

/// Load how deep the joints of the materials are. False if there is no such file.
unsafe fn heights(imported: bool) -> bool {
    let file = if imported { assets::find("relief.ndh") } else { None };
    glActiveTexture(33984 + HEIGHTS);
    glBindTexture(ARRAY, slots::HEIGHTS.name);
    if let Some(bytes) = &file {
        let (size, layers) = assets::relief(bytes).unwrap_or_else(|e| panic!("relief.ndh: {e}"));
        assert_eq!(layers.len(), MATERIALS.len(), "relief.ndh does not match the materials");
        let size = size as i32;
        glTexImage3D(ARRAY, 0, 0x8040, size, size, 12, 0, 6409, 5121, std::ptr::null()); // brightness, 8 bits
        for (i, layer) in layers.iter().enumerate() {
            glTexSubImage3D(ARRAY, 0, 0, 0, i as i32, size, size, 1, 6409, 5121, layer.as_ptr());
        }
        glGenerateMipmap(ARRAY);
        glTexParameteri(ARRAY, 10241, 9987);
        glTexParameteri(ARRAY, 10240, 9729);
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "relief failed to upload");
    file.is_some()
}

/// Add a box to a batch that is rebuilt every frame.
fn part(b: &mut Batch, p: V, size: V, Paint(kind, tint, gloss): Paint) {
    b.tex(kind, 1., 0.);
    b.color(tint, gloss);
    box_faces(b, p, size);
}

/// The same for things that move. Every face knows how far its edges are, so that wear and dirt
/// stay on it instead of on the place. `number` (0 to 1) makes it differ from others like it.
fn piece(b: &mut Batch, p: V, size: V, number: f32, Paint(kind, tint, gloss): Paint) {
    b.tex(kind, 1., number);
    b.color(tint, gloss);
    let half = size * 0.5;
    for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        let (long, wide) = (size.dot(u), size.dot(v));
        for s in [-1., 1.] {
            b.normal(n.0 * s, n.1 * s, n.2 * s);
            b.quad(p - half + n * ((s + 1.) * half.dot(n)), u * long, v * wide);
            b.rims([[0., long, 0., wide], [long, 0., 0., wide], [long, 0., wide, 0.], [0., long, wide, 0.]]);
        }
    }
}

/// How high above the floor the light bar of a door sits, as a share of the height of the door.
pub(super) const SLOT: f32 = 0.435;
/// Half the length of that bar for every metre of the door's width, and its height.
pub(super) const BAR: (f32, f32) = (0.36, 0.026);
/// The colour that says who may pass. None without power.
pub(super) fn lock_color(lock: Lock, card: bool) -> u32 {
    match lock {
        Lock::Free => 0x59ffa0,
        Lock::Staff => if card { 0x59ffa0 } else { 0xffb340 },
        Lock::Cell | Lock::Sealed => 0xff3f56,
        Lock::Shaft => 0x67d8ff,
    }
}
/// The light bar of a door: its middle, half its length, and the light it throws on the door.
fn bar(g: &Game, d: &Door, s: Block) -> (V, f32, V) {
    let wide = s.h.0.max(s.h.2) * 2.;
    let light = if g.live(d.circuit) { lamps::linear(lock_color(d.lock, g.card)) * 0.10 } else { O };
    (s.p + Y * (s.h.1 * (2. * SLOT - 1.)), wide * BAR.0, light)
}
/// Sliding door: a leaf of steel sheets in a rim of rubber, with a plate for the feet and a
/// recess for the hand. The colour of the light in its slot names the lock.
fn door(b: &mut Batch, g: &Game, d: &Door, s: Block) {
    let number = rand(d.block as i32 * 7 + 3);
    let along = if s.h.0 > s.h.2 { X } else { Z };
    let out = V(1., 0., 1.) - along;
    let (wide, tall) = (s.h.dot(along) * 2., s.h.1 * 2.);
    // Brushed steel for guests, paint for everybody else.
    let paint = if crate::homes::inside(d.shut.p) {
        let tints = [0x4b4038, 0x3a4648, 0x54472f, 0x43393d, 0x3f4a3c];
        Paint(skin::PLATE, tints[(number * 4.99) as usize], 1.)
    } else {
        match fittings::storey(d.shut.p.1 - s.h.1 + 0.1) {
            -1 => Paint(skin::PLATE, 0x4f483e, 1.),
            0 => Paint(skin::PLATE, 0x565d65, 0.64),
            1 => Paint(skin::PLATE, 0x444f5b, 0.92),
            2 => Paint(skin::PLATE, 0x47524f, 0.92),
            3 => Paint(skin::PLATE, 0x38424b, 0.92),
            _ => Paint(skin::PLATE, 0x4a4d50, 0.66),
        }
    };
    // Heights above the floor, and places along the leaf from its middle.
    let at = |x: f32, y: f32| s.p + along * x + Y * (y - tall * 0.5);
    let flat = |x: f32, y: f32, deep: f32| along * x + Y * y + out * deep;
    piece(b, s.p, flat(wide - 0.03, tall, 0.058), number, Paint(skin::PLATE, 0x1a1d21, 1.));
    for x in [-1., 1.] {
        piece(b, at(x * (wide * 0.5 - 0.0085), tall * 0.5), flat(0.017, tall, 0.074), number, Paint(skin::LEATHER, 0x0d0e10, 3.8));
    }
    let slot = tall * SLOT;
    for (low, high) in [(0.02, slot - 0.036), (slot + 0.036, tall - 0.02)] {
        piece(b, at(0., (low + high) * 0.5), flat(wide - 0.05, high - low, 0.078), number, paint);
    }
    let bare = Paint(skin::PLATE, 0x7e848a, 0.62);
    piece(b, at(0., 0.165), flat(wide - 0.075, 0.26, 0.082), number, bare);
    // The hand reaches for the edge that opens.
    let edge = if d.slide.dot(along) > 0. { -1. } else { 1. };
    let hand = at(edge * (wide * 0.5 - 0.10), slot + 0.17);
    piece(b, hand, flat(0.060, 0.235, 0.083), number, bare);
    piece(b, hand, flat(0.036, 0.205, 0.0838), number, Paint(skin::PLATE, 0x0b0c0e, 1.));
    piece(b, hand - along * (edge * 0.0125), flat(0.009, 0.205, 0.0850), number, bare);
    // A label with what is behind it, on both sides.
    for side in [-1., 1.] {
        let n = out * side;
        b.tex(skin::PLASTER, 1., number);
        let look = scraps::paper(0x86857c, 1, number);
        b.color(look.0, look.1);
        scraps::sheet(b, at(edge * (wide * 0.5 - 0.17), 1.62) + n * 0.0405, (cross(Y, n), Y), (0.150, 0.105), (0., 0.));
    }
    let powered = g.live(d.circuit);
    let c = if powered { lock_color(d.lock, g.card) } else { 0x331a10 };
    let kind = if powered { skin::FLARE } else { skin::PLATE };
    part(b, at(0., slot), flat(wide * BAR.0 * 2., BAR.1, 0.0745), Paint(kind, c, 1.));
    // The ends of its cover, with a screw in each.
    for x in [-1., 1.] {
        let end = at(x * (wide * BAR.0 + 0.012), slot);
        piece(b, end, flat(0.026, 0.034, 0.0770), number, Paint(skin::PLATE, 0x26292d, 0.9));
        piece(b, end, flat(0.008, 0.008, 0.0790), number, bare);
    }
}

/// Lift cab, or an open gondola that hangs from a hook at the given height.
fn lift(b: &mut Batch, s: Block, open: Option<f32>) {
    let frame = Paint(skin::PLATE, 0x59626e, 0.7);
    part(b, s.p, s.h * 2., Paint(skin::TREAD, 0x474f59, 0.9));
    let top = V(s.p.0, s.top(), s.p.2);
    let tall = if open.is_some() { 1.05 } else { 2.7 };
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = top + V(x * (s.h.0 - 0.05), tall * 0.5, z * (s.h.2 - 0.05));
            part(b, p, V(0.07, tall, 0.07), frame);
        }
        let side = top + V(x * (s.h.0 - 0.05), 0., 0.);
        for y in [0.55, 1.] {
            part(b, side + Y * y, V(0.05, 0.05, s.h.2 * 2.), frame);
        }
    }
    if let Some(hook) = open {
        // Four cables up to where it hangs.
        let long = hook - top.1;
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                part(b, top + V(x * (s.h.0 - 0.1), long * 0.5, z * (s.h.2 - 0.3)), V(0.025, long, 0.025), Paint(skin::PLATE, 0x22272d, 1.));
            }
        }
        part(b, top + Y * 0.02 + X * (s.h.0 - 0.12), V(0.03, 0.03, s.h.2 * 1.8), Paint(skin::FLARE, 0xffa640, 1.));
    } else {
        part(b, top + Y * tall, V(s.h.0 * 2., 0.08, s.h.2 * 2.), frame);
        part(b, top + Y * (tall - 0.05), V(s.h.0 * 1.2, 0.03, 0.3), Paint(skin::GLOW, 0xf2f6ff, 1.));
        part(b, top + V(0., 1.35, -s.h.2 + 0.06), V(s.h.0 * 2., 2.6, 0.05), Paint(skin::PLATE, 0x7a838c, 0.5));
    }
}

/// Grille in front of a crawlspace.
fn vent(b: &mut Batch, s: Block) {
    let along = if s.h.0 > s.h.2 { X } else { Z };
    let out = V(1., 0., 1.) - along;
    let (wide, tall) = (s.h.dot(along) * 2., s.h.1 * 2.);
    let frame = Paint(skin::PLATE, 0x6a737d, 0.8);
    for t in [-1., 1.] {
        part(b, s.p + along * (t * (wide * 0.5 - 0.04)), along * 0.08 + Y * tall + out * 0.26, frame);
        part(b, s.p + Y * (t * (tall * 0.5 - 0.04)), along * wide + Y * 0.08 + out * 0.26, frame);
    }
    for i in 0..11 {
        let y = tall * ((i as f32 + 0.5) / 11. - 0.5);
        part(b, s.p + Y * y, along * (wide - 0.1) + Y * 0.045 + out * 0.05, Paint(skin::PLATE, 0x39414a, 0.9));
    }
}

/// The wall behind a device: the closest solid in the four directions, and how far
/// it is. Walls don't move, so every device looks only once.
fn behind(p: V) -> (V, f32) {
    static WALLS: OnceLock<Vec<(V, V, f32)>> = OnceLock::new();
    let find = |p: V| {
        let near = |d: V| (d, wall(&level().w, p, d));
        [X, X * -1., Z, Z * -1.].map(near).into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    };
    let walls = WALLS.get_or_init(|| level().devices.iter().map(|d| find(d.p)).zip(&level().devices).map(|(w, d)| (d.p, w.0, w.1)).collect());
    walls.iter().find(|w| w.0 == p).map_or_else(|| find(p), |w| (w.1, w.2))
}
/// Wall panels, terminals and switches. Their light shows their state.
fn device(b: &mut Batch, g: &Game, d: &Device) {
    let (back, gap) = behind(d.p);
    let gap = gap.min(0.6);
    let out = back * -1.;
    let side = V(out.2.abs(), 0., out.0.abs());
    let depth = out.abs();
    let at = d.p + back * (gap - 0.05);
    let live = g.live(d.circuit);
    let (size, color, face) = match d.kind {
        Gadget::Breaker => (V(0.62, 0.9, 0.14), if live { 0x59ffa0 } else { 0xff3f56 }, false),
        Gadget::Generator => (V(1.1, 1.3, 0.2), if g.generator { 0x59ffa0 } else { 0xff3f56 }, false),
        Gadget::Lift => (V(0.16, 0.26, 0.05), if live { 0x67d8ff } else { 0x331a10 }, false),
        Gadget::Kennel => (V(0.26, 0.42, 0.09), if live { 0xb8ff3c } else { 0x33401a }, false),
        Gadget::Surveillance | Gadget::Broadcast | Gadget::Cells | Gadget::Files | Gadget::Ledger => {
            (V(0.7, 0.46, 0.07), 0x79d8ff, true)
        }
    };
    let solid = |s: V| side * s.0 + Y * s.1 + depth * s.2;
    if face {
        // Free-standing consoles sit on the desk they belong to.
        part(b, d.p, solid(size), Paint(skin::PLATE, 0x23282f, 0.8));
        for s in [1., -1.] {
            let p = d.p + out * (s * 0.032);
            part(b, p, solid(V(size.0 - 0.05, size.1 - 0.05, 0.02)), Paint(if live { skin::SCREEN } else { skin::PLATE }, color, 1.));
        }
        return;
    }
    part(b, at, solid(size), Paint(skin::PLATE, 0x4d5661, 0.8));
    part(b, at + out * 0.02, solid(V(size.0 * 0.86, size.1 * 0.86, size.2)), Paint(skin::PLATE, 0x2d333b, 0.8));
    let lamp = at + out * (size.2 * 0.5 + 0.025) + Y * (size.1 * 0.34);
    part(b, lamp, solid(V(size.0 * 0.5, 0.05, 0.02)), Paint(skin::FLARE, color, 1.));
    if !matches!(d.kind, Gadget::Lift | Gadget::Kennel) {
        // The lever points up while the power is on.
        let on = if d.kind == Gadget::Generator { g.generator } else { g.power[d.circuit as usize] };
        let y = if on { 0.08 } else { -0.16 };
        part(b, at + out * (size.2 * 0.5 + 0.06) + Y * y, solid(V(0.24, 0.06, 0.06)), Paint(skin::PLATE, 0xb03a2c, 0.8));
        // Yellow and black warning band along the foot.
        for i in 0..6 {
            let x = size.0 * ((i as f32 + 0.5) / 6. - 0.5) * 0.8;
            let c = if i % 2 == 0 { 0xc79a28 } else { 0x17191c };
            part(b, at + side * x + out * (size.2 * 0.5 + 0.022) - Y * (size.1 * 0.38), solid(V(size.0 * 0.13, 0.07, 0.01)), Paint(skin::PLATE, c, 1.));
        }
    }
}

/// Security drone, looking along +Z, about a metre across.
fn drone(b: &mut Batch) {
    let shell = Paint(skin::PLATE, 0x4c5560, 0.6);
    b.tex(skin::PLATE, 1., 0.);
    tube(b, V(0., -0.07, 0.), V(0., 0.1, 0.), 0.27, 0.2, 0x59626e, 24);
    tube(b, V(0., -0.13, 0.), V(0., -0.07, 0.), 0.14, 0.26, 0x23282f, 24);
    part(b, V(0., 0.02, 0.24), V(0.24, 0.1, 0.14), shell);
    part(b, V(0., -0.12, 0.17), V(0.07, 0.07, 0.3), Paint(skin::PLATE, 0x23282f, 0.8));
    part(b, V(0., 0.02, 0.32), V(0.17, 0.035, 0.02), Paint(skin::GLOW, 0xff4a3c, 1.));
    b.tex(skin::PLATE, 1., 0.);
    for (x, z) in [(-0.46, -0.38), (0.46, -0.38), (-0.46, 0.38), (0.46, 0.38)] {
        tube(b, V(x * 0.35, 0.02, z * 0.35), V(x, 0.02, z), 0.035, 0.025, 0x39414a, 10);
        tube(b, V(x, -0.03, z), V(x, 0.07, z), 0.05, 0.04, 0x7a838c, 12);
        district::ring(b, V(x, 0.05, z), X, Z, 0.25, 0.022, 0x59626e, 28);
    }
    part(b, V(0., 0.115, -0.05), V(0.05, 0.03, 0.05), Paint(skin::GLOW, 0xffb340, 1.));
}
fn rotor(b: &mut Batch) {
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::TAU / 3.;
        let d = V(a.cos(), 0., a.sin());
        let w = V(-d.2, 0., d.0) * 0.018;
        b.tex(skin::PLATE, 1., 0.);
        b.color(0x7a838c, 1.);
        b.normal(0., 1., 0.);
        b.quad(d * 0.02 - w, d * 0.2, w * 2.);
    }
}
/// Turret base: a bolted column.
fn turret(b: &mut Batch) {
    b.tex(skin::PLATE, 1., 0.);
    tube(b, O, Y * 0.12, 0.38, 0.34, 0x39414a, 24);
    tube(b, Y * 0.12, Y * 0.85, 0.16, 0.13, 0x59626e, 20);
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.;
        let p = V(a.cos() * 0.29, 0.1, a.sin() * 0.29);
        tube(b, p, p + Y * 0.05, 0.03, 0.03, 0x8b949d, 6);
    }
}
/// Turret head with twin barrels, looking along +Z.
fn gun(b: &mut Batch) {
    let head = Y * 1.02;
    part(b, head, V(0.44, 0.34, 0.5), Paint(skin::PLATE, 0x4c5560, 0.7));
    part(b, head + Y * 0.19, V(0.3, 0.06, 0.36), Paint(skin::PLATE, 0x2d333b, 0.8));
    b.tex(skin::PLATE, 1., 0.);
    for x in [-0.1, 0.1] {
        tube(b, head + V(x, 0., 0.2), head + V(x, 0., 0.72), 0.04, 0.034, 0x23282f, 14);
    }
    part(b, head + V(0., 0.09, 0.255), V(0.22, 0.05, 0.02), Paint(skin::GLOW, 0xff4a3c, 1.));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_keeps_what_is_in_front() {
        let c = Camera::new(O, 0., 0., 1.6, 0.76);
        assert!(c.sees(V(0., 0., -10.), 1.));
        assert!(!c.sees(V(0., 0., 10.), 1.));
        assert!(c.sees(V(13., 0., -10.), 1.5));
        assert!(!c.sees(V(30., 0., -10.), 1.5));
    }
    #[test]
    fn the_horizon_divides_the_picture() {
        let at = |pitch: f32, roll: f32| Camera::new(Y, 0.3, pitch, 1.6, 0.76).rolled(roll).horizon();
        assert!((at(0., 0.) - 0.5).abs() < 1e-3);
        assert!(at(0.3, 0.) < 0.4 && at(-0.3, 0.) > 0.6);
        assert!(at(0., 0.2) > 0.55 && at(-1.5, 0.) == 1. && at(0.9, 0.) == 0.);
    }
    #[test]
    fn the_camera_below_the_road_sees_what_puddles_show() {
        // Looking down at the road: the lamp overhead is not in view, its image is.
        let c = Camera::new(Y * 1.6, 0., -0.6, 1.6, 0.76);
        let lamp = V(0., 6., -8.);
        assert!(!c.sees(lamp, 0.2) && c.below().sees(lamp, 0.2));
        assert!(!c.below().sees(V(0., 6., 8.), 0.2));
    }
    #[test]
    fn scenery_is_complete_and_inside_the_level() {
        let cells = fittings::scenery(level()).cells;
        assert!(cells.len() > 100, "only {} chunks", cells.len());
        for (_, c) in cells.iter().filter(|(k, _)| k.1 != fittings::STREET && k.1 < fittings::FAR - 1) {
            assert!(c.low.0 > -45. && c.high.0 < 66. && c.low.1 > -9. && c.high.1 < 40.);
            // Chunks must stay small, or the ten lamps would not be enough.
            assert!((c.high - c.low).flat().len() < 40., "{:?} {:?}", c.low, c.high);
        }
        // The pale lines of low quality are larger on purpose (farlines.rs), but not without end.
        for (k, c) in cells.iter().filter(|(k, _)| k.1 >= fittings::FAR - 1) {
            assert!((c.high - c.low).flat().len() < 75., "{k:?} {:?} {:?}", c.low, c.high);
        }
    }
}

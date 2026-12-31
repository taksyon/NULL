//! The Spire, described once as data.
//!
//! `level()` builds the whole district the first time it is needed and keeps it
//! for the rest of the program. Nothing in here changes during play: `Game`
//! copies whatever can move or break (doors, panes, guards...) when a mission
//! starts. Collision, navigation, lighting and rendering all read this one
//! description, so a wall can never be solid in one system and missing in another.
//!
//! Map, looking down (north is -Z, at the top):
//!
//! ```text
//!        x -30   -18                18    30
//!  z -70        +--------------------+          HQ, floors L0..L4 plus the
//!               |stairs    ...   lift|          penthouse (L5) on its roof
//!               |      atrium        |
//!  z -34  yard  +-------doors--------+  yard
//!               |     forecourt      |          bridge at y=20 to the terrace
//!  z -24  +-----+--------------------+-----+
//!         |west |  original approach |east |    stepped cooling stacks,
//!         |alley|  (stacks, terrace) |market    express route, terrace
//!  z  24  +-----+-------spawn--------+-----+
//! ```
//! Under the west alley, stairs lead down to an abandoned station (y=-6). From
//! there a maintenance corridor reaches the generator hall below the HQ. Across
//! the bridge east of the market stands Lethe House, see homes.rs.
use super::*;
use std::sync::OnceLock;

#[path = "homes.rs"]
pub mod homes;
// What stands where in the rooms of the tower, one file per storey.
#[path = "rooms/plans.rs"]
pub mod plans;
/// The buildings left and right of the approach.
#[path = "westside.rs"]
pub mod westside;
#[path = "eastside.rs"]
pub mod eastside;
#[path = "midway.rs"]
pub mod midway;

/// Walking height of each HQ storey. Index 5 is the roof with the penthouse.
pub const FLOOR: [f32; 6] = [0.3, 5., 10., 15., 20., 25.];
/// Walking height of the undercity.
pub const UNDER: f32 = -6.;
pub const START: V = V(0., 0., 19.);
/// The landing pad on the lower east platform.
pub const EXIT: V = V(10., 16., -9.);

data! {
    /// Electrical circuits. Each has a breaker; the generator feeds all of them.
    #[derive(Hash)]
    enum Circuit { Street, Station, Lobby, Offices, Labs, Archive, Garden, Penthouse, Homes }
}
impl Circuit {
    pub fn name(self) -> &'static str {
        [
            "STREET", "STATION", "LOBBY", "OFFICES", "LABS", "ARCHIVE", "GARDEN", "PENTHOUSE", "LETHE HOUSE",
        ][self as usize]
    }
}
data! {
    /// Who a door opens for. Everyone can use `Free`. `Staff` needs a card,
    /// a hack or a power cut. `Cell` also opens from the cell terminal.
    /// `Sealed` ignores the staff card. `Shaft` waits for the lift.
    enum Lock { Free, Staff, Cell, Sealed, Shaft }
}
data! {
    struct Door {
        /// Slot of the moving solid in `Game::w`.
        block: usize,
        /// Where that solid sits when closed.
        shut: Block,
        /// Offset when fully open.
        slide: V,
        /// 0 closed, 1 open.
        open: f32,
        /// Seconds until it closes again.
        hold: f32,
        /// Opened by the player last time. Nobody wonders about any other door.
        ours: bool,
        /// Points to the side from which it always opens, whatever its lock says (latch.rs).
        inner: V,
        lock: Lock,
        circuit: Circuit,
    }
}
data! {
    /// Fixed equipment the player can use.
    enum Gadget { Breaker, Generator, Surveillance, Cells, Broadcast, Lift, Files, Kennel, Ledger }
}
data! {
    #[derive(Copy)]
    struct Device {
        p: V,
        kind: Gadget,
        /// Meaning depends on the kind: lift index, document index...
        id: usize,
        circuit: Circuit,
    }
}
data! {
    struct Lift {
        block: usize,
        /// Heights it stops at, lowest first.
        stops: Vec<f32>,
        goal: usize,
        /// Seconds left standing at the current stop.
        wait: f32,
        /// Shuttles forever without being called, like the window gondola.
        auto: bool,
        circuit: Circuit,
    }
}
data! {
    /// Things to pick up.
    enum Item { Credits, Intel, Supplies, Shard, Card, Cell, Ammo, Evidence, Note, Blueprint, Pass }
}
data! {
    #[derive(Copy)]
    struct Loot {
        p: V,
        item: Item,
        /// Which document, for intel, evidence and notes.
        id: usize,
    }
}
data! {
    /// Security camera. Sweeps around `face` while powered.
    struct Cam {
        p: V,
        face: V,
        /// Seconds it stays offline. Hacks set this too.
        off: f32,
        /// Seconds it still works for the player after a hijack (scan.rs).
        mine: f32,
        /// How sure it is that it sees someone, 0..1. An alarm sounds at 1.
        see: f32,
        circuit: Circuit,
        /// Smashed for good.
        dead: bool,
    }
}

/// What a lamp looks like, and where its light goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// Long hanging tube with a dark housing on top. Shines down only.
    Tube,
    /// Round hanging lamp with a tin shade. Shines down only.
    Shade,
    /// Bare bulb: signs, bulkheads, street lights. Shines everywhere.
    Bulb,
    /// A bulb whose fixture turned out to have a flat shade over it. Only the picture knows
    /// this one (lamps::drawn). To the rules it is a bare bulb.
    Hood,
    /// Light of something that is drawn elsewhere: a vending machine, screens.
    Glow,
}
/// How long the light of a hanging lamp is from the ceiling. This is on purpose
/// below the ducts and beams: whoever sits up there is above the light.
pub const HANG: f32 = 1.55;

/// `Lamp::flicker` of the lights on a parked car, see motor.rs. Like a fire, they do
/// not hang on the city's power.
pub const SIGNAL: f32 = -2.;
/// `Lamp::flicker` of an open fire. It needs no electricity and never stands still.
pub const FLAME: f32 = -1.;

/// A light source. `min`/`max` box it in, so light never leaks through a floor
/// or into the next room even though there are no per-lamp shadows.
#[derive(Clone, Copy)]
pub struct Lamp {
    pub p: V,
    pub color: u32,
    /// Distance at which it fades to nothing.
    pub reach: f32,
    pub power: f32,
    pub circuit: Circuit,
    pub min: V,
    pub max: V,
    pub form: Form,
    /// 0 for a steady light, `FLAME` for a fire, `SIGNAL` for a car. Anything else stutters like a broken
    /// tube, each value in its own way.
    pub flicker: f32,
}
impl Lamp {
    /// Share of the light that leaves the lamp towards a point. Shades keep it
    /// off the ceiling and off the upper part of the walls. That is what guards
    /// see by. The picture knows more about every kind of lamp: `lamps::sends`.
    pub fn towards(&self, p: V) -> f32 {
        if self.form == Form::Bulb {
            return 1.;
        }
        let d = self.p - p;
        let t = ((d.1 / d.len().max(1e-3) - 0.10) / 0.42).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
    /// Brightness at this moment, 0..1. Two slow waves and a fast one: mostly
    /// fine, with stutters. Also in hall.frag, for the lamp itself.
    pub fn stutter(&self, clock: f32) -> f32 {
        if self.flicker == 0. || self.flicker == SIGNAL {
            return 1.;
        }
        if self.flicker == FLAME {
            // Fires breathe, and no two of them together.
            let t = clock + self.p.0 * 3.1 + self.p.2;
            let wave = (t * 3.1).sin() * 0.4 + (t * 7.3 + 1.).sin() * 0.35 + (t * 17.9).sin() * 0.25;
            return 0.86 + 0.14 * wave;
        }
        let (t, k) = (clock, self.flicker);
        let wave = (t * 2.3 + k * 9.).sin() + (t * 5.9 + k * 4.).sin() + (t * 37. + k).sin() * 0.8;
        ((wave + 1.5) * 1.6).clamp(0.08, 1.)
    }
}
/// A named room or outdoor area.
#[derive(Clone, Copy)]
pub struct Zone {
    pub name: &'static str,
    pub min: V,
    pub max: V,
    /// Reverb size: 0 closet, 1 hall.
    pub echo: f32,
    /// How much rain, wind and sky reach this place.
    pub open: f32,
}
impl Zone {
    pub fn holds(&self, p: V) -> bool {
        let (a, b) = (self.min, self.max);
        p.0 >= a.0 && p.0 <= b.0 && p.1 >= a.1 && p.1 <= b.1 && p.2 >= a.2 && p.2 <= b.2
    }
}
/// One place on a patrol: go there, face that way, stay for a while.
#[derive(Clone, Copy)]
pub struct Post {
    pub p: V,
    pub face: V,
    pub wait: f32,
    pub act: Act,
}
/// A character to place when the mission starts.
#[derive(Clone)]
pub struct Spawn {
    pub role: Role,
    pub look: Look,
    pub route: Vec<Post>,
}
#[derive(Default)]
pub struct Level {
    pub w: Vec<Block>,
    /// From this number on the solids are ceilings that rooms/soffits.rs has added. The files that
    /// draw a room draw those as well, so nobody else may.
    pub soffits: usize,
    pub doors: Vec<Door>,
    pub devices: Vec<Device>,
    pub lifts: Vec<Lift>,
    pub cams: Vec<Cam>,
    pub loot: Vec<Loot>,
    pub lamps: Vec<Lamp>,
    /// Lamps that gave up long ago. Only their housings are left.
    pub dead: Vec<Lamp>,
    pub zones: Vec<Zone>,
    pub cast: Vec<Spawn>,
    /// Crates that can be pushed, thrown and stacked.
    pub boxes: Vec<V>,
    /// Standing water, as (lowest corner, highest corner).
    pub pools: Vec<(V, V)>,
    /// Washing on the lines. Nobody can see through it, everybody can walk
    /// through it, and it never moves far.
    pub sheets: Vec<Block>,
    /// Bins, boxes, tools and paperwork (clutter.rs).
    pub things: Vec<clutter::Thing>,
    /// Who sits where (seats.rs).
    pub seats: Vec<seats::Seat>,
    /// Which solids hang on a cable, in the order of `loads::RIGS`.
    pub slung: Vec<usize>,
    pub nav: nav::Nav,
}

impl Level {
    /// The solids without those ceilings: for whoever hangs or draws things on what is built.
    pub fn built(&self) -> &[Block] {
        &self.w[..self.soffits]
    }
}

/// The finished level. Built on first use, then shared.
pub fn level() -> &'static Level {
    static LEVEL: OnceLock<Level> = OnceLock::new();
    LEVEL.get_or_init(|| {
        let mut l = Level::default();
        approach(&mut l);
        grounds(&mut l);
        undercity(&mut l);
        headquarters(&mut l);
        homes::build(&mut l);
        // A warning light above every sealed gate.
        for s in outskirts::spans().iter().filter(|s| s.gate && !s.open) {
            let p = s.a - s.along() * 0.75 + V(0., 4.0, 0.);
            let room = V(11., 5., 11.);
            l.lamps.push(Lamp {
                p,
                color: 0xff5030,
                reach: 8.,
                power: 0.55,
                circuit: Circuit::Street,
                min: p - room,
                max: p + room,
                form: Form::Bulb,
                flicker: 0.,
            });
        }
        for (a, b) in outskirts::railings() {
            let half = V(0.04, 0., 0.04);
            l.solid(Kind::Rail, a - half, b + half + Y * 1.1);
        }
        l.w.extend(outskirts::solids());
        people(&mut l);
        homes::people(&mut l);
        westside::people(&mut l);
        eastside::people(&mut l);
        midway::people(&mut l);
        hearth::kindle(&mut l);
        motor::park(&mut l);
        plans::change(&mut l);
        backrooms::build(&mut l);
        airways::build(&mut l);
        loads::build(&mut l);
        latch::fit(&mut l);
        clutter::furnish(&mut l);
        backrooms::stock(&mut l);
        hearth::furnish(&mut l);
        leftovers::furnish(&mut l);
        l.seats = seats::assign(&l);
        // Whatever can be picked up lies on the highest thing below it.
        let supports: Vec<Block> = l.w.iter().copied().chain(l.things.iter().map(|t| t.bounds())).collect();
        for loot in &mut l.loot {
            let p = loot.p;
            let top = supports
                .iter()
                .filter(|b| (p.0 - b.p.0).abs() < b.h.0 && (p.2 - b.p.2).abs() < b.h.2)
                .map(|b| b.top())
                .filter(|top| (p.1 - 0.6..p.1 + 0.15).contains(top))
                .fold(f32::MIN, f32::max);
            if top > f32::MIN {
                loot.p.1 = top;
            }
        }
        l.soffits = l.w.len();
        plans::soffits::build(&mut l);
        plans::snapped::build(&mut l);
        l.nav = nav::Nav::build(&l.w);
        l
    })
}

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

/// Rectangle on a floor plan: [x0, x1, z0, z1].
type Rect = [f32; 4];

/// Split a rectangle into pieces that cover everything except the holes.
/// Both floors with shafts and walls with doorways are made this way.
fn cut(area: Rect, holes: &[Rect]) -> Vec<Rect> {
    let [u0, u1, v0, v1] = area;
    // Slice into horizontal strips at every hole edge. Inside one strip a hole
    // is either fully present or absent, which makes subtraction simple.
    let mut edges = vec![v0, v1];
    for h in holes {
        edges.extend([h[2], h[3]].into_iter().filter(|v| *v > v0 && *v < v1));
    }
    edges.sort_by(f32::total_cmp);
    edges.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let mut out: Vec<Rect> = Vec::new();
    for pair in edges.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let mid = (a + b) * 0.5;
        let mut gaps: Vec<_> = holes
            .iter()
            .filter(|h| h[2] < mid && h[3] > mid)
            .map(|h| (h[0].max(u0), h[1].min(u1)))
            .collect();
        gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut u = u0;
        for (from, to) in gaps.into_iter().chain([(u1, u1)]) {
            if from - u > 1e-3 {
                // Extend the piece from the previous strip when it lines up.
                match out
                    .iter_mut()
                    .find(|r| (r[3] - a).abs() < 1e-4 && r[0] == u && r[1] == from)
                {
                    Some(r) => r[3] = b,
                    None => out.push([u, from, a, b]),
                }
            }
            u = u.max(to);
        }
    }
    out
}

/// What closes an opening in a wall.
#[derive(Clone, Copy)]
enum Fill {
    Open,
    Glass,
    Vent,
    Door(Lock),
}
/// An opening, measured along the wall and up from its base.
#[derive(Clone, Copy)]
struct Hole {
    at: f32,
    w: f32,
    sill: f32,
    h: f32,
    fill: Fill,
}
fn gap(at: f32, w: f32, h: f32) -> Hole {
    Hole { at, w, sill: 0., h, fill: Fill::Open }
}
fn window(at: f32, w: f32, sill: f32, h: f32) -> Hole {
    Hole { at, w, sill, h, fill: Fill::Glass }
}
fn door(at: f32, lock: Lock) -> Hole {
    Hole { at, w: 1.6, sill: 0., h: 2.5, fill: Fill::Door(lock) }
}
/// Crawlspace behind a grille that breaks or opens from close by.
fn vent(at: f32) -> Hole {
    Hole { at, w: 1., sill: 0., h: 1.2, fill: Fill::Vent }
}

/// Opening above the ceiling ducts, where they pass through a wall. `grille`
/// closes it off with something that has to be pried open.
fn crawl(at: f32, grille: bool) -> Hole {
    let fill = if grille { Fill::Vent } else { Fill::Open };
    Hole { at, w: 1.2, sill: DECK, h: 1.3, fill }
}
/// Height above the floor of the walkable top of ducts, beams and trays. People
/// fit below, someone crouching fits above.
pub const DECK: f32 = 3.02;

/// Half the thickness of a banister, see `Level::banister`.
pub const BANISTER: f32 = 0.02;

impl Level {
    /// Something overhead that can be walked on, along X or Z between two
    /// points. `y` is the floor of the storey.
    fn overhead(&mut self, kind: Kind, y: f32, a: (f32, f32), b: (f32, f32)) {
        let (half, tall) = match kind {
            Kind::Duct => (0.6, 0.42),
            Kind::Beam => (0.2, 0.34),
            _ => (0.36, 0.12),
        };
        let along_x = (a.0 - b.0).abs() > (a.1 - b.1).abs();
        let wide = if along_x { V(0., 0., half) } else { V(half, 0., 0.) };
        let low = V(a.0.min(b.0), y + DECK - tall, a.1.min(b.1)) - wide;
        let high = V(a.0.max(b.0), y + DECK, a.1.max(b.1)) + wide;
        self.solid(kind, low, high);
    }
    /// Add a box from its lowest and highest corners.
    pub(crate) fn solid(&mut self, kind: Kind, a: V, b: V) -> usize {
        self.w.push(Block {
            p: (a + b) * 0.5,
            h: (b - a).abs() * 0.5,
            kind,
        });
        self.w.len() - 1
    }
    /// Furniture and machines: footprint centre, floor height, full size.
    fn put(&mut self, kind: Kind, x: f32, y: f32, z: f32, size: V) -> usize {
        self.solid(
            kind,
            V(x - size.0 / 2., y, z - size.2 / 2.),
            V(x + size.0 / 2., y + size.1, z + size.2 / 2.),
        )
    }
    /// A floor whose walking surface is at `y`, `t` thick, with holes.
    fn slab(&mut self, kind: Kind, area: Rect, y: f32, t: f32, holes: &[Rect]) {
        for [a, b, c, d] in cut(area, holes) {
            self.solid(kind, V(a, y - t, c), V(b, y, d));
        }
    }
    /// A wall along `axis` (X or Z) at the given cross position.
    #[allow(clippy::too_many_arguments)]
    fn wall(
        &mut self,
        kind: Kind,
        axis: V,
        at: f32,
        (from, to): (f32, f32),
        (y0, y1): (f32, f32),
        t: f32,
        circuit: Circuit,
        holes: &[Hole],
    ) {
        // `place` turns wall coordinates (along, across, up) into the world.
        let place = |u: f32, side: f32, y: f32| {
            if axis == X {
                V(u, y, at + side)
            } else {
                V(at + side, y, u)
            }
        };
        let rects: Vec<Rect> = holes
            .iter()
            .map(|h| {
                let base = y0 + h.sill;
                [h.at - h.w / 2., h.at + h.w / 2., base, base + h.h]
            })
            .collect();
        for [a, b, c, d] in cut([from, to, y0, y1], &rects) {
            self.solid(kind, place(a, -t / 2., c), place(b, t / 2., d));
        }
        for (hole, [a, b, c, d]) in holes.iter().zip(rects) {
            match hole.fill {
                Fill::Open => {}
                Fill::Glass => {
                    // Separate panes, so one shot does not clear a whole facade.
                    let n = ((b - a) / 2.6).ceil().max(1.);
                    for i in 0..n as usize {
                        let u = a + (b - a) * i as f32 / n;
                        let v = a + (b - a) * (i + 1) as f32 / n;
                        self.solid(Kind::Glass, place(u, -0.04, c), place(v, 0.04, d));
                    }
                }
                Fill::Vent => {
                    self.solid(Kind::Vent, place(a, -0.05, c), place(b, 0.05, d));
                }
                Fill::Door(lock) => {
                    let block = self.solid(Kind::Door, place(a, -0.06, c), place(b, 0.06, d));
                    self.doors.push(Door {
                        block,
                        shut: self.w[block],
                        slide: axis * (hole.w - 0.05),
                        open: 0.,
                        hold: 0.,
                        ours: false,
                        inner: O,
                        lock,
                        circuit,
                    });
                }
            }
        }
    }
    fn zone(&mut self, name: &'static str, r: Rect, y: (f32, f32), echo: f32, open: f32) {
        self.zones.push(Zone {
            name,
            min: V(r[0], y.0, r[2]),
            max: V(r[1], y.1, r[3]),
            echo,
            open,
        });
    }
    /// An evenly spaced grid of hanging lamps, confined to `r` between `y`.
    /// In bigger rooms some of them are broken or about to break.
    #[allow(clippy::too_many_arguments)]
    /// A shade of tin with a warm bulb, hung low over a place where somebody works. `floor` is
    /// the height of the floor below it.
    fn worklight(&mut self, p: V, floor: f32, room: Rect, circuit: Circuit) {
        let [x0, x1, z0, z1] = room;
        let (min, max) = (V(x0, floor - 0.3, z0), V(x1, floor + 4.8, z1));
        self.lamps.push(Lamp { p, color: 0xffb066, reach: 5.5, power: 0.62, circuit, min, max, form: Form::Shade, flicker: 0. });
    }
    fn lamps(
        &mut self,
        r: Rect,
        y: (f32, f32),
        (nx, nz): (usize, usize),
        color: u32,
        power: f32,
        reach: f32,
        circuit: Circuit,
    ) {
        for i in 0..nx {
            for j in 0..nz {
                let u = (i as f32 + 0.5) / nx as f32;
                let v = (j as f32 + 0.5) / nz as f32;
                // The one at the top of the atrium has to reach every storey.
                let tall = y.1 - y.0 > 9.;
                let p = V(
                    r[0] + (r[1] - r[0]) * u,
                    y.1 - if tall { 0.3 } else { HANG },
                    r[2] + (r[3] - r[2]) * v,
                );
                let form = match circuit {
                    _ if tall => Form::Bulb,
                    Circuit::Station | Circuit::Garden | Circuit::Penthouse | Circuit::Homes => Form::Shade,
                    _ => Form::Tube,
                };
                // A number that belongs to this spot decides the lamp's fate.
                let luck = chance((p.0 * 7. + p.2 * 131. + p.1 * 1009.) as i32 as u32);
                let spare = nx * nz >= 4;
                let lamp = Lamp {
                    p,
                    color,
                    reach,
                    power,
                    circuit,
                    // A little past the walls so their faces are lit too.
                    min: V(r[0] - 0.15, y.0 - 0.3, r[2] - 0.15),
                    max: V(r[1] + 0.15, y.1 + 0.2, r[3] + 0.15),
                    form,
                    // A whole number survives being packed for the graphics card (geometry.rs).
                    flicker: if luck > 0.86 { (luck * 40.).round() } else { 0. },
                };
                if spare && luck < 0.2 {
                    self.dead.push(lamp);
                } else {
                    self.lamps.push(lamp);
                }
            }
        }
    }
    fn device(&mut self, kind: Gadget, p: V, id: usize, circuit: Circuit) {
        self.devices.push(Device { p, kind, id, circuit });
    }
    fn item(&mut self, item: Item, x: f32, y: f32, z: f32, id: usize) {
        self.loot.push(Loot { p: V(x, y, z), item, id });
    }
    fn cam(&mut self, p: V, face: V, circuit: Circuit) {
        self.cams.push(Cam {
            p,
            face: face.unit(),
            off: 0.,
            mine: 0.,
            see: 0.,
            circuit,
            dead: false,
        });
    }
    /// One box of the approach: middle, upper side, middle, then its full size. Returns
    /// its number.
    fn stack(&mut self, x: f32, top: f32, z: f32, wide: f32, tall: f32, deep: f32) -> usize {
        self.w.push(Block { p: V(x, top - tall / 2., z), h: V(wide, tall, deep) * 0.5, kind: Kind::Stack });
        self.w.len() - 1
    }
    /// Lamps under the open sky of the approach: place, colour, reach, power, flicker.
    fn street_lamps(&mut self, lamps: &[(f32, f32, f32, u32, f32, f32, f32)]) {
        self.lamps.extend(lamps.iter().map(|&(x, y, z, color, reach, power, flicker)| Lamp {
            p: V(x, y, z),
            color,
            reach,
            power,
            circuit: Circuit::Street,
            min: V(-32., -1., -24.),
            max: V(32., 40., 25.),
            form: Form::Bulb,
            flicker,
        }));
    }
    /// What keeps people from walking off a flight of stairs sideways, or onto it halfway up.
    /// The same numbers as for `stairs`, and `out`, the side it stands on. Only its thickness
    /// tells that it is one: the handrail that belongs to it is drawn with the building.
    #[allow(clippy::too_many_arguments)]
    fn banister(&mut self, from: V, dir: V, out: V, width: f32, n: usize, rise: f32, run: f32) {
        const EACH: usize = 4;
        for i in (0..n).step_by(EACH) {
            let foot = from + out * (width * 0.5 - BANISTER);
            let (a, z) = (foot + dir * (i as f32 * run), foot + dir * ((i + EACH).min(n) as f32 * run));
            let (low, high) = (rise * (i + 1) as f32, rise * (i + EACH).min(n) as f32 + 0.95);
            let thick = out.abs() * BANISTER;
            let (p, q) = (V(a.0.min(z.0), a.1, a.2.min(z.2)), V(a.0.max(z.0), a.1, a.2.max(z.2)));
            self.solid(Kind::Rail, p - thick + Y * low, q + thick + Y * high);
        }
    }
    /// A straight flight of stairs climbing towards `dir` (a unit axis).
    /// `from` is the middle of the front edge of the lowest tread.
    fn stairs(&mut self, kind: Kind, from: V, dir: V, width: f32, n: usize, rise: f32, run: f32) {
        let side = V(dir.2.abs(), 0., dir.0.abs());
        for i in 0..n {
            let near = from + dir * (i as f32 * run) + Y * (rise * (i + 1) as f32);
            let c = near + dir * (run * 0.5) - Y * 0.16;
            self.w.push(Block {
                p: c,
                h: dir.abs() * (run * 0.5) + side * (width * 0.5) + Y * 0.16,
                kind,
            });
        }
    }
}

// ---------------------------------------------------------------------------
// The original approach: street, cooling stacks and terrace
// ---------------------------------------------------------------------------

/// The middle: the street, the hanging decks and the terrace with the vault. What stands
/// left and right of it is in westside.rs and eastside.rs, the foot of the terrace with
/// the underpass and the footbridge in midway.rs.
fn approach(l: &mut Level) {
    use Kind::*;
    l.stack(0., 0., 0., 42., 2., 48.);
    l.w[0].kind = Ground;
    // The terrace: its foundation, and what rests on the walls of the underpass.
    l.stack(0., 0., -16., 11., 8., 10.);
    l.stack(0., 20., -16., 11., 20. - midway::HEAD, 10.);
    // The vault: a whole wall that sinks into the terrace when it opens.
    let vault = l.stack(0., 26., -20.8, 11., 6., 0.4);
    l.w[vault].kind = Vault;
    for s in [-1., 1.] {
        l.stack(s * 5., 26., -19., 0.55, 6., 3.);
        l.stack(s * 3., 22., -16., 1.1, 2., 1.1);
        l.stack(s * 3., 2.5, 6., 2., 2.5, 2.);
    }
    l.stack(0., 26., -17., 11., 0.45, 8.);
    // Suspended express route
    l.stack(0., 4., 10., 5., 0.5, 4.);
    l.stack(0., 8., 4., 5., 0.5, 4.);
    l.stack(0., 12., 0., 10., 0.5, 3.);
    l.stack(-2., 16., -6., 5., 0.5, 4.);
    l.stack(3., 18., -9., 4., 0.5, 3.);
    l.stack(10., 16., -9., 4., 0.5, 3.);
    l.doors.push(self::Door {
        block: vault,
        shut: l.w[vault],
        slide: Y * -5.9,
        open: 0.,
        hold: 0.,
        ours: false,
        inner: O,
        lock: Lock::Sealed,
        circuit: Circuit::Garden,
    });
    l.w.extend(PROPS.map(|(kind, foot)| Block {
        kind: Prop,
        ..bounds(foot, kind.half())
    }));
    l.boxes.extend([
        V(3.7, 0., 12.),
        V(-1., 4., 10.),
        V(1., 12., 0.),
        V(-2., 16., -6.),
        V(2., 20., -13.),
    ]);
    for (p, face) in [
        (V(-5., 5., 8.), V(0.6, -0.8, 0.5)),
        (V(5., 15., 0.), V(-0.8, -0.7, 0.2)),
        (V(-4., 24., -14.), V(0.5, -0.8, 0.4)),
    ] {
        l.cam(p, face, Circuit::Street);
    }
    for (x, y, z, item, id) in [
        (-2., 0., 17., Item::Credits, 0),
        (0., 4., 11., Item::Credits, 0),
        (0., 8., 4., Item::Supplies, 0),
        (-2., 16., -5., Item::Intel, 0),
        (0., 0., -3., Item::Shard, 0),
    ] {
        l.item(item, x, y, z, id);
    }
    l.zone("MERIDIAN APPROACH", [-21., 21., -24., 24.], (-0.5, 60.), 0.35, 1.);
    // Pools of light with darkness in between: work lamps below the decks.
    l.street_lamps(&[
        (0., 3.25, 10., 0xffa04a, 8.5, 0.75, 0.),
        (0., 7.3, 4., 0xffa04a, 7., 0.5, 0.),
        (0., 11.3, 0., 0xffa04a, 7., 0.45, 0.),
        (0., 22.6, -12.3, 0xff2a62, 9., 0.6, 0.),
    ]);
    westside::build(l);
    eastside::build(l);
    midway::build(l);
}

// ---------------------------------------------------------------------------
// Streets around the HQ
// ---------------------------------------------------------------------------

/// Opening in the west alley where the station stairs go down.
const STAIRHEAD: Rect = [-28., -25., 0.5, 12.5];

fn grounds(l: &mut Level) {
    use Kind::*;
    let street = Circuit::Street;
    l.slab(Ground, [-21., 21., -34., -24.], 0., 1., &[]);
    l.slab(Ground, [-30., -21., -34., 24.], 0., 1., &[STAIRHEAD]);
    l.slab(Ground, [-30., -18., -72., -34.], 0., 1., &[]);
    l.slab(Ground, [21., 31., -34., 24.], 0., 1., &[]);
    l.slab(Ground, [18., 31., -72., -34.], 0., 1., &[]);
    l.zone("FORECOURT", [-21., 21., -34., -24.], (-0.5, 60.), 0.4, 1.);
    l.zone("WEST ALLEY", [-31., -18., -72., 24.], (-0.5, 60.), 0.5, 1.);
    l.zone("NIGHT MARKET", [18., 32., -72., 24.], (-0.5, 60.), 0.4, 1.);

    // Forecourt: staggered barriers give cover on the way to the front doors.
    for (x, z) in [(-9., -27.), (-4., -29.5), (4., -27.), (9., -29.5), (-14., -30.), (14., -30.)] {
        l.put(Concrete, x, 0., z, V(2.6, 1., 0.6));
    }
    for x in [-7.5, 7.5] {
        l.put(Planter, x, 0., -32.4, V(3., 0.7, 1.1));
    }
    for x in [-16., -5., 5., 16.] {
        l.lamps.push(Lamp {
            p: V(x, 5.6, -28.4),
            color: 0xbfe0ff,
            reach: 11.,
            power: 1.1,
            circuit: street,
            min: V(-31., -1., -34.2),
            max: V(31., 9., -20.),
            form: Form::Bulb,
            flicker: 0.,
        });
        // Post with an arm that holds the lamp out over the forecourt.
        l.put(Steel, x, 0., -29., V(0.16, 5.84, 0.16));
        l.put(Steel, x, 5.76, -28.65, V(0.08, 0.08, 0.7));
    }
    l.cam(V(-6., 4.6, -33.6), V(0.5, -0.6, 1.), street);
    l.cam(V(6., 4.6, -33.6), V(-0.5, -0.6, 1.), street);

    // Stairhead parapets. The south end stays open.
    let [x0, x1, z0, z1] = STAIRHEAD;
    l.solid(Concrete, V(x0 - 0.3, 0., z0 - 0.3), V(x0, 1., z1));
    l.solid(Concrete, V(x1, 0., z0 - 0.3), V(x1 + 0.3, 1., z1));
    l.solid(Concrete, V(x0, 0., z0 - 0.3), V(x1, 1., z0));
    for (x, z, size) in [
        (-22.4, 19., V(1.8, 1.3, 3.)),
        (-29., 20., V(1.4, 1.3, 2.6)),
        (-21.42, -7.9, V(1.6, 1.3, 3.)),
        (-28.8, -18., V(1.8, 2.4, 4.)),
        (-20., -60., V(1.6, 1.3, 3.)),
        (-28.6, -60.5, V(2., 2.4, 5.)),
    ] {
        l.put(Machine, x, 0., z, size);
    }
    for (x, z, color) in [
        (-25.5, 16., 0xffa14d),
        (-25.5, -12., 0x4fe3ff),
        (-24., -42., 0xffa14d),
        (-24., -62., 0xff3f7f),
    ] {
        l.lamps.push(Lamp {
            p: V(x, 4.2, z),
            color,
            reach: 10.,
            power: 0.8,
            circuit: street,
            min: V(-31., -6.2, z - 12.),
            max: V(if z < -34. { -17.9 } else { -13. }, 8., z + 12.),
            form: Form::Bulb,
            flicker: 0.,
        });
    }

    // Night market: stalls with awnings, crates and people.
    for (i, z) in [16., 10., 4., -2., -8., -14.].into_iter().enumerate() {
        let x = if i % 2 == 0 { 28.6 } else { 23.6 };
        l.put(Stall, x, 0., z, V(1.4, 1., 3.2));
        l.put(Steel, x, 2.5, z, V(2.6, 0.1, 3.8));
        l.lamps.push(Lamp {
            p: V(x, 2.35, z),
            color: [0xffc27a, 0xff4f8e, 0x63e8ff][i % 3],
            reach: 6.5,
            power: 0.9,
            circuit: street,
            min: V(20.8, -0.2, z - 7.),
            max: V(31.2, 2.7, z + 7.),
            form: Form::Bulb,
            flicker: 0.,
        });
    }
    l.item(Item::Credits, 28.6, 1., 15., 0);
    l.item(Item::Credits, 23.6, 1., -2.6, 0);
    l.item(Item::Ammo, 28.6, 1., -8.8, 0);
    l.item(Item::Note, 29.6, 0., -17., 9);

    // Somebody's appointment, left between the candles (guest.rs).
    l.item(Item::Pass, guest::CARD.0, 0., guest::CARD.2, 0);

    // East scaffolding: a climb to the roof that needs no Flux at all.
    for i in 0..10 {
        let y = 2.5 * (i + 1) as f32;
        let z = if i % 2 == 0 { -40. } else { -43.4 };
        l.solid(Grid, V(18.2, y - 0.12, z - 1.6), V(20.6, y, z + 1.6));
    }
    for z in [-38.3, -41.7, -45.1] {
        l.put(Steel, 20.5, 0., z, V(0.14, 26., 0.14));
    }
    l.item(Item::Blueprint, 19.9, 25., -44.6, 0);
    // On top of the duct above the meeting room, for those who travel up there.
    l.item(Item::Blueprint, 16.2, 8.02, -57.4, 0);
    // West gondola for the window cleaners. It never stops moving.
    let block = l.solid(Lift, V(-20.4, 0.85, -53.6), V(-18.35, 1., -50.4));
    l.lifts.push(self::Lift {
        block,
        stops: vec![1., 25.],
        goal: 1,
        wait: 3.,
        auto: true,
        circuit: street,
    });
}

// ---------------------------------------------------------------------------
// Station, maintenance corridor and generator hall
// ---------------------------------------------------------------------------

fn undercity(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Station;
    let y = UNDER;
    // Stairs from the alley: 24 steps of 25 cm.
    l.stairs(Concrete, V(-26.5, y, 0.5), Z, 2.9, 24, 0.25, 0.5);
    l.wall(Brick, Z, -28.15, (0.3, 13.), (y, -0.02), 0.3, c, &[]);
    l.wall(Brick, Z, -24.85, (0.3, 13.), (y, -0.02), 0.3, c, &[]);

    // Station hall: a wide platform and a flooded track, with a tunnel at either end. It stays
    // west of x = -19 because the cooling stacks reach far below street level. The floors, the
    // columns, the track and the carriage are in rooms/plan_under.rs.
    l.slab(Concrete, [-38., -30., -30., 0.5], -0.6, 0.4, &[]);
    l.pools.push((V(-24.4, -7.2, -39.6), V(-19.2, plans::under::FLOOD, 12.6)));
    l.wall(Brick, Z, -38., (-30., 0.5), (y, -1.), 0.4, c, &[]);
    l.wall(Brick, Z, -19., (-30., 0.5), (-7.2, -1.), 0.4, c, &[]);
    l.wall(Brick, X, 0.5, (-38., -28.), (y, -1.), 0.4, c, &[]);
    // The openings of the tunnels, 4.65 m high.
    let portal = gap(-21.6, 4.8, 4.65);
    l.wall(Brick, X, 0.5, (-25., -19.), (-7.2, -1.), 0.4, c, &[portal]);
    l.wall(Brick, X, -30., (-38., -19.), (-7.2, -1.), 0.4, c, &[
        // The base of this wall is the track bed, 1.2 m below the platform.
        Hole { at: -26., w: 1.6, sill: 1.2, h: 2.5, fill: Fill::Door(Lock::Free) },
        gap(-21.55, 4.7, 4.65),
    ]);
    l.item(Item::Shard, -22.2, -6.1, -20.2, 0);
    l.item(Item::Note, -22.2, -6.1, -8., 0);
    // Somebody hid this where only a climber finds it.
    l.item(Item::Blueprint, -22.2, -3.5, -13., 0);
    l.item(Item::Credits, -36.6, y, -28., 0);
    l.item(Item::Supplies, -36.8, y, -1., 0);
    // Someone lives here now.
    l.put(Bed, -36.8, y, -5., V(1., 0.4, 2.));
    l.zone("MERIDIAN STATION", [-38., -19., -30., 13.], (-9., -1.), 0.9, 0.06);
    l.lamps([-38., -25., -30., 0.5], (-8., -1.4), (2, 3), 0xffa85c, 0.8, 9.5, c);
    l.lamps.push(Lamp {
        p: V(-19.4, -2., -15.),
        color: 0xff4436,
        reach: 11.,
        power: 0.7,
        circuit: c,
        min: V(-25.2, -8., -30.),
        max: V(-18.8, -1., 0.5),
        form: Form::Bulb,
        flicker: 0.,
    });

    // Maintenance corridor: north, then east under the yard. Its floor is in rooms/plan_works.rs.
    l.wall(Brick, Z, -28., (-44., -30.), (y, -1.), 0.3, c, &[]);
    l.wall(Brick, Z, -24., (-40., -30.), (y, -1.), 0.3, c, &[]);
    l.wall(Brick, X, -44., (-28., -18.), (y, -1.), 0.3, c, &[]);
    l.wall(Brick, X, -40., (-24., -18.), (y, -1.), 0.3, c, &[]);
    for z in [-33., -37.] {
        l.solid(Pipe, V(-27.8, -2.4, z), V(-24.2, -2.1, z + 0.3));
    }
    l.zone("MAINTENANCE", [-28., -18., -44., -30.], (-7., -1.), 0.5, 0.);
    l.item(Item::Cell, -27.2, y, -43., 0);

    // Between the station stairs and the tunnel there is masonry, not a hollow to Glitch into.
    l.solid(Concrete, V(-25., -7.2, 0.7), V(-24.25, -6.02, 12.9));

    // Generator hall. The floor, the turbines, the sump and the cabin are in rooms/plan_under.rs.
    l.pools.push((V(6., -7.2, -44.), V(11., -6.62, -38.)));
    l.wall(Concrete, Z, -18., (-56., -36.), (y, -0.1), 0.4, c, &[door(-42., Lock::Staff)]);
    l.wall(Concrete, Z, 12., (-56., -36.), (y, -0.1), 0.4, c, &[door(-54., Lock::Free)]);
    l.wall(Concrete, X, -36., (-18., 12.), (y, -0.1), 0.4, c, &[]);
    l.wall(Concrete, X, -56., (-18., 12.), (y, -0.1), 0.4, c, &[door(-15., Lock::Staff)]);
    l.put(Machine, -16.6, y, -44.2, V(1.6, 1.3, 1.4));
    l.device(Gadget::Generator, V(3.6, y + 1.2, -36.4), 0, c);
    l.device(Gadget::Breaker, V(-17.7, y + 1.3, -38.), 0, c);
    l.item(Item::Ammo, -16.8, -3.2, -54., 0);
    l.item(Item::Shard, -16.8, -3.2, -47., 0);
    l.item(Item::Note, -4.4, y, -36.8, 1);
    l.zone("GENERATOR HALL", [-18., 12., -56., -36.], (-7.2, -0.1), 0.8, 0.);
    l.lamps([-18., 12., -56., -36.], (-7., -0.4), (3, 2), 0xffc58a, 0.95, 11., c);
    l.cam(V(11.6, -1.2, -55.6), V(-1., -0.5, 0.8), c);

    // Lobbies in front of the stairs and the lift at this depth.
    l.slab(Concrete, [-18., -12., -70., -56.], y, 0.4, &[]);
    l.wall(Concrete, Z, -18., (-70., -56.), (y, -0.1), 0.3, c, &[]);
    l.wall(Concrete, Z, -12., (-70., -56.), (y, -0.1), 0.3, c, &[]);
    l.wall(Concrete, X, -70., (-18., -12.), (y, -0.1), 0.3, c, &[]);
    l.slab(Concrete, [12., 18., -70., -52.], y, 0.4, &[]);
    l.wall(Concrete, Z, 18., (-70., -52.), (y, -0.1), 0.3, c, &[]);
    l.wall(Concrete, Z, 12., (-70., -56.), (y, -0.1), 0.3, c, &[]);
    l.wall(Concrete, X, -52., (12., 18.), (y, -0.1), 0.3, c, &[]);
    l.wall(Concrete, X, -70., (12., 18.), (y, -0.1), 0.3, c, &[]);
    l.lamps([-18., -12., -62., -56.], (-6.2, -0.4), (1, 1), 0xffc58a, 0.7, 7., c);
    l.lamps([12., 18., -66., -52.], (-6.2, -0.4), (1, 1), 0xffc58a, 0.8, 9., c);
    l.zone("SERVICE LOBBY", [-18., 18., -70., -52.], (-7., -0.1), 0.5, 0.);
}

// ---------------------------------------------------------------------------
// Voss Neural Systems headquarters
// ---------------------------------------------------------------------------

const ATRIUM: Rect = [-6., 6., -58., -46.];
/// Floor openings for the stairwell and the lift, repeated on every storey.
const STAIRWELL: Rect = [-17.85, -12.15, -69.85, -64.];
const SHAFT: Rect = [14.1, 17.9, -69.85, -66.];
const CIRCUIT: [Circuit; 6] = [
    Circuit::Lobby,
    Circuit::Offices,
    Circuit::Labs,
    Circuit::Archive,
    Circuit::Garden,
    Circuit::Penthouse,
];

fn headquarters(l: &mut Level) {
    use Kind::*;
    shell(l);
    lobby(l);
    offices(l);
    labs(l);
    archive(l);
    garden(l);
    penthouse(l);
    ceilings(l);

    // The Memory Tree: a column of light through the atrium. Its rings make a
    // ladder of Glitch landings between the storeys.
    l.put(Core, 0., 0.3, -52., V(1.3, 19.2, 1.3));
    for y in [3.2, 7.6, 12.6, 17.6] {
        l.slab(Steel, [-2.2, 2.2, -54.2, -49.8], y, 0.3, &[[-0.65, 0.65, -52.65, -51.35]]);
    }
}

/// Everything the storeys share: slabs, outer walls, stairs, lift, balconies.
fn shell(l: &mut Level) {
    use Kind::*;
    let finish = [Marble, Carpet, Tile, Grid, Wood, Concrete];
    for (i, &y) in FLOOR.iter().enumerate() {
        let c = CIRCUIT[i];
        // Each slab juts 70 cm out of the south face: ledges for the climb.
        let kind = if i == 3 { Steel } else { finish[i] };
        let mut holes = vec![STAIRWELL, SHAFT];
        if i > 0 {
            holes.push(ATRIUM);
        }
        if i == 5 {
            // The lift stops at the garden, so the roof is closed over it.
            holes.remove(1);
        }
        // The shafts of the ventilation. The one in the atrium needs no opening.
        if i <= 4 {
            holes.extend(airways::RISERS.iter().filter(|r| !r.cage).map(|r| r.hole()));
        }
        l.slab(kind, [-18., 18., -70., -33.3], y, 0.4, &holes);
        if i == 5 {
            break;
        }
        let top = FLOOR[i + 1] - 0.4;
        let span = (y, top);
        // South face: mostly glass. The ground floor has the main doors, the
        // garden level opens onto the bridge.
        let mut south = vec![
            window(-13., 7., 0.5, 3.2),
            window(-5.6, 4.6, 0.5, 3.2),
            window(5.6, 4.6, 0.5, 3.2),
            window(13., 7., 0.5, 3.2),
        ];
        match i {
            0 => south.extend([-1., 1.].map(|x| Hole { w: 1.9, h: 2.9, ..door(x, Lock::Free) })),
            4 => south.push(Hole { w: 2.4, h: 2.9, ..door(0., Lock::Staff) }),
            _ => south.push(window(0., 3.8, 0.5, 3.2)),
        }
        l.wall(Panel, X, -34., (-18., 18.), span, 0.3, c, &south);
        l.wall(Concrete, X, -70., (-18., 18.), span, 0.3, c, &[window(1., 4., 1., 2.)]);
        // The gondola and the scaffolding pass the windows in these two walls.
        l.wall(Concrete, Z, -18., (-70., -34.), span, 0.3, c, &[
            window(-52., 5., 0.9, 2.4),
            window(-40., 5., 0.9, 2.4),
        ]);
        l.wall(Concrete, Z, 18., (-70., -34.), span, 0.3, c, &[
            window(-52., 5., 0.9, 2.4),
            window(-41.6, 5.4, 0.5, 2.8),
        ]);
        // Wall between the north corridor and the rooms behind it.
        l.wall(Panel, X, -62., (-18., 14.), span, 0.2, c, &[
            door(-15., if i == 4 { Lock::Staff } else { Lock::Free }),
            door(-8., if i == 2 { Lock::Sealed } else { Lock::Staff }),
            door(1., Lock::Free),
            door(10., Lock::Free),
            crawl(12.4, true),
        ]);
        for x in [-12., -4., 6., 14.] {
            l.wall(Panel, Z, x, (-70., -62.), span, 0.2, c, if x == -4. {
                &[Hole { at: -67., w: 1., sill: 0., h: 1.2, fill: Fill::Vent }]
            } else {
                &[]
            });
        }
        // Lift front. The shaft door only opens while the cab is here.
        l.wall(Steel, X, -66., (14., 18.), span, 0.2, c, &[door(16., Lock::Shaft)]);
        l.device(Gadget::Lift, V(14.7, y + 1.3, -65.8), 0, c);
        // Balcony rails around the atrium.
        if i > 0 {
            let [a, b, s, n] = ATRIUM;
            for (p, q) in [
                (V(a, y, s - 0.03), V(b, y + 1.1, s + 0.03)),
                (V(a, y, n - 0.03), V(b, y + 1.1, n + 0.03)),
                (V(a - 0.03, y, s), V(a + 0.03, y + 1.1, n)),
                (V(b - 0.03, y, s), V(b + 0.03, y + 1.1, n)),
            ] {
                l.solid(Rail, p, q);
            }
        }
        // Lighting for the shared spaces.
        let tint = [0xf2f6ff, 0xe8f1ff, 0xdff2ff, 0x59d6ff, 0xfff0d6][i];
        let level = [1.0, 0.95, 1.15, 0.6, 0.85][i];
        l.lamps([-9., 9., -61.8, -58.], span, (3, 1), tint, level * 0.9, 8., c);
        l.lamps([-18., -9., -61.8, -58.], span, (1, 1), tint, level * 0.8, 7., c);
        l.lamps([9., 18., -65.9, -58.], span, (1, 1), tint, level * 0.8, 8., c);
        // Out of the corridor wall and in front of the lift.
        l.lamps.last_mut().unwrap().p.0 = 15.4;
        // Over the landing by the stairwell door.
        l.lamps([-17.9, -12.1, -64., -62.], span, (1, 1), 0xd5e4ff, 0.7, 8., c);
        for x in [-7.5, 7.5] {
            l.lamps([x - 1.5, x + 1.5, -58., -46.], span, (1, 2), tint, level * 0.7, 7., c);
        }
        for (r, n) in [([-12., -4., -69.9, -62.], 0), ([-4., 6., -69.9, -62.], 1), ([6., 14., -69.9, -62.], 2)] {
            // Leave the sealed lab dark apart from its own light.
            if !(i == 2 && n == 0) {
                l.lamps(r, span, (1, 1), tint, 0.85, 8.5, c);
            }
        }
        l.zone(
            ["LOBBY", "OFFICES", "NEURAL LABS", "ARCHIVE", "EXECUTIVE GARDENS"][i],
            [-18., 18., -70., -34.],
            (y - 0.2, top + 0.2),
            [0.75, 0.35, 0.4, 0.55, 0.5][i],
            0.04,
        );
    }

    // Stairwell from the undercity to the roof. Two flights per storey with a
    // half landing against the north wall and a concrete spine between them.
    let levels: Vec<f32> = [UNDER].into_iter().chain(FLOOR).collect();
    for pair in levels.windows(2) {
        let (y, next) = (pair[0], pair[1]);
        let rise = (next - y) / 20.;
        l.stairs(Concrete, V(-16.4, y, -64.), Z * -1., 2.6, 10, rise, 0.35);
        let half = y + rise * 10.;
        l.solid(Concrete, V(-17.85, half - 0.3, -69.85), V(-12.15, half, -67.5));
        l.stairs(Concrete, V(-13.6, half, -67.5), Z, 2.6, 10, rise, 0.35);
        // A bulkhead lamp on the north wall of every half landing. The ceiling
        // lamp does not reach below the flights.
        let floor = FLOOR.iter().position(|f| *f == y);
        l.lamps.push(Lamp {
            p: V(-15., half + 2.05, -69.55),
            color: 0xd5e4ff,
            reach: 7.5,
            power: 0.75,
            circuit: floor.map_or(Circuit::Station, |i| CIRCUIT[i]),
            min: V(-18.1, y - 0.3, -70.1),
            max: V(-11.9, next + 1.2, -61.9),
            form: Form::Bulb,
            flicker: 0.,
        });
    }
    l.solid(Concrete, V(-15.08, UNDER, -67.4), V(-14.92, 25., -64.2));
    l.wall(Concrete, X, -62., (-18., -12.), (UNDER, -0.1), 0.2, Circuit::Station, &[
        door(-15., Lock::Free),
    ]);

    // Lift shaft and cab.
    l.wall(Steel, X, -66., (14., 18.), (UNDER, -0.1), 0.2, Circuit::Station, &[
        door(16., Lock::Shaft),
    ]);
    l.wall(Steel, Z, 14., (-70., -66.), (UNDER, -0.1), 0.2, Circuit::Station, &[]);
    l.device(Gadget::Lift, V(14.7, UNDER + 1.3, -65.8), 0, Circuit::Station);
    let block = l.solid(Lift, V(14.2, 0.1, -69.8), V(17.8, 0.3, -66.12));
    l.lifts.insert(0, self::Lift {
        block,
        stops: vec![UNDER, 0.3, 5., 10., 15., 20.],
        goal: 1,
        wait: 0.,
        auto: false,
        circuit: Circuit::Lobby,
    });
}

/// The layer above everyone's heads. Ducts, girders and cable trays run through
/// all storeys at the same height, over guards and through walls. A Glitch or a
/// jump with a pull-up gets the player there, and patrols rarely look up.
///
/// Every storey has the same skeleton: one line along the windows, one along
/// the inner wall, crossings between them, a branch into the rooms on either
/// side and one over the north corridor.
fn ceilings(l: &mut Level) {
    use Kind::*;
    let (windows, inner, corridor) = (-35.1, -44.9, -61.35);
    for (i, &y) in FLOOR[..5].iter().enumerate() {
        // Which kind of line runs where, by storey.
        let (first, second, cross) = [
            (Duct, Duct, Beam),
            (Tray, Duct, Tray),
            (Duct, Duct, Duct),
            (Tray, Tray, Tray),
            (Beam, Beam, Beam),
        ][i];
        l.overhead(first, y, (-17.8, windows), (17.8, windows));
        l.overhead(second, y, (-17.8, inner), (17.8, inner));
        for x in [-9., 0., 9.] {
            l.overhead(cross, y, (x, windows), (x, inner));
        }
        // Into the west and east rooms and out into the corridor.
        for x in WINGS[i] {
            l.overhead(Duct, y, (x, inner), (x, corridor));
        }
        l.overhead(Duct, y, (-11.7, corridor), (13.7, corridor));
        // Over the galleries on both sides of the atrium.
        for x in [-8.4, 8.4] {
            l.overhead(cross, y, (x, inner), (x, corridor));
        }
        // From the corridor into the store room in the north-east.
        l.overhead(Duct, y, (12.4, corridor), (12.4, -69.));
    }
    // Penthouse: bare girders under a high ceiling, meeting below the skylight.
    let y = FLOOR[5];
    for z in [-44.5, -49.5, -54.5] {
        l.overhead(Beam, y, (-10.8, z), (10.8, z));
    }
    for x in [-5.2, 5.2] {
        l.overhead(Beam, y, (x, -42.2), (x, -58.));
    }
    // Station: girders below the vault, and the old signal bridge.
    for x in [-36.2, -26.6] {
        l.overhead(Beam, UNDER, (x, -29.8), (x, 0.3));
    }
    for z in [-28., -20., -10.] {
        l.overhead(Tray, UNDER, (-37.8, z), (-19.2, z));
    }
    // Generator hall: ducts over both turbines and a crane girder between them.
    for z in [-38.2, -53.6] {
        l.overhead(Duct, UNDER, (-15.4, z), (11.6, z));
    }
    for x in [-14.6, -5., 4.6] {
        l.overhead(Beam, UNDER, (x, -36.2), (x, -55.8));
    }
}
/// Where the ducts enter the west and the east rooms, by storey.
const WINGS: [[f32; 2]; 5] = [[-16.2, 13.4], [-16.2, 16.2], [-9.75, 16.2], [-16.2, 11.], [-16.2, 16.2]];

/// L0. Public lobby, security office and cafe.
fn lobby(l: &mut Level) {
    use Kind::*;
    let (y, top, c) = (0.3, 4.6, Circuit::Lobby);
    let span = (y, top);
    for x in [-12., -6.6, 6.6, 12.] {
        l.put(Marble, x, y, -40., V(0.8, 4.3, 0.8));
    }
    // Reception: a raised front that visitors lean on, and a desk behind it. In front of it
    // the gates. Everything around them is in rooms/plan_lobby.rs.
    l.put(Desk, 0., y, -43.34, V(5.6, 1.12, 0.38));
    l.put(Desk, 0., y, -43.84, V(5., 0.76, 0.62));
    for x in [-2.6, -0.9, 0.9, 2.6] {
        l.put(Machine, x, y, -37.4, V(0.26, 1.02, 1.6));
    }
    for x in [-15.5, 15.5] {
        l.put(Planter, x, y, -36., V(3., 0.6, 1.2));
    }
    // Clients wait on leather. The western corner leaves room for the ventilation shaft (airways.rs).
    for (x, z) in [(-15.5, -40.5), (-15.2, -43.5)] {
        l.put(Seat, x, y, z, V(1.85, 0.7, 0.85));
    }
    l.lamps([-18., 18., -46., -34.], span, (4, 2), 0xf2f6ff, 1., 9., c);
    l.lamps([-6., 6., -58., -46.], (y, 24.6), (1, 1), 0x9fdcff, 1.2, 16., c);
    l.cam(V(0., 2.75, -44.3), V(0., -0.25, 1.), c);
    l.cam(V(8.9, 2.75, -60.7), V(-1., -0.25, 0.2), c);

    // Security office (west). Its terminal runs every camera in the building.
    l.wall(Panel, X, -46., (-18., -9.), span, 0.2, c, &[door(-12., Lock::Staff), crawl(-16.2, true)]);
    l.wall(Panel, X, -58., (-18., -9.), span, 0.2, c, &[vent(-16.), crawl(-16.2, true)]);
    l.wall(Panel, Z, -9., (-58., -46.), span, 0.2, c, &[window(-52., 5., 1., 1.8)]);
    l.put(Desk, -16.8, y, -52., V(1., 0.8, 4.));
    l.put(Rack, -17.2, y, -47.4, V(1., 2.2, 1.6));
    l.put(Rack, -10., y, -57.4, V(1.6, 2.2, 0.8));
    l.device(Gadget::Surveillance, V(-16.8, y + 1., -52.), 0, c);
    l.item(Item::Ammo, -10., y, -47.2, 0);
    l.item(Item::Card, -16.6, y + 0.8, -50.6, 0);
    l.lamps([-18., -9., -58., -46.], span, (1, 2), 0xbfe3ff, 0.8, 8., c);

    // Cafe (east), open to the atrium.
    l.wall(Panel, Z, 9., (-58., -46.), span, 0.2, c, &[gap(-52., 6., 3.2)]);
    l.wall(Panel, X, -46., (9., 18.), span, 0.2, c, &[gap(13., 3., 3.), crawl(13.4, false)]);
    l.wall(Panel, X, -58., (9., 18.), span, 0.2, c, &[vent(16.), crawl(13.4, false)]);
    l.put(Desk, 16.4, y, -55., V(1., 1.1, 4.4));
    for (x, z) in [(12., -49.), (15., -49.), (12., -53.)] {
        l.put(Desk, x, y, z, V(1., 0.75, 1.));
        l.put(Seat, x - 0.9, y, z, V(0.5, 0.45, 0.5));
        l.put(Seat, x + 0.9, y, z, V(0.5, 0.45, 0.5));
    }
    l.item(Item::Supplies, 17.2, y, -57.2, 0);
    l.item(Item::Credits, 12., y + 0.75, -49., 0);
    l.lamps([9., 18., -58., -46.], span, (2, 2), 0xffd9a3, 0.75, 7., c);

    // Behind the north corridor: breaker room, lockers, loading bay.
    l.device(Gadget::Breaker, V(-11.7, y + 1.3, -66.), 0, c);
    l.put(Machine, -6., y, -69., V(3., 2., 1.2));
    for x in [-2.6, -1.2, 3.4, 4.8] {
        l.put(Rack, x, y, -69.3, V(1.2, 2.1, 0.7));
    }
    l.put(Seat, 1., y, -66.4, V(2.6, 0.45, 0.6));
    // Somewhere to wash your hands, with a mirror over it and a light over that.
    l.w.push(TROUGH);
    l.lamps.push(Lamp {
        p: V(5.68, 2.5, TROUGH.p.2),
        color: 0xe2f1ff,
        reach: 4.5,
        power: 0.5,
        circuit: c,
        // Wider along Z, so the tube hangs along the mirror.
        min: V(-0.6, y - 0.3, -70.2),
        max: V(6.1, y + 4.8, -61.9),
        form: Form::Tube,
        flicker: 0.,
    });
    // Whoever repairs the pumps wants to see the colour of a wire, and whoever unloads a truck
    // what is written on a box.
    l.worklight(V(-10.6, y + 2.25, -68.9), y, [-12.2, -3.8, -70.2, -61.9], c);
    l.worklight(V(12.9, y + 2.5, -63.7), y, [5.9, 14.1, -70.2, -61.9], c);
    l.item(Item::Credits, 1., y + 0.45, -66.4, 0);
    l.item(Item::Note, 4.6, y, -68., 2);
    l.boxes.extend([V(8., y, -68.), V(9.3, y, -68.2), V(12., y, -64.5)]);
    l.item(Item::Ammo, 12.8, y, -69., 0);
}

/// The washing trough in the staff lockers. looking_glass.rs draws it.
pub const TROUGH: Block = Block { p: V(5.66, 0.74, -66.), h: V(0.24, 0.44, 1.), kind: Kind::Prop };

/// L1. Open-plan desks, records room and a glass meeting room.
fn offices(l: &mut Level) {
    use Kind::*;
    let (y, top, c) = (5., 9.6, Circuit::Offices);
    let span = (y, top);
    for x in [-14.5, -9.5, 9.5, 14.5] {
        for z in [-43., -37.5] {
            l.put(Desk, x, y, z, V(2., 0.75, 0.9));
            l.put(Panel, x, y, z + 0.6, V(2.4, 1.4, 0.08));
            l.put(Seat, x, y, z - 0.9, V(0.55, 0.5, 0.55));
        }
    }
    l.put(Desk, 0., y, -40., V(3.6, 0.75, 1.4));
    l.put(Planter, -4.6, y, -44.6, V(1.6, 0.6, 0.8));
    l.put(Planter, 4.6, y, -44.6, V(1.6, 0.6, 0.8));
    l.lamps([-18., 18., -46., -34.], span, (4, 2), 0xe8f1ff, 0.95, 8., c);
    l.item(Item::Credits, -14.5, y + 0.75, -43., 0);
    l.item(Item::Credits, 14.5, y + 0.75, -37.5, 0);
    l.item(Item::Note, 0., y + 0.75, -40., 3);
    l.item(Item::Note, -13.7, y + 0.75, -37.4, 18);
    l.cam(V(-17.6, 9.3, -46.4), V(1., -0.5, 0.7), c);

    // Records (west): the billing ledger. Locked, but the vent is not.
    l.wall(Panel, X, -46., (-18., -9.), span, 0.2, c, &[vent(-16.), crawl(-16.2, true)]);
    l.wall(Panel, X, -58., (-18., -9.), span, 0.2, c, &[crawl(-16.2, true)]);
    l.wall(Panel, Z, -9., (-58., -46.), span, 0.2, c, &[door(-52., Lock::Staff)]);
    for z in [-56.6, -54.4, -49.6, -47.4] {
        l.put(Rack, -14.6, y, z, V(4.2, 2.3, 0.7));
    }
    l.put(Desk, -16.8, y, -52., V(1.2, 0.8, 1.8));
    l.item(Item::Evidence, -16.8, y + 0.8, -52., 0);
    l.item(Item::Shard, -17.2, y, -57., 0);
    // Over the bench of the store.
    l.worklight(V(12.5, y + 2.2, -64.8), y, [5.9, 14.1, -70.2, -61.9], c);
    l.lamps([-18., -9., -58., -46.], span, (1, 2), 0xfff0d2, 0.6, 7., c);

    // Meeting room (east) behind glass.
    l.wall(Panel, X, -46., (9., 18.), span, 0.2, c, &[crawl(16.2, false)]);
    l.wall(Panel, X, -58., (9., 18.), span, 0.2, c, &[crawl(16.2, false)]);
    l.wall(Panel, Z, 9., (-58., -46.), span, 0.2, c, &[
        door(-48., Lock::Free),
        window(-53.5, 7., 0.3, 2.8),
    ]);
    l.put(Desk, 13.6, y, -52., V(1.8, 0.75, 6.));
    for z in [-54., -52., -50.] {
        l.put(Seat, 12.2, y, z, V(0.55, 0.5, 0.55));
        l.put(Seat, 15., y, z, V(0.55, 0.5, 0.55));
    }
    l.item(Item::Note, 13.6, y + 0.75, -50.4, 4);
    l.lamps([9., 18., -58., -46.], span, (1, 2), 0xe8f1ff, 0.8, 8., c);

    l.put(Desk, -8., y, -69.2, V(5., 0.95, 0.8));
    l.item(Item::Supplies, -6., y + 0.95, -69.2, 0);
    l.device(Gadget::Breaker, V(5.7, y + 1.3, -66.), 0, c);
    l.put(Rack, -2.6, y, -69.2, V(1.6, 2.2, 0.8));
    l.put(Machine, 12.4, y, -69., V(2., 1.2, 1.));
    l.item(Item::Credits, 8., y, -69., 0);
}

/// L2. Extraction theatre, holding cells and a room missing from the plans.
fn labs(l: &mut Level) {
    use Kind::*;
    let (y, top, c) = (10., 14.6, Circuit::Labs);
    let span = (y, top);
    // The operating theatre: an audience window over the atrium, and a door at
    // each gallery.
    l.wall(Panel, X, -46., (-9., 9.), span, 0.2, c, &[
        door(-7., Lock::Staff),
        window(0., 11.6, 0.9, 2.6),
        door(7., Lock::Staff),
        crawl(-8.4, true),
        crawl(8.4, true),
    ]);
    // The chairs, the scanner and the lamps above them: src/rooms/gear.rs and plan_labs.rs.
    l.cam(V(17.5, 12.45, -44.2), V(-1., -0.25, 0.6), c);
    l.item(Item::Cell, -14., y + 0.75, -38., 0);

    // Holding cells (west) off a short corridor.
    l.wall(Panel, X, -46., (-18., -9.), span, 0.2, c, &[crawl(-9.75, true)]);
    l.wall(Panel, X, -58., (-18., -9.), span, 0.2, c, &[crawl(-9.75, true)]);
    l.wall(Panel, Z, -9., (-58., -46.), span, 0.2, c, &[door(-52., Lock::Staff)]);
    l.wall(Steel, Z, -12., (-58., -46.), span, 0.2, c, &[
        door(-56., Lock::Cell),
        door(-52., Lock::Cell),
        door(-48., Lock::Cell),
    ]);
    for z in [-54., -50.] {
        l.wall(Panel, X, z, (-18., -12.), span, 0.2, c, &[]);
    }
    l.device(Gadget::Cells, V(-9.3, y + 1.3, -47.4), 0, c);
    // The plug of the Retriever. It sleeps in the cabinet beside it, see src/rooms/gear.rs.
    l.device(Gadget::Kennel, hunter::KENNEL + V(0.62, 1.3, 0.12), 0, c);
    l.item(Item::Note, -9.6, y, -57.2, 10);
    l.item(Item::Blueprint, -11.8, y, -56.4, 0);
    // Bunks, hatches, the desk of the guard: src/rooms/gear.rs.

    // Clean lab (east): the consent dossier.
    l.wall(Panel, X, -46., (9., 18.), span, 0.2, c, &[vent(16.), crawl(16.2, true)]);
    l.wall(Panel, X, -58., (9., 18.), span, 0.2, c, &[crawl(16.2, true)]);
    l.wall(Panel, Z, 9., (-58., -46.), span, 0.2, c, &[
        door(-48., Lock::Staff),
        window(-54., 6., 0.9, 2.2),
    ]);
    // Two rooms: in the southern one they sign, from the northern one somebody watches through the
    // mirror (Gear::Mirror stands in its hole).
    l.wall(Panel, X, -49.4, (9., 18.), span, 0.2, c, &[
        Hole { at: 12.6, w: 3.2, sill: 0.95, h: 1.15, fill: Fill::Open },
        gap(16.9, 1.2, 2.5),
        crawl(16.2, false),
    ]);
    l.item(Item::Evidence, 13.5, y + 1.06, -53., 1);
    l.item(Item::Supplies, 17.3, y, -47., 0);

    // The corridor door to this room is sealed. The chemical store next to it
    // shares a duct. Inside: what is left of Project NULL.
    l.item(Item::Note, -8., y + 0.62, -65.4, 5);
    l.item(Item::Shard, -10.8, y, -67.6, 0);
    l.item(Item::Shard, -5.6, y, -63.2, 0);
    l.zones.insert(0, Zone {
        name: "PROJECT NULL",
        min: V(-12., 9.8, -70.),
        max: V(-4., 14.8, -62.),
        echo: 0.3,
        open: 0.,
    });
    l.device(Gadget::Breaker, V(5.7, y + 1.3, -66.), 0, c);
    l.item(Item::Ammo, 12.4, y, -68.6, 0);
}

/// L3. Server aisles, network operations and the consciousness archive.
fn archive(l: &mut Level) {
    use Kind::*;
    let (y, top, c) = (15., 19.6, Circuit::Archive);
    let span = (y, top);
    // Cabinets, desks, the core and the lamps: src/rooms/gear.rs and plan_archive.rs.
    l.cam(V(0., 17.45, -35.6), V(0., -0.25, -1.), c);

    l.wall(Steel, X, -46., (-18., -9.), span, 0.2, c, &[crawl(-16.2, false)]);
    l.wall(Steel, X, -58., (-18., -9.), span, 0.2, c, &[vent(-16.), crawl(-16.2, false)]);
    l.wall(Steel, Z, -9., (-58., -46.), span, 0.2, c, &[door(-52., Lock::Free)]);
    l.item(Item::Note, -16.6, y + 0.8, -50.6, 6);
    l.item(Item::Cell, -17., y, -47., 0);

    // The archive core (east). Broadcast from here to ruin Voss without a kill.
    l.wall(Steel, X, -46., (9., 18.), span, 0.2, c, &[crawl(11., true)]);
    l.wall(Steel, X, -58., (9., 18.), span, 0.2, c, &[crawl(11., true)]);
    l.wall(Steel, Z, 9., (-58., -46.), span, 0.2, c, &[
        door(-52., Lock::Staff),
        window(-56., 2.6, 0.9, 2.2),
        window(-48., 2.6, 0.9, 2.2),
    ]);
    l.device(Gadget::Broadcast, V(12.8, y + 1.2, -52.), 0, c);
    l.item(Item::Shard, 17., y, -57., 0);
    // On the cabinet at the end of the aisle between the forgotten memories.
    l.item(Item::Note, 2.28, y + 1.13, -69.34, 19);
    l.device(Gadget::Breaker, V(5.7, y + 1.3, -66.), 0, c);
    l.item(Item::Ammo, 7., y, -63.4, 0);
}

/// L4. Garden, boardroom and bar. The bridge from the terrace arrives here.
fn garden(l: &mut Level) {
    use Kind::*;
    let (y, top, c) = (20., 24.6, Circuit::Garden);
    let span = (y, top);
    for (x, z, a, b) in [
        (-13.5, -42.5, 5., 1.6),
        (-13.5, -37.5, 5., 1.6),
        (-6., -40., 1.6, 5.),
        (6., -40., 1.6, 5.),
        (13.5, -42.5, 5., 1.6),
        (13.5, -37.5, 5., 1.6),
    ] {
        l.put(Planter, x, y, z, V(a, 0.65, b));
    }
    for x in [-10.5, 10.5] {
        l.put(Seat, x, y, -40., V(0.9, 0.45, 2.));
    }
    // All the lamps of this storey and the smaller furniture are in rooms/plan_garden.rs.
    l.cam(V(2.6, 22.45, -44.6), V(-0.3, -0.25, 1.), c);
    l.item(Item::Shard, -16.8, y, -40., 0);

    // Boardroom (west).
    l.wall(Wood, X, -46., (-18., -9.), span, 0.2, c, &[crawl(-16.2, false)]);
    l.wall(Wood, X, -58., (-18., -9.), span, 0.2, c, &[crawl(-16.2, false)]);
    l.wall(Wood, Z, -9., (-58., -46.), span, 0.2, c, &[
        door(-48., Lock::Free),
        window(-54., 6., 0.3, 2.8),
    ]);
    l.put(Desk, -13.6, y, -52.4, V(2., 0.78, 7.));
    for z in [-54.95, -53.25, -51.55, -49.85] {
        l.put(Seat, -12., y, z, V(0.6, 0.5, 0.6));
        l.put(Seat, -15.2, y, z, V(0.6, 0.5, 0.6));
    }
    l.put(Seat, -13.6, y, -56.45, V(0.6, 0.5, 0.6));
    l.item(Item::Note, -13.6, y + 0.78, -50., 7);

    // Bar (east).
    l.wall(Wood, X, -46., (9., 18.), span, 0.2, c, &[gap(13., 3., 3.), crawl(16.2, false)]);
    l.wall(Wood, X, -58., (9., 18.), span, 0.2, c, &[crawl(16.2, false)]);
    l.wall(Wood, Z, 9., (-58., -46.), span, 0.2, c, &[gap(-52., 6., 3.2)]);
    l.put(Desk, 16., y, -52., V(0.9, 1.1, 6.));
    l.put(Rack, 17.5, y, -52., V(0.5, 2.2, 6.));
    for z in [-54.4, -53.2, -52., -50.8, -49.6] {
        l.put(Seat, 14.9, y, z, V(0.45, 0.7, 0.45));
    }
    l.item(Item::Supplies, 17., y, -56.4, 0);
    l.item(Item::Credits, 16., y + 1.1, -50., 0);
    l.item(Item::Note, 15.9, y + 1.1, -52.4, 11);

    l.put(Bed, -10.8, y, -68., V(1., 0.5, 2.));
    l.put(Bed, -5.4, y, -68., V(1., 0.5, 2.));
    l.item(Item::Ammo, -8., y, -69., 0);
    l.device(Gadget::Breaker, V(5.7, y + 1.3, -66.), 0, c);
    l.item(Item::Credits, 12., y, -69., 0);
    // Where the people who water all this eat, with the bench next to the kitchen.
    l.put(Desk, 1.4, y, -65., V(2.4, 0.76, 0.95));
    for (x, z) in [(0.7, -64.15), (2.1, -64.15), (0.7, -65.85), (2.1, -65.85)] {
        l.put(Seat, x, y, z, V(0.5, 0.5, 0.5));
    }

    // Bridge to the terrace vault, roofed only by weather.
    l.slab(Grid, [-2.5, 2.5, -33.3, -21.], y, 0.3, &[]);
    for x in [-2.45, 2.45] {
        l.solid(Rail, V(x - 0.03, y, -33.3), V(x + 0.03, y + 1.1, -21.));
    }
    // The strips of light under both handrails. Three on each side, so that they leave a row
    // of streaks on the wet bridge and not two spots.
    for (x, z) in [(-2.3, -23.), (2.3, -23.), (-2.3, -27.1), (2.3, -27.1), (-2.3, -31.2), (2.3, -31.2)] {
        l.lamps.push(Lamp {
            p: V(x, 21.1, z),
            color: 0x9fe6ff,
            reach: 6.5,
            power: 0.30,
            circuit: c,
            min: V(-6., 19., -34.),
            max: V(6., 26., -17.),
            form: Form::Tube,
            flicker: 0.,
        });
    }
}

/// L5. Roof terrace, penthouse with a glass floor over the atrium, panic room.
fn penthouse(l: &mut Level) {
    use Kind::*;
    let (y, top, c) = (25., 29.6, Circuit::Penthouse);
    let span = (y, top);
    // Parapet around the roof, low enough to look over.
    for (a, b) in [
        (V(-18., y, -34.), V(18., y + 0.9, -33.7)),
        (V(-18., y, -70.), V(18., y + 0.9, -69.7)),
        (V(-18., y, -70.), V(-17.7, y + 0.9, -34.)),
        (V(17.7, y, -70.), V(18., y + 0.9, -34.)),
    ] {
        l.solid(Concrete, a, b);
    }
    // Stair head.
    l.wall(Concrete, X, -62., (-18., -12.), (y, 28.2), 0.2, c, &[door(-15., Lock::Staff)]);
    l.wall(Concrete, Z, -12., (-70., -62.), (y, 28.2), 0.2, c, &[]);
    l.wall(Concrete, Z, -18., (-70., -62.), (y, 28.2), 0.2, c, &[]);
    l.wall(Concrete, X, -70., (-18., -12.), (y, 28.2), 0.2, c, &[]);
    l.slab(Concrete, [-18.1, -11.9, -70.1, -61.9], 28.5, 0.3, &[]);
    l.lamps([-17.9, -12.1, -69.9, -62.], (24.6, 28.1), (1, 1), 0xd5e4ff, 0.7, 7., c);

    // Walls and roof. The skylight above the living room is a way in.
    l.wall(Panel, X, -42., (-11., 11.), span, 0.3, c, &[
        door(0., Lock::Staff),
        window(-6., 8., 0.2, 3.6),
        window(6., 8., 0.2, 3.6),
    ]);
    l.wall(Panel, X, -64., (-11., 11.), span, 0.3, c, &[]);
    l.wall(Panel, Z, -11., (-64., -42.), span, 0.3, c, &[window(-50., 9., 0.2, 3.6), window(-61., 3., 0.9, 2.2)]);
    l.wall(Panel, Z, 11., (-64., -42.), span, 0.3, c, &[
        window(-51., 6., 0.2, 3.6),
        door(-56., Lock::Staff),
    ]);
    let skylight = [-2., 2., -46., -43.];
    l.slab(Concrete, [-11.2, 11.2, -64.2, -41.8], 30., 0.4, &[skylight]);
    l.solid(Glass, V(-2., 29.85, -46.), V(2., 29.95, -43.));

    // The floor over the atrium. Every panel can break under someone's feet.
    for i in 0..6 {
        for j in 0..6 {
            let (x, z) = (-6. + 2. * i as f32, -58. + 2. * j as f32);
            l.solid(Glass, V(x, y - 0.12, z), V(x + 2., y, z + 2.));
        }
    }
    l.wall(Wood, X, -58.1, (-11., 11.), span, 0.2, c, &[
        door(-7., Lock::Free),
        door(1., Lock::Free),
        Hole { fill: Fill::Door(Lock::Sealed), ..door(8., Lock::Sealed) },
    ]);
    l.wall(Wood, Z, -3., (-64., -58.), span, 0.2, c, &[]);
    l.wall(Steel, Z, 5., (-64., -58.), span, 0.3, c, &[]);
    // The rest of the furniture is in rooms/plan_penthouse.rs.
    // Bedroom with the neural cradle that keeps Voss young.
    l.put(Bed, -8.6, y, -62.55, V(2.2, 0.55, 2.4));
    l.put(Core, -6.62, y, -63.1, V(0.9, 2.2, 0.9));
    l.item(Item::Shard, -10.2, y, -59.0, 0);
    // Study: the encryption key.
    l.put(Desk, 1., y, -62., V(2.4, 0.78, 1.));
    l.item(Item::Evidence, 1.5, y + 0.78, -62., 2);
    l.item(Item::Note, 0.3, y + 0.78, -62., 8);
    l.item(Item::Supplies, 10.2, y + 0.5, -62.7, 0);
    l.lamps([5., 11., -64., -58.], span, (1, 1), 0xff5a50, 0.7, 7., c);
    l.zone("PENTHOUSE", [-11., 11., -64., -42.], (24.8, 29.8), 0.45, 0.05);

    // Rooftop plant: cover, and the breaker for the floor below.
    for (x, z, size) in [
        (-14.5, -44., V(3., 1.8, 4.)),
        (14.5, -47., V(3., 1.8, 5.)),
        (14.5, -60., V(3., 2.4, 3.)),
        (0., -67.4, V(6., 1.6, 2.4)),
    ] {
        l.put(Machine, x, y, z, size);
    }
    l.device(Gadget::Breaker, V(11.4, y + 1.3, -60.6), 0, c);
    for (x, z) in [(-14.5, -38.), (14.5, -38.), (14.5, -54.), (-14.5, -56.)] {
        l.lamps.push(Lamp {
            p: V(x, 27.6, z),
            color: 0xbfe0ff,
            reach: 10.,
            power: 1.7,
            circuit: c,
            min: V(-18.2, 24.8, -70.2),
            max: V(18.2, 30., -33.),
            form: Form::Shade,
            flicker: 0.,
        });
    }
    l.zone("ROOF TERRACE", [-19., 19., -71., -33.], (24.8, 60.), 0.2, 1.);
}

// ---------------------------------------------------------------------------
// Characters
// ---------------------------------------------------------------------------

/// Stand at (x, y, z) facing (fx, fz) for `wait` seconds.
fn post(x: f32, y: f32, z: f32, fx: f32, fz: f32, wait: f32, act: Act) -> Post {
    Post { p: V(x, y, z), face: V(fx, 0., fz).unit(), wait, act }
}
fn people(l: &mut Level) {
    use Act::*;
    use Role::*;
    let mut add = |role, look, route: Vec<Post>| l.cast.push(Spawn { role, look, route });
    let [g, o, lab, arc, gar, pent] = FLOOR;

    // Voss must stay first: `guards[0]` is the target everywhere in the code.
    // His evening: the desk, the shelf, a drink in the kitchen, the window in the west, then the glass floor,
    // boardroom, archive, extraction theatre. The desk is a chair, see seats.rs.
    add(Voss, Look::Voss, vec![
        post(1.75, pent, -60.75, 0., -1., 30., Write),
        post(-1.45, pent, -62.96, 0., -1., 15., Browse),
        post(9.02, pent, -46.8, -1., 0., 16., Pour),
        post(-10.1, pent, -47.7, -1., 0., 13., Gaze),
        post(0., pent, -50., 0., 1., 10., Idle),
        post(-13.6, gar, -47.6, 0., -1., 30., Talk),
        post(12., arc, -52., 1., 0., 18., Work),
        post(0., lab, -41.6, 0., 1., 30., Talk),
        // Right below the chandelier (loads.rs).
        post(1.4, gar, -39., 0., 1., 18., Idle),
    ]);

    // Approach. These keep their original posts. Whoever walked the lowest roof in the
    // west now has a longer round, see westside.rs.
    for (x, y, z, x2, z2) in [
        // Below the cargo on the crane arm (loads.rs), and back.
        (-3.4, 0., 2.5, -5., -3.),
        (5., 0., 0., 5., -4.),
        (15., 8., 7., 15., 5.),
        (-10., 12., 0., -8., 0.),
        (0., 12., 0., 3., 0.),
        (-15., 16., -7., -13., -7.),
        (0., 20., -12., -3., -12.),
    ] {
        let mut round = vec![
            post(x, y, z, 0.2, 1., 5., Idle),
            post(x2, y, z2, -0.4, 1., 4., Alert),
        ];
        // The first armed man a newcomer meets begins his round in the gap between the two fan
        // housings, where he can be seen from the start of the street. Below the cargo the
        // western housing hid him until one was five steps from his rifle. He looks across the
        // street there, not down it: seen in profile from far, and slow to notice who comes up it.
        if (x, z) == (-3.4, 2.5) {
            round.insert(0, post(-1.8, y, z, 1., -0.2, 6., Idle));
        }
        // The man in the middle of the catwalk at 12 m looked down the street at both ends of his
        // round, into the face of whoever comes up over the roofs. At its eastern end he now looks
        // along the catwalk for six seconds: the opening for somebody who comes up behind him.
        if (x, y) == (0., 12.) {
            round[1] = post(6., y, z2, 1., -0.3, 6., Alert);
        }
        // The same on the terrace of the vault, where the way over the roofs comes up: at the
        // western end of his round he is out of earshot of a Glitch and looks at the vault.
        if (x, y) == (0., 20.) {
            round[1] = post(-5., y, -13., -1., -0.3, 10., Alert);
        }
        add(Guard, Look::Guard, round);
    }
    add(Marksman, Look::Marksman, vec![
        post(10., 20., -14., -0.3, 1., 7., Alert),
        post(11.5, 20., -12.5, 0.4, 1., 7., Alert),
    ]);

    // Forecourt and streets.
    add(Guard, Look::Guard, vec![post(-2.6, 0., -32.6, 0., 1., 60., Idle)]);
    add(Guard, Look::Guard, vec![post(2.6, 0., -32.6, 0., 1., 60., Idle)]);
    add(Guard, Look::Guard, vec![
        post(-15., 0., -27., 0., 1., 4., Alert),
        post(15., 0., -27., 0., 1., 4., Alert),
    ]);
    add(Drone, Look::Guard, vec![
        post(-12., 6., -28., 0., 1., 3., Idle),
        post(12., 7., -28., 0., 1., 3., Idle),
        post(12., 6., -31., -1., 0., 1., Idle),
        post(-12., 6., -31., 1., 0., 1., Idle),
    ]);
    add(Guard, Look::Guard, vec![
        post(26., 0., 18., 0., -1., 6., Idle),
        post(26., 0., -20., 0., 1., 6., Idle),
    ]);
    add(Guard, Look::Guard, vec![
        post(-24., 0., -40., 0., 1., 5., Alert),
        post(-24., 0., -66., 1., 0., 5., Alert),
        post(-23., 0., -28., 1., 0., 4., Idle),
    ]);
    for (i, (x, z, fx, fz)) in [
        (27., 16., 1., 0.),
        (25.4, 10., -1., 0.),
        (25., 4.6, 1., 0.4),
        (26.6, 3.4, -1., 0.3),
        (25.4, -2., -1., 0.),
        (27., -9., 1., 0.),
        (25.4, -14., -1., 0.),
    ]
    .into_iter()
    .enumerate()
    {
        let act = if i % 2 == 0 { Talk } else { Idle };
        add(Civilian, Look::Civilian(i as u8), vec![post(x, 0., z, fx, fz, 90., act)]);
    }
    // Two who gave up on the queue.
    add(Civilian, Look::Civilian(36), vec![post(21.65, 0., -4.4, 0., 1., 90., Sit)]);
    add(Civilian, Look::Civilian(38), vec![post(22.1, 0., 13.7, 1., 0., 90., Sit)]);

    // Undercity.
    add(Civilian, Look::Subject(1), vec![post(-35.6, UNDER, -5., 1., 0., 90., Idle)]);
    add(Civilian, Look::Civilian(3), vec![post(-35.1, UNDER, -8.4, 0., 1., 90., Sit)]);
    add(Guard, Look::Guard, vec![
        // Below the magnet (loads.rs).
        post(-6.6, UNDER, -41.4, 0., 1., 6., Idle),
        post(-14., UNDER, -53., -1., 0., 5., Alert),
        post(4., UNDER, -54., 1., 0., 5., Idle),
    ]);
    add(Technician, Look::Technician, vec![
        post(-5., UNDER, -44., -1., 0., 14., Work),
        post(3.6, UNDER, -37.4, 0., 1., 12., Work),
    ]);

    // L0.
    add(Civilian, Look::Executive(1), vec![post(0., g, -44.7, 0., 1., 90., Work)]);
    add(Guard, Look::Guard, vec![post(-4., g, -38., 0.6, 1., 60., Idle)]);
    add(Enforcer, Look::Enforcer, vec![
        post(4.4, g, -39., -0.4, 1., 14., Idle),
        post(4., g, -48., 0., 1., 8., Alert),
    ]);
    add(Guard, Look::Guard, vec![
        post(-15.4, g, -52., -1., 0., 25., Work),
        post(-12., g, -48., 0., 1., 6., Idle),
    ]);
    add(Guard, Look::Guard, vec![
        post(-10., g, -60., 1., 0., 4., Alert),
        post(12., g, -60., -1., 0., 5., Alert),
        post(8., g, -44., 0., 1., 4., Idle),
    ]);
    for (i, (x, z, act)) in [(11.1, -49.65, Sit), (15.9, -49.65, Sit), (14., -54., Talk), (12.9, -53.7, Sit)].into_iter().enumerate() {
        add(Civilian, Look::Civilian(4 + i as u8), vec![post(x, g, z, 0., 1., 90., act)]);
    }

    // L1.
    add(Guard, Look::Guard, vec![
        post(-7.5, o, -45., 0., 1., 5., Idle),
        post(7.5, o, -57., 0., -1., 5., Idle),
        post(12., o, -40., 0., 1., 4., Alert),
    ]);
    add(Guard, Look::Guard, vec![
        post(-11., o, -40., 1., 0., 6., Alert),
        post(-10., o, -60., 1., 0., 5., Idle),
    ]);
    for (i, (x, z)) in [(-14.5, -44.6), (-9.5, -39.1), (9.5, -44.6), (14.5, -39.1)].into_iter().enumerate() {
        add(Civilian, Look::Executive(i as u8 * 2 + 4), vec![post(x, o, z, 0., 1., 90., Desk)]);
    }

    // L2.
    add(Enforcer, Look::Enforcer, vec![
        post(3., lab, -43.6, 0., 1., 12., Idle),
        post(-12., lab, -43., 0., 1., 10., Alert),
    ]);
    add(Guard, Look::Guard, vec![
        post(-10.4, lab, -55., 0., 1., 8., Idle),
        post(-10.4, lab, -48., 0., -1., 8., Alert),
    ]);
    add(Guard, Look::Guard, vec![
        post(-7.5, lab, -60., 1., 0., 5., Alert),
        post(7.5, lab, -48., 0., 1., 5., Idle),
        post(12., lab, -60., -1., 0., 5., Idle),
    ]);
    for (i, (x, z)) in [(-7.6, -39.4), (7.2, -39.4), (12.2, -51.)].into_iter().enumerate() {
        add(Scientist, Look::Scientist(i as u8), vec![post(x, lab, z, 0.2, 1., 40., Work)]);
    }
    for (i, z) in [-56., -52., -48.].into_iter().enumerate() {
        add(Subject, Look::Subject(i as u8), vec![post(-14.4, lab, z, 1., 0., 90., Cower)]);
    }

    // It only walks this round after it was let out and has lost the trail.
    add(Hunter, Look::Hunter, vec![
        Post { p: hunter::KENNEL, face: Z, wait: 1., act: Idle },
        post(-7.5, lab, -60., 1., 0., 3., Alert),
        post(8., lab, -44., 0., 1., 3., Alert),
        post(7.5, o, -57., 0., -1., 3., Alert),
        post(-7.5, o, -45., 0., 1., 3., Alert),
        post(-10., g, -60., 1., 0., 3., Alert),
    ]);

    // L3.
    add(Turret, Look::Guard, vec![post(-4.5, arc, -45., 0., 1., 90., Idle)]);
    add(Turret, Look::Guard, vec![post(4.5, arc, -45., 0., 1., 90., Idle)]);
    add(Technician, Look::Technician, vec![
        post(-13.3, arc, -44.6, 0., 1., 16., Work),
        post(9.8, arc, -37., 1., 0., 16., Work),
        post(-15.2, arc, -52., -1., 0., 14., Work),
    ]);
    add(Drone, Look::Guard, vec![
        post(-3., arc + 2.4, -40., 0., 1., 2., Idle),
        post(3., arc + 2.4, -40., 0., 1., 2., Idle),
    ]);
    add(Enforcer, Look::Enforcer, vec![
        post(7.5, arc, -52., 1., 0., 12., Idle),
        post(7.5, arc, -60., -1., 0., 8., Alert),
    ]);

    // L4.
    add(Marksman, Look::Marksman, vec![
        post(0., gar, -35.6, 0., 1., 20., Alert),
        post(0., gar, -30., 0., 1., 12., Alert),
    ]);
    add(Guard, Look::Guard, vec![
        post(-10., gar, -60., 1., 0., 5., Idle),
        post(8., gar, -60., -1., 0., 5., Alert),
        post(7.5, gar, -44.8, 0., 1., 4., Idle),
    ]);
    add(Civilian, Look::Executive(0), vec![post(-15.9, gar, -49.8, 0.6, -1., 90., Sit)]);
    add(Civilian, Look::Executive(1), vec![post(-11.3, gar, -49.8, -1., -0.5, 90., Sit)]);
    add(Civilian, Look::Executive(2), vec![post(14.3, gar, -54., 1., 0., 90., Sit)]);
    // A gardener and a cook on their break, across the table from each other.
    add(Civilian, Look::Civilian(15), vec![post(0.1, gar, -64.0, 0., -1., 90., Sit)]);
    add(Civilian, Look::Civilian(22), vec![post(2.75, gar, -66.0, 0., 1., 90., Sit)]);

    // L5. The Protector goes where Voss goes, the Warden never leaves the roof.
    add(Protector, Look::Protector, vec![post(1.6, pent, -56.4, 0., 1., 60., Idle)]);
    add(Warden, Look::Warden, vec![
        post(3., pent, -39., 0., 1., 9., Alert),
        post(3.4, pent, -57.4, -0.5, -1., 14., Idle),
        post(-13., pent, -50., -1., 0., 9., Alert),
        post(-14., pent, -60., 1., 0., 7., Idle),
    ]);
    add(Guard, Look::Guard, vec![
        post(13., pent, -42., 1., 0., 6., Idle),
        post(13., pent, -66., 1., 0., 6., Alert),
        post(-8., pent, -66., 0., -1., 6., Idle),
    ]);
    crowd::populate(l);
    errands::populate(l);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cutting_holes_preserves_area_without_overlap() {
        let holes = [[1., 3., 1., 2.], [2., 5., 4., 6.], [-2., 1., 7., 12.]];
        let parts = cut([0., 6., 0., 10.], &holes);
        let area = |r: &Rect| (r[1] - r[0]) * (r[3] - r[2]);
        // 60 m2 minus 2, 6 and the clipped 3.
        assert!((parts.iter().map(area).sum::<f32>() - 49.).abs() < 1e-3);
        for (i, a) in parts.iter().enumerate() {
            for b in parts[..i].iter().chain(&holes) {
                let apart = a[1] <= b[0] + 1e-4
                    || b[1] <= a[0] + 1e-4
                    || a[3] <= b[2] + 1e-4
                    || b[3] <= a[2] + 1e-4;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
    }
    #[test]
    fn everyone_stands_on_a_floor_with_headroom() {
        let l = level();
        for s in &l.cast {
            if s.role == Role::Drone {
                continue;
            }
            for q in &s.route {
                let stand = bounds(q.p + Y * 0.02, V(0.3, 0.86, 0.3));
                let hit = l.w.iter().find(|b| b.overlaps(stand));
                assert!(hit.is_none(), "{:?} at {:?} is inside {:?}", s.role, q.p, hit);
                let feet = Block { p: q.p - Y * 0.05, h: V(0.1, 0.1, 0.1), kind: Kind::Body };
                assert!(l.w.iter().any(|b| b.overlaps(feet)), "{:?} floats at {:?}", s.role, q.p);
            }
        }
    }
    #[test]
    fn pickups_and_controls_are_not_buried() {
        let l = level();
        for i in &l.loot {
            let q = i.p + Y * 0.2;
            let hit = l.w.iter().find(|b| b.holds(q));
            assert!(hit.is_none(), "{:?} at {:?} inside {:?}", i.item, i.p, hit);
        }
        for d in &l.devices {
            // A person has to be able to stand within reach of every control.
            let reachable = l.nav.nodes.iter().any(|n| (*n + Y * 1.2 - d.p).len() < 2.2);
            assert!(reachable, "{:?} at {:?}", d.kind, d.p);
        }
    }
}

//! Turns the plain boxes of the level into architecture and furniture.
//!
//! The simulation only knows boxes: a desk is a box you bump into. This file
//! decides what each box looks like. Everything stays inside its box, give or
//! take a few centimetres of trim, so what the player sees is what they touch.
//!
//! The result is split into chunks of about seven metres. Chunks outside the view
//! are skipped, and each has its own set of lamps (see lamps.rs).
use super::bake::{self, Patch, Shape, Solid};
use super::*;

/// Surface types understood by hall.frag. The first twelve are photographed
/// materials in the order of `hall::MATERIALS`. The rest are drawn by formula.
pub(super) mod skin {
    pub const CONCRETE: f32 = 0.;
    pub const PLASTER: f32 = 1.;
    pub const MARBLE: f32 = 2.;
    pub const CARPET: f32 = 3.;
    pub const WOOD: f32 = 4.;
    pub const MOSAIC: f32 = 5.;
    pub const TILES: f32 = 6.;
    pub const BRICK: f32 = 7.;
    pub const TREAD: f32 = 8.;
    pub const PLATE: f32 = 9.;
    pub const LEATHER: f32 = 10.;
    pub const RIBBED: f32 = 11.;
    /// A room behind glass. The tint is the colour of the light inside.
    pub const WINDOW: f32 = 19.;
    /// Shines while the room has power.
    pub const GLOW: f32 = 20.;
    pub const SCREEN: f32 = 21.;
    pub const LEDS: f32 = 22.;
    pub const LEAF: f32 = 23.;
    pub const SHELF: f32 = 24.;
    pub const PLASMA: f32 = 25.;
    pub const GLASS: f32 = 26.;
    pub const WATER: f32 = 27.;
    /// Shines without power: status lights with a battery, holograms, fire.
    pub const FLARE: f32 = 28.;
    /// Dust in the light below a lamp.
    pub const BEAM: f32 = 29.;
}
use skin::*;

/// How a face is finished. `tint` is its average colour, and `gloss` scales the
/// roughness of the material: below 1 is polished, above 1 dull.
#[derive(Clone, Copy)]
pub(super) struct Paint(pub f32, pub u32, pub f32);

const DARK: Paint = Paint(PLATE, 0x23282f, 0.9);
const METAL: Paint = Paint(PLATE, 0x59626e, 0.9);
const TRIM: Paint = Paint(PLATE, 0x2f363f, 0.8);

/// Edge length of a chunk, and the largest piece of a face, in metres. Pieces
/// are small so that each gets the shelter of the place it is in.
const CHUNK: f32 = 7.;
const PIECE: f32 = 3.;

pub(super) type Key = (i32, i32, i32);
/// Geometry collected for one chunk.
pub(super) struct Cell {
    pub batch: Batch,
    /// Pieces that get a place on the lightmap.
    pub patches: Vec<Patch>,
    pub low: V,
    pub high: V,
}

#[derive(Default)]
pub(super) struct Builder {
    pub cells: HashMap<Key, Cell>,
    /// Structural solids by map square, to leave out faces nobody can see.
    solids: HashMap<(i32, i32), Vec<Block>>,
    /// Every box that was built, to cast shadows when the light is baked.
    pub solids_for_light: Vec<Solid>,
    /// Places of the big fans, whose blades turn.
    pub fans: Vec<super::stacks::Fan>,
    /// Neon signs and lit letters, for neon.rs.
    pub signs: Vec<neon::Hung>,
    /// Where something is written on a wall, so that wiring.rs keeps away from it.
    pub busy: Vec<Block>,
    /// What is built now is so small that it only has to be drawn from nearby.
    pub fine: bool,
}
/// Added to the storey of a chunk that holds such small things.
pub(super) const FINE: i32 = 300;

/// Number of the storey a height belongs to: -1 undercity, 0 street level...
pub(super) fn storey(y: f32) -> i32 {
    // Ceilings of the undercity are 10 cm below zero and look down.
    if y < -0.2 {
        return -1;
    }
    FLOOR.iter().rposition(|f| y >= f - 0.45).unwrap_or(0) as i32
}
/// 0 under the open sky, 1 deep indoors.
fn shelter(p: V) -> f32 {
    1. - level().zones.iter().find(|z| z.holds(p)).map_or(1., |z| z.open)
}
/// Does the light of the room show on this kind of surface at all?
fn takes_light(skin: f32) -> bool {
    skin < GLOW || matches!(skin, SCREEN | LEDS | LEAF | SHELF)
}
fn square(x: f32) -> i32 {
    (x / 4.).floor() as i32
}

impl Builder {
    pub fn new(blocks: &[Block]) -> Self {
        let mut b = Self::default();
        for s in blocks {
            // Furniture, glass and moving parts never hide what is behind them.
            // Neither do the hollow blowers in the street, nor the hanging decks, which are
            // open below. Otherwise one would see the sky through them.
            let hollow = s.kind == Kind::Stack && (s.h == V(1., 1.25, 1.) || s.h.1 < 0.35);
            if !s.kind.floor() || s.kind == Kind::Glass || hollow {
                continue;
            }
            for i in square(s.p.0 - s.h.0)..=square(s.p.0 + s.h.0) {
                for j in square(s.p.2 - s.h.2)..=square(s.p.2 + s.h.2) {
                    b.solids.entry((i, j)).or_default().push(*s);
                }
            }
        }
        b
    }
    fn covered(&self, p: V) -> bool {
        self.solids
            .get(&(square(p.0), square(p.2)))
            .is_some_and(|list| list.iter().any(|b| b.holds(p)))
    }
    /// The chunk around a point, grown to include a box.
    fn cell(&mut self, at: V, low: V, high: V) -> &mut Cell {
        let key = (
            (at.0 / CHUNK).floor() as i32,
            storey(at.1) + if self.fine { FINE } else { 0 },
            (at.2 / CHUNK).floor() as i32,
        );
        let c = self.cells.entry(key).or_insert_with(|| Cell {
            batch: Batch::default(),
            patches: Vec::new(),
            low: V(1e9, 1e9, 1e9),
            high: V(-1e9, -1e9, -1e9),
        });
        c.low = V(c.low.0.min(low.0), c.low.1.min(low.1), c.low.2.min(low.2));
        c.high = V(c.high.0.max(high.0), c.high.1.max(high.1), c.high.2.max(high.2));
        c
    }

    /// One rectangular face with corner `p`, edges `u` and `v`, normal `n`.
    /// `finish` picks the paint from how sheltered a piece is, and from a point
    /// just in front of it.
    fn face(&mut self, p: V, u: V, v: V, n: V, finish: &dyn Fn(f32, V) -> Paint) {
        let count = |edge: V| (edge.len() / PIECE).ceil().max(1.) as i32;
        let (nu, nv) = (count(u), count(v));
        let (du, dv) = (u * (1. / nu as f32), v * (1. / nv as f32));
        for i in 0..nu {
            for j in 0..nv {
                let a = p + du * i as f32 + dv * j as f32;
                let mid = a + (du + dv) * 0.5;
                // Leave out pieces that touch another solid all over.
                let inner = |s: f32, t: f32| {
                    self.covered(mid + du * (s * 0.48) + dv * (t * 0.48) + n * 0.012)
                };
                if inner(0., 0.) && inner(1., 1.) && inner(1., -1.) && inner(-1., 1.) && inner(-1., -1.) {
                    continue;
                }
                let at = mid + n * 0.2;
                let shade = shelter(at);
                let Paint(skin, tint, gloss) = finish(shade, at);
                let end = a + du + dv;
                let low = V(a.0.min(end.0), a.1.min(end.1), a.2.min(end.2));
                let high = V(a.0.max(end.0), a.1.max(end.1), a.2.max(end.2));
                let rims = self.rims(p, (u, v), n, a, (du, dv));
                let Cell { batch, patches, .. } = self.cell(at, low, high);
                if takes_light(skin) {
                    let step = bake::spacing(shade);
                    patches.push(Patch {
                        first: batch.count(),
                        count: 4,
                        shape: Shape::Flat { p: a, u: du, v: dv, n, step },
                    });
                }
                batch.tex(skin, shade, 0.);
                batch.color(tint, gloss);
                batch.normal(n.0, n.1, n.2);
                batch.quad(a, du, dv);
                batch.rims(rims);
            }
        }
    }
    /// How far the corners of a piece are from the edges of its face, for worn and
    /// chipped edges: low u, high u, low v, high v. An edge that runs on into the
    /// next wall, or ends in a corner of the room, is no edge at all.
    fn rims(&self, p: V, (u, v): (V, V), n: V, a: V, (du, dv): (V, V)) -> [[f32; 4]; 4] {
        let (wide, tall) = (u.len(), v.len());
        let (right, up) = (u * (1. / wide.max(1e-6)), v * (1. / tall.max(1e-6)));
        let (x, y) = ((a - p).dot(right), (a - p).dot(up));
        let (w, h) = (du.len(), dv.len());
        // Look just past the edge, a little below the surface and a little above it.
        let open = |s: f32, t: f32, out: V| {
            let q = p + right * s + up * t + out * 0.03;
            !self.covered(q - n * 0.02) && !self.covered(q + n * 0.03)
        };
        let free = [
            open(0., y + h * 0.5, right * -1.),
            open(wide, y + h * 0.5, right),
            open(x + w * 0.5, 0., up * -1.),
            open(x + w * 0.5, tall, up),
        ];
        [(0., 0.), (w, 0.), (w, h), (0., h)].map(|(s, t)| {
            let far = [x + s, wide - x - s, y + t, tall - y - t];
            let d: [f32; 4] = std::array::from_fn(|i| if free[i] { far[i].max(0.) } else { 50. });
            // hall.frag expects the axes in the order Builder::sides uses.
            let first = V(n.2, n.0, n.1).abs();
            if right.dot(first).abs() > 0.5 { d } else { [d[2], d[3], d[0], d[1]] }
        })
    }
    /// All six faces of a box, painted by their direction and shelter.
    fn sides(&mut self, low: V, high: V, finish: &dyn Fn(V, f32, V) -> Paint) {
        let size = high - low;
        // For bouncing light the whole box has the colour of its largest sides.
        let broad = if size.1 < size.0.min(size.2) { Y } else if size.0 < size.2 { X } else { Z };
        let middle = (low + high) * 0.5 + broad * (size.dot(broad) * 0.5 + 0.2);
        let paint = finish(broad, shelter(middle), middle);
        self.solids_for_light.push(Solid::new(low, high, paint));
        for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
            for s in [-1., 1.] {
                let from = low + n * if s > 0. { size.dot(n) } else { 0. };
                self.face(from, u * size.dot(u), v * size.dot(v), n * s, &|shade, at| {
                    finish(n * s, shade, at)
                });
            }
        }
    }
    /// A box in one paint, from its lowest and highest corners.
    pub fn slab(&mut self, low: V, high: V, paint: Paint) {
        self.sides(low, high, &|_, _, _| paint);
    }
    /// A box in one paint, from its centre and full size.
    pub fn brick(&mut self, p: V, size: V, paint: Paint) {
        self.slab(p - size * 0.5, p + size * 0.5, paint);
    }
    /// Anything round. `draw` adds it to the batch of the chunk around `at`.
    pub fn round(&mut self, at: V, size: V, skin: f32, draw: impl FnOnce(&mut Batch)) {
        let shade = shelter(at);
        let Cell { batch, patches, .. } = self.cell(at, at - size * 0.5, at + size * 0.5);
        batch.tex(skin, shade, 0.);
        let first = batch.count();
        draw(batch);
        if takes_light(skin) {
            // Lit along its longest side.
            let long = size.0.max(size.1).max(size.2);
            let along = if size.0 == long { X } else if size.1 == long { Y } else { Z };
            let half = along * (long * 0.5 - 0.05).max(0.);
            let shape = Shape::Line { a: at - half, b: at + half };
            patches.push(Patch { first, count: batch.count() - first, shape });
        }
    }
    pub fn rod(&mut self, a: V, b: V, r: f32, skin: f32, tint: u32) {
        let size = (b - a).abs() + V(r, r, r) * 2.;
        self.round((a + b) * 0.5, size, skin, |batch| tube(batch, a, b, r, r, tint, 12));
    }
    /// Lit letters from their upper left corner. `right` is the reading direction, and
    /// `size` a seventh of the height. Signs that tools/draw_signs.py knows become real
    /// ones, as wide as the letters would be. All others are made of dots.
    pub fn letters(&mut self, p: V, right: V, s: &str, size: f32, color: u32) {
        let n = V(-right.2, 0., right.0);
        let half = right.abs() * (s.len() as f32 * 3. * size) + n.abs() * 0.1 + Y * (size * 3.5);
        self.busy.push(Block { p: p + right * (s.len() as f32 * 3. * size) - Y * (size * 3.5), h: half, kind: Kind::City });
        if let Some(shape) = neon::find(s) {
            let wide = (s.len() as f32 * 6. - 1.) * size;
            let row = (wide / shape.wide).min(size * 8.);
            self.neon(s, p + right * (wide * 0.5) - Y * (size * 3.5), right, shape.tall * row, (color, neon::partner(color)));
            return;
        }
        let long = right * (s.len() as f32 * 6. * size);
        let shade = shelter(p + n * 0.2);
        let end = p + long;
        let low = V(p.0.min(end.0), p.1 - size * 7., p.2.min(end.2));
        let high = V(p.0.max(end.0), p.1, p.2.max(end.2));
        let batch = &mut self.cell(p + long * 0.5 + n * 0.2, low, high).batch;
        batch.tex(GLOW, shade, 0.);
        batch.color(color, 1.);
        batch.normal(n.0, n.1, n.2);
        glyphs(O, s, size, -size, |q, u, v| {
            batch.quad(p + right * q.0 + Y * q.1, right * u.0, v)
        });
    }
    /// Hang up a sign from tools/draw_signs.py, `tall` metres high, with its middle at
    /// `mid`. That point should lie on the wall or just in front of it.
    pub fn neon(&mut self, name: &str, mid: V, right: V, tall: f32, colors: (u32, u32)) -> &mut neon::Hung {
        let out = V(-right.2, 0., right.0);
        let circuit = hall::circuit(mid + out * 0.3, shelter(mid + out * 0.3));
        let row = tall / neon::find(name).map_or(1., |s| s.tall);
        let wide = row * neon::find(name).map_or(8., |s| s.wide);
        self.busy.push(Block { p: mid, h: right.abs() * (wide * 0.5) + out.abs() * 0.1 + Y * (tall * 0.5), kind: Kind::City });
        // Now and then somebody saved on the electrician.
        let seed = (mid.0 * 13. + mid.1 * 7. + mid.2 * 31.) as i32;
        let fault = if circuit == Circuit::Homes && rand(seed) > 0.72 { 0.1 + 0.9 * rand(seed + 1) } else { 0. };
        self.signs.push(neon::Hung { name: name.into(), mid, right, row, gap: 0.05_f32.min(row * 0.12), colors, power: 0.8, fault, circuit });
        self.signs.last_mut().unwrap()
    }
}

/// Paint for structural materials, by storey and by indoors or out.
fn structure(kind: Kind, n: V, p: V, shade: f32) -> Paint {
    let level = storey(p.1);
    let outside = shade < 0.5;
    if level::homes::inside(p) {
        return tenant(kind, n, p, level);
    }
    if level::westside::inside(p) {
        return westfront::finish(kind, n, p, shade);
    }
    if level::midway::inside(p) {
        return midfront::finish(kind, n, p, shade);
    }
    if level::eastside::inside(p) && kind != Kind::Steel {
        return eastfront::finish(kind, n, p);
    }
    // Undersides of floors are ceilings, whatever is on top.
    if n.1 < -0.5 && !outside && level >= 0 {
        return Paint(PLASTER, [0x5d6267, 0x666b70, 0x868d91, 0x32383f, 0x655c50, 0x6e665d][level as usize], 1.1);
    }
    match kind {
        Kind::Concrete if outside => Paint(CONCRETE, 0x4b525c, 1.),
        Kind::Concrete if level < 0 => Paint(CONCRETE, 0x5d5b56, 1.),
        Kind::Concrete => Paint(CONCRETE, 0x5c6065, 1.),
        Kind::Panel if outside => Paint(PLATE, 0x353d48, 0.8),
        Kind::Panel => Paint(PLASTER, [0x565d65, 0x747a7f, 0x9aa19f, 0x434b54, 0x7a6e5e, 0x7f7365][level.max(0) as usize], 0.9),
        Kind::Marble => Paint(MARBLE, if n.1 > 0.5 { 0x474c54 } else { 0x6a7078 }, 0.34),
        Kind::Carpet if n.1 > 0.5 => Paint(CARPET, 0x34465a, 1.),
        Kind::Wood if n.1 > 0.5 => Paint(WOOD, 0x5c3f2b, 0.7),
        Kind::Wood => Paint(WOOD, 0x6d4a33, 0.8),
        Kind::Tile if level < 0 && n.1.abs() < 0.5 => Paint(TILES, 0x8d9a94, 0.8),
        Kind::Tile if level < 0 => Paint(MOSAIC, 0x6e736c, 0.9),
        Kind::Tile => Paint(MOSAIC, 0x838c8e, 0.55),
        Kind::Brick => Paint(BRICK, 0x5f4c42, 1.),
        Kind::Grid => Paint(TREAD, 0x4a525c, 0.9),
        Kind::Steel if level == 3 => Paint(PLATE, 0x3c4652, 0.6),
        Kind::Steel => METAL,
        // Sides of carpeted and similar floors show the slab underneath.
        _ => Paint(CONCRETE, 0x5a6068, 1.),
    }
}

/// The same for Lethe House, where every flat was painted by somebody else, long
/// ago, with whatever was left.
fn tenant(kind: Kind, n: V, p: V, level: i32) -> Paint {
    match kind {
        _ if n.1 < -0.5 => Paint(PLASTER, 0x55524b, 1.1),
        Kind::Panel => {
            // Every gallery has one colour, and every flat its own.
            let tint = match level::homes::flats().find(|f| f.holds(p)) {
                Some(f) => [0x6d6248, 0x46605e, 0x6e4c46, 0x55624a, 0x5e5a6a, 0x74685a][(f.level * 5 + f.cell * 7) % 6],
                None => [0x5e5646, 0x46605e, 0x6b4a44, 0x566250, 0x504e49, 0x504e49][level.max(0) as usize],
            };
            Paint(PLASTER, tint, 1.05)
        }
        Kind::Brick => Paint(BRICK, 0x57453b, 1.),
        Kind::Wood => Paint(WOOD, if n.1 > 0.5 { 0x4f3a2a } else { 0x5a4230 }, 1.),
        Kind::Carpet if n.1 > 0.5 => Paint(CARPET, 0x5a3f38, 1.),
        Kind::Tile => Paint(MOSAIC, 0x6a7068, 0.9),
        Kind::Grid => Paint(TREAD, 0x43474a, 1.),
        Kind::Steel => METAL,
        _ => Paint(CONCRETE, if n.1 > 0.5 { 0x4c4b47 } else { 0x504e49 }, 1.),
    }
}

/// Build everything that never moves.
pub(super) fn scenery(l: &Level) -> Builder {
    let mut b = Builder::new(&l.w);
    // Clutter has models of its own (litter.rs), but it shades what is around it.
    // The solid pieces are among the boxes below.
    // Leaves let too much through to count as a box.
    let shades = |t: &&clutter::Thing| {
        !t.item.solid() && t.item.size().1 > 0.25 && matches!(t.fit, clutter::Fit::Free)
    };
    for t in l.things.iter().filter(shades) {
        let s = t.bounds();
        let h = V(s.h.0 * 0.85, s.h.1 * 0.95, s.h.2 * 0.85);
        b.solids_for_light.push(Solid::new(s.p - h, s.p + h, Paint(PLATE, 0x4a463f, 1.)));
    }
    for s in &l.w {
        let (low, high) = (s.p - s.h, s.p + s.h);
        if clutter::replaced(l, s) {
            // Only what is not part of the model: screens, and old mattresses.
            b.solids_for_light.push(Solid::new(low, high, Paint(PLATE, 0x4a4a4c, 1.)));
            match s.kind {
                Kind::Desk => monitors(&mut b, l, s),
                Kind::Bed => {
                    let c = V(s.p.0, low.1 + 0.46, s.p.2);
                    // Plus 3 on the gloss: cloth, not a wall.
                    b.brick(c - Y * 0.03, V(0.88, 0.18, 1.86), Paint(PLASTER, if low.1 < 0. { 0x5c5647 } else { 0x77797c }, 4.));
                }
                _ => {}
            }
            continue;
        }
        match s.kind {
            // These move, are see-through, or belong to city.rs.
            Kind::Body | Kind::Lift | Kind::Glass | Kind::City | Kind::Fitting => {}
            Kind::Stack => stacks::build(&mut b, l, s),
            Kind::Ground | Kind::Prop | Kind::Vault | Kind::Door | Kind::Vent => {
                // They still cast shadows. Doors count as shut.
                let paint = Paint(PLATE, if s.kind == Kind::Ground { 0x343b46 } else { 0x2a3038 }, 1.);
                b.solids_for_light.push(Solid::new(low, high, paint));
                if s.kind == Kind::Ground {
                    // The streets are the ceiling of the undercity.
                    let paint = Paint(CONCRETE, 0x4a4844, 1.);
                    let size = high - low;
                    b.face(low, X * size.0, Z * size.2, Y * -1., &|_, _| paint);
                    for (n, along) in [(X, Z), (Z, X)] {
                        let edge = along * size.dot(along);
                        b.face(low, Y * size.1, edge, n * -1., &|_, _| paint);
                        b.face(low + n * size.dot(n), Y * size.1, edge, n, &|_, _| paint);
                    }
                }
            }
            Kind::Machine if level::homes::inside(s.p) => tenement::appliance(&mut b, low, high),
            // A banister. Its handrail follows the stairs, see westfront.rs and eastfront.rs.
            Kind::Rail if s.h.0.min(s.h.2) < level::BANISTER + 0.002 => {}
            Kind::Rail if level::westside::inside(s.p) || level::midway::inside(s.p) => westfront::rail(&mut b, low, high),
            Kind::Rail => rail(&mut b, low, high),
            Kind::Rack => rack(&mut b, low, high),
            Kind::Desk => desk(&mut b, l, s),
            Kind::Seat => seat(&mut b, l, s),
            Kind::Planter => planter(&mut b, low, high),
            Kind::Machine => machine(&mut b, low, high),
            Kind::Stall => {
                stall(&mut b, low, high);
                stall_sign(&mut b, l, low, high);
            }
            Kind::Bed => bed(&mut b, low, high),
            Kind::Core => core(&mut b, low, high),
            Kind::Pipe => pipe(&mut b, low, high),
            Kind::Duct => duct(&mut b, low, high),
            Kind::Beam => girder(&mut b, low, high),
            Kind::Tray => tray(&mut b, low, high),
            kind => {
                b.sides(low, high, &|n, shade, at| structure(kind, n, at, shade));
                trims(&mut b, s);
            }
        }
    }
    stacks::gates(&mut b);
    stacks::flanks(&mut b, l);
    tenement::build(&mut b, l);
    westfront::build(&mut b, l);
    eastfront::build(&mut b);
    midfront::build(&mut b);
    fixtures(&mut b, l);
    stairwell(&mut b);
    kennel(&mut b);
    outfit::build(&mut b);
    sheetmetal::build(&mut b);
    rigging::mounts(&mut b);
    rungs::build(&mut b, l);
    plumes::openings(&mut b);
    plumes::camp(&mut b);
    looking_glass::dress(&mut b);
    vigil(&mut b);
    curtain_rods(&mut b);
    picture_lamps(&mut b, l);
    signs(&mut b);
    // Last, because it goes around everything else.
    b.fine = true;
    flames::pipes(&mut b, l);
    wiring::run(&mut b, l);
    scraps::run(&mut b, l);
    b.fine = false;
    pave(&mut b, l);
    b
}

/// Storey number for the ground of the streets, which hall.rs draws with the wet
/// road shader.
pub(super) const STREET: i32 = 99;
/// Ground slabs, cut into pieces with their own lamps.
fn pave(b: &mut Builder, l: &Level) {
    for (index, s) in l.w.iter().enumerate().filter(|(_, s)| s.kind == Kind::Ground) {
        let size = s.h * 2.;
        let (nx, nz) = ((size.0 / 8.).ceil(), (size.2 / 8.).ceil());
        let step = V(size.0 / nx, 0., size.2 / nz);
        for i in 0..nx as i32 {
            for j in 0..nz as i32 {
                let low = V(s.p.0 - s.h.0 + step.0 * i as f32, 0., s.p.2 - s.h.2 + step.2 * j as f32);
                let high = low + step;
                let mut batch = Batch::default();
                batch.color(0x344051, 1.);
                batch.normal(0., 1., 0.);
                batch.quad(low, Z * step.2, X * step.0);
                let shape = Shape::Flat { p: low, u: Z * step.2, v: X * step.0, n: Y, step: bake::spacing(0.) };
                let patches = vec![Patch { first: 0, count: 4, shape }];
                b.cells.insert((index as i32 * 100 + i, STREET, j), Cell { batch, patches, low, high });
            }
        }
    }
}

/// Skirting along the foot of interior walls and a shadow gap at the top.
fn trims(b: &mut Builder, s: &Block) {
    let thin = s.h.0.min(s.h.2) < 0.2;
    let long = s.h.0.max(s.h.2) > 0.25;
    let (low, high) = (s.p - s.h, s.p + s.h);
    let base = FLOOR.iter().any(|f| (low.1 - f).abs() < 0.02);
    if !(thin && long && base && s.h.1 > 0.6) || !matches!(s.kind, Kind::Panel | Kind::Wood) {
        return;
    }
    let out = if s.h.0 < s.h.2 { V(0.018, 0., 0.) } else { V(0., 0., 0.018) };
    b.slab(low - out, V(high.0, low.1 + 0.13, high.2) + out, TRIM);
    if s.h.1 > 1.9 {
        b.slab(V(low.0, high.1 - 0.09, low.2) - out, high + out, TRIM);
    }
}

/// Balustrade: posts, a handrail and thin cables.
fn rail(b: &mut Builder, low: V, high: V) {
    let along = if high.0 - low.0 > high.2 - low.2 { X } else { Z };
    let mid = (low + high) * 0.5;
    let long = (high - low).dot(along);
    let start = mid - along * (long * 0.5);
    let base = V(start.0, low.1, start.2);
    let h = high.1 - low.1;
    let home = level::homes::inside(mid) || level::eastside::inside(mid);
    let (hand, wire) = if home { (0x5d4a3c, 0x43382f) } else { (0x8f98a2, 0x6b747e) };
    b.rod(base + Y * h, base + Y * h + along * long, 0.032, PLATE, hand);
    for k in 1..5 {
        let y = Y * (h * k as f32 / 5.2);
        b.rod(base + y, base + y + along * long, 0.008, PLATE, wire);
    }
    let n = (long / 1.5).ceil() as i32;
    for i in 0..=n {
        let p = base + along * (long * i as f32 / n as f32);
        b.brick(p + Y * (h * 0.5), V(0.05, h, 0.05), TRIM);
    }
    if home {
        // Here nobody pays for light that people don't need. Boards and old
        // carpets close some of the gaps.
        for i in (0..n).filter(|i| (i * 7 + (mid.0 + mid.2 + low.1) as i32).rem_euclid(3) == 0) {
            let p = base + along * (long * (i as f32 + 0.5) / n as f32) + Y * (h * 0.45);
            let size = along * (long / n as f32 - 0.1) + V(0.02, h * 0.72, 0.02);
            let look = if i % 2 == 0 { Paint(RIBBED, 0x4e4238, 1.) } else { Paint(CARPET, 0x5c3430, 1.) };
            b.brick(p, size, look);
        }
        return;
    }
    if low.1 < 0.1 && shelter(mid) < 0.5 {
        // Along the edge of the platform a reflector per section is enough.
        b.brick(mid + Y * (h * 0.32), V(0.07, 0.05, 0.07) + along * 0.1, Paint(GLOW, 0x9a5a1a, 1.));
        return;
    }
    // Light strip under the handrail.
    b.brick(
        base + along * (long * 0.5) + Y * (h - 0.045),
        along * long + V(0.012, 0.012, 0.012),
        Paint(GLOW, 0x9fdcff, 1.),
    );
}

/// Server racks downstairs and in the archive, shelves everywhere else.
fn rack(b: &mut Builder, low: V, high: V) {
    let level = storey(low.1 + 0.1);
    let home = level::homes::inside(low) || level::eastside::inside(low);
    let front = if matches!(level, 0 | 2 | 3) && !home { LEDS } else { SHELF };
    let tint = match level {
        3 if !home => 0x57e4ff,
        0 if !home => 0x8dff9a,
        2 if !home => 0xbfe8ff,
        _ => 0x8a6a4c,
    };
    let frame = if front == LEDS { DARK } else { Paint(WOOD, 0x4a3426, 0.9) };
    b.slab(low, V(high.0, low.1 + 0.08, high.2), frame);
    b.slab(V(low.0, high.1 - 0.06, low.2), high, frame);
    // Bays of about 60 cm along the longer side, with the equipment set back. At the ends
    // too, or it would lie in the same plane as the frame and flicker.
    let along = if high.0 - low.0 > high.2 - low.2 { X } else { Z };
    let side = if along == X { Z } else { X };
    let long = (high - low).dot(along);
    let n = (long / 0.62).round().max(1.);
    let inset = side * 0.03 + along * 0.01;
    b.slab(low + Y * 0.08 + inset, high - Y * 0.06 - inset, Paint(front, tint, 1.));
    for i in 0..=n as i32 {
        let p = low + along * ((long - 0.05) * i as f32 / n);
        b.slab(p, p + along * 0.05 + side * (high - low).dot(side) + Y * (high.1 - low.1), frame);
    }
}

/// The nearest solid of a kind, to turn chairs towards their desks.
fn nearest(l: &Level, p: V, kind: Kind, reach: f32) -> Option<V> {
    l.w.iter()
        .filter(|b| b.kind == kind && (b.p.1 - p.1).abs() < 1.)
        .map(|b| {
            // Closest point on the footprint.
            let d = p - b.p;
            b.p + V(d.0.clamp(-b.h.0, b.h.0), 0., d.2.clamp(-b.h.2, b.h.2))
        })
        .filter(|q| (*q - p).flat().len() < reach)
        .min_by(|a, b| (*a - p).flat().len().total_cmp(&(*b - p).flat().len()))
}
/// The horizontal axis direction closest to `v`.
fn axis(v: V) -> V {
    if v.0.abs() > v.2.abs() {
        X * v.0.signum()
    } else {
        Z * v.2.signum()
    }
}

fn desk(b: &mut Builder, l: &Level, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let h = high.1 - low.1;
    let level = storey(s.p.1);
    let posh = level >= 4 || level == 0;
    let top = if posh { Paint(WOOD, 0x5a3c29, 0.6) } else { Paint(PLASTER, 0x9aa3aa, 0.5) };
    if h > 0.9 {
        // Counters: a solid front with a lit recess under the top.
        let inner = V(0.05, 0., 0.05);
        b.slab(low, V(high.0, low.1 + 0.1, high.2), TRIM);
        b.slab(low + inner + Y * 0.1, high - inner - Y * 0.12, if posh { Paint(WOOD, 0x4a3224, 0.8) } else { METAL });
        b.slab(low + inner * 1.6 + Y * (h - 0.12), high - inner * 1.6 - Y * 0.06, Paint(GLOW, 0x7fd6ff, 1.));
        b.slab(low + Y * (h - 0.06), high, if posh { Paint(MARBLE, 0x40454d, 0.3) } else { top });
        return;
    }
    b.slab(low + Y * (h - 0.045), high, top);
    let along = if s.h.0 > s.h.2 { X } else { Z };
    let side = if along == X { Z } else { X };
    let deep = side * (s.h.dot(side) * 2.);
    for t in [0., 1.] {
        let p = low + along * ((s.h.dot(along) * 2. - 0.05) * t);
        b.slab(p, p + along * 0.05 + deep + Y * (h - 0.045), TRIM);
    }
    // Drawers under one end.
    if s.h.dot(along) > 0.7 {
        let p = low + along * 0.05 + side * 0.06;
        b.slab(p + Y * 0.06, p + along * 0.42 + deep - side * 0.12 + Y * (h - 0.06), METAL);
    }
    monitors(b, l, s);
}
/// Monitors look at whoever sits closest.
fn monitors(b: &mut Builder, l: &Level, s: &Block) {
    let (level, high) = (storey(s.p.1), s.p + s.h);
    let along = if s.h.0 > s.h.2 { X } else { Z };
    let side = if along == X { Z } else { X };
    let seat = nearest(l, s.p, Kind::Seat, 2.4);
    let office = matches!(level, 0..=3) && s.h.dot(along) > 0.85;
    let Some(seat) = seat.filter(|_| office).or(if office { Some(s.p - side) } else { None }) else {
        return;
    };
    let towards = side * (seat - s.p).dot(side).signum();
    let n = (s.h.dot(along) * 2. / 1.7).max(1.) as i32;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 * 2. - 1.;
        let p = V(s.p.0, high.1, s.p.2) + along * (u * s.h.dot(along) + 0.18) - towards * (s.h.dot(side) * 0.45);
        monitor(b, p, along, towards, 0.62);
    }
}
fn monitor(b: &mut Builder, p: V, along: V, towards: V, wide: f32) {
    b.brick(p + Y * 0.01, along * 0.22 + towards.abs() * 0.16 + Y * 0.02, DARK);
    b.brick(p + Y * 0.12, along * 0.05 + towards.abs() * 0.03 + Y * 0.22, DARK);
    let c = p + Y * 0.36;
    b.brick(c, along * wide + towards.abs() * 0.028 + Y * 0.36, DARK);
    b.brick(
        c + towards * 0.012,
        along * (wide - 0.03) + towards.abs() * 0.014 + Y * 0.33,
        Paint(SCREEN, 0x79d8ff, 1.),
    );
}

fn seat(b: &mut Builder, l: &Level, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let level = storey(s.p.1);
    let hide = Paint(LEATHER, [0x2c3138, 0x30363f, 0x3a4046, 0x2b3036, 0x5a3a2a, 0x54402f][level.max(0) as usize], 1.);
    let h = high.1 - low.1;
    if s.h.0.max(s.h.2) > 0.4 {
        // Sofas and benches. The back faces away from the closest table.
        b.slab(low + V(0.06, 0., 0.06), V(high.0 - 0.06, low.1 + 0.12, high.2 - 0.06), TRIM);
        let along = if s.h.0 > s.h.2 { X } else { Z };
        let long = s.h.dot(along) * 2.;
        let n = (long / 0.95).round().max(1.);
        for i in 0..n as i32 {
            let p = low + along * (long * i as f32 / n) + Y * 0.12;
            let q = p + along * (long / n - 0.02) + (V(1., 0., 1.) - along) * (s.h * 2.).dot(V(1., 0., 1.) - along);
            b.slab(p, q + Y * (h - 0.12), hide);
        }
        return;
    }
    // Office chairs turn towards the desk. Bar stools (tall) have no back.
    b.brick(V(s.p.0, high.1 - 0.05, s.p.2), V(s.h.0 * 1.8, 0.1, s.h.2 * 1.8), hide);
    b.rod(V(s.p.0, low.1 + 0.05, s.p.2), V(s.p.0, high.1 - 0.1, s.p.2), 0.03, PLATE, 0x7a838d);
    for d in [X, Z] {
        b.brick(V(s.p.0, low.1 + 0.035, s.p.2), d * (s.h.0 * 1.9) + V(0.05, 0.04, 0.05), DARK);
    }
    if h < 0.6 {
        let away = nearest(l, s.p, Kind::Desk, 2.).map_or(Z * -1., |d| axis(s.p - d));
        let wide = V(away.2.abs(), 0., away.0.abs());
        let c = V(s.p.0, high.1 + 0.27, s.p.2) + away * (s.h.0 * 0.9);
        b.brick(c, wide * (s.h.0 * 1.7) + away.abs() * 0.07 + Y * 0.5, hide);
    }
}

fn planter(b: &mut Builder, low: V, high: V) {
    if level::eastside::inside(low) {
        return eastfront::trough(b, low, high);
    }
    let garden = storey(low.1 + 0.1) == 4;
    let shell = if garden { Paint(MARBLE, 0x2f343a, 0.4) } else { Paint(CONCRETE, 0x60666d, 0.9) };
    let rim = 0.09;
    let inner = V(rim, 0., rim);
    for (p, q) in [
        (low, V(high.0, high.1, low.2 + rim)),
        (V(low.0, low.1, high.2 - rim), high),
        (low, V(low.0 + rim, high.1, high.2)),
        (V(high.0 - rim, low.1, low.2), high),
    ] {
        b.slab(p, q, shell);
    }
    b.slab(low + inner, high - inner - Y * 0.07, Paint(CARPET, 0x2a1f17, 1.));
    // Glow at the foot, a quiet guide through the dark garden.
    b.slab(low - inner * 0.05 + Y * 0.02, V(high.0, low.1 + 0.055, high.2) + inner * 0.05, Paint(GLOW, if garden { 0xffc987 } else { 0x7fd6ff }, 1.));
}

fn machine(b: &mut Builder, low: V, high: V) {
    let size = high - low;
    let mid = (low + high) * 0.5;
    if size.0.min(size.2) < 0.3 {
        // Scanner gates in the lobby: a glass-thin arch leg with a light seam.
        b.slab(low, high, Paint(PLATE, 0x7d868f, 0.4));
        let (a, z) = (low - X * 0.006, high + X * 0.006);
        let seam = Paint(GLOW, 0x66f0ff, 1.);
        b.slab(V(a.0, high.1 - 0.13, low.2 + 0.1), V(z.0, high.1 - 0.1, high.2 - 0.1), seam);
        b.slab(V(a.0, low.1 + 0.1, low.2 + 0.1), V(z.0, high.1 - 0.13, low.2 + 0.13), seam);
        return;
    }
    if size.2 > 7. {
        // Turbines: a horizontal drum on a plinth, ringed with flanges.
        let r = (size.0 * 0.5).min(size.1 * 0.5) - 0.05;
        let axis = V(mid.0, high.1 - r, 0.);
        b.slab(low, V(high.0, low.1 + 0.7, high.2), Paint(CONCRETE, 0x4d4b47, 1.));
        let (a, z) = (axis + Z * (low.2 + 0.4), axis + Z * (high.2 - 0.4));
        b.round(mid, size, PLATE, |batch| {
            tube(batch, a, z, r * 0.9, r * 0.9, 0x57564f, 40);
            for i in 0..7 {
                let p = a + (z - a) * (i as f32 / 6.);
                tube(batch, p - Z * 0.09, p + Z * 0.09, r, r, 0x7a5a34, 40);
            }
        });
        for s in [-1., 1.] {
            b.brick(V(mid.0 + s * (r * 0.92), axis.1, mid.2), V(0.04, 0.07, size.2 * 0.7), Paint(GLOW, 0xffa640, 1.));
        }
        return;
    }
    let outside = shelter(high + Y * 0.3) < 0.5 && storey(low.1 + 0.1) == 0;
    let body = if outside {
        // Containers and skips in the streets, in faded colours.
        let c = [0x4e3a34, 0x2e4347, 0x4a4632, 0x37404e];
        Paint(RIBBED, c[(rand((low.0 * 3. + low.2) as i32) * 3.99) as usize], 1.)
    } else {
        Paint(RIBBED, 0x4b545e, 0.9)
    };
    let frame = V(0.05, 0.05, 0.05);
    b.slab(low + frame, high - frame, body);
    // Frame of square section along all twelve edges.
    for (e, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for s in [0., 1.] {
            for t in [0., 1.] {
                let p = low + u * ((size.dot(u) - 0.07) * s) + v * ((size.dot(v) - 0.07) * t);
                b.slab(p, p + e * size.dot(e) + (u + v) * 0.07, TRIM);
            }
        }
    }
    // Fan grilles on top and a status light at the front.
    if !outside && size.0.min(size.2) > 0.9 {
        let along = if size.0 > size.2 { X } else { Z };
        let n = (size.dot(along) / 1.5).round().max(1.) as i32;
        let r = (size.0.min(size.2) * 0.36).min(0.55);
        for i in 0..n {
            let p = V(mid.0, high.1, mid.2) + along * (size.dot(along) * ((i as f32 + 0.5) / n as f32 - 0.5));
            b.round(p, V(r * 2., 0.2, r * 2.), PLATE, |batch| {
                tube(batch, p - Y * 0.04, p + Y * 0.05, r, r * 0.96, 0x2b3138, 24);
                tube(batch, p, p + Y * 0.07, r * 0.8, r * 0.8, 0x0c0f13, 24);
                for k in 0..6 {
                    let a = k as f32 * std::f32::consts::PI / 6.;
                    let d = V(a.cos(), 0., a.sin()) * (r * 0.95);
                    tube(batch, p - d + Y * 0.08, p + d + Y * 0.08, 0.012, 0.012, 0x6b747e, 6);
                }
            });
        }
    }
    let lamp = if outside { 0xff8a3a } else { 0x7dff9b };
    b.brick(V(mid.0, high.1 - 0.16, high.2), V(0.24, 0.035, 0.03), Paint(GLOW, lamp, 1.));
}

/// Market stall: ribbed counter, goods on top, neon under a striped awning.
fn stall(b: &mut Builder, low: V, high: V) {
    let seed = (low.2 * 3.) as i32;
    let neon = [0xffc27a, 0xff4f8e, 0x63e8ff][(rand(seed) * 2.99) as usize];
    b.slab(low + V(0.05, 0., 0.05), high - V(0.05, 0.08, 0.05), Paint(RIBBED, 0x5a4237, 1.));
    b.slab(V(low.0, high.1 - 0.08, low.2), high, Paint(WOOD, 0x5c422f, 1.));
    let mid = (low + high) * 0.5;
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let p = V(mid.0 + s * (high.0 - low.0) * 0.48, low.1, mid.2 + t * (high.2 - low.2) * 0.48);
            b.rod(p, V(p.0, low.1 + 2.5, p.2), 0.03, PLATE, 0x6c747d);
        }
        // Tubes run the whole length under the roof.
        let p = V(mid.0 + s * 0.6, low.1 + 2.38, low.2);
        b.rod(p, p + Z * (high.2 - low.2), 0.022, GLOW, neon);
    }
    // Whatever else a stall sells (clutter.rs), in the middle of the counter there
    // is always a tray of memories: thin vials, most of them somebody's.
    let tray = V(mid.0, high.1 + 0.02, mid.2);
    b.brick(tray, V(0.52, 0.04, 0.44), Paint(PLATE, 0x23282e, 0.8));
    for x in [-1., 1.] {
        b.brick(tray + V(x * 0.25, 0.03, 0.), V(0.02, 0.06, 0.44), Paint(PLATE, 0x343b44, 0.7));
        b.brick(tray + V(0., 0.03, x * 0.21), V(0.52, 0.06, 0.02), Paint(PLATE, 0x343b44, 0.7));
    }
    for i in 0..20 {
        // A few have been sold.
        if rand(seed * 17 + i) < 0.2 {
            continue;
        }
        let p = tray + V(-0.19 + (i % 5) as f32 * 0.095, 0.02, -0.15 + (i / 5) as f32 * 0.10);
        let empty = rand(seed * 5 + i) < 0.35;
        let (skin, tint) = if empty { (PLATE, 0x59636c) } else { (GLOW, [neon, 0xd9a8ff, neon][i as usize % 3]) };
        b.rod(p, p + Y * 0.075, 0.009, skin, tint);
        b.rod(p + Y * 0.075, p + Y * 0.09, 0.011, PLATE, 0x8b949d);
    }
}

/// What a stall sells, in neon: standing on the edges of its roof, or on the front of
/// the counter if it has none.
fn stall_sign(b: &mut Builder, l: &Level, low: V, high: V) {
    let mid = (low + high) * 0.5;
    let trade = match (mid.0 as i32, mid.2.round() as i32) {
        (28, 16) => "STALL PARTS",
        (23, 10) => "STALL REPAIR",
        (28, 4) => "STALL TEA",
        (23, -2) => "STALL LUCK",
        (28, -8) => "STALL MEMORY",
        (23, -14) => "STALL BOOKS",
        (36, _) => "STALL NOODLES",
        _ => "STALL FISH",
    };
    let Some(shape) = neon::find(trade) else { return };
    let seed = (mid.2 * 3.) as i32 + mid.0 as i32;
    let colors = [(0xff4a80, 0x58d8ee), (0xffa648, 0xff4a80), (0x5cf0a8, 0xffa648), (0x49dbe6, 0xff5a90)][(rand(seed) * 3.99) as usize];
    let over = |r: &&Block| r.kind == Kind::Steel && r.h.1 < 0.1 && (r.p - mid).flat().len() < 0.1 && r.p.1 > high.1;
    if let Some(roof) = l.w.iter().find(over) {
        let top = roof.p.1 + roof.h.1;
        let walk = if mid.0 > 26. { X * -1. } else { X };
        for out in [walk, Z, Z * -1.] {
            let right = V(out.2, 0., -out.0);
            let edge = V(mid.0, top, mid.2) + out * (roof.h.dot(out.abs()) - 0.06);
            let tall = (2.2 / shape.wide * shape.tall).min(0.46);
            let half = shape.wide * tall / shape.tall * 0.5;
            // Two posts and a rail carry it.
            for s in [-1., 1.] {
                let foot = edge + right * (s * (half - 0.1)) - out * 0.03;
                b.rod(foot, foot + Y * (tall + 0.05), 0.012, PLATE, 0x32383f);
            }
            let rail = edge + Y * (tall * 0.5 + 0.06) - out * 0.03;
            b.rod(rail - right * half, rail + right * half, 0.010, PLATE, 0x32383f);
            b.neon(trade, edge + Y * (tall * 0.5 + 0.06), right, tall, colors);
        }
    } else {
        let long = if high.0 - low.0 > high.2 - low.2 { Z } else { X };
        for out in [long, long * -1.] {
            let right = V(out.2, 0., -out.0);
            let front = V(mid.0, low.1 + 0.62, mid.2) + out * (((high - low) * 0.5).dot(long) + 0.005);
            b.neon(trade, front, right, 0.4, colors);
        }
    }
}

fn bed(b: &mut Builder, low: V, high: V) {
    let clinic = storey(low.1 + 0.1) == 2 && high.1 - low.1 > 0.6;
    let h = high.1 - low.1;
    let along = if high.0 - low.0 > high.2 - low.2 { X } else { Z };
    if clinic {
        // Extraction couch: one pedestal, padded top, headrest ring.
        let mid = (low + high) * 0.5;
        b.brick(V(mid.0, low.1 + h * 0.4, mid.2), V(0.34, h * 0.8, 0.8), Paint(PLATE, 0x8b949d, 0.6));
        b.slab(low + Y * (h - 0.14), high, Paint(LEATHER, 0x9aa5ab, 0.8));
        let head = V(mid.0, high.1 + 0.16, low.2 + 0.24);
        b.round(head, V(0.7, 0.7, 0.3), PLATE, |batch| {
            for i in 0..16 {
                let at = |k: i32| {
                    let a = k as f32 * 0.196 * 1.15 - 0.25;
                    head + V(a.cos() * 0.3, a.sin() * 0.3, 0.)
                };
                tube(batch, at(i), at(i + 1), 0.022, 0.022, 0xaab3ba, 8);
            }
        });
        b.brick(head + Y * 0.31, V(0.12, 0.04, 0.08), Paint(GLOW, 0xff5f86, 1.));
        return;
    }
    let shabby = storey(low.1 + 0.1) < 0;
    let sheet = if shabby { 0x5c5647 } else { 0x8a8f98 };
    b.slab(low, V(high.0, low.1 + h * 0.5, high.2), if shabby { Paint(WOOD, 0x4a3a2c, 1.) } else { TRIM });
    b.slab(low + V(0.03, h * 0.5, 0.03), high - V(0.03, 0., 0.03), Paint(CARPET, sheet, 1.));
    let side = V(1., 0., 1.) - along;
    let wide = (high - low).dot(side);
    let p = low + side * (wide * 0.15) + along * 0.08;
    b.slab(p + Y * h, p + side * (wide * 0.7) + along * 0.35 + Y * (h + 0.1), Paint(LEATHER, 0xa4a8ac, 1.));
}

/// Columns of stored memories: glowing plasma behind steel rings.
fn core(b: &mut Builder, low: V, high: V) {
    let mid = (low + high) * 0.5;
    let r = (high.0 - low.0) * 0.5;
    let foot = V(mid.0, low.1, mid.2);
    let h = high.1 - low.1;
    b.round(mid, high - low, PLASMA, |batch| {
        // Split along its height so that the light swirl has enough vertices.
        let n = (h / 2.).ceil() as i32;
        for i in 0..n {
            let (a, z) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            tube(batch, foot + Y * (h * a), foot + Y * (h * z), r * 0.62, r * 0.62, 0x7fe6ff, 28);
        }
    });
    let n = (h / 1.2).ceil() as i32;
    b.round(mid, high - low, PLATE, |batch| {
        for i in 0..=n {
            // The last one ends a little below the light, or both lids would flicker.
            let y = Y * ((h - 0.13) * i as f32 / n as f32);
            tube(batch, foot + y, foot + y + Y * 0.12, r, r, 0x39424d, 28);
        }
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.;
            let d = V(a.cos(), 0., a.sin()) * (r * 0.92);
            tube(batch, foot + d, foot + d + Y * (h - 0.03), 0.035, 0.035, 0x59626e, 8);
        }
    });
}

fn pipe(b: &mut Builder, low: V, high: V) {
    let size = high - low;
    let mid = (low + high) * 0.5;
    let along = if size.0 > size.1.max(size.2) {
        X
    } else if size.1 > size.2 {
        Y
    } else {
        Z
    };
    let r = (size.dot(V(1., 1., 1.) - along) * 0.25).max(0.03);
    let half = along * (size.dot(along) * 0.5);
    b.round(mid, size, PLATE, |batch| {
        tube(batch, mid - half, mid + half, r, r, 0x6a4a3a, 20);
        for t in [-0.9, 0., 0.9] {
            let p = mid + half * t;
            tube(batch, p - along * 0.05, p + along * 0.05, r * 1.16, r * 1.16, 0x3f464e, 20);
        }
    });
}

/// Height of the ceiling above a point inside the building.
fn ceiling(p: V) -> f32 {
    if level::eastside::inside(p) {
        return level::eastside::ceiling(p);
    }
    let level = storey(p.1);
    match level {
        -1 if p.2 > -44. && p.0 < -17. => -1.,
        -1 => -0.1,
        5 => 29.6,
        _ => FLOOR[level as usize + 1] - 0.4,
    }
}
/// The direction a long box runs in, and the horizontal one across it.
fn grain(low: V, high: V) -> (V, V) {
    if high.0 - low.0 > high.2 - low.2 { (X, Z) } else { (Z, X) }
}
/// Threaded rods that hold something up, in pairs along its length.
fn hangers(b: &mut Builder, low: V, high: V, every: f32) {
    let (along, across) = grain(low, high);
    let top = ceiling(high);
    if top - high.1 > 2.5 {
        return;
    }
    let long = (high - low).dot(along);
    let n = (long / every).ceil().max(1.) as i32;
    let mid = (low + high) * 0.5;
    for i in 0..n {
        let p = mid + along * (long * ((i as f32 + 0.5) / n as f32 - 0.5));
        for s in [-1., 1.] {
            let q = p + across * (s * ((high - low).dot(across) * 0.5 - 0.03));
            b.rod(V(q.0, low.1, q.2), V(q.0, top, q.2), 0.009, PLATE, 0x3b4149);
        }
    }
}

/// Ventilation duct: sheet metal sections with flanged joints, hung from the
/// ceiling, in places with an outlet grille underneath.
fn duct(b: &mut Builder, low: V, high: V) {
    let (along, across) = grain(low, high);
    let long = (high - low).dot(along);
    let clean = storey(high.1) == 2;
    let skin = Paint(PLATE, if clean { 0x7d868c } else { 0x59564f }, 1.05);
    let lip = across * 0.03;
    b.slab(low + lip + Y * 0.03, high - lip - Y * 0.012, skin);
    // Two folds along the sides stiffen the sheet.
    let n = (long / 1.45).round().max(1.);
    let step = long / n;
    for i in 0..=n as i32 {
        let p = low + along * (step * i as f32 - 0.025).clamp(0., long - 0.05);
        b.slab(p, p + along * 0.05 + (high - low) - along * long, Paint(PLATE, 0x3c3f42, 1.));
    }
    let seed = (low.0 * 3. + low.2 * 17. + low.1 * 5.) as i32;
    for i in 0..n as i32 {
        if rand(seed + i * 13) > 0.3 {
            continue;
        }
        // Outlet with louvres.
        let c = (low + high) * 0.5 + along * (step * (i as f32 + 0.5) - long * 0.5);
        let c = V(c.0, low.1 + 0.012, c.2);
        b.brick(c, along * 0.8 + across * 0.5 + Y * 0.03, DARK);
        for k in -3..=3 {
            b.brick(c + along * (k as f32 * 0.1) - Y * 0.018, along * 0.03 + across * 0.46 + Y * 0.02, METAL);
        }
    }
    sheetmetal::edges(b, low, high, along, across);
    hangers(b, low, high, 2.9);
}

/// Girder with an I-shaped cross-section, riveted. Timber upstairs.
fn girder(b: &mut Builder, low: V, high: V) {
    let (along, across) = grain(low, high);
    let size = high - low;
    let long = size.dot(along);
    if storey(high.1) == 4 {
        let oak = Paint(WOOD, 0x4a3324, 0.95);
        b.slab(low, high, oak);
        hangers(b, low, high, 4.5);
        return;
    }
    // Red lead primer that has seen better days.
    let paint = Paint(PLATE, if storey(high.1) == 5 { 0x2c3036 } else { 0x4a332c }, 1.1);
    let flange = Y * 0.045;
    b.slab(low, V(high.0, low.1, high.2) + flange, paint);
    b.slab(V(low.0, high.1, low.2) - flange, high, paint);
    let web = across * (size.dot(across) * 0.5 - 0.025);
    b.slab(low + web, high - web, paint);
    let n = (long / 1.6).round().max(1.);
    for i in 0..=n as i32 {
        // Stiffening plates between the flanges.
        let p = low + along * ((long - 0.03) * i as f32 / n);
        b.slab(p + across * 0.02, p + along * 0.03 + across * (size.dot(across) - 0.02) + Y * size.1, paint);
    }
    hangers(b, low, high, 5.);
}

/// Cable tray: a ladder on rods, with bundles of cable lying in it.
fn tray(b: &mut Builder, low: V, high: V) {
    let (along, across) = grain(low, high);
    let size = high - low;
    let long = size.dot(along);
    let wide = size.dot(across);
    let rail = across * 0.03;
    b.slab(low, low + along * long + rail + Y * size.1, METAL);
    b.slab(high - along * long - rail - Y * size.1, high, METAL);
    let n = (long / 0.45).round().max(1.);
    for i in 0..=n as i32 {
        let p = low + along * ((long - 0.03) * i as f32 / n) + Y * 0.01;
        b.slab(p, p + along * 0.03 + across * wide + Y * 0.02, METAL);
    }
    let seed = (low.0 * 5. + low.2 * 23. + low.1 * 3.) as i32;
    let mid = V((low.0 + high.0) * 0.5, low.1 + 0.055, (low.2 + high.2) * 0.5);
    for i in 0..7 {
        let r = 0.016 + 0.016 * rand(seed + i);
        let side = (i as f32 / 6. - 0.5) * (wide - 0.16) + 0.02 * rand(seed + i + 40);
        let q = mid + across * side + Y * (0.02 * rand(seed + i + 80));
        let c = [0x15181c, 0x1d2126, 0x3a1f1c, 0x1b2a30, 0x15181c, 0x33301f, 0x1d2126][i as usize];
        b.rod(q - along * (long * 0.5), q + along * (long * 0.5), r, LEATHER, c);
    }
    hangers(b, low, high, 2.6);
}

/// Where the cable of a lamp ends. The buildings along the approach have storeys of
/// their own, so there it is the first thing above the lamp that really is a ceiling.
/// Otherwise the cable would stick out of the roof.
fn hung_from(l: &Level, p: V) -> f32 {
    if p.2 < -20. || p.1 < 0. {
        return ceiling(p);
    }
    let above = l.w.iter().filter(|b| b.kind.floor() && b.kind != Kind::Glass);
    let above = above.filter(|b| (b.p.0 - p.0).abs() < b.h.0 && (b.p.2 - p.2).abs() < b.h.2);
    above.map(|b| b.p.1 - b.h.1).filter(|low| *low > p.1).fold(ceiling(p), f32::min)
}

/// Visible lamps, one per light source, so light never comes from nowhere.
/// Broken ones hang there too, dark and crooked.
fn fixtures(b: &mut Builder, l: &Level) {
    let live = l.lamps.iter().map(|lamp| (lamp, true));
    // Fires are drawn in hearth.rs.
    let live = live.filter(|(lamp, _)| lamp.flicker >= 0.);
    for (lamp, works) in live.chain(l.dead.iter().map(|lamp| (lamp, false))) {
        let p = lamp.p;
        // Values above 1 tell the shader to flicker, see hall.frag.
        let beat = if lamp.flicker > 0. { 2. + lamp.flicker } else { 1. };
        let paint = if works { Paint(GLOW, lamp.color, beat) } else { Paint(PLASTER, 0x3a3f42, 0.6) };
        let top = hung_from(l, p);
        let sag = if works { 0. } else { 0.22 };
        match lamp.form {
            Form::Tube => {
                // Trough on two cables, open at the bottom.
                let along = lamps::tube(lamp).unwrap().unit();
                let across = V(1., 0., 1.) - along;
                for s in [-1., 1.] {
                    let q = p + along * (s * 0.66) + Y * (0.05 - sag * (s + 1.));
                    b.rod(q, V(q.0, top, q.2), 0.007, PLATE, 0x2b3036);
                }
                let (a, z) = (p - along * 0.75, p + along * 0.75 - Y * (sag * 2.));
                b.round(p, along * 1.5 + across * 0.24 + Y * 0.12, PLATE, |batch| {
                    // A roof of two slanted sheets.
                    batch.color(0x2b3138, 0.9);
                    for s in [-1., 1.] {
                        let edge = across * (s * 0.13) - Y * 0.02;
                        let n = (across * s + Y).unit();
                        for (n, order) in [(n, [0, 1, 2, 3]), (n * -1., [3, 2, 1, 0])] {
                            batch.normal(n.0, n.1, n.2);
                            let c = [a + Y * 0.07, z + Y * 0.07, z + edge, a + edge];
                            for k in order {
                                batch.vertex(c[k]);
                            }
                        }
                    }
                });
                b.round(p, along * 1.4 + V(0.04, 0.04, 0.04), paint.0, |batch| {
                    let first = batch.count();
                    let ends = [a + along * 0.05, z - along * 0.05];
                    for s in [-0.045, 0.045] {
                        tube(batch, ends[0] + across * s, ends[1] + across * s, 0.022, 0.022, paint.1, 10);
                    }
                    batch.gloss(first, paint.2);
                });
            }
            Form::Shade => {
                b.rod(p + Y * 0.16, V(p.0, top, p.2), 0.008, PLATE, 0x2b3036);
                b.round(p, V(0.6, 0.3, 0.6), PLATE, |batch| {
                    tube(batch, p - Y * 0.03, p + Y * 0.13, 0.27, 0.07, 0x33413c, 24);
                    tube(batch, p + Y * 0.11, p + Y * 0.2, 0.05, 0.04, 0x23282f, 12);
                });
                b.round(p, V(0.3, 0.1, 0.3), paint.0, |batch| {
                    let first = batch.count();
                    tube(batch, p - Y * 0.075, p - Y * 0.025, 0.1, 0.15, paint.1, 18);
                    batch.gloss(first, paint.2);
                });
            }
            Form::Bulb if p.1 > 0. && !level::eastside::unseen(p) => {
                b.round(p, V(0.4, 0.3, 0.4), GLOW, |batch| {
                    tube(batch, p - Y * 0.05, p + Y * 0.03, 0.16, 0.13, lamp.color, 16);
                });
                b.round(p, V(0.5, 0.3, 0.5), PLATE, |batch| {
                    tube(batch, p + Y * 0.03, p + Y * 0.12, 0.2, 0.1, 0x2b3138, 16);
                });
            }
            Form::Bulb | Form::Glow => {}
        }
    }
    // Cold light along every ledge of the south face.
    for (i, y) in FLOOR.iter().enumerate().skip(1) {
        let c = if i == 5 { 0xb8275f } else { 0x6d9db2 };
        b.slab(V(-18., y - 0.24, -33.31), V(18., y - 0.17, -33.27), Paint(GLOW, c, 1.));
    }
    // Neon at the corners of the building, from the street to the roof.
    for x in [-18.03, 18.03] {
        b.slab(V(x - 0.05, 0.3, -34.05), V(x + 0.05, 25., -33.93), Paint(GLOW, 0xa52456, 1.));
    }
    // Edge light on the rings around the Memory Tree.
    for y in [3.2, 7.6, 12.6, 17.6] {
        for s in [-1., 1.] {
            b.brick(V(s * 2.21, y - 0.15, -52.), V(0.03, 0.05, 4.4), Paint(GLOW, 0x8fe9ff, 1.));
            b.brick(V(0., y - 0.15, -52. + s * 2.21), V(4.4, 0.05, 0.03), Paint(GLOW, 0x8fe9ff, 1.));
        }
    }
}

/// The brass lamp over each painting. Its light is added in litter.rs.
fn picture_lamps(b: &mut Builder, l: &Level) {
    for t in l.things.iter().filter(|t| t.item.framed()) {
        let (s, c) = t.turn.sin_cos();
        let (out, side) = (V(s, 0., c), V(c, 0., -s));
        let size = t.item.size();
        let top = t.p + Y * (size.1 * 0.5 + 0.075);
        let lamp = top + out * 0.17;
        let half = side * (size.0 * 0.2);
        b.rod(top, lamp, 0.007, PLATE, 0x8a6c38);
        b.rod(lamp - half, lamp + half, 0.017, PLATE, 0x8a6c38);
        b.rod(lamp - half * 0.94 - Y * 0.007, lamp + half * 0.94 - Y * 0.007, 0.013, GLOW, 0xffd9a0);
    }
}

/// What the penthouse curtains hang from (clutter.rs has the curtains).
fn curtain_rods(b: &mut Builder) {
    const BRASS: u32 = 0x8a6c38;
    let y = FLOOR[5] + 3.68;
    for (from, to, wall) in [
        (V(-10.3, y, -42.3), V(-1.7, y, -42.3), Z), (V(1.7, y, -42.3), V(10.3, y, -42.3), Z),
        (V(-10.7, y, -54.25), V(-10.7, y, -45.2), X * -1.), (V(-10.7, y, -63.), V(-10.7, y, -58.9), X * -1.),
        (V(10.7, y, -54.25), V(10.7, y, -47.7), X),
    ] {
        b.rod(from, to, 0.022, PLATE, BRASS);
        let along = (to - from).unit();
        for end in [from, to] {
            // A knob at each end, and a bracket into the wall.
            b.rod(end - along * 0.035, end + along * 0.035, 0.042, PLATE, BRASS);
        }
        for i in 0..3 {
            let p = from + (to - from) * (0.02 + 0.48 * i as f32);
            b.rod(p, p + wall * 0.16, 0.012, PLATE, BRASS);
        }
    }
}

/// Everything on the walls of the back stairs: handrails, worn step edges, risers
/// in the corner, and the number of the storey in old paint.
fn stairwell(b: &mut Builder) {
    const WEST: f32 = -17.85;
    const EAST: f32 = -12.15;
    const EDGE: Paint = Paint(PLATE, 0x7a6428, 1.);
    let levels: Vec<f32> = [UNDER].into_iter().chain(FLOOR).collect();
    for (n, pair) in levels.windows(2).enumerate() {
        let (y, next) = (pair[0], pair[1]);
        let rise = (next - y) / 20.;
        let half = y + rise * 10.;
        // Two flights: north on the west side, back south on the east side.
        for (low, z, dir, sides) in [(y, -64., -1., [WEST, -15.08]), (half, -67.5, 1., [-14.92, EAST])] {
            let (left, right) = (sides[0].max(-17.7), sides[1].min(-12.3));
            for i in 0..10 {
                // Steel strip on the edge of every step. Boots have worn it down.
                let (top, front) = (low + rise * (i + 1) as f32, z + dir * 0.35 * i as f32);
                let (a, c) = (front - dir * 0.006, front + dir * 0.05);
                b.slab(V(left, top - 0.035, a.min(c)), V(right, top + 0.004, a.max(c)), EDGE);
            }
            for (k, x) in sides.into_iter().enumerate() {
                // Rails on both sides, with a level piece at either end.
                let x = x + if k == 0 { 0.08 } else { -0.08 };
                let at = |i: f32| V(x, low + rise * i + 0.98, z + dir * 0.35 * i);
                let (foot, head) = (at(0.), at(10.));
                let level = Z * (dir * 0.3);
                for (p, q) in [(foot - level, foot), (foot, head), (head, head + level)] {
                    b.rod(p, q, 0.022, PLATE, 0x59636c);
                }
                for i in [0.4, 3.6, 6.8, 9.8] {
                    let p = at(i);
                    let wall = V(x + if k == 0 { -0.08 } else { 0.08 }, p.1 - 0.07, p.2);
                    b.rod(p, wall, 0.011, PLATE, 0x3c444b);
                }
            }
        }
        // Painted straight onto the concrete next to the door.
        let name = ["B", "0", "1", "2", "3", "4"][n];
        b.letters(V(WEST + 0.012, y + 2.25, -62.7), Z * -1., name, 0.13, 0x59666b);
        b.letters(V(WEST + 0.012, y + 1.12, -62.7), Z * -1., "STAIR A", 0.02, 0x4b575c);
    }
    // Risers from the basement to the roof, and a cable that somebody added later.
    for (x, z, r, tint) in [(-17.7, -69.7, 0.075, 0x5c4231), (-17.5, -69.73, 0.05, 0x3d464e), (-12.28, -69.74, 0.035, 0x23282d)] {
        b.rod(V(x, UNDER, z), V(x, 25., z), r, PLATE, tint);
        for i in 0..16 {
            let y = UNDER + 1. + i as f32 * 1.95;
            b.slab(V(x - r - 0.03, y, -69.85), V(x + r + 0.03, y + 0.05, z + r + 0.02), DARK);
        }
    }
}

/// The pod the Retriever sleeps in. The solids are in level.rs.
fn kennel(b: &mut Builder) {
    let k = hunter::KENNEL;
    let at = |x: f32, y: f32, z: f32| k + V(x, y, z);
    // Stained padding inside, and clamps that hold it by the shoulders.
    b.slab(at(-0.36, 0.25, -0.42), at(0.36, 2.2, -0.36), Paint(CARPET, 0x3a3427, 1.));
    for x in [-1., 1.] {
        for y in [0.75, 1.45] {
            b.slab(at(x * 0.45 - 0.05, y, -0.2), at(x * 0.45 + 0.05, y + 0.12, 0.12), DARK);
        }
        // Light strips down the front edges, half of them long dead.
        for i in 0..6 {
            let y = 0.25 + i as f32 * 0.36;
            let lit = !(x > 0. && i % 3 == 1 || x < 0. && i == 4);
            let paint = if lit { Paint(GLOW, 0xb8ff3c, 1.) } else { DARK };
            b.slab(at(x * 0.50 - 0.018, y, 0.378), at(x * 0.50 + 0.018, y + 0.28, 0.392), paint);
        }
        // Feed lines from the ceiling.
        for (dx, r, tint) in [(0.30, 0.035, 0x4a4a3a), (0.18, 0.022, 0x7a3a1c)] {
            b.rod(at(x * dx, 2.5, -0.3), at(x * dx * 1.4, 4.6, -0.36), r, PLATE, tint);
        }
    }
    // Head panel with its number.
    b.slab(at(-0.55, 2.5, -0.4), at(0.55, 2.86, 0.3), Paint(PLATE, 0x2f3329, 0.8));
    b.letters(at(-0.40, 2.77, 0.306), X, "RETRIEVER 04", 0.0115, 0xb8ff3c);
    // A drain, and tape on the floor that keeps the staff at a distance.
    b.slab(at(-0.4, 0.002, -0.3), at(0.4, 0.012, 0.36), Paint(TREAD, 0x33362f, 0.9));
    for i in 0..9 {
        let x = -0.66 + i as f32 * 0.16;
        let c = if i % 2 == 0 { 0x8f7420 } else { 0x17181a };
        b.slab(at(x, 0.001, 0.62), at(x + 0.16, 0.007, 0.74), Paint(PLATE, c, 1.));
    }
}

/// Grave lights in coloured jars, in front of the people who keep watch (crowd.rs).
fn vigil(b: &mut Builder) {
    for i in 0..26 {
        // A loose heap: close together in the middle, a few strays outside.
        let (turn, out) = (rand(i * 3) * std::f32::consts::TAU, rand(i * 3 + 1));
        let at = crowd::VIGIL + V(turn.cos() * out * 1.25, 0., turn.sin() * out * 0.42 + 0.1);
        let (r, h) = (0.032 + 0.012 * rand(i + 70), 0.10 + 0.09 * rand(i + 90));
        let glow = [0xff5a1e, 0xff7a2c, 0xc42a18, 0xffa24a][i as usize % 4];
        let lit = i % 6 != 5;
        b.round(at + Y * (h * 0.5), V(r * 2., h, r * 2.), if lit { FLARE } else { PLATE }, |batch| {
            tube(batch, at + Y * 0.004, at + Y * h, r, r * 0.94, if lit { glow } else { 0x3a1512 }, 12);
            if lit {
                // Brighter where the flame is.
                tube(batch, at + Y * (h * 0.45), at + Y * (h * 0.72), r * 1.02, r * 1.0, 0xffc27a, 12);
            }
        });
        b.round(at + Y * (h + 0.012), V(r * 2., 0.03, r * 2.), PLATE, |batch| {
            tube(batch, at + Y * h, at + Y * (h + 0.022), r * 1.08, r * 0.8, 0x8a6a34, 12);
        });
    }
}

/// Lettering: the company on the facade, storey and room names inside.
fn signs(b: &mut Builder) {
    // The big one above the terrace hangs in a frame below the roof.
    b.letters(V(-4., 25.2, -12.86), X, "VOSS", 0.36, 0xd02a62);
    for x in [-4.4, 4.5] {
        b.slab(V(x - 0.06, 22.2, -13.), V(x + 0.06, 25.6, -12.9), DARK);
    }
    for y in [22.2, 23.9, 25.5] {
        b.slab(V(-4.4, y - 0.05, -13.02), V(4.5, y + 0.05, -12.94), DARK);
    }
    if neon::find("VOSS NEURAL").is_some() {
        b.neon("VOSS NEURAL", V(0., 5.62, -33.33), X, 1.15, (0x4fc9c0, WHITE));
    } else {
        b.letters(V(-6.8, 6.02, -33.32), X, "VOSS NEURAL", 0.13, 0x4fc9c0);
        b.letters(V(4.2, 5.7, -33.32), X, "SYSTEMS", 0.085, WHITE);
    }
    b.letters(V(-4.6, 24.4, -33.2), X, "REMEMBER US", 0.1, PINK);
    if neon::find("ARROW").is_some() {
        // Down to the station, for those who can't read.
        b.neon("ARROW", V(-30.0, 1.26, 0.55), X, 0.42, (0xff9a3c, 0xff4a80));
    }
    for (i, name) in ["L0  LOBBY", "L1  OFFICES", "L2  NEURAL LABS", "L3  ARCHIVE", "L4  GARDENS"]
        .into_iter()
        .enumerate()
    {
        let y = FLOOR[i] + 3.35;
        b.letters(V(-17.6, y, -61.88), X, name, 0.05, ICE);
        b.letters(V(15.4, y, -65.88), X, "LIFT", 0.05, GOLD);
        b.letters(V(-1.75, FLOOR[i] + 2.3, -61.88), X, ["LOCKERS", "PRINT", "SUPPLIES", "COOLING", "LINEN"][i], 0.036, WHITE);
    }
    // (corner, reading direction, text). Text on walls that face west or east
    // reads along Z.
    let north = Z * -1.;
    for (p, right, s, c) in [
        (V(-10.9, 2.5, -45.88), X, "SECURITY", ICE),
        (V(-8.88, 7.85, -51.2), north, "RECORDS", ICE),
        (V(-8.88, 12.85, -51.4), north, "HOLDING", RED),
        (V(-8.88, 17.85, -51.4), north, "NETWORK", ICE),
        (V(-8.88, 22.85, -47.2), north, "BOARDROOM", GOLD),
        (V(8.88, 7.85, -48.7), Z, "MEETING", ICE),
        (V(8.88, 12.85, -49.), Z, "CONSENT LAB", ICE),
        (V(8.88, 17.85, -53.3), Z, "ARCHIVE CORE", PINK),
        (V(-6.2, 12.75, -46.12), X * -1., "THEATRE", RED),
        (V(-28.4, 1.4, 0.55), X, "MERIDIAN STATION", GOLD),
        (V(-37.78, -2.4, -12.), north, "MERIDIAN", GOLD),
        (V(-18.22, -2.9, -43.4), Z, "GENERATOR HALL", GOLD),
    ] {
        b.letters(p, right, s, 0.04, c);
    }
    // The name of the station stands free on its parapet. Without a back whoever comes down
    // the alley from the north would read it in a mirror.
    b.slab(V(-28.45, 1.04, 0.44), V(-24.55, 1.5, 0.48), METAL);
    for x in [-27.7, -25.3] {
        b.slab(V(x - 0.03, 0.99, 0.38), V(x + 0.03, 1.46, 0.44), DARK);
    }
}

#[test]
fn walls_that_go_on_have_no_worn_edge() {
    let wall = |x: f32| Block { p: V(x, 1.5, -500.), h: V(1., 1.5, 0.1), kind: Kind::Concrete };
    let b = Builder::new(&[wall(0.), wall(2.)]);
    // The front of the left wall, from its lower left corner: the right side runs on
    // into the second wall, the left side and the top are free.
    let front = b.rims(V(-1., 0., -499.9), (X * 2., Y * 3.), Z, V(-1., 0., -499.9), (X * 2., Y * 3.));
    assert_eq!(front[0][0], 0.);
    assert_eq!(front[1][0], 2.);
    assert!(front.iter().all(|c| c[1] == 50.));
    assert_eq!(front[2][3], 0.);
}

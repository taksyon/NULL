//! Draws the city around the platform: towers, bridges, billboards, traffic.
//!
//! `outskirts.rs` decides where things are. This file gives them a surface. The
//! windows come from photographs of real office blocks, projected onto the
//! towers. Everything a camera on the platform could never see is left out.
use super::*;
use std::cell::RefCell;
use crate::outskirts::{self, Span, Tower, DECK_EDGE, DEPTHS};

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glCompressedTexImage3D(
        k: u32, l: i32, f: u32, w: i32, h: i32, d: i32, b: i32, size: i32, data: *const u8,
    );
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
}
const ARRAY: u32 = 0x8c1a;
/// Texture units above those of hall.rs.
const PAINT: u32 = 19;
const LIGHTS: u32 = 20;

/// Photographed fronts: file, metres per repeat, groups of windows and storeys
/// per repeat, and how bright the windows are.
const FRONTS: [(&str, f32, f32, f32, f32); 8] = [
    ("023B", 29., 8., 8., 0.30),
    ("023C", 29., 8., 8., 0.42),
    ("021C", 42., 12., 12., 0.50),
    ("022B", 42., 12., 12., 0.34),
    ("022C", 42., 12., 12., 0.55),
    ("024C", 42., 8., 12., 0.60),
    ("025C", 42., 12., 12., 0.55),
    ("009", 54., 8., 16., 0.30),
];

/// Kinds of surface, see city.frag.
mod kind {
    pub const FRONT: f32 = 0.;
    pub const STONE: f32 = 1.;
    pub const LIGHT: f32 = 2.;
    pub const BOARD: f32 = 3.;
    pub const BODY: f32 = 5.;
    pub const LAMP: f32 = 6.;
}
// Materials of the interiors, by their place in `hall::MATERIALS`.
const CONCRETE: f32 = 0.;
const PLATE: f32 = 9.;
const RIBBED: f32 = 11.;

pub(super) struct City {
    program: u32,
    eye: i32,
    weather: i32,
    /// The towers in blocks, so that those out of sight can be left out.
    still: geometry::Depot,
    bounds: Vec<(V, V)>,
    hidden: hidden::Hidden,
    watches: [RefCell<hidden::Watch>; 2],
    traffic: Mesh,
}
/// Width of such a block in metres.
const BLOCK: f32 = 34.;
impl City {
    /// `looks` describes the materials that hall.rs has loaded. The signs on the
    /// towers are added to `signs`.
    pub unsafe fn load(legacy: bool, imported: bool, looks: &[[f32; 4]; 12], signs: &mut Vec<neon::Hung>) -> Self {
        let program = compile(include_str!("city.vert"), &lit(include_str!("city.frag")));
        glUseProgram(program);
        surface::sampler(program, "wear", 1);
        surface::sampler(program, "paints", hall::PAINTS as i32);
        surface::sampler(program, "fronts", PAINT as i32);
        surface::sampler(program, "windows", LIGHTS as i32);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        glUniform4fv(find(b"looks\0"), 12, looks.as_ptr());
        let pattern = FRONTS.map(|(_, size, columns, storeys, bright)| [size, columns, storeys, bright]);
        glUniform4fv(find(b"pattern\0"), 8, pattern.as_ptr());
        glUseProgram(0);
        fronts(imported);
        let mut all = Batch::default();
        still(&mut all, signs);
        // A tower that reaches into Lethe House must not show up in the rooms.
        all.clear_out(|p| crate::homes::inside(p) && p.1 > -0.5 && p.1 < 19.7);
        // Nobody ever stands behind the towers. The camera below the road counts too.
        let solid = level().w.iter().filter(|b| b.kind != Kind::City);
        let (low, high) = solid.fold((O, O), |(a, z), b| {
            let (p, q) = (b.p - b.h, b.p + b.h);
            (V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2)), V(z.0.max(q.0), z.1.max(q.1), z.2.max(q.2)))
        });
        let more = V(6., 6., 6.);
        all.face(V(low.0, low.1.min(-high.1), low.2) - more, high + more);
        let mut depot = geometry::Depot::new(legacy, false);
        let mut bounds = Vec::new();
        for part in all.split(BLOCK) {
            bounds.push(part.bounds());
            depot.add(part);
        }
        depot.finish();
        Self {
            program,
            eye: find(b"eye\0"),
            weather: find(b"weather\0"),
            still: depot,
            watches: std::array::from_fn(|_| RefCell::new(hidden::Watch::new(bounds.len()))),
            hidden: hidden::Hidden::load(legacy, include_str!("hall.vert"), bounds.clone()),
            bounds,
            traffic: Mesh::build(legacy, traffic),
        }
    }
    pub fn program(&self) -> u32 {
        self.program
    }
    /// `who`: the player's camera, or the one below the road.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, who: hall::Eye) {
        let eye = camera.eye;
        glUseProgram(self.program);
        glUniform3f(self.eye, eye.0, eye.1, eye.2);
        glUniform3f(self.weather, g.clock, 0., 0.);
        let mut list: Vec<(f32, usize)> = (self.bounds.iter().enumerate())
            .map(|(i, (low, high))| ((*low + *high) * 0.5, (*high - *low).len() * 0.5, i))
            .filter(|(mid, radius, _)| camera.sees(*mid, *radius))
            .map(|(mid, radius, i)| ((mid - eye).len() - radius, i))
            .collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        let list: Vec<usize> = list.into_iter().map(|(_, i)| i).collect();
        let watch = &self.watches[matches!(who, hall::Eye::Road) as usize];
        self.hidden.all_or_none(&mut watch.borrow_mut(), eye, &list, self.program, &self.still);
        self.traffic.draw();
    }
}

/// Upload the fronts. They stay compressed in video memory.
unsafe fn fronts(imported: bool) {
    let files: Vec<Vec<u8>> = FRONTS
        .iter()
        .map(|f| if imported { assets::read(&format!("facade_{}.nfc", f.0)) } else { assets::blank_front() })
        .collect();
    let parsed: Vec<_> = files
        .iter()
        .zip(FRONTS)
        .map(|(bytes, f)| assets::front(bytes).unwrap_or_else(|e| panic!("facade_{}: {e}", f.0)))
        .collect();
    let (size, levels) = (parsed[0].size, parsed[0].levels);
    assert!(parsed.iter().all(|f| f.size == size), "all fronts must have the same size");
    // Texture names 900 to 902 belong to hall.rs, those from 910 to post.rs.
    for (unit, id, format, block) in [(PAINT, 950, 0x83f3, 16), (LIGHTS, 951, 0x83f0, 8)] {
        glActiveTexture(33984 + unit);
        glBindTexture(ARRAY, id);
        let mut from = 0;
        for level in 0..levels {
            let side = (size >> level).max(1);
            let bytes = side.div_ceil(4).pow(2) * block;
            // One mip level of all fronts after each other.
            let mut data = Vec::with_capacity(bytes * parsed.len());
            for f in &parsed {
                let all = if unit == PAINT { f.colour } else { f.light };
                data.extend_from_slice(&all[from..from + bytes]);
            }
            let (side, count) = (side as i32, parsed.len() as i32);
            glCompressedTexImage3D(ARRAY, level as i32, format, side, side, count, 0, data.len() as i32, data.as_ptr());
            from += bytes;
        }
        glTexParameteri(ARRAY, 10241, 9987); // trilinear
        glTexParameteri(ARRAY, 10240, 9729);
        // Walls are mostly seen at a slant. Sharpen them (16x anisotropy).
        glTexParameteri(ARRAY, 0x84fe, 16);
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "tower fronts failed to upload");
}

// ---------------------------------------------------------------------------
// Drawing helpers
// ---------------------------------------------------------------------------

/// Repeatable random number from 0 to 1.
fn chance(i: i32) -> f32 {
    ((i as f32 * 57.31).sin() * 9241.7).fract().abs()
}
/// A box from its lowest and highest corners, in one of the interior materials.
fn stone(b: &mut Batch, low: V, high: V, paint: f32, tint: u32) {
    b.tag([kind::STONE, paint, 0., 0.]);
    cube(b, (low + high) * 0.5, (high - low).abs(), tint);
}
/// A shining box. `power` 1 is bright neon.
fn glow(b: &mut Batch, p: V, size: V, color: u32, power: f32) {
    b.tag([kind::LIGHT, power, 0., 0.]);
    cube(b, p, size, color);
}
fn rod(b: &mut Batch, a: V, z: V, r: f32, tint: u32) {
    b.tag([kind::STONE, PLATE, 0., 0.]);
    tube(b, a, z, r, r, tint, if r > 0.3 { 14 } else { 6 });
}
/// Two parallel chords with zigzag bracing between them, `rise` apart.
fn truss(b: &mut Batch, a: V, z: V, rise: V, r: f32, tint: u32) {
    rod(b, a, z, r, tint);
    rod(b, a + rise, z + rise, r, tint);
    let n = ((z - a).len() / (rise.len() * 1.3)).round().max(1.) as i32;
    let step = (z - a) * (1. / n as f32);
    for i in 0..n {
        let p = a + step * i as f32;
        rod(b, p, p + step * 0.5 + rise, r * 0.55, tint);
        rod(b, p + step * 0.5 + rise, p + step, r * 0.55, tint);
    }
}
/// A cable that hangs in a curve, `sag` metres lower in the middle.
fn cable(b: &mut Batch, a: V, z: V, sag: f32, r: f32) {
    b.tag([kind::STONE, PLATE, 0., 0.]);
    let at = |t: f32| a + (z - a) * t - Y * (sag * 4. * t * (1. - t));
    for i in 0..12 {
        tube(b, at(i as f32 / 12.), at((i + 1) as f32 / 12.), r, r, 0x14171c, 5);
    }
}
/// Can any place on the platform see a wall here that faces `n`?
fn in_view(p: V, n: V) -> bool {
    let [west, east, north, south] = DECK_EDGE;
    [(west, north), (west, south), (east, north), (east, south)]
        .into_iter()
        .any(|(x, z)| (V(x, 0., z) - p).dot(n) > 0.)
}

/// One side of a tower: a flat coordinate system to place things on.
#[derive(Clone, Copy)]
struct Wall {
    /// Lower left corner.
    from: V,
    /// Direction to the right as seen from outside.
    right: V,
    out: V,
    wide: f32,
}
impl Wall {
    /// `u` metres along the wall, `y` above the streets, `d` in front of it.
    fn at(&self, u: f32, y: f32, d: f32) -> V {
        V(self.from.0, y, self.from.2) + self.right * u + self.out * d
    }
    /// A box between two such points.
    fn slab(&self, b: &mut Batch, a: (f32, f32, f32), z: (f32, f32, f32), paint: f32, tint: u32) {
        stone(b, self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2), paint, tint);
    }
    fn light(&self, b: &mut Batch, a: (f32, f32, f32), z: (f32, f32, f32), color: u32, power: f32) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        glow(b, (p + q) * 0.5, (q - p).abs(), color, power);
    }
}
/// The sides of a box that can be seen from the platform.
fn walls(low: V, high: V) -> Vec<Wall> {
    let mid = (low + high) * 0.5;
    let half = (high - low) * 0.5;
    [(X, Z * -1.), (X * -1., Z), (Z, X), (Z * -1., X * -1.)]
        .into_iter()
        .map(|(out, right)| {
            let wide = half.dot(right.abs()) * 2.;
            let face = mid + out * half.dot(out.abs());
            Wall { from: V(face.0, low.1, face.2) - right * (wide * 0.5), right, out, wide }
        })
        .filter(|w| in_view(w.from + w.right * (w.wide * 0.5), w.out))
        .collect()
}

// ---------------------------------------------------------------------------
// Towers
// ---------------------------------------------------------------------------

const NEON: [u32; 6] = [0xff3680, 0x49dbe6, 0xffa648, 0x8d62ff, 0xff4a3c, 0x5cf0a8];
/// Shops and hotels with a sign on the wall.
const NAMES: [&str; 14] = [
    "HOTEL", "ZERO-K", "RAMEN", "SYNTH", "KOMA", "AXON", "EDEN", "24H", "NOVA", "CLINIC", "PAWN", "SAKE", "DREAMS",
    "LOANS",
];

fn still(b: &mut Batch, signs: &mut Vec<neon::Hung>) {
    for t in &outskirts::towers() {
        tower(b, t, signs);
    }
    for s in outskirts::spans().iter().filter(|s| !s.open) {
        span(b, s);
    }
    ties(b);
    roads(b);
}

fn tower(b: &mut Batch, t: &Tower, signs: &mut Vec<neon::Hung>) {
    let r = |k: i32| chance(t.seed * 37 + k);
    let tint = [0xcfd3da, 0xb9b2a8, 0xa9b4c4, 0xc6bcae][(r(0) * 3.99) as usize];
    let neon = NEON[(r(1) * 5.99) as usize];
    let tiers = t.tiers();
    for (i, &(low, high)) in tiers.iter().enumerate() {
        for (side, w) in walls(low, high).into_iter().enumerate() {
            // Shift the photograph by whole storeys, so that floors line up
            // around the corner and no two towers look alike.
            let (_, size, _, storeys, _) = FRONTS[t.front];
            let storey = size / storeys;
            let lift = storey * (r(2 + side as i32) * storeys).floor();
            b.tag([kind::FRONT, t.front as f32, (r(9) * 40.).floor() + side as f32 * 7., lift]);
            b.color(tint, 1.);
            b.normal(w.out.0, w.out.1, w.out.2);
            b.quad(w.from, w.right * w.wide, Y * (high.1 - low.1));
            if t.near {
                dress(b, t, i, side as i32, &w, (low.1, high.1), neon, signs);
            } else if i == 0 && r(20 + side as i32) > 0.45 {
                // Distant towers get by with a line of light or two.
                let u = if r(30) > 0.5 { 0.4 } else { w.wide - 0.4 };
                w.light(b, (u - 0.2, -20., 0.), (u + 0.2, high.1 * (0.4 + 0.6 * r(31)), 0.3), neon, 0.5);
            }
        }
        // Roof with a parapet.
        let edge = 0.6;
        stone(b, V(low.0 - 0.3, high.1, low.2 - 0.3), V(high.0 + 0.3, high.1 + edge, high.2 + 0.3), CONCRETE, 0x3a3d42);
        if i + 1 == tiers.len() && t.size.1 > 0. {
            crown(b, t, V(low.0, high.1 + edge, low.2), V(high.0, high.1 + edge, high.2), neon);
        }
    }
}

/// Piers, ledges, pipes, machines, balconies and signs on one wall.
#[allow(clippy::too_many_arguments)]
fn dress(b: &mut Batch, t: &Tower, tier: usize, side: i32, w: &Wall, (y0, y1): (f32, f32), neon: u32, signs: &mut Vec<neon::Hung>) {
    let r = |k: i32| chance(t.seed * 131 + tier as i32 * 977 + side * 53 + k);
    let base = y0.max(-70.);
    // Piers at the corners.
    for u in [0., w.wide - 1.1] {
        w.slab(b, (u, y0, -0.2), (u + 1.1, y1, 0.45), CONCRETE, 0x3d4148);
    }
    // Ledges, some with a line of light below them.
    let gap = 10.5 + 3.5 * (r(1) * 2.).floor();
    let mut y = (base / gap).ceil() * gap;
    while y < y1 - 3. {
        w.slab(b, (0., y, 0.), (w.wide, y + 0.55, 0.7), PLATE, 0x2c3036);
        if chance(t.seed * 7 + (y * 3.) as i32) > 0.62 {
            w.light(b, (1.4, y - 0.12, 0.4), (w.wide - 1.4, y, 0.52), neon, 0.45);
        }
        y += gap;
    }
    // Pipes and shafts running up the wall.
    for k in 0..3 {
        let u = 1.8 + r(10 + k) * (w.wide - 3.6);
        let (radius, top) = (0.12 + 0.22 * r(14 + k), base + (y1 - base) * (0.5 + 0.5 * r(18 + k)));
        if k == 2 {
            w.slab(b, (u, base, 0.), (u + 1.3, top, 0.8), RIBBED, 0x4a4f55);
        } else {
            rod(b, w.at(u, base, radius + 0.1), w.at(u, top, radius + 0.1), radius, [0x5a4236, 0x40474f][k as usize]);
        }
    }
    // Air conditioners, clustered around the height of the platform where they
    // can be made out.
    for k in 0..34 {
        let y = ((-9. + 22. * r(100 + k)).floor() + 0.3) * 3.5;
        if y < y0 + 2. || y > y1 - 2. {
            continue;
        }
        let u = 1.6 + r(200 + k) * (w.wide - 4.);
        let (a, z) = ((u, y, 0.), (u + 1.05, y + 0.75, 0.55));
        w.slab(b, a, z, PLATE, [0x6b7076, 0x575c60, 0x6e675c][k as usize % 3]);
        w.slab(b, (u + 0.12, y + 0.08, 0.5), (u + 0.72, y + 0.67, 0.565), PLATE, 0x111316);
        if r(300 + k) > 0.5 {
            // Its drain leaves a pipe down the wall.
            rod(b, w.at(u + 0.9, y, 0.12), w.at(u + 0.9, y - 7. * r(400 + k), 0.12), 0.035, 0x2b2e33);
        }
    }
    if tier > 0 {
        return;
    }
    // One column of balconies, or a fire escape, clear of the billboard.
    let mid = w.from + w.right * (w.wide * 0.5);
    let towards = (V(0.5, 0., -24.) - V(mid.0, 0., mid.2)).unit().dot(w.out) > 0.6;
    let screen = towards && matches!(t.seed, 1 | 5 | 8 | 10 | 13);
    let u = if screen { 1.3 } else { 2. + r(40) * (w.wide - 8.) };
    let floors = (-10..14).map(|j| j as f32 * 3.5 + 0.6).filter(|y| *y > y0 && *y < y1 - 4.);
    if r(41) > 0.5 {
        for (j, y) in floors.enumerate() {
            let k = 500 + j as i32 * 5;
            w.slab(b, (u, y - 0.16, 0.), (u + 3.2, y, 1.5), CONCRETE, 0x4c4f55);
            w.slab(b, (u, y, 1.42), (u + 3.2, y + 1., 1.5), if r(k) > 0.4 { RIBBED } else { PLATE }, 0x3f464d);
            for s in [0., 3.14] {
                w.slab(b, (u + s, y, 0.), (u + s + 0.06, y + 1., 1.5), PLATE, 0x2b3036);
            }
            if r(k + 1) > 0.62 {
                // A balcony door with a curtain behind it. The last number tells
                // city.frag where its lower edge is.
                let (p, q) = (w.at(u + 0.5, y + 0.3, 0.02), w.at(u + 1.5, y + 2.4, 0.06));
                b.tag([kind::LIGHT, 0.22, 0., 1000. + y + 0.3]);
                cube(b, (p + q) * 0.5, (q - p).abs(), if r(k + 2) > 0.5 { 0xffb066 } else { 0x7fc4d8 });
            }
            if r(k + 3) > 0.6 {
                // Laundry.
                w.slab(b, (u + 0.4, y + 1.2, 1.38), (u + 1.6, y + 2., 1.42), CONCRETE, [0x7a4a4a, 0x47607a, 0x77705c][j % 3]);
            }
        }
    } else {
        let mut up = false;
        for y in floors {
            w.slab(b, (u, y - 0.08, 0.1), (u + 4.4, y, 1.3), PLATE, 0x32383f);
            for h in [0.55, 1.05] {
                rod(b, w.at(u, y + h, 1.28), w.at(u + 4.4, y + h, 1.28), 0.03, 0x454c54);
            }
            let (a, z) = if up { (u + 0.5, u + 3.9) } else { (u + 3.9, u + 0.5) };
            for d in [0.35, 1.] {
                rod(b, w.at(a, y, d), w.at(z, y + 3.42, d), 0.05, 0x3b424a);
            }
            up = !up;
        }
    }
    // A sign with letters above each other, standing out from the wall.
    if r(60) > 0.25 {
        let name = NAMES[(r(61) * 13.99) as usize];
        let color = NEON[(r(62) * 5.99) as usize];
        let u = if r(63) > 0.5 && !screen { 1.6 } else { w.wide - 1.6 };
        banner(b, w, u, -4. + 26. * r(64), name, color, 0.55 + 0.35 * r(65), signs);
    }
    if screen {
        billboard(b, w, t.seed, signs);
    }
}

/// A sign standing out from the wall, with letters above each other on both sides.
#[allow(clippy::too_many_arguments)]
fn banner(b: &mut Batch, w: &Wall, u: f32, y: f32, name: &str, color: u32, power: f32, signs: &mut Vec<neon::Hung>) {
    if let Some(shape) = neon::find(name) {
        let row = 1.45;
        let (near, wide, tall) = (0.6, shape.wide * row, shape.tall * row);
        w.slab(b, (u - 0.13, y - 0.1, near - 0.08), (u + 0.13, y + tall + 0.1, near + wide + 0.08), PLATE, 0x14171c);
        for h in [y + 0.5, y + tall - 0.6] {
            w.slab(b, (u - 0.06, h, 0.), (u + 0.06, h + 0.12, near), PLATE, 0x30363d);
        }
        // A cable from the wall that nobody cared to hide.
        cable(b, w.at(u + 0.1, y + tall - 1.2, 0.), w.at(u + 0.1, y + tall - 0.4, near), 0.3, 0.02);
        for s in [-1., 1.] {
            let fault = if chance((y * 7.) as i32) > 0.7 { 0.1 + 0.9 * chance((y * 11.) as i32) } else { 0. };
            signs.push(neon::Hung {
                name: name.into(),
                mid: w.at(u, y + tall * 0.5, near + wide * 0.5) + w.right * (s * 0.135),
                right: if s > 0. { w.out * -1. } else { w.out },
                row,
                gap: 0.08,
                colors: (color, neon::partner(color)),
                power: power * 1.1,
                fault,
                circuit: Circuit::Street,
            });
        }
        return;
    }
    let z = 0.17; // size of one dot of the letters
    let step = 9. * z;
    let tall = step * name.len() as f32;
    let (near, far) = (0.6, 0.6 + 7. * z);
    w.slab(b, (u - 0.13, y - 0.3, near - 0.12), (u + 0.13, y + tall + 0.2, far + 0.12), PLATE, 0x14171c);
    for h in [y + 0.5, y + tall - 0.6] {
        w.slab(b, (u - 0.06, h, 0.), (u + 0.06, h + 0.12, near), PLATE, 0x30363d);
    }
    // Seen from either side it has to read from left to right.
    for s in [-1., 1.] {
        let n = w.right * s;
        let reading = if s > 0. { w.out * -1. } else { w.out };
        b.normal(n.0, n.1, n.2);
        for (i, c) in name.chars().enumerate() {
            // Now and then a letter has a bad contact.
            let fault = if chance((y * 7.) as i32 + i as i32 * 3) > 0.86 { -1. } else { 0. };
            b.tag([kind::LIGHT, power, fault, i as f32 * 1.7]);
            b.color(color, 1.);
            let top = y + tall - step * i as f32 - z;
            let left = w.at(u, top, if s > 0. { far - z } else { near + z }) + n * 0.15;
            glyphs(O, &c.to_string(), z, -z, |q, du, dv| b.quad(left + reading * q.0 + Y * q.1, reading * du.0, dv));
        }
    }
}

/// A screen of light points in a steel frame, with a line of text below.
fn billboard(b: &mut Batch, w: &Wall, seed: i32, signs: &mut Vec<neon::Hung>) {
    let (design, color, text) = match seed {
        1 => (0., 0xff2f6e, "VOSS REMEMBERS"),
        5 => (1., 0x35d6e8, "SELL A MEMORY"),
        8 => (0., 0x35d6e8, "WE KNOW YOU"),
        10 => (2., 0xff8a2a, "FORGET MORE"),
        _ => (1., 0xb04cff, "LIVE TWICE"),
    };
    let (wide, tall) = (10., 15.);
    // Number 5 stands behind Lethe House, and looks over its roof.
    let (u, y) = (w.wide * 0.5 - wide * 0.5 + 1.8, if seed == 5 { 27. } else { 9. });
    w.slab(b, (u - 0.4, y - 2.4, 0.5), (u + wide + 0.4, y + tall + 0.4, 1.0), PLATE, 0x1b1f25);
    for (s, h) in [(0.8, y), (wide - 0.8, y), (0.8, y + tall), (wide - 0.8, y + tall)] {
        rod(b, w.at(u + s, h - 1.2, 0.), w.at(u + s, h, 0.8), 0.1, 0x353b43);
    }
    b.color(color, 1.);
    b.normal(w.out.0, w.out.1, w.out.2);
    for (s, h) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
        b.tag([kind::BOARD, design, s, h]);
        b.vertex(w.at(u + wide * s, y + tall * h, 1.02));
    }
    if let Some(shape) = neon::find(text) {
        let row = (wide * 0.94 / shape.wide).min(1.5 / shape.tall);
        signs.push(neon::Hung {
            name: text.into(),
            mid: w.at(u + wide * 0.5, y - 1.2, 1.02),
            right: w.right,
            row,
            gap: 0.08,
            colors: (color, 0xcfe6f2),
            power: 0.8,
            fault: 0.,
            circuit: Circuit::Street,
        });
        return;
    }
    let z = wide / (text.len() as f32 * 6. - 1.) * 0.92;
    b.tag([kind::LIGHT, 0.7, 0., 0.]);
    let from = w.at(u + wide * 0.04, y - 0.5, 1.05);
    glyphs(O, text, z, -z, |q, du, dv| b.quad(from + w.right * q.0 + Y * q.1, w.right * du.0, dv));
}

/// Water tanks, cooling units, masts with a red light.
fn crown(b: &mut Batch, t: &Tower, low: V, high: V, neon: u32) {
    let r = |k: i32| chance(t.seed * 17 + 600 + k);
    let mid = (low + high) * 0.5;
    let size = high - low;
    let tall = 3. + 5. * r(0);
    let half = V(size.0 * (0.2 + 0.15 * r(1)), 0., size.2 * (0.2 + 0.15 * r(2)));
    stone(b, mid - half, mid + half + Y * tall, RIBBED, 0x3b4148);
    let top = mid + Y * tall;
    if t.near {
        for k in 0..5 {
            let p = low + V(size.0 * (0.12 + 0.76 * r(10 + k)), 0., size.2 * (0.12 + 0.76 * r(20 + k)));
            if k == 0 {
                // Water tank on legs.
                for (x, z) in [(-0.9, -0.9), (0.9, -0.9), (-0.9, 0.9), (0.9, 0.9)] {
                    rod(b, p + V(x, 0., z), p + V(x, 2., z), 0.09, 0x3a3f45);
                }
                rod(b, p + Y * 2., p + Y * 5., 1.5, 0x4e3f35);
                b.tag([kind::STONE, PLATE, 0., 0.]);
                tube(b, p + Y * 5., p + Y * 6., 1.55, 0.1, 0x35302c, 14);
            } else {
                stone(b, p - V(1.1, 0., 0.8), p + V(1.1, 1.5, 0.8), PLATE, 0x4b5158);
            }
        }
    }
    if r(3) > 0.35 {
        let mast = 7. + 15. * r(4);
        rod(b, top, top + Y * mast, 0.14, 0x3a4048);
        b.tag([kind::LIGHT, 1.2, 0.55, r(5)]);
        cube(b, top + Y * mast, V(0.5, 0.5, 0.5), 0xff2a20);
    }
    if r(6) > 0.6 {
        for (a, z) in [(V(low.0, 0., low.2), X * size.0), (V(low.0, 0., high.2), X * size.0), (V(low.0, 0., low.2), Z * size.2), (V(high.0, 0., low.2), Z * size.2)] {
            glow(b, a + Y * (low.1 + 0.1) + z * 0.5, z.abs() + V(0.14, 0.14, 0.14), neon, 0.6);
        }
    }
}

// ---------------------------------------------------------------------------
// What ties the platform to its neighbours
// ---------------------------------------------------------------------------

/// A closed bridge: floor and roof slabs, a band of windows, girders below.
fn span(b: &mut Batch, s: &Span) {
    let (d, side) = (s.along(), s.across());
    let long = (s.b - s.a).len();
    let half = s.wide * 0.5;
    let at = |along: f32, across: f32, y: f32| s.a + d * along + side * across + Y * y;
    let slab = |b: &mut Batch, p: V, q: V, paint, tint| stone(b, p, q, paint, tint);
    slab(b, at(0., -half, -0.5), at(long, half, 0.), CONCRETE, 0x4a4d52);
    slab(b, at(0., -half - 0.12, s.tall - 0.35), at(long, half + 0.12, s.tall), PLATE, 0x3b4149);
    // Inside it is dark, with lamps along the ceiling.
    slab(b, at(0.2, -half + 0.5, 0.), at(long, half - 0.5, s.tall - 0.4), PLATE, 0x121519);
    let n = (long / 2.) as i32;
    for k in [-1., 1.] {
        slab(b, at(0., k * half, 0.), at(long, k * (half - 0.14), 1.05), PLATE, 0x474e57);
        slab(b, at(0., k * half, s.tall - 0.95), at(long, k * (half - 0.14), s.tall - 0.3), PLATE, 0x474e57);
        for i in 0..=n {
            let u = long * i as f32 / n as f32;
            slab(b, at(u - 0.08, k * (half + 0.05), 0.), at(u + 0.08, k * (half - 0.16), s.tall - 0.3), PLATE, 0x2e343b);
            // Every other window is lit.
            if i < n && i % 2 == 0 {
                let (a, z) = (at(u + 0.2, k * (half - 0.48), s.tall - 1.35), at(u + 1.7, k * (half - 0.42), s.tall - 1.15));
                glow(b, (a + z) * 0.5, (z - a).abs(), if s.gate { 0xffb36b } else { 0x9fd6ea }, 0.4);
            }
        }
        // Girders below, as deep as a storey, resting on the tower.
        truss(b, at(0.4, k * (half - 0.3), -2.7), at(long, k * (half - 0.3), -2.7), Y * 2.1, 0.13, 0x3a3230);
    }
    for i in 0..=(long / 4.) as i32 {
        let u = 0.4 + i as f32 * 4.;
        rod(b, at(u, half - 0.3, -2.7), at(u, 0.3 - half, -2.7), 0.09, 0x3a3230);
        rod(b, at(u, half - 0.3, -2.7), at(u, 0.3 - half, -0.6), 0.07, 0x3a3230);
    }
    // Pipes and cables ride along on the roof and below the floor.
    for (across, r) in [(-0.9, 0.16), (-0.5, 0.1), (0.8, 0.22)] {
        rod(b, at(0.3, across, s.tall + r + 0.1), at(long, across, s.tall + r + 0.1), r, 0x4b3a30);
    }
    glow(b, at(long * 0.5, 0., s.tall + 0.5), V(0.16, 0.16, 0.16), 0xff2a20, 1.);
}

/// Struts, pipes, cables, and the columns the platform stands on.
fn ties(b: &mut Batch) {
    let [west, east, north, south] = DECK_EDGE;
    // Lattice struts from the towers up to the rim: (rim, foot at the tower).
    // The station sticks out below the west alley, so some start further down.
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
        truss(b, a - side, z - side, Y * -2.2, 0.24, 0x33302f);
        truss(b, a + side, z + side, Y * -2.2, 0.24, 0x33302f);
        // Foot on the wall of the tower.
        stone(b, z - V(1.6, 3.6, 1.6), z + V(1.6, 1., 1.6), CONCRETE, 0x3b3d40);
        // Work lamp at the rim.
        glow(b, a - Y * 0.35, V(0.3, 0.12, 0.3), 0xff9a3c, 0.9);
    }
    // Mains: water, steam and data between the buildings.
    for (a, d, long) in [
        (V(west, -1.9, 13.), X * -1., 16.),
        (V(west, -1.9, -61.5), X * -1., 16.),
        (V(east, -1.9, 14.), X, 15.),
        (V(east, -1.9, -58.), X, 15.),
        (V(16., -1.9, south), Z, 16.),
        (V(-13., -1.9, south), Z, 16.),
    ] {
        let across = V(-d.2, 0., d.0);
        for (u, r, tint) in [(-1.1, 0.42, 0x4f3a2e), (0., 0.3, 0x3f464e), (0.8, 0.2, 0x4f3a2e), (1.4, 0.2, 0x3a4a48)] {
            let p = a + across * u;
            rod(b, p, p + d * long, r, tint);
            for k in 0..4 {
                let q = p + d * (1. + k as f32 * 4.4);
                rod(b, q, q + d * 0.25, r * 1.25, 0x2c3035);
            }
        }
        for k in 0..3 {
            let q = a + d * (2.5 + k as f32 * 5.);
            stone(b, q - across.abs() * 1.9 - V(0.12, 0.62, 0.12), q + across.abs() * 1.9 + V(0.12, -0.45, 0.12), PLATE, 0x2f3338);
        }
    }
    // Power lines overhead, from the roofs of the headquarters and from masts in
    // the streets.
    let mut seed = 0;
    for (a, z, sag) in [
        (V(18., 24.6, -38.), V(46., 31., -30.), 3.5),
        (V(18., 24.6, -39.), V(46., 30., -33.), 4.2),
        (V(18., 14., -50.), V(46., 17., -52.), 3.),
        (V(18., 13.6, -50.5), V(46., 15., -54.), 3.8),
        (V(18., 9., -36.), V(46., 9.5, -16.), 2.6),
        (V(18., 9., -66.), V(46., 12., -70.), 2.8),
        (V(-18., 24.6, -37.), V(-46., 28., -38.), 3.5),
        (V(-18., 24.6, -58.), V(-46., 33., -52.), 4.),
        (V(-18., 13., -36.), V(-46., 11., -27.), 2.6),
        (V(-18., 12.6, -36.4), V(-46., 9.6, -28.), 3.4),
        (V(-18., 9., -66.), V(-46., 13., -66.), 2.8),
        (V(18.5, 16., 0.), V(46., 19., 8.), 2.8),
        (V(18.5, 7.4, -7.), V(46., 9., -12.), 2.4),
        (V(-18.5, 15.6, -5.), V(-46., 20., 6.), 2.8),
        (V(-20.6, 7.4, 9.4), V(-46., 8., 12.), 2.4),
        (V(-10., 24.6, -70.), V(-18., 30., -88.), 2.),
        (V(12., 24.6, -70.), V(20., 27., -88.), 2.),
    ] {
        seed += 1;
        cable(b, a, z, sag, 0.035);
        cable(b, a - Y * 0.4, z - Y * 0.9, sag * 1.15, 0.022);
        if seed % 3 == 2 {
            // Somebody hung lanterns on it.
            for k in 1..9 {
                let t = k as f32 / 9.;
                let p = a + (z - a) * t - Y * (sag * 4. * t * (1. - t) + 0.28);
                b.tag([kind::LIGHT, 0.55, if chance(seed * 11 + k) > 0.85 { -1. } else { 0. }, k as f32]);
                tube(b, p, p - Y * 0.34, 0.12, 0.12, if seed % 2 == 0 { 0xff5a3a } else { 0xffa24a }, 8);
            }
        }
    }
    // Columns down to the old city.
    for (x, z) in [
        (-29., 14.), (-29., -40.), (-29., -64.), (30., 14.), (30., -14.), (30., -44.), (30., -66.),
        (-14., 23.), (15., 23.), (-12., -69.), (13., -69.), (-36., -14.),
    ] {
        let top = if x == -36. || z == -69. { -7. } else { -1. };
        stone(b, V(x - 1.8, DEPTHS, z - 1.8), V(x + 1.8, top, z + 1.8), CONCRETE, 0x484a4c);
        for y in [-14., -30., -46.] {
            stone(b, V(x - 2.1, y, z - 2.1), V(x + 2.1, y + 1., z + 2.1), PLATE, 0x33363a);
            glow(b, V(x, y + 1.4, z), V(3.7, 0.1, 3.7), 0xff8c30, 0.35);
        }
    }
    // The edge of the deck: a steel beam below the kerb, warning lights on it.
    for (a, z, out) in [
        (V(west, 0., north), V(west, 0., south), X * -1.),
        (V(east, 0., north), V(east, 0., south), X),
        (V(west, 0., south), V(east, 0., south), Z),
        (V(west, 0., north), V(-18., 0., north), Z * -1.),
        (V(18., 0., north), V(east, 0., north), Z * -1.),
    ] {
        stone(b, a - Y * 0.45 - out * 0.1, z - Y * 0.02 + out * 0.3, PLATE, 0x2d3239);
        stone(b, a - Y * 1.5 - out * 0.1, z - Y * 1.2 + out * 0.3, PLATE, 0x2d3239);
        let along = (z - a).unit();
        let n = ((z - a).len() / 6.) as i32;
        for i in 0..=n {
            let p = a + along * ((z - a).len() * i as f32 / n as f32);
            stone(b, p - along.abs() * 0.12 - Y * 1.5, p + along.abs() * 0.12 + out * 0.4, PLATE, 0x383e46);
            glow(b, p + out * 0.42 - Y * 0.24, V(0.14, 0.14, 0.14), 0xffa030, 0.8);
        }
    }
}

/// Motorways between the towers, far below.
fn roads(b: &mut Batch) {
    for (mid, along, wide) in [
        (V(0., -40., 32.), X, 9.),
        (V(0., -52., -80.), X, 9.),
        (V(-39., -60., -24.), Z, 8.),
        (V(39., -46., -24.), Z, 8.),
    ] {
        let across = V(along.2, 0., along.0);
        let (a, z) = (mid - along * 200., mid + along * 200.);
        stone(b, a - across * (wide * 0.5) - Y * 1.4, z + across * (wide * 0.5), CONCRETE, 0x3c3c3e);
        for s in [-1., 1.] {
            let k = across * (s * wide * 0.5);
            stone(b, a + k, z + k + across * 0.3 + Y, CONCRETE, 0x46474a);
            for i in -18..=18 {
                let p = mid + along * (i as f32 * 11.) + k;
                rod(b, p, p + Y * 6., 0.1, 0x2f3338);
                glow(b, p + Y * 6. - k.unit() * 0.9, V(1., 0.14, 1.), 0xff9a42, 1.);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Traffic
// ---------------------------------------------------------------------------

/// Vehicles in lanes. The vertex shader moves them (city.vert).
fn traffic(b: &mut Batch) {
    // A point on the lane, whether it runs along Z, speed, vehicles.
    for (n, (p, z, speed, count)) in [
        (V(0., -38.4, 30.), false, 17., 13),
        (V(0., -38.4, 34.), false, -15., 12),
        (V(0., -50.4, -78.), false, 16., 11),
        (V(0., -50.4, -82.), false, -18., 11),
        (V(-37., -58.4, 0.), true, 15., 12),
        (V(-41., -58.4, 0.), true, -17., 12),
        (V(37., -44.4, 0.), true, 16., 12),
        (V(41., -44.4, 0.), true, -15., 12),
        // Flying ones, above and between the roofs.
        (V(0., -22., 31.), false, 23., 6),
        (V(0., 33., 33.), false, -26., 7),
        (V(0., 41., -80.), false, 24., 7),
        (V(-39., 27., 0.), true, 25., 6),
        (V(38.5, 35., 0.), true, -27., 7),
        (V(-40., 47., 0.), true, -22., 5),
        (V(0., 52., -31.), false, 29., 5),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..count {
            let r = |k: i32| chance(n as i32 * 100 + i * 7 + k);
            let start = 460. * (i as f32 + 0.7 * r(0)) / count as f32;
            let lane = p + Y * ((r(1) - 0.5) * if p.1 > -30. { 3. } else { 0. });
            vehicle(b, lane, z, start, speed * (0.92 + 0.16 * r(2)), r(3));
        }
    }
}
fn vehicle(b: &mut Batch, lane: V, z: bool, start: f32, speed: f32, model: f32) {
    let ahead = if z { Z } else { X } * speed.signum();
    let side = V(ahead.2, 0., ahead.0).abs();
    let van = model > 0.75;
    let (long, wide, tall) = if van { (6.4, 2.2, 2.1) } else { (4.6, 1.9, 0.8) };
    let mut part = |k: f32, u: f32, w: f32, y: f32, size: (f32, f32, f32), c: u32| {
        b.tag([k, start, speed, z as u8 as f32]);
        let half = ahead.abs() * (size.0 * 0.5) + side * (size.1 * 0.5) + Y * (size.2 * 0.5);
        let q = ahead * u + side * w + Y * y;
        // The normal of these is a point on the lane.
        b.color(c, 1.);
        for (e, f, g) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
            for s in [-1., 1.] {
                b.normal(lane.0, lane.1, lane.2);
                b.quad(q + e * (half.dot(e) * s) - f * half.dot(f) - g * half.dot(g), f * (half.dot(f) * 2.), g * (half.dot(g) * 2.));
            }
        }
    };
    let paint = [0x9a3030, 0x7f8c9c, 0x2f4d66, 0xb08a3a][(model * 13.) as usize % 4];
    part(kind::BODY, 0., 0., tall * 0.5, (long, wide, tall), paint);
    if !van {
        part(kind::BODY, -0.3, 0., tall + 0.3, (2.2, wide * 0.8, 0.6), 0x20262e);
    }
    for s in [-1., 1.] {
        part(kind::LAMP, long * 0.5, s * wide * 0.36, 0.45, (0.14, 0.42, 0.2), 0xe6f0ff);
        part(kind::LAMP, -long * 0.5, s * wide * 0.36, 0.5, (0.12, 0.5, 0.16), 0xff2418);
    }
    if lane.1 > -30. {
        // Lift engines glow below the ones that fly.
        part(kind::LAMP, 0., 0., -0.05, (long * 0.7, wide * 0.5, 0.06), if model > 0.5 { 0x2a86a0 } else { 0x7a3aa0 });
    }
}

//! Labels, screens, dials and the fronts of servers: everything flat that is too fine to be
//! built.
//!
//! tools/draw_prints.py paints it all on a few large pages (`labs.npr`), and prints_map.rs, which
//! the same tool writes, says where each [`Print`] lies on them. Here they are put on the things
//! that carpenter.rs builds. They are part of the scenery: the light of the room falls on them,
//! screens go dark with the power, and small lamps blink. Knobs and screws are only painted, but
//! the pictures know which way each spot faces, so that they shine like real ones.
//!
//! Two kinds are see-through and come after everything solid (`Hall::pools`): perforated doors,
//! and stains on whatever is behind them.
//!
//! Without the file the same faces are plain, and screens show the older lines of text.
use super::*;
use bake::{Patch, Shape};
use carpenter::Bench;
use fittings::{shelter, Builder, Cell, Paint, FINE};
use mesh::cross;

/// Surface types understood by prints.glsl, above those of fittings.rs.
pub(super) const PRINT: f32 = 30.;
const PIT: f32 = 33.;
const MESH: f32 = 34.;
const DECAL: f32 = 35.;
/// Whatever comes out of a mould or a paint shop. The gloss says what it is: below 2 plastic,
/// enamel or rubber, from 2 metal, from 4 cloth, from 6 hide.
pub(super) const SMOOTH: f32 = 36.;
/// Glass of instruments, flasks and cabinets, cleaner than any window.
const CLEAR: f32 = 37.;
/// A glass pipe full of something that takes up light and gives it back.
const LIQUID: f32 = 38.;

/// Added to the storey of a chunk that is blended over the finished scenery.
pub(super) const OVER: i32 = 3 * FINE;
const UNIT: u32 = slots::PRINTS.unit;
const PAGES: u32 = slots::PRINTS.name;
const ARRAY: u32 = 0x8c1a;
/// Texels along a page.
const SIDE: f32 = 2048.;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glCompressedTexImage3D(k: u32, l: i32, f: u32, w: i32, h: i32, d: i32, b: i32, bytes: i32, data: *const u8);
    fn glUniform2f(loc: i32, x: f32, y: f32);
}

/// A picture on one of the pages.
#[derive(Clone, Copy, Debug)]
pub(super) struct Print {
    layer: usize,
    /// There is a second picture behind it that says what it is made of.
    rich: bool,
    /// Left, top, width and height in texels.
    at: [f32; 4],
}
impl Print {
    pub const fn new(layer: usize, rich: bool, at: [i32; 4]) -> Self {
        Self { layer, rich, at: [at[0] as f32, at[1] as f32, at[2] as f32, at[3] as f32] }
    }
    /// One of several pictures of the same size on a sheet, counted row by row.
    pub fn cell(self, i: usize, across: usize, down: usize) -> Self {
        let i = i % (across * down);
        let (w, h) = (self.at[2] / across as f32, self.at[3] / down as f32);
        Self { at: [self.at[0] + (i % across) as f32 * w, self.at[1] + (i / across) as f32 * h, w, h], ..self }
    }
    /// Only a part of it: left, top, width and height as shares of the whole.
    pub fn part(self, x: f32, y: f32, w: f32, h: f32) -> Self {
        let [a, b, c, d] = self.at;
        Self { at: [(a + x * c).round(), (b + y * d).round(), (w * c).round(), (h * d).round()], ..self }
    }
    /// How wide it is for every metre of height.
    pub fn shape(self) -> f32 {
        self.at[2] / self.at[3]
    }
    /// Left, top, right and bottom as shares of the page. Whole texels survive the packing
    /// of geometry.rs exactly.
    fn edges(self) -> [f32; 4] {
        let [x, y, w, h] = self.at;
        [x / SIDE, y / SIDE, (x + w) / SIDE, (y + h) / SIDE]
    }
}

/// One flat face with four numbers per corner, lit like the rest of the room. `p` is the lower
/// left corner, `u` leads right and `v` up.
fn face(b: &mut Builder, over: bool, skin: f32, p: V, (u, v): (V, V), tint: [f32; 4], corners: [[f32; 4]; 4]) {
    let n = cross(u, v).unit();
    let mid = p + (u + v) * 0.5;
    let shade = shelter(mid + n * 0.1);
    let reach = (u.abs() + v.abs()) * 0.5;
    let small = b.fine;
    b.fine |= over;
    let put = |c: &mut Cell| {
        let shape = Shape::Flat { p, u, v, n, step: bake::spacing(shade) };
        c.patches.push(Patch { first: c.batch.count(), count: 4, shape });
        c.batch.tex(skin, shade, 0.);
        c.batch.tint(tint);
        c.batch.normal(n.0, n.1, n.2);
        c.batch.quad(p, u, v);
        c.batch.rims(corners);
    };
    if over {
        put(blended(b, mid, mid - reach, mid + reach));
    } else {
        put(b.cell(mid, mid - reach, mid + reach));
    }
    b.fine = small;
}
/// The chunk for blended things around `mid`. They have chunks of their own.
fn blended(b: &mut Builder, mid: V, low: V, high: V) -> &mut Cell {
    let key = ((mid.0 / 7.).floor() as i32, OVER + fittings::storey(mid.1), (mid.2 / 7.).floor() as i32);
    let empty = || Cell { batch: Batch::default(), patches: Vec::new(), low: V(1e9, 1e9, 1e9), high: V(-1e9, -1e9, -1e9) };
    let c = b.cells.entry(key).or_insert_with(empty);
    c.low = V(c.low.0.min(low.0), c.low.1.min(low.1), c.low.2.min(low.2));
    c.high = V(c.high.0.max(high.0), c.high.1.max(high.1), c.high.2.max(high.2));
    c
}
fn rgb(c: u32, a: f32) -> [f32; 4] {
    [(c >> 16) as f32 / 255., ((c >> 8) & 255) as f32 / 255., (c & 255) as f32 / 255., a]
}
/// A print anywhere in the world: lower left corner, and the way right and up with their
/// lengths. `light` is 0 for things that are lit by the room, 1 for a screen.
fn stick(b: &mut Builder, print: Print, p: V, uv: (V, V), tint: [f32; 4], light: f32, over: bool) {
    let [x, y, r, s] = print.edges();
    let page = print.layer as f32 + if print.rich { 32. } else { 0. };
    let at = |u, v| [u, v, page, light];
    face(b, over, if over { DECAL } else { PRINT }, p, uv, tint, [at(x, s), at(r, s), at(r, y), at(x, y)]);
}

/// Prints on furniture, in the measures of its [`Bench`].
impl Bench<'_> {
    /// Seen from the front: middle and size.
    pub fn print(&mut self, print: Print, mid: V, (w, h): (f32, f32)) {
        self.stick(print, mid, (X * w, Y * h), 0xffffff, 1.);
    }
    /// Seen from anywhere: middle, and the way right and up with their lengths. The tint is
    /// multiplied, `gloss` as in Paint.
    pub fn stick(&mut self, print: Print, mid: V, (u, v): (V, V), tint: u32, gloss: f32) {
        let p = self.at(mid.0, mid.1, mid.2) - self.way(u.0, u.1, u.2) * 0.5 - self.way(v.0, v.1, v.2) * 0.5;
        let uv = (self.way(u.0, u.1, u.2), self.way(v.0, v.1, v.2));
        stick(self.b, print, p, uv, rgb(tint, gloss), 0., false);
    }
    /// The lit part of a screen. `bright` is 1 for a normal one.
    pub fn glass(&mut self, print: Print, mid: V, (w, h): (f32, f32), bright: f32) {
        let p = self.at(mid.0 - w * 0.5, mid.1 - h * 0.5, mid.2);
        let uv = (self.way(w, 0., 0.), self.way(0., h, 0.));
        // Old panels have turned a little yellow or blue.
        let age = self.dice(77 + (mid.0 * 10.) as i32);
        let tint = [0.92 + 0.08 * age, 0.95, 0.90 + 0.10 * (1. - age), 1.];
        stick(self.b, print, p, uv, tint, bright.max(0.51), false);
    }
    /// Something of clear glass, turned on a lathe: (radius, height) from bottom to top.
    pub fn blown(&mut self, foot: V, profile: &[(f32, f32)], sides: usize) {
        let p = self.at(foot.0, foot.1, foot.2);
        let wide = profile.iter().map(|q| q.0).fold(0., f32::max);
        let (low, high) = (p - V(wide, 0., wide), p + V(wide, profile[profile.len() - 1].1, wide));
        let mid = (low + high) * 0.5;
        let c = blended(self.b, mid, low, high);
        let first = c.batch.count();
        c.batch.tex(CLEAR, shelter(mid), 0.);
        c.batch.color(0xffffff, 1.);
        let around = |k: usize| {
            let a = (k % sides) as f32 * std::f32::consts::TAU / sides as f32;
            V(a.cos(), 0., a.sin())
        };
        for i in 0..profile.len() - 1 {
            let ((r0, h0), (r1, h1)) = (profile[i], profile[i + 1]);
            let l = ((r1 - r0).powi(2) + (h1 - h0).powi(2)).sqrt().max(1e-6);
            let (no, nh) = ((h1 - h0) / l, (r0 - r1) / l);
            for k in 0..sides {
                for (r, h, k) in [(r0, h0, k), (r1, h1, k), (r1, h1, k + 1), (r0, h0, k + 1)] {
                    mesh::emit(&mut c.batch, p + around(k) * r + Y * h, around(k) * no + Y * nh);
                }
            }
        }
        let count = c.batch.count() - first;
        c.patches.push(Patch { first, count, shape: Shape::Line { a: p, b: p + Y * profile[profile.len() - 1].1 } });
    }
    /// A glass pipe that stands upright: its foot, height and radius. It is filled up to `full`
    /// metres with something of the colour `hue` that shines where a lamp shines into it.
    /// `lamps`: is there one at the foot, and one at the head? Pipes with different numbers
    /// never look alike.
    pub fn pipe(&mut self, foot: V, tall: f32, r: f32, lamps: (bool, bool), full: f32, number: f32, hue: u32) {
        const SIDES: usize = 12;
        let p = self.at(foot.0, foot.1, foot.2);
        let (mid, half) = (p + Y * (tall * 0.5), V(r, tall * 0.5, r));
        let c = self.b.cell(mid, mid - half, mid + half);
        let first = c.batch.count();
        c.batch.tex(LIQUID, shelter(mid), 0.);
        c.batch.color(hue, 1.);
        let around = |k: usize| {
            let a = (k % SIDES) as f32 * std::f32::consts::TAU / SIDES as f32;
            V(a.cos(), 0., a.sin())
        };
        let level = full.clamp(0., tall);
        for (low, high, wet) in [(0., level, 1.), (level, tall, 0.)] {
            if high - low < 0.002 {
                continue;
            }
            let far = |h: f32| [if lamps.0 { h } else { 9. }, if lamps.1 { tall - h } else { 9. }, number, wet];
            for k in 0..SIDES {
                for (h, k) in [(low, k), (high, k), (high, k + 1), (low, k + 1)] {
                    mesh::emit(&mut c.batch, p + around(k) * r + Y * h, around(k));
                }
                c.batch.rims([far(low), far(high), far(high), far(low)]);
            }
        }
        let count = c.batch.count() - first;
        c.patches.push(Patch { first, count, shape: Shape::Line { a: p + Y * 0.05, b: p + Y * (tall - 0.05) } });
    }
    /// A pane of glass that is part of a piece of furniture: lower left corner, width, height.
    pub fn pane(&mut self, p: V, (w, h): (f32, f32)) {
        let (p, uv) = (self.at(p.0, p.1, p.2), (self.way(w, 0., 0.), self.way(0., h, 0.)));
        let corners = [(0., 0.), (w, 0.), (w, h), (0., h)].map(|(x, y): (f32, f32)| [x, y, w - x, h - y]);
        face(self.b, true, CLEAR, p, uv, [1., 1., 1., 0.], corners);
    }
    /// Glass that is a mirror from its front and a window from its back.
    pub fn one_way(&mut self, p: V, (w, h): (f32, f32)) {
        let (p, uv) = (self.at(p.0, p.1, p.2), (self.way(w, 0., 0.), self.way(0., h, 0.)));
        let corners = [(0., 0.), (w, 0.), (w, h), (0., h)].map(|(x, y): (f32, f32)| [x, y, w - x, h - y]);
        face(self.b, true, CLEAR, p, uv, [1., 1., 1., 0.3], corners);
    }
    /// A sheet of perforated steel with a frame around it: lower left corner, width, height.
    pub fn mesh(&mut self, p: V, (w, h): (f32, f32), paint: Paint) {
        let (p, uv) = (self.at(p.0, p.1, p.2), (self.way(w, 0., 0.), self.way(0., h, 0.)));
        let corners = [(0., 0.), (w, 0.), (w, h), (0., h)].map(|(x, y): (f32, f32)| [x, y, w - x, h - y]);
        face(self.b, true, MESH, p, uv, rgb(paint.1, paint.2), corners);
    }
}
/// A stain, a scratch or soot on a wall or a floor, 2 mm away from it: middle, and the way
/// right and up with their lengths.
pub(super) fn mark(b: &mut Builder, print: Print, mid: V, (u, v): (V, V), tint: u32, rough: f32) {
    stick(b, print, mid - (u + v) * 0.5, (u, v), rgb(tint, rough), 0., true);
}
/// A hole in the raised floor, 60 cm square, where a tile has been taken up. Its corner with
/// the lowest x and z. The picture lies a hair above the floor and only looks deep.
pub(super) fn pit(b: &mut Builder, corner: V) {
    let [x, y, ..] = prints_map::BUNDLE.edges();
    let layer = prints_map::BUNDLE.layer as f32;
    let at = |u, v| [u, v, layer, 0.];
    face(b, false, PIT, corner + V(0., 0.003, 0.6), (X * 0.6, Z * -0.6), [x, y, 0., 1.], [at(0., 1.), at(1., 1.), at(1., 0.), at(0., 0.)]);
}

/// The size of the pages and the bytes of each layer.
fn pages(data: &[u8]) -> Option<(usize, Vec<&[u8]>)> {
    let word = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
    let (size, count) = (word(4)?, word(8)?);
    let one: usize = (0..12).map(|i| (2048usize >> i).div_ceil(4).pow(2) * 16).sum();
    let whole = data.starts_with(b"NPR1") && size == SIDE as usize && count == prints_map::LAYERS && data.len() == 12 + one * count;
    whole.then(|| (size, data[12..].chunks_exact(one).collect()))
}
/// Bring the pages onto the graphics card and tell the shader of hall.rs, which has to be the
/// one in use, whether they are there.
pub(super) unsafe fn load(program: u32, imported: bool) {
    surface::sampler(program, "prints", UNIT as i32);
    let file = if imported { assets::find("labs.npr") } else { None };
    let found = file.as_deref().and_then(pages);
    if file.is_some() && found.is_none() {
        eprintln!("labs.npr does not fit this version of the game. Run tools/draw_prints.py.");
    }
    glActiveTexture(33984 + UNIT);
    glBindTexture(ARRAY, PAGES);
    if let Some((size, layers)) = &found {
        let mut from = 0;
        for level in 0..=size.ilog2() {
            let side = size >> level;
            let bytes = side.div_ceil(4).pow(2) * 16;
            // The file goes layer by layer, the graphics card wants size by size.
            let out: Vec<u8> = layers.iter().flat_map(|l| &l[from..from + bytes]).copied().collect();
            glCompressedTexImage3D(ARRAY, level as i32, 0x83f3, side as i32, side as i32, layers.len() as i32, 0, out.len() as i32, out.as_ptr());
            from += bytes;
        }
        glTexParameteri(ARRAY, 10241, 9987); // trilinear
        glTexParameteri(ARRAY, 10240, 9729);
        glTexParameteri(ARRAY, 0x84fe, 8); // stay sharp at a slant
    }
    for k in [10242, 10243] {
        glTexParameteri(ARRAY, k, if found.is_some() { 10497 } else { 0x812f });
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "prints failed to upload");
    glUniform2f(glGetUniformLocation(program, c"printing".as_ptr().cast()), found.is_some() as u8 as f32, 0.);
}
/// Before every picture: may the small lights blink?
pub(super) unsafe fn pace(program: u32) {
    glUniform3f(glGetUniformLocation(program, c"resting".as_ptr().cast()), lamps::calm() as u8 as f32, 0., 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_on_a_common_sheet_keep_to_their_own_part() {
        let sheet = Print::new(3, false, [100, 200, 512, 256]);
        assert_eq!(sheet.cell(5, 4, 4).at, [228., 264., 128., 64.]);
        assert_eq!(sheet.cell(21, 4, 4).at, sheet.cell(5, 4, 4).at);
        assert_eq!(sheet.part(0.5, 0., 0.5, 1.).at, [356., 200., 256., 256.]);
        assert!((sheet.shape() - 2.).abs() < 1e-6);
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_file_with_the_pages_fits_the_list_of_pictures() {
        // A copy of the game may lack it.
        if let Some(data) = assets::find("labs.npr") {
            assert!(pages(&data).is_some());
            assert!(pages(&data[..data.len() - 1]).is_none());
        }
    }
}

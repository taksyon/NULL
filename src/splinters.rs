//! Draws broken glass: the pieces of shards.rs in the air, on the floor and in the frame.
//!
//! Thousands of crumbs are one small shape for the graphics card, drawn again and again
//! with a few numbers for each copy: where it is, how it is turned, how large it is
//! (shards.vert). Three such shapes are enough: a crumb, a flat piece with up to eight
//! corners, and a square of littered floor.
//!
//! What has come to rest never changes again. It is sent to the card once per broken pane
//! and lies there as one still batch, in the order in which the pieces arrive, so that in
//! every picture it is enough to say how many of them are down already. Only what is in the
//! air is worked out anew for each picture, and there is a limit to that ([`MOST`]): when a
//! whole corridor of glass goes, the nearest panes get nearly all of their crumbs, and the
//! farther ones have to share what is left ([`shares`]).
//!
//! Still pieces are drawn with the world and get its calm edges. Flying ones are drawn after
//! the averaging of steady.rs, or they would only leave a smear.
use super::*;
use crate::cracks::{self, Spot};
use crate::glazing::Make;
use crate::shards::{self, Crumb, Fall, Leg, Pane, Sort, Turn};
use plumes::Puff;
use std::sync::{Arc as Shared, OnceLock};

extern "C" {
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glGenVertexArrays(n: i32, ids: *mut u32);
    fn glBindVertexArray(id: u32);
    fn glDeleteVertexArrays(n: i32, ids: *const u32);
    fn glGenBuffers(n: i32, ids: *mut u32);
    fn glBindBuffer(target: u32, id: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glDeleteBuffers(n: i32, ids: *const u32);
    fn glEnableClientState(array: u32);
    fn glVertexPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glGetAttribLocation(program: u32, name: *const u8) -> i32;
    fn glEnableVertexAttribArray(index: u32);
    fn glVertexAttribPointer(index: u32, size: i32, kind: u32, normalized: u8, stride: i32, ptr: *const c_void);
    fn glVertexAttribDivisor(index: u32, divisor: u32);
    fn glDrawArraysInstanced(mode: u32, first: i32, count: i32, copies: i32);
    fn glPolygonOffset(factor: f32, units: f32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
    fn glUniform1f(loc: i32, x: f32);
    fn glActiveTexture(unit: u32);
    fn glGenerateMipmap(t: u32);
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
}
const ARRAY: u32 = 0x8892;
const STATIC: u32 = 0x88e4;
const STREAM: u32 = 0x88e0;
/// Fixed names of the pictures of crumbs and of splinters, and the texture unit where the
/// shader finds one of the two. It is the crumbs, but for the litter of plain glass.
const GRAIN: u32 = slots::GRAIN.name;
const SHREDS: u32 = GRAIN + 1;
const UNIT: u32 = slots::GRAIN.unit;

/// Crumbs and flat pieces that are in the air in one picture, at the most: in full quality
/// and in the low one.
pub const MOST: [(usize, usize); 2] = [(2200, 1100), (730, 500)];
/// Broken panes farther away than this are not drawn any more, and litter fades out here.
const FAR: f32 = 75.;
const LITTER: f32 = 48.;
/// How much of the pane's border is hidden behind its frame, in metres. What stays in the
/// frame reaches this much farther in. Has to follow the look of whole panes.
const RIM: f32 = 0.012;
/// Light that gets through a centimetre of the glass. The colour of a pane, only stronger:
/// in a crumb it goes a long way.
fn tint(make: Make) -> V {
    match make {
        Make::Toughened => V(0.68, 0.94, 0.86),
        Make::Plain => V(0.80, 0.95, 0.85),
        Make::Wired => V(0.74, 0.90, 0.78),
    }
}

type Row = [f32; 4];
/// The numbers of a crumb, of a flat piece and of a square of floor.
type Bit = [Row; 4];
type Leaf = [Row; 8];
type Patch = [Row; 3];
// Kinds of flat pieces, like in shards.frag.
const TOUGH: f32 = 0.;
const PLAIN: f32 = 1.;
const WIRED: f32 = 2.;
const FRINGE: f32 = 3.;
fn kind(make: Make) -> f32 {
    match make {
        Make::Toughened => TOUGH,
        Make::Plain => PLAIN,
        Make::Wired => WIRED,
    }
}

/// One of the three ways to draw: a program, the shape that it repeats, and where it wants
/// the numbers of each copy.
struct Look {
    program: u32,
    slots: lamps::Slots,
    shape: u32,
    corners: i32,
    rows: Vec<i32>,
    /// Where it wants what [`light`] tells it.
    spots: [i32; SPOTS.len()],
}
const SPOTS: [&[u8]; 15] = [b"eye\0", b"tint\0", b"mood\0", b"lens\0", b"blow\0", b"whole\0", b"thick\0", b"free\0", b"ragged\0", b"cell\0", b"since\0", b"mesh\0", b"wordAt\0", b"wordArea\0", b"wordInk\0"];
/// The shaders of one shape.
fn text(name: &str) -> (String, String) {
    let head = format!("#version 120\n#extension GL_ARB_shader_texture_lod : enable\n#define {name}\n");
    let fragment = lit(&(head.clone() + include_str!("shards.frag"))).replace("// SHARED_ECHO", include_str!("echo.glsl"));
    (head + include_str!("shards.vert"), fragment)
}
/// And of all.
pub(super) fn texts() -> [(String, String); 3] {
    ["BIT", "LEAF", "PATCH"].map(text)
}
impl Look {
    unsafe fn load(name: &str, shape: &[Row], rows: &[&[u8]]) -> Self {
        let (vertex, fragment) = text(name);
        let program = compile(&vertex, &fragment);
        let slots = lamps::Slots::find(program);
        echo::Echo::sampler(program);
        surface::sampler(program, "grain", UNIT as i32);
        surface::sampler(program, "signs", panes::SIGNS_UNIT as i32);
        let mut buffer = 0;
        glGenBuffers(1, &mut buffer);
        glBindBuffer(ARRAY, buffer);
        glBufferData(ARRAY, std::mem::size_of_val(shape) as isize, shape.as_ptr().cast(), STATIC);
        glBindBuffer(ARRAY, 0);
        glUseProgram(0);
        let rows = rows.iter().map(|n| glGetAttribLocation(program, n.as_ptr())).collect();
        let spots = SPOTS.map(|n| glGetUniformLocation(program, n.as_ptr()));
        Self { program, slots, shape: buffer, corners: shape.len() as i32, rows, spots }
    }
}

/// Copies of one shape on the graphics card.
struct Copies {
    vao: u32,
    buffer: u32,
    /// From which copy on the program reads.
    from: usize,
}
impl Copies {
    unsafe fn new(look: &Look) -> Self {
        let mut new = Self { vao: 0, buffer: 0, from: 0 };
        glGenVertexArrays(1, &mut new.vao);
        glGenBuffers(1, &mut new.buffer);
        glBindVertexArray(new.vao);
        glBindBuffer(ARRAY, look.shape);
        glEnableClientState(0x8074);
        glVertexPointer(4, 0x1406, 0, std::ptr::null());
        new.point(look, 0);
        for &row in look.rows.iter().filter(|r| **r >= 0) {
            glEnableVertexAttribArray(row as u32);
            glVertexAttribDivisor(row as u32, 1);
        }
        glBindVertexArray(0);
        glBindBuffer(ARRAY, 0);
        assert_eq!(glGetError(), 0, "copies of glass");
        new
    }
    unsafe fn point(&mut self, look: &Look, from: usize) {
        let stride = look.rows.len() * 16;
        glBindBuffer(ARRAY, self.buffer);
        for (i, &row) in look.rows.iter().enumerate().filter(|(_, r)| **r >= 0) {
            glVertexAttribPointer(row as u32, 4, 0x1406, 0, stride as i32, (from * stride + i * 16) as *const c_void);
        }
        glBindBuffer(ARRAY, 0);
        self.from = from;
    }
    unsafe fn fill<const N: usize>(&self, copies: &[[Row; N]], usage: u32) {
        glBindBuffer(ARRAY, self.buffer);
        glBufferData(ARRAY, std::mem::size_of_val(copies) as isize, copies.as_ptr().cast(), usage);
        glBindBuffer(ARRAY, 0);
    }
    unsafe fn draw(&mut self, look: &Look, from: usize, to: usize) {
        if to <= from {
            return;
        }
        let count = (to - from) as i32;
        meter::drew(1, look.corners * count);
        glBindVertexArray(self.vao);
        if from != self.from {
            self.point(look, from);
        }
        glDrawArraysInstanced(4, 0, look.corners, count);
        glBindVertexArray(0);
    }
}
impl Drop for Copies {
    fn drop(&mut self) {
        unsafe {
            glDeleteVertexArrays(1, &self.vao);
            glDeleteBuffers(1, &self.buffer);
        }
    }
}

/// What never changes: the programs and their shapes.
pub(super) struct Splinters {
    bits: Look,
    leaves: Look,
    floor: Look,
}
impl Splinters {
    pub unsafe fn load() -> Self {
        // A prism with five corners. Third number: 1 in the middle of an end. Fourth: which
        // facet this is.
        let mut prism = Vec::new();
        for i in 0..5 {
            let (a, b) = (i as f32, ((i + 1) % 5) as f32);
            for (x, y) in [(a, -1.), (b, -1.), (b, 1.), (a, -1.), (b, 1.), (a, 1.)] {
                prism.push([x, y, 0., a]);
            }
            for (y, facet) in [(-1., 5.), (1., 6.)] {
                prism.extend([[0., y, 1., facet], [a, y, 0., facet], [b, y, 0., facet]]);
            }
        }
        // Eight triangles around the middle: which edge, and which end of it.
        let fan: Vec<Row> = (0..8).flat_map(|i| [0., 1., 2.].map(|end| [i as f32, end, 0., 1.])).collect();
        let square = [(0., 0.), (1., 0.), (1., 1.), (0., 0.), (1., 1.), (0., 1.)].map(|(x, y)| [x, y, 0., 1.]);
        grain();
        Self {
            bits: Look::load("BIT", &prism, &[b"place\0", b"turn\0", b"nature\0", b"way\0"]),
            leaves: Look::load("LEAF", &fan, &[b"cornersA\0", b"cornersB\0", b"cornersC\0", b"cornersD\0", b"place\0", b"turn\0", b"mid\0", b"nature\0"]),
            floor: Look::load("PATCH", &square, &[b"place\0", b"much\0", b"part\0"]),
        }
    }
    pub fn programs(&self) -> [u32; 3] {
        [self.bits.program, self.leaves.program, self.floor.program]
    }
}

/// Crumbs side by side, as a picture that can be repeated: the way to the middle of the crumb
/// in red and green, how far it is to its border in blue, and a number of its own in alpha.
fn crumbs() -> Vec<[u8; 4]> {
    // Half a metre with 56 by 56 crumbs.
    const SIDE: usize = 512;
    const N: i32 = 56;
    let mut dice = cracks::Dice::new(5);
    let points: Vec<(f32, f32, f32)> = (0..N * N).map(|_| (0.5 + 0.86 * dice.sway(), 0.5 + 0.86 * dice.sway(), dice.roll())).collect();
    let row = |y: usize| -> Vec<[u8; 4]> {
        (0..SIDE)
            .map(|x| {
                let q = ((x as f32 + 0.5) / SIDE as f32 * N as f32, (y as f32 + 0.5) / SIDE as f32 * N as f32);
                let (i, j) = (q.0.floor() as i32, q.1.floor() as i32);
                // The nearest two.
                let (mut best, mut next) = ((9e9f32, (0., 0.), 0.), 9e9f32);
                for (a, b) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
                    let p = points[((j + b).rem_euclid(N) * N + (i + a).rem_euclid(N)) as usize];
                    let d = ((i + a) as f32 + p.0 - q.0, (j + b) as f32 + p.1 - q.1);
                    let far = d.0.hypot(d.1);
                    if far < best.0 {
                        next = best.0;
                        best = (far, d, p.2);
                    } else {
                        next = next.min(far);
                    }
                }
                let byte = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
                // The way in units of 1/16 tile, as in shards.frag.
                let way = |d: f32| byte(0.5 + d / N as f32 * 16.);
                [way(best.1.0), way(best.1.1), byte((next - best.0) * 0.9), byte(best.2)]
            })
            .collect()
    };
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(12);
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..workers)
            .map(|k| s.spawn(move || (SIDE * k / workers..SIDE * (k + 1) / workers).flat_map(row).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    })
}
/// Splinters of plain glass as they lie on the floor, a millimetre to a point: how far it is
/// to the edge of the nearest one in red, its number in green, and in blue and alpha the way
/// out over that edge. The distance is what keeps the edges sharp for whoever bends down.
fn shreds() -> Vec<[u8; 4]> {
    const SIDE: i32 = 512;
    let mut dice = cracks::Dice::new(11);
    // The large ones first, the small ones find some room between them. Half their length.
    let mut sizes: Vec<f32> = (0..2400).map(|_| 1.8 + 16.5 * dice.roll().powi(4)).collect();
    sizes.sort_by(|a, b| b.total_cmp(a));
    let mut field = vec![(-9f32, 0f32, (0f32, 0f32)); (SIDE * SIDE) as usize];
    let at = |x: f32, y: f32| ((y.floor() as i32).rem_euclid(SIDE) * SIDE + (x.floor() as i32).rem_euclid(SIDE)) as usize;
    for size in sizes {
        for _ in 0..5 {
            let mid = (dice.roll() * SIDE as f32, dice.roll() * SIDE as f32);
            // Corners on an ellipse, so that no side is ever hollow. Most are long and narrow.
            let (n, slim, (s, c)) = (3 + (dice.roll() * 2.6) as usize, dice.span(0.16, 0.62), (dice.roll() * std::f32::consts::TAU).sin_cos());
            let first = dice.roll() * std::f32::consts::TAU;
            let shape: Vec<Spot> = (0..n)
                .map(|i| {
                    let a = first + (i as f32 + 0.62 * (dice.roll() - 0.5)) / n as f32 * std::f32::consts::TAU;
                    let (x, y) = (a.cos() * size, a.sin() * size * slim);
                    (x * c - y * s, x * s + y * c)
                })
                .collect();
            // How far inside a place is, and which way it is out.
            let edges: Vec<(Spot, Spot)> = (0..n)
                .map(|i| {
                    let (a, b) = (shape[i], shape[(i + 1) % n]);
                    let long = (b.0 - a.0).hypot(b.1 - a.1).max(1e-4);
                    (a, ((b.1 - a.1) / long, (a.0 - b.0) / long))
                })
                .collect();
            let deep = |q: Spot| edges.iter().map(|(a, n)| ((a.0 - q.0) * n.0 + (a.1 - q.1) * n.1, *n)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let reach = size.ceil() as i32 + 5;
            let all = || (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (x as f32, y as f32)));
            if all().any(|q| deep(q).0 > -1. && field[at(mid.0 + q.0, mid.1 + q.1)].0 > -1.) {
                continue;
            }
            let number = dice.roll();
            for q in all() {
                let place = (mid.0 + q.0, mid.1 + q.1);
                let off = (place.0.floor() + 0.5 - mid.0, place.1.floor() + 0.5 - mid.1);
                let (far, n) = deep(off);
                let old = &mut field[at(place.0, place.1)];
                if far > old.0 {
                    *old = (far, number, n);
                }
            }
            break;
        }
    }
    let byte = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
    // Four millimetres to each side.
    field.into_iter().map(|(far, number, n)| [byte(0.5 + far / 8.), byte(number), byte(0.5 + 0.5 * n.0), byte(0.5 + 0.5 * n.1)]).collect()
}
/// Send both pictures to the card.
unsafe fn grain() {
    let (one, two) = std::thread::scope(|s| {
        let two = s.spawn(shreds);
        (crumbs(), two.join().unwrap())
    });
    glActiveTexture(33984 + UNIT);
    for (name, picture) in [(SHREDS, two), (GRAIN, one)] {
        glBindTexture(3553, name);
        for (key, value) in [(10240, 9729), (10241, 9987), (10242, 10497), (10243, 10497), (0x84fe, 8)] {
            glTexParameteri(3553, key, value);
        }
        glTexImage2D(3553, 0, 0x8058, 512, 512, 0, 6408, 5121, picture.as_ptr().cast());
        glGenerateMipmap(3553);
    }
    glActiveTexture(33984);
}
/// Which of them the shader finds.
unsafe fn choose(name: u32) {
    glActiveTexture(33984 + UNIT);
    glBindTexture(3553, name);
    glActiveTexture(33984);
}

fn bit(c: &Crumb, leg: &Leg, t: f32, thick: f32) -> Bit {
    let (p, v) = (leg.place(t), leg.speed(t));
    let sort = match c.sort {
        Sort::Crumb => 0.,
        Sort::Splinter => 1.,
        Sort::Chip => 2.,
    };
    [[p.0, p.1, p.2, c.size], leg.turn(t).0, [c.luck, sort, c.red as u8 as f32, 1.], [v.0, v.1, v.2, thick]]
}
/// A flat piece. `mid` is where its middle was on the pane, `shape` goes from there. Bits in
/// `none`: edges that are only a seam or lie in the frame, by the number of their first
/// corner.
struct Sheet<'a> {
    shape: &'a [Spot],
    none: u32,
    p: V,
    turn: Turn,
    mid: Spot,
    kind: f32,
    luck: f32,
    /// How fast it is pushed out of the pane while it still stands in it. Below zero: how
    /// loose the crumbs are that it consists of, down to -1.
    bulge: f32,
    red: bool,
    cover: f32,
}
fn leaf(s: Sheet, thick: f32) -> Leaf {
    // The shader knows eight corners. Give up those that nobody misses.
    if s.shape.len() > 8 {
        let mut shape = s.shape.to_vec();
        let mut none: Vec<bool> = (0..shape.len()).map(|i| s.none >> i & 1 == 1).collect();
        while shape.len() > 8 {
            let n = shape.len();
            let loss = |i: usize| cracks::area(&[shape[(i + n - 1) % n], shape[i], shape[(i + 1) % n]]);
            let k = (0..n).min_by(|a, b| loss(*a).total_cmp(&loss(*b))).unwrap();
            shape.remove(k);
            none.remove(k);
        }
        let none = none.iter().rev().fold(0, |bits, n| bits << 1 | *n as u32);
        return leaf(Sheet { shape: &shape, none, ..s }, thick);
    }
    let mut out = [[0.; 4]; 8];
    for (i, q) in s.shape.iter().enumerate() {
        out[i / 2][i % 2 * 2] = q.0;
        out[i / 2][i % 2 * 2 + 1] = q.1;
    }
    let n = s.shape.len() as u32;
    out[4] = [s.p.0, s.p.1, s.p.2, thick];
    out[5] = s.turn.0;
    out[6] = [s.mid.0, s.mid.1, (n + 16 * (s.none & ((1 << n) - 1))) as f32, s.kind];
    out[7] = [s.luck, s.bulge, s.red as u8 as f32, s.cover];
    out
}
/// The whole pane in one piece.
fn whole(pane: &Pane, kind: f32) -> Leaf {
    let shape = cracks::sheet(pane.w, pane.h);
    leaf(Sheet { shape: &shape, none: 15, p: pane.p, turn: pane.turn(), mid: (0., 0.), kind, luck: 0.5, bulge: 0., red: false, cover: 1. }, pane.thick)
}
/// Crumbs that stay in the frame: four strips that meet in the corners.
fn fringe(pane: &Pane, out: &mut Vec<Leaf>) {
    let (w, h, d) = (pane.w, pane.h, 0.13f32.min(pane.w * 0.9).min(pane.h * 0.9));
    let (a, b) = (w - d, h - d);
    // Right, left, above, below, as in `cracks::Held`.
    let sides = [[(w, -h), (w, h), (a, b), (a, -b)], [(-w, h), (-w, -h), (-a, -b), (-a, b)], [(w, h), (-w, h), (-a, b), (a, b)], [(-w, -h), (w, -h), (a, -b), (-a, -b)]];
    for (shape, held) in sides.into_iter().zip(pane.held) {
        if !held {
            continue;
        }
        let mid = cracks::middle(&shape);
        let shape = shape.map(|q| (q.0 - mid.0, q.1 - mid.1));
        out.push(leaf(Sheet { shape: &shape, none: 15, p: pane.place(mid), turn: pane.turn(), mid, kind: FRINGE, luck: 0.5, bulge: 0., red: false, cover: 1. }, pane.thick));
    }
}
/// A flap of torn mesh at the time `t`, bent like a page that somebody turns: in narrow
/// strips, each a little more than the one before.
fn flap(fall: &Fall, k: usize, t: f32, out: &mut Vec<Leaf>) {
    let (f, pane) = (&fall.flaps[k], &fall.pane);
    // Out of the frame, and to the side where it hangs.
    let side = f.side;
    let inward = pane.u * -side.0 + pane.v * -side.1;
    let down = if pane.flat && (f.heavy || pane.side < 0.) { -1. } else { pane.side };
    let ahead = pane.n * down;
    let deep = |q: Spot| f.far - (q.0 * side.0 + q.1 * side.1);
    let long = f.shape.iter().map(|q| deep(*q)).fold(0.01, f32::max);
    let bend = fall.bent(k, t);
    let strips = if f.heavy { 9 } else { 4 };
    let mut rest = f.shape.clone();
    for j in 0..strips {
        let ends = [long * j as f32 / strips as f32, long * (j + 1) as f32 / strips as f32];
        let near = if j + 1 == strips {
            std::mem::take(&mut rest)
        } else {
            let p = (side.0 * (f.far - ends[1]), side.1 * (f.far - ends[1]));
            let [near, beyond] = cracks::split(&rest, p, (side.1, -side.0));
            rest = beyond;
            near
        };
        if near.is_empty() {
            continue;
        }
        let n = near.len();
        let seam = |q: Spot, s: f32| (deep(q) - s).abs() < 2e-4;
        let on = |i: usize, s: f32| seam(near[i], s) && seam(near[(i + 1) % n], s);
        let none = (0..n).filter(|&i| on(i, ends[0]) || j + 1 < strips && on(i, ends[1])).fold(0, |bits, i| bits | 1 << i);
        let mid = cracks::middle(&near);
        let s = deep(mid);
        let angle = bend * s / long;
        let (x, y) = if bend.abs() < 1e-3 { (s, 0.) } else { (long / bend * angle.sin(), long / bend * (1. - angle.cos())) };
        let root = pane.place((mid.0 + side.0 * s, mid.1 + side.1 * s));
        let turn = pane.turn().then(Turn::about(shards::cross(inward, ahead), angle));
        let shape: Vec<Spot> = near.iter().map(|q| (q.0 - mid.0, q.1 - mid.1)).collect();
        out.push(leaf(Sheet { shape: &shape, none, p: root + inward * x + ahead * y, turn, mid, kind: WIRED, luck: k as f32 * 0.071, bulge: 0., red: false, cover: 1. }, pane.thick));
    }
}

/// How large a part of what it `wants` each fall gets, so that all together stay below
/// `most`. The first number is how far away it is: what is near comes first.
pub fn shares(falls: &[(f32, usize)], most: usize) -> Vec<f32> {
    let weight = |far: f32| (3. / far.max(3.)).powf(1.4);
    // Whoever gets everything leaves the rest to the others, so ask again a few times.
    let mut factor = 1f32;
    let given = |factor: f32| falls.iter().map(move |(far, wants)| (weight(*far) * factor).min(1.) * *wants as f32);
    if falls.iter().map(|f| f.1).sum::<usize>() <= most {
        return vec![1.; falls.len()];
    }
    for _ in 0..12 {
        let sum: f32 = given(factor).sum();
        factor *= (most as f32 / sum.max(1.)).clamp(0.05, 20.);
    }
    // Never more than allowed, however it was rounded.
    let over = (given(factor).sum::<f32>() / most as f32).max(1.);
    falls.iter().map(|(far, _)| (weight(*far) * factor).min(1.) / over * 0.995).collect()
}

/// Everything about a broken pane that is sent to the card, ready to go. That is worked out
/// on the side, while the cracks still run over the glass, so that no picture has to wait.
struct Parcel {
    /// Crumbs at rest in the order in which they arrive, with that moment and their luck.
    crumbs: Vec<(f32, f32, Bit)>,
    /// Flat pieces at rest, and when that is.
    lying: Vec<(f32, Leaf)>,
    /// Cracked pieces that still stand in the frame, and when they leave it.
    waiting: Vec<(f32, Leaf)>,
    /// Torn mesh when it has stopped swinging.
    flaps: Vec<Leaf>,
    floor: Vec<Patch>,
    /// When a piece takes off, when it is not in the air any more, and its number. Sorted
    /// by the first. For the crumbs and for the flat pieces.
    sprays: Vec<(f32, f32, u32)>,
    flights: Vec<(f32, f32, u32)>,
}
impl Parcel {
    fn new(fall: &Fall) -> Self {
        let (thick, style) = (fall.pane.thick, kind(fall.pane.make));
        let tough = fall.pane.make == Make::Toughened;
        let sheet = |p: &shards::Plate, leg: &Leg, bulge: f32| {
            let (red, shape) = (fall.pane.flesh, fall.shape(p));
            leaf(Sheet { shape, none: 0, p: leg.place(leg.t), turn: leg.turn(leg.t), mid: p.mid, kind: style, luck: p.luck, bulge, red, cover: 1. }, thick)
        };
        let crumbs = fall.crumbs.iter().filter(|c| c.rest < 90.).map(|c| (c.rest, c.luck, bit(c, fall.end(c.legs), 1e4, thick))).collect();
        let mut sprays: Vec<(f32, f32, u32)> = fall.crumbs.iter().enumerate().map(|(i, c)| (c.born, c.rest + FADE, i as u32)).collect();
        sprays.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut lying, mut waiting, mut flaps, mut flights) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (i, p) in fall.plates.iter().enumerate() {
            let end = fall.end(p.legs);
            if p.gone > 99. && end.rests() {
                lying.push((end.t, sheet(p, end, if tough { -0.25 - 0.3 * p.luck } else { 0. })));
            }
            let legs = (p.legs.1 - p.legs.0) as usize;
            // The first stretch of those that were there from the beginning is waiting.
            let first = p.born == 0.;
            if first && legs > 1 {
                let leg = &fall.legs[p.legs.0 as usize];
                waiting.push((fall.legs[p.legs.0 as usize + 1].t, sheet(p, leg, leg.speed(0.).len())));
            }
            if !first || legs > 1 {
                let from = if first { fall.legs[p.legs.0 as usize + 1].t } else { p.born };
                flights.push((from, if p.gone < 99. { p.gone } else { end.arrival() + FADE }, i as u32));
            }
        }
        if tough {
            let mut strips = Vec::new();
            fringe(&fall.pane, &mut strips);
            lying.extend(strips.into_iter().map(|l| (0., l)));
        }
        (0..fall.flaps.len()).for_each(|k| flap(fall, k, 1e3, &mut flaps));
        lying.sort_by(|a, b| a.0.total_cmp(&b.0));
        waiting.sort_by(|a, b| a.0.total_cmp(&b.0));
        flights.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self { crumbs, lying, waiting, flaps, floor: patches(fall), sprays, flights }
    }
}

/// A piece in the air, and the stretch of its way that it is on.
struct Flyer<const N: usize> {
    leg: Leg,
    /// When the next stretch begins, and when the piece is not in the air any more.
    next: f32,
    until: f32,
    /// The number of this stretch and that of the last one.
    at: u32,
    last: u32,
    luck: f32,
    /// When a clump lost its hold.
    free: f32,
    /// What the card needs to know, except for what changes.
    copy: [Row; N],
}
impl<const N: usize> Flyer<N> {
    fn new(fall: &Fall, legs: (u32, u32), until: f32, luck: f32, free: f32, copy: [Row; N]) -> Self {
        Self { leg: fall.legs[legs.0 as usize], next: 0., until, at: legs.0, last: legs.1 - 1, luck, free, copy }
    }
    fn go(&mut self, fall: &Fall, t: f32) {
        if t < self.next {
            return;
        }
        let start = |i: u32| fall.legs[i as usize].t;
        while self.at < self.last && start(self.at + 1) <= t {
            self.at += 1;
        }
        self.leg = fall.legs[self.at as usize];
        self.next = if self.at < self.last { start(self.at + 1) } else { 9e9 };
    }
}
/// Everything of one broken pane that is in the air just now, side by side. All its pieces
/// with all their ways are a megabyte, and to look for the right ones in there again for
/// every picture took ten times as long as this: the memory is slow, not the sums.
#[derive(Default)]
struct Air {
    t: f32,
    crumbs: Vec<Flyer<4>>,
    plates: Vec<Flyer<8>>,
    /// So many have taken off already.
    begun: (usize, usize),
}
impl Air {
    fn go(&mut self, fall: &Fall, parcel: &Parcel, t: f32) {
        // Somebody has loaded a game.
        if t < self.t {
            *self = Self::default();
        }
        self.t = t;
        self.crumbs.retain(|c| t < c.until);
        self.plates.retain(|p| t < p.until);
        let pane = &fall.pane;
        while let Some(&(_, until, i)) = parcel.sprays.get(self.begun.0).filter(|s| s.0 <= t) {
            self.begun.0 += 1;
            if t < until {
                let c = &fall.crumbs[i as usize];
                self.crumbs.push(Flyer::new(fall, c.legs, until, c.luck, 0., bit(c, &fall.legs[c.legs.0 as usize], t, pane.thick)));
            }
        }
        while let Some(&(_, until, i)) = parcel.flights.get(self.begun.1).filter(|s| s.0 <= t) {
            self.begun.1 += 1;
            if t < until {
                let p = &fall.plates[i as usize];
                let copy = leaf(Sheet { shape: fall.shape(p), none: 0, p: O, turn: Turn::NONE, mid: p.mid, kind: kind(pane.make), luck: p.luck, bulge: 0., red: pane.flesh, cover: 1. }, pane.thick);
                self.plates.push(Flyer::new(fall, p.legs, until, p.luck, p.free, copy));
            }
        }
        self.crumbs.iter_mut().for_each(|c| c.go(fall, t));
        self.plates.iter_mut().for_each(|p| p.go(fall, t));
    }
    /// What the card needs, for as many as there is room for.
    fn draw(&self, parts: (f32, f32), clumps: bool, bits: &mut Vec<Bit>, leaves: &mut Vec<Leaf>) {
        let t = self.t;
        for c in self.crumbs.iter().filter(|c| c.luck < parts.0) {
            let (p, v, mut copy) = (c.leg.place(t), c.leg.speed(t), c.copy);
            copy[0][..3].copy_from_slice(&[p.0, p.1, p.2]);
            copy[1] = c.leg.turn(t).0;
            copy[2][3] = fading(c.until, t);
            copy[3][..3].copy_from_slice(&[v.0, v.1, v.2]);
            bits.push(copy);
        }
        for c in self.plates.iter().filter(|p| p.luck < parts.1) {
            let (p, mut copy) = (c.leg.place(t), c.copy);
            copy[4][..3].copy_from_slice(&[p.0, p.1, p.2]);
            copy[5] = c.leg.turn(t).0;
            if clumps {
                copy[7][1] = -loose(t - c.free);
            }
            // Those that burst are gone at once, the others lie down.
            copy[7][3] = if c.leg.rests() { fading(c.until, t) } else { 1. };
            leaves.push(copy);
        }
    }
}

/// One broken pane: what is to be drawn of it, and as much as is on the card already.
struct Pile {
    /// Which pane that is: when it broke, and where it stood.
    of: (u32, V),
    fall: Shared<Fall>,
    parcel: Shared<OnceLock<Parcel>>,
    card: Option<Card>,
    air: Air,
    /// Somebody has gone through since then. This takes the place of the other two as soon
    /// as it is ready: until now both are the same.
    next: Option<(Shared<Fall>, Shared<OnceLock<Parcel>>)>,
}
impl Pile {
    /// Waits if another thread is just working on it.
    fn parcel(&self) -> &Parcel {
        self.parcel.get_or_init(|| Parcel::new(&self.fall))
    }
}
/// For so many seconds the cracks alone are enough, while others work out the rest.
const LATEST: f32 = 0.05;
/// So many broken panes are sent to the card in one picture. The nearest come first.
const AT_ONCE: usize = 3;
/// Everything in it that has come to rest, or is still waiting to fall.
struct Card {
    crumbs: Copies,
    /// When each of them lies there, in order.
    crumb_times: Vec<f32>,
    /// The part of all crumbs that is in there.
    part: f32,
    lying: Copies,
    lying_times: Vec<f32>,
    waiting: Copies,
    waiting_times: Vec<f32>,
    floor: Copies,
    patches: usize,
    /// Sent for the last time: nothing moves any more.
    calm: bool,
    /// What is in there is not true any more.
    stale: bool,
}
impl Card {
    unsafe fn new(look: &Splinters) -> Self {
        Self {
            crumbs: Copies::new(&look.bits),
            crumb_times: Vec::new(),
            part: 0.,
            lying: Copies::new(&look.leaves),
            lying_times: Vec::new(),
            waiting: Copies::new(&look.leaves),
            waiting_times: Vec::new(),
            floor: Copies::new(&look.floor),
            patches: 0,
            calm: false,
            stale: true,
        }
    }
    /// Send everything that stands or lies still. `part`: how many of the crumbs are worth
    /// it at this distance.
    unsafe fn fill(&mut self, parcel: &Parcel, part: f32, calm: bool) {
        self.part = part;
        if self.stale {
            self.floor.fill(&parcel.floor, STATIC);
            self.patches = parcel.floor.len();
            self.stale = false;
        }
        // While they arrive, in that order. Later in no order at all, so that from farther
        // away it is enough to draw the first ones.
        let mut some: Vec<&(f32, f32, Bit)> = parcel.crumbs.iter().filter(|c| c.1 < part).collect();
        if calm {
            some.sort_by(|a, b| a.1.total_cmp(&b.1));
        }
        self.crumbs.fill(&some.iter().map(|c| c.2).collect::<Vec<_>>(), STATIC);
        self.crumb_times = some.iter().map(|c| c.0).collect();
        let mut lying: Vec<Leaf> = parcel.lying.iter().map(|l| l.1).collect();
        self.lying_times = parcel.lying.iter().map(|l| l.0).collect();
        if calm {
            lying.extend(&parcel.flaps);
            self.lying_times.extend(parcel.flaps.iter().map(|_| 0.));
            self.waiting_times.clear();
        } else {
            self.waiting.fill(&parcel.waiting.iter().map(|l| l.1).collect::<Vec<_>>(), STATIC);
            self.waiting_times = parcel.waiting.iter().map(|l| l.0).collect();
        }
        self.lying.fill(&lying, STATIC);
        self.calm = calm;
    }
}
/// The litter as squares of floor.
fn patches(fall: &Fall) -> Vec<Patch> {
    fall.tiles.iter().map(|c| [[c.x as f32 * shards::CELL, c.y, c.z as f32 * shards::CELL, c.when], c.much, c.part]).collect()
}

/// A broken pane in this picture.
struct View {
    pane: Pane,
    /// Number in [`Piles::known`], if its fall is known.
    pile: Option<usize>,
    /// Seconds since the blow arrived.
    t: f32,
    far: f32,
    /// Its part of [`Piles::bits`] and [`Piles::leaves`].
    bits: (usize, usize),
    leaves: (usize, usize),
    /// Where to ask for the lamps: at the pane, and above the litter.
    up: V,
    foot: V,
    /// Lettering, as panes.rs hands it to glass.frag, but to the right as [`Pane::u`] sees it.
    words: [[[f32; 4]; enamel::WORDS]; 3],
    /// Where the middle of the pane lies in the pattern of its window.
    place: (f32, f32),
}
/// Everything of it that depends on the picture.
#[derive(Default)]
pub(super) struct Piles {
    known: Vec<Pile>,
    views: Vec<View>,
    bits: Vec<Bit>,
    leaves: Vec<Leaf>,
    stream: Option<(Copies, Copies)>,
    /// Half the height of the picture on a plane one metre away, and its rows.
    pixel: f32,
}
impl Piles {
    /// Is there anything to draw?
    pub fn any(&self) -> bool {
        !self.views.is_empty()
    }
    /// Find out which broken panes are in the picture, and where their pieces are now.
    pub unsafe fn plan(&mut self, look: &Splinters, g: &Game, camera: &hall::Camera, rows: i32, full: bool, panes: &panes::Panes) {
        self.views.clear();
        self.bits.clear();
        self.leaves.clear();
        if g.breaks.is_empty() {
            self.known.clear();
            return;
        }
        meter::mark("broken glass");
        self.pixel = 2. * camera.tall / rows as f32;
        let glimpse = g.glimpse();
        let name = |b: &shards::Break| (b.when.to_bits(), b.pane.p);
        self.known.retain(|k| glimpse.iter().any(|(b, f)| name(b) == k.of && f.is_some()));
        let mut new = Vec::new();
        for (i, (b, fall)) in glimpse.into_iter().enumerate() {
            let t = g.clock - b.when - b.blow.late;
            let fall = fall.or_else(|| (t > LATEST).then(|| g.fall_of(i)));
            // Also those that nobody sees now: somebody may turn around.
            let pile = fall.map(|fall| {
                let k = self.known.iter().position(|k| k.of == name(&b)).unwrap_or_else(|| {
                    let parcel = Shared::default();
                    new.push((fall.clone(), Shared::clone(&parcel)));
                    self.known.push(Pile { of: name(&b), fall: fall.clone(), parcel, card: None, air: Air::default(), next: None });
                    self.known.len() - 1
                });
                let pile = &mut self.known[k];
                let known = pile.next.as_ref().map_or(&pile.fall, |n| &n.0);
                if !Shared::ptr_eq(known, &fall) {
                    let parcel = Shared::default();
                    new.push((fall.clone(), Shared::clone(&parcel)));
                    pile.next = Some((fall, parcel));
                }
                if pile.next.as_ref().is_some_and(|n| n.1.get().is_some()) {
                    (pile.fall, pile.parcel) = pile.next.take().unwrap();
                    pile.air = Air::default();
                    if let Some(card) = &mut pile.card {
                        card.stale = true;
                    }
                }
                k
            });
            let fall = pile.map(|k| &self.known[k].fall);
            let (low, high) = fall.map_or((b.pane.p - b.pane.h, b.pane.p + b.pane.h), |f| (f.low, f.high));
            let far = lamps::gap(camera.eye, low, high);
            if far > FAR || !camera.sees((low + high) * 0.5, (high - low).len() * 0.5 + 0.8) {
                continue;
            }
            let pane = fall.map_or_else(|| Pane::new(&b), |f| f.pane);
            let foot = fall.map_or(pane.p, |f| f.foot + Y * 0.8);
            let (mut words, mut place) = panes.marks(&b.pane).unwrap_or_default();
            let sheet = glazing::sheet(&b.pane);
            if pane.u.dot(sheet.u) < 0. {
                words[0].iter_mut().for_each(|at| at[0] = -at[0]);
                words[1].iter_mut().for_each(|area| area.swap(0, 2));
                place.0 = -place.0;
            }
            if pane.v.dot(sheet.v) < 0. {
                place.1 = -place.1;
            }
            self.views.push(View { pane, pile, t, far, bits: (0, 0), leaves: (0, 0), up: pane.p, foot, words, place });
        }
        pack(new);
        // The nearest first, they matter most.
        self.views.sort_by(|a, b| a.far.total_cmp(&b.far));
        let quality = if full { 1. } else { 0.34 };
        let mut room = AT_ONCE;
        for v in &self.views {
            let Some(pile) = v.pile.map(|k| &mut self.known[k]) else { continue };
            if v.t > LATEST {
                pile.parcel();
            }
            let Some(parcel) = pile.parcel.get() else { continue };
            let calm = v.t > pile.fall.calm + 0.1;
            let part = quality * reach(v.far);
            let part = if calm { (part * 1.4).min(1.) } else { part };
            match &mut pile.card {
                // Not again for every step that somebody comes nearer.
                Some(card) => if card.stale || calm && (!card.calm || part > card.part * 1.5) { card.fill(parcel, part, calm) },
                None if room > 0 => {
                    room -= 1;
                    pile.card = Some(Card::new(look)).map(|mut card| {
                        card.fill(parcel, part, calm);
                        card
                    });
                }
                None => {}
            }
        }
        // What is in the air is counted first, then everybody gets a fair share.
        let mut many = Vec::new();
        for v in &self.views {
            let pile = v.pile.map(|k| &mut self.known[k]).filter(|k| k.card.is_some() && v.t >= 0.);
            many.push(pile.map_or((0, 0), |k| {
                if v.t < k.fall.calm + 0.1 {
                    let Pile { fall, parcel, air, .. } = k;
                    air.go(fall, parcel.get().unwrap(), v.t);
                } else {
                    k.air = Air::default();
                }
                (k.air.crumbs.len(), k.air.plates.len())
            }));
        }
        let most = MOST[!full as usize];
        let far = || self.views.iter().map(|v| v.far);
        let crumb_shares: Vec<f32> = shares(&far().zip(many.iter().map(|m| m.0)).collect::<Vec<_>>(), most.0).iter().map(|s| s.min(quality)).collect();
        let plate_shares = shares(&far().zip(many.iter().map(|m| m.1)).collect::<Vec<_>>(), most.1);
        for (i, v) in self.views.iter_mut().enumerate() {
            let (bits, leaves) = (self.bits.len(), self.leaves.len());
            let t = v.t;
            match v.pile.map(|k| &self.known[k]).filter(|k| k.card.is_some()) {
                // panes.rs still draws it whole.
                _ if t < 0. => {}
                // Its pieces are not ready. Then it is all cracks and nothing else yet.
                None => if t < 2. * LATEST { self.leaves.push(whole(&v.pane, kind(v.pane.make))) },
                Some(k) if t < k.fall.calm + 0.1 => {
                    k.air.draw((crumb_shares[i], plate_shares[i]), v.pane.make == Make::Toughened, &mut self.bits, &mut self.leaves);
                    (0..k.fall.flaps.len()).for_each(|j| flap(&k.fall, j, t, &mut self.leaves));
                }
                Some(_) => {}
            }
            v.bits = (bits, self.bits.len());
            v.leaves = (leaves, self.leaves.len());
        }
    }
    /// What stands and lies still, with the rest of the world.
    pub unsafe fn still(&mut self, look: &Splinters, g: &Game, camera: &hall::Camera) {
        begin();
        // Pulled a hair towards the eye, or it would flicker with the floor.
        glEnable(0x8037);
        glPolygonOffset(-1., -4.);
        for v in self.views.iter().rev() {
            let Some(card) = v.pile.and_then(|k| self.known[k].card.as_mut()) else { continue };
            if v.t > 0.2 && v.far < LITTER {
                light(&look.floor, g, camera, v, v.foot, self.pixel);
                choose(if v.pane.make == Make::Toughened { GRAIN } else { SHREDS });
                card.floor.draw(&look.floor, 0, card.patches);
                choose(GRAIN);
                light(&look.bits, g, camera, v, v.foot, self.pixel);
                let count = if card.calm {
                    let part = reach(v.far) * if card.part < 0.5 { 0.34 } else { 1. };
                    (card.crumb_times.len() as f32 * (part / card.part).min(1.)) as usize
                } else {
                    card.crumb_times.partition_point(|t| *t <= v.t)
                };
                card.crumbs.draw(&look.bits, 0, count);
            }
            if v.t > FRESH {
                light(&look.leaves, g, camera, v, v.up, self.pixel);
                let count = card.lying_times.partition_point(|t| *t <= v.t);
                card.lying.draw(&look.leaves, 0, count);
            }
        }
        glDisable(0x8037);
        end();
        meter::mark("glass, smoke");
    }
    /// What moves, after the pictures have been averaged.
    pub unsafe fn flying(&mut self, look: &Splinters, g: &Game, camera: &hall::Camera) {
        if !self.any() {
            return;
        }
        meter::mark("flying glass");
        begin();
        let (bits, leaves) = self.stream.get_or_insert_with(|| (Copies::new(&look.bits), Copies::new(&look.leaves)));
        if !self.bits.is_empty() {
            bits.fill(&self.bits, STREAM);
        }
        if !self.leaves.is_empty() {
            leaves.fill(&self.leaves, STREAM);
        }
        for v in self.views.iter().rev() {
            let mut card = v.pile.and_then(|k| self.known[k].card.as_mut()).filter(|c| v.t > 0. && (v.t <= FRESH || !c.waiting_times.is_empty()));
            if v.leaves.1 > v.leaves.0 || card.is_some() {
                light(&look.leaves, g, camera, v, v.up, self.pixel);
                if let Some(card) = &mut card {
                    let from = card.waiting_times.partition_point(|t| *t <= v.t);
                    card.waiting.draw(&look.leaves, from, card.waiting_times.len());
                    if v.t <= FRESH {
                        let count = card.lying_times.partition_point(|t| *t <= v.t);
                        card.lying.draw(&look.leaves, 0, count);
                    }
                }
                leaves.draw(&look.leaves, v.leaves.0, v.leaves.1);
            }
            if v.bits.1 > v.bits.0 {
                light(&look.bits, g, camera, v, v.up, self.pixel);
                bits.draw(&look.bits, v.bits.0, v.bits.1);
            }
        }
        end();
        meter::mark("rain, light, hologram");
    }
}
/// Work out on the side what the card needs of these.
fn pack(new: Vec<(Shared<Fall>, Shared<OnceLock<Parcel>>)>) {
    let new = Shared::new(new);
    for k in 0..new.len().min(4) {
        let new = new.clone();
        std::thread::spawn(move || {
            for (fall, parcel) in new.iter().skip(k).step_by(4) {
                parcel.get_or_init(|| Parcel::new(fall));
            }
        });
    }
}
/// How loose the crumbs of a clump are so long after it lost its hold, 0..1.
fn loose(t: f32) -> f32 {
    1. - (-t.max(0.) * 3.4).exp()
}
/// For so long everything that stands in the frame counts as moving: the cracks are.
const FRESH: f32 = 0.5;
/// Which part of the crumbs is worth drawing at a distance.
fn reach(far: f32) -> f32 {
    (13. / far.max(1.)).powi(2).min(1.)
}
/// Pieces are drawn as flying a little longer than they do, and fade out meanwhile: the
/// averaging needs a moment until the still ones can be seen.
const FADE: f32 = 0.06;
fn fading(until: f32, t: f32) -> f32 {
    ((until - t) / FADE).clamp(0., 1.)
}
unsafe fn begin() {
    glEnable(2929);
    glEnable(3042);
    glBlendFunc(1, 771);
    glDepthMask(0);
}
unsafe fn end() {
    glDepthMask(1);
    glUseProgram(0);
}
/// Make a program current and tell it everything about one broken pane.
unsafe fn light(look: &Look, g: &Game, camera: &hall::Camera, v: &View, at: V, pixel: f32) {
    look.slots.set(g, &lamps::at(g, at));
    let (e, c, p) = (camera.eye, tint(v.pane.make), &v.pane);
    let [eye, tint, mood, lens, blow, whole, thick, free, ragged, cell, since, mesh, ref words @ ..] = look.spots;
    for (place, rows) in words.iter().zip(&v.words) {
        glUniform4fv(*place, enamel::WORDS as i32, rows.as_ptr());
    }
    glUniform3f(eye, e.0, e.1, e.2);
    glUniform3f(tint, c.0, c.1, c.2);
    glUniform3f(mood, lamps::calm() as u8 as f32, splatter::shown() as u8 as f32, pixel);
    // The eye is open for 1/400 of a second.
    glUniform3f(lens, pixel, 0.0025, 1.5);
    glUniform4f(blow, p.at.0, p.at.1, v.t.max(0.), p.side);
    glUniform3f(whole, p.w, p.h, RIM);
    glUniform1f(thick, p.thick);
    // A side without a frame is as good as infinitely far away.
    let [right, left, above, below] = p.held.map(|held| if held { 0. } else { 9. });
    glUniform4f(free, right, left, above, below);
    glUniform1f(ragged, match p.make {
        Make::Toughened => 0.013,
        Make::Plain => 0.006,
        Make::Wired => 0.12,
    });
    // The station has a mesh of diamonds, all others one of squares.
    glUniform3f(mesh, v.place.0, v.place.1, (p.p.1 < 0.) as u8 as f32);
    glUniform1f(cell, shards::CELL);
    glUniform3f(since, v.t, (p.make != Make::Toughened) as u8 as f32, 0.);
}

/// Glass dust: a breath of it where the pane was hit, and a little more over the floor when
/// everything comes down.
pub(super) fn dust(g: &Game, camera: &hall::Camera, puffs: &mut Vec<Puff>) {
    for b in g.breaks.iter().rev().take(40) {
        let t = g.clock - b.when - b.blow.late;
        if !(0. ..2.6).contains(&t) || (b.pane.p - camera.eye).len() > 30. || !camera.sees(b.pane.p, b.pane.h.len() + 2.5) {
            continue;
        }
        let pane = Pane::new(b);
        let lamp = lamps::at(g, pane.p);
        let r = |i: i32, j: i32| rand(i * 37 + j * 1009 + (b.when * 977.) as i32);
        let hit = b.blow.at;
        let foot = pane.p.1 - if pane.flat { 0. } else { pane.h };
        for i in 0..11 {
            let first = i < 4;
            let long = 0.9 + 0.8 * r(i, 0);
            let a = (t - if first { 0.02 } else { 0.32 + 0.35 * r(i, 1) }) / long;
            if !(0. ..1.).contains(&a) || !first && pane.flat {
                continue;
            }
            let slow = 1. - (1. - a).powi(3);
            let side = V(r(i, 2) - 0.5, r(i, 3) - 0.5, r(i, 4) - 0.5);
            let (p, size) = if first {
                (hit + b.blow.way * (0.10 * slow * (0.4 + r(i, 5))) + side * (0.2 + 0.7 * slow), 0.10 + 0.34 * slow)
            } else {
                let x = pane.u * (pane.w * (2. * r(i, 6) - 1.));
                let q = V(pane.p.0, foot, pane.p.2) + x + pane.n * (pane.side * (0.3 + 0.8 * r(i, 7)));
                (q + Y * (0.10 + 0.24 * slow) + side.flat() * slow, 0.16 + 0.42 * slow)
            };
            // Right in front of the eye it would only be a grey veil, and a costly one.
            let gap = (p - camera.eye).len() - size;
            if gap < 0.3 {
                continue;
            }
            let cover = 0.11 * (a * 10.).min(1.) * (1. - a).powf(1.3) * ((gap - 0.3) / 0.8).min(1.);
            puffs.push(Puff { p, size, cover, seed: r(i, 8), light: lamps::scatter(g, &lamp, p) * 1.15 });
        }
    }
}

/// Rain comes in where glass is gone: straight down through a skylight, and through a window
/// the few drops that the wind blows in. Where each of them is now.
pub(super) fn leaks(g: &Game, eye: V) -> Vec<V> {
    let mut out = Vec::new();
    for (i, (b, fall)) in g.glimpse().iter().enumerate() {
        let near = (b.pane.p - eye).len() < 26. && g.clock > b.when + b.blow.late + 0.3;
        let (Some(fall), Some(way)) = (fall.as_ref().filter(|_| near), g.outward(&b.pane)) else { continue };
        let pane = &fall.pane;
        let area = pane.area();
        if pane.flat {
            let deep = pane.p.1 - fall.foot.1;
            for k in 0..if way.1 > 0.5 && deep > 0.5 { (area * 15.) as i32 } else { 0 } {
                let fallen = g.clock * 16. / deep + rand(k * 31 + i as i32 * 977);
                // Every time it comes down somewhere else.
                let seed = k * 53 + fallen.floor() as i32 * 7919 + i as i32 * 127;
                let q = (pane.w * (2. * rand(seed) - 1.), pane.h * (2. * rand(seed + 1) - 1.));
                out.push(pane.place(q) - Y * (deep * fallen.fract()));
            }
            continue;
        }
        for k in 0..(4. + area * 3.) as i32 {
            let gusts = g.clock / 0.42 + rand(k * 31 + i as i32 * 977);
            let seed = k * 53 + gusts.floor() as i32 * 7919 + i as i32 * 127;
            let q = (pane.w * (2. * rand(seed) - 1.), pane.h * (2. * rand(seed + 1) - 1.));
            let t = gusts.fract() * 0.42;
            out.push(pane.place(q) - way * (t * (0.7 + 2.2 * rand(seed + 2))) - Y * (t * (2.4 + 4.9 * t)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_bursting_panes_share_the_limit_and_the_nearest_get_most() {
        for (many, far) in [(1, 4.), (20, 3.), (20, 40.), (200, 1.)] {
            let falls: Vec<(f32, usize)> = (0..many).map(|i| (far + i as f32 * 2.3, 1300)).collect();
            for (most, _) in MOST {
                let given = shares(&falls, most);
                let sum: f32 = given.iter().zip(&falls).map(|(s, f)| s * f.1 as f32).sum();
                assert!(sum <= most as f32, "{sum} of {most} for {many}");
                assert!(sum > most.min(1300 * many) as f32 * 0.8, "{sum} of {most} for {many}: some of it is wasted");
                assert!(given.windows(2).all(|w| w[0] >= w[1]), "farther ones get more: {given:?}");
            }
        }
        assert_eq!(shares(&[(3., 900), (20., 800)], 2200), [1., 1.], "no need to share");
    }
    /// Pieces that are in the air are kept from picture to picture. That must not make a
    /// difference to asking for them anew.
    #[test]
    fn it_does_not_matter_how_many_pictures_there_were_before() {
        let mut g = Game::new();
        g.shatter_near(V(0., 11.6, -44.4), 5.6, 13.);
        let i = (0..g.w.len()).find(|&i| g.w[i].kind == Kind::Glass && crate::glazing::make(&g.w[i]) == Make::Plain).unwrap();
        g.shatter(i, shards::Blow::new(g.w[i].p, V(0., 0., -4.), 0.3));
        for (_, f) in g.falls() {
            let parcel = Parcel::new(&f);
            let list = |air: &Air| {
                let (mut bits, mut leaves) = (Vec::new(), Vec::new());
                air.draw((1., 1.), true, &mut bits, &mut leaves);
                let mut all: Vec<Vec<u32>> = bits.iter().map(|b| b.concat()).chain(leaves.iter().map(|l| l.concat())).map(|n| n.iter().map(|x| x.to_bits()).collect()).collect();
                all.sort();
                all
            };
            let mut often = Air::default();
            for k in 0..500 {
                let t = k as f32 * 0.0083;
                often.go(&f, &parcel, t);
                if k % 45 == 7 {
                    let mut once = Air::default();
                    once.go(&f, &parcel, t);
                    assert!(list(&often) == list(&once), "another picture after {t} s");
                }
            }
            // And after loading an older game.
            let mut once = Air::default();
            (once.go(&f, &parcel, 0.2), often.go(&f, &parcel, 0.2));
            assert!(list(&often) == list(&once) && !once.crumbs.is_empty());
        }
    }
    #[test]
    #[ignore = "prints numbers"]
    fn what_an_explosion_costs_the_processor() {
        let mut g = Game::new();
        g.shatter_near(V(0., 11.6, -44.4), 5.6, 13.);
        let least = |what: &mut dyn FnMut()| {
            let one = |what: &mut dyn FnMut()| {
                let start = Instant::now();
                what();
                start.elapsed().as_secs_f32() * 1000.
            };
            (0..200).map(|_| one(what)).fold(f32::MAX, f32::min)
        };
        let falls = g.falls();
        let parcels: Vec<Parcel> = falls.iter().map(|f| Parcel::new(&f.1)).collect();
        println!("{} panes", falls.len());
        println!("glimpse {:.3} ms", least(&mut || drop(g.glimpse())));
        println!("one parcel {:.3} ms", least(&mut || drop(Parcel::new(&falls[0].1))));
        // Something else that uses the memory in between, like all the rest of a picture.
        let mut other = vec![1u8; 60_000_000];
        for from in [0.02, 0.1, 0.3, 0.6, 1.2] {
            let mut air: Vec<Air> = falls.iter().map(|_| Air::default()).collect();
            let mut most = [0f32; 2];
            let (mut bits, mut leaves): (Vec<Bit>, Vec<Leaf>) = (Vec::new(), Vec::new());
            let mut times = Vec::new();
            for k in 0..20 {
                other.iter_mut().step_by(64).for_each(|b| *b = b.wrapping_add(1));
                let start = Instant::now();
                (bits.clear(), leaves.clear());
                for (((_, f), p), a) in falls.iter().zip(&parcels).zip(&mut air) {
                    a.go(f, p, from + k as f32 * 0.009);
                    a.draw((0.5, 0.5), true, &mut bits, &mut leaves);
                }
                times.push(start.elapsed().as_secs_f32() * 1000.);
                most = [most[0].max(bits.len() as f32), most[1].max(leaves.len() as f32)];
            }
            let first = times.remove(0);
            times.sort_by(f32::total_cmp);
            println!("after {from} s: {} crumbs and {} flat pieces in {:.3} ms, the first time {first:.3} ms", most[0], most[1], times[times.len() / 2]);
        }
        let place = |i: usize| V(3.1 + i as f32 * 0.13, 11.2, -48.);
        let start = Instant::now();
        (0..20).for_each(|i| drop(lamps::at(&g, place(i))));
        let first = start.elapsed().as_secs_f32() * 50.;
        println!("light at a new place {first:.3} ms, again {:.3} ms", least(&mut || drop(lamps::at(&g, place(0)))));
    }
    #[test]
    fn a_picture_of_crumbs_can_be_repeated_without_a_seam() {
        let p = crumbs();
        // The step from the last column to the first is no larger than between any others.
        let step = |a: usize, b: usize| (0..512).map(|y| (p[y * 512 + a][2] as i32 - p[y * 512 + b][2] as i32).abs()).sum::<i32>() / 512;
        assert!(step(511, 0) < step(100, 101) * 2, "{} {}", step(511, 0), step(100, 101));
    }
}

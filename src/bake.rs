//! Works out, once at start-up, where the light of every lamp ends up.
//!
//! Real shadows for a hundred lamps are far too slow to compute per frame. But
//! lamps and walls do not move, so it is enough to do it once: rays are traced
//! from thousands of points on every surface, and the answers are kept in a
//! texture, the lightmap. The shader only looks them up.
//!
//! A lamp can still be shot out or lose power at any time. That is why the
//! lightmap does not store finished light. For each point (texel) it stores
//! *how much of each nearby lamp is visible*, and the shader multiplies that by
//! what the lamp is doing right now. It also stores one bounce of light off the
//! surroundings, which gives rooms their colour, a little of the city's glow behind every
//! window (`city`), and how much open sky there is.
//!
//! The file has three parts: `Tracer` answers "what does this ray hit?", `Patch`
//! and `pack` lay the surfaces out on the texture, and `run` puts it together.
use super::fittings::{skin, Builder, Key, Paint};
use super::gleam::Gleams;
use super::lamps::{self, LAMPS};
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Width of the lightmap in texels. The height depends on the level.
pub(super) const WIDTH: usize = 2048;
/// Distance between lightmap samples in metres, indoors and in the streets.
const FINE: f32 = 0.25;
const COARSE: f32 = 0.5;
/// Bounced light changes slowly, so it is sampled at a wider spacing.
const WIDE: f32 = 0.8;
/// Bounced light is stored as the square root of value / RANGE, which spends
/// the 256 steps where the eye is most sensitive. hall.frag undoes this.
pub(super) const RANGE: f32 = 1.5;
/// Samples start this far off the surface, clear of skirting boards.
const LIFT: f32 = 0.025;

// ---------------------------------------------------------------------------
// Rays
// ---------------------------------------------------------------------------

/// A box that stops light.
pub(super) struct Solid {
    pub low: V,
    pub high: V,
    /// Colour of the light it reflects, linear.
    pub tint: V,
    /// Light it gives off itself, linear.
    pub glow: V,
}
impl Solid {
    pub fn new(low: V, high: V, Paint(kind, tint, _): Paint) -> Self {
        let color = lamps::linear(tint);
        // Screens and light strips shine. What they do to their surroundings is worked out
        // in gleam.rs: few of the rays below would ever hit one.
        let shines = kind == skin::GLOW || kind == skin::PLASMA;
        Self {
            low,
            high,
            tint: if shines { O } else { color },
            glow: if shines { color * 1.6 } else { O },
        }
    }
    fn holds(&self, p: V) -> bool {
        let (a, b) = (self.low, self.high);
        p.0 > a.0 && p.0 < b.0 && p.1 > a.1 && p.1 < b.1 && p.2 > a.2 && p.2 < b.2
    }
}
/// The first thing a ray runs into.
struct Hit {
    far: f32,
    solid: usize,
    normal: V,
}
/// All boxes, sorted into a grid of one-metre cubes. A ray walks from cube to
/// cube and only tests the few boxes it finds there.
pub(super) struct Tracer {
    solids: Vec<Solid>,
    low: V,
    size: [i32; 3],
    /// Cube `i` contains `items[start[i]..start[i + 1]]`.
    start: Vec<u32>,
    items: Vec<u32>,
    /// Lamps that can reach each cube, as (first, end) in `near`.
    lamps: Vec<(u32, u32)>,
    near: Vec<u16>,
}
/// Component of a vector by number.
fn part(v: V, axis: usize) -> f32 {
    [v.0, v.1, v.2][axis]
}

impl Tracer {
    /// Everything that stops light.
    pub(super) fn solids(&self) -> &[Solid] {
        &self.solids
    }
    pub fn new(solids: Vec<Solid>, lights: &[level::Lamp]) -> Self {
        let mut low = V(1e9, 1e9, 1e9);
        let mut high = V(-1e9, -1e9, -1e9);
        for s in &solids {
            low = V(low.0.min(s.low.0), low.1.min(s.low.1), low.2.min(s.low.2));
            high = V(high.0.max(s.high.0), high.1.max(s.high.1), high.2.max(s.high.2));
        }
        low = V(low.0.floor(), low.1.floor(), low.2.floor());
        let size = [0, 1, 2].map(|k| (part(high, k) - part(low, k)).floor() as i32 + 1);
        let count = (size[0] * size[1] * size[2]) as usize;
        let mut lists: Vec<Vec<u32>> = vec![Vec::new(); count];
        for (i, s) in solids.iter().enumerate() {
            // The cubes touched by the box, with a hair of tolerance.
            let a = [0, 1, 2].map(|k| ((part(s.low - low, k) - 1e-3).floor() as i32).clamp(0, size[k] - 1));
            let b = [0, 1, 2].map(|k| ((part(s.high - low, k) + 1e-3).floor() as i32).clamp(0, size[k] - 1));
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        lists[((z * size[1] + y) * size[0] + x) as usize].push(i as u32);
                    }
                }
            }
        }
        let mut start = Vec::with_capacity(count + 1);
        let mut items = Vec::new();
        for list in &lists {
            start.push(items.len() as u32);
            items.extend(list);
        }
        start.push(items.len() as u32);
        // A million cubes and hundreds of lamps: row by row on all cores, and most lamps are
        // too far from the whole row.
        let one = V(1., 1., 1.);
        let rows = parallel((size[1] * size[2]) as usize, |r| {
            let at = low + V(0., (r as i32 % size[1]) as f32, (r as i32 / size[1]) as f32);
            let close: Vec<u16> = (0..lights.len()).filter(|&k| lamps::gap(lights[k].p, at, at + one + X * size[0] as f32) < lights[k].reach + 0.01).map(|k| k as u16).collect();
            let (mut ends, mut near) = (Vec::with_capacity(size[0] as usize), Vec::new());
            for x in 0..size[0] {
                let cube = at + X * x as f32;
                near.extend(close.iter().copied().filter(|&k| lamps::gap(lights[k as usize].p, cube, cube + one) < lights[k as usize].reach));
                ends.push(near.len() as u32);
            }
            (ends, near)
        });
        let mut reach = Vec::with_capacity(count);
        let mut near = Vec::new();
        for (ends, list) in rows {
            let mut first = near.len() as u32;
            let base = first;
            for end in ends {
                reach.push((first, base + end));
                first = base + end;
            }
            near.extend(list);
        }
        Self { solids, low, size, start, items, lamps: reach, near }
    }

    fn cube(&self, p: V) -> Option<usize> {
        let q = p - self.low;
        let c = [q.0.floor() as i32, q.1.floor() as i32, q.2.floor() as i32];
        ((0..3).all(|k| c[k] >= 0 && c[k] < self.size[k]))
            .then(|| ((c[2] * self.size[1] + c[1]) * self.size[0] + c[0]) as usize)
    }
    fn inside(&self, cube: usize) -> &[u32] {
        &self.items[self.start[cube] as usize..self.start[cube + 1] as usize]
    }
    /// Is this point buried in something solid?
    pub fn buried(&self, p: V) -> bool {
        self.cube(p)
            .is_some_and(|c| self.inside(c).iter().any(|&i| self.solids[i as usize].holds(p)))
    }
    fn lamps_near(&self, p: V) -> &[u16] {
        self.cube(p).map_or(&[], |c| {
            let (a, b) = self.lamps[c];
            &self.near[a as usize..b as usize]
        })
    }

    /// Follow a ray for `far` metres. `any` stops at the first box found, which
    /// is enough to know that something is in the way.
    fn cast(&self, from: V, dir: V, far: f32, any: bool) -> Option<Hit> {
        self.follow::<false>(from, dir, far, any)
    }
    /// `THROUGH`: things that glow do not stop it.
    fn follow<const THROUGH: bool>(&self, from: V, dir: V, far: f32, any: bool) -> Option<Hit> {
        // A broken number would never reach the end of the grid.
        if !(from.dot(dir) + dir.len()).is_finite() {
            return None;
        }
        let d = [dir.0, dir.1, dir.2].map(|x| if x.abs() < 1e-7 { 1e-7 } else { x });
        let inv = d.map(|x| 1. / x);
        let o = [from.0, from.1, from.2];
        let q = from - self.low;
        let mut c = [q.0.floor() as i32, q.1.floor() as i32, q.2.floor() as i32];
        // Distance along the ray to the next cube boundary on each axis.
        let mut next = [0f32; 3];
        for k in 0..3 {
            let edge = part(self.low, k) + c[k] as f32 + if d[k] > 0. { 1. } else { 0. };
            next[k] = (edge - o[k]) * inv[k];
        }
        let mut best: Option<Hit> = None;
        let mut limit = far;
        loop {
            if (0..3).any(|k| c[k] < 0 || c[k] >= self.size[k]) {
                return best;
            }
            let cube = ((c[2] * self.size[1] + c[1]) * self.size[0] + c[0]) as usize;
            for &i in self.inside(cube) {
                let s = &self.solids[i as usize];
                // Slab test: the ray is inside the box where it is between all
                // three pairs of planes at once.
                let (mut enter, mut leave, mut axis) = (f32::MIN, f32::MAX, 0);
                for k in 0..3 {
                    let a = (part(s.low, k) - o[k]) * inv[k];
                    let b = (part(s.high, k) - o[k]) * inv[k];
                    let (a, b) = if a < b { (a, b) } else { (b, a) };
                    if a > enter {
                        enter = a;
                        axis = k;
                    }
                    leave = leave.min(b);
                }
                if enter < leave && leave > 0. && enter < limit && !(THROUGH && s.glow != O) {
                    let normal = [X, Y, Z][axis] * -d[axis].signum();
                    limit = enter.max(0.);
                    best = Some(Hit { far: limit, solid: i as usize, normal });
                    if any {
                        return best;
                    }
                }
            }
            let k = if next[0] < next[1] {
                if next[0] < next[2] { 0 } else { 2 }
            } else if next[1] < next[2] {
                1
            } else {
                2
            };
            if next[k] > limit {
                return best;
            }
            c[k] += d[k].signum() as i32;
            next[k] += inv[k].abs();
        }
    }
    /// How far one can look from here, `far` metres at most.
    pub fn view(&self, from: V, dir: V, far: f32) -> f32 {
        self.cast(from, dir, far, false).map_or(far, |h| h.far)
    }
    /// Is this inside of something that does not shine itself?
    pub fn dark(&self, p: V) -> bool {
        self.cube(p).is_some_and(|c| self.inside(c).iter().any(|&i| self.solids[i as usize].glow == O && self.solids[i as usize].holds(p)))
    }
    /// The same as `clear` for something that glows. It does not stand in its own light.
    pub fn reaches(&self, a: V, b: V) -> bool {
        let d = b - a;
        let far = d.len();
        far < 1e-3 || self.follow::<true>(a, d * (1. / far), far - 0.01, true).is_none()
    }
    /// Can light travel between these two points?
    pub fn clear(&self, a: V, b: V) -> bool {
        let d = b - a;
        let far = d.len();
        far < 1e-3 || self.cast(a, d * (1. / far), far - 0.01, true).is_none()
    }

    /// Direct light arriving at a point on a surface, one ray per lamp.
    fn received(&self, p: V, n: V) -> V {
        let mut sum = O;
        for &i in self.lamps_near(p) {
            let l = &lamps::drawn()[i as usize];
            let strength = lamps::falloff(l, p) * facing(l.p - p, n);
            // The signals of a parked car are nearly always off.
            if strength > 1e-4 && l.flicker != level::SIGNAL && self.clear(p, l.p) {
                sum = sum + lamps::light(l) * strength;
            }
        }
        sum
    }
    /// Look around from a point: the average light coming off everything in
    /// view, and the share of the view that is open sky.
    fn surroundings(&self, p: V, n: V, rays: usize) -> (V, f32) {
        let (mut light, mut sky) = (O, 0.);
        let room = level().zones.iter().find(|z| z.holds(p)).filter(|z| z.open < 0.5);
        for i in 0..rays {
            let d = scatter(n, i, rays);
            let hit = self.cast(p, d, 60., false);
            // Out through a window, or only into the room next door?
            let far = p + d * hit.as_ref().map_or(60., |h| h.far - LIFT);
            if room.is_some_and(|z| !z.holds(far) && fittings::shelter(far) < 0.5) {
                light = light + city(p, d);
            }
            match hit {
                Some(hit) => {
                    let s = &self.solids[hit.solid];
                    let e = self.received(p + d * hit.far + hit.normal * LIFT, hit.normal);
                    let back = V(e.0 * s.tint.0, e.1 * s.tint.1, e.2 * s.tint.2);
                    light = light + back * std::f32::consts::FRAC_1_PI;
                }
                None => sky += 1.,
            }
        }
        // Light does not stop after one bounce. In closed rooms the rest adds
        // roughly as much again.
        (light * (2. / rays as f32), sky / rays as f32)
    }
    /// Open space right in front of a surface: 1 on a bare wall, less in
    /// corners and under furniture.
    fn room_around(&self, p: V, n: V) -> f32 {
        const RAYS: usize = 20;
        const FAR: f32 = 1.3;
        let blocked: f32 = (0..RAYS)
            .filter_map(|i| self.cast(p, scatter(n, i, RAYS), FAR, false))
            .map(|h| (1. - h.far / FAR).powi(2))
            .sum();
        1. - blocked / RAYS as f32
    }
}

/// What comes in through a window at night. The signs and streets of the city are no lamps
/// of this level, but they paint the ceilings of dark rooms: pink over one street, green over
/// the next. Most of it comes from below.
fn city(p: V, d: V) -> V {
    let hue = 0.5 + 0.5 * (p.0 * 0.21 + p.2 * 0.17 + p.1 * 0.5).sin();
    let below = ((0.35 - d.1) / 0.9).clamp(0., 1.);
    V(0.200, 0.045, 0.115).mix(V(0.030, 0.135, 0.150), hue) * (0.25 + 0.75 * below)
}
/// Cosine between a surface normal and the direction to a lamp. Zero stands for
/// a point in the air, which takes light from all sides.
fn facing(to: V, n: V) -> f32 {
    if n == O {
        0.5
    } else {
        (to.dot(n) / to.len().max(1e-4)).max(0.)
    }
}
/// Direction `i` of `count` spread evenly over the half space in front of `n`,
/// denser towards the middle, the way a matt surface collects light. Without a
/// normal they cover the whole sphere.
fn scatter(n: V, i: usize, count: usize) -> V {
    let t = (i as f32 + 0.5) / count as f32;
    let (s, c) = (i as f32 * 2.399_963).sin_cos(); // golden angle
    if n == O {
        let y = 1. - 2. * t;
        let r = (1. - y * y).sqrt();
        return V(r * c, y, r * s);
    }
    let r = t.sqrt();
    let u = if n.1.abs() > 0.7 { X } else { Y };
    let u = (u - n * u.dot(n)).unit();
    let v = V(n.1 * u.2 - n.2 * u.1, n.2 * u.0 - n.0 * u.2, n.0 * u.1 - n.1 * u.0);
    u * (r * c) + v * (r * s) + n * (1. - t).sqrt()
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Part of the scenery that gets its own rectangle of the lightmap.
pub(super) struct Patch {
    /// Vertices of the chunk's batch that belong to it.
    pub first: usize,
    pub count: usize,
    pub shape: Shape,
}
pub(super) enum Shape {
    /// A flat face: corner, two edges and normal. If there are four vertices they are in
    /// the order corner, corner + u, corner + u + v, corner + v.
    Flat { p: V, u: V, v: V, n: V, step: f32 },
    /// Something round or leafy, lit along the line from `a` to `b`.
    Line { a: V, b: V },
}
impl Patch {
    /// Size of the rectangle in texels. Samples sit on the very edges of a
    /// face, so that neighbouring faces agree there and no seam shows.
    fn size(&self) -> (usize, usize) {
        let count = |len: f32, step: f32| {
            if len < 0.12 { 1 } else { (len / step).ceil() as usize + 1 }
        };
        match self.shape {
            Shape::Flat { u, v, step, .. } => (count(u.len(), step), count(v.len(), step)),
            Shape::Line { a, b } => (count((b - a).len(), 0.5), 1),
        }
    }
    /// Point on the surface at fractions `s` and `t` of its edges, and the
    /// direction it faces.
    fn at(&self, s: f32, t: f32) -> (V, V) {
        match self.shape {
            Shape::Flat { p, u, v, n, .. } => {
                // Keep two centimetres away from the edge, out of the wall next
                // to it.
                let inset = |x: f32, len: f32| {
                    let m = (0.02 / len.max(1e-4)).min(0.5);
                    x.clamp(m, 1. - m)
                };
                (p + u * inset(s, u.len()) + v * inset(t, v.len()) + n * LIFT, n)
            }
            Shape::Line { a, b } => (a + (b - a) * s, O),
        }
    }
}
/// Find a place on the texture for every rectangle: tallest first, in rows.
/// Returns the corners and the height used.
fn pack(sizes: &[(usize, usize)]) -> (Vec<(usize, usize)>, usize) {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((sizes[i].1, sizes[i].0)));
    let mut places = vec![(0, 0); sizes.len()];
    let (mut x, mut y, mut tall) = (0, 0, 0);
    for i in order {
        let (w, h) = sizes[i];
        if x + w > WIDTH {
            x = 0;
            y += tall;
            tall = 0;
        }
        places[i] = (x, y);
        x += w;
        tall = tall.max(h);
    }
    (places, y + tall)
}

// ---------------------------------------------------------------------------
// Putting it together
// ---------------------------------------------------------------------------

/// Channels stored per texel: ten lamps, corners (ambient occlusion), where people walk and
/// touch (traces.rs), three for bounced light and one for the sky. Four RGBA layers in total.
const CHANNELS: usize = 16;
type Texel = [u8; CHANNELS];

/// Bounced light in the air, for people and things that move.
pub(super) struct Probes {
    low: V,
    size: [usize; 3],
    /// Light, sky, and whether the probe is out in the open rather than buried.
    cells: Vec<(V, f32, f32)>,
}
/// Distance between probes.
const GRID: V = V(2., 1.25, 2.);

pub(super) struct Light {
    pub height: usize,
    /// Four RGBA images of WIDTH x height.
    pub layers: Vec<Vec<u8>>,
    /// The lamps that matter to each chunk, in the order of the channels.
    pub lamps: HashMap<Key, Vec<usize>>,
}
/// What moving things need after the lightmap is done.
pub(super) struct Air {
    pub tracer: Tracer,
    pub probes: Probes,
}
static AIR: OnceLock<Air> = OnceLock::new();
/// The baked light in the air, if there is any yet.
pub(super) fn air() -> Option<&'static Air> {
    AIR.get()
}

impl Air {
    /// The light that comes to `from` along a ray. None if it leads to the sky. Lamps are
    /// dimmed here: this is for blurred pictures, where one of them would be a large blot.
    pub fn glimpse(&self, from: V, dir: V, far: f32) -> Option<V> {
        let t = &self.tracer;
        let hit = t.cast(from, dir, far, false)?;
        let s = &t.solids[hit.solid];
        let p = from + dir * hit.far + hit.normal * LIFT;
        let (soft, sky) = self.probes.at(t, p + hit.normal * 0.15);
        let e = t.received(p, hit.normal) * std::f32::consts::FRAC_1_PI + soft + V(0.011, 0.014, 0.022) * sky;
        Some(V(e.0 * s.tint.0, e.1 * s.tint.1, e.2 * s.tint.2) + s.glow * 0.15)
    }
}

/// Run `job` for 0..count on all processor cores and collect the results in order.
pub(super) fn parallel<T: Send>(count: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(count));
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= count {
                    return;
                }
                let result = job(i);
                done.lock().unwrap().push((i, result));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

/// Everything that decides what the light looks like, as one number (kept.rs). The program
/// itself is added there: whatever this forgets has to come out of its source.
fn key(b: &Builder, tracer: &Tracer) -> kept::Sum {
    let mut all = kept::Sum::default();
    for s in &tracer.solids {
        [s.low, s.high, s.tint, s.glow].into_iter().for_each(|v| all.v(v));
    }
    let lights = |all: &mut kept::Sum, list: &[level::Lamp]| for l in list {
        [l.p, l.min, l.max].into_iter().for_each(|v| all.v(v));
        [l.color, l.reach.to_bits(), l.power.to_bits(), l.flicker.to_bits(), l.form as u32].into_iter().for_each(|x| all.add(x as u64));
    };
    lights(&mut all, &level().lamps);
    lights(&mut all, lamps::drawn());
    let cells: Vec<_> = b.cells.iter().collect();
    for sum in parallel(cells.len(), |i| {
        let (key, c) = &cells[i];
        let mut s = kept::Sum::default();
        [key.0, key.1, key.2].into_iter().for_each(|k| s.add(k as u64));
        s.v(c.low);
        s.v(c.high);
        s.bytes(c.batch.bytes());
        for p in &c.patches {
            s.add((p.first as u64) << 32 | p.count as u64);
            match p.shape {
                Shape::Flat { p, u, v, n, step } => {
                    [p, u, v, n].into_iter().for_each(|v| s.v(v));
                    s.add(step.to_bits() as u64);
                }
                Shape::Line { a, b } => [a, b].into_iter().for_each(|v| s.v(v)),
            }
        }
        s.total()
    }) {
        all.add(sum);
    }
    // The signs of the city shine, too, and paths lead where people walk.
    all.bytes(format!("{:?}", b.signs).as_bytes());
    all
}
/// Trace everything: the pictures of the lightmap, the lamps of every chunk, the light in the air.
fn trace(b: &Builder, tracer: &Tracer, traces: &traces::Traces, places: &[(usize, usize)], sizes: &[(usize, usize)], height: usize) -> kept::Kept {
    let gleams = Gleams::new(b, tracer, &level().lamps);
    let cells: Vec<_> = b.cells.values().collect();
    let results = parallel(cells.len(), |i| chunk(tracer, &gleams, traces, &cells[i].patches, cells[i].low, cells[i].high));
    let mut layers = vec![vec![0u8; WIDTH * height * 4]; CHANNELS / 4];
    let (mut lists, mut at) = (Vec::new(), 0);
    for (cell, (list, texels)) in cells.iter().zip(results) {
        lists.push(list);
        let mut from = texels.into_iter();
        for _ in &cell.patches {
            let ((x, y), (w, h)) = (places[at], sizes[at]);
            at += 1;
            for j in 0..h {
                for i in 0..w {
                    let texel = from.next().unwrap();
                    let to = ((y + j) * WIDTH + x + i) * 4;
                    for (k, layer) in layers.iter_mut().enumerate() {
                        layer[to..to + 4].copy_from_slice(&texel[k * 4..k * 4 + 4]);
                    }
                }
            }
        }
    }
    kept::Kept { height, layers, lists, cells: probes(tracer, &gleams).cells }
}
/// The key and the light that belongs to it, without looking for a file.
#[cfg(test)]
pub(super) fn work_out(b: &mut Builder) -> (kept::Sum, kept::Kept) {
    let tracer = Tracer::new(std::mem::take(&mut b.solids_for_light), &level().lamps);
    let sizes: Vec<(usize, usize)> = b.cells.values().flat_map(|c| c.patches.iter().map(Patch::size)).collect();
    let (places, height) = pack(&sizes);
    let traces = b.traces.take().unwrap_or_else(|| traces::Traces::new(level()));
    (key(b, &tracer), trace(b, &tracer, &traces, &places, &sizes, height))
}

/// Bake everything: fills in the texture coordinates of the scenery and returns
/// the lightmap.
pub(super) fn run(b: &mut Builder) -> Light {
    let clock = Instant::now();
    let tracer = Tracer::new(std::mem::take(&mut b.solids_for_light), &level().lamps);
    let sizes: Vec<(usize, usize)> = b.cells.values().flat_map(|c| c.patches.iter().map(Patch::size)).collect();
    let (places, height) = pack(&sizes);
    let traces = b.traces.take();
    let kept = kept::light(key(b, &tracer), || {
        let own;
        let traces = match &traces {
            Some(t) => t,
            None => { own = traces::Traces::new(level()); &own }
        };
        trace(b, &tracer, traces, &places, &sizes, height)
    });
    let mut at = 0;
    for cell in b.cells.values_mut() {
        for patch in &cell.patches {
            let ((x, y), (w, h)) = (places[at], sizes[at]);
            at += 1;
            // Vertices point at the centres of the outermost texels.
            let spot = |s: f32, t: f32| {
                [
                    (x as f32 + 0.5 + s * (w - 1) as f32) / WIDTH as f32,
                    (y as f32 + 0.5 + t * (h - 1) as f32) / height as f32,
                ]
            };
            match patch.shape {
                // A face with rounded edges (carpenter.rs) has more corners than four.
                Shape::Flat { p, u, v, .. } if patch.count > 4 => {
                    for k in patch.first..patch.first + patch.count {
                        let d = cell.batch.place(k) - p;
                        let part = |e: V| (d.dot(e) / e.dot(e).max(1e-6)).clamp(0., 1.);
                        cell.batch.baked(k, spot(part(u), part(v)));
                    }
                }
                Shape::Flat { .. } => {
                    for (k, (s, t)) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].into_iter().enumerate() {
                        cell.batch.baked(patch.first + k, spot(s, t));
                    }
                }
                Shape::Line { a, b } => {
                    let d = b - a;
                    for k in patch.first..patch.first + patch.count {
                        let along = (cell.batch.place(k) - a).dot(d) / d.dot(d).max(1e-6);
                        cell.batch.baked(k, spot(along.clamp(0., 1.), 0.));
                    }
                }
            }
        }
    }
    let lists = b.cells.keys().copied().zip(kept.lists).collect();
    let probes = Probes { cells: kept.cells, ..Probes::empty() };
    if std::env::args().any(|a| a == "--tour" || a == "--benchmark") {
        println!(
            "Light: {} surfaces, {} boxes, {WIDTH}x{height} texels in {:.2} s",
            sizes.len(),
            tracer.solids.len(),
            clock.elapsed().as_secs_f32()
        );
    }
    AIR.set(Air { tracer, probes }).ok();
    Light { height: kept.height, layers: kept.layers, lamps: lists }
}

/// Rays for a spot at the edge of a shadow.
const LOOKS: usize = 16;

/// A lamp as something with a size. A point would throw shadows as sharp as a knife. Behind
/// a real lamp they are sharp where the thing touches the floor and get softer from there.
struct Source {
    /// Both ends and the middle.
    ends: [V; 3],
    /// Places spread over all of it.
    places: [V; LOOKS],
}
impl Source {
    fn new(t: &Tracer, lamp: &level::Lamp) -> Self {
        let (half, wide) = (lamps::tube(lamp).unwrap_or(O), lamps::breadth(lamp));
        // Never inside the wall that the lamp hangs on.
        let free = |off: V| (0..4).map(|k| lamp.p + off * 0.5f32.powi(k)).find(|p| t.clear(lamp.p, *p)).unwrap_or(lamp.p);
        let end = if half == O { V(0.7, 0., 0.7) * wide } else { half };
        Self {
            ends: [free(end * -1.), free(end), lamp.p],
            places: std::array::from_fn(|k| {
                let (turn, r) = (even(k, 2) * std::f32::consts::TAU, (even(k, 3) + 0.5).sqrt() * wide);
                free(half * (even(k, 1) * 2.) + V(turn.cos() * r, 0., turn.sin() * r))
            }),
        }
    }
    /// The part of the lamp that a texel sees, averaged over its whole area. One look from its
    /// middle would be all or nothing, and the edge of every slanted shadow a flight of stairs.
    fn share(&self, t: &Tracer, patch: &Patch, (i, j): (usize, usize), p: V) -> f32 {
        let (w, h) = patch.size();
        let at = |x: f32, n: usize| if n < 2 { 0.5 } else { (x / (n - 1) as f32).clamp(0., 1.) };
        let middle = patch.at(at(i as f32, w), at(j as f32, h)).0;
        let (mut seen, mut all) = (0., 0.);
        for (k, place) in self.places.iter().enumerate() {
            let q = p + patch.at(at(i as f32 + even(k, 0) * 1.1, w), at(j as f32 + even(k, 4) * 1.1, h)).0 - middle;
            // What lies behind a thin wall belongs to somebody else.
            if t.clear(p, q) {
                all += 1.;
                seen += t.clear(q, *place) as u8 as f32;
            }
        }
        if all > 0. { seen / all } else { 0. }
    }
}
/// Numbers from -0.5 to 0.5 that cover their range evenly however many are taken, in several
/// directions that have nothing to do with each other.
fn even(k: usize, way: usize) -> f32 {
    // Powers of the number that does for five directions what the golden ratio does for one.
    const STEP: [f32; 5] = [0.881_3, 0.776_7, 0.684_5, 0.603_2, 0.531_6];
    ((k as f32 + 0.5) * STEP[way]).fract() - 0.5
}

/// All texels of one chunk, patch by patch, and the lamps they refer to.
fn chunk(t: &Tracer, gleams: &Gleams, traces: &traces::Traces, patches: &[Patch], low: V, high: V) -> (Vec<usize>, Vec<Texel>) {
    // Where the samples are. Buried ones get their value from neighbours later.
    struct Spot {
        p: V,
        n: V,
        buried: bool,
    }
    let mut spots = Vec::new();
    for patch in patches {
        let (w, h) = patch.size();
        for j in 0..h {
            for i in 0..w {
                let f = |i: usize, n: usize| if n < 2 { 0.5 } else { i as f32 / (n - 1) as f32 };
                let (mut p, n) = patch.at(f(i, w), f(j, h));
                let mut buried = t.buried(p);
                if n == O {
                    // Round things sit inside their own shadow casters. Look at
                    // the light just above them instead.
                    for _ in 0..12 {
                        if !buried {
                            break;
                        }
                        p.1 += 0.3;
                        buried = t.buried(p);
                    }
                }
                spots.push(Spot { p, n, buried });
            }
        }
    }
    // How much of each lamp every spot sees, for all lamps in range.
    let mut found: Vec<(f32, usize, Vec<u8>)> = Vec::new();
    for (index, lamp) in lamps::drawn().iter().enumerate() {
        if lamps::gap(lamp.p, low, high) >= lamp.reach {
            continue;
        }
        let shape = Source::new(t, lamp);
        let strength: Vec<f32> = spots
            .iter()
            .map(|s| if s.buried { 0. } else { lamps::falloff(lamp, s.p) * facing(lamp.p - s.p, s.n) })
            .collect();
        // Most spots see all of the lamp or nothing, and three rays are enough to know it.
        let first: Vec<Option<u8>> = spots
            .iter()
            .zip(&strength)
            .map(|(s, &strength)| (strength > 0.).then(|| shape.ends.iter().filter(|e| t.clear(s.p, **e)).count() as u8))
            .collect();
        let mut seen = vec![0; spots.len()];
        let (mut from, mut total) = (0, 0.);
        for patch in patches {
            let (w, h) = patch.size();
            for k in 0..w * h {
                let Some(count) = first[from + k] else { continue };
                // Only at the edge of a shadow is it worth looking closer.
                let (i, j) = (k % w, k / w);
                let near = |k: usize, n: usize| k.saturating_sub(1)..(k + 2).min(n);
                let edge = count % 3 != 0
                    || near(j, h).any(|b| near(i, w).any(|a| first[from + b * w + a].is_some_and(|c| c != count)));
                let share = if edge { shape.share(t, patch, (i, j), spots[from + k].p) } else { count as f32 / 3. };
                total += share * strength[from + k] * lamp.power;
                seen[from + k] = (share * 255.) as u8;
            }
            from += w * h;
        }
        if total > 0.02 {
            found.push((total, index, seen));
        }
    }
    // The shader has room for ten lamps. Keep those that add the most light.
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.truncate(LAMPS);

    let mut texels: Vec<Texel> = vec![[0; CHANNELS]; spots.len()];
    for (channel, (_, _, seen)) in found.iter().enumerate() {
        for (texel, &s) in texels.iter_mut().zip(seen) {
            texel[channel] = s;
        }
    }
    let byte = |x: f32| (x.clamp(0., 1.) * 255. + 0.5) as u8;
    for (texel, s) in texels.iter_mut().zip(&spots) {
        if !s.buried {
            texel[10] = byte(if s.n == O { 1. } else { t.room_around(s.p, s.n) });
            texel[11] = byte(traces.at(s.p, s.n));
        }
    }
    let mut from = 0;
    let near = gleams.near(low, high);
    for patch in patches {
        let (w, h) = patch.size();
        let shine = gleams.on(t, &near, patch, spots[from..from + w * h].iter().map(|s| (!s.buried).then_some((s.p, s.n))));
        bounce(t, patch, &shine, &mut texels[from..from + w * h]);
        let buried: Vec<bool> = spots[from..from + w * h].iter().map(|s| s.buried).collect();
        spread(&mut texels[from..from + w * h], buried, w, h);
        from += w * h;
    }
    (found.into_iter().map(|(_, i, _)| i).collect(), texels)
}

/// Bounced light and sky, sampled sparsely and blended in between. `shine` is the light of
/// whatever glows (gleam.rs), which has edges and is known for every texel.
fn bounce(t: &Tracer, patch: &Patch, shine: &[V], texels: &mut [Texel]) {
    let (w, h) = patch.size();
    let sparse = |n: usize, len: f32| if n < 2 { 1 } else { (len / WIDE).ceil() as usize + 1 };
    let (nu, nv) = match patch.shape {
        Shape::Flat { u, v, .. } => (sparse(w, u.len()), sparse(h, v.len())),
        Shape::Line { a, b } => (sparse(w, (b - a).len()), 1),
    };
    let f = |i: usize, n: usize| if n < 2 { 0.5 } else { i as f32 / (n - 1) as f32 };
    let mut nodes: Vec<(V, f32, f32)> = Vec::with_capacity(nu * nv);
    for j in 0..nv {
        for i in 0..nu {
            let (p, n) = patch.at(f(i, nu), f(j, nv));
            if t.buried(p) {
                nodes.push((O, 0., 0.));
                continue;
            }
            let (light, sky) = t.surroundings(p, n, 48);
            // Walls see at most half the sky, floors all of it. Store the share
            // of what would be possible.
            let most = if n == O { 0.5 } else { 0.5 + 0.5 * n.1 };
            nodes.push((light, (sky / most.max(0.15)).min(1.), 1.));
        }
    }
    let byte = |x: f32| (x.clamp(0., 1.) * 255. + 0.5) as u8;
    for j in 0..h {
        for i in 0..w {
            // Weighted average of the four nodes around, ignoring buried ones.
            let (x, y) = (f(i, w) * (nu - 1) as f32, f(j, h) * (nv - 1) as f32);
            let (mut light, mut sky, mut sum) = (O, 0., 1e-5);
            for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (cx, cy) = ((x as usize + a).min(nu - 1), (y as usize + b).min(nv - 1));
                let share = |t: f32, k: usize| if k == 0 { 1. - t.fract() } else { t.fract() };
                let (l, s, open) = nodes[cy * nu + cx];
                let weight = share(x, a) * share(y, b) * open;
                light = light + l * weight;
                sky += s * weight;
                sum += weight;
            }
            light = light * (1. / sum) + shine[j * w + i];
            let e = |c: f32| byte((c / RANGE).max(0.).sqrt());
            texels[j * w + i][12..].copy_from_slice(&[e(light.0), e(light.1), e(light.2), byte(sky / sum)]);
        }
    }
}

/// Fill buried texels from their neighbours, so that their black does not bleed
/// along the foot of a wall when the texture is blended.
fn spread(texels: &mut [Texel], mut buried: Vec<bool>, w: usize, h: usize) {
    for _ in 0..3 {
        if !buried.iter().any(|b| *b) {
            return;
        }
        let before = buried.clone();
        for j in 0..h {
            for i in 0..w {
                if !before[j * w + i] {
                    continue;
                }
                let mut sum = [0u32; CHANNELS];
                let mut n = 0;
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                    let (x, y) = (i as i32 + dx, j as i32 + dy);
                    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                        continue;
                    }
                    let k = y as usize * w + x as usize;
                    if !before[k] {
                        n += 1;
                        for (s, t) in sum.iter_mut().zip(texels[k]) {
                            *s += t as u32;
                        }
                    }
                }
                if n > 0 {
                    texels[j * w + i] = sum.map(|s| (s / n) as u8);
                    buried[j * w + i] = false;
                }
            }
        }
    }
}

/// Sample the light in the air on a regular grid.
fn probes(t: &Tracer, gleams: &Gleams) -> Probes {
    let Probes { low, size, .. } = Probes::empty();
    let cells = parallel(size[2], |k| {
        let mut row = Vec::with_capacity(size[0] * size[1]);
        for j in 0..size[1] {
            for i in 0..size[0] {
                let p = low + V(i as f32 * GRID.0, j as f32 * GRID.1, k as f32 * GRID.2);
                if t.buried(p) {
                    row.push((O, 0., 0.));
                } else {
                    let (light, sky) = t.surroundings(p, O, 32);
                    let shine = gleams.at(t, &gleams.near(p, p), p, O, 0.6);
                    row.push((light + shine, (sky * 2.).min(1.), 1.));
                }
            }
        }
        row
    });
    Probes { low, size, cells: cells.concat() }
}
impl Probes {
    fn empty() -> Self {
        Self { low: V(-40., -7., -72.), size: [40, 32, 50], cells: Vec::new() }
    }
    /// Bounced light and sky at a point, blended from the probes around it.
    /// Probes behind a wall are left out by checking the line of sight.
    pub fn at(&self, t: &Tracer, p: V) -> (V, f32) {
        let q = p - self.low;
        let q = [q.0 / GRID.0, q.1 / GRID.1, q.2 / GRID.2];
        let (mut light, mut sky, mut sum) = (O, 0., 1e-5);
        for corner in 0..8 {
            let mut weight = 1.;
            let mut c = [0usize; 3];
            for k in 0..3 {
                let up = corner >> k & 1;
                let base = q[k].floor();
                weight *= if up == 1 { q[k] - base } else { 1. - (q[k] - base) };
                c[k] = (base as i32 + up).clamp(0, self.size[k] as i32 - 1) as usize;
            }
            let (l, s, open) = self.cells[(c[2] * self.size[1] + c[1]) * self.size[0] + c[0]];
            let at = self.low + V(c[0] as f32 * GRID.0, c[1] as f32 * GRID.1, c[2] as f32 * GRID.2);
            if open == 0. || weight < 1e-3 || !t.clear(p, at) {
                continue;
            }
            light = light + l * weight;
            sky += s * weight;
            sum += weight;
        }
        (light * (1. / sum), sky / sum)
    }
}

/// Spacing of lightmap samples for a surface in a place this sheltered.
pub(super) fn spacing(shelter: f32) -> f32 {
    if shelter < 0.5 { COARSE } else { FINE }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn room() -> Tracer {
        // A closed box of 4 x 4 x 4 m around the origin with a pillar in it.
        let grey = Paint(skin::CONCRETE, 0x808080, 1.);
        let mut solids = Vec::new();
        for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
            for s in [-1., 1.] {
                let c = n * (s * 2.1);
                let h = n * 0.1 + (u + v) * 2.2;
                solids.push(Solid::new(c - h, c + h, grey));
            }
        }
        solids.push(Solid::new(V(-0.2, -2., -0.2), V(0.2, 1., 0.2), grey));
        Tracer::new(solids, &[])
    }
    #[test]
    fn rays_stop_at_the_nearest_box() {
        let t = room();
        let hit = t.cast(V(-1.5, 0., 0.), X, 10., false).unwrap();
        assert!((hit.far - 1.3).abs() < 1e-3 && hit.normal == X * -1.);
        // Over the pillar the ray reaches the far wall.
        let hit = t.cast(V(-1.5, 1.5, 0.), X, 10., false).unwrap();
        assert!((hit.far - 3.5).abs() < 1e-3);
        assert!(!t.clear(V(-1.5, 0., 0.), V(1.5, 0., 0.)));
        assert!(t.clear(V(-1.5, 0., 1.), V(1.5, 0., 1.)));
        assert!(t.buried(V(0., 0., 0.)) && !t.buried(V(1., 0., 0.)));
    }
    #[test]
    fn closed_rooms_have_no_sky_and_corners_are_tight() {
        let t = room();
        let (_, sky) = t.surroundings(V(1., -1.97, 1.), Y, 64);
        assert_eq!(sky, 0.);
        let middle = t.room_around(V(1., 1.97, 1.), Y * -1.);
        let corner = t.room_around(V(1.95, -1.97, 1.95), Y);
        assert!(corner < middle * 0.75, "{corner} {middle}");
    }
    #[test]
    fn scattered_directions_stay_in_front_and_are_even() {
        for n in [X, Y, Z * -1.] {
            let mut sum = O;
            for i in 0..64 {
                let d = scatter(n, i, 64);
                assert!((d.len() - 1.).abs() < 1e-3 && d.dot(n) > 0.);
                sum = sum + d;
            }
            assert!(sum.unit().dot(n) > 0.99);
        }
    }
    #[test]
    fn packed_rectangles_do_not_overlap() {
        let sizes: Vec<_> = (0..900).map(|i| (1 + i * 7 % 40, 1 + i * 11 % 13)).collect();
        let (places, height) = pack(&sizes);
        let mut used = vec![false; WIDTH * height];
        for ((x, y), (w, h)) in places.iter().zip(&sizes) {
            for j in *y..y + h {
                for i in *x..x + w {
                    assert!(!std::mem::replace(&mut used[j * WIDTH + i], true));
                }
            }
        }
    }
    #[test]
    fn no_lamp_is_walled_in() {
        // A lamp inside a box would light nothing at all.
        let mut b = fittings::scenery(level());
        let t = Tracer::new(std::mem::take(&mut b.solids_for_light), &[]);
        for l in &level().lamps {
            let half = lamps::tube(l).unwrap_or(O);
            assert!(
                [-1., 0., 1.].iter().any(|s| !t.buried(l.p + half * *s)),
                "lamp at {:?} is buried in one of {:?}",
                l.p,
                fittings::scenery(level()).solids_for_light.iter().filter(|s| s.holds(l.p)).map(|s| (s.low, s.high)).collect::<Vec<_>>()
            );
        }
    }
}

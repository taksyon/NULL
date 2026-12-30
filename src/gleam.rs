//! What glows without being a lamp lights its surroundings too: neon signs, strips of light,
//! screens, lit windows and the bright columns of the tower.
//!
//! The level knows a few hundred lamps. They can be shot out, guards see by them, and every
//! surface keeps a list of the ten that matter to it. The place has thousands of smaller things
//! that shine, though, and for a long time none of them did more than look bright: a red strip
//! next to a black wall. That is a picture of a light, not a light.
//!
//! So after everything is built, this file goes through the finished scenery and collects
//! whatever is painted with light. It does not matter who put it there. Pieces that lie close
//! together become one [`Gleam`], a point that shines more strongly to some sides than to
//! others. bake.rs then asks for every spot of every surface what arrives there, with a ray to
//! each of them, so that a counter keeps the light of its strip off the floor behind it. The
//! answer joins the bounced light in the lightmap. It costs nothing while the game runs, needs
//! no lamp of the shader, and works in low quality as well.
//!
//! The rules know nothing of it. Whoever hides in the red shine of a sign is still hidden.
use super::bake::{parallel, Patch, Shape, Tracer};
use super::fittings::{skin, Builder, Cell};
use super::level::{Form, Lamp};
use super::*;
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_1_PI, PI};

/// Everything within a cube of this size becomes one point: up close, and from further away.
const FINE: f32 = 0.25;
const COARSE: f32 = 1.;
/// From here on the coarse points are good enough.
const FAR: f32 = 2.2;
/// A real tube is far brighter than anything a display can show. In the picture it has to stay
/// below the point where it would lose its colour. Its surroundings are told its full strength.
const TUBE: f32 = 14.;
/// The same for things that are shown about as bright as they are.
const FLAT: f32 = 5.;
/// Less than this is lost among the light that is there anyway.
const FAINT: f32 = 0.0012;

/// A flat piece of something that shines.
#[derive(Clone, Copy)]
struct Shard {
    p: V,
    n: V,
    /// Brightness times area.
    light: V,
    /// Mean square of the distance from its middle.
    wide: f32,
}
/// Something small that shines.
#[derive(Clone, Copy, Debug)]
pub(super) struct Gleam {
    /// Its middle, a little in front of whatever it is fixed to.
    p: V,
    /// What it sends to the east, west, up, down, south and north: brightness times area.
    sides: [V; 6],
    /// How far its light can be seen at all.
    reach: f32,
    /// Mean square of the distance from its middle. Up close it is no point any more.
    wide: f32,
}
/// Everything that shines, in two sizes.
#[derive(Default)]
pub(super) struct Gleams {
    fine: Vec<Gleam>,
    /// The same things in larger groups, and which of the fine ones they are made of.
    coarse: Vec<(Gleam, std::ops::Range<usize>)>,
}

/// What a light amounts to for the eye.
fn weight(c: V) -> f32 {
    c.0 * 0.30 + c.1 * 0.55 + c.2 * 0.15
}
/// Which three of the six sides a direction points to, and how much.
fn shares(d: V) -> [(usize, f32); 3] {
    let side = |k: usize, x: f32| (k + (x < 0.) as usize, x.abs());
    [side(0, d.0), side(2, d.1), side(4, d.2)]
}

impl Gleam {
    /// One point for a handful of shards.
    fn of(shards: &[Shard]) -> Self {
        let (mut p, mut sum, mut sides) = (O, 1e-12, [O; 6]);
        for s in shards {
            let w = weight(s.light);
            p = p + s.p * w;
            sum += w;
            for (k, x) in shares(s.n) {
                sides[k] = sides[k] + s.light * x;
            }
        }
        let p = p * (1. / sum);
        let wide = shards.iter().map(|s| ((s.p - p).dot(s.p - p) + s.wide) * weight(s.light)).sum::<f32>() / sum;
        let most = sides.iter().map(|s| weight(*s)).fold(0., f32::max);
        Self { p, sides, reach: (most / (PI * FAINT)).sqrt().min(14.), wide }
    }
    /// Where most of its light goes, up to 1 long. Zero for something that shines all around.
    fn front(&self) -> V {
        let s = self.sides.map(weight);
        let sum = s.iter().sum::<f32>().max(1e-12);
        V(s[0] - s[1], s[2] - s[3], s[4] - s[5]) * (1. / sum)
    }
    /// Move it out of the thing it is fixed to. None if it is hidden inside of something.
    fn free(mut self, t: &Tracer) -> Option<Self> {
        let front = self.front();
        let out = if front.len() > 0.2 { front.unit() } else { O };
        let place = [0.02, 0.05, 0.10, 0.16].into_iter().map(|k| self.p + out * k).find(|p| !t.dark(*p));
        self.p = place?;
        Some(self)
    }
    /// Light that arrives at `p` on a surface that faces `n`, if nothing is in the way. In the
    /// air (`n` is zero) it is the average over all sides. `blur` is the square of the distance
    /// to the next place that is asked for, so that nothing falls through in between.
    fn at(&self, p: V, n: V, blur: f32) -> V {
        let to = self.p - p;
        let far2 = to.dot(to);
        if far2 > self.reach * self.reach {
            return O;
        }
        let d = to * (1. / far2.sqrt().max(1e-3));
        let falls = if n == O { 0.25 } else { d.dot(n) };
        if falls <= 0. {
            return O;
        }
        let sent = shares(d * -1.).into_iter().fold(O, |sum, (k, x)| sum + self.sides[k] * x);
        // Eased to nothing at its reach, so that no edge shows.
        let ease = 1. - far2 / (self.reach * self.reach);
        sent * (falls * ease * FRAC_1_PI / (far2 + self.wide + blur))
    }
}

/// How brightly a surface shines: its colour in linear light, times what hall.frag and
/// prints.glsl make of it on average. None for everything that only takes light.
fn shines(kind: f32, c: [f32; 4], small: bool, lit: f32) -> Option<V> {
    let color = V(c[0].max(0.).powf(2.2), c[1].max(0.).powf(2.2), c[2].max(0.).powf(2.2));
    let light = match kind {
        // From 10 on it is the glass of a lamp of the level, which lights the room itself.
        skin::GLOW if c[3] > 9.5 => return None,
        // A button has a rim. A loose contact burns half of the time.
        skin::GLOW => color * (1.9 * TUBE * if small { 0.4 } else { 0.85 } * if c[3] > 1.5 { 0.5 } else { 1. }),
        // Two colours that swirl. Where it is pink it is also brightest.
        skin::PLASMA => (color * 0.15 + V(0.52, 0.09, 0.36)) * 2.,
        skin::SCREEN => color * (0.27 * FLAT),
        skin::WINDOW => color * (0.34 * FLAT),
        prints::PRINT if lit > 0.5 && lit < 9. => color * (0.20 * lit * FLAT),
        _ => return None,
    };
    (weight(light) > 1e-3).then_some(light)
}
/// How much of the light around `p` does the level take care of already? Signs that matter
/// have a lamp without a bulb next to them, and the glass of some lamps is built by hand.
fn missing(lamps: &[Lamp], p: V, wide: f32) -> f32 {
    let mut left = 1f32;
    for l in lamps.iter().filter(|l| l.flicker != level::SIGNAL) {
        let half = lamps::tube(l).unwrap_or(O);
        let along = (p - l.p).dot(half) / half.dot(half).max(1e-6);
        let far = (p - l.p - half * along.clamp(-1., 1.)).len();
        if l.form == Form::Glow || fixtures::unseen(l) {
            if far < 1.1 + wide {
                left = left.min(0.25);
            }
        } else if far < 0.45 {
            return 0.;
        }
    }
    left
}

/// Whatever shines in one chunk of the scenery, in pieces that are small enough to be points.
fn pieces(cell: &Cell, lamps: &[Lamp]) -> Vec<Shard> {
    let mut shards = Vec::new();
    for (at, n, kind, c, lit) in cell.batch.quads() {
        let (u, v) = (at[1] - at[0], at[3] - at[0]);
        let (long, tall) = (u.len(), v.len());
        let Some(light) = shines(kind, c, long.max(tall) < 0.3, lit) else { continue };
        // Large faces need no more points than one can tell apart.
        let step = if long.min(tall) > 1.2 { 0.6 } else { FINE };
        let (nu, nv) = ((long / step).ceil().max(1.), (tall / step).ceil().max(1.));
        let light = light * (long * tall / (nu * nv));
        let wide = ((long / nu).powi(2) + (tall / nv).powi(2)) / 12.;
        for i in 0..nu as i32 {
            for j in 0..nv as i32 {
                let p = at[0] + u * ((i as f32 + 0.5) / nu) + v * ((j as f32 + 0.5) / nv);
                shards.push(Shard { p, n, light: light * missing(lamps, p, 0.), wide });
            }
        }
    }
    shards
}

impl Gleams {
    /// Everything in the finished scenery that shines.
    pub fn new(b: &Builder, t: &Tracer, lamps: &[Lamp]) -> Self {
        let cells: Vec<&Cell> = b.cells.values().collect();
        let mut shards: Vec<Shard> = parallel(cells.len(), |i| {
            let near: Vec<Lamp> = lamps.iter().filter(|l| lamps::gap(l.p, cells[i].low, cells[i].high) < 2.).copied().collect();
            pieces(cells[i], &near)
        })
        .into_iter()
        .flatten()
        .collect();
        for d in &level().doors {
            door(d, &mut shards);
        }
        for s in &b.signs {
            sign(s, &mut shards, lamps);
        }
        Self::group(shards, t)
    }
    fn group(shards: Vec<Shard>, t: &Tracer) -> Self {
        type Cube = [i32; 3];
        let cube = |p: V, side: f32| [p.0, p.1, p.2].map(|x| (x / side).floor() as i32);
        let mut cubes: BTreeMap<Cube, BTreeMap<Cube, Vec<Shard>>> = BTreeMap::new();
        for s in shards.into_iter().filter(|s| weight(s.light) > 1e-7) {
            // A little in front: the two sides of a thin wall are different places.
            let at = s.p + s.n * 0.08;
            cubes.entry(cube(at, COARSE)).or_default().entry(cube(at, FINE)).or_default().push(s);
        }
        let mut all = Self::default();
        for cells in cubes.into_values() {
            let first = all.fine.len();
            let mut seen = Vec::new();
            for list in cells.into_values() {
                let start = all.fine.len();
                match Gleam::of(&list).free(t) {
                    Some(g) => all.fine.push(g),
                    // The middle is inside of something, because there are lights on both
                    // sides of it. Take them side by side.
                    None => for side in 0..6 {
                        let part: Vec<Shard> = list.iter().copied().filter(|s| main_side(s.n) == side).collect();
                        all.fine.extend((!part.is_empty()).then(|| Gleam::of(&part).free(t)).flatten());
                    },
                }
                if all.fine.len() > start {
                    seen.extend(list);
                }
            }
            // From far away they are one, in the place of the strongest: the middle between all of
            // them might be inside a wall.
            let Some(p) = all.fine[first..].iter().max_by(|a, b| a.reach.total_cmp(&b.reach)).map(|g| g.p) else { continue };
            let whole = Gleam { p, ..Gleam::of(&seen) };
            // Together they are seen from further away than alone.
            for g in &mut all.fine[first..] {
                g.reach = whole.reach;
            }
            all.coarse.push((whole, first..all.fine.len()));
        }
        all
    }
    /// Those that can reach into a box.
    pub fn near(&self, low: V, high: V) -> Vec<usize> {
        (0..self.coarse.len()).filter(|&i| lamps::gap(self.coarse[i].0.p, low, high) < self.coarse[i].0.reach).collect()
    }
    /// Light that arrives at `p` on a surface that faces `n` from all of `list`. See [`Gleam::at`].
    pub fn at(&self, t: &Tracer, list: &[usize], p: V, n: V, blur: f32) -> V {
        let one = |g: &Gleam| {
            let light = g.at(p, n, blur);
            if weight(light) > FAINT * 0.2 && t.reaches(p, g.p) { light } else { O }
        };
        list.iter().fold(O, |sum, &i| {
            let (whole, parts) = &self.coarse[i];
            let to = whole.p - p;
            sum + if to.dot(to) > FAR * FAR {
                one(whole)
            } else {
                self.fine[parts.clone()].iter().fold(O, |sum, g| sum + one(g))
            }
        })
    }
    /// The same for all places on one piece of the scenery. None stands for one that is hidden.
    pub fn on(&self, t: &Tracer, list: &[usize], patch: &Patch, places: impl Iterator<Item = Option<(V, V)>>) -> Vec<V> {
        let (low, high, front, blur) = match patch.shape {
            Shape::Flat { p, u, v, n, step } => {
                let c = [p, p + u, p + v, p + u + v];
                let pick = |f: fn(f32, f32) -> f32| c[1..].iter().fold(c[0], |a, b| V(f(a.0, b.0), f(a.1, b.1), f(a.2, b.2)));
                (pick(f32::min), pick(f32::max), Some((p, n)), step)
            }
            Shape::Line { a, b } => (V(a.0.min(b.0), a.1.min(b.1), a.2.min(b.2)), V(a.0.max(b.0), a.1.max(b.1), a.2.max(b.2)), None, 0.5),
        };
        let list: Vec<usize> = list
            .iter()
            .copied()
            .filter(|&i| {
                let g = &self.coarse[i].0;
                front.is_none_or(|(p, n)| (g.p - p).dot(n) > -COARSE) && lamps::gap(g.p, low, high) < g.reach
            })
            .collect();
        places.map(|at| at.map_or(O, |(p, n)| if list.is_empty() { O } else { self.at(t, &list, p, n, (blur * 0.35).powi(2)) })).collect()
    }
    pub fn len(&self) -> usize {
        self.fine.len()
    }
}
/// The side that a surface faces most.
fn main_side(n: V) -> usize {
    shares(n).into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(k, _)| k)
}
/// The light bar of a door, on both of its sides. It says how the lock was when the night
/// began: what lies on the floor in front of a door does not change with it.
fn door(d: &level::Door, shards: &mut Vec<Shard>) {
    let half = d.shut.h;
    let (along, out) = if half.0 > half.2 { (X, Z) } else { (Z, X) };
    let long = half.dot(along) * 4. * hall::BAR.0;
    let mid = d.shut.p + Y * (half.1 * (2. * hall::SLOT - 1.));
    let count = (long / FINE).ceil();
    let area = long / count * hall::BAR.1;
    // A pilot light, no lamp: it must not turn the whole door green.
    let light = lamps::linear(hall::lock_color(d.lock, false)) * (2.4 * 0.35 * TUBE * area);
    for i in 0..count as i32 {
        let p = mid + along * (long * ((i as f32 + 0.5) / count - 0.5));
        for side in [-1., 1.] {
            shards.push(Shard { p: p + out * (side * 0.05), n: out * side, light, wide: (long / count).powi(2) / 12. });
        }
    }
}
/// A neon sign, cut into squares.
fn sign(s: &neon::Hung, shards: &mut Vec<Shard>, lamps: &[Lamp]) {
    let Some((light, wide, tall)) = neon::average(s) else { return };
    let step = if wide > 6. { 1. } else { 0.4 };
    let (nu, nv) = ((wide / step).ceil().max(1.), (tall / step).ceil().max(1.));
    let out = V(-s.right.2, 0., s.right.0);
    let fault = if s.fault > 0. { 0.6 } else { 1. };
    let light = light * (wide * tall / (nu * nv) * FLAT * fault * missing(lamps, s.mid, wide * 0.5));
    for i in 0..nu as i32 {
        for j in 0..nv as i32 {
            let p = s.mid + s.right * (wide * ((i as f32 + 0.5) / nu - 0.5)) + Y * (tall * ((j as f32 + 0.5) / nv - 0.5));
            shards.push(Shard { p: p + out * s.gap, n: out, light, wide: ((wide / nu).powi(2) + (tall / nv).powi(2)) / 12. });
        }
    }
}

//! The buildings between the street and the headquarters: cooling stacks, hanging
//! decks, the terrace, and the sealed gates at the edge of the platform.
//!
//! The simulation knows them as plain boxes (`Kind::Stack`). Here each gets a
//! front, storey by storey: windows, louvres, shutters, pipes and big fans. What
//! goes where is decided by repeatable random numbers. Decorations stand out from
//! the box by a hand's width at most, and only the fans above head height more.
use super::fittings::{skin::*, Builder, Paint};
use super::*;
use crate::clutter::Rest;
use crate::outskirts::{self, Span};

/// Place of a rotor. hall.rs draws and turns the blades.
pub(super) struct Fan {
    pub p: V,
    /// Direction the air is blown in.
    pub out: V,
    pub r: f32,
    pub speed: f32,
}

const DARK_STEEL: Paint = Paint(PLATE, 0x262b31, 0.9);
const STEEL_FRAME: Paint = Paint(PLATE, 0x3a4149, 0.9);
const RUSTY: Paint = Paint(PLATE, 0x5a4030, 1.);
const BLACK: Paint = Paint(PLATE, 0x0b0d10, 1.);

fn chance(i: i32) -> f32 {
    ((i as f32 * 63.17).sin() * 7919.3).fract().abs()
}

/// One vertical side of a box, as a flat coordinate system.
#[derive(Clone, Copy)]
pub(super) struct Side {
    /// Foot of the wall at its left end, seen from outside.
    pub from: V,
    pub right: V,
    pub out: V,
    pub wide: f32,
}
impl Side {
    pub fn at(&self, u: f32, y: f32, d: f32) -> V {
        V(self.from.0, y, self.from.2) + self.right * u + self.out * d
    }
    /// A box between two points given as (along the wall, height, distance).
    pub fn slab(&self, b: &mut Builder, a: (f32, f32, f32), z: (f32, f32, f32), paint: Paint) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2));
        let high = V(p.0.max(q.0), p.1.max(q.1), p.2.max(q.2));
        b.slab(low, high, paint);
    }
}
fn sides(low: V, high: V) -> [Side; 4] {
    let mid = (low + high) * 0.5;
    let half = (high - low) * 0.5;
    [(Z, X), (Z * -1., X * -1.), (X, Z * -1.), (X * -1., Z)].map(|(out, right)| {
        let wide = half.dot(right.abs()) * 2.;
        let face = mid + out * half.dot(out.abs());
        Side { from: V(face.0, low.1, face.2) - right * (wide * 0.5), right, out, wide }
    })
}

/// Draw one box of the approach.
pub(super) fn build(b: &mut Builder, l: &Level, s: &Block) {
    // Everything stands on the street, however far down the box reaches.
    let low = V(s.p.0 - s.h.0, (s.p.1 - s.h.1).max(0.), s.p.2 - s.h.2);
    let high = s.p + s.h;
    let size = high - low;
    if high.1 <= 0. {
        // A foundation. Only the undercity knows it, as a wall.
    } else if s.h.1 > 8. {
        stack(b, l, low, high);
    } else if s.h.1 < 0.35 && s.h.0 > 0.8 {
        deck(b, l, low, high);
    } else if size.1 == 2.5 && size.0 == 2. {
        ironwork::blower(b, low, high);
    } else if size.0 == 2. && size.1 == 1. {
        // Cooling unit on a roof.
        b.slab(low, high, Paint(RIBBED, 0x4a5058, 0.9));
        for side in sides(low, high) {
            louvre(b, &side, side.wide * 0.5, low.1 + 0.5, side.wide * 0.7, 0.6);
        }
        b.slab(V(low.0 - 0.04, high.1 - 0.07, low.2 - 0.04), V(high.0 + 0.04, high.1, high.2 + 0.04), DARK_STEEL);
    } else {
        // Piers and walls of the terrace.
        b.slab(low, high, Paint(CONCRETE, 0x464c55, 1.));
        if size.0 > 5. {
            hazard(b, V(low.0 + 0.1, high.1 - 0.34, high.2 + 0.01), size.0 - 0.2, 0.24);
        }
    }
}

/// Yellow and black stripes, painted long ago. Faces south.
fn hazard(b: &mut Builder, from: V, long: f32, tall: f32) {
    let n = (long / 0.42) as i32;
    let step = long / n as f32;
    for i in 0..n {
        let paint = if i % 2 == 0 { Paint(PLATE, 0x8a6620, 1.) } else { Paint(PLATE, 0x15161a, 1.) };
        let p = from + X * (step * i as f32);
        b.slab(p, p + V(step, tall, 0.014), paint);
    }
}

// ---------------------------------------------------------------------------
// Cooling stacks
// ---------------------------------------------------------------------------

const STOREY: f32 = 4.;

fn stack(b: &mut Builder, l: &Level, low: V, high: V) {
    let west = low.0 + high.0 < -4.;
    let middle = (low.0 + high.0).abs() < 4.;
    let seed = (low.0 * 3. + low.2 * 7.) as i32;
    let neon = if middle { 0xc98a3a } else if west { 0xd12c68 } else { 0x2bb3ae };
    let storeys = (high.1 / STOREY).round() as i32;
    for j in 0..storeys {
        // The foot of the terrace is in midfront.rs.
        let (y0, y1) = ((j as f32 * STOREY).max(low.1), (j + 1) as f32 * STOREY);
        // Concrete at street level, then brick or sheet metal in turns.
        let skin = if j == 0 {
            Paint(CONCRETE, 0x434850, 1.)
        } else if (seed + j).rem_euclid(3) == 0 {
            Paint(RIBBED, 0x3a434b, 1.)
        } else {
            Paint(BRICK, 0x4d3c35, 1.)
        };
        b.slab(V(low.0, y0, low.2), V(high.0, y1, high.2), skin);
    }
    // The roof is walked on: flat, with a painted edge.
    b.slab(V(low.0, high.1 - 0.02, low.2), V(high.0, high.1 + 0.004, high.2), Paint(CONCRETE, 0x3d4249, 1.));
    for (k, side) in sides(low, high).iter().enumerate() {
        front(b, l, side, high.1, storeys, seed * 5 + k as i32 * 131, neon, k == 0, middle);
    }
    if high.2 < 0. {
        return;
    }
    // Name of the owner on the side that faces the street.
    let name = if west { "MIRAGE" } else { "KAIROS" };
    if let Some(shape) = super::neon::find(name) {
        let tall = 0.72;
        let wide = shape.wide / shape.tall * tall;
        b.neon(name, V(low.0 + 0.6 + wide * 0.5, high.1 - 0.9, high.2 + 0.13), X, tall, (neon, super::neon::partner(neon)));
    } else {
        b.letters(V(low.0 + 0.5, high.1 - 0.5, high.2 + 0.13), X, name, 0.05, neon);
    }
}

/// Has somebody put up a poster or sprayed something on this part of a wall, at
/// street level? Then nothing is mounted there: nobody paints on a roller door
/// that sticks out of the wall.
fn taken(l: &Level, w: &Side, u: f32, half: f32) -> bool {
    l.things.iter().any(|t| {
        let d = t.p - w.from;
        let near = d.dot(w.out).abs() < 0.1 && (0. ..4.).contains(&t.p.1);
        matches!(t.item.rest(), Rest::Hung(_)) && near && (d.dot(w.right) - u).abs() < half + t.item.size().0 * 0.5
    })
}

#[allow(clippy::too_many_arguments)]
fn front(b: &mut Builder, l: &Level, w: &Side, top: f32, storeys: i32, seed: i32, neon: u32, south: bool, middle: bool) {
    // Riveted columns at the corners and between the bays.
    let bays = if w.wide > 9. { 3 } else { 2 };
    let bay = w.wide / bays as f32;
    for i in 0..=bays {
        let u = (i as f32 * bay).clamp(0.2, w.wide - 0.2);
        // Between the corners they end where the wall does.
        let foot = if i == 0 || i == bays { 0. } else { w.from.1 };
        w.slab(b, (u - 0.2, foot, 0.), (u + 0.2, top - 0.06, 0.12), STEEL_FRAME);
    }
    for j in 0..storeys {
        let y = j as f32 * STOREY;
        // Floor beam with a cable duct below it.
        w.slab(b, (0., y + STOREY - 0.42, 0.), (w.wide, y + STOREY - 0.06, 0.15), if j % 2 == 0 { RUSTY } else { STEEL_FRAME });
        w.slab(b, (0.1, y + STOREY - 0.56, 0.), (w.wide - 0.1, y + STOREY - 0.47, 0.09), DARK_STEEL);
        for i in 0..bays {
            let r = |k: i32| chance(seed * 13 + j * 101 + i as i32 * 17 + k);
            let mid = (i as f32 + 0.5) * bay;
            let pick = r(0);
            if j == 0 {
                if w.from.1 > 0. || taken(l, w, mid, 1.2) {
                    // Bare concrete, for whoever has something to say.
                } else if pick < 0.45 {
                    shutter(b, w, mid, r(1));
                } else if pick < 0.7 {
                    louvre(b, w, mid, 1.9, bay - 1.1, 1.5);
                } else {
                    junction(b, w, mid, seed + i as i32);
                }
            } else if pick < if middle { 0.25 } else if south { 0.62 } else { 0.24 } {
                let p = w.at(mid, y + 1.86, 0.);
                housing(b, p, w.right, w.out, (bay * 0.5 - 0.3).min(1.36), 0.3, r(2) > 0.5);
            } else if pick < 0.86 {
                window(b, w, mid, y + 1.95, r(1), r(3));
            } else {
                louvre(b, w, mid, y + 1.9, bay - 1.2, 2.1);
            }
        }
    }
    // Drain pipes and conduits.
    for k in 0..3 {
        let u = 0.42 + chance(seed + 71 + k) * 0.24 + if k == 1 { w.wide - 1.1 } else { 0. };
        let r = [0.075, 0.09, 0.03][k as usize];
        b.rod(w.at(u, 0.05, r + 0.02), w.at(u, top - 0.6, r + 0.02), r, PLATE, [0x4c382d, 0x39424b, 0x20242a][k as usize]);
        for j in 0..storeys * 2 {
            let y = 0.9 + j as f32 * 2.;
            if y < top - 1. && k < 2 {
                w.slab(b, (u - 0.13, y, 0.), (u + 0.13, y + 0.05, r * 2. + 0.05), DARK_STEEL);
            }
        }
    }
    // Somebody once led tubes along the whole roof edge. Most have been stolen or have burnt
    // out, and what is left of them are the trays they sat in.
    let n = (w.wide / 1.4).round();
    for i in 0..n as i32 {
        let a = w.wide * i as f32 / n;
        let z = a + w.wide / n;
        let state = chance(seed * 3 + i * 7);
        if state < 0.22 {
            continue;
        }
        w.slab(b, (a + 0.03, top - 0.17, 0.15), (z - 0.03, top - 0.10, 0.17), DARK_STEEL);
        if state > 0.80 {
            tube_in_rail(b, w, (a + 0.05, z - 0.05), (top - 0.135, 0.17), Some(neon), if state > 0.95 { 2. + state } else { 1. });
        }
    }
}

/// The two colours of neon: the glass itself, almost white hot, and what is right behind it.
fn neon_colors(c: u32) -> (u32, u32) {
    let light = lamps::linear(c);
    let paint = |v: V| {
        let part = |x: f32| (x.clamp(0., 1.).powf(1. / 2.2) * 255.) as u32;
        part(v.0) << 16 | part(v.1) << 8 | part(v.2)
    };
    (paint(light * 2.4 + V(0.04, 0.04, 0.04)), paint(light * 0.17))
}
/// A glass tube that shines. `beat` is 1, or 2 and more for one with a loose contact.
fn glass_tube(b: &mut Builder, a: V, z: V, r: f32, tint: u32, beat: f32) {
    let way = z - a;
    let u = mesh::cross(way, if way.1.abs() > way.len() * 0.9 { X } else { Y }).unit();
    let v = mesh::cross(way, u).unit();
    b.round((a + z) * 0.5, way.abs() + V(r, r, r) * 2., GLOW, |batch| {
        batch.color(tint, beat);
        for i in 0..10 {
            let [m, n] = [i, i + 1].map(|k| {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 10.).sin_cos();
                u * c + v * s
            });
            for (p, n) in [(a + m * r, m), (a + n * r, n), (z + n * r, n), (z + m * r, m)] {
                mesh::emit(batch, p, n);
            }
        }
    });
}
/// One length of neon on a wall, from `a` to `z` along it, at a height and a distance from the
/// wall: the rail, the tube, its dark ends and two clips. Without a colour it has burnt out.
pub(super) fn tube_in_rail(b: &mut Builder, w: &Side, (a, z): (f32, f32), (y, d): (f32, f32), color: Option<u32>, beat: f32) {
    let rail = match color {
        Some(c) => Paint(GLOW, neon_colors(c).1, beat),
        None => DARK_STEEL,
    };
    w.slab(b, (a, y - 0.03, d), (z, y + 0.03, d + 0.008), rail);
    w.slab(b, (a, y + 0.03, d), (z, y + 0.036, d + 0.04), DARK_STEEL);
    let (low, high) = (w.at(a + 0.05, y, d + 0.026), w.at(z - 0.05, y, d + 0.026));
    match color {
        Some(c) => glass_tube(b, low, high, 0.0095, neon_colors(c).0, beat),
        None => b.rod(low, high, 0.0095, PLASTER, 0x3a3637),
    }
    for (p, s) in [(low, 1.), (high, -1.)] {
        b.rod(p - w.right * (0.035 * s), p + w.right * (0.02 * s), 0.0135, PLATE, 0x14161a);
    }
    for u in [a + (z - a) * 0.27, z - (z - a) * 0.27] {
        w.slab(b, (u - 0.008, y - 0.014, d), (u + 0.008, y + 0.014, d + 0.037), BLACK);
    }
}

/// Neon in the gap at both front corners of the tower, from the street to the roof. Seen from
/// afar it is one line, but tubes only come as long as a van is. So there are dark ends where
/// two of them meet, clips that hold them, a rail behind them that shines back a little, and
/// some that did not survive the rain.
pub(super) fn corner_tubes(b: &mut Builder) {
    const NEON: u32 = 0xa52456;
    const LONG: f32 = 2.05;
    let (hot, dim) = neon_colors(NEON);
    for (s, seed) in [(-1., 5), (1., 23)] {
        // The gap is as wide as the walls are thick: 15 centimetres.
        let at = |out: f32, y: f32, south: f32| V(s * (18. + out), y, -34. + south);
        let slab = |b: &mut Builder, (o0, y0, z0): (f32, f32, f32), (o1, y1, z1): (f32, f32, f32), paint: Paint| {
            let (p, q) = (at(o0, y0, z0), at(o1, y1, z1));
            b.slab(V(p.0.min(q.0), p.1, p.2), V(p.0.max(q.0), q.1, q.2), paint);
        };
        // What feeds them.
        slab(b, (0.002, 0.32, 0.002), (0.16, 0.62, 0.16), Paint(PLATE, 0x2b2f34, 1.));
        for i in 0..12 {
            let (low, high) = (0.64 + i as f32 * LONG, 0.60 + (i + 1) as f32 * LONG);
            let works = chance(seed * 7 + i) > 0.17;
            let rail = if works { Paint(GLOW, dim, 1.) } else { DARK_STEEL };
            slab(b, (0.002, low, 0.002), (0.012, high, 0.125), rail);
            slab(b, (0.012, low, 0.002), (0.125, high, 0.012), rail);
            let (foot, top) = (at(0.072, low + 0.06, 0.072), at(0.072, high - 0.06, 0.072));
            if works {
                glass_tube(b, foot, top, 0.017, hot, 1.);
                // The walls next to it get as much light as from a tube with its rail.
                let (p, q) = (at(0.02, low + 0.06, 0.02), at(0.12, high - 0.06, 0.12));
                b.solids_for_light.push(bake::Solid::new(V(p.0.min(q.0), p.1, p.2), V(p.0.max(q.0), q.1, q.2), Paint(GLOW, NEON, 1.)));
            } else {
                b.rod(foot, top, 0.017, PLASTER, 0x3d3437);
            }
            for y in [low + 0.035, high - 0.035] {
                b.rod(at(0.072, y - 0.035, 0.072), at(0.072, y + 0.035, 0.072), 0.022, PLATE, 0x14161a);
            }
            for y in [low + 0.45, high - 0.45] {
                slab(b, (0.012, y - 0.011, 0.012), (0.094, y + 0.011, 0.094), BLACK);
            }
        }
    }
}

/// A window with frame, sill and mullion, and sometimes a machine below it.
pub(super) fn window(b: &mut Builder, w: &Side, u: f32, y: f32, lit: f32, extra: f32) {
    let (hw, hh) = (0.95, 0.85);
    // The colour is that of the lamp inside. Dark rooms get none.
    let light = if lit < 0.42 { 0x000000 } else { [0xffb060, 0xffd9a0, 0x8fd0e8, 0xff6a80][(lit * 71.) as usize % 4] };
    w.slab(b, (u - hw, y - hh, 0.), (u + hw, y + hh, 0.03), Paint(WINDOW, light, 1.));
    for s in [-1., 1.] {
        w.slab(b, (u + s * hw - 0.06, y - hh, 0.), (u + s * hw + 0.06, y + hh, 0.11), DARK_STEEL);
        w.slab(b, (u - hw, y + s * hh - 0.05, 0.), (u + hw, y + s * hh + 0.05, 0.11), DARK_STEEL);
    }
    w.slab(b, (u - 0.03, y - hh, 0.), (u + 0.03, y + hh, 0.08), DARK_STEEL);
    w.slab(b, (u - hw - 0.1, y - hh - 0.1, 0.), (u + hw + 0.1, y - hh - 0.04, 0.16), Paint(CONCRETE, 0x4a4e54, 1.));
    if extra > 0.62 {
        // Air conditioner on brackets.
        let (a, z) = (u - 0.5, u + 0.45);
        w.slab(b, (a, y - hh - 0.78, 0.02), (z, y - hh - 0.16, 0.15), Paint(PLATE, 0x5f6468, 1.));
        w.slab(b, (a + 0.08, y - hh - 0.7, 0.15), (a + 0.62, y - hh - 0.24, 0.165), BLACK);
    } else if extra > 0.4 {
        // Bars.
        for i in -3..=3 {
            let q = u + i as f32 * 0.26;
            b.rod(w.at(q, y - hh, 0.13), w.at(q, y + hh, 0.13), 0.012, PLATE, 0x35302c);
        }
    }
}

/// Slanted slats in a frame.
pub(super) fn louvre(b: &mut Builder, w: &Side, u: f32, y: f32, wide: f32, tall: f32) {
    let (a, z) = (u - wide * 0.5, u + wide * 0.5);
    let (low, high) = (y - tall * 0.5, y + tall * 0.5);
    w.slab(b, (a, low, 0.), (z, high, 0.012), BLACK);
    for (p, q) in [((a, low), (z, low + 0.06)), ((a, high - 0.06), (z, high)), ((a, low), (a + 0.06, high)), ((z - 0.06, low), (z, high))] {
        w.slab(b, (p.0, p.1, 0.), (q.0, q.1, 0.1), STEEL_FRAME);
    }
    let n = (tall / 0.17) as i32;
    let mid = w.at(u, y, 0.05);
    let size = w.right.abs() * wide + Y * tall + w.out.abs() * 0.1;
    let (right, out) = (w.right, w.out);
    let from = w.at(a + 0.06, low, 0.);
    b.round(mid, size, PLATE, |batch| {
        batch.color(0x474d53, 1.);
        let slope = out * 0.07 - Y * 0.1;
        let normal = (out * 0.8 + Y * 0.6).unit();
        for i in 0..n {
            let p = from + Y * (0.14 + i as f32 * (tall - 0.1) / n as f32) + out * 0.015;
            batch.normal(normal.0, normal.1, normal.2);
            batch.quad(p + slope, right * (wide - 0.12), slope * -1.);
        }
    });
}

/// Roller door with a painted bottom edge and a lamp above.
pub(super) fn shutter(b: &mut Builder, w: &Side, u: f32, state: f32) {
    let (hw, top) = (1.12, 2.7);
    let tint = [0x4d3a30, 0x30434a, 0x44443a, 0x3b3f46][(state * 3.99) as usize];
    w.slab(b, (u - hw, 0.02, 0.), (u + hw, top, 0.05), Paint(RIBBED, tint, 1.));
    w.slab(b, (u - hw, 0.02, 0.05), (u + hw, 0.16, 0.08), Paint(PLATE, 0x7a5a1e, 1.));
    for s in [-1., 1.] {
        w.slab(b, (u + s * (hw + 0.05) - 0.06, 0., 0.), (u + s * (hw + 0.05) + 0.06, top + 0.1, 0.13), DARK_STEEL);
    }
    w.slab(b, (u - hw - 0.1, top, 0.), (u + hw + 0.1, top + 0.3, 0.15), DARK_STEEL);
    let lamp = if state > 0.5 { Paint(GLOW, 0xc0541e, 1.) } else { Paint(PLASTER, 0x3a3d42, 0.6) };
    w.slab(b, (u - 0.2, top + 0.09, 0.15), (u + 0.2, top + 0.15, 0.175), lamp);
}

/// Fuse boxes, meters and a bundle of pipes at street level.
pub(super) fn junction(b: &mut Builder, w: &Side, u: f32, seed: i32) {
    for k in 0..5 {
        let q = u - 0.8 + k as f32 * 0.17;
        b.rod(w.at(q, 0.05, 0.08), w.at(q, 3.3, 0.08), 0.055, PLATE, [0x5a4030, 0x3a444c, 0x3c4a40][(k as usize + seed as usize) % 3]);
    }
    w.slab(b, (u + 0.2, 1.1, 0.), (u + 0.95, 2.1, 0.14), Paint(PLATE, 0x4b5158, 1.));
    w.slab(b, (u + 0.26, 1.16, 0.14), (u + 0.89, 2.04, 0.155), Paint(PLATE, 0x5b6168, 1.));
    w.slab(b, (u + 0.74, 1.5, 0.155), (u + 0.8, 1.56, 0.165), Paint(GLOW, 0x2fae5a, 1.));
    b.letters(w.at(u + 0.3, 1.95, 0.158), w.right, "DANGER", 0.008, 0x8a6620);
}

// ---------------------------------------------------------------------------
// Fans
// ---------------------------------------------------------------------------

/// A square casing with a round duct, `deep` metres from front to back. `p` is
/// the middle of its back. The blades turn halfway inside.
pub(super) fn housing(b: &mut Builder, p: V, right: V, out: V, r: f32, deep: f32, hot: bool) {
    const N: i32 = 40;
    let half = r + 0.16;
    let size = (right.abs() + Y) * (half * 2.) + out.abs() * deep;
    let mid = p + out * (deep * 0.5);
    // Closer and closer to the square, then out to its edge.
    let square = |a: f32| {
        let (s, c) = a.sin_cos();
        let k = half / s.abs().max(c.abs());
        (c * k, s * k)
    };
    b.round(mid, size, PLATE, |batch| {
        let at = |x: f32, y: f32, d: f32| p + right * x + Y * y + out * d;
        for i in 0..N {
            let (a, z) = ((i as f32) / N as f32 * std::f32::consts::TAU, (i + 1) as f32 / N as f32 * std::f32::consts::TAU);
            let (sa, ca) = a.sin_cos();
            let (sz, cz) = z.sin_cos();
            // Front plate with a round hole.
            let (qa, qz) = (square(a), square(z));
            batch.color(0x474c52, 1.);
            batch.normal(out.0, out.1, out.2);
            for v in [at(ca * r, sa * r, deep), at(qa.0, qa.1, deep), at(qz.0, qz.1, deep), at(cz * r, sz * r, deep)] {
                batch.vertex(v);
            }
            // A lip around the hole.
            batch.color(0x6a5a3c, 1.);
            for v in [at(ca * r, sa * r, deep + 0.012), at(ca * (r + 0.05), sa * (r + 0.05), deep + 0.012),
                at(cz * (r + 0.05), sz * (r + 0.05), deep + 0.012), at(cz * r, sz * r, deep + 0.012)] {
                batch.vertex(v);
            }
            // Inside of the duct, darker towards the back.
            for (angle, d, tint) in [(a, deep, 0x33373c), (z, deep, 0x33373c), (z, 0.01, 0x15171a), (a, 0.01, 0x15171a)] {
                let (s, c) = angle.sin_cos();
                let n = right * -c - Y * s;
                batch.color(tint, 1.);
                batch.normal(n.0, n.1, n.2);
                batch.vertex(at(c * r, s * r, d));
            }
        }
        // Outer walls of the casing.
        batch.color(0x3a3f45, 1.);
        for (n, along) in [(right, Y), (right * -1., Y), (Y, right), (Y * -1., right)] {
            batch.normal(n.0, n.1, n.2);
            batch.quad(p + n * half - along * half, along * (half * 2.), out * deep);
        }
        // The motor on three struts, behind the blades.
        tube(batch, p + out * 0.02, p + out * (deep * 0.36), r * 0.24, r * 0.2, 0x2b2f34, 18);
        for k in 0..3 {
            let t = k as f32 * 2.0944 + 0.5236;
            let d = right * t.cos() + Y * t.sin();
            tube(batch, p + out * 0.06 + d * (r * 0.15), p + out * 0.06 + d * r, 0.035, 0.05, 0x30353b, 6);
        }
        // Guard: hoops and spokes of flat wire in front.
        let front = p + out * (deep + 0.03);
        for k in 1..=5 {
            district::ring(batch, front, right, Y, r * (0.2 * k as f32) + 0.012, 0.018, 0x5c5248, 40);
        }
        batch.normal(out.0, out.1, out.2);
        batch.color(0x5c5248, 1.);
        for k in 0..8 {
            let t = k as f32 * std::f32::consts::FRAC_PI_4;
            let d = right * t.cos() + Y * t.sin();
            let side = right * -t.sin() + Y * t.cos();
            batch.quad(front + d * (r * 0.2) - side * 0.009, d * (r * 0.84), side * 0.018);
        }
        // Bolts in the corners.
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let q = at(x * (half - 0.09), y * (half - 0.09), deep);
            tube(batch, q, q + out * 0.025, 0.03, 0.026, 0x7a6a4c, 6);
        }
    });
    // Behind the blades: soot, and in some the glow of whatever is being cooled.
    let back = if hot { Paint(GLOW, 0x7a3214, 1.) } else { Paint(PLATE, 0x08090b, 1.) };
    b.round(p + out * 0.1, size, back.0, |batch| {
        batch.normal(out.0, out.1, out.2);
        // Hottest around the motor, black towards the edge.
        for ring in 0..3 {
            let edge = |k: i32| (r - 0.002) * k as f32 / 3.;
            let shade = |k: i32| {
                let f = [1., 0.72, 0.4, 0.1][k as usize];
                let part = |shift: u32| ((((back.1 >> shift) & 255) as f32 * f) as u32) << shift;
                part(16) | part(8) | part(0)
            };
            for i in 0..N / 2 {
                let q = |i: i32, k: i32| {
                    let (s, c) = (i as f32 / (N / 2) as f32 * std::f32::consts::TAU).sin_cos();
                    p + (right * c + Y * s) * edge(k) + out * 0.012
                };
                for (i, k) in [(i, ring), (i, ring + 1), (i + 1, ring + 1), (i + 1, ring)] {
                    batch.color(shade(k), back.2);
                    batch.vertex(q(i, k));
                }
            }
        }
    });
    let speed = (1.6 + 2.6 * chance((p.0 * 17. + p.1 * 5. + p.2 * 3.) as i32)) * if p.0 < 0. { -1. } else { 1. };
    b.fans.push(Fan { p: p + out * (deep * 0.62), out, r: r * 0.95, speed });
}

/// Rotor with radius 1, facing +Z: seven twisted blades on a hub.
pub(super) fn rotor(b: &mut Batch) {
    b.tex(PLATE, 1., 0.);
    const BLADES: i32 = 7;
    const RINGS: i32 = 7;
    for k in 0..BLADES {
        let turn = k as f32 / BLADES as f32 * std::f32::consts::TAU;
        // A point on the blade: `s` from hub to tip, `t` from leading to trailing
        // edge. Steep at the hub, flat and swept back at the tip.
        let at = |s: f32, t: f32| {
            let r = 0.17 + 0.80 * s;
            let chord = 0.20 + 0.34 * (s * std::f32::consts::PI * 0.62).sin();
            let pitch = 1.02 - 0.62 * s;
            let x = (t - 0.5) * chord;
            let camber = (1. - (2. * t - 1.).powi(2)) * 0.035;
            let a = turn - 0.42 * s * s + x * pitch.cos() / r;
            V(a.cos() * r, a.sin() * r, x * pitch.sin() * 0.62 + camber)
        };
        for i in 0..RINGS {
            for j in 0..3 {
                let (s0, s1) = (i as f32 / RINGS as f32, (i + 1) as f32 / RINGS as f32);
                let (t0, t1) = (j as f32 / 3., (j + 1) as f32 / 3.);
                let q = [at(s0, t0), at(s1, t0), at(s1, t1), at(s0, t1)];
                let (u, v) = (q[1] - q[0], q[3] - q[0]);
                let n = V(u.1 * v.2 - u.2 * v.1, u.2 * v.0 - u.0 * v.2, u.0 * v.1 - u.1 * v.0).unit();
                // Bare metal where the edge cuts the air, a painted tip.
                let c = if i == RINGS - 1 { 0x7a5230 } else if j == 0 { 0x777b80 } else { 0x4a4f55 };
                b.color(c, 0.9);
                b.normal(n.0, n.1, n.2);
                for p in q {
                    b.vertex(p);
                }
            }
        }
    }
    tube(b, Z * -0.12, Z * 0.10, 0.2, 0.2, 0x3a3f45, 20);
    tube(b, Z * 0.10, Z * 0.19, 0.19, 0.05, 0x4b5057, 20);
}

// ---------------------------------------------------------------------------
// Hanging decks
// ---------------------------------------------------------------------------

/// A steel deck on girders, held by cables from the stacks around it.
fn deck(b: &mut Builder, l: &Level, low: V, high: V) {
    let size = high - low;
    let mid = (low + high) * 0.5;
    b.slab(V(low.0, high.1 - 0.08, low.2), high, Paint(TREAD, 0x474e56, 1.));
    // Edge beams.
    for z in [low.2, high.2 - 0.12] {
        b.slab(V(low.0, low.1, z), V(high.0, high.1 - 0.08, z + 0.12), RUSTY);
    }
    for x in [low.0, high.0 - 0.12] {
        b.slab(V(x, low.1, low.2), V(x + 0.12, high.1 - 0.08, high.2), STEEL_FRAME);
    }
    underside(b, low, high);
    if size.0 > 3.5 {
        hazard(b, V(low.0 + 0.04, low.1 + 0.04, high.2 + 0.002), size.0 - 0.08, 0.22);
        // Work lamps below both ends.
        for s in [-1., 1.] {
            let p = V(mid.0 + s * (size.0 * 0.5 - 0.5), low.1, high.2 - 0.35);
            b.brick(p - Y * 0.03, V(0.34, 0.06, 0.2), DARK_STEEL);
            b.brick(p - Y * 0.07, V(0.26, 0.025, 0.13), Paint(GLOW, 0xb87830, 1.));
        }
    }
    // Stays run from each corner to the nearest stack that is tall enough.
    for (x, z) in [(low.0, low.2), (high.0, low.2), (low.0, high.2), (high.0, high.2)] {
        let from = V(x, high.1 - 0.05, z);
        let goal = high.1 + 2.6;
        let hold = l
            .w
            .iter()
            // Walls of the works count as well, if there is wall at that height.
            .filter(|w| matches!(w.kind, Kind::Stack | Kind::Brick | Kind::Panel | Kind::Concrete | Kind::Steel))
            .filter(|w| w.h.0.min(w.h.2) > 0.1 && w.p.1 - w.h.1 < goal - 0.3 && w.top() > goal + 0.5 && w.p.2 > -24.)
            .map(|w| {
                let (a, c) = (w.p - w.h, w.p + w.h);
                V(x.clamp(a.0, c.0), goal, z.clamp(a.2, c.2))
            })
            .min_by(|p, q| (*p - from).len().total_cmp(&(*q - from).len()));
        let Some(to) = hold.filter(|to| (*to - from).flat().len() > 0.3 && (*to - from).len() < 11.) else {
            continue;
        };
        b.rod(from, to, 0.028, PLATE, 0x33383e);
        let knot = from + (to - from).unit() * 0.35;
        b.rod(from, knot, 0.05, PLATE, 0x5c4a30);
        b.brick(to, V(0.3, 0.3, 0.3), DARK_STEEL);
    }
}

/// What one sees of a deck from the street: iron sheets between girders, and all the
/// pipes and cables that somebody led across because the deck was there anyway.
fn underside(b: &mut Builder, low: V, high: V) {
    let size = high - low;
    let seed = (low.0 * 5. + low.1 * 3. + low.2) as i32;
    // Girders across, with a flange below.
    let n = (size.0 / 1.25).round().max(2.) as i32;
    let bay = size.0 / n as f32;
    for i in 0..n {
        let x = low.0 + bay * i as f32;
        if i > 0 {
            b.slab(V(x - 0.02, low.1 + 0.05, low.2 + 0.12), V(x + 0.02, high.1 - 0.08, high.2 - 0.12), RUSTY);
            b.slab(V(x - 0.09, low.1 + 0.02, low.2 + 0.12), V(x + 0.09, low.1 + 0.05, high.2 - 0.12), RUSTY);
        }
        // Sheets of different age. Here and there one is missing.
        let r = chance(seed + i * 7);
        if r > 0.12 {
            let tint = [0x3b342e, 0x33383a, 0x47382c, 0x2f3230][(r * 37.) as usize % 4];
            let deep = 0.14 + 0.05 * chance(seed + i * 11);
            b.slab(V(x + 0.03, high.1 - deep - 0.02, low.2 + 0.12), V(x + bay - 0.03, high.1 - deep, high.2 - 0.12), Paint(RIBBED, tint, 1.1));
        }
    }
    let was = std::mem::replace(&mut b.fine, true);
    // Along the deck: a drain, a warm pipe and a bundle of cables, on hangers.
    let z = low.2 + size.2 * (0.3 + 0.2 * chance(seed + 3));
    for (d, r, tint) in [(0., 0.055, 0x4c382d), (0.17, 0.035, 0x39424b), (0.29, 0.02, 0x15181c), (0.335, 0.016, 0x3a1f1c), (0.375, 0.02, 0x1b2a30)] {
        b.rod(V(low.0 + 0.12, low.1 - 0.02, z + d), V(high.0 - 0.12, low.1 - 0.02, z + d), r, PLATE, tint);
    }
    for i in 0..n {
        let x = low.0 + bay * (i as f32 + 0.5);
        b.slab(V(x - 0.015, low.1 - 0.09, z - 0.07), V(x + 0.015, low.1 - 0.075, z + 0.41), DARK_STEEL);
        for d in [-0.07, 0.41] {
            b.slab(V(x - 0.015, low.1 - 0.09, z + d - 0.01), V(x + 0.015, high.1 - 0.12, z + d + 0.01), DARK_STEEL);
        }
    }
    // Cables that nobody has pulled tight, from one side to the other below the edge.
    for k in 0..3 {
        let a = V(low.0 + size.0 * chance(seed + 21 + k), low.1 + 0.06, high.2 - 0.16);
        let c = V(low.0 + size.0 * chance(seed + 31 + k), low.1 + 0.06, high.2 - 0.2);
        tenement::cable(b, a, c, 0.14 + 0.2 * chance(seed + 41 + k), 0.011);
    }
    b.fine = was;
}

// ---------------------------------------------------------------------------
// Gates
// ---------------------------------------------------------------------------

/// The closed end of a bridge, seen from the street or on the outer wall of the
/// headquarters.
pub(super) fn gates(b: &mut Builder) {
    for (i, s) in outskirts::spans().iter().enumerate().filter(|(_, s)| !s.open) {
        gate(b, s, i);
    }
}
fn gate(b: &mut Builder, s: &Span, index: usize) {
    let out = s.along() * -1.;
    let right = V(out.2, 0., -out.0);
    let half = s.wide * 0.5;
    let y = s.a.1;
    let w = Side { from: s.a - right * half, right, out, wide: s.wide };
    if !s.gate {
        // Collar where the bridge meets the wall of the headquarters. The wall is
        // 15 cm thicker than the line its position is given by.
        let w = Side { from: w.from + s.along() * 0.62, ..w };
        for (a, z) in [((-0.3, y - 0.5), (0., y + s.tall + 0.3)), ((s.wide, y - 0.5), (s.wide + 0.3, y + s.tall + 0.3)), ((-0.3, y + s.tall), (s.wide + 0.3, y + s.tall + 0.35)), ((-0.3, y - 0.8), (s.wide + 0.3, y - 0.5))] {
            w.slab(b, (a.0, a.1, 0.), (z.0, z.1, 0.6), Paint(PLATE, 0x353b43, 1.));
        }
        return;
    }
    let text = ["TRANSIT CLOSED", "SECTOR SEALED", "NO CROSSING", "TRANSIT CLOSED"][index % 4];
    let turn = out.0.atan2(out.2).to_degrees();
    ironwork::seal(&mut carpenter::Bench::new(b, w.at(half, y, 0.), turn), (s.wide, s.tall), text, 17 + index as i32 * 40);
}

// ---------------------------------------------------------------------------
// Side walls of the headquarters
// ---------------------------------------------------------------------------

/// Pilasters, ledges, pipes and vents on the two long walls that face the alley
/// and the market. Windows, gondola and scaffolding keep their place.
pub(super) fn flanks(b: &mut Builder, l: &Level) {
    const TOP: f32 = 24.6;
    for (east, w) in [
        (false, Side { from: V(-18.15, 0., -70.), right: Z, out: X * -1., wide: 36. }),
        (true, Side { from: V(18.15, 0., -34.), right: Z * -1., out: X, wide: 36. }),
    ] {
        // Position along the wall of something at a given z.
        let u = |z: f32| if east { -34. - z } else { z + 70. };
        for z in [-69.7, -62.4, -55.2, -48.8, -44.9, -36.9, -34.3] {
            w.slab(b, (u(z) - 0.28, 0., 0.), (u(z) + 0.28, TOP, 0.2), Paint(CONCRETE, 0x3c4249, 1.));
        }
        for i in 1..=5 {
            // Ledge at every floor, with a gutter that has seen no brush.
            let y = i as f32 * 5. - 0.42;
            w.slab(b, (0., y, 0.), (36., y + 0.36, 0.24), Paint(PLATE, 0x2f353c, 1.));
        }
        // Risers next to the pilasters.
        for (z, r, tint) in [(-54.7, 0.09, 0x54402f), (-49.3, 0.07, 0x3a434b), (-62.9, 0.13, 0x3a434b), (-45.4, 0.06, 0x54402f), (-37.4, 0.07, 0x3f463f)] {
            b.rod(w.at(u(z), 0.05, r + 0.03), w.at(u(z), TOP - 0.3, r + 0.03), r, PLATE, tint);
            for i in 0..12 {
                let y = 1. + i as f32 * 2.;
                w.slab(b, (u(z) - r - 0.05, y, 0.), (u(z) + r + 0.05, y + 0.06, r * 2. + 0.06), DARK_STEEL);
            }
        }
        for i in 0..5 {
            let y = i as f32 * 5.;
            let k = i * 7 + east as i32 * 40;
            // Stairwell side: vents and small barred windows in turns.
            if i == 0 && taken(l, &w, u(-66.), 1.2) {
                // Painted over.
            } else if (i + east as i32) % 2 == 0 {
                louvre(b, &w, u(-66.), y + 2.6, 2.4, 1.7);
            } else {
                window(b, &w, u(-66.), y + 2.7, chance(k), 0.5);
            }
            // The bridges leave between the windows of one storey on each side.
            let bridge = if east { i == 4 } else { i == 2 };
            if !bridge {
                let z = if east { -58.6 } else { -46.9 };
                if i == 0 && taken(l, &w, u(z), 1.2) {
                    // Painted over.
                } else if i == 0 {
                    shutter(b, &w, u(z), chance(k + 1));
                } else if chance(k + 2) > 0.5 {
                    louvre(b, &w, u(z), y + 2.5, 1.5, 2.2);
                } else {
                    window(b, &w, u(z), y + 2.6, chance(k + 3), chance(k + 4));
                }
            }
            if i > 0 {
                // Cooling units below the big windows.
                for (n, z) in [-53.6, -51.2, -41., -39.2].into_iter().enumerate() {
                    if chance(k * 3 + n as i32) > 0.45 {
                        w.slab(b, (u(z) - 0.5, y + 0.06, 0.02), (u(z) + 0.5, y + 0.72, 0.17), Paint(PLATE, 0x565c61, 1.));
                        w.slab(b, (u(z) - 0.4, y + 0.14, 0.17), (u(z) + 0.18, y + 0.64, 0.18), BLACK);
                    }
                }
            }
        }
        // The initials of the company, tall enough to read from the station.
        let z = -35.6;
        if neon::find("VNS").is_some() {
            b.neon("VNS", w.at(u(z), 18.9, 0.05), w.right, 4.6, (0x4fa9a4, 0x4fa9a4));
            continue;
        }
        for (i, c) in ["V", "N", "S"].into_iter().enumerate() {
            let left = u(z) - 0.42;
            b.letters(w.at(left, 21.5 - i as f32 * 1.9, 0.05), w.right, c, 0.17, 0x4fa9a4);
        }
    }
}

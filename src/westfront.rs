//! The west side of the approach in detail. What is solid is in westside.rs.
use super::fittings::{skin::*, Builder, Paint};
use super::stacks::{self, Side};
use super::tenement::{bulbs, cable};
use super::*;
use crate::level::westside::{self, BACK, BACK_WEST, CUT, DECK_UP, HALL, HALLWAY, LANE, LEAN, LEAN_X, ROOF, WORKS};

const DARK: Paint = Paint(PLATE, 0x24292e, 1.);
const FRAME: Paint = Paint(PLATE, 0x33413f, 1.);
const RUST: Paint = Paint(PLATE, 0x5e4030, 1.);
const RED: Paint = Paint(PLATE, 0x6a2a22, 1.);
const STONE: Paint = Paint(CONCRETE, 0x3f4346, 1.);
const BLACK: Paint = Paint(PLATE, 0x0c0e10, 1.);
const CHALK: Paint = Paint(PLASTER, 0x64645a, 1.);
const YELLOW: Paint = Paint(PLATE, 0x8a6620, 1.);

/// Repeatable random number from 0 to 1.
fn chance(i: i32) -> f32 {
    ((i as f32 * 47.93).sin() * 6833.7).fract().abs()
}

/// How a wall, floor or ceiling of the works is finished. `p` is a point just in front
/// of it, and `shade` is 1 deep indoors.
pub(super) fn finish(kind: Kind, n: V, p: V, shade: f32) -> Paint {
    let indoors = shade > 0.5;
    let high = p.1 > DECK_UP;
    match kind {
        // Roofing felt: nobody lays bricks to be walked on.
        Kind::Brick | Kind::Steel if n.1 > 0.5 && !indoors => Paint(CONCRETE, 0x33373a, 1.),
        // Render over the brick upstairs, in the colour of old teeth. The offices on the
        // roof and the walls to the alley were never worth it.
        Kind::Brick if !indoors && high && p.1 < ROOF && p.2 > LANE.0 => Paint(PLASTER, 0x4b4a42, 1.05),
        Kind::Brick if indoors => Paint(PLASTER, 0x5f6050, 1.05),
        Kind::Brick => Paint(BRICK, 0x5a4238, 1.),
        Kind::Tile if n.1.abs() < 0.5 => Paint(TILES, 0x7c8a80, 0.8),
        Kind::Tile => Paint(MOSAIC, 0x666a60, 0.9),
        // Corrugated iron in the hallway between the rooms, which is half outdoors.
        // The waves of the sheets are drawn by `corrugated`.
        Kind::Panel if high && n.1.abs() < 0.5 && p.2 > HALLWAY.0 && p.2 < HALLWAY.1 => Paint(PLATE, 0x453a30, 1.1),
        Kind::Panel => Paint(PLASTER, 0x5f5a48, 1.05),
        Kind::Steel => Paint(RIBBED, 0x3d4847, 1.),
        Kind::Grid => Paint(TREAD, 0x43474a, 1.),
        Kind::Wood => Paint(WOOD, 0x4f3a2a, 1.),
        _ => Paint(CONCRETE, 0x464a4d, 1.),
    }
}
/// A railing of scaffolding pipe that has been painted over too often.
pub(super) fn rail(b: &mut Builder, low: V, high: V) {
    let along = if high.0 - low.0 > high.2 - low.2 { X } else { Z };
    let mid = (low + high) * 0.5;
    let long = (high - low).dot(along);
    let start = mid - along * (long * 0.5);
    let base = V(start.0, low.1, start.2);
    let h = high.1 - low.1;
    for (y, r) in [(h - 0.03, 0.028), (h * 0.52, 0.018)] {
        b.rod(base + Y * y, base + Y * y + along * long, r, PLATE, 0x6a4a34);
    }
    let n = (long / 1.6).ceil() as i32;
    for i in 0..=n {
        let p = base + along * (long * i as f32 / n as f32);
        b.rod(p, p + Y * h, 0.024, PLATE, 0x5a4232);
    }
}

/// One side of a wall. Places on it are (x or z of the map, height, distance in front).
#[derive(Clone, Copy)]
pub(super) struct Wall {
    out: V,
    face: f32,
}
pub(super) type At = (f32, f32, f32);
pub(super) type Range = (f32, f32);
impl Wall {
    pub(super) fn at(&self, s: f32, y: f32, d: f32) -> V {
        if self.out.0 != 0. { V(self.face + d * self.out.0, y, s) } else { V(s, y, self.face + d * self.out.2) }
    }
    /// Reading direction for whoever stands in front of it.
    pub(super) fn right(&self) -> V {
        V(self.out.2, 0., -self.out.0)
    }
    /// 1 if the coordinates of the map grow to the right, -1 if to the left.
    pub(super) fn sign(&self) -> f32 {
        let r = self.right();
        r.0 + r.2
    }
    pub(super) fn slab(&self, b: &mut Builder, a: At, z: At, paint: Paint) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2));
        let high = V(p.0.max(q.0), p.1.max(q.1), p.2.max(q.2));
        b.slab(low, high, paint);
    }
    pub(super) fn rod(&self, b: &mut Builder, a: At, z: At, r: f32, tint: u32) {
        b.rod(self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2), r, PLATE, tint);
    }
    /// The same wall for the drawings in stacks.rs, and the place `s` on it.
    pub(super) fn side(&self, s: f32) -> (Side, f32) {
        (Side { from: self.at(0., 0., 0.), right: self.right(), out: self.out, wide: 0. }, s * self.sign())
    }
    pub(super) fn text(&self, b: &mut Builder, mid: f32, y: f32, d: f32, s: &str, size: f32, color: u32) {
        let half = (s.len() as f32 * 6. - 1.) * size * 0.5;
        b.letters(self.at(mid, y, d) - self.right() * half, self.right(), s, size, color);
    }
}
pub(super) const fn wall(out: V, face: f32) -> Wall {
    Wall { out, face }
}
pub(super) const EAST: V = V(1., 0., 0.);
pub(super) const WEST: V = V(-1., 0., 0.);
pub(super) const SOUTH: V = V(0., 0., 1.);
pub(super) const NORTH: V = V(0., 0., -1.);

/// A flat sheet with two sides, for whatever hangs at an angle.
fn sheet(b: &mut Builder, p: V, u: V, v: V, skin: f32, tint: u32) {
    let n = cross(u, v).unit();
    let size = u.abs() + v.abs() + V(0.02, 0.02, 0.02);
    b.round(p + (u + v) * 0.5, size, skin, |batch| {
        batch.color(tint, 1.);
        batch.normal(n.0, n.1, n.2);
        batch.quad(p, u, v);
        batch.normal(-n.0, -n.1, -n.2);
        batch.quad(p - n * 0.012, v, u);
    });
}

// ---------------------------------------------------------------------------
// Doors and windows
// ---------------------------------------------------------------------------

/// Steel around an opening that is really open. The wall is `deep` metres thick.
pub(super) fn portal(b: &mut Builder, w: Wall, (a, z): Range, (low, high): Range, deep: f32, paint: Paint) {
    let d = 0.035;
    for (p, q) in [(a - 0.09, a + 0.025), (z - 0.025, z + 0.09)] {
        w.slab(b, (p, low, -deep - d), (q, high + 0.09, d), paint);
    }
    w.slab(b, (a, high - 0.02, -deep - d), (z, high + 0.09, d), paint);
    // The threshold has been trodden into a hollow.
    w.slab(b, (a, low, -deep - 0.02), (z, low + 0.028, 0.02), Paint(TREAD, 0x50504c, 0.8));
}
/// The leaf of an open door, folded back flat against the wall. `dir` says to which side.
fn leaf(b: &mut Builder, w: Wall, hinge: f32, dir: f32, wide: f32, (low, high): Range, tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    let far = hinge + dir * wide;
    let paint = Paint(PLATE, tint, 1.);
    w.slab(b, (hinge, low + 0.03, 0.04), (far, high, 0.085), paint);
    // Two pressed panels, a kick plate, and a pane of wired glass.
    let (p, q) = (hinge + dir * 0.14, far - dir * 0.14);
    w.slab(b, (p, low + 0.42, 0.085), (q, low + 1.02, 0.097), paint);
    w.slab(b, (hinge + dir * 0.04, low + 0.06, 0.085), (far - dir * 0.04, low + 0.3, 0.095), Paint(PLATE, 0x5d6062, 0.7));
    w.slab(b, (p, low + 1.35, 0.085), (q, low + 1.95, 0.1), FRAME);
    w.slab(b, (p + dir * 0.05, low + 1.4, 0.1), (q - dir * 0.05, low + 1.9, 0.103), Paint(WINDOW, 0, 1.));
    // A lever that many hands have polished.
    let h = far - dir * 0.09;
    w.slab(b, (h - 0.03, low + 1.03, 0.085), (h + 0.03, low + 1.23, 0.095), Paint(PLATE, 0x6c6a62, 0.7));
    w.rod(b, (h, low + 1.15, 0.09), (h, low + 1.15, 0.14), 0.011, 0x8a8a80);
    w.rod(b, (h, low + 1.15, 0.135), (h - dir * 0.13, low + 1.15, 0.135), 0.011, 0x8a8a80);
    for y in [0.3, 1.2, 2.] {
        w.rod(b, (hinge, low + y, 0.05), (hinge, low + y + 0.12, 0.05), 0.02, 0x3a3c3c);
    }
    b.fine = was;
}
/// A door that nobody is going to open. `mode`: 0 dark, 1 somebody is home, 2 sealed.
pub(super) fn shut(b: &mut Builder, w: Wall, mid: f32, low: f32, number: &str, tint: u32, mode: i32) {
    let was = std::mem::replace(&mut b.fine, true);
    let (hw, high) = (0.5, low + 2.12);
    w.slab(b, (mid - hw, low, 0.), (mid + hw, high, 0.022), Paint(PLATE, tint, 1.));
    for (p, q) in [(-hw - 0.1, -hw), (hw, hw + 0.1)] {
        w.slab(b, (mid + p, low, 0.), (mid + q, high + 0.1, 0.075), FRAME);
    }
    w.slab(b, (mid - hw, high, 0.), (mid + hw, high + 0.1, 0.075), FRAME);
    w.slab(b, (mid - hw - 0.1, low, 0.), (mid + hw + 0.1, low + 0.03, 0.12), Paint(TREAD, 0x4a4a48, 0.9));
    let k = w.sign();
    for (y, z) in [(0.2, 0.92), (1.12, 1.9)] {
        w.slab(b, (mid - 0.36, low + y, 0.022), (mid + 0.36, low + z, 0.034), Paint(PLATE, tint, 1.));
    }
    w.slab(b, (mid + k * 0.37 - 0.035, low + 0.94, 0.022), (mid + k * 0.37 + 0.035, low + 1.2, 0.04), Paint(PLATE, 0x6c6a62, 0.7));
    w.rod(b, (mid + k * 0.37, low + 1.1, 0.03), (mid + k * 0.37, low + 1.1, 0.085), 0.012, 0x8d8b80);
    w.rod(b, (mid + k * 0.37, low + 1.1, 0.08), (mid + k * 0.23, low + 1.1, 0.08), 0.012, 0x8d8b80);
    // Spyhole, bell and number.
    w.rod(b, (mid, low + 1.55, 0.03), (mid, low + 1.55, 0.045), 0.013, 0x9a9888);
    let bell = mid + k * (hw + 0.24);
    w.slab(b, (bell - 0.045, low + 1.2, 0.), (bell + 0.045, low + 1.36, 0.025), DARK);
    let light = if mode == 1 { 0xe0903a } else { 0x3a1a14 };
    w.slab(b, (bell - 0.012, low + 1.25, 0.025), (bell + 0.012, low + 1.275, 0.03), Paint(GLOW, light, 1.));
    if !number.is_empty() {
        w.slab(b, (mid - 0.13, low + 1.68, 0.034), (mid + 0.13, low + 1.84, 0.042), CHALK);
        painted(b, w, mid, low + 1.81, 0.045, number, 0.013, 0x14140f);
    }
    match mode {
        1 => w.slab(b, (mid - 0.47, low + 0.032, 0.022), (mid + 0.47, low + 0.045, 0.027), Paint(GLOW, 0xe09a48, 1.)),
        2 => {
            // Tape across it, once yellow.
            for (y, z) in [(0.7, 1.5), (1.5, 0.8)] {
                w.rod(b, (mid - 0.58, low + y, 0.08), (mid + 0.58, low + z, 0.08), 0.014, 0x8a6a20);
            }
        }
        _ => {}
    }
    b.fine = was;
}
/// Frame, sill and lintel for a window that is really there.
fn pane(b: &mut Builder, w: Wall, (a, z): Range, (low, high): Range, deep: f32) {
    for (p, q) in [(a - 0.05, a + 0.02), (z - 0.02, z + 0.05)] {
        w.slab(b, (p, low - 0.05, -deep - 0.02), (q, high + 0.05, 0.02), FRAME);
    }
    w.slab(b, (a, high - 0.02, -deep - 0.02), (z, high + 0.05, 0.02), FRAME);
    w.slab(b, (a, low - 0.05, -deep - 0.02), (z, low + 0.012, 0.02), FRAME);
    w.slab(b, (a - 0.12, low - 0.13, 0.), (z + 0.12, low - 0.05, 0.11), STONE);
    w.slab(b, (a - 0.12, high + 0.05, 0.), (z + 0.12, high + 0.24, 0.045), STONE);
}
/// Factory window: many small panes, some of them broken and boarded up. `light` is
/// the lamp behind it, 0 for none.
pub(super) fn panes(b: &mut Builder, w: Wall, (a, z): Range, (low, high): Range, light: u32, seed: i32) {
    w.slab(b, (a, low, 0.), (z, high, 0.02), Paint(WINDOW, light, 1.));
    let columns = ((z - a) / 0.46).round().max(1.) as i32;
    let rows = ((high - low) / 0.52).round().max(1.) as i32;
    let (dx, dy) = ((z - a) / columns as f32, (high - low) / rows as f32);
    for i in 0..=columns {
        let s = a + dx * i as f32;
        let r = if i == 0 || i == columns { 0.045 } else { 0.014 };
        w.slab(b, (s - r, low, 0.), (s + r, high, if r > 0.02 { 0.08 } else { 0.045 }), FRAME);
    }
    for j in 0..=rows {
        let y = low + dy * j as f32;
        let r = if j == 0 || j == rows { 0.045 } else { 0.014 };
        w.slab(b, (a, y - r, 0.), (z, y + r, if r > 0.02 { 0.08 } else { 0.045 }), FRAME);
    }
    for i in 0..columns * rows {
        let state = chance(seed * 31 + i);
        if state < 0.16 {
            let (s, y) = (a + dx * (i % columns) as f32, low + dy * (i / columns) as f32);
            let paint = [Paint(WOOD, 0x4a3a2a, 1.), Paint(PLATE, 0x3c3f3e, 1.), BLACK][(state * 18.) as usize % 3];
            w.slab(b, (s + 0.015, y + 0.015, 0.02), (s + dx - 0.015, y + dy - 0.015, 0.032), paint);
        }
    }
    w.slab(b, (a - 0.1, low - 0.13, 0.), (z + 0.1, low - 0.045, 0.13), STONE);
    w.slab(b, (a - 0.1, high + 0.045, 0.), (z + 0.1, high + 0.22, 0.05), STONE);
}
/// Corrugated iron as a real wave, for walls that people walk along at arm's length: a
/// photograph of ribs falls apart when it is seen from the side. `gaps` stay flat.
fn corrugated(b: &mut Builder, w: Wall, (a, z): Range, (low, high): Range, gaps: &[Range], tint: u32) {
    const PITCH: f32 = 0.17;
    const DEEP: f32 = 0.016;
    const STEPS: i32 = 6;
    let was = std::mem::replace(&mut b.fine, true);
    let along = V(w.out.2.abs(), 0., w.out.0.abs());
    let wave = |s: f32| (s / PITCH * std::f32::consts::TAU).sin_cos();
    // Sheets of six ribs, one row above the other. Every sheet is a little different.
    let wide = PITCH * 6.;
    let count = ((z - a) / wide).ceil() as i32;
    let middle = low + (high - low) * 0.52;
    for i in 0..count {
        for (row, (from, to)) in [(low, middle + 0.07), (middle, high)].into_iter().enumerate() {
            let (p, q) = (a + wide * i as f32, (a + wide * (i + 1) as f32).min(z));
            let r = chance(i * 5 + row as i32 * 3 + (w.face * 7.) as i32);
            let shade = |c: u32| ((c as f32) * (0.78 + 0.34 * r)) as u32;
            let tint = shade(tint >> 16) << 16 | shade(tint >> 8 & 255) << 8 | shade(tint & 255);
            // The upper row lies on top of the lower one.
            let lift = 0.004 + 0.005 * row as f32;
            let mid = w.at((p + q) * 0.5, (from + to) * 0.5, 0.02);
            b.round(mid, along * (q - p) + Y * (to - from) + w.out.abs() * 0.04, PLATE, |batch| {
                batch.color(tint, 1.05);
                let n = ((q - p) / PITCH * STEPS as f32).round() as i32;
                for k in 0..n {
                    let (s, t) = (p + (q - p) * k as f32 / n as f32, p + (q - p) * (k + 1) as f32 / n as f32);
                    if gaps.iter().any(|g| t > g.0 && s < g.1) {
                        continue;
                    }
                    // Left and right as seen from the front, so that the sheet looks outwards.
                    let (s, t) = if w.sign() > 0. { (s, t) } else { (t, s) };
                    for (u, y) in [(s, from), (t, from), (t, to), (s, to)] {
                        let (sin, cos) = wave(u);
                        let slope = cos * DEEP * std::f32::consts::TAU / PITCH;
                        let m = (w.out - along * slope).unit();
                        batch.normal(m.0, m.1, m.2);
                        batch.vertex(w.at(u, y, lift + DEEP * (1. + sin)));
                    }
                }
            });
            // Nails with their washers, on the crests.
            for k in 0..3 {
                let s = p + PITCH * (0.25 + 2. * k as f32);
                if s < q && !gaps.iter().any(|g| s > g.0 - 0.02 && s < g.1 + 0.02) {
                    let y = if row == 0 { from + 0.16 } else { from + 0.035 };
                    let d = lift + DEEP * 2.;
                    w.rod(b, (s, y, d - 0.004), (s, y, d + 0.004), 0.012, 0x3a302a);
                }
            }
        }
    }
    b.fine = was;
}
/// Corrugated iron on brackets above a door. The rain has eaten its edge.
fn awning(b: &mut Builder, w: Wall, (a, z): Range, y: f32, deep: f32, tint: u32) {
    let (s, t) = if w.sign() > 0. { (a, z) } else { (z, a) };
    let along = w.right() * (t - s).abs();
    let slope = w.out * deep - Y * (deep * 0.32);
    sheet(b, w.at(s, y, 0.02) + slope, along, slope * -1., RIBBED, tint);
    let lip = w.at(s, y, 0.02) + slope;
    b.rod(lip, lip + along, 0.02, PLATE, 0x4a3628);
    for q in [a + 0.15, z - 0.15] {
        let edge = w.at(q, y, 0.02) + slope * 0.9;
        b.rod(w.at(q, y - 0.55, 0.02), edge - Y * 0.02, 0.016, PLATE, 0x3a3430);
        b.rod(w.at(q, y - 0.03, 0.02), edge - Y * 0.02, 0.016, PLATE, 0x3a3430);
    }
}

// ---------------------------------------------------------------------------
// What hangs on walls
// ---------------------------------------------------------------------------

pub(super) fn downpipe(b: &mut Builder, w: Wall, s: f32, low: f32, high: f32) {
    w.rod(b, (s, low + 0.16, 0.085), (s, high, 0.085), 0.055, 0x4a3a30);
    w.rod(b, (s, low + 0.17, 0.085), (s, low + 0.06, 0.22), 0.055, 0x4a3a30);
    let n = ((high - low) / 1.7).ceil() as i32;
    for i in 0..n {
        let y = low + 0.5 + i as f32 * 1.7;
        if y < high {
            w.slab(b, (s - 0.09, y, 0.), (s + 0.09, y + 0.04, 0.15), DARK);
        }
    }
}
/// Steel column on the wall, with bolts.
pub(super) fn pier(b: &mut Builder, w: Wall, s: f32, low: f32, high: f32) {
    w.slab(b, (s - 0.13, low, 0.), (s + 0.13, high, 0.1), RUST);
    w.slab(b, (s - 0.2, low, 0.), (s + 0.2, low + 0.22, 0.13), DARK);
}
/// Boxes with dials that count what a building uses, and the pipes into them.
pub(super) fn meters(b: &mut Builder, w: Wall, mid: f32, low: f32, n: i32) {
    let was = std::mem::replace(&mut b.fine, true);
    for i in 0..n {
        let s = mid + (i as f32 - (n - 1) as f32 * 0.5) * 0.34;
        let y = low + 1.2 + chance(i * 7 + (mid * 10.) as i32) * 0.12;
        w.slab(b, (s - 0.13, y, 0.), (s + 0.13, y + 0.36, 0.13), Paint(PLATE, 0x4e5450, 1.));
        w.rod(b, (s, y + 0.22, 0.12), (s, y + 0.22, 0.145), 0.075, 0x9a9a88);
        w.slab(b, (s - 0.05, y + 0.05, 0.13), (s + 0.05, y + 0.1, 0.135), Paint(LEDS, 0x7fd0a0, 1.));
        w.rod(b, (s, low + 0.05, 0.06), (s, y, 0.06), 0.02, 0x5e4a38);
        w.rod(b, (s, y + 0.36, 0.06), (s, low + 2.4, 0.06), 0.014, 0x20242a);
    }
    b.fine = was;
}
/// Outdoor half of an air conditioner on two brackets, with a line of rust below.
fn aircon(b: &mut Builder, w: Wall, s: f32, y: f32) {
    let was = std::mem::replace(&mut b.fine, true);
    w.slab(b, (s - 0.42, y, 0.06), (s + 0.42, y + 0.58, 0.36), Paint(PLATE, 0x67695f, 1.));
    w.slab(b, (s - 0.36, y + 0.05, 0.36), (s + 0.2, y + 0.53, 0.368), BLACK);
    let mid = w.at(s - 0.08, y + 0.29, 0.376);
    let (right, size) = (w.right(), w.right().abs() * 0.5 + Y * 0.5 + w.out.abs() * 0.02);
    b.round(mid, size, PLATE, |batch| {
        for r in [0.08, 0.15, 0.22] {
            district::ring(batch, mid, right, Y, r, 0.014, 0x55574f, 24);
        }
    });
    for q in [-0.34, 0.34] {
        w.slab(b, (s + q - 0.02, y - 0.05, 0.), (s + q + 0.02, y, 0.4), DARK);
        w.rod(b, (s + q, y - 0.32, 0.01), (s + q, y - 0.04, 0.33), 0.012, 0x3a3430);
    }
    w.rod(b, (s + 0.36, y + 0.1, 0.05), (s + 0.36, y - 0.7, 0.03), 0.012, 0x7a7a70);
    b.fine = was;
}
/// A wheel to open and close something heavy. `out` is its axle.
fn wheel(b: &mut Builder, p: V, out: V, r: f32, tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    let u = if out.1.abs() > 0.5 { X } else { Y };
    let v = cross(out, u).unit();
    b.rod(p - out * 0.14, p + out * 0.02, 0.016, PLATE, 0x6a6a64);
    const N: usize = 14;
    let at = |i: usize| {
        let (s, c) = (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
        p + (u * c + v * s) * r
    };
    b.round(p, u.abs() * (r * 2.) + v.abs() * (r * 2.) + out.abs() * 0.05, PLATE, |batch| {
        for i in 0..N {
            tube(batch, at(i), at(i + 1), 0.014, 0.014, tint, 6);
        }
        for i in 0..3 {
            let d = at(i * N / 3) - p;
            tube(batch, p, p + d, 0.01, 0.01, tint, 5);
        }
        tube(batch, p - out * 0.02, p + out * 0.03, 0.035, 0.03, tint, 8);
    });
    b.fine = was;
}
/// A dial with a white face and a needle.
pub(super) fn gauge(b: &mut Builder, p: V, out: V, r: f32) {
    let was = std::mem::replace(&mut b.fine, true);
    b.rod(p - out * 0.05, p, r, PLATE, 0x6a5a34);
    b.rod(p, p + out * 0.008, r * 0.86, PLASTER, 0xa8a898);
    let right = V(out.2, 0., -out.0);
    b.rod(p + out * 0.014 - right * (r * 0.2), p + out * 0.014 + right * (r * 0.5) + Y * (r * 0.45), 0.004, PLATE, 0x8a1a10);
    b.fine = was;
}
/// Yellow and black, for edges that forklifts have already found.
pub(super) fn hazard(b: &mut Builder, w: Wall, s: f32, half: f32, (low, high): Range, d: f32) {
    let n = ((high - low) / 0.22).round() as i32;
    let step = (high - low) / n as f32;
    for i in 0..n {
        let y = low + step * i as f32;
        w.slab(b, (s - half, y, 0.), (s + half, y + step, d), if i % 2 == 0 { YELLOW } else { BLACK });
    }
}
/// Letters in paint instead of light, for whatever was written on with a stencil.
pub(super) fn painted(b: &mut Builder, w: Wall, mid: f32, y: f32, d: f32, s: &str, size: f32, tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    let (right, out) = (w.right(), w.out);
    let wide = (s.len() as f32 * 6. - 1.) * size;
    let from = w.at(mid, y, d) - right * (wide * 0.5);
    let middle = w.at(mid, y - size * 3.5, d);
    b.round(middle, right.abs() * wide + Y * (size * 7.) + out.abs() * 0.02, PLATE, |batch| {
        batch.color(tint, 1.);
        batch.normal(out.0, out.1, out.2);
        glyphs(O, s, size, -size, |q, u, v| {
            // Upwards, so that the front looks away from the wall.
            batch.quad(from + right * q.0 + Y * (q.1 + v.1), right * u.0, v * -1.)
        });
    });
    b.fine = was;
}
/// The arm that holds a street lamp away from its wall.
pub(super) fn arm(b: &mut Builder, w: Wall, s: f32, y: f32, d: f32) {
    let was = std::mem::replace(&mut b.fine, true);
    w.slab(b, (s - 0.06, y + 0.02, 0.), (s + 0.06, y + 0.3, 0.03), DARK);
    w.rod(b, (s, y + 0.2, 0.02), (s, y + 0.2, d), 0.018, 0x2b2f33);
    w.rod(b, (s, y + 0.2, d), (s, y + 0.1, d), 0.022, 0x2b2f33);
    b.fine = was;
}
/// A curtain that has been pushed aside, from `s` on. Its folds are tight at the rod and
/// loose at the hem.
fn curtain(b: &mut Builder, w: Wall, s: f32, wide: f32, (low, high): Range, tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    const FOLDS: i32 = 6;
    const STEPS: i32 = FOLDS * 6;
    let at = |u: f32, v: f32| {
        let turn = u * FOLDS as f32 * std::f32::consts::TAU + (u * 5.).sin() * 0.8;
        let deep = 0.018 + 0.022 * v + 0.008 * (u * 11.).sin() * v;
        // Held together a little below the middle.
        let slim = 1. - 0.22 * (v * std::f32::consts::PI).sin();
        w.at(s + wide * u * slim, high - (high - low) * v, 0.1 + deep * turn.sin())
    };
    let mid = w.at(s + wide * 0.5, (low + high) * 0.5, 0.1);
    b.round(mid, w.right().abs() * wide.abs() + Y * (high - low) + w.out.abs() * 0.1, LEATHER, |batch| {
        batch.color(tint, 1.4);
        for k in 0..STEPS {
            for j in 0..5 {
                let (u, t) = (k as f32 / STEPS as f32, (k + 1) as f32 / STEPS as f32);
                let (v, y) = (j as f32 / 5., (j + 1) as f32 / 5.);
                let c = [(u, v), (u, y), (t, y), (t, v)];
                let face = cross(at(u, y) - at(u, v), at(t, v) - at(u, v)).unit();
                for (side, order) in [(1., [0, 1, 2, 3]), (-1., [3, 2, 1, 0])] {
                    for q in order {
                        let (u, v) = c[q];
                        let m = cross(Y * -1., at(u + 0.004, v) - at(u - 0.004, v)).unit();
                        let m = if m.dot(face) < 0. { m * -side } else { m * side };
                        batch.normal(m.0, m.1, m.2);
                        batch.vertex(at(u, v) + m * 0.003);
                    }
                }
            }
        }
    });
    b.fine = was;
}
/// Sheets and overalls on a line from `a` to `z`.
fn laundry(b: &mut Builder, a: V, z: V, seed: i32) {
    let was = std::mem::replace(&mut b.fine, true);
    cable(b, a, z, 0.12, 0.006);
    let (along, long) = ((z - a).unit(), (z - a).len());
    let n = V(along.2, 0., -along.0);
    let mut s = 0.35;
    let mut i = 0;
    while s < long - 0.9 {
        let r = |k: i32| chance(seed * 53 + i * 11 + k);
        let (wide, tall) = (0.45 + r(0) * 0.5, 0.6 + r(1) * 0.6);
        let tint = [0x77746a, 0x34424e, 0x5e4a2e, 0x4c5450, 0x5a3430, 0x6a6c68][(r(2) * 5.99) as usize];
        let sag = 0.48 * (s / long) * (1. - s / long);
        let top = a + along * s - Y * (sag + 0.01);
        let at = |u: f32, v: f32| {
            let wave = (u * 13. + i as f32 * 2.).sin() * (0.01 + 0.045 * v);
            top + along * (wide * u) - Y * (tall * v + (u * 6. + i as f32).sin() * 0.03 * v) + n * wave
        };
        b.round(top + along * (wide * 0.5) - Y * (tall * 0.5), along.abs() * wide + Y * tall + n.abs() * 0.2, CARPET, |batch| {
            batch.color(tint, 1.);
            const FOLDS: i32 = 12;
            for k in 0..FOLDS {
                for j in 0..2 {
                    let (u, w) = (k as f32 / FOLDS as f32, (k + 1) as f32 / FOLDS as f32);
                    let (v, y) = (j as f32 / 2., (j + 1) as f32 / 2.);
                    let c = [(u, v), (u, y), (w, y), (w, v)];
                    for (side, order) in [(1., [0, 1, 2, 3]), (-1., [3, 2, 1, 0])] {
                        for q in order {
                            let (u, v) = c[q];
                            let across = at(u + 0.02, v) - at(u - 0.02, v);
                            let m = cross(across, Y).unit() * side;
                            batch.normal(m.0, m.1, m.2);
                            batch.vertex(at(u, v) + m * 0.005);
                        }
                    }
                }
            }
        });
        s += wide + 0.12 + r(3) * 0.4;
        i += 1;
    }
    b.fine = was;
}
/// Pipes side by side along a wall, with clamps, joints and here and there a valve.
pub(super) fn pipes(b: &mut Builder, w: Wall, (a, z): Range, y: f32, n: i32, valve: Option<f32>) {
    for i in 0..n {
        let r = [0.075, 0.05, 0.095, 0.04][i as usize % 4];
        let h = y - i as f32 * 0.24;
        let tint = [0x4a3a30, 0x36484a, 0x5a4a38, 0x6a2e24][i as usize % 4];
        w.rod(b, (a, h, 0.16), (z, h, 0.16), r, tint);
        let mut s = a + 0.8 + chance(i * 3 + (a * 7.) as i32);
        while s < z - 0.3 {
            w.rod(b, (s, h, 0.16), (s + 0.07, h, 0.16), r + 0.022, 0x33302c);
            s += 1.7;
        }
    }
    let mut s = a + 0.4;
    while s < z {
        w.slab(b, (s, y - (n - 1) as f32 * 0.24 - 0.16, 0.), (s + 0.05, y + 0.14, 0.05), DARK);
        for i in 0..n {
            let h = y - i as f32 * 0.24;
            w.slab(b, (s, h - 0.02, 0.05), (s + 0.05, h + 0.02, 0.27), DARK);
        }
        s += 2.1;
    }
    if let Some(s) = valve {
        w.rod(b, (s - 0.12, y, 0.16), (s + 0.12, y, 0.16), 0.12, 0x3a4644);
        wheel(b, w.at(s, y, 0.42), w.out, 0.15, 0x7a2018);
    }
}

// ---------------------------------------------------------------------------
// The works from outside
// ---------------------------------------------------------------------------

pub(super) fn build(b: &mut Builder, _l: &Level) {
    // What can be seen from far away.
    openings(b);
    street_front(b);
    gallery(b);
    alley_front(b);
    ends(b);
    towers(b);
    terrace(b);
    // The rest only has to be drawn from nearby.
    b.fine = true;
    hallway(b);
    lane(b);
    pump_hall(b);
    control_room(b);
    canteen(b);
    wash_room(b);
    dock(b);
    b.fine = false;
}

/// Frames for everything that people walk, climb and look through.
fn openings(b: &mut Builder) {
    let [w, e, _, s] = WORKS;
    let up = DECK_UP;
    // --- Street level ---
    portal(b, wall(EAST, e), (11.4, 13.2), (0., 2.5), 0.3, RED);
    portal(b, wall(WEST, w), (11.85, 13.55), (0., 2.5), 0.3, FRAME);
    portal(b, wall(EAST, -15.3), (11.6, 13.4), (0., 2.5), 0.2, FRAME);
    portal(b, wall(SOUTH, HALL.1), (-8.5, -7.1), (0., 2.5), 0.3, FRAME);
    portal(b, wall(NORTH, HALL.0), (-16.2, -14.6), (0., 2.5), 0.3, FRAME);
    portal(b, wall(EAST, e), (3.9, 6.9), (0., 3.), 0.3, RUST);
    portal(b, wall(WEST, w), (4.1, 7.1), (0., 3.), 0.3, RUST);
    portal(b, wall(WEST, w), (-14.2, -10.6), (0., 2.8), 0.3, RUST);
    pane(b, wall(SOUTH, s), (-12., -10.2), (1., 2.4), 0.3);
    pane(b, wall(EAST, e), (0.7, 2.3), (1.5, 2.7), 0.3);
    pane(b, wall(WEST, w), (0.6, 2.2), (1.5, 2.7), 0.3);
    pane(b, wall(WEST, w), (2.3, 4.1), (4.6, 6.6), 0.3);
    pane(b, wall(WEST, w), (5., 6.8), (4.6, 6.6), 0.3);
    // --- One storey up ---
    portal(b, wall(SOUTH, HALL.1), (-15.55, -14.05), (up, up + 2.5), 0.3, FRAME);
    portal(b, wall(NORTH, HALL.0), (-20.3, -19.), (up, up + 2.5), 0.3, FRAME);
    portal(b, wall(EAST, BACK), (-0.65, 0.85), (up, up + 2.5), 0.3, FRAME);
    portal(b, wall(WEST, -13.6), (-0.4, 1.), (up, up + 2.4), 0.2, FRAME);
    portal(b, wall(EAST, BACK), (-5.7, -4.3), (up, up + 2.35), 0.3, FRAME);
    portal(b, wall(SOUTH, HALLWAY.0), (-11.6, -10.2), (up, up + 2.35), 0.3, FRAME);
    pane(b, wall(SOUTH, HALL.1), (-11.9, -9.3), (4.9, 6.5), 0.3);
    pane(b, wall(NORTH, HALL.0), (-12., -10.), (5., 6.4), 0.3);
    for (a, z, low, high) in [(1.45, 2.55, 5., 6.4), (3.9, 6.5, 5., 6.6), (7.3, 8.9, 5., 5.75), (-6.75, -5.95, 5., 6.3), (-13.8, -12.4, 4.9, 6.3)] {
        pane(b, wall(EAST, BACK), (a, z), (low, high), 0.3);
    }
    pane(b, wall(SOUTH, 3.), (-12.9, -9.5), (4.9, 6.4), 0.2);
    pane(b, wall(SOUTH, LANE.0), (-12.2, -10.6), (4.95, 6.3), 0.3);
    // Leaves of the open doors, folded back out of the way.
    leaf(b, wall(EAST, e), 11.4, -1., 0.9, (0., 2.46), 0x5a2c24);
    leaf(b, wall(WEST, w), 13.55, 1., 0.85, (0., 2.46), 0x3a4a46);
    leaf(b, wall(NORTH, HALL.0), -14.6, 1., 0.8, (0., 2.46), 0x3a4a46);
    leaf(b, wall(SOUTH, HALL.1), -14.05, 1., 0.75, (up, up + 2.46), 0x4a4434);
    leaf(b, wall(EAST, BACK), 0.85, 1., 0.55, (up, up + 2.46), 0x3a4a46);
    leaf(b, wall(NORTH, HALL.0), -19., 1., 0.7, (up, up + 2.46), 0x3a4a46);
}

/// The front to the street, as high as the gallery.
fn street_front(b: &mut Builder) {
    let [_, e, _, s] = WORKS;
    let w = wall(EAST, e);
    // Plinth, interrupted by the ways in.
    for (a, z) in [(CUT.1, LANE.0), (LANE.1, 3.8), (7., 11.3), (13.3, s)] {
        w.slab(b, (a, 0., 0.), (z, 0.55, 0.06), STONE);
        w.slab(b, (a, 0.55, 0.), (z, 0.6, 0.03), DARK);
    }
    // The edge of the gallery: a rusted beam, with cables below it.
    for (a, z) in [(LEAN, LANE.0), (LANE.1, s)] {
        w.slab(b, (a, 3.64, 0.), (z, 3.99, 0.09), RUST);
        w.slab(b, (a, 3.94, 0.), (z, 4.01, 0.14), DARK);
        w.slab(b, (a, 3.66, 0.), (z, 3.7, 0.14), DARK);
        w.rod(b, (a, 3.55, 0.05), (z, 3.55, 0.05), 0.022, 0x15181c);
        w.rod(b, (a, 3.49, 0.04), (z, 3.49, 0.04), 0.014, 0x2a2018);
    }
    for z in [CUT.1 + 0.16, LANE.0 - 0.16, LANE.1 + 0.16, 3.45, 9.96, 13.75, s - 0.16] {
        pier(b, w, z, 0., 3.64);
    }
    for z in [10.35, 0.35, -8.05] {
        downpipe(b, w, z, 0., 3.64);
    }

    // --- Canteen: red door below an awning, and a band of windows that never dry ---
    awning(b, w, (10.7, 13.62), 3.2, 1.05, 0x5a3428);
    panes(b, w, (13.98, 16.6), (2.1, 3.1), 0xffb060, 3);
    b.neon("RAMEN", w.at(10.05, 2.1, 0.22), w.right(), 1.5, (0xff5a3a, 0xffb050));
    b.neon("OPEN", w.at(12.3, 2.72, 0.32), w.right(), 0.24, (0xffa040, 0xff4a30));
    // --- Pump hall: a sliding gate, pushed open for good ---
    let rail = 3.14;
    w.slab(b, (3.6, rail, 0.), (9.8, rail + 0.09, 0.16), DARK);
    gate(b, w, (7.02, 9.75), rail - 0.02);
    for z in [3.86, 6.94] {
        hazard(b, w, z, 0.05, (0.03, 1.5), 0.05);
    }
    w.text(b, 5., 3.54, 0.1, "PUMP HALL", 0.03, 0xff6a3a);
    bars(b, w, (0.7, 2.3), (1.5, 2.7));
    meters(b, w, 3.0, 0., 1);
    // --- Between the lane and the way to the dock: closed for good ---
    let (side, u) = w.side(-6.05);
    stacks::shutter(b, &side, u, 0.1);
    shut(b, w, -4.75, 0.05, "31", 0x3c4438, 2);
    meters(b, w, -7.7, 0., 2);
    // Corners that forklifts know.
    for z in [LANE.0 - 0.08, LANE.1 + 0.08, CUT.0 - 0.02, CUT.1 + 0.08] {
        hazard(b, w, z, 0.09, (0.02, 1.32), 0.012);
    }
    w.slab(b, (CUT.0, 2.8, 0.), (CUT.1, 2.9, 0.05), DARK);
    w.text(b, (CUT.0 + CUT.1) * 0.5, 3.3, 0.06, "DOCK 07", 0.032, 0xe0a040);
    // Arms for the lamps, see westside::light.
    for (z, y) in [(12.3, 3.), (6.45, 3.4), (-9.75, 3.2)] {
        arm(b, w, z, y, 0.3);
    }
}
/// Iron bars in front of a window at street level.
pub(super) fn bars(b: &mut Builder, w: Wall, (a, z): Range, (low, high): Range) {
    let was = std::mem::replace(&mut b.fine, true);
    let n = ((z - a) / 0.24).round() as i32;
    for i in 0..=n {
        let s = a + (z - a) * i as f32 / n as f32;
        w.rod(b, (s, low - 0.06, 0.09), (s, high + 0.06, 0.09), 0.011, 0x33302c);
    }
    for y in [low + 0.2, high - 0.2] {
        w.slab(b, (a - 0.04, y, 0.08), (z + 0.04, y + 0.03, 0.1), DARK);
    }
    b.fine = was;
}
/// A sliding gate on rollers, as wide as the opening beside it.
fn gate(b: &mut Builder, w: Wall, (a, z): Range, top: f32) {
    let low = 0.06;
    w.slab(b, (a, low, 0.07), (z, top, 0.12), Paint(RIBBED, 0x43504e, 1.));
    for (p, q) in [((a, low), (z, low + 0.14)), ((a, top - 0.14), (z, top)), ((a, low), (a + 0.12, top)), ((z - 0.12, low), (z, top)), ((a, 1.5), (z, 1.6))] {
        w.slab(b, (p.0, p.1, 0.07), (q.0, q.1, 0.15), RUST);
    }
    w.rod(b, (a + 0.1, 0.2, 0.14), (z - 0.1, 1.5, 0.14), 0.025, 0x5e4030);
    w.rod(b, (a + 0.1, top - 0.14, 0.14), (z - 0.1, 1.6, 0.14), 0.025, 0x5e4030);
    for s in [a + 0.35, z - 0.35] {
        w.slab(b, (s - 0.05, top, 0.08), (s + 0.05, top + 0.13, 0.19), DARK);
        w.rod(b, (s, top + 0.1, 0.1), (s, top + 0.1, 0.2), 0.055, 0x3c3c3a);
    }
    // The handle, on the side of the opening.
    w.rod(b, (a + 0.2, 0.95, 0.19), (a + 0.2, 1.35, 0.19), 0.014, 0x8a8a80);
}

/// One storey up, along the street.
fn gallery(b: &mut Builder) {
    let [_, e, n, _] = WORKS;
    let w = wall(EAST, BACK);
    let up = DECK_UP;
    for (a, z) in [(n, HALLWAY.0), (HALLWAY.1, -5.8), (LANE.1, -0.75), (0.95, HALL.1)] {
        w.slab(b, (a, up, 0.), (z, up + 0.35, 0.04), STONE);
    }
    // Gutter below the eaves, and what comes down from it.
    for (a, z) in [(LEAN, LANE.0), (3.05, HALL.1)] {
        w.slab(b, (a, 7.7, 0.), (z, 8.02, 0.1), STONE);
        w.rod(b, (a, 7.72, 0.17), (z, 7.72, 0.17), 0.075, 0x46382e);
    }
    for z in [-9.55, -4.12, 3.35, 9.7] {
        downpipe(b, w, z, up, 7.72);
    }
    // Corrugated iron over the doors.
    awning(b, w, (-6.9, -4.2), 7.15, 1.0, 0x46423a);
    awning(b, w, (3.7, 9.1), 7.35, 1.15, 0x4a3a30);
    shut(b, w, -8.75, up, "12", 0x3a4640, 1);
    shut(b, w, -15.7, up, "", 0x40403c, 0);
    aircon(b, w, 7., up + 0.35);
    aircon(b, w, -7.6, 6.45);
    meters(b, w, -3.1 + 5.9, up, 1);
    // Conduits along the wall and a cable tray above head height.
    w.slab(b, (0.95, 6.95, 0.), (HALL.1 - 0.3, 6.99, 0.16), DARK);
    for (d, r, tint) in [(0.04, 0.02, 0x15181c), (0.09, 0.026, 0x2a1d18), (0.135, 0.016, 0x1a2a2c)] {
        w.rod(b, (0.95, 7.01 + r, d), (HALL.1 - 0.3, 7.01 + r, d), r, tint);
    }
    w.text(b, 0.1, up + 2.95, 0.05, "CONTROL", 0.022, 0x5fd8b0);
    for (z, y) in [(7., 6.6), (-8.2, 6.5)] {
        arm(b, w, z, y, 0.3);
    }
    // Where railings are missing, somebody has painted the edge.
    for (a, z) in [(6.4, 8.), (15.8, 17.)] {
        let n = 6;
        for i in 0..n {
            let (p, q) = (a + (z - a) * i as f32 / n as f32, a + (z - a) * (i + 1) as f32 / n as f32);
            b.slab(V(e - 0.2, up, p), V(e, up + 0.006, q), if i % 2 == 0 { YELLOW } else { BLACK });
        }
    }
}

/// The hallway between the rooms upstairs: open at both ends, a door every few metres.
fn hallway(b: &mut Builder) {
    let up = DECK_UP;
    let (n, s) = (wall(NORTH, HALLWAY.1), wall(SOUTH, HALLWAY.0));
    for (w, mid, number, tint, mode) in [
        (n, -17.6, "18", 0x4a3228, 0),
        (n, -15.1, "17", 0x384844, 1),
        (n, -12.4, "15", 0x4a4434, 1),
        (n, -9.6, "13", 0x3a3f4a, 0),
        (s, -18.9, "19", 0x3c4438, 2),
        (s, -13.0, "", 0x33383a, 0),
    ] {
        shut(b, w, mid, up, number, tint, mode);
    }
    s.slab(b, (-11.12, up + 2.42, 0.), (-10.68, up + 2.62, 0.03), CHALK);
    painted(b, s, -10.9, up + 2.58, 0.035, "14", 0.017, 0x14140f);
    // Sheets between the doors, the posters and the boxes with meters.
    let iron = (up + 0.12, 7.68);
    corrugated(b, n, (-18.9, -8.2), iron, &[(-18.2, -17.), (-15.7, -14.5), (-13., -11.8), (-10.2, -9.)], 0x6a5846);
    corrugated(b, s, (-20.5, -8.2), iron, &[(-19.5, -18.3), (-14.95, -14.25), (-13.6, -12.4), (-11.72, -10.08)], 0x5c5448);
    // Angle iron where the sheets meet the walls outside.
    for (x, z) in [(BACK, HALLWAY.0), (BACK, HALLWAY.1), (BACK_WEST, HALLWAY.1)] {
        b.slab(V(x - 0.07, up, z - 0.07), V(x + 0.07, 7.7, z + 0.07), RUST);
    }
    // Doormats, and the mail that keeps coming.
    for (x, z, tint) in [(-15.1, -10.3, 0x4a2e24), (-12.4, -10.32, 0x37402e), (-9.6, -10.3, 0x3a3432)] {
        b.slab(V(x - 0.38, up, z - 0.2), V(x + 0.38, up + 0.014, z + 0.2), Paint(CARPET, tint, 1.));
    }
    // Dado, handrail, and the pipes that everybody hangs their coats on.
    for (w, a, z) in [(n, -18.9, -8.2), (s, -20.5, -11.7)] {
        w.slab(b, (a, up, 0.), (z, up + 0.12, 0.02), DARK);
        for (y, r, tint) in [(7.5, 0.06, 0x4a3a30), (7.34, 0.03, 0x33413f), (7.26, 0.018, 0x15181c)] {
            w.rod(b, (a, y, 0.09), (z, y, 0.09), r, tint);
        }
        let mut x = a + 0.7;
        while x < z {
            w.slab(b, (x, 7.2, 0.), (x + 0.04, 7.62, 0.12), DARK);
            x += 1.9;
        }
    }
    meters(b, n, -13.75, up, 3);
    meters(b, n, -8.75 + 0.15, up, 1);
    meters(b, s, -16.2, up, 3);
    // Bare bulb over the middle, on its cable.
    b.rod(V(-15.4, 6.75, -10.4), V(-15.4, 7.7, -10.4), 0.008, PLATE, 0x15181c);
}

/// The back, towards the west alley.
fn alley_front(b: &mut Builder) {
    let [w0, _, n, s] = WORKS;
    let w = wall(WEST, w0);
    let up = DECK_UP;
    for (a, z) in [(n, -14.3), (-10.5, LANE.0), (LANE.1, 4.), (7.2, 11.75), (13.65, s)] {
        w.slab(b, (a, 0., 0.), (z, 0.5, 0.05), STONE);
    }
    for (a, z) in [(n, LANE.0), (LANE.1, s)] {
        w.slab(b, (a, 3.66, 0.), (z, 4., 0.08), RUST);
        w.slab(b, (a, 3.95, 0.), (z, 4.01, 0.12), DARK);
    }
    w.slab(b, (LANE.1, 7.7, 0.), (HALL.1, 8.02, 0.1), STONE);
    w.rod(b, (LANE.1, 7.72, 0.17), (HALL.1, 7.72, 0.17), 0.075, 0x46382e);
    for (z, top) in [(-16.7, 8.), (-10.35, 3.66), (LANE.1 + 0.3, 7.7), (9.7, 7.7), (16.7, 3.66)] {
        downpipe(b, w, z, 0., top);
    }
    for z in [-14.45, -7.3, LANE.0 - 0.15, 3.7, 7.5, 11.5] {
        pier(b, w, z, 0., 3.66);
    }
    // Rolling gates: the housing above, the guides beside, the edge of the leaf.
    for (a, z, top) in [(-14.2, -10.6, 2.8), (4.1, 7.1, 3.)] {
        w.slab(b, (a - 0.25, top + 0.1, 0.), (z + 0.25, 3.64, 0.42), Paint(RIBBED, 0x4a4a42, 1.));
        w.slab(b, (a - 0.29, top + 0.08, 0.), (a - 0.25, 3.66, 0.45), DARK);
        w.slab(b, (z + 0.25, top + 0.08, 0.), (z + 0.29, 3.66, 0.45), DARK);
        w.slab(b, (a, top - 0.1, 0.05), (z, top + 0.1, 0.1), Paint(RIBBED, 0x4a4a42, 1.));
        w.slab(b, (a, top - 0.16, 0.04), (z, top - 0.1, 0.11), YELLOW);
        for s in [a - 0.05, z + 0.05] {
            hazard(b, w, s, 0.07, (0.02, 1.34), 0.055);
        }
        // Rubber bumpers and the switch.
        w.slab(b, (z + 0.36, 1.15, 0.), (z + 0.5, 1.45, 0.08), YELLOW);
        w.slab(b, (z + 0.41, 1.33, 0.08), (z + 0.45, 1.37, 0.1), Paint(GLOW, 0x2fae5a, 1.));
        w.slab(b, (z + 0.41, 1.23, 0.08), (z + 0.45, 1.27, 0.1), Paint(GLOW, 0x3a1010, 1.));
    }
    w.text(b, -12.4, 3.52, 0.43, "DOCK 07", 0.04, 0xe0a040);
    bars(b, w, (0.6, 2.2), (1.5, 2.7));
    let (side, u) = w.side(9.);
    stacks::junction(b, &side, u, 5);
    let (side, u) = w.side(-6.);
    stacks::shutter(b, &side, u, 0.6);
    let (side, u) = w.side(-9.);
    stacks::louvre(b, &side, u, 1.9, 1.6, 1.4);
    shut(b, w, -15.7, 0., "", 0x3a3f42, 0);
    meters(b, w, 2.85, 0., 1);
    aircon(b, w, 10.7, 2.7);
    aircon(b, w, 14.9, 2.6);
    panes(b, w, (15.2, 16.4), (2.2, 3.1), 0, 9);
    awning(b, w, (11.5, 13.95), 3.15, 0.8, 0x3a4644);
    // The gallery on this side: rooms behind it, their lights and their laundry.
    let k = wall(WEST, BACK_WEST);
    k.slab(b, (HALLWAY.1, up, 0.), (LANE.0, up + 0.3, 0.03), STONE);
    shut(b, k, -9.1, up, "20", 0x4a3228, 1);
    shut(b, k, -4.9, up, "21", 0x384844, 0);
    let (side, u) = k.side(-7.1);
    stacks::window(b, &side, u, 5.75, 0.5, 0.);
    k.slab(b, (HALLWAY.1, 7.7, 0.), (LANE.0, 8.02, 0.08), STONE);
    let far = wall(WEST, w0);
    for (z, lit, extra) in [(-13., 0.44, 0.8), (-15.5, 0.1, 0.5)] {
        let (side, u) = far.side(z);
        stacks::window(b, &side, u, 5.85, lit, extra);
    }
    laundry(b, V(-19.75, 6.7, -9.6), V(-19.75, 6.7, -6.2), 4);
    for z in [-9.6, -6.2] {
        b.rod(V(-18.9, 6.72, z), V(-20.5, 6.72, z), 0.018, PLATE, 0x5a4232);
    }
    w.rod(b, (5.6, 3.42, 0.4), (5.6, 3.42, 0.7), 0.018, 0x2b2f33);
    w.rod(b, (5.6, 3.43, 0.7), (5.6, 3.2, 0.7), 0.022, 0x2b2f33);
    w.rod(b, (-12.4, 4.05, 0.1), (-12.4, 4.05, 0.5), 0.018, 0x2b2f33);
    w.rod(b, (-12.4, 4.06, 0.5), (-12.4, 3.8, 0.5), 0.022, 0x2b2f33);
    arm(b, k, -6., 6.5, 0.3);
}

/// Valve Lane. The pipes of the whole quarter cross here.
fn lane(b: &mut Builder) {
    let [w0, e, ..] = WORKS;
    let (n, s) = (wall(SOUTH, LANE.0), wall(NORTH, LANE.1));
    for (w, list) in [(n, &[(w0, e)][..]), (s, &[(w0, -16.3), (-14.5, e)][..])] {
        for &(a, z) in list {
            w.slab(b, (a, 0., 0.), (z, 0.45, 0.04), STONE);
        }
        w.slab(b, (BACK_WEST, 3.68, 0.), (BACK, 3.98, 0.07), RUST);
        w.slab(b, (BACK_WEST, 7.7, 0.), (BACK, 8.02, 0.08), STONE);
    }
    pipes(b, n, (w0 + 0.2, e - 0.2), 3.3, 3, Some(-14.6));
    pipes(b, s, (-13.6, e - 0.2), 3.35, 2, Some(-9.4));
    pipes(b, s, (BACK_WEST, BACK), 7.35, 2, None);
    // Standpipes with wheels, which gave the lane its name.
    for (x, h) in [(-11.0, 1.15), (-10.5, 1.4), (-10., 1.05)] {
        n.rod(b, (x, 0., 0.16), (x, 3.2, 0.16), 0.05, 0x4a3a30);
        n.rod(b, (x, h - 0.12, 0.16), (x, h + 0.12, 0.16), 0.085, 0x3a4644);
        wheel(b, n.at(x, h, 0.42), SOUTH, 0.13, if x == -10.5 { 0x7a5a1c } else { 0x7a2018 });
    }
    gauge(b, n.at(-10.25, 2., 0.2), SOUTH, 0.09);
    gauge(b, n.at(-10.78, 2.05, 0.2), SOUTH, 0.07);
    shut(b, n, -16.6 - 2.1, 0., "", 0x4a3228, 0);
    downpipe(b, n, -13.9, 0., 3.7);
    downpipe(b, s, -13.9, 0., 7.7);
    let (side, u) = s.side(-18.4);
    stacks::louvre(b, &side, u, 1.8, 1.5, 1.2);
    let (side, u) = s.side(-12.6);
    stacks::junction(b, &side, u, 2);
    // Upstairs: dark windows of the closed rooms, machines that drip.
    for (x, lit, extra) in [(-17.3, 0.6, 0.1), (-14.9, 0.2, 0.7)] {
        let (side, u) = n.side(x);
        stacks::window(b, &side, u, 5.75, lit, extra);
    }
    panes(b, s, (-17.6, -14.4), (4.8, 6.6), 0xffa04a, 12);
    aircon(b, n, -9.4, 5.1);
    // Cables and washing from wall to wall.
    for (x, y, sag) in [(-9.2, 7.3, 0.25), (-13., 7.5, 0.5), (-16.2, 7.1, 0.3), (-16.6, 6.6, 0.45), (-10.3, 6.9, 0.3)] {
        cable(b, V(x, y, LANE.0), V(x + 0.4, y + 0.2, LANE.1), sag, 0.012);
    }
    laundry(b, V(-12.9, 6.9, LANE.0 + 0.05), V(-12.9, 6.9, LANE.1 - 0.05), 9);
    laundry(b, V(-15.6, 6.3, LANE.0 + 0.05), V(-15.6, 6.3, LANE.1 - 0.05), 2);
    // A gully down the middle, with a grate where it ends.
    let mid = (LANE.0 + LANE.1) * 0.5;
    b.slab(V(w0, 0.012, mid - 0.13), V(e, 0.022, mid + 0.13), Paint(TREAD, 0x2c2e2e, 0.8));
    arm(b, s, -10.4, 3.1, 0.25);
    arm(b, s, -15.4, 2.95, 0.3);
    // The deck of the footbridges from below, and their beams.
    for (a, z) in [(w0 + 0.1, BACK_WEST), (BACK, e)] {
        for x in [a + 0.08, z - 0.08] {
            b.slab(V(x - 0.05, 3.66, LANE.0), V(x + 0.05, 3.88, LANE.1), RUST);
        }
    }
    // Coolant lines beside the grate at 12 m.
    for (x, r) in [(-12.85, 0.16), (-13.2, 0.12)] {
        b.rod(V(x, 11.6, LANE.0), V(x, 11.6, LANE.1), r, PLATE, 0x3a4644);
    }
}

/// The short sides, with the stairs in front of them.
fn ends(b: &mut Builder) {
    let [w0, e, n, s] = WORKS;
    // --- South: the first thing anybody sees of the works ---
    let w = wall(SOUTH, s);
    for (a, z) in [(w0, -12.3), (-9.9, e)] {
        w.slab(b, (a, 0., 0.), (z, 0.55, 0.05), STONE);
    }
    w.slab(b, (w0, 3.64, 0.), (e, 3.99, 0.09), RUST);
    w.slab(b, (w0, 3.94, 0.), (e, 4.01, 0.14), DARK);
    pier(b, w, e - 0.15, 0., 3.64);
    pier(b, w, w0 + 0.15, 0., 3.64);
    bars(b, w, (-12., -10.2), (1., 2.4));
    downpipe(b, w, -12.6, 0., 3.64);
    aircon(b, w, -9.1, 2.75);
    aircon(b, w, -7.7, 2.7);
    w.rod(b, (-10., 3.2, 0.05), (e, 3.2, 0.05), 0.02, 0x15181c);
    arm(b, w, -12.9, 3.05, 0.35);
    // Below the stairs: a closed hatch, pipes, and what does not fit into bins.
    let (side, u) = w.side(-18.9);
    stacks::junction(b, &side, u, 4);
    let (side, u) = w.side(-16.6);
    stacks::louvre(b, &side, u, 1.4, 1.5, 1.2);
    stringers(b, [-16., -12.2], s + 1.5, 1.);
    // --- North: nobody was meant to see this side ---
    let w = wall(NORTH, n);
    w.slab(b, (w0, 0., 0.), (LEAN_X, 0.5, 0.05), STONE);
    w.slab(b, (w0, 3.68, 0.), (LEAN_X, 3.98, 0.08), RUST);
    w.slab(b, (w0, 7.7, 0.), (-13.5, 8.02, 0.08), STONE);
    pipes(b, w, (w0 + 0.3, -14.2), 3.2, 2, Some(-18.));
    let (side, u) = w.side(-18.9);
    stacks::louvre(b, &side, u, 1.5, 1.6, 1.3);
    arm(b, w, -14.6, 3.1, 0.4);
    downpipe(b, w, -14.2, 0., 7.7);
    downpipe(b, w, -8.4, 4., 8.);
    shut(b, w, -7., DECK_UP, "", 0x33383a, 2);
    let (side, u) = w.side(-11.2);
    stacks::window(b, &side, u, 6.3, 0.1, 0.5);
    let (side, u) = w.side(-18.4);
    stacks::window(b, &side, u, 5.9, 0.46, 0.7);
    stringers(b, [-13.8, -9.8], n - 1.5, -1.);
}
/// The steel at the open side of a flight of stairs, from its foot to 4 m.
fn stringers(b: &mut Builder, [a, z]: [f32; 2], side: f32, out: f32) {
    let was = std::mem::replace(&mut b.fine, true);
    // Only the stairs in the north climb eastwards.
    let (foot, head) = if side < westside::WORKS[2] { (a, z) } else { (z, a) };
    let (p, q) = (V(foot, 0.1, side + 0.03 * out), V(head, DECK_UP - 0.05, side + 0.03 * out));
    // A plate as high as the steps are deep, with a flange above and below, so that
    // nobody sees their ends.
    let rise = Y * 0.5;
    let low = Y * 0.3;
    for d in [0., 0.03] {
        let shift = Z * (d * out);
        sheet(b, p + shift - low, q - p, rise, PLATE, 0x5a4232);
        sheet(b, p + shift - low, rise, q - p, PLATE, 0x5a4232);
    }
    for y in [-0.3, 0.2] {
        for d in [0.015, 0.05] {
            b.rod(p + Y * y + Z * (d * out), q + Y * y + Z * (d * out), 0.016, PLATE, 0x4c382c);
        }
    }
    // Handrail and posts.
    let n = 5;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let r = p + (q - p) * t;
        b.rod(r, r + Y * 1.05, 0.02, PLATE, 0x5a4232);
    }
    b.rod(p + Y * 1.05, q + Y * 1.05, 0.026, PLATE, 0x6a4a34);
    b.rod(p + Y * 0.55, q + Y * 0.55, 0.016, PLATE, 0x6a4a34);
    b.fine = was;
}

/// What stands on the roofs, up to 20 m.
fn towers(b: &mut Builder) {
    let [w0, e, n, _] = WORKS;
    let neon = 0xc8502e;
    // --- Offices at 12 m: long factory windows, a few of them lit ---
    let (z0, z1) = (HALL.0, 3.);
    let south = wall(SOUTH, z1);
    panes(b, south, (-13.1, -10.3), (8.7, 10.3), 0xffa850, 21);
    panes(b, south, (-9.8, -7.0), (8.7, 10.3), 0, 22);
    if let Some(shape) = super::neon::find("MERIDIAN") {
        // As wide as can be read from the start, past the edge of the lower roof.
        let wide = 5.1;
        let row = wide * shape.tall / shape.wide;
        let mid = e - 0.35 - wide * 0.5;
        south.slab(b, (mid - wide * 0.5 - 0.15, 10.78, 0.), (mid + wide * 0.5 + 0.15, 10.83, 0.12), DARK);
        south.slab(b, (mid - wide * 0.5 - 0.15, 11.55, 0.), (mid + wide * 0.5 + 0.15, 11.6, 0.12), DARK);
        b.neon("MERIDIAN", south.at(mid, 11.19, 0.13), X, row, (0xff6a3a, 0xffb060));
    }
    let east = wall(EAST, e);
    panes(b, east, (-0.7, 2.5), (8.7, 10.3), 0xffc070, 23);
    let north = wall(NORTH, z0);
    panes(b, north, (-12.6, -9.8), (8.7, 10.3), 0, 24);
    aircon(b, north, -8.6, 9.);
    aircon(b, north, -8.6, 10.);
    let west = wall(WEST, -13.5);
    panes(b, west, (-0.6, 2.4), (8.8, 10.4), 0xffa850, 25);
    for (w, a, z) in [(south, -13.5, e), (north, -13.5, e), (east, z0, z1), (west, z0, z1)] {
        w.slab(b, (a, 10.42, 0.), (z, 10.62, 0.06), STONE);
        coping(b, w, (a, z), 12., Some(neon));
        w.slab(b, (a, ROOF, 0.), (z, ROOF + 0.25, 0.04), STONE);
        for s in [a + 0.14, z - 0.14] {
            w.slab(b, (s - 0.14, ROOF, 0.), (s + 0.14, 11.7, 0.05), Paint(BRICK, 0x4c372e, 1.));
        }
    }
    // Its underside above the gallery: beams and a pipe.
    for z in [z0 + 0.1, (z0 + z1) * 0.5, z1 - 0.1] {
        b.slab(V(BACK, 7.5, z - 0.07), V(e, 7.7, z + 0.07), RUST);
    }
    // --- Settling tanks at 16 m: girders around ribbed steel, level gauges, a hatch ---
    let (x0, x1, z0, z1) = (-18.5, -11.5, -10., LANE.0);
    for (w, a, z) in [(wall(SOUTH, z1), x0, x1), (wall(NORTH, z0), x0, x1), (wall(EAST, x1), z0, z1), (wall(WEST, x0), z0, z1)] {
        for y in [8.05, 10., 12.02, 14.] {
            w.slab(b, (a - 0.14, y, 0.), (z + 0.14, y + 0.2, 0.14), RUST);
            w.slab(b, (a - 0.14, y + 0.08, 0.14), (z + 0.14, y + 0.12, 0.15), BLACK);
        }
        let count = ((z - a) / 1.75).round() as i32;
        for i in 0..=count {
            let s = a + (z - a) * i as f32 / count as f32;
            w.slab(b, (s - 0.06, 8.2, 0.), (s + 0.06, 15.8, 0.09), Paint(PLATE, 0x36403f, 1.));
        }
        coping(b, w, (a, z), 16., Some(neon));
    }
    let south = wall(SOUTH, z1);
    // Painted on by hand, a long time ago.
    let faded = 0x7a7466;
    painted(b, south, -15., 13.7, 0.1, "TANK 2", 0.11, faded);
    south.rod(b, (-17.6, 8.3, 0.24), (-17.6, 15.4, 0.24), 0.035, 0x8a8a78);
    for i in 0..13 {
        let y = 8.6 + i as f32 * 0.5;
        south.slab(b, (-17.5, y, 0.2), (if i % 4 == 0 { -17.2 } else { -17.35 }, y + 0.03, 0.22), CHALK);
    }
    let east = wall(EAST, x1);
    let (side, u) = east.side(-7.);
    stacks::louvre(b, &side, u, 13.1, 2.2, 1.5);
    pipes(b, wall(WEST, x0), (z0 + 0.2, z1 - 0.2), 9.6, 3, Some(-7.));
    // --- The cooling tower: fans on both long sides, slats on the others ---
    let (x0, x1, z0, z1) = (-13.5, LEAN_X, n, LEAN);
    for (w, a, z) in [(wall(SOUTH, z1), x0, x1), (wall(NORTH, z0), x0, x1), (wall(EAST, x1), z0, z1), (wall(WEST, x0), z0, z1)] {
        for y in [11.9, 15.9] {
            w.slab(b, (a - 0.1, y, 0.), (z + 0.1, y + 0.2, 0.1), STONE);
            w.slab(b, (a - 0.05, y - 0.06, 0.), (z + 0.05, y, 0.05), DARK);
        }
        let count = ((z - a) / 2.7).round() as i32;
        for i in 0..=count {
            let s = a + (z - a) * i as f32 / count as f32;
            w.slab(b, (s - 0.16, 8., 0.), (s + 0.16, 19.8, 0.14), STONE);
        }
        coping(b, w, (a, z), 20., Some(0x3f9fb0));
        downpipe(b, w, a + 0.45, 8., 19.6);
    }
    for (w, hot) in [(wall(SOUTH, z1), true), (wall(NORTH, z0), false)] {
        for (i, x) in [-12.17, -9.5, -6.83].into_iter().enumerate() {
            for (j, y) in [10., 14., 17.95].into_iter().enumerate() {
                // Not every fan has survived.
                if (i * 3 + j * 5 + hot as usize) % 7 == 3 {
                    let (side, u) = w.side(x);
                    stacks::louvre(b, &side, u, y, 2., 2.4);
                } else {
                    stacks::housing(b, w.at(x, y, 0.), w.right(), w.out, 1.02, 0.34, hot && (i + j) % 3 == 0);
                }
            }
        }
    }
    for (w, y) in [(wall(EAST, x1), 13.9), (wall(EAST, x1), 17.9), (wall(WEST, x0), 17.9), (wall(WEST, x0), 13.9), (wall(EAST, x1), 10.)] {
        for z in [-12.5, -15.5] {
            let (side, u) = w.side(z);
            stacks::louvre(b, &side, u, y, 2.1, 2.5);
        }
    }
    // Copings of the lower roofs.
    for (w, a, z) in [
        (wall(NORTH, HALL.0), w0, -13.5),
        (wall(SOUTH, HALL.1), w0, BACK),
        (wall(SOUTH, LANE.0), BACK_WEST, -18.5),
        (wall(WEST, w0), HALL.0, HALL.1),
        (wall(WEST, w0), n, HALLWAY.0),
        (wall(EAST, BACK), 3., HALL.1),
        (wall(EAST, BACK), LEAN, LANE.0),
    ] {
        coping(b, w, (a, z), ROOF, None);
    }
    // Vents and a mast on the lower roofs, all out of the way.
    for (x, z) in [(-19.4, 4.2), (-10.2, 8.7), (-19.6, -13.4)] {
        b.rod(V(x, ROOF, z), V(x, ROOF + 0.5, z), 0.14, PLATE, 0x44484a);
        b.rod(V(x, ROOF + 0.5, z), V(x, ROOF + 0.62, z), 0.24, PLATE, 0x3a3e40);
    }
    // The skylight has a kerb of sheet metal.
    let [a, c, p, q] = [-15.7, -13.6, 5.4, 7.6];
    for (low, high) in [(V(a - 0.12, 7.98, p - 0.12), V(c + 0.12, 8.1, p)), (V(a - 0.12, 7.98, q), V(c + 0.12, 8.1, q + 0.12)), (V(a - 0.12, 7.98, p), V(a, 8.1, q)), (V(c, 7.98, p), V(c + 0.12, 8.1, q))] {
        b.slab(low, high, DARK);
    }
}
/// Sheet metal along the edge of a roof. With a colour, a tube that has mostly failed.
fn coping(b: &mut Builder, w: Wall, (a, z): Range, top: f32, neon: Option<u32>) {
    w.slab(b, (a - 0.08, top - 0.14, 0.), (z + 0.08, top + 0.012, 0.11), DARK);
    let Some(color) = neon else { return };
    let n = ((z - a) / 1.5).round() as i32;
    for i in 0..n {
        let state = chance((a * 7. + top * 3. + w.face * 5.) as i32 + i * 13);
        if state > 0.62 {
            continue;
        }
        let (p, q) = (a + (z - a) * i as f32 / n as f32 + 0.05, a + (z - a) * (i + 1) as f32 / n as f32 - 0.05);
        let paint = if state < 0.2 { Paint(PLASTER, 0x3a3d42, 0.6) } else { Paint(GLOW, color, if state < 0.27 { 2.6 } else { 1. }) };
        w.slab(b, (p, top - 0.22, 0.06), (q, top - 0.18, 0.1), paint);
    }
}

/// The roof of the canteen, where the shift takes its breaks.
fn terrace(b: &mut Builder) {
    let [w0, e, _, s] = WORKS;
    let up = DECK_UP;
    let w = wall(SOUTH, HALL.1);
    w.slab(b, (w0, up, 0.), (-15.65, up + 0.35, 0.04), STONE);
    w.slab(b, (-13.95, up, 0.), (BACK, up + 0.35, 0.04), STONE);
    w.slab(b, (w0, 7.7, 0.), (BACK, 8., 0.09), STONE);
    w.rod(b, (w0, 7.72, 0.17), (BACK, 7.72, 0.17), 0.075, 0x46382e);
    downpipe(b, w, -12.9, up, 7.72);
    downpipe(b, w, w0 + 0.3, up, 7.72);
    panes(b, w, (-19.6, -16.6), (5., 6.9), 0xffa04a, 31);
    awning(b, w, (-15.9, -13.7), 7.05, 0.95, 0x4a3a30);
    aircon(b, w, -8.75, 5.3);
    meters(b, w, -12.4, up, 1);
    // Bulbs on two poles, for the evenings that are not too bad.
    let y = up + 2.7;
    for (x, z) in [(-19.9, 16.6), (-7., 16.6)] {
        b.rod(V(x, up, z), V(x, y + 0.05, z), 0.03, PLATE, 0x5a4232);
        b.slab(V(x - 0.14, up, z - 0.14), V(x + 0.14, up + 0.12, z + 0.14), STONE);
    }
    bulbs(b, V(-16.3, 7.3, HALL.1 + 0.05), V(-7., y, 16.6), 0.55, 16);
    bulbs(b, V(-16.3, 7.3, HALL.1 + 0.05), V(-19.9, y, 16.6), 0.4, 11);
    bulbs(b, V(-9., 7.2, HALL.1 + 0.05), V(-7., y, 16.6), 0.35, 10);
    // Painted edge where the railing ends.
    for i in 0..6 {
        let p = e - 1.1 * i as f32;
        b.slab(V(p - 0.55, up, s - 0.2), V(p, up + 0.006, s), YELLOW);
        b.slab(V(p - 1.1, up, s - 0.2), V(p - 0.55, up + 0.006, s), BLACK);
    }
}

// ---------------------------------------------------------------------------
// The rooms
// ---------------------------------------------------------------------------

/// One pump: casing, motor and what connects them. `at` is where its pipe comes down.
fn pump(b: &mut Builder, (low, high): (V, V), at: V, front: V) {
    let green = 0x34504a;
    let c = (low.2 + high.2) * 0.5;
    b.slab(low, V(high.0, 0.26, high.2), STONE);
    b.slab(low + V(0.08, 0.26, 0.2), V(high.0 - 0.08, 0.36, high.2 - 0.2), DARK);
    let (px, y) = (at.0, 0.98);
    let dir = if high.0 - px > px - low.0 { 1. } else { -1. };
    let p = V(px, y, c);
    // The casing: a fat wheel between two flanges, bolted all around.
    b.round(p, V(0.8, 1.4, 1.4), PLATE, |batch| {
        tube(batch, p - X * 0.24, p + X * 0.24, 0.6, 0.6, green, 32);
        for s in [-1., 1.] {
            tube(batch, p + X * (s * 0.24), p + X * (s * 0.3), 0.5, 0.42, 0x2c403c, 28);
            for i in 0..10 {
                let (t, u) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
                let q = p + V(s * 0.24, u * 0.53, t * 0.53);
                tube(batch, q, q + X * (s * 0.045), 0.026, 0.022, 0x7a746a, 6);
            }
        }
    });
    // Up into the pipe, down into the floor.
    b.rod(V(px, 1.3, c), V(px, 1.76, at.2), 0.25, PLATE, green);
    b.rod(V(px, 1.62, at.2), V(px, 1.74, at.2), 0.37, PLATE, 0x4a3a30);
    let q = p - X * (dir * 0.3);
    b.rod(q, q - X * (dir * 0.42), 0.2, PLATE, green);
    b.rod(q - X * (dir * 0.42) + Y * 0.12, V(q.0 - dir * 0.42, 0.2, c), 0.2, PLATE, green);
    // Motor with cooling fins, and the guard over the shaft.
    let end = if dir > 0. { high.0 - 0.15 } else { low.0 + 0.15 };
    let start = px + dir * 0.62;
    b.rod(p + X * (dir * 0.3), V(start, y, c), 0.13, PLATE, 0x8a6a20);
    let (m, n) = (V(start, y, c), V(end, y, c));
    b.round((m + n) * 0.5, V((end - start).abs(), 1., 1.), PLATE, |batch| {
        tube(batch, m, n, 0.4, 0.4, 0x4c3428, 28);
        let count = ((end - start).abs() / 0.09) as i32;
        for i in 1..count {
            let f = V(start + dir * 0.09 * i as f32, y, c);
            tube(batch, f, f + X * (dir * 0.018), 0.455, 0.455, 0x40291f, 24);
        }
        tube(batch, n - X * (dir * 0.02), n + X * (dir * 0.06), 0.42, 0.3, 0x24292e, 24);
    });
    b.brick(V((start + end) * 0.5, y + 0.47, c), V(0.34, 0.16, 0.26), Paint(PLATE, 0x3c4442, 1.));
    b.brick(V((start + end) * 0.5, 0.45, c), V((end - start).abs() * 0.8, 0.26, 0.5), DARK);
    // What a mechanic looks at first.
    let k = V(px, 1.4, c) + front * 0.66;
    b.rod(V(px, 1.3, c) + front * 0.4, k - front * 0.04, 0.018, PLATE, 0x8a7a50);
    gauge(b, k, front, 0.085);
    wheel(b, V(q.0 - dir * 0.16, y, c) + front * 0.44, front, 0.17, 0x7a2018);
    let panel = V((start + end) * 0.5, 0.52, c) + front * 0.26;
    b.brick(panel, V(0.3, 0.16, 0.03), DARK);
    b.brick(panel + front * 0.018, V(0.24, 0.1, 0.006), Paint(LEDS, 0x9fe0a0, 1.));
}

fn pump_hall(b: &mut Builder) {
    let [w0, e, ..] = WORKS;
    let up = DECK_UP;
    let mains = westside::mains();
    for (block, i) in westside::pumps().into_iter().zip([3, 2, 1]) {
        let mut at = (mains[i].0 + mains[i].1) * 0.5;
        at.1 = mains[i].0.1;
        // Dials and wheels face the free floor in the middle.
        let front = if (block.0.2 + block.1.2) * 0.5 > 5. { NORTH } else { SOUTH };
        pump(b, block, at, front);
    }
    // --- Floor: where to walk, and where the water goes ---
    for z in [3.98, 7.02] {
        b.slab(V(w0 + 0.35, 0.03, z - 0.05), V(e - 0.35, 0.034, z + 0.05), Paint(CONCRETE, 0x8a7430, 1.));
    }
    b.slab(V(w0 + 0.4, 0.028, 3.42), V(-9., 0.036, 3.66), Paint(TREAD, 0x33373a, 0.8));
    // --- Walls: columns, a painted band, and pipes with wheels on them ---
    let (north, south, west, east) = (wall(SOUTH, HALL.0 + 0.3), wall(NORTH, HALL.1 - 0.3), wall(EAST, w0 + 0.3), wall(WEST, BACK - 0.3));
    for x in [-18.7, -13.9, -9.] {
        pier(b, north, x, 0., if x < -14. { up - 0.1 } else { up - 0.3 });
        pier(b, south, x, 0., if x > BACK { 3.7 } else { 7.7 });
    }
    for z in [3.55, 7.45, 9.3] {
        pier(b, west, z, 0., 7.7);
    }
    for z in [3.45, 7.1] {
        pier(b, east, z, up, 7.7);
    }
    pipes(b, north, (w0 + 0.4, -16.4), 2.9, 4, Some(-19.4));
    for (i, x) in [-19.7, -19.1, -18.5, -17.9].into_iter().enumerate() {
        north.rod(b, (x, 0., 0.2), (x, 2.2, 0.2), 0.055, [0x4a3a30, 0x6a2e24][i % 2]);
        wheel(b, north.at(x, 1.25 + 0.16 * (i % 2) as f32, 0.46), SOUTH, 0.14, 0x7a2018);
        gauge(b, north.at(x + 0.28, 2.05, 0.18), SOUTH, 0.075);
    }
    pipes(b, south, (w0 + 0.4, -15.4), 3.5, 3, Some(-17.4));
    pipes(b, wall(SOUTH, HALL.0 + 0.3), (w0 + 0.4, -13.7), 7.3, 3, None);
    let (side, u) = south.side(-19.3);
    stacks::junction(b, &side, u, 1);
    // The steel beside the stairs. Their foot is in the east.
    stringers(b, [-13.8, -9.], 8.35, -1.);
    // --- Below the roof ---
    for x in [-18.6, -16.2, -13.1, -10.4] {
        let from = if x > -13.6 { 3. } else { HALL.0 + 0.3 };
        b.slab(V(x - 0.1, 7.66, from), V(x + 0.1, 7.7, HALL.1 - 0.3), RUST);
        b.slab(V(x - 0.02, 7.38, from), V(x + 0.02, 7.68, HALL.1 - 0.3), RUST);
        b.slab(V(x - 0.1, 7.34, from), V(x + 0.1, 7.38, HALL.1 - 0.3), RUST);
    }
    // Crane: a beam from wall to wall, a trolley, and a hook that somebody forgot.
    let (y, z) = (7.05, 4.6);
    b.slab(V(w0 + 0.3, y - 0.12, z - 0.09), V(BACK - 0.3, y - 0.08, z + 0.09), YELLOW);
    b.slab(V(w0 + 0.3, y - 0.1, z - 0.02), V(BACK - 0.3, y + 0.2, z + 0.02), YELLOW);
    b.slab(V(w0 + 0.3, y + 0.18, z - 0.09), V(BACK - 0.3, y + 0.22, z + 0.09), YELLOW);
    let x = -12.1;
    b.slab(V(x - 0.28, y - 0.42, z - 0.2), V(x + 0.28, y - 0.13, z + 0.2), DARK);
    b.slab(V(x - 0.2, y - 0.36, z + 0.2), V(x + 0.2, y - 0.2, z + 0.21), YELLOW);
    for s in [-0.05, 0.05] {
        b.rod(V(x + s, 5.2, z), V(x + s, y - 0.4, z), 0.012, PLATE, 0x6a6a64);
    }
    b.slab(V(x - 0.1, 4.95, z - 0.05), V(x + 0.1, 5.22, z + 0.05), YELLOW);
    let hook = V(x, 4.78, z);
    b.round(hook, V(0.3, 0.4, 0.1), PLATE, |batch| {
        let at = |i: i32| hook + V((i as f32 * 0.5).cos() * 0.1, (i as f32 * 0.5).sin() * 0.1, 0.);
        for i in 3..11 {
            tube(batch, at(i), at(i + 1), 0.022, 0.022, 0x6a6a64, 7);
        }
        tube(batch, hook + Y * 0.09, hook + Y * 0.2, 0.022, 0.022, 0x6a6a64, 7);
    });
    // --- The gantry from below, and the feet of its posts ---
    for (low, high) in [(V(w0 + 0.3, 3.74, 0.98), V(-13.6, 3.9, 1.08)), (V(-15.5, 3.74, 1.1), V(-15.4, 3.9, 9.7)), (V(-13.9, 3.74, 1.1), V(-13.8, 3.9, 9.7))] {
        b.slab(low, high, RUST);
    }
    for (x, z) in [(-15.4, 3.4), (-13.9, 3.4), (-15.4, 7.7), (-13.9, 7.7)] {
        b.slab(V(x - 0.17, 0., z - 0.17), V(x + 0.17, 0.045, z + 0.17), DARK);
        for i in 0..6 {
            let y = 0.05 + i as f32 * 0.2;
            b.slab(V(x - 0.085, y, z - 0.085), V(x + 0.085, y + 0.2, z + 0.085), if i % 2 == 0 { YELLOW } else { BLACK });
        }
    }
    // --- The box of the control room, seen from the hall ---
    let k = wall(SOUTH, 3.);
    k.slab(b, (-13.6, 3.62, 0.), (-8.5, 3.98, 0.08), RUST);
    k.slab(b, (-13.6, 7.45, 0.), (-8.5, 7.55, 0.05), RUST);
    k.text(b, -11.2, 4.62, 0.03, "CONTROL ROOM", 0.036, 0xc89a48);
    for x in [-13.5, -8.7] {
        k.slab(b, (x - 0.08, up, 0.), (x + 0.08, 7.5, 0.05), RUST);
    }
    // Windows of the hall that show nothing but soot: high up in the south.
    panes(b, south, (-19.8, -16.6), (5., 6.9), 0, 41);
    panes(b, north, (-17.6, -14.4), (4.8, 6.6), 0, 12);
    // A clock that has to be right.
    east.rod(b, (6.9, 7.25, 0.), (6.9, 7.25, 0.06), 0.26, 0x24292e);
    east.rod(b, (6.9, 7.25, 0.05), (6.9, 7.25, 0.068), 0.23, 0xa8a898);
    east.rod(b, (6.9, 7.25, 0.075), (6.9, 7.42, 0.075), 0.009, 0x101214);
    east.rod(b, (6.9, 7.25, 0.075), (7.02, 7.2, 0.075), 0.012, 0x101214);
}

fn control_room(b: &mut Builder) {
    let up = DECK_UP;
    let (a, z) = (-12.9, -9.5);
    // --- The desk ---
    let green = Paint(PLATE, 0x46544c, 1.);
    b.slab(V(a, up, 2.2), V(z, up + 0.86, 2.8), green);
    b.slab(V(a, up, 2.12), V(a + 0.06, up + 0.88, 2.8), green);
    b.slab(V(z - 0.06, up, 2.12), V(z, up + 0.88, 2.8), green);
    b.slab(V(a - 0.02, up + 0.87, 2.03), V(z + 0.02, up + 0.92, 2.8), Paint(PLATE, 0x5a5e56, 0.8));
    let n = wall(NORTH, 2.2);
    for i in 0..4 {
        let s = a + 0.5 + i as f32 * 0.8;
        n.slab(b, (s - 0.34, up + 0.16, 0.), (s + 0.34, up + 0.74, 0.02), Paint(PLATE, 0x525f56, 1.));
        n.slab(b, (s - 0.08, up + 0.62, 0.02), (s + 0.08, up + 0.65, 0.04), DARK);
    }
    // Buttons and lamps along the front edge of the desk top.
    let top = up + 0.92;
    for i in 0..26 {
        let x = a + 0.12 + i as f32 * 0.127;
        let r = chance(i * 3 + 5);
        let color = [0x2fae5a, 0xd08a28, 0xb02a1c, 0x2c3a34, 0x2c3a34][(r * 4.99) as usize];
        let paint = if color == 0x2c3a34 { Paint(PLATE, color, 1.) } else { Paint(GLOW, color, if r > 0.33 && r < 0.37 { 2.5 } else { 1. }) };
        b.slab(V(x - 0.022, top, 2.09), V(x + 0.022, top + 0.016, 2.13), paint);
    }
    for x in [-12.3, -11.55, -10.85, -10.15] {
        b.slab(V(x - 0.13, top, 2.17), V(x + 0.13, top + 0.012, 2.28), Paint(LEDS, 0x8fe0b0, 1.));
    }
    // Three old screens that still work, in front of the tubes from westside::furnish.
    for (x, z, tint) in [(-11.9, 2.315, 0x58d890), (-11.2, 2.335, 0x58d890), (-10.5, 2.315, 0xe0a040)] {
        b.slab(V(x - 0.135, top + 0.15, z), V(x + 0.135, top + 0.355, z + 0.004), Paint(SCREEN, tint, 1.));
    }
    // --- The board above the window: every pump, every valve, most of them red ---
    let board = wall(NORTH, 2.8);
    board.slab(b, (a, up + 2.52, 0.), (z, up + 3.42, 0.05), FRAME);
    board.slab(b, (a + 0.05, up + 2.57, 0.05), (z - 0.05, up + 3.37, 0.056), BLACK);
    for i in 0..5 {
        let y = up + 2.7 + i as f32 * 0.14;
        let (p, q) = (a + 0.25 + chance(i) * 0.8, z - 0.25 - chance(i + 9) * 0.9);
        let line = Paint(GLOW, [0x2a7a58, 0x7a5a20, 0x2a7a58, 0x6a2018, 0x2a6a78][i as usize], 1.);
        board.slab(b, (p, y, 0.056), (q, y + 0.012, 0.06), line);
        for k in 0..5 {
            let s = p + (q - p) * (k as f32 + chance(i * 5 + k)) / 5.;
            board.slab(b, (s, y - 0.1 * chance(i + k), 0.056), (s + 0.012, y + 0.14 * chance(i * 2 + k), 0.06), line);
            let lamp = [0x46d08a, 0xe04a2a, 0xe0a030][(chance(i * 7 + k) * 2.99) as usize];
            board.slab(b, (s - 0.02, y - 0.014, 0.06), (s + 0.032, y + 0.026, 0.064), Paint(GLOW, lamp, 1.));
        }
    }
    // --- Switch cabinets along the wall to the lane ---
    let w = wall(SOUTH, HALL.0 + 0.3);
    for (i, x) in [-12.25, -9.7].into_iter().enumerate() {
        w.slab(b, (x - 0.26, up + 1.1, 0.), (x + 0.2, up + 1.8, 0.14), Paint(PLATE, 0x4e5450, 1.));
        w.slab(b, (x - 0.2, up + 1.5, 0.14), (x + 0.14, up + 1.72, 0.146), Paint(LEDS, 0x8fe0b0, 1.));
        w.rod(b, (x, up + 1.8, 0.07), (x, 7.7, 0.07), 0.03, 0x20242a);
        w.slab(b, (x - 0.12, up + 1.22, 0.14), (x + 0.02, up + 1.38, 0.17), if i == 0 { RED } else { YELLOW });
    }
    b.slab(V(-12.6, up + 0.003, 0.7), V(-9.7, up + 0.012, 1.95), Paint(CARPET, 0x2a2c2a, 1.));
}

/// The table top is worn, the legs are pipes.
fn table(b: &mut Builder, (low, high): (V, V), tint: u32) {
    let was = std::mem::replace(&mut b.fine, true);
    b.slab(V(low.0, high.1 - 0.035, low.2), high, Paint(PLASTER, tint, 0.7));
    b.slab(V(low.0 - 0.008, high.1 - 0.03, low.2 - 0.008), V(high.0 + 0.008, high.1 - 0.008, high.2 + 0.008), Paint(PLATE, 0x77756a, 0.8));
    for x in [low.0 + 0.07, high.0 - 0.07] {
        for z in [low.2 + 0.1, high.2 - 0.1] {
            b.rod(V(x, low.1, z), V(x, high.1 - 0.03, z), 0.02, PLATE, 0x5a5a54);
        }
        b.rod(V(x, 0.2, low.2 + 0.1), V(x, 0.2, high.2 - 0.1), 0.014, PLATE, 0x5a5a54);
    }
    b.fine = was;
}

fn canteen(b: &mut Builder) {
    let [_, e, _, s] = WORKS;
    let all = westside::canteen_fittings();
    // --- Counter with a warm shelf behind glass ---
    let (low, high) = all[0];
    b.slab(low, V(high.0, high.1 - 0.05, high.2), Paint(TILES, 0x5c6a60, 0.8));
    b.slab(V(low.0 - 0.02, high.1 - 0.05, low.2 - 0.06), high, Paint(PLATE, 0x82847c, 0.7));
    b.rod(V(low.0 + 0.1, 0.16, low.2 - 0.07), V(high.0 - 0.05, 0.16, low.2 - 0.07), 0.02, PLATE, 0x82847c);
    for x in [-14.45, -13.45] {
        b.rod(V(x, high.1, low.2 + 0.03), V(x, high.1 + 0.42, low.2 + 0.03), 0.012, PLATE, 0x82847c);
        b.rod(V(x, high.1, high.2 - 0.04), V(x, high.1 + 0.42, high.2 - 0.04), 0.012, PLATE, 0x82847c);
    }
    b.slab(V(-14.5, high.1 + 0.4, low.2), V(-13.4, high.1 + 0.44, high.2 - 0.02), Paint(PLATE, 0x82847c, 0.7));
    b.slab(V(-14.4, high.1 + 0.385, low.2 + 0.2), V(-13.5, high.1 + 0.4, low.2 + 0.26), Paint(GLOW, 0xe07028, 1.));
    for (i, x) in [-14.28, -13.95, -13.62].into_iter().enumerate() {
        b.slab(V(x - 0.14, high.1, low.2 + 0.08), V(x + 0.14, high.1 + 0.05, high.2 - 0.09), Paint(PLATE, 0x6a6c66, 0.7));
        // Dumplings, rice balls, and greens that have been warm since the last shift.
        // Some have been sold.
        let (z0, long) = (low.2 + 0.13, high.2 - 0.13 - low.2 - 0.13);
        for k in 0..15 {
            if chance(k * 3 + i as i32 * 17) < 0.3 {
                continue;
            }
            let r = |n: i32| chance(k * 7 + i as i32 * 31 + n) - 0.5;
            let q = V(x - 0.085 + 0.085 * (k % 3) as f32 + r(0) * 0.012, high.1 + 0.05, z0 + long * ((k / 3) as f32 + 0.5) / 5. + r(1) * 0.012);
            let size = [0.038, 0.034, 0.042][i];
            let tint = [0x8a6a42, 0x9a9686, 0x3f5228][i];
            b.round(q + Y * 0.02, V(0.09, 0.05, 0.09), PLASTER, |batch| {
                // A ball that has been put down, in three rings.
                for (y0, y1, a, c) in [(0., 0.016, 0.92, 1.), (0.016, 0.03, 1., 0.78), (0.03, 0.038, 0.78, 0.2)] {
                    tube(batch, q + Y * y0, q + Y * y1, size * a, size * c, tint, 9);
                }
            });
        }
    }
    // --- The board above it: three dishes, one of them crossed out ---
    let board = wall(NORTH, 14.2);
    board.slab(b, (-15.1, 2.4, -0.03), (-12.9, 3.2, 0.), Paint(WOOD, 0x3a2a1e, 1.));
    board.slab(b, (-15.05, 2.45, 0.), (-12.95, 3.15, 0.006), BLACK);
    for (i, (line, price)) in [("NOODLES", "4"), ("BROTH", "2"), ("ANY MEAT", "9")].into_iter().enumerate() {
        let y = 3.08 - i as f32 * 0.21;
        b.letters(board.at(-13.05, y, 0.01), X * -1., line, 0.018, if i == 2 { 0x4a4640 } else { 0xb8a888 });
        b.letters(board.at(-14.75, y, 0.01), X * -1., &format!("{price}.-"), 0.018, if i == 2 { 0x4a4640 } else { 0xd09a48 });
    }
    board.slab(b, (-14.9, 2.6, 0.012), (-13.05, 2.612, 0.014), Paint(GLOW, 0xa84030, 1.));
    for x in [-15., -13.] {
        b.rod(V(x, 3.2, 14.215), V(x, 3.7, 14.215), 0.008, PLATE, 0x2b3036);
    }
    // --- Stove, pots and hood ---
    let (low, high) = all[1];
    b.slab(low, high, Paint(PLATE, 0x5c5e58, 0.9));
    let f = wall(NORTH, low.2);
    for (a, z) in [(low.0 + 0.06, -14.05), (-13.95, high.0 - 0.06)] {
        f.slab(b, (a, 0.2, 0.), (z, 0.66, 0.025), Paint(PLATE, 0x3a3c3a, 0.8));
        f.slab(b, (a + 0.08, 0.32, 0.025), (z - 0.08, 0.56, 0.029), Paint(GLOW, 0x6a2c10, 1.));
        f.rod(b, (a + 0.06, 0.71, 0.05), (z - 0.06, 0.71, 0.05), 0.012, 0x9a9a90);
    }
    for i in 0..6 {
        f.rod(b, (low.0 + 0.2 + i as f32 * 0.28, 0.81, 0.), (low.0 + 0.2 + i as f32 * 0.28, 0.81, 0.04), 0.028, 0x1a1a1a);
    }
    for (i, x) in [-14.55, -14., -13.45].into_iter().enumerate() {
        let p = V(x, high.1, 16.4);
        b.rod(p, p + Y * 0.012, 0.17, PLATE, 0x161616);
        if i != 1 {
            b.rod(p + Y * 0.012, p + Y * 0.016, 0.13, GLOW, 0xb03a14);
        }
        if i != 2 {
            let r = if i == 0 { 0.1 } else { 0.19 };
            if i == 1 {
                b.rod(p + Y * 0.015, p + Y * 0.34, r, PLATE, 0x74766e);
                b.rod(p + Y * 0.34, p + Y * 0.355, r + 0.01, PLATE, 0x8a8c82);
                b.rod(p + Y * 0.35, p + Y * 0.4, 0.02, PLATE, 0x1a1a1a);
            }
        }
    }
    b.slab(V(-15., 2.12, 15.95), V(-13., 2.2, 16.7), Paint(PLATE, 0x6e706a, 0.8));
    b.slab(V(-14.8, 2.2, 16.1), V(-13.2, 2.42, 16.7), Paint(PLATE, 0x6e706a, 0.8));
    b.slab(V(-14.25, 2.42, 16.3), V(-13.75, 3.7, 16.7), Paint(PLATE, 0x5c5e58, 0.9));
    b.slab(V(-14.9, 2.105, 16.0), V(-13.1, 2.12, 16.06), Paint(GLOW, 0xc8a070, 1.));
    // White tiles where the fat goes, and a rail with ladles.
    let back = wall(NORTH, s - 0.3);
    back.slab(b, (-15.3, 0.9, 0.), (-12.4, 2.1, 0.015), Paint(TILES, 0x87887a, 0.7));
    back.rod(b, (-14.8, 1.75, 0.06), (-13.2, 1.75, 0.06), 0.01, 0x8a8a80);
    for (i, x) in [-14.7, -14.55, -14.3, -13.7, -13.5, -13.35].into_iter().enumerate() {
        let long = 0.18 + 0.08 * (i % 3) as f32;
        back.rod(b, (x, 1.74 - long, 0.07), (x, 1.74, 0.07), 0.007, 0x8a8a80);
        back.rod(b, (x, 1.72 - long, 0.09), (x, 1.72 - long, 0.05), 0.035, 0x6a6a62);
    }
    // --- Tables ---
    table(b, all[2], 0x6a3a2c);
    table(b, all[3], 0x3c5650);
    let (low, high) = all[4];
    b.slab(V(low.0, high.1 - 0.04, low.2), high, Paint(WOOD, 0x4a3424, 0.9));
    for z in [low.2 + 0.4, high.2 - 0.4] {
        b.rod(V(-7.05, 0.02, z), V(-7.05, high.1 - 0.04, z), 0.035, PLATE, 0x3a3c3a);
        b.rod(V(-7.05, 0., z), V(-7.05, 0.03, z), 0.2, PLATE, 0x3a3c3a);
    }
    // --- Walls and ceiling: a dark window to the street, beams, a fan that stands ---
    let east = wall(WEST, e - 0.3);
    panes(b, east, (13.98, 16.6), (2.1, 3.1), 0, 3);
    for x in [-12.6, -9.2] {
        b.slab(V(x - 0.09, 3.42, HALL.1), V(x + 0.09, 3.7, s - 0.3), RUST);
    }
    let hub = V(-11., 3.3, 13.4);
    b.rod(hub, V(hub.0, 3.7, hub.2), 0.018, PLATE, 0x3a3c3a);
    b.rod(hub - Y * 0.08, hub + Y * 0.06, 0.1, PLATE, 0x3a3c3a);
    for i in 0..4 {
        let (t, u) = (i as f32 * std::f32::consts::FRAC_PI_2 + 0.4).sin_cos();
        let d = V(u, 0., t);
        let side = V(-t, 0.12, u).unit();
        sheet(b, hub + d * 0.14 - side * 0.07, d * 0.55, side * 0.14, WOOD, 0x4a3626);
    }
    // Paper lanterns, one of them dead.
    for (x, z, live) in [(-12.1, 13.75, true), (-8.6, 13.4, true), (-9.9, 11.6, false)] {
        let p = V(x, 2.72, z);
        b.rod(p + Y * 0.2, V(x, 3.7, z), 0.005, PLATE, 0x15181c);
        b.round(p, V(0.36, 0.44, 0.36), if live { GLOW } else { PLASTER }, |batch| {
            let tint = 0x5a2c24;
            for (i, r) in [0.1, 0.155, 0.17, 0.155, 0.1].into_iter().enumerate() {
                let y = -0.19 + i as f32 * 0.078;
                let tint = if !live { tint } else { [0x4a1a0a, 0x7a2e12, 0x9a4018, 0x8a3814, 0x5a200c][i] };
                tube(batch, p + Y * y, p + Y * (y + 0.074), r, r, tint, 14);
            }
        });
        for (i, r) in [0.13, 0.166, 0.166, 0.13].into_iter().enumerate() {
            let y = -0.115 + i as f32 * 0.078;
            b.rod(p + Y * (y - 0.004), p + Y * (y + 0.004), r + 0.006, PLATE, 0x2a120a);
        }
        for y in [-0.2, 0.2] {
            b.rod(p + Y * (y - 0.015), p + Y * (y + 0.015), 0.09, PLATE, 0x15100e);
        }
    }
    b.neon("OPEN", V(-6.83, 2.62, 10.95), Z, 0.22, (0xff5030, 0xffa040));
}

fn wash_room(b: &mut Builder) {
    let [w0, _, _, s] = WORKS;
    let all = westside::canteen_fittings();
    // --- Tiles as high as people splash ---
    let north = wall(SOUTH, HALL.1);
    north.slab(b, (w0 + 0.3, 0.02, 0.), (-15.5, 2.12, 0.015), Paint(TILES, 0x74847a, 0.6));
    let west = wall(EAST, w0 + 0.3);
    west.slab(b, (HALL.1, 0.02, 0.), (11.75, 2.12, 0.015), Paint(TILES, 0x74847a, 0.6));
    north.slab(b, (w0 + 0.3, 2.12, 0.), (-15.5, 2.18, 0.03), Paint(TILES, 0x2f4a48, 0.6));
    // --- The trough ---
    let (low, high) = all[5];
    let steel = Paint(PLATE, 0x7a7e78, 0.7);
    b.slab(V(low.0, 0.6, low.2), V(high.0, 0.68, high.2), steel);
    b.slab(V(low.0, 0.68, high.2 - 0.04), high, steel);
    b.slab(V(low.0, 0.68, low.2), V(high.0, high.1, low.2 + 0.05), steel);
    for (a, z) in [(low.0, low.0 + 0.04), (high.0 - 0.04, high.0)] {
        b.slab(V(a, 0.68, low.2), V(z, high.1, high.2), steel);
    }
    b.slab(V(low.0 + 0.04, 0.683, low.2 + 0.05), V(high.0 - 0.04, 0.69, high.2 - 0.04), Paint(PLATE, 0x2c302e, 0.5));
    for x in [low.0 + 0.15, -18.25, high.0 - 0.15] {
        b.rod(V(x, 0., high.2 - 0.1), V(x, 0.6, high.2 - 0.1), 0.025, PLATE, 0x5c605a);
    }
    b.rod(V(-18.9, 0.03, low.2 + 0.25), V(-18.9, 0.6, low.2 + 0.25), 0.045, PLATE, 0x4a4c48);
    north.rod(b, (low.0, 1.16, 0.05), (high.0, 1.16, 0.05), 0.022, 0x8a6a48);
    north.rod(b, (low.0 + 0.1, 1.16, 0.05), (low.0 + 0.1, 3.7, 0.05), 0.022, 0x8a6a48);
    for i in 0..4 {
        let x = low.0 + 0.45 + i as f32 * 0.8;
        north.rod(b, (x, 1.16, 0.05), (x, 1.16, 0.22), 0.016, 0x9a988c);
        north.rod(b, (x, 1.17, 0.21), (x, 1.06, 0.21), 0.015, 0x9a988c);
        north.rod(b, (x - 0.05, 1.22, 0.1), (x + 0.05, 1.22, 0.1), 0.012, 0x9a988c);
        // A mirror each. The third one has been hit by somebody.
        north.slab(b, (x - 0.26, 1.36, 0.015), (x + 0.26, 2.02, 0.03), DARK);
        north.slab(b, (x - 0.24, 1.38, 0.03), (x + 0.24, 2., 0.034), Paint(PLATE, 0x8c9896, 0.15));
        if i == 2 {
            for (p, q) in [((-0.2, 1.5), (0.02, 1.72)), ((0.02, 1.72), (0.2, 1.62)), ((0.02, 1.72), (-0.03, 1.97)), ((0.02, 1.72), (0.13, 1.42))] {
                north.rod(b, (x + p.0, p.1, 0.034), (x + q.0, q.1, 0.034), 0.004, 0x15181a);
            }
        }
        north.slab(b, (x + 0.3, 1.3, 0.015), (x + 0.42, 1.32, 0.12), steel);
        north.slab(b, (x + 0.33, 1.32, 0.05), (x + 0.4, 1.36, 0.1), Paint(PLASTER, [0x8a9a7a, 0x9a7a6a, 0x7a8a9a, 0xa89a6a][i as usize], 0.7));
    }
    // --- Lockers, two of them open ---
    let (low, high) = all[6];
    let green = 0x3f5149;
    let w = wall(NORTH, low.2);
    b.slab(low + Y * 0.08, high, Paint(PLATE, 0x36453f, 1.));
    b.slab(V(low.0, 0., low.2 + 0.05), V(high.0, 0.08, high.2), BLACK);
    let n = 10;
    let step = (high.0 - low.0) / n as f32;
    for i in 0..n {
        let (a, z) = (low.0 + step * i as f32 + 0.012, low.0 + step * (i + 1) as f32 - 0.012);
        if i == 3 || i == 8 {
            w.slab(b, (a, 0.12, 0.), (z, 1.91, 0.004), BLACK);
            sheet(b, w.at(a, 0.12, 0.01), NORTH * (step - 0.03), Y * 1.79, PLATE, green);
            // What its owner left: a jacket on a hook, a picture.
            let hook = wall(NORTH, w.face + 0.055);
            curtain(b, hook, a + 0.09, step - 0.16, (0.78, 1.6), if i == 3 { 0x5a4a22 } else { 0x2c3a4a });
            w.rod(b, (a + 0.06, 1.6, 0.03), (z - 0.06, 1.6, 0.03), 0.008, 0x6a6a62);
            w.slab(b, (a + 0.04, 1.66, 0.004), (a + 0.16, 1.82, 0.008), CHALK);
            continue;
        }
        let tint = if i == 5 { 0x5a3a2c } else { green };
        w.slab(b, (a, 0.12, 0.), (z, 1.91, 0.018), Paint(PLATE, tint, 1.));
        for k in 0..4 {
            let y = 1.6 + k as f32 * 0.05;
            w.slab(b, (a + 0.1, y, 0.018), (z - 0.1, y + 0.014, 0.022), BLACK);
        }
        w.slab(b, (a + 0.05, 1., 0.018), (a + 0.08, 1.14, 0.04), Paint(PLATE, 0x82847c, 0.7));
        painted(b, w, (a + z) * 0.5, 1.5, 0.021, &format!("{}", 41 + i), 0.009, 0x9a9a86);
    }
    // --- Bench ---
    let (low, high) = all[7];
    for i in 0..3 {
        let z = low.2 + 0.01 + i as f32 * 0.135;
        b.slab(V(low.0, high.1 - 0.035, z), V(high.0, high.1, z + 0.11), Paint(WOOD, 0x5a4230, 0.9));
    }
    for x in [low.0 + 0.2, high.0 - 0.2] {
        b.slab(V(x - 0.02, 0., low.2 + 0.03), V(x + 0.02, high.1 - 0.035, high.2 - 0.03), DARK);
    }
    // Overalls on hooks beside the door, and the edge of the shelf above.
    west.slab(b, (14.0, 1.78, 0.), (15.9, 1.86, 0.03), Paint(WOOD, 0x4a3424, 1.));
    laundry(b, V(w0 + 0.4, 1.86, 13.85), V(w0 + 0.4, 1.86, 16.1), 14);
    b.slab(V(w0 + 0.3, 2.31, 14.36), V(-15.5, 2.46, 14.41), Paint(WOOD, 0x3f2d20, 1.));
    b.slab(V(-19.2, 0.016, 13.9), V(-18., 0.024, 14.5), Paint(CARPET, 0x3a4440, 1.));
    b.slab(V(-18.5, 3.44, HALL.1), V(-18.34, 3.7, s - 0.3), RUST);
}

fn dock(b: &mut Builder) {
    let [w0, e, n, _] = WORKS;
    // --- The container that never left ---
    let (low, high) = (V(w0 + 0.35, 0., -9.6), V(-16.2, 2.35, -7.5));
    let blue = Paint(RIBBED, 0x2f4a56, 1.);
    b.slab(low + V(0.05, 0.1, 0.05), high - V(0.05, 0.06, 0.05), blue);
    let post = Paint(PLATE, 0x263c46, 1.);
    for x in [low.0, high.0 - 0.13] {
        for z in [low.2, high.2 - 0.13] {
            b.slab(V(x, 0., z), V(x + 0.13, high.1, z + 0.13), post);
        }
        for y in [0.04, high.1 - 0.12] {
            b.slab(V(x, y, low.2), V(x + 0.12, y + 0.12, high.2), post);
        }
    }
    for z in [low.2, high.2 - 0.1] {
        for y in [0.04, high.1 - 0.12] {
            b.slab(V(low.0, y, z), V(high.0, y + 0.12, z + 0.1), post);
        }
    }
    let door = wall(EAST, high.0);
    for (a, z) in [(low.2 + 0.14, -8.56), (-8.54, high.2 - 0.14)] {
        door.slab(b, (a, 0.17, -0.06), (z, high.1 - 0.13, -0.01), Paint(PLATE, 0x35525e, 1.));
        for s in [a + 0.22, z - 0.22] {
            door.rod(b, (s, 0.1, 0.02), (s, high.1 - 0.06, 0.02), 0.017, 0x7a7a72);
            door.slab(b, (s - 0.02, 1., 0.02), (s + 0.28, 1.04, 0.045), Paint(PLATE, 0x7a7a72, 1.));
        }
    }
    let side = wall(NORTH, low.2);
    painted(b, side, -18.2, 1.75, 0.012, "KAIJIN", 0.075, 0x7c8a8c);
    painted(b, side, -17.2, 0.62, 0.012, "M 2164 07", 0.02, 0x7c8a8c);
    // --- Crates with battens, a tarpaulin half over them ---
    let (c, h) = (V(-14.6, 0., -15.6), 0.85);
    b.slab(c + V(-h + 0.03, 0.1, -h + 0.03), c + V(h - 0.03, 1.28, h - 0.03), Paint(WOOD, 0x5a4530, 1.));
    for s in [-1., 1.] {
        for y in [0.1, 0.66, 1.18] {
            b.slab(c + V(-h, y, s * (h - 0.015) - 0.02), c + V(h, y + 0.12, s * (h - 0.015) + 0.02), Paint(WOOD, 0x6a5238, 1.));
            b.slab(c + V(s * (h - 0.015) - 0.02, y, -h), c + V(s * (h - 0.015) + 0.02, y + 0.12, h), Paint(WOOD, 0x6a5238, 1.));
        }
        for t in [-1., 0., 1.] {
            b.slab(c + V(t * (h - 0.06) - 0.06, 0.02, s * (h - 0.01) - 0.02), c + V(t * (h - 0.06) + 0.06, 1.3, s * (h - 0.01) + 0.02), Paint(WOOD, 0x6a5238, 1.));
            b.slab(c + V(t * 0.7 - 0.1, 0., -h), c + V(t * 0.7 + 0.1, 0.1, h), Paint(WOOD, 0x4a3828, 1.));
        }
    }
    b.slab(c + V(-h, 1.28, -h), c + V(h, 1.3, h), Paint(WOOD, 0x5a4530, 1.));
    // --- Floor: where trucks stop ---
    for z in [-14.1, -10.7] {
        b.slab(V(w0 + 0.35, 0.03, z - 0.05), V(-15.2, 0.034, z + 0.05), Paint(CONCRETE, 0x8a7430, 1.));
    }
    b.slab(V(w0 + 0.1, 0.028, -14.1), V(w0 + 0.75, 0.04, -10.7), Paint(TREAD, 0x3c4042, 0.8));
    // --- Walls and ceiling ---
    let east = wall(WEST, -13.6);
    let south = wall(NORTH, -7.4);
    let north = wall(SOUTH, n + 0.3);
    for (w, s) in [(east, -16.4), (east, -11.2), (east, -8.35), (north, -19.8), (north, -15.8), (south, -15.8)] {
        pier(b, w, s, 0., 3.7);
    }
    for z in [CUT.0 + 0.04, CUT.1 - 0.04] {
        hazard(b, east, z, 0.05, (0.03, 1.35), 0.03);
    }
    east.slab(b, (CUT.0, 2.8, 0.), (CUT.1, 2.9, 0.05), DARK);
    east.text(b, (CUT.0 + CUT.1) * 0.5, 3.35, 0.05, "TO STREET", 0.032, 0x5fc890);
    shut(b, east, -15.25, 0.02, "", 0x4a3228, 0);
    pipes(b, north, (w0 + 0.4, -13.7), 3.3, 2, Some(-16.6));
    for x in [-18.6, -16., -14.] {
        b.slab(V(x - 0.1, 3.44, n + 0.3), V(x + 0.1, 3.7, -7.4), RUST);
    }
    let (side, u) = south.side(-14.6);
    stacks::junction(b, &side, u, 7);
    // --- The way through to the street ---
    let (a, z) = (-13.2, e - 0.4);
    for (w, x, number, mode) in [(wall(SOUTH, CUT.0), -12.3, "02", 0), (wall(SOUTH, CUT.0), -8.7, "04", 1), (wall(NORTH, CUT.1), -10.6, "03", 0)] {
        shut(b, w, x, 0.02, number, if mode == 1 { 0x4a3228 } else { 0x384844 }, mode);
    }
    for (w, y) in [(wall(SOUTH, CUT.0), 3.3), (wall(NORTH, CUT.1), 3.35)] {
        pipes(b, w, (a, z), y, 2, None);
        w.slab(b, (-13.6, 0., 0.), (e, 0.4, 0.03), STONE);
    }
    for x in [-11.6, -9., -7.4] {
        b.slab(V(x - 0.08, 3.5, CUT.0), V(x + 0.08, 3.7, CUT.1), RUST);
    }
    // --- Upstairs: curtains in the two rooms that are lived in, or were ---
    let up = DECK_UP;
    for (w, a, z, tint) in [(wall(NORTH, LANE.0 - 0.3), -12.55, -10.3, 0x5a2e26), (wall(WEST, BACK - 0.3), -14.15, -12.05, 0x38423c)] {
        w.rod(b, (a, up + 2.45, 0.1), (z, up + 2.45, 0.1), 0.014, 0x8a7a50);
        for (from, dir) in [(a, 1.), (z, -1.)] {
            curtain(b, w, from + dir * 0.02, dir * 0.5, (up + 0.72, up + 2.44), tint);
        }
    }
    // The candles that the neighbours keep lighting, in front of the photograph.
    for (x, z, h) in [(-12.18, -12.2, 0.13), (-12.1, -12.18, 0.06), (-12.19, -12.29, 0.04)] {
        let foot = V(x, up + 0.55, z);
        b.rod(foot, foot + Y * h, 0.017, PLASTER, 0xa89878);
        b.rod(foot, foot + Y * 0.006, 0.03, PLASTER, 0x9a8a6a);
        b.brick(foot + Y * (h + 0.016), V(0.008, 0.028, 0.008), Paint(GLOW, 0xffa040, 2.4));
    }
    // The keeper has papered one wall, and hung up his tools by size.
    let k = wall(WEST, BACK - 0.3);
    k.slab(b, (-6.7, up + 1.35, 0.), (-5.8, up + 1.37, 0.02), DARK);
}

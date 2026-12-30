//! Frames of windows: what holds the glass, and what is left when it is gone.
//!
//! Clean glass is invisible. What one sees of a window from across a room is the thing it
//! sits in, so every opening of glazing.rs gets one, in the style of its house: dark metal
//! with rubber seals in the tower, bronze around the penthouse, painted wood in the old
//! quarter, riveted iron in the works. Small parts are only drawn from nearby.
//!
//! Frames come from the level as it was built, not from the glass that is still there. They
//! are thin and only for the eye: nobody can bump into them and no shot is stopped, so
//! nothing here may stand where a pane was that one can climb through, except along its
//! edges and where two panes meet.
use super::fittings::{skin::*, Builder, Paint};
use super::*;
use crate::glazing::{self, House, Window};

/// Aluminium with a dark anodised skin, the metal of the tower.
const DARK: Paint = Paint(PLATE, 0x1f242a, 0.6);
const BLACK: Paint = Paint(PLATE, 0x121417, 0.75);
/// Rubber between metal and glass.
const SEAL: Paint = Paint(PLASTER, 0x08090a, 1.2);
const WHITE: Paint = Paint(PLASTER, 0x8c9598, 0.55);
const STEEL: Paint = Paint(PLATE, 0x6b757c, 0.4);
const BRONZE: Paint = Paint(PLATE, 0x4c3826, 0.5);
const VAULT: Paint = Paint(PLATE, 0x3a434b, 0.7);
/// The iron of the works has been painted many times.
const IRON: Paint = Paint(PLATE, 0x2c3836, 1.1);
const RUST: Paint = Paint(PLATE, 0x4b3427, 1.2);
/// Paint on old wood.
const WOODS: [u32; 5] = [0x3f4c44, 0x5a4a3a, 0x6a675c, 0x4a2e2a, 0x33424a];

fn chance(i: i32) -> f32 {
    ((i as f32 * 27.17).sin() * 3911.3).fract().abs()
}

/// How far the frame reaches over the edge of a pane, in metres: what is left of the glass
/// in there after it broke cannot be seen.
pub(super) fn cover(house: House) -> f32 {
    match house {
        House::Tower | House::Lab => 0.063,
        House::Archive => 0.07,
        House::Crown | House::Board => 0.04,
        House::Deck => 0.02,
        House::Gate => 0.008,
        House::Roof | House::Works => 0.06,
        House::Office => 0.045,
        House::Shop | House::Flat | House::Station => 0.055,
    }
}

/// A window with coordinates of its own: along the opening and up from its middle, and out
/// from the glass towards its front.
struct Hole<'a>(&'a Window);
type Spot = (f32, f32, f32);
impl Hole<'_> {
    fn at(&self, (x, y, d): Spot) -> V {
        let s = self.0.sheet;
        s.p + s.u * x + s.v * y + s.n * d
    }
    /// A bar from one corner to the opposite one.
    fn bar(&self, b: &mut Builder, from: Spot, to: Spot, paint: Paint) {
        let (p, q) = (self.at(from), self.at(to));
        let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2));
        b.slab(low, low + (q - p).abs(), paint);
    }
    /// Four bars along the edges, from `inner.0` to `inner.1` metres inside of them.
    fn ring(&self, b: &mut Builder, inner: (f32, f32), (back, front): (f32, f32), paint: Paint) {
        let (w, h) = (self.0.sheet.w, self.0.sheet.h);
        for s in [-1f32, 1.] {
            self.bar(b, (s * (w - inner.0), inner.0 - h, back), (s * (w - inner.1), h - inner.0, front), paint);
            self.bar(b, (inner.1 - w, s * (h - inner.0), back), (w - inner.1, s * (h - inner.1), front), paint);
        }
    }
    /// Where two panes meet, along the opening.
    fn joints(&self) -> Vec<f32> {
        let s = self.0.sheet;
        let l = level();
        let mut all: Vec<f32> = self.0.panes.iter().map(|i| (l.w[*i].p - s.p).dot(s.u) + l.w[*i].h.dot(s.u)).collect();
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        all.retain(|x| *x < s.w - 0.05);
        all
    }
    /// A post at every joint, with a seal on both sides.
    fn posts(&self, b: &mut Builder, half: f32, deep: f32, inner: f32, paint: Paint) {
        let h = self.0.sheet.h - inner;
        for x in self.joints() {
            self.bar(b, (x - half, -h, -deep), (x + half, h, deep), paint);
        }
    }
    /// Black rubber along the glass: `inner` is where the metal ends, `half` half a post.
    fn seals(&self, b: &mut Builder, inner: f32, half: Option<f32>) {
        const WIDE: f32 = 0.008;
        const DEEP: f32 = 0.022;
        b.fine = true;
        self.ring(b, (inner, inner + WIDE), (-DEEP, DEEP), SEAL);
        if let Some(half) = half {
            let h = self.0.sheet.h - inner - WIDE;
            for x in self.joints() {
                for s in [-1f32, 1.] {
                    self.bar(b, (x + s * half, -h, -DEEP), (x + s * (half + WIDE), h, DEEP), SEAL);
                }
            }
        }
        b.fine = false;
    }
    /// The side where it rains, as a sign, and how far the wall reaches there.
    fn outside(&self) -> Option<(f32, f32)> {
        let w = self.0;
        if w.rain.1 > w.rain.0 {
            Some((1., w.deep.1))
        } else {
            (w.rain.0 > 0.).then_some((-1., w.deep.0))
        }
    }
    /// A board on the wall below the glass, from the frame to a little over the edge.
    fn sill(&self, b: &mut Builder, side: f32, from: f32, over: f32, thick: f32, paint: Paint) {
        let s = self.0.sheet;
        let deep = if side > 0. { self.0.deep.1 } else { self.0.deep.0 };
        self.bar(b, (-s.w, -s.h, side * from), (s.w, thick - s.h, side * deep), paint);
        self.bar(b, (-s.w - 0.035, -s.h - 0.03, side * deep), (s.w + 0.035, thick - s.h, side * (deep + over)), paint);
    }
    /// Heads of rivets or screws along all four edges, `inner` metres inside of them.
    fn heads(&self, b: &mut Builder, inner: f32, every: f32, deep: f32, r: f32, tint: u32) {
        let (w, h) = (self.0.sheet.w - inner, self.0.sheet.h - inner);
        b.fine = true;
        let mut put = |x: f32, y: f32| {
            for s in [-1f32, 1.] {
                b.rod(self.at((x, y, s * deep)), self.at((x, y, s * (deep + 0.006))), r, PLATE, tint);
            }
        };
        let (m, n) = ((w * 2. / every).ceil() as i32, (h * 2. / every).ceil() as i32);
        for i in 0..=m {
            let x = -w + w * 2. * i as f32 / m as f32;
            put(x, -h);
            put(x, h);
        }
        for i in 1..n {
            let y = -h + h * 2. * i as f32 / n as f32;
            put(-w, y);
            put(w, y);
        }
        b.fine = false;
    }
}

pub(super) fn build(b: &mut Builder) {
    let was = b.fine;
    b.fine = false;
    for (i, w) in glazing::windows().iter().enumerate() {
        let hole = Hole(w);
        match w.house {
            House::Tower => tower(b, &hole),
            House::Office => {
                hole.ring(b, (0., 0.036), (-0.05, 0.05), BLACK);
                hole.posts(b, 0.02, 0.05, 0.036, BLACK);
                hole.seals(b, 0.036, Some(0.02));
                hole.sill(b, 1., 0.05, 0.02, 0.022, BLACK);
                hole.sill(b, -1., 0.05, 0.02, 0.022, BLACK);
            }
            House::Lab => {
                hole.ring(b, (0., 0.035), (-0.07, 0.07), WHITE);
                hole.ring(b, (0.035, 0.055), (-0.045, 0.045), STEEL);
                hole.posts(b, 0.026, 0.055, 0.055, WHITE);
                hole.seals(b, 0.055, Some(0.026));
                hole.sill(b, 1., 0.07, 0.05, 0.02, STEEL);
                hole.sill(b, -1., 0.07, 0.05, 0.02, STEEL);
            }
            House::Archive => vault(b, &hole),
            House::Board | House::Crown => crown(b, &hole),
            House::Deck => deck(b, &hole),
            // Only an edge of steel, so that nobody runs into them.
            House::Gate => hole.ring(b, (0., 0.008), (-0.01, 0.01), STEEL),
            House::Roof => {
                hole.ring(b, (0., 0.052), (-0.05, 0.066), VAULT);
                hole.seals(b, 0.052, None);
                hole.heads(b, 0.026, 0.35, 0.066, 0.009, 0x59626a);
            }
            House::Works => works(b, &hole),
            House::Shop | House::Flat => wooden(b, &hole, i as i32),
            House::Station => {
                hole.ring(b, (0., 0.047), (-0.042, 0.042), RUST);
                hole.posts(b, 0.024, 0.042, 0.047, RUST);
                hole.seals(b, 0.047, Some(0.024));
                hole.heads(b, 0.024, 0.24, 0.042, 0.008, 0x5d5148);
                hole.sill(b, 1., 0.042, 0.06, 0.025, RUST);
                hole.sill(b, -1., 0.042, 0.02, 0.025, RUST);
            }
        }
    }
    b.fine = was;
}

/// The outer walls of the tower: a deep profile with a cap towards the wall, rubber, a tin
/// sill where the rain runs off, and inside a board in the taste of the storey.
fn tower(b: &mut Builder, hole: &Hole) {
    const INNER: f32 = 0.055;
    let s = hole.0.sheet;
    hole.ring(b, (0., 0.034), (-0.075, 0.075), DARK);
    hole.ring(b, (0.034, INNER), (-0.05, 0.05), DARK);
    hole.posts(b, 0.03, 0.05, INNER, DARK);
    for x in hole.joints() {
        // The cap is narrower than the post. It catches the light from the side.
        for side in [-1f32, 1.] {
            hole.bar(b, (x - 0.018, 0.034 - s.h, side * 0.05), (x + 0.018, s.h - 0.034, side * 0.075), DARK);
        }
    }
    hole.seals(b, INNER, Some(0.03));
    let Some((out, deep)) = hole.outside() else { return };
    hole.sill(b, out, 0.075, 0.055, 0.018, DARK);
    // Drops would run back along the lintel without this edge.
    hole.bar(b, (-s.w - 0.035, s.h, out * deep), (s.w + 0.035, s.h + 0.03, out * (deep + 0.035)), DARK);
    let board = match level::FLOOR.iter().rposition(|f| s.p.1 > *f) {
        Some(0) => Paint(MARBLE, 0x3a3d42, 0.5),
        Some(2) => STEEL,
        Some(3) => VAULT,
        Some(4) => Paint(WOOD, 0x5a3f2a, 0.7),
        _ => Paint(PLASTER, 0x6d7276, 0.6),
    };
    hole.sill(b, -out, 0.075, 0.03, 0.026, board);
}

/// The archive guards what people remember. Its windows are bolted into the wall.
fn vault(b: &mut Builder, hole: &Hole) {
    let w = hole.0;
    let (back, front) = (w.deep.0, w.deep.1);
    hole.ring(b, (0., 0.062), (-0.06, 0.06), VAULT);
    hole.seals(b, 0.062, None);
    // Plates on both faces of the wall, half over the wall and half over the frame.
    for (d, side) in [(front, 1f32), (back, -1.)] {
        hole.ring(b, (-0.09, 0.02), if side > 0. { (d, d + 0.014) } else { (-d - 0.014, -d) }, VAULT);
    }
    b.fine = true;
    let (x1, y1) = (w.sheet.w + 0.045, w.sheet.h + 0.045);
    for (d, side) in [(front + 0.014, 1f32), (back + 0.014, -1.)] {
        let mut bolt = |x: f32, y: f32| b.rod(hole.at((x, y, side * d)), hole.at((x, y, side * (d + 0.012))), 0.016, PLATE, 0x6d767d);
        for i in 0..=8 {
            let x = x1 * (i as f32 / 4. - 1.);
            bolt(x, -y1);
            bolt(x, y1);
        }
        for i in 1..7 {
            let y = y1 * (i as f32 / 3.5 - 1.);
            bolt(-x1, y);
            bolt(x1, y);
        }
    }
    b.fine = false;
}

/// Around the penthouse and the board room the glass stands edge to edge in a thin bronze
/// channel. Small clamps hold the panes at the top and at the bottom of every joint.
fn crown(b: &mut Builder, hole: &Hole) {
    let h = hole.0.sheet.h;
    hole.ring(b, (0., 0.032), (-0.04, 0.04), BRONZE);
    hole.seals(b, 0.032, None);
    for x in hole.joints() {
        for y in [-1f32, 1.] {
            hole.bar(b, (x - 0.075, y * (h - 0.032), -0.03), (x + 0.075, y * (h - 0.125), 0.03), BRONZE);
            b.fine = true;
            for (dx, side) in [(-0.045, -1f32), (0.045, -1.), (-0.045, 1.), (0.045, 1.)] {
                b.rod(hole.at((x + dx, y * (h - 0.08), side * 0.03)), hole.at((x + dx, y * (h - 0.08), side * 0.036)), 0.011, PLATE, 0x8a7458);
            }
            b.fine = false;
        }
    }
    if hole.0.house == House::Crown {
        if let Some((out, _)) = hole.outside() {
            hole.sill(b, out, 0.04, 0.05, 0.016, BRONZE);
        }
    }
}

/// The floor of the penthouse rests on a grid of steel, one beam under every joint.
fn deck(b: &mut Builder, hole: &Hole) {
    let s = hole.0.sheet;
    let l = level();
    let lines = |axis: V, half: f32| {
        let mut all = vec![-half, half];
        all.extend(hole.0.panes.iter().map(|i| (l.w[*i].p - s.p).dot(axis) + l.w[*i].h.dot(axis)));
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        all
    };
    let (xs, ys) = (lines(s.u, s.w), lines(s.v, s.h));
    // Below the glass: two flanges and a web. On top: a strip that ends level with it.
    const BELOW: f32 = -0.062;
    let edge = |x: f32, half: f32, wide: f32| (x - if x <= -half + 0.01 { 0. } else { wide }, x + if x >= half - 0.01 { 0. } else { wide });
    for x in &xs {
        for (wide, top, low) in [(0.055, BELOW, BELOW - 0.014), (0.007, BELOW - 0.014, BELOW - 0.15), (0.055, BELOW - 0.15, BELOW - 0.164)] {
            let (a, z) = edge(*x, s.w, wide);
            hole.bar(b, (a, -s.h, low), (z, s.h, top), VAULT);
        }
        let (a, z) = edge(*x, s.w, 0.016);
        hole.bar(b, (a, -s.h, 0.03), (z, s.h, 0.0592), STEEL);
    }
    for y in &ys {
        for i in 1..xs.len() {
            for (wide, top, low) in [(0.055, BELOW, BELOW - 0.014), (0.007, BELOW - 0.014, BELOW - 0.15), (0.055, BELOW - 0.15, BELOW - 0.164)] {
                let (a, z) = edge(*y, s.h, wide);
                hole.bar(b, (xs[i - 1] + 0.055, a, low), (xs[i] - 0.055, z, top), VAULT);
            }
            let (a, z) = edge(*y, s.h, 0.016);
            hole.bar(b, (xs[i - 1] + 0.016, a, 0.03), (xs[i] - 0.016, z, 0.0592), STEEL);
        }
    }
}

/// Angle iron on both sides of the glass, held by rivets.
fn works(b: &mut Builder, hole: &Hole) {
    for (back, front) in [(0.012, 0.03), (-0.03, -0.012)] {
        hole.ring(b, (0.015, 0.058), (back, front), IRON);
    }
    hole.ring(b, (0., 0.024), (-0.05, 0.05), IRON);
    hole.posts(b, 0.022, 0.03, 0.058, IRON);
    hole.heads(b, 0.04, 0.17, 0.03, 0.0085, 0x46524f);
}

/// Shops and flats: painted wood with putty, repaired more often than cleaned.
fn wooden(b: &mut Builder, hole: &Hole, seed: i32) {
    let s = hole.0.sheet;
    let tint = WOODS[(chance(seed) * 4.99) as usize];
    let paint = Paint(PLASTER, tint, 0.85);
    // Wood shows where hands have been for a hundred years.
    let worn = Paint(WOOD, 0x4d3b2b, 1.);
    hole.ring(b, (0., 0.047), (-0.035, 0.035), paint);
    hole.posts(b, 0.024, 0.035, 0.047, paint);
    b.fine = true;
    hole.ring(b, (0.047, 0.055), (-0.014, 0.014), Paint(PLASTER, 0x6f6a5c, 1.2));
    b.fine = false;
    match hole.outside() {
        Some((out, _)) => {
            hole.sill(b, -out, 0.035, 0.05, 0.028, worn);
            hole.sill(b, out, 0.035, 0.045, 0.02, Paint(CONCRETE, 0x4d4b45, 1.));
            if hole.0.house == House::Flat {
                // The handle of the casement, on the inside.
                b.fine = true;
                let (x, y, d) = (s.w - 0.024, -0.1, -out * 0.035);
                b.rod(hole.at((x, y, d)), hole.at((x, y, d - out * 0.028)), 0.008, PLATE, 0x8a8478);
                b.rod(hole.at((x, y, d - out * 0.028)), hole.at((x, y - 0.1, d - out * 0.034)), 0.007, PLATE, 0x8a8478);
                b.fine = false;
            }
        }
        None => {
            hole.sill(b, 1., 0.035, 0.03, 0.024, worn);
            hole.sill(b, -1., 0.035, 0.03, 0.024, worn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All boxes of the frames, as the light sees them.
    fn boxes() -> Vec<Block> {
        let mut b = Builder::new(&[]);
        build(&mut b);
        b.solids_for_light.iter().map(|s| Block { p: (s.low + s.high) * 0.5, h: (s.high - s.low) * 0.5, ..Block::GONE }).collect()
    }

    #[test]
    fn frames_leave_the_way_through_a_broken_pane_free() {
        // Whoever can climb or shoot through a pane must not see a bar in front of it.
        let all = boxes();
        for w in glazing::windows() {
            for &i in &w.panes {
                let s = glazing::sheet(&level().w[i]);
                let half = s.n.abs() * 0.5 + s.u.abs() * (s.w - 0.13) + s.v.abs() * (s.h - 0.13);
                let way = Block { p: s.p, h: half, ..Block::GONE };
                assert!(!all.iter().any(|b| way.overlaps(*b)), "something stands in front of the pane at {:?} of {:?}", s.p, w.house);
            }
        }
    }

    #[test]
    fn frames_do_not_reach_into_the_room() {
        // Nobody bumps into them, so nobody may expect to.
        let all = boxes();
        for b in &all {
            let gap = |w: &Window| {
                let (s, d) = (w.sheet, b.p - w.sheet.p);
                let over = |axis: V, half: f32| (d.dot(axis).abs() + b.h.dot(axis.abs()) - half).max(0.);
                let front = d.dot(s.n) + b.h.dot(s.n.abs()) - w.deep.1;
                let back = b.h.dot(s.n.abs()) - d.dot(s.n) - w.deep.0;
                over(s.u, s.w).max(over(s.v, s.h)).max(front).max(back)
            };
            let least = glazing::windows().iter().map(gap).fold(f32::MAX, f32::min);
            assert!(least < 0.1, "a part of a frame at {:?} reaches {least:.3} m out of its wall", b.p);
        }
    }

    #[test]
    fn every_opening_has_a_frame_on_all_sides() {
        let all = boxes();
        for w in glazing::windows() {
            let s = w.sheet;
            for (x, y) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                let at = s.p + s.u * (x * (s.w - 0.01)) + s.v * (y * (s.h - 0.01));
                let near = Block { p: at, h: V(0.03, 0.03, 0.03) + s.n.abs() * 0.1, ..Block::GONE };
                assert!(all.iter().any(|b| near.overlaps(*b)), "no frame at {at:?} of {:?}", w.house);
            }
        }
    }
}

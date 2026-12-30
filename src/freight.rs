//! The crates that Impulse throws about: planks on battens, iron on the corners, a rope to
//! carry them by, and words sprayed on through a stencil.
//!
//! Such a crate is as wide as `physics::BOX` says and built once around its middle. hall.rs
//! moves it to wherever somebody has pushed it, and lights it with the lamps of that place.
//! There is a second one without nails and flaking paint, for those that are farther away.
use super::*;
use backstreet::darker;
use fittings::{skin::*, Paint};
use mesh::{cross, emit, milled, tube};

const IRON: Paint = Paint(PLATE, 0x4b4039, 1.1);
const STRAP: Paint = Paint(PLATE, 0x5d6062, 0.75);
const ROPE: u32 = 0x6b5f47;

struct Maker<'a> {
    b: &'a mut Batch,
    /// 0 out in the rain, 1 below a roof.
    shade: f32,
}
impl Maker<'_> {
    /// A box. If `round` is not 0, its edges have been knocked off by that much.
    fn piece(&mut self, mid: V, size: V, round: f32, Paint(skin, tint, gloss): Paint) {
        self.b.tex(skin, self.shade, 0.);
        let first = self.b.count();
        if round > 0. {
            milled(self.b, mid, size, round, tint);
        } else {
            self.b.color(tint, 1.);
            box_faces(self.b, mid, size);
        }
        self.b.gloss(first, gloss);
    }
    /// Something flat with the normal `out`, from a corner along two edges.
    fn patch(&mut self, p: V, u: V, v: V, out: V, Paint(skin, tint, gloss): Paint) {
        self.b.tex(skin, self.shade, 0.);
        self.b.color(tint, gloss);
        self.b.normal(out.0, out.1, out.2);
        self.b.quad(p, u, v);
    }
}

/// One side of the crate: which way it looks, and what is on the right of whoever looks at it.
#[derive(Clone, Copy)]
struct Side(V, V);
impl Side {
    fn at(self, u: f32, y: f32, d: f32) -> V {
        self.1 * u + Y * y + self.0 * d
    }
    fn size(self, u: f32, y: f32, d: f32) -> V {
        self.1.abs() * u + Y * y + self.0.abs() * d
    }
}

/// Grey where the sun was, nearly black where the street splashes.
fn wood(seed: i32, y: f32) -> Paint {
    let tint = [0x6d5743, 0x5c4937, 0x76634e, 0x534436, 0x685a49, 0x7a6046][(rand(seed * 5 + 3) * 5.99) as usize];
    let wet = 0.60 + 0.40 * ((y + 0.52) / 0.45).clamp(0., 1.);
    Paint(WOOD, darker(tint, wet * (0.84 + 0.26 * rand(seed * 3 + 1))), 1.)
}

/// From this many metres on nobody counts the nails.
pub(super) const NEAR: f32 = 8.;

/// Its shadow, and what a puddle shows of it.
pub(super) fn outline(b: &mut Batch) {
    let m = &mut Maker { b, shade: 1. };
    m.piece(Y * 0.013, V(1.075, 1.05, 1.075), 0., Paint(WOOD, 0x4c3d2e, 1.));
    for x in [-0.44, 0.02, 0.45] {
        m.piece(V(x, -0.505, 0.), V(0.092, 0.09, 1.06), 0., Paint(WOOD, 0x3a2f24, 1.));
    }
}

const NORTH: V = V(0., 0., -1.);
const WEST: V = V(-1., 0., 0.);
const SIDES: [Side; 4] = [Side(Z, X), Side(X, NORTH), Side(NORTH, WEST), Side(WEST, Z)];
/// A near crate has six parts: four sides, the lid, and what is inside and below. The first
/// one that looks at `eye` (seen from the middle of the crate) hides most of the others, so
/// it is drawn first: whatever is hidden then costs nothing.
pub(super) fn order(eye: V) -> [usize; 6] {
    let faces = |k: usize| match k {
        0..=3 => eye.dot(SIDES[k].0),
        4 => eye.1,
        _ => f32::MIN,
    };
    let mut all = [0, 1, 2, 3, 4, 5];
    all.sort_by(|&a, &b| faces(b).total_cmp(&faces(a)));
    all
}
/// All of it, for a crate that is farther away.
pub(super) fn far(b: &mut Batch, shade: f32) {
    [0, 1, 2, 3, 4, 5].into_iter().for_each(|k| part(b, shade, false, k));
}

pub(super) fn part(b: &mut Batch, shade: f32, near: bool, which: usize) {
    let m = &mut Maker { b, shade };
    // Edges knocked off by `r`, as far as one can see that.
    let edge = |r: f32| if near { r } else { 0. };
    const ROWS: i32 = 7;
    const TALL: f32 = 0.941 / ROWS as f32;
    let row = |k: i32| -0.436 + (k as f32 + 0.5) * TALL;
    match which {
        0..=3 => {
            let (i, side) = (which, SIDES[which]);
            let (seed, front) = (i as i32 * 40, i % 2 == 0);
            let half = if front { 0.514 } else { 0.494 };
            // The battens. Those of front and back reach around the corner.
            let (post, wide) = if front { (0.4945, 0.089) } else { (0.470, 0.088) };
            for s in [-1., 1.] {
                m.piece(side.at(s * post, 0.0345, 0.527), side.size(wide, 0.941, 0.024), edge(0.005), wood(seed + 21 + s as i32, 0.1));
            }
            for (j, y) in [(0, -0.391), (1, 0.460)] {
                m.piece(side.at(0., y, 0.526), side.size(2. * post - wide - 0.004, 0.086, 0.022), edge(0.005), wood(seed + 25 + j, y));
            }
            if front {
                // A brace from corner to corner.
                let lean = if i == 0 { 1. } else { -1. };
                let (p, q) = (side.at(-lean * 0.405, -0.335, 0.526), side.at(lean * 0.405, 0.405, 0.526));
                let (a, up) = ((q - p) * 0.5, cross(side.0, (q - p).unit()));
                let Paint(skin, tint, gloss) = wood(seed + 29, 0.1);
                m.b.tex(skin, m.shade, 0.);
                m.b.color(tint, gloss);
                let mid = (p + q) * 0.5;
                for (u, v, n) in [(a, up * 0.042, side.0 * 0.011), (up * 0.042, side.0 * 0.011, a), (side.0 * 0.011, a, up * 0.042)] {
                    for s in [1., -1.] {
                        let out = n.unit() * s;
                        m.b.normal(out.0, out.1, out.2);
                        m.b.quad(mid + n * s - u - v, u * 2., v * 2.);
                    }
                }
            }
            // Nails: two through every plank into every post, some of them rusted away.
            for s in [-1., 1.] {
                for k in 0..if near { ROWS } else { 0 } {
                    for j in [-1., 1.] {
                        let r = |t: i32| rand(seed + k * 11 + j as i32 * 3 + s as i32 * 17 + t);
                        if r(0) > 0.12 {
                            let p = side.at(s * (post + 0.012 * (r(1) - 0.5)) - 0.004, row(k) + j * 0.034, 0.5396);
                            m.patch(p, side.1 * 0.0085, Y * 0.0085, side.0, Paint(PLATE, if r(2) < 0.6 { 0x2c1a12 } else { 0x77736a }, 0.8));
                        }
                    }
                }
            }
            // Iron on the corners, with a dent or two.
            for s in [-1., 1.] {
                for y in [-0.392, 0.461] {
                    let edge = if front { 0.5395 } else { 0.514 };
                    m.piece(side.at(s * (edge - 0.043), y, 0.5404), side.size(0.086, 0.088, 0.003), 0., IRON);
                    for (du, dy) in [(0.018, 0.022), (0.018, -0.022), (0.062, 0.)].into_iter().take(if near { 3 } else { 0 }) {
                        let p = side.at(s * (edge - du) - 0.005, y + dy - 0.005, 0.5424);
                        m.patch(p, side.1 * 0.010, Y * 0.010, side.0, Paint(PLATE, 0x8a867c, 0.6));
                    }
                }
            }
            if front {
                // Two bands of steel around everything, pulled tight with a buckle.
                for x in [-0.185, 0.172] {
                    m.piece(side.at(x, 0.034, 0.5412), side.size(0.019, 0.985, 0.0016), 0., STRAP);
                    m.piece(side.at(x, 0.235 + 0.09 * x, 0.5430), side.size(0.030, 0.046, 0.0050), 0., STRAP);
                }
            } else {
                // A loop of rope through two holes.
                let y = row(4) + 0.02;
                for s in [-1., 1.] {
                    if near {
                        let p = side.at(s * 0.115, y, 0.5165);
                        m.b.tex(PLATE, m.shade, 0.);
                        tube(m.b, p, p + side.0 * 0.001, 0.021, 0.021, 0x0a0908, 12);
                        m.b.tex(CARPET, m.shade, 0.);
                        m.b.color(darker(ROPE, 0.8), 1.);
                        slender::stick(m.b, p + side.0 * -0.002, p + side.0 * 0.014, (0.0125, 0.0125), 8);
                    }
                }
                let at = |k: i32| {
                    let t = k as f32 / 8. * 2. - 1.;
                    side.at(0.115 * t, y - 0.105 * (1. - t * t), 0.527 + 0.007 * (1. - t.powi(4)))
                };
                m.b.tex(CARPET, m.shade, 0.);
                m.b.color(darker(ROPE, 0.94), 1.);
                slender::hose(m.b, 8, &at, side.0, (0.0105, if near { 7 } else { 4 }), false);
            }
            // What the forwarder had to say about it.
            let words: &[(&str, f32, i32, f32)] = match i {
                0 => &[("VNS / 09", -0.415, 5, 0.0125), ("KEEP DRY", -0.02, 1, 0.0088)],
                1 => &[("^^", -0.38, 5, 0.0125), ("^^", 0.21, 5, 0.0125)],
                2 => &[("LOT 2187", -0.03, 5, 0.0108), ("KEEP DRY", -0.40, 1, 0.0088)],
                _ => &[("^^", -0.38, 5, 0.0125), ("VNS", 0.18, 5, 0.0125)],
            };
            for &(text, u, k, size) in words {
                let (_, strokes) = signwriter::strokes(text, size, 0x15120f, 0.45, if near { 2 } else { 1 }, seed + k);
                m.b.tex(WOOD, m.shade, 0.);
                m.b.normal(side.0 .0, side.0 .1, side.0 .2);
                for three in strokes {
                    for j in [0, 1, 2, 2] {
                        let (p, tint) = three[j];
                        m.b.color(tint, 1.);
                        emit(m.b, side.at(u + p.0, row(k) - 3.5 * size + p.1, 0.5186), side.0);
                    }
                }
            }
            if i % 3 == 0 {
                // The delivery note in its pocket, stuck on a little askew.
                let tilt = (side.1 + Y * 0.05).unit();
                let up = cross(side.0, tilt);
                let p = side.at(if i == 0 { 0.235 } else { -0.085 }, if i == 0 { -0.045 } else { -0.20 }, 0.5184);
                m.patch(p, tilt * 0.172, up * 0.120, side.0, Paint(PLASTER, 0x8f8b7c, 0.5));
                for (x, y, w, h) in [(0.010, 0.092, 0.09, 0.012), (0.010, 0.076, 0.12, 0.006), (0.010, 0.064, 0.07, 0.006)] {
                    m.patch(p + tilt * x + up * y + side.0 * 0.0006, tilt * w, up * h, side.0, Paint(PLASTER, 0x24221f, 0.6));
                }
                let mut x = 0.012;
                for j in 0..if near { 19 } else { 0 } {
                    let w = 0.0022 + 0.0046 * rand(j * 3 + seed);
                    m.patch(p + tilt * x + up * 0.010 + side.0 * 0.0006, tilt * w, up * 0.044, side.0, Paint(PLASTER, 0x1b1a18, 0.6));
                    x += w + 0.0022 + 0.003 * rand(j * 5 + seed);
                }
            }
            // The planks come last, since all of that hides a good part of them.
            for k in 0..ROWS {
                let r = |j: i32| rand(seed + k * 7 + j) - 0.5;
                let (y, d) = (row(k) + 0.004 * r(0), 0.505 + 0.005 * r(1));
                // One plank gave way when somebody was in a hurry.
                let (a, z) = if i == 2 && k == 4 { (-half, 0.05) } else { (-half, half) };
                m.piece(side.at((a + z) * 0.5, y, d), side.size(z - a, TALL - 0.007 - 0.004 * r(2).abs(), 0.020), edge(0.0035), wood(seed + k, y));
                if z < half && near {
                    for j in 0..5 {
                        let long = 0.02 + 0.07 * rand(seed + j * 3);
                        m.piece(side.at(z + long * 0.5, y - 0.046 + 0.023 * j as f32, d), side.size(long, 0.018, 0.012), 0., Paint(WOOD, 0x8a6d4c, 1.));
                    }
                }
            }
        }
        4 => {
            // The lid. One of its boards is new.
            for k in 0..7 {
                let z = -0.462 + 0.154 * k as f32;
                let Paint(skin, tint, gloss) = wood(k + 230, 0.5);
                m.piece(V(0.004 * (rand(k) - 0.5), 0.518, z), V(1.078, 0.022, 0.149), edge(0.004), Paint(skin, if k == 4 { 0x8f7350 } else { tint }, gloss));
            }
            for (i, x) in [-0.38, 0.385].into_iter().enumerate() {
                m.piece(V(x, 0.538, 0.), V(0.092, 0.018, 1.05), edge(0.005), wood(i as i32 + 240, 0.5));
                for k in 0..if near { 14 } else { 0 } {
                    let p = V(x - 0.024 + 0.040 * (k % 2) as f32, 0.5474, -0.462 + 0.154 * (k / 2) as f32);
                    m.patch(p, V(0., 0., 0.0085), V(0.0085, 0., 0.), Y, Paint(PLATE, if k % 5 == 0 { 0x77736a } else { 0x2c1a12 }, 0.8));
                }
            }
            for x in [-0.185, 0.172] {
                m.piece(V(x, 0.5302, 0.), V(0.019, 0.0018, 1.083), 0., STRAP);
            }
        }
        _ => {
            // Three runners, so that a fork gets below it, and the floor on top of them.
            for (i, x) in [-0.44, 0.02, 0.45].into_iter().enumerate() {
                m.piece(V(x, -0.505, 0.), V(0.092, 0.09, 1.06), edge(0.007), wood(i as i32 + 200, -0.5));
            }
            for k in 0..6 {
                m.piece(V(0., -0.449, -0.45 + 0.18 * k as f32), V(1.074, 0.022, 0.168), 0., wood(k + 210, -0.45));
            }
            // Darkness inside, behind the gaps between the planks.
            m.piece(Y * 0.02, V(0.97, 0.94, 0.97), 0., Paint(PLATE, 0x090807, 1.3));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crate_fills_the_box_one_bumps_into() {
        let h = physics::BOX;
        for near in [true, false] {
            let mut batch = Batch::default();
            (0..6).for_each(|k| part(&mut batch, 0., near, k));
            let reach = |axis: V| (0..batch.count()).map(|i| batch.place(i).dot(axis)).fold(f32::MIN, f32::max);
            for (axis, half) in [(X, h.0), (X * -1., h.0), (Y, h.1), (Y * -1., h.1), (Z, h.2), (Z * -1., h.2)] {
                let far = reach(axis);
                assert!((half - 0.012..=half + 0.001).contains(&far), "it reaches {far} of {half} m");
            }
        }
    }
}

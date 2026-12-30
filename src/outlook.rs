//! What can be seen in the glass of every window. It is found out once, at the start, with
//! the rays of bake.rs.
//!
//! A window mirrors the room in front of it, and rooms stay where they are. So for both sides
//! of every window it is known beforehand:
//!
//! 1. which walls and which furniture could show up in it. mirrored.rs draws only those a
//!    second time, and that makes a true mirror picture cheap;
//! 2. roughly what it looks like: a small picture with the colours and the light of the room or
//!    of the street. glass.frag shows it in all windows that have no true mirror picture right
//!    now, and draws lamps and neon signs on top of it, sharp and at their real places;
//! 3. where nothing stands in the way, so that the city and the sky show there.
use super::lamps::{self, Spot};
use super::*;
use crate::glazing::{self, Window};

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
}
/// Fixed texture name and unit of the small pictures. They lie next to each other in one.
const PICTURE: u32 = slots::OUTLOOK.name;
pub(super) const UNIT: u32 = slots::OUTLOOK.unit;
/// Texels on each side of a small picture, and how many of them stand in a row.
const SIDE: usize = 48;
const ROW: usize = 16;
/// Rays from each point of a window that look for walls.
const RAYS: usize = 400;
/// What fewer of them hit than this is hardly to be seen.
const ENOUGH: u32 = 7;
/// Whatever is further away than this belongs to the city.
const FAR: f32 = 70.;
/// Furniture further away than this is not mirrored.
const THINGS: f32 = 13.;
/// Most signs mirrored in one window.
pub(super) const SIGNS: usize = 3;

/// One side of a window.
pub(super) struct Outlook {
    /// The lamps that shine on it.
    pub light: Option<Spot>,
    /// The walls of the room, or of the street.
    pub low: V,
    pub high: V,
    /// Where the small picture was taken.
    pub from: V,
    /// Signs one could see in it, the most striking ones first.
    pub signs: Vec<usize>,
    /// Numbers of the chunks of hall.rs and of the things of the level that show up in it.
    pub chunks: Vec<usize>,
    pub things: Vec<usize>,
    /// Far places with nothing in front of them.
    pub open: Vec<V>,
}
/// A neon sign as the shader wants to have it.
pub(super) struct Sign {
    pub mid: V,
    pub right: V,
    pub half: (f32, f32),
    pub area: [f32; 4],
    pub colors: (V, V),
    pub power: f32,
    pub circuit: Circuit,
}
pub(super) struct Outlooks {
    pub signs: Vec<Sign>,
    /// For every window of glazing.rs: behind it, and in front of it.
    sides: Vec<[Outlook; 2]>,
}

impl Outlooks {
    /// `boxes` are those around the chunks of hall.rs. Has to run after the light was baked.
    pub unsafe fn measure(signs: &[neon::Hung], boxes: &[Option<(V, V)>]) -> Self {
        let signs: Vec<Sign> = signs.iter().filter_map(sign).collect();
        let windows = glazing::windows();
        let mut all = bake::parallel(windows.len() * 2, |i| look(&windows[i / 2], if i % 2 == 0 { -1. } else { 1. }, &signs, boxes)).into_iter();
        let (mut sides, mut pictures) = (Vec::new(), Vec::new());
        while let (Some(a), Some(b)) = (all.next(), all.next()) {
            pictures.extend([a.1, b.1]);
            sides.push([a.0, b.0]);
        }
        let (w, h) = (ROW * SIDE, pictures.len().div_ceil(ROW).max(1) * SIDE);
        let mut texels = vec![[0f32; 4]; w * h];
        for (n, picture) in pictures.iter().enumerate() {
            let at = n / ROW * SIDE * w + n % ROW * SIDE;
            for (row, line) in picture.chunks(SIDE).enumerate() {
                texels[at + row * w..][..SIDE].copy_from_slice(line);
            }
        }
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, PICTURE);
        for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
        glTexImage2D(3553, 0, 0x881a, w as i32, h as i32, 0, 6408, 5126, texels.as_ptr().cast());
        glActiveTexture(33984);
        Self { signs, sides }
    }
    /// `side`: above 0 the one the window faces, otherwise the one behind it.
    pub fn of(&self, window: usize, side: f32) -> &Outlook {
        &self.sides[window][(side > 0.) as usize]
    }
    /// Where its small picture lies: the middle of its first texel, and how far it is from
    /// there to the middle of the last.
    pub fn picture(&self, window: usize, side: f32) -> [f32; 4] {
        let n = window * 2 + (side > 0.) as usize;
        let size = [(ROW * SIDE) as f32, ((self.sides.len() * 2).div_ceil(ROW).max(1) * SIDE) as f32];
        let first = [(n % ROW * SIDE) as f32 + 0.5, (n / ROW * SIDE) as f32 + 0.5];
        [first[0] / size[0], first[1] / size[1], (SIDE - 1) as f32 / size[0], (SIDE - 1) as f32 / size[1]]
    }
}

/// Direction of a texel in a picture of everything in front of a window: along it, up, and
/// away from it. An octahedron unfolded into a square, so that flat angles get as much room as
/// the middle. glass.frag has the way back.
fn unfold(x: f32, y: f32) -> V {
    let (a, b) = (x * 2. - 1., y * 2. - 1.);
    let (along, up) = ((a + b) * 0.5, (a - b) * 0.5);
    V(along, up, 1. - along.abs() - up.abs()).unit()
}

fn look(w: &Window, side: f32, signs: &[Sign], boxes: &[Option<(V, V)>]) -> (Outlook, Vec<[f32; 4]>) {
    let s = w.sheet;
    let deep = if side > 0. { w.deep.1 } else { w.deep.0 };
    let n = s.n * side;
    // Places right in front of the glass.
    let front = |x: f32, y: f32, d: f32| s.p + s.u * (s.w * x) + s.v * (s.h * y) + n * (deep + d);
    let points: Vec<V> = [(0., 0.1), (-0.7, -0.3), (0.7, -0.3), (-0.7, 0.5), (0.7, 0.5)].map(|(x, y)| front(x, y, 0.12)).to_vec();
    let reach = s.u * s.w + s.v * s.h + s.n.abs() * 0.4;
    let from = front(0., 0., 0.62);
    let mut out = Outlook {
        light: Spot::measure(front(0., 0., 0.3), reach, &points),
        low: s.p - V(4., 1.5, 4.),
        high: s.p + V(4., 1.5, 4.),
        from,
        signs: Vec::new(),
        chunks: Vec::new(),
        things: Vec::new(),
        open: Vec::new(),
    };
    let Some(air) = bake::air() else { return (out, vec![[0.; 4]; SIDE * SIDE]) };
    let t = &air.tracer;

    // The size of the room. Furniture stands in the way of some rays, so take the one in
    // the middle.
    let far = |dir: V| {
        let mut all: Vec<f32> = points.iter().map(|p| t.view(*p + n * 0.5, dir, FAR)).collect();
        all.sort_by(f32::total_cmp);
        all[if dir.1 == 0. { 3 } else { 2 }]
    };
    for axis in [X, Y, Z] {
        out.low = out.low - axis * out.low.dot(axis) + axis * (from.dot(axis) - far(axis * -1.));
        out.high = out.high - axis * out.high.dot(axis) + axis * (from.dot(axis) + far(axis));
    }

    let mut all: Vec<(f32, usize)> = (signs.iter().enumerate())
        .filter(|(_, i)| {
            let faces = V(-i.right.2, 0., i.right.0);
            let to = i.mid - s.p;
            // In front of the glass, facing it, and neither tiny nor far away.
            to.dot(n) > 0.4 && faces.dot(to) < 0. && to.len() < 60.
        })
        .map(|(k, i)| (i.power * i.half.0 * i.half.1 / (i.mid - s.p).dot(i.mid - s.p), k))
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let free = |k: usize| {
        let faces = V(-signs[k].right.2, 0., signs[k].right.0);
        points.iter().any(|p| t.clear(*p, signs[k].mid + faces * 0.3))
    };
    out.signs = all.into_iter().filter(|(size, _)| *size > 2e-4).map(|(_, k)| k).filter(|k| free(*k)).take(SIGNS).collect();

    // Everything a ray from the glass ends at could be mirrored in it.
    let grow = V(0.06, 0.06, 0.06);
    let mut near: Vec<(usize, V, V, u32)> = (boxes.iter().enumerate())
        .filter_map(|(i, b)| b.map(|(low, high)| (i, low - grow, high + grow, 0)))
        .filter(|(_, low, high, _)| (*low + *high).dot(n) * 0.5 + (*high - *low).dot(n.abs()) * 0.5 > s.p.dot(n) + 0.1 && lamps::gap(s.p, *low, *high) < FAR)
        .collect();
    for (k, p) in points.iter().enumerate() {
        for i in 0..RAYS {
            let up = (i as f32 + 0.5) / RAYS as f32;
            let (a, b) = (i as f32 * 2.399_963 + k as f32 * 1.7).sin_cos();
            let flat = (1. - up * up).sqrt();
            let d = s.u * (a * flat) + s.v * (b * flat) + n * up;
            let far = t.view(*p, d, FAR);
            let q = *p + d * far;
            if far < FAR {
                let holds = |low: &V, high: &V| q.0 > low.0 && q.0 < high.0 && q.1 > low.1 && q.1 < high.1 && q.2 > low.2 && q.2 < high.2;
                near.iter_mut().filter(|c| c.3 < ENOUGH && holds(&c.1, &c.2)).for_each(|c| c.3 += 1);
            } else if i % 9 == k {
                out.open.push(q);
            }
        }
    }
    out.chunks = near.into_iter().filter(|c| c.3 >= ENOUGH).map(|c| c.0).collect();
    out.things = (level().things.iter().enumerate())
        .filter(|(_, thing)| {
            let b = thing.bounds();
            let h = b.h + V(0.05, 0.05, 0.05);
            let around = [Y * h.1, X * h.0, X * -h.0, Z * h.2, Z * -h.2];
            b.h.len() > 0.3 && (b.p - s.p).dot(n) > 0.
                && lamps::gap(b.p, s.p - reach, s.p + reach) < THINGS
                && points[..3].iter().any(|p| around.iter().any(|d| t.clear(*p, b.p + *d)))
        })
        .map(|(i, _)| i)
        .collect();

    let picture = (0..SIDE * SIDE)
        .map(|i| {
            let d = unfold((i % SIDE) as f32 / (SIDE - 1) as f32, (i / SIDE) as f32 / (SIDE - 1) as f32);
            match air.glimpse(from, s.u * d.0 + s.v * d.1 + n * d.2.max(0.02), FAR) {
                Some(c) => [c.0, c.1, c.2, 0.],
                None => [0., 0., 0., 1.],
            }
        })
        .collect();
    (out, picture)
}

fn sign(h: &neon::Hung) -> Option<Sign> {
    let shape = neon::find(&h.name)?;
    let half = |v: f32| (v * 0.5 + shape.margin) * h.row;
    Some(Sign {
        mid: h.mid,
        right: h.right,
        half: (half(shape.wide), half(shape.tall)),
        area: shape.area,
        colors: (lamps::linear(h.colors.0), lamps::linear(h.colors.1)),
        power: h.power,
        circuit: h.circuit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_picture_shows_everything_in_front_of_the_glass() {
        assert!((unfold(0.5, 0.5) - Z).len() < 1e-5, "the middle looks straight away from the glass");
        let mut straight = 0;
        for i in 0..SIDE * SIDE {
            let d = unfold((i % SIDE) as f32 / (SIDE - 1) as f32, (i / SIDE) as f32 / (SIDE - 1) as f32);
            assert!(d.2 >= -1e-6 && (d.len() - 1.).abs() < 1e-4);
            straight += (d.2 > 0.5) as usize;
            // The way back, as glass.frag takes it.
            let sum = d.0.abs() + d.1.abs() + d.2;
            let (x, y) = ((d.0 + d.1) / sum * 0.5 + 0.5, (d.0 - d.1) / sum * 0.5 + 0.5);
            let (a, b) = ((i % SIDE) as f32 / (SIDE - 1) as f32, (i / SIDE) as f32 / (SIDE - 1) as f32);
            assert!((x - a).abs() < 1e-3 && (y - b).abs() < 1e-3);
        }
        // Half of all directions are steeper than 30 degrees above the glass.
        let share = straight as f32 / (SIDE * SIDE) as f32;
        assert!((0.35..0.65).contains(&share), "{share}");
    }
}

//! Coarser meshes for people and machines far away, worked out while the game starts.
//!
//! A guard has as many triangles as a whole room. From ten metres on most of them are smaller
//! than a pixel, and as a graphics card always colours four pixels at a time, it would do the
//! same work three times over and throw most of it away. So all corners that share a small
//! cell of space become one of them. Every patch of the picture is thinned out by itself, or a
//! strap would show the paint of the plate next to it. tools/pack_guards.py does the same once
//! before, for the middle distance.
use super::*;
use std::collections::HashMap;

/// From so many metres on the next mesh is good enough: two or three pixels of a picture 2560
/// wide are as large as one of its cells then.
const MIDDLE: f32 = 3.5;
const FAR: f32 = 8.;
/// Shadows have soft edges and need no more than the middle one.
pub(super) const SHADOW: f32 = 5.;
/// Size of the cells of the last one, in metres. Those of the middle one are 1 cm wide.
const CELL: f32 = 0.022;

/// Up to three meshes between the same corners, which lie one behind the other on the
/// graphics card: how many corners of triangles each of them has.
#[derive(Clone, Copy)]
pub(super) struct Levels {
    pub near: i32,
    middle: i32,
    far: i32,
}

impl Levels {
    /// All triangles of somebody, and how many of them belong to which mesh.
    pub fn of(a: &Avatar) -> (Vec<u32>, Self) {
        let mut middle = a.coarse.clone();
        if !middle.is_empty() {
            // The packer drops what is smaller than a cell. A lamp may not go out in between.
            let lamp = |t: &&[u32]| shines(&a.vertices[t[0] as usize]);
            middle.retain(|&i| !shines(&a.vertices[i as usize]));
            middle.extend(a.indices.chunks_exact(3).filter(lamp).flatten());
        }
        let far = thin_out(&a.vertices, if middle.is_empty() { &a.indices } else { &middle }, CELL);
        let levels = Self { near: a.indices.len() as i32, middle: middle.len() as i32, far: far.len() as i32 };
        ([&a.indices[..], &middle[..], &far[..]].concat(), levels)
    }
    /// Where to begin and how many to draw, for somebody that many metres away.
    pub fn choose(self, away: f32) -> (i32, i32) {
        if away > FAR {
            (self.near + self.middle, self.far)
        } else if away > MIDDLE && self.middle > 0 {
            (self.near, self.middle)
        } else {
            (0, self.near)
        }
    }
}

/// A lamp, or one of the lights and lenses of the player's suit (suit.glsl).
fn shines(v: &Vertex) -> bool {
    matches!(v.tint[3], squad::LAMP | 70 | 80)
}

/// The triangles that are left of `indices` when nothing smaller than `cell` counts, between
/// the same corners.
pub(super) fn thin_out(vertices: &[Vertex], indices: &[u32], cell: f32) -> Vec<u32> {
    // Corners that triangles connect belong to one patch, named after one of them.
    let mut patch: Vec<u32> = (0..vertices.len() as u32).collect();
    fn name(patch: &mut [u32], mut i: u32) -> u32 {
        while patch[i as usize] != i {
            let up = patch[patch[i as usize] as usize];
            patch[i as usize] = up;
            i = up;
        }
        i
    }
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| name(&mut patch, t[k]));
        let low = a.min(b).min(c);
        for i in [a, b, c] {
            patch[i as usize] = low;
        }
    }
    let at = |i: u32| V(vertices[i as usize].position[0], vertices[i as usize].position[1], vertices[i as usize].position[2]);
    // Where a corner is, in cells. A face stays a face much longer than a sleeve stays a
    // sleeve, so the cells of a head are half as wide.
    let place = |i: u32| {
        let head = matches!(vertices[i as usize].joints[0] as usize, Bone::NECK | Bone::HEAD);
        let (p, wide) = (at(i), if head { cell * 0.5 } else { cell });
        [p.0, p.1, p.2, 0.].map(|x| (x / wide).floor() as i32 + head as i32 * 10_000)
    };
    let mut used: Vec<u32> = indices.to_vec();
    used.sort_unstable();
    used.dedup();
    // All patches that meet in a cell have one goal, so that they still meet afterwards.
    let mut goals: HashMap<[i32; 4], (V, f32)> = HashMap::with_capacity(used.len());
    for &i in &used {
        let goal = goals.entry(place(i)).or_insert((O, 0.));
        *goal = (goal.0 + at(i), goal.1 + 1.);
    }
    // The corner next to the goal stands for all of its patch in this cell.
    let mut best: HashMap<(u32, [i32; 4]), (f32, u32)> = HashMap::with_capacity(used.len());
    for &i in &used {
        let (sum, count) = goals[&place(i)];
        let off = (at(i) - sum * (1. / count)).len();
        let first = best.entry((name(&mut patch, i), place(i))).or_insert((off, i));
        if off < first.0 {
            *first = (off, i);
        }
    }
    let mut stands_for = vec![0; vertices.len()];
    for &i in &used {
        stands_for[i as usize] = best[&(name(&mut patch, i), place(i))].1;
    }
    let mut left: Vec<[u32; 3]> = Vec::new();
    for t in indices.chunks_exact(3) {
        // A lamp is smaller than a cell, and the first thing one looks for.
        let lamp = shines(&vertices[t[0] as usize]);
        let [a, b, c] = [0, 1, 2].map(|k| if lamp { t[k] } else { stands_for[t[k] as usize] });
        if a != b && b != c && c != a {
            // Turned so that equal triangles look equal: one of each is enough.
            left.push(if a < b && a < c { [a, b, c] } else if b < c { [b, c, a] } else { [c, a, b] });
        }
    }
    left.sort_unstable();
    left.dedup();
    left.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet of `n` by `n` squares, half a metre wide, with a seam down the middle.
    fn sheet(n: u32) -> (Vec<Vertex>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for half in 0..2 {
            for y in 0..=n {
                for x in 0..=n / 2 {
                    let at = |i: u32| i as f32 / n as f32 * 0.5;
                    vertices.push(Vertex {
                        position: [at(x + half * n / 2), at(y), 0.],
                        normal: [0., 0., 1.],
                        uv: [half as f32, 0.],
                        joints: [0; 4],
                        weights: [255, 0, 0, 0],
                        tint: [0; 4],
                    });
                }
            }
            let row = n / 2 + 1;
            let first = half * row * (n + 1);
            for y in 0..n {
                for x in 0..n / 2 {
                    let i = first + y * row + x;
                    indices.extend([i, i + 1, i + row, i + 1, i + row + 1, i + row]);
                }
            }
        }
        (vertices, indices)
    }

    #[test]
    fn a_coarse_mesh_covers_the_same_ground_with_a_part_of_the_triangles() {
        let (vertices, indices) = sheet(64);
        let few = thin_out(&vertices, &indices, 0.04);
        assert!(few.len() * 8 < indices.len(), "{} of {} triangles", few.len() / 3, indices.len() / 3);
        let area = |all: &[u32]| -> f32 {
            all.chunks(3)
                .map(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| vertices[t[k] as usize].position);
                    ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * 0.5
                })
                .sum()
        };
        // The outer edge moves in by half a cell. Bodies have no such edge, only seams.
        assert!((0.84..1.01).contains(&(area(&few) / area(&indices))), "{} instead of {}", area(&few), area(&indices));
        for t in few.chunks(3) {
            let side = |k: usize| vertices[t[k] as usize].uv[0];
            assert!(side(0) == side(1) && side(1) == side(2), "a triangle with the paint of two patches");
        }
    }

    #[test]
    fn a_lamp_keeps_all_of_its_triangles() {
        let (mut vertices, indices) = sheet(8);
        vertices.iter_mut().for_each(|v| v.tint[3] = squad::LAMP);
        assert_eq!(thin_out(&vertices, &indices, 0.5).len(), indices.len());
    }
}

//! The outline of the player's left forearm, read from the mesh that is really drawn.
//!
//! The launcher (launcher.rs) is made of steel and the sleeve is not. Its clamps are bent
//! to the shape of the arm when the game starts, so they always fit, even after the arm
//! has been modelled anew.
use super::*;

/// How many directions around the arm are measured.
const WAYS: usize = 72;

/// A cut across the forearm: the distance of the surface from the axis of the launcher
/// in every direction, in millimetres. Direction 0 is out of the palm side, a quarter
/// turn further is the thumb.
#[derive(Clone, Debug)]
pub(in super::super) struct Cut([f32; WAYS]);

impl Cut {
    /// Distance in one direction, a little smoothed.
    pub(in super::super) fn at(&self, angle: f32) -> f32 {
        let t = (angle / std::f32::consts::TAU).rem_euclid(1.) * WAYS as f32;
        let (i, k) = (t as usize, t.fract());
        let r = |i: usize| (self.0[(i + WAYS - 1) % WAYS] + self.0[i % WAYS] * 2. + self.0[(i + 1) % WAYS]) * 0.25;
        r(i) * (1. - k) + r(i + 1) * k
    }
}
/// An arm that is about right, for a game without its files.
const PLAIN: Cut = Cut([46.; WAYS]);

/// Cut the forearm in `file` at each of these places along the arm (in millimetres from
/// the wrist, the hand is ahead).
pub(in super::super) fn cuts(file: &str, places: &[f32]) -> Vec<Cut> {
    match assets::find(file).and_then(|bytes| shape(&bytes).ok()) {
        Some((points, indices)) => places.iter().map(|&z| cut(&points, &indices, z)).collect(),
        None => vec![PLAIN; places.len()],
    }
}

/// Only the points of a mesh, in millimetres as the launcher sees them, and its triangles.
/// The layout is the one of `Avatar::read`, but the number of bones does not matter as
/// long as the first ones are those that everybody has.
fn shape(bytes: &[u8]) -> Result<(Vec<V>, Vec<u32>), &'static str> {
    let mut r = Reader(bytes);
    if r.take(4)? != b"NAC2" {
        return Err("not a player");
    }
    let (nv, ni, bones) = (r.count(200_000)?, r.count(900_000)?, r.count(200)?);
    // Size of the pictures, how many there are, height of the hips.
    r.take(5 * 4)?;
    let mut joints = Vec::with_capacity(bones);
    for _ in 0..bones {
        joints.push(r.frame()?.at);
        r.take(3 * 4)?;
    }
    if bones < BONES {
        return Err("too few bones");
    }
    let word = |b: &[u8]| b.iter().rev().fold(0, |n, &b| n << 8 | b as u32);
    // Cloth that hangs from the belt, on the whole body only.
    let (chains, links) = (word(r.take(4)?) as usize, word(r.take(4)?) as usize);
    if chains > 100 || links > 100 {
        return Err("too much cloth");
    }
    if links > 0 {
        r.take(chains * (links + 1) * 3 * 4)?;
    }
    let (axes, wrist) = (hero::mount(&joints), joints[Bone::L_ARM + 3]);
    let mut points = Vec::with_capacity(nv);
    for _ in 0..nv {
        let [x, y, z] = r.floats()?;
        let d = V(x, y, z) - wrist;
        points.push(V(d.dot(axes[0]), d.dot(axes[1]), d.dot(axes[2])) * 1000.);
        // Normal, texture, bones, weights and colour.
        r.take(5 * 4 + 12)?;
    }
    let indices: Vec<u32> = r.take(ni * 4)?.chunks_exact(4).map(word).collect();
    if indices.iter().any(|&i| i as usize >= nv) {
        return Err("index outside mesh");
    }
    Ok((points, indices))
}

/// Lay a plane through the triangles and find the outermost edge in every direction.
fn cut(points: &[V], indices: &[u32], z: f32) -> Cut {
    let mut out = [0f32; WAYS];
    for t in indices.chunks_exact(3) {
        let t = [points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]];
        // Nothing but the arm is this close to its axis.
        if t.iter().any(|p| p.0.hypot(p.1) > 90.) || t.iter().all(|p| p.2 < z) || t.iter().all(|p| p.2 >= z) {
            continue;
        }
        let mut ends = Vec::with_capacity(2);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if (a.2 < z) != (b.2 < z) {
                ends.push(a.mix(b, (z - a.2) / (b.2 - a.2)));
            }
        }
        let [a, b] = ends[..] else { continue };
        for (i, far) in out.iter_mut().enumerate() {
            let (x, y) = (i as f32 / WAYS as f32 * std::f32::consts::TAU).sin_cos();
            // Where the ray from the axis crosses the edge from a to b.
            let (u, v) = (b.0 - a.0, b.1 - a.1);
            let across = x * v - y * u;
            if across.abs() < 1e-6 {
                continue;
            }
            let (r, k) = ((a.0 * v - a.1 * u) / across, (a.0 * y - a.1 * x) / across);
            if r > 0. && (0. ..=1.).contains(&k) {
                *far = far.max(r);
            }
        }
    }
    out.iter_mut().filter(|r| **r < 20.).for_each(|r| *r = 46.);
    Cut(tight(&out))
}

/// The shape of a band pulled tight around an outline: it bridges every hollow.
fn tight(r: &[f32; WAYS]) -> [f32; WAYS] {
    let step = std::f32::consts::TAU / WAYS as f32;
    let mut out = *r;
    for i in 0..WAYS {
        for back in 1..WAYS / 2 {
            for on in 1..WAYS / 2 - back {
                let (a, b) = (r[(i + WAYS - back) % WAYS], r[(i + on) % WAYS]);
                let (s, t) = (back as f32 * step, on as f32 * step);
                // Where the straight line between two points passes direction i.
                out[i] = out[i].max(a * b * (s + t).sin() / (a * s.sin() + b * t.sin()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tight_band_bridges_hollows() {
        let mut dented = [50.; WAYS];
        dented[10] = 30.;
        let band = tight(&dented);
        assert!((49. ..50.).contains(&band[10]), "{}", band[10]);
        assert!(band.iter().all(|r| (49. ..=50.01).contains(r)));
    }

    #[test]
    fn the_sleeve_is_as_thick_as_an_arm() {
        for file in ["null_arms.nac", "null.nac"] {
            for (z, cut) in [-23., -103., -186.].iter().zip(cuts(file, &[-23., -103., -186.])) {
                for i in 0..36 {
                    let r = cut.at(i as f32 * 0.1745);
                    assert!((28. ..72.).contains(&r), "{file} {z} {i} {r}");
                }
            }
        }
        assert_eq!(cuts("missing.nac", &[0.]).len(), 1);
    }
}

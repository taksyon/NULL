//! Where every part of the player's arms was a picture ago, so that they stay sharp in motion.
//!
//! steady.rs makes one calm picture out of the last dozen. For that it has to know where each
//! point was before. For the world the camera tells, but arms and blade hang in front of the
//! camera and sway with every step. Laid on top of each other as they are, a dozen of them
//! would be a smear, and thrown away they would show stairs along every edge.
//!
//! So hero.rs notes down four stiff parts whenever it raises the arms: both lower arms, the
//! left hand, and the right one with the blade. A pixel belongs to the part closest to it and
//! moves along with that. Fingers move a little on their own, and what that gets wrong is
//! found out like everything else that does not fit (steady.frag).
use super::*;

extern "C" {
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
pub(super) const PARTS: usize = 4;

/// A stiff part: the matrix that puts it into the world, and the line through its middle in
/// its own coordinates.
#[derive(Clone, Copy, Default)]
pub(super) struct Part {
    pub place: [f32; 16],
    pub line: [V; 2],
}
/// All of them in one picture, with the lens that looked at them.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub parts: [Part; PARTS],
    pub camera: hall::Camera,
    /// How far they were moved in front of the eye, to make room for the lens in the mask.
    pub sunk: V,
    /// Half the height of the picture at a distance of one metre.
    pub lens: f32,
}

/// Three directions and a place, or what is left of a matrix without its last row.
#[derive(Clone, Copy, Debug)]
struct Frame([V; 3], V);
fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}
impl Frame {
    fn new(m: &[f32; 16]) -> Self {
        Self([V(m[0], m[1], m[2]), V(m[4], m[5], m[6]), V(m[8], m[9], m[10])], V(m[12], m[13], m[14]))
    }
    fn turn(&self, p: V) -> V {
        let [x, y, z] = self.0;
        x * p.0 + y * p.1 + z * p.2
    }
    fn apply(&self, p: V) -> V {
        self.turn(p) + self.1
    }
    /// First `other`, then this one.
    fn after(&self, other: &Self) -> Self {
        Self(other.0.map(|v| self.turn(v)), self.apply(other.1))
    }
    /// The way back. None for something folded away to nothing.
    fn back(&self) -> Option<Self> {
        let [x, y, z] = self.0;
        let size = x.dot(cross(y, z));
        if size.abs() < 1e-6 {
            return None;
        }
        let rows = [cross(y, z), cross(z, x), cross(x, y)].map(|r| r * (1. / size));
        let turned = Self([V(rows[0].0, rows[1].0, rows[2].0), V(rows[0].1, rows[1].1, rows[2].1), V(rows[0].2, rows[1].2, rows[2].2)], O);
        Some(Self(turned.0, turned.turn(self.1) * -1.))
    }
}
impl Pose {
    /// From the world to what the eye sees: x to the right, y up, z towards the eye.
    fn sight(&self) -> Frame {
        let (r, u, f) = (self.camera.right, self.camera.up(), self.camera.forward * -1.);
        let turned = Frame([V(r.0, u.0, f.0), V(r.1, u.1, f.1), V(r.2, u.2, f.2)], O);
        Frame(turned.0, turned.turn(self.camera.eye) * -1. + self.sunk)
    }
    /// For every part: how a point in front of the eye got here from where it was in `old`,
    /// told backwards.
    fn since(&self, old: &Self) -> [Frame; PARTS] {
        std::array::from_fn(|i| {
            let now = self.sight().after(&Frame::new(&self.parts[i].place));
            let then = old.sight().after(&Frame::new(&old.parts[i].place));
            now.back().map_or(Frame([X, Y, Z], O), |b| then.after(&b))
        })
    }
    /// Tell steady.frag.
    pub unsafe fn tell(&self, old: &Self, at: impl Fn(&[u8]) -> i32) {
        let mut rows = [[0.; 4]; PARTS * 3];
        let mut ends = [[0.; 4]; PARTS * 2];
        for (i, Frame([x, y, z], p)) in self.since(old).into_iter().enumerate() {
            rows[i * 3] = [x.0, y.0, z.0, p.0];
            rows[i * 3 + 1] = [x.1, y.1, z.1, p.1];
            rows[i * 3 + 2] = [x.2, y.2, z.2, p.2];
            let now = self.sight().after(&Frame::new(&self.parts[i].place));
            for (k, end) in self.parts[i].line.into_iter().enumerate() {
                let e = now.apply(end);
                ends[i * 2 + k] = [e.0, e.1, e.2, 0.];
            }
        }
        glUniform4fv(at(b"swing\0"), rows.len() as i32, rows.as_ptr());
        glUniform4fv(at(b"bones\0"), ends.len() as i32, ends.as_ptr());
        let wide = |p: &Self| p.lens * p.camera.wide / p.camera.tall;
        glUniform4f(at(b"eyes\0"), wide(self), self.lens, wide(old), old.lens);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(yaw: f32, eye: V, shift: V) -> Pose {
        let (s, c) = (0.4f32 + yaw).sin_cos();
        let place = [c, 0., s, 0., 0., 1., 0., 0., -s, 0., c, 0., eye.0 + shift.0, eye.1 + shift.1, eye.2 + shift.2, 1.];
        let part = Part { place, line: [O, Y] };
        Pose { parts: [part; PARTS], camera: hall::Camera::new(eye, yaw, 0.1, 1.6, 0.8), sunk: O, lens: 0.58 }
    }
    /// A point of the blade is found where the eye saw it in the picture before.
    #[test]
    fn a_point_of_the_arm_is_found_where_it_was() {
        let (old, now) = (pose(0.3, V(40., 2., -60.), V(0.1, -0.2, -0.5)), pose(0.34, V(40.05, 2.01, -60.02), V(0.12, -0.18, -0.52)));
        let on_the_blade = V(0.01, 0.4, -0.02);
        let seen = |p: &Pose| p.sight().after(&Frame::new(&p.parts[2].place)).apply(on_the_blade);
        let found = now.since(&old)[2].apply(seen(&now));
        assert!((found - seen(&old)).len() < 1e-3, "{found:?} {:?}", seen(&old));
        assert!((seen(&now) - seen(&old)).len() > 0.01);
    }
    /// A blade that is folded away has no size and cannot be followed. It must not break the rest.
    #[test]
    fn something_without_size_stays_where_it_is() {
        let mut p = pose(0.3, O, X);
        p.parts[3].place = [0.; 16];
        let still = p.since(&p)[3];
        assert_eq!(still.apply(V(1., 2., 3.)), V(1., 2., 3.));
    }
}

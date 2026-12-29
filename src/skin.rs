//! The patrol uniform uses the lower part of the imported walking rig.
//! Skin the sampled clip once at load time and share the poses across guards.
use super::*;

struct Point {
    p: V,
    n: V,
    joints: [u8; 4],
    weights: [f32; 4],
}
type Joint = [f32; 15];
struct Rig {
    vertices: Vec<Point>,
    triangles: Vec<usize>,
    clip: Vec<[Joint; 19]>,
}
fn floats<const N: usize>(bytes: &[u8]) -> [f32; N] {
    std::array::from_fn(|i| f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap()))
}
impl Rig {
    fn read(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 20 || !bytes.starts_with(b"NSK1") {
            return Err("bad skin header");
        }
        let word = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
        let (nv, ni) = (word(4), word(8));
        if nv == 0
            || nv > 100_000
            || ni == 0
            || ni > 600_000
            || ni % 3 != 0
            || word(12) != 19
            || word(16) != 48
            || bytes.len() != 20 + 44 * nv + 4 * ni + 48 * 19 * 60
        {
            return Err("bad skin dimensions");
        }
        let mut vertices = Vec::with_capacity(nv);
        for chunk in bytes[20..20 + 44 * nv].chunks_exact(44) {
            let xyz = floats::<6>(chunk);
            let [x, y, z, a, b, c] = xyz;
            let joints: [u8; 4] = chunk[24..28].try_into().unwrap();
            let weights = floats::<4>(&chunk[28..]);
            if !xyz.iter().all(|v| v.is_finite())
                || joints.iter().any(|&j| j >= 19)
                || weights.iter().any(|v| !(0.0..=1.).contains(v))
                || (weights.iter().sum::<f32>() - 1.).abs() > 0.001
            {
                return Err("invalid skin vertex");
            }
            vertices.push(Point {
                p: V(x, y, z),
                n: V(a, b, c),
                joints,
                weights,
            });
        }
        let mut triangles = Vec::new();
        for i in (0..ni).step_by(3) {
            let offset = 20 + 44 * nv + 4 * i;
            let tri = [word(offset), word(offset + 4), word(offset + 8)];
            if tri.iter().any(|&idx| idx >= nv) {
                return Err("invalid skin index");
            }
            // Bind pose is Z up. Crop under the web belt, excluding hands.
            if tri
                .iter()
                .all(|&i| vertices[i].p.2 < 0.80 && vertices[i].p.1.abs() < 0.24)
            {
                triangles.extend(tri);
            }
        }
        if triangles.is_empty() {
            return Err("missing patrol legs");
        }
        let mut clip = Vec::new();
        for frame in bytes[20 + 44 * nv + ni * 4..].chunks_exact(19 * 60) {
            let pose: [Joint; 19] = std::array::from_fn(|i| floats(&frame[i * 60..]));
            if pose.iter().flatten().any(|v| !v.is_finite()) {
                return Err("invalid joint transform");
            }
            clip.push(pose);
        }
        Ok(Self {
            vertices,
            triangles,
            clip,
        })
    }

    fn pose(&self, batch: &mut Batch, frame: usize, amount: f32) {
        let bones = &self.clip[frame];
        let mut points = Vec::with_capacity(self.vertices.len());
        let mut floor = f32::MAX;
        for v in &self.vertices {
            let mut p = O;
            let mut n = O;
            for (j, w) in v.joints.into_iter().zip(v.weights) {
                if w == 0. {
                    continue;
                }
                let m = &bones[j as usize];
                let rotate = |q: V| {
                    V(
                        m[0] * q.0 + m[1] * q.1 + m[2] * q.2,
                        m[4] * q.0 + m[5] * q.1 + m[6] * q.2,
                        m[8] * q.0 + m[9] * q.1 + m[10] * q.2,
                    )
                };
                p = p + (rotate(v.p) + V(m[3], m[7], m[11])) * w;
                n = n + rotate(v.n) * w;
            }
            let bind = |v: V| V(v.1, v.2, v.0);
            let mut pos = bind(v.p) * (1. - amount) + p * amount;
            let n = bind(v.n) * (1. - amount) + n * amount;
            let normal = V(n.0 / 1.5, n.1 / 1.28, n.2 / 1.12).unit();
            // Fit the existing 1.76 m guard collider and widen the stance.
            pos = V(
                pos.0 * 1.5 + v.p.1.signum() * 0.035,
                pos.1 * 1.28,
                pos.2 * 1.12,
            );
            if v.p.2 < 0.16 {
                floor = floor.min(pos.1);
            }
            points.push((pos, normal));
        }
        for tri in self.triangles.chunks_exact(3) {
            let height = self.vertices[tri[0]].p.2;
            batch.color(
                if height < 0.11 {
                    INK
                } else if height < 0.24 {
                    GRAPHITE
                } else {
                    0x192133
                },
                1.,
            );
            // Last corner repeated for the quad batch's degenerate triangle.
            for i in [tri[0], tri[1], tri[2], tri[2]] {
                let (p, n) = points[i];
                batch.normal(n.0, n.1, n.2);
                batch.vertex(p - Y * floor);
            }
        }
        for (side, k) in [(1., 13), (-1., 14)] {
            let [x, y, z] = bones[k][12..15].try_into().unwrap();
            let knee = V(side * 0.15, 0.46, 0.055) * (1. - amount)
                + V(x * 1.5 + side * 0.035, y * 1.28 - floor, z * 1.12) * amount;
            let joint = |i: usize| {
                let m = bones[i];
                V(
                    m[12] * 1.5 + side * 0.035,
                    m[13] * 1.28 - floor,
                    m[14] * 1.12,
                )
            };
            let ankle = V(side * 0.15, 0.105, 0.) * (1. - amount) + joint(k + 2) * amount;
            let hip = V(side * 0.13, 0.81, 0.) * (1. - amount) + joint(k - 2) * amount;
            let leg = knee - hip;
            for u in [0.30, 0.61] {
                let a = hip + leg * u;
                tube(batch, a, a + leg * 0.088, 0.108, 0.105, GRAPHITE, 16);
            }
            let mid = hip + leg * 0.46 + X * (side * 0.094);
            milled(batch, mid, V(0.053, 0.143, 0.11), 0.014, STEEL);
            tube(
                batch,
                knee + (ankle - knee) * 0.22,
                ankle,
                0.083,
                0.066,
                STEEL,
                16,
            );
            milled(
                batch,
                knee + Z * 0.066,
                V(0.127, 0.134, 0.067),
                0.025,
                ARMOR,
            );
            milled(
                batch,
                knee + Z * 0.098,
                V(0.078, 0.065, 0.016),
                0.006,
                STEEL,
            );
        }
    }
}
// Retarget the shoulder line and wrist separation onto rigid VNS armor.
// Keep the torso near the belt and the launchers pointed forward.
#[derive(Clone, Copy, Default)]
pub(super) struct Upper {
    pub shift: V,
    pub yaw: f32,
    pub roll: f32,
    pub swing: f32,
}
impl Upper {
    fn sample(bones: &[Joint; 19], weight: f32) -> Self {
        let joint = |i: usize| V(bones[i][12], bones[i][13], bones[i][14]);
        let shoulders = joint(5) - joint(6);
        let center = (joint(5) + joint(6)) * 0.5;
        Self {
            shift: V(center.0 + 0.025, (center.1 - 1.07) * 0.8, center.2 - 0.04) * weight,
            yaw: -shoulders.2.atan2(shoulders.0).to_degrees() * weight * 0.65,
            roll: shoulders.1.atan2(shoulders.0).to_degrees() * weight * 0.4,
            swing: (joint(10).2 - joint(9).2) * 0.31 * weight,
        }
    }
}
pub(super) struct Patrol(Vec<(Mesh, Upper)>);
impl Patrol {
    pub(super) unsafe fn load(legacy: bool) -> Self {
        let rig = Rig::read(&assets::read("cesium.nsk")).expect("invalid patrol rig");
        let mut poses = vec![(
            Mesh::build(legacy, |b| rig.pose(b, 0, 0.)),
            Upper::default(),
        )];
        for strength in [0.45, 0.9] {
            for frame in 0..48 {
                poses.push((
                    Mesh::build(legacy, |b| rig.pose(b, frame, strength)),
                    Upper::sample(&rig.clip[frame], strength),
                ));
            }
        }
        Self(poses)
    }
    pub(super) unsafe fn draw(&self, gait: Gait) -> Upper {
        let (phase, speed, heading) = gait.patrol();
        let index = if speed < 0.035 {
            0
        } else {
            1 + if speed < 0.137 { 0 } else { 48 } + (phase * 48.) as usize % 48
        };
        // Guards look around while patrolling. Let the hips follow
        // travel independently, with a limit to keep the belt connected.
        glPushMatrix();
        glRotatef(heading, 0., 1., 0.);
        self.0[index].0.draw();
        glPopMatrix();
        self.0[index].1
    }
}
#[cfg(test)]
pub(super) fn walk_batches(data: &[u8]) -> impl Iterator<Item = Batch> {
    let rig = Rig::read(data).unwrap();
    (0..48).map(move |frame| {
        let mut b = Batch::default();
        rig.pose(&mut b, frame, 0.9);
        b
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn armor_swing_follows_clip_and_stays_on_belt() {
        let rig = Rig::read(&assets::read("cesium.nsk")).unwrap();
        let mut extremes = [false; 2];
        for bones in &rig.clip {
            let pose = Upper::sample(bones, 0.9);
            assert!(pose.shift.len() < 0.06 && pose.yaw.abs() < 15. && pose.roll.abs() < 6.);
            assert!(pose.swing.abs() < 0.18);
            extremes[0] |= pose.swing < -0.12;
            extremes[1] |= pose.swing > 0.12;
        }
        assert_eq!(extremes, [true, true]);
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn patrol_weights_and_matrices_are_checked() {
        let mut b = assets::read("cesium.nsk");
        let rig = Rig::read(&b).unwrap();
        assert_eq!(rig.clip.len(), 48);
        assert!(rig.triangles.len() > 600);
        assert!(Rig::read(&b[..b.len() - 1]).is_err());
        let last = b.len() - 4;
        b[last..].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(Rig::read(&b).is_err());
        b[last..].fill(0);
        b[44] = 19;
        assert!(Rig::read(&b).is_err());
    }
}

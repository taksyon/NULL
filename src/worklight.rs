//! The flashlight of a technician: a small lamp with its head at a right angle, clipped to the
//! left side of the chest.
//!
//! The rules let it shine from there (torch.rs). Guards have theirs in their own mesh, made in
//! Blender. A technician wears the overalls of every other worker, so this one is made here and
//! drawn on top of them, like a telephone (telephone.rs).
use super::*;

/// Where it hangs on the unposed body: towards the left arm, and above the floor.
const AT: (f32, f32) = (0.118, 1.36);
/// The outline of the barrel and of the head, from one end to the other: radius and place on
/// the axis, in metres. Two equal places in a row make a sharp edge.
const BARREL: [(f32, f32); 9] = [
    (0.0001, -0.050), (0.0105, -0.050), (0.0125, -0.047), (0.0125, -0.036), (0.0112, -0.035),
    (0.0112, 0.004), (0.0126, 0.005), (0.0126, 0.013), (0.0001, 0.0145),
];
const HEAD: [(f32, f32); 9] = [
    (0.0001, -0.016), (0.0110, -0.016), (0.0145, -0.012), (0.0150, 0.006), (0.0174, 0.010),
    (0.0180, 0.020), (0.0168, 0.0225), (0.0148, 0.0225), (0.0140, 0.0185),
];
/// Radius of the glass, and where it sits on the axis of the head.
const GLASS: (f32, f32) = (0.0142, 0.0190);
const SIDES: usize = 16;
const PLASTIC: [u8; 4] = [30, 33, 34, 255];
const RUBBER: [u8; 4] = [17, 18, 20, 255];
const STEEL: [u8; 4] = [92, 95, 97, 255];

/// The lamp on the chest of an unposed body, and where its light leaves it.
pub(super) fn mesh(body: &Avatar) -> (Vec<Vertex>, Vec<u32>, squad::Lamp) {
    // The cloth it is clipped to: whatever lies farthest ahead around the place.
    let around = |v: &&Vertex| (v.position[0] - AT.0).abs() < 0.03 && (v.position[1] - AT.1).abs() < 0.05;
    let front = body.vertices.iter().filter(around).map(|v| v.position[2]).fold(0.05, f32::max);
    let foot = V(AT.0, AT.1, front + 0.013);
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let mut corner = |p: V, n: V, tint: [u8; 4]| {
        vertices.push(Vertex {
            position: [p.0, p.1, p.2],
            normal: [n.0, n.1, n.2],
            uv: [0.; 2],
            joints: [Bone::CHEST as u8, 0, 0, 0],
            weights: [255, 0, 0, 0],
            tint,
        });
        vertices.len() as u32 - 1
    };
    // Turned on a lathe around `up`.
    let mut turned = |outline: &[(f32, f32)], origin: V, side: V, up: V, tint: &dyn Fn(usize) -> [u8; 4]| {
        let ahead = cross(side, up);
        for (k, pair) in outline.windows(2).enumerate() {
            let [(r0, h0), (r1, h1)] = [pair[0], pair[1]];
            let slope = V(h1 - h0, r0 - r1, 0.).unit();
            let ring = |r: f32, h: f32, corner: &mut dyn FnMut(V, V, [u8; 4]) -> u32| -> Vec<u32> {
                (0..=SIDES)
                    .map(|i| {
                        let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                        let out = side * c + ahead * s;
                        corner(origin + out * r + up * h, (out * slope.0 + up * slope.1).unit(), tint(k))
                    })
                    .collect()
            };
            let (a, b) = (ring(r0, h0, &mut corner), ring(r1, h1, &mut corner));
            for i in 0..SIDES {
                indices.extend([a[i], b[i], b[i + 1], a[i], b[i + 1], a[i + 1]]);
            }
        }
    };
    let grip = |k: usize| if k == 4 { RUBBER } else { PLASTIC };
    turned(&BARREL, foot, X, Y, &grip);
    let top = foot + Y * 0.017;
    turned(&HEAD, top, X, Z, &|k| if (4..7).contains(&k) { RUBBER } else { PLASTIC });
    turned(&[(GLASS.0, GLASS.1), (0.0001, GLASS.1 + 0.001)], top, X, Z, &|_| [58, 60, 58, 255]);
    // The clip that holds it, a flat bow of steel between lamp and cloth.
    turned(&[(0.0001, -0.0028), (0.0088, -0.0024), (0.0088, -0.0004), (0.0001, 0.)], foot - Z * 0.0118 - Y * 0.012, X, Z, &|_| STEEL);
    let lamp = squad::Lamp { bone: Bone::CHEST, at: top + Z * (GLASS.1 + 0.002), out: Z, color: 0xffffff };
    (vertices, indices, lamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_technician_carries_the_lamp_where_the_rules_let_it_shine() {
        let Some(bytes) = assets::find("worker.nac") else { return };
        let body = Avatar::read(&bytes).unwrap();
        let (vertices, indices, lamp) = mesh(&body);
        assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
        // torch.rs: 1.44 m above the floor, 0.2 to the left and 0.2 ahead.
        let off = lamp.at - V(0.2, 1.44, 0.2);
        assert!(off.len() < 0.15, "{off:?}");
        // Neither inside the chest nor in the air before it.
        let near = body.vertices.iter().map(|v| (V(v.position[0], v.position[1], v.position[2]) - lamp.at).len()).fold(9., f32::min);
        assert!((0.02..0.07).contains(&near), "{near}");
        for t in indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| &vertices[t[i] as usize]);
            let at = |v: &Vertex| V(v.position[0], v.position[1], v.position[2]);
            let face = cross(at(b) - at(a), at(c) - at(a));
            assert!(face.dot(V(a.normal[0], a.normal[1], a.normal[2])) > -1e-9, "a face looks inwards");
        }
    }
}

//! The telephone somebody reads while waiting: a slab of glass in the right hand, whose
//! display lights the face above it.
//!
//! habit.rs decides who holds one and when. The slab hangs on the bone of the hand, so it needs
//! no matrix of its own and every movement of the fingers carries it along. The display is
//! drawn in actor.frag: messages, too small to read, that move on every few seconds.
use super::*;

/// Half of width, height and thickness in metres.
const HALF: V = V(0.036, 0.074, 0.0036);
/// How round the corners are, and the bright edge around the display.
const ROUND: f32 = 0.009;
const RIM: f32 = 0.0022;
/// What the fourth number of a corner's colour says about a display (actor.frag).
const DISPLAY: u8 = 72;
/// How bright it is for the one who reads. Below one half, which tells actor.frag that this is
/// not the shaft of an umbrella, and that shoulders get wet.
pub(super) const SHARE: f32 = 0.45;
/// The colours of displays. Most people leave theirs as it came.
const TINTS: [u32; 5] = [0xc4dcff, 0xc4dcff, 0xffdcb0, 0xb8f0e4, 0xd8ccff];

/// Where the slab lies in the hand of the recordings. The men hold it upright, on the fingers
/// and below the thumb. The women have it on the open hand, along the fingers. The display looks
/// out of the palm, half towards the eyes. X to its right, Y to its top, Z out of it.
fn in_hand(female: bool) -> Frame {
    let (up, out, at) = if female {
        (V(0.86, 0., 0.50), V(-0.10, 0.96, 0.16), V(0.098, 0.0205, 0.010))
    } else {
        (V(0.45, 0., 0.85), V(-0.30, 0.90, 0.18), V(0.0936, 0.036, 0.0286))
    };
    let up = up.unit();
    let out = (out - up * out.dot(up)).unit();
    Frame { turn: Quat::from_axes([cross(up, out), up, out]), at }
}

/// The slab on the hand of an unposed body.
pub(super) fn mesh(hand: Frame, female: bool) -> (Vec<Vertex>, Vec<u32>) {
    let place = hand.then(in_hand(female));
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let mut corner = |p: V, n: V, uv: [f32; 2], tint: [u8; 4]| {
        let (at, normal) = (place.at + place.turn.rotate(p), place.turn.rotate(n).unit());
        vertices.push(Vertex {
            position: [at.0, at.1, at.2],
            normal: [normal.0, normal.1, normal.2],
            uv,
            joints: [Bone::R_HAND as u8, 0, 0, 0],
            weights: [255, 0, 0, 0],
            tint,
        });
        vertices.len() as u32 - 1
    };
    const STEPS: usize = 5;
    // The outline of a rounded rectangle, smaller by `inside`, and the way outwards.
    let outline = |inside: f32| -> Vec<(V, V)> {
        (0..4 * STEPS)
            .map(|i| {
                let quarter = i / STEPS;
                let angle = (quarter as f32 + (i % STEPS) as f32 / (STEPS - 1) as f32) * std::f32::consts::FRAC_PI_2;
                let way = V(angle.cos(), angle.sin(), 0.);
                let (sx, sy) = ([1., -1., -1., 1.][quarter], [1., 1., -1., -1.][quarter]);
                (V(sx * (HALF.0 - ROUND), sy * (HALF.1 - ROUND), 0.) + way * (ROUND - inside), way)
            })
            .collect()
    };
    const FRAME: [u8; 4] = [46, 48, 52, 255];
    const BACK: [u8; 4] = [17, 19, 23, 255];
    let n = 4 * STEPS;
    // The display in front and the lid behind, both a little inside the frame.
    for (z, tint, side) in [(HALF.2, [255, 255, 255, DISPLAY], 1.), (-HALF.2, BACK, -1.)] {
        let middle = corner(Z * z, Z * side, [0.5; 2], tint);
        let ring: Vec<u32> = outline(RIM)
            .into_iter()
            .map(|(p, _)| corner(p + Z * z, Z * side, [0.5 + p.0 / HALF.0 * 0.5, 0.5 + p.1 / HALF.1 * 0.5], tint))
            .collect();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            indices.extend(if side > 0. { [middle, a, b] } else { [middle, b, a] });
        }
    }
    // The frame: a slope to the edge on both sides and the edge itself.
    for (from, to) in [((RIM, 1.), (0., 0.55)), ((0., 0.55), (0., -0.55)), ((0., -0.55), (RIM, -1.))] {
        let lean = V(0., 0., from.0 - to.0).unit().2;
        let ring = |(inside, z): (f32, f32), corner: &mut dyn FnMut(V, V, [f32; 2], [u8; 4]) -> u32| -> Vec<u32> {
            outline(inside).into_iter().map(|(p, way)| corner(p + Z * (z * HALF.2), way + Z * lean, [0.; 2], FRAME)).collect()
        };
        let (a, b) = (ring(from, &mut corner), ring(to, &mut corner));
        for i in 0..n {
            let j = (i + 1) % n;
            indices.extend([a[i], b[i], b[j], a[i], b[j], a[j]]);
        }
    }
    (vertices, indices)
}

/// Where the light of somebody's display comes from on a posed body, and its colour.
pub(super) fn light(hand: Frame, female: bool, palette: &[[f32; 4]], who: u8) -> (V, u32) {
    let place = hand.then(in_hand(female));
    let at = place.at + place.turn.rotate(Z * 0.03);
    (carried(palette, Bone::R_HAND, at), TINTS[who as usize % TINTS.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_looks_out_of_the_slab_and_every_face_outwards() {
        let hand = Frame { turn: Quat::yaw(0.7), at: V(0.5, 1., 0.1) };
        for female in [false, true] {
            let (vertices, indices) = mesh(hand, female);
            let middle = hand.then(in_hand(female)).at;
            for t in indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| {
                    let p = vertices[t[i] as usize].position;
                    V(p[0], p[1], p[2])
                });
                let out = cross(b - a, c - a);
                assert!(out.len() > 0. && out.dot((a + b + c) * (1. / 3.) - middle) > 0., "a face looks inwards");
            }
        }
    }
}

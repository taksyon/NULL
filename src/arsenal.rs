//! The player's two weapons, in real sizes. First and third person draw the same
//! ones: in front of the camera with the shader for metal, and as rigid parts of
//! the skinned body (armor.rs).
//!
//! RAZOR stands on its handle: the origin is the middle of the grip, +Y runs to the
//! tip and +Z is the cutting edge. VECTOR lies on the left forearm: the origin is
//! the elbow, +Z points to the fist and +Y away from the arm.
use super::*;

const LEATHER: u32 = 0x1a1c21;
const SHELL: u32 = 0x2c3138;
const PLATE: u32 = 0x414954;
const BRIGHT: u32 = 0xb4c3cc;
const COPPER: u32 = 0xa65f38;

/// A cord-wrapped bar: rings of an oval whose size goes up and down. Shaded round,
/// unlike `loft`, which keeps its corners.
fn cord(batch: &mut Batch, from: f32, to: f32, size: V) {
    const TURNS: usize = 13;
    const SIDES: usize = 16;
    let point = |i: usize, j: usize| {
        let t = i as f32 / (TURNS * 4) as f32;
        let (s, c) = (j as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        // One wrap for every four rings, laid at a slant.
        let wrap = ((i as f32 / 4. + 0.35 * s) * std::f32::consts::TAU).cos();
        let k = 1. + 0.045 * wrap;
        let p = V(size.0 * k * s, from + (to - from) * t, size.2 * k * c);
        let slope = ((i as f32 / 4. + 0.35 * s) * std::f32::consts::TAU).sin() * 0.45;
        (p, V(s / size.0, slope / size.0, c / size.2).unit())
    };
    batch.color(LEATHER, 1.);
    for i in 0..TURNS * 4 {
        for j in 0..SIDES {
            for (a, b) in [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)] {
                let (p, n) = point(a, b);
                batch.normal(n.0, n.1, n.2);
                batch.vertex(p);
            }
        }
    }
}

/// Join outlines into a skin. Every outline has the same number of corners, and
/// `paint` picks the colour from the segment and the side.
fn loft(batch: &mut Batch, rings: &[Vec<V>], mut paint: impl FnMut(usize, usize) -> u32) {
    let middle = |r: &[V]| r.iter().fold(O, |a, &b| a + b) * (1. / r.len() as f32);
    let mut face = |q: [V; 4], out: V, c: u32| {
        // The diagonals span the face even when two corners coincide.
        let n = armor::cross(q[2] - q[0], q[3] - q[1]).unit();
        let n = if n.dot(out) < 0. { n * -1. } else { n };
        batch.color(c, 1.);
        batch.normal(n.0, n.1, n.2);
        q.into_iter().for_each(|p| batch.vertex(p));
    };
    for (i, pair) in rings.windows(2).enumerate() {
        let (a, b) = (&pair[0], &pair[1]);
        let core = middle(a).mix(middle(b), 0.5);
        for j in 0..a.len() {
            let k = (j + 1) % a.len();
            let q = [a[j], a[k], b[k], b[j]];
            face(q, middle(&q) - core, paint(i, j));
        }
    }
    let n = rings.len();
    for (end, next, i) in [(0, 1, 0), (n - 1, n - 2, n - 2)] {
        let (ring, core) = (&rings[end], middle(&rings[end]));
        for j in (0..ring.len()).step_by(2) {
            let at = |k: usize| ring[k % ring.len()];
            face([core, at(j), at(j + 1), at(j + 2)], core - middle(&rings[next]), paint(i, j));
        }
    }
}

/// How far the blade bends back at a distance from the guard.
fn curve(y: f32) -> f32 {
    -0.030 * ((y - GUARD) / (TIP - GUARD)).max(0.).powi(2)
}
const GUARD: f32 = 0.118;
const TIP: f32 = 0.775;

/// The blade: a slim single edge with a cut-off tip, dark along the back and
/// bright where it has been ground. A light runs through the groove.
pub(super) fn razor(batch: &mut Batch) {
    // Handle: an oval core wrapped in cord.
    cord(batch, -0.104, 0.098, V(0.0124, 0., 0.0168));
    for y in [-0.108, 0.098] {
        milled(batch, Y * y, V(0.029, 0.012, 0.038), 0.004, PLATE);
    }
    milled(batch, V(0., -0.120, -0.002), V(0.018, 0.014, 0.026), 0.004, SHELL);
    // Guard: short, swept towards the edge, with the emitter of the edge field.
    milled(batch, V(0., 0.108, 0.004), V(0.030, 0.012, 0.062), 0.004, SHELL);
    milled(batch, V(0., 0.117, 0.030), V(0.020, 0.022, 0.012), 0.004, PLATE);
    milled(batch, V(0., 0.103, -0.026), V(0.020, 0.018, 0.010), 0.003, PLATE);
    milled(batch, V(0., 0.124, 0.), V(0.014, 0.024, 0.036), 0.003, SHELL);
    for s in [-1., 1.] {
        milled(batch, V(s * 0.0074, 0.124, 0.002), V(0.0018, 0.0035, 0.024), 0.0006, ICE);
        socket(batch, V(s * 0.0148, 0.108, -0.012), X * s, 0.0035);
        socket(batch, V(s * 0.0148, 0.108, 0.018), X * s, 0.0035);
    }
    // Half of the cross-section, from the back of the blade to the edge.
    const SIDE: [(f32, f32, u32); 6] = [
        (0.0030, -0.0170, SHELL),
        (0.0036, -0.0090, SHELL),
        (0.0021, -0.0072, ICE),
        (0.0021, -0.0046, SHELL),
        (0.0036, -0.0028, PLATE),
        (0.0034, 0.0050, BRIGHT),
    ];
    const EDGE_AT: f32 = 0.0175;
    let ring = |y: f32, edge: f32, back: f32, thick: f32| -> Vec<V> {
        // Squeeze the section between the back and the edge, which meet at the tip.
        let z = |v: f32| back + (v + 0.0170) / (EDGE_AT + 0.0170) * (edge - back) + curve(y);
        let mut p: Vec<V> = SIDE.iter().map(|s| V(s.0 * thick, y, z(s.1))).collect();
        p.push(V(0., y, z(EDGE_AT)));
        p.extend(SIDE.iter().rev().map(|s| V(-s.0 * thick, y, z(s.1))));
        p
    };
    let long = TIP - 0.050;
    let mut rings: Vec<_> = (0..=22)
        .map(|i| ring(GUARD + (long - GUARD) * i as f32 / 22., EDGE_AT, -0.0170, 1.))
        .collect();
    rings.push(ring(TIP - 0.022, 0.0040, -0.0170, 0.85));
    rings.push(ring(TIP, -0.0162, -0.0170, 0.2));
    loft(batch, &rings, |i, j| {
        // Sides are numbered from the back round the edge to the back again.
        let k = if j < 6 { j } else { 11 - j.min(11) };
        match SIDE[k].2 {
            _ if j == 12 => SHELL,
            // The light ends well before the tip, with short breaks.
            ICE if i > 15 || i == 6 || i == 12 => LEATHER,
            c => c,
        }
    });
}

/// The sheath, in the coordinates of the blade it holds.
pub(super) fn sheath(batch: &mut Batch) {
    let ring = |y: f32, x: f32, z: f32| -> Vec<V> {
        let c = x * 0.55;
        [(x, z - c), (x - c, z), (c - x, z), (-x, z - c), (-x, c - z), (c - x, -z), (x - c, -z), (x, c - z)]
            .into_iter()
            .map(|(a, b)| V(a, y, b + curve(y)))
            .collect()
    };
    let mut rings = vec![ring(0.137, 0.0115, 0.0265), ring(0.160, 0.0115, 0.0265), ring(0.163, 0.0095, 0.0235)];
    rings.extend((1..=9).map(|i| ring(0.163 + i as f32 * 0.062, 0.0095, 0.0235)));
    rings.extend([ring(0.770, 0.0092, 0.0228), ring(0.796, 0.0060, 0.0150)]);
    loft(batch, &rings, |i, _| if i == 0 { PLATE } else if i > 10 { PLATE } else { LEATHER });
    for y in [0.215, 0.470] {
        milled(batch, V(0., y, curve(y)), V(0.026, 0.026, 0.054), 0.005, SHELL);
        // The mount towards the back plate, on the flat side.
        milled(batch, V(0.018, y, curve(y)), V(0.022, 0.034, 0.030), 0.005, LEATHER);
    }
    for i in 0..5 {
        let y = 0.300 + i as f32 * 0.020;
        milled(batch, V(-0.0096, y, curve(y)), V(0.002, 0.008, 0.026), 0.0008, SHELL);
    }
    milled(batch, V(-0.0100, 0.650, curve(0.650)), V(0.002, 0.060, 0.004), 0.0007, ICE);
}

/// The launcher. `c` is the colour of the loaded round.
pub(super) fn vector(batch: &mut Batch, c: u32) {
    // Straps around the sleeve, and the saddle they hold.
    for (z, r) in [(0.062, 0.0600), (0.214, 0.0480)] {
        tube(batch, Z * z, Z * (z + 0.020), r, r - 0.001, LEATHER, 22);
        tube(batch, Z * (z + 0.008), Z * (z + 0.012), r + 0.0014, r + 0.0012, SHELL, 22);
    }
    milled(batch, V(0., 0.0535, 0.150), V(0.058, 0.022, 0.196), 0.006, SHELL);
    // Housing: narrow in front, sloping down towards the elbow.
    let block = |z: f32, w: f32, low: f32, high: f32| -> Vec<V> {
        let cut = 0.0085;
        [(w, low), (w, high - cut), (w - cut, high), (cut - w, high), (-w, high - cut), (-w, low)]
            .into_iter()
            .map(|(x, y)| V(x, y, z))
            .collect()
    };
    let rear = [block(0.030, 0.016, 0.052, 0.066), block(0.058, 0.0245, 0.052, 0.090), block(0.094, 0.0255, 0.052, 0.094)];
    loft(batch, &rear, |i, j| if i == 0 && j == 2 { SHELL } else { PLATE });
    let front = [block(0.146, 0.0255, 0.052, 0.094), block(0.226, 0.0230, 0.052, 0.090), block(0.246, 0.0185, 0.056, 0.084)];
    loft(batch, &front, |i, j| if i == 1 || j == 2 { SHELL } else { PLATE });
    // The drum turns in the gap between the two halves.
    let hub = Y * 0.073;
    tube(batch, hub + Z * 0.098, hub + Z * 0.142, 0.0235, 0.0235, LEATHER, 18);
    tube(batch, hub + Z * 0.090, hub + Z * 0.150, 0.0120, 0.0120, BRIGHT, 12);
    for i in 0..6 {
        let (s, k) = ((i as f32 + 0.5) / 6. * std::f32::consts::TAU).sin_cos();
        let at = hub + V(s, k, 0.) * 0.0190;
        tube(batch, at + Z * 0.101, at + Z * 0.139, 0.0078, 0.0078, if i == 0 { SHELL } else { PLATE }, 10);
        tube(batch, at + Z * 0.112, at + Z * 0.119, 0.0086, 0.0086, c, 10);
    }
    // Barrel over the back of the hand, with its coil and brake.
    let bore = Y * 0.0745;
    tube(batch, bore + Z * 0.236, bore + Z * 0.345, 0.0105, 0.0105, SHELL, 16);
    for i in 0..6 {
        let z = 0.252 + i as f32 * 0.0072;
        tube(batch, bore + Z * z, bore + Z * (z + 0.0052), 0.0142, 0.0142, COPPER, 16);
    }
    tube(batch, bore + Z * 0.322, bore + Z * 0.356, 0.0150, 0.0142, PLATE, 16);
    tube(batch, bore + Z * 0.3555, bore + Z * 0.3570, 0.0088, 0.0088, INK, 14);
    for s in [-1., 1.] {
        milled(batch, bore + V(s * 0.0145, 0., 0.339), V(0.003, 0.006, 0.020), 0.001, INK);
        milled(batch, V(s * 0.0105, 0.0605, 0.272), V(0.006, 0.007, 0.084), 0.002, SHELL);
        // Slits of light on the flanks, and the screws.
        milled(batch, V(s * 0.0246, 0.078, 0.190), V(0.0030, 0.0036, 0.046), 0.0008, c);
        for z in [0.156, 0.218] {
            socket(batch, V(s * 0.0236, 0.064, z), X * s, 0.0036);
        }
        for i in 0..4 {
            let z = 0.060 + i as f32 * 0.0085;
            milled(batch, V(s * 0.0250, 0.073, z), V(0.0022, 0.022, 0.0035), 0.0006, INK);
        }
        // Lines from the power cell at the elbow.
        let from = V(s * 0.013, 0.058, 0.036);
        let mid = V(s * 0.024, 0.050, 0.010);
        tube(batch, from, mid, 0.0042, 0.0042, INK, 8);
        tube(batch, mid, V(s * 0.030, 0.030, -0.006), 0.0042, 0.0042, INK, 8);
    }
    // Sight rail and charge display on top.
    milled(batch, V(0., 0.0950, 0.186), V(0.0170, 0.0060, 0.070), 0.0018, LEATHER);
    for i in 0..4 {
        milled(batch, V(0., 0.0985, 0.163 + i as f32 * 0.0150), V(0.0085, 0.0018, 0.0090), 0.0005, c);
    }
    milled(batch, V(0., 0.0975, 0.074), V(0.0200, 0.0070, 0.026), 0.002, SHELL);
}

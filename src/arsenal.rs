//! The player's two weapons, in real sizes. First and third person draw the same
//! ones: in front of the camera with the shader for metal, and as rigid parts of
//! the skinned body (armor.rs).
//!
//! RAZOR stands on its handle: the origin is the middle of the grip, +Y runs to the
//! tip and +Z is the cutting edge. VECTOR lies on the inside of the left forearm: the
//! origin is the wrist joint, +Z points to the hand and +Y away from the arm on the
//! palm side. Seen that way, +X is the side of the thumb.
use super::*;

const LEATHER: u32 = 0x1a1c21;
const SHELL: u32 = 0x2c3138;
const PLATE: u32 = 0x414954;
const BRIGHT: u32 = 0xb4c3cc;
const COPPER: u32 = 0xa65f38;

/// A cord-wrapped bar: rings of an oval whose size goes up and down. Shaded round,
/// unlike `loft`, which keeps its corners.
fn cord(batch: &mut Batch, from: f32, to: f32, size: V) {
    const TURNS: usize = 15;
    const SIDES: usize = 16;
    let point = |i: usize, j: usize| {
        let t = i as f32 / (TURNS * 4) as f32;
        let (s, c) = (j as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        // One wrap for every four rings, laid at a slant.
        let wrap = ((i as f32 / 4. + 0.35 * s) * std::f32::consts::TAU).cos();
        let k = 1. + 0.030 * wrap;
        let p = V(size.0 * k * s, from + (to - from) * t, size.2 * k * c);
        let slope = ((i as f32 / 4. + 0.35 * s) * std::f32::consts::TAU).sin() * 0.36;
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

/// How far the blade bends back at a distance from the guard. The same line is in
/// metal.frag, which paints the steel.
fn curve(y: f32) -> f32 {
    -0.022 * ((y - GUARD) / (TIP - GUARD)).max(0.).powi(2)
}
/// Where the guard ends and the steel begins, and where it stops.
const GUARD: f32 = 0.066;
const TIP: f32 = 0.610;
/// The blade is made of three parts. Each slides into the one before it.
const JOINTS: [f32; 2] = [0.246, 0.428];
/// Marks the steel for metal.frag, which gives it its ground edge, scratches and rain.
const STEEL: u32 = 0x8f9ba3;
/// The engraved line. Dark enough not to count as a lamp.
const LINE: u32 = 0x3fb4ab;

/// How far each part slides back into the handle when the blade is folded.
pub(super) const FOLDED: [f32; 3] = [0., JOINTS[0] - GUARD - 0.012, JOINTS[1] - GUARD - 0.020];

/// The blade: a slim single edge with a cut-off tip, dark along the back and
/// bright where it has been ground. Short enough for a corridor.
pub(super) fn razor(batch: &mut Batch) {
    (0..3).for_each(|i| razor_part(batch, i));
}

/// One of the three sliding parts. The first comes with the handle.
pub(super) fn razor_part(batch: &mut Batch, part: usize) {
    if part == 0 {
        hilt(batch);
    }
    // Every part is a little smaller than the one it came out of.
    let slim = 1. - 0.09 * part as f32;
    // Half of the cross-section, from the back of the blade to the edge.
    const SIDE: [(f32, f32, u32); 7] = [
        (0.0019, -0.0150, SHELL),
        (0.0027, -0.0132, STEEL),
        (0.0029, -0.0082, SHELL),
        (0.0016, -0.0074, LINE),
        (0.0016, -0.0064, SHELL),
        (0.0030, -0.0054, STEEL),
        (0.0029, 0.0040, STEEL),
    ];
    const N: usize = SIDE.len();
    const BACK: f32 = -0.0150;
    const EDGE_AT: f32 = 0.0160;
    // Old fights have left small nicks in the edge.
    let nick = |y: f32| {
        [(0.171, 0.0011), (0.302, 0.0007), (0.352, 0.0014), (0.367, 0.0006), (0.497, 0.0010)]
            .iter()
            .map(|&(at, deep)| deep * (1. - (y - at).abs() / 0.0022).max(0.))
            .sum::<f32>()
    };
    let ring = |y: f32, edge: f32, back: f32, thick: f32| -> Vec<V> {
        // Squeeze the section between the back and the edge, which meet at the tip.
        let z = |v: f32| back + (v - BACK) / (EDGE_AT - BACK) * (edge - back) + curve(y);
        let mut p: Vec<V> = SIDE.iter().map(|s| V(s.0 * thick, y, z(s.1))).collect();
        p.push(V(0., y, z(EDGE_AT) - nick(y)));
        p.extend(SIDE.iter().rev().map(|s| V(-s.0 * thick, y, z(s.1))));
        p
    };
    let from = [GUARD - 0.004, JOINTS[0] - 0.012, JOINTS[1] - 0.012][part];
    let to = [JOINTS[0], JOINTS[1], TIP - 0.044][part];
    // Narrower towards the tip.
    let wide = |y: f32| slim * (1. - 0.10 * (y - GUARD) / (TIP - GUARD));
    let steps = ((to - from) / 0.0022).ceil() as usize;
    let mut rings: Vec<_> = (0..=steps)
        .map(|i| from + (to - from) * i as f32 / steps as f32)
        // Long faces everywhere except around the nicks.
        .enumerate()
        .filter(|&(i, y)| i % 8 == 0 || i == steps || [-0.0022, 0., 0.0022].iter().any(|d| nick(y + d) > 0.))
        .map(|(_, y)| ring(y, EDGE_AT * wide(y), BACK * wide(y), slim))
        .collect();
    if part == 2 {
        // The point: the edge sweeps up to meet the back.
        let (e, b) = (EDGE_AT * wide(TIP), BACK * wide(TIP));
        for (k, x, thick) in [(0.030, 0.90, 0.98), (0.017, 0.66, 0.92), (0.007, 0.32, 0.75), (0., 0.02, 0.25)] {
            rings.push(ring(TIP - k, b + (e - b) * x, b, slim * thick));
        }
    }
    let last = rings.len();
    // The line of light is on the middle of the first two parts only.
    let shine = [0.100..0.222, 0.268..0.392, 0.0..0.0][part].clone();
    let heights: Vec<f32> = rings.iter().map(|r| r[0].1).collect();
    loft(batch, &rings, |i, j| {
        // Sides are numbered from the back round the edge to the back again.
        let k = if j < N { j } else { (2 * N - 1).saturating_sub(j) };
        match SIDE[k].2 {
            _ if j == 2 * N => SHELL,
            LINE if !shine.contains(&heights[i]) => LEATHER,
            SHELL if i + 3 > last && part == 2 => STEEL,
            c => c,
        }
    });
    // A lock where the next part comes out: a thin collar with a pin through it.
    if part < 2 {
        let y = JOINTS[part];
        let mid = curve(y) + 0.5 * (EDGE_AT + BACK) * wide(y) - 0.0045;
        milled(batch, V(0., y - 0.001, mid), V(0.0074, 0.0075, 0.0215) * (1. - 0.06 * part as f32), 0.0012, SHELL);
        for s in [-1., 1.] {
            socket(batch, V(s * 0.0034, y - 0.001, mid - 0.002), X * s, 0.0024);
        }
    }
}

/// The handle, just as long as the fist, and the guard above it.
fn hilt(batch: &mut Batch) {
    // Handle: an oval core wrapped in cord. Its size is HANDLE in
    // tools/player_poses.py, which closes the fingers around it.
    cord(batch, -0.060, 0.044, V(0.0100, 0., 0.0135));
    milled(batch, V(0., 0.0465, 0.), V(0.0225, 0.006, 0.0305), 0.0024, PLATE);
    // Pommel: a cap with a blunt spike for breaking glass.
    milled(batch, V(0., -0.0625, 0.), V(0.0232, 0.008, 0.0310), 0.0028, PLATE);
    milled(batch, V(0., -0.0700, 0.), V(0.0170, 0.009, 0.0225), 0.0034, SHELL);
    tube(batch, V(0., -0.074, 0.), V(0., -0.083, 0.), 0.0065, 0.0026, PLATE, 12);
    // Guard: short, and longer on the side of the edge, where blades slide down.
    milled(batch, V(0., 0.0530, 0.002), V(0.0215, 0.0080, 0.0500), 0.0026, SHELL);
    milled(batch, V(0., 0.0590, 0.0245), V(0.0150, 0.0190, 0.0075), 0.0028, PLATE);
    milled(batch, V(0., 0.0500, -0.0215), V(0.0150, 0.0120, 0.0075), 0.0024, PLATE);
    // The block the blade folds into.
    milled(batch, V(0., 0.0620, -0.001), V(0.0125, 0.0200, 0.0330), 0.0026, SHELL);
    for s in [-1., 1.] {
        milled(batch, V(s * 0.0063, 0.0650, -0.001), V(0.0012, 0.0016, 0.0160), 0.0004, LINE);
        socket(batch, V(s * 0.0107, 0.0530, -0.0120), X * s, 0.0026);
        socket(batch, V(s * 0.0107, 0.0530, 0.0140), X * s, 0.0026);
    }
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
    let mut rings = vec![ring(0.075, 0.0115, 0.0255), ring(0.098, 0.0115, 0.0255), ring(0.101, 0.0090, 0.0220)];
    rings.extend((1..=9).map(|i| ring(0.101 + i as f32 * 0.054, 0.0090, 0.0220)));
    rings.extend([ring(0.612, 0.0086, 0.0212), ring(0.632, 0.0060, 0.0140)]);
    loft(batch, &rings, |i, _| if i == 0 { PLATE } else if i > 10 { PLATE } else { LEATHER });
    for y in [0.160, 0.400] {
        milled(batch, V(0., y, curve(y)), V(0.026, 0.026, 0.054), 0.005, SHELL);
        // The mount towards the back plate, on the flat side.
        milled(batch, V(0.018, y, curve(y)), V(0.022, 0.034, 0.030), 0.005, LEATHER);
    }
    for i in 0..5 {
        let y = 0.240 + i as f32 * 0.020;
        milled(batch, V(-0.0096, y, curve(y)), V(0.002, 0.008, 0.026), 0.0008, SHELL);
    }
    milled(batch, V(-0.0096, 0.520, curve(0.520)), V(0.002, 0.060, 0.004), 0.0007, ICE);
}

/// The surface of the sleeve on the palm side, just behind the wrist.
const SLEEVE: f32 = 0.040;
/// The axis of the launcher's magazine, and of the bore in front of it.
pub(super) const DRUM: V = V(0., 0.0530, 0.);
/// The end of the barrel, right below the heel of the palm.
pub(super) const MUZZLE: V = V(0., 0.0530, 0.0135);

/// A thin strap around the sleeve: an oval hoop with rounded edges. `size` is half
/// the width and half the height of the arm at this place.
fn strap(batch: &mut Batch, z: f32, wide: f32, middle: V, size: V, c: u32) {
    const SIDES: usize = 40;
    // The section of the strap: along the arm, and how far it stands off the sleeve.
    let half = wide * 0.5;
    let section = [(-half, 0.), (-half + 0.0006, 0.0016), (half - 0.0006, 0.0016), (half, 0.)];
    let point = |j: usize, (along, off): (f32, f32)| {
        let (s, k) = (j as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        (middle + V(s * (size.0 + off), k * (size.1 + off), z + along), V(s / size.0, k / size.1, 0.).unit())
    };
    batch.color(c, 1.);
    for j in 0..SIDES {
        for pair in section.windows(2) {
            let lean = Z * if pair[0].1 == pair[1].1 { 0. } else { pair[1].0.signum() * 0.8 };
            for (k, at) in [(j, pair[0]), (j + 1, pair[0]), (j + 1, pair[1]), (j, pair[1])] {
                let (p, n) = point(k, at);
                let n = (n + lean).unit();
                batch.normal(n.0, n.1, n.2);
                batch.vertex(p);
            }
        }
    }
}

/// The launcher without its magazine: a slim tool on the inside of the wrist. `c` is
/// the colour of the loaded round.
pub(super) fn vector(batch: &mut Batch, c: u32) {
    // Two straps, each with a flat buckle beside the housing.
    for (z, size) in [(-0.108, V(0.0490, 0.0475, 0.)), (-0.026, V(0.0465, 0.0425, 0.))] {
        let middle = V(-0.003, -0.002, 0.);
        strap(batch, z, 0.0085, middle, size, LEATHER);
        for s in [-1., 1.] {
            milled(batch, V(s * 0.0235, SLEEVE - 0.0005, z), V(0.0090, 0.0050, 0.0120), 0.0010, SHELL);
            milled(batch, V(s * 0.0245, SLEEVE + 0.0022, z), V(0.0022, 0.0012, 0.0090), 0.0004, BRIGHT);
        }
    }
    // A slice across the housing: flat below, both upper edges cut off.
    let slice = |z: f32, w: f32, high: f32, cut: f32| -> Vec<V> {
        [(w, SLEEVE - 0.006), (w, high - cut), (w - cut, high), (cut - w, high), (-w, high - cut), (-w, SLEEVE - 0.006)]
            .into_iter()
            .map(|(x, y)| V(x, y, z))
            .collect()
    };
    // The saddle: a thin curved sole that carries everything.
    let sole = [
        slice(-0.131, 0.0120, SLEEVE + 0.0010, 0.002),
        slice(-0.124, 0.0195, SLEEVE + 0.0035, 0.003),
        slice(-0.030, 0.0190, SLEEVE + 0.0030, 0.003),
        slice(-0.010, 0.0125, SLEEVE + 0.0015, 0.002),
        slice(-0.004, 0.0090, SLEEVE - 0.0010, 0.002),
    ];
    loft(batch, &sole, |_, _| SHELL);
    // Rear block: pressure cell and charge display. It runs out flat to the elbow.
    let rear = [
        slice(-0.1240, 0.0090, SLEEVE + 0.0060, 0.003),
        slice(-0.1130, 0.0150, SLEEVE + 0.0160, 0.005),
        slice(-0.1060, 0.0158, SLEEVE + 0.0190, 0.005),
        slice(-0.0790, 0.0158, SLEEVE + 0.0200, 0.005),
        slice(-0.0765, 0.0145, SLEEVE + 0.0188, 0.005),
    ];
    loft(batch, &rear, |i, j| if i == 2 && j != 2 { PLATE } else { SHELL });
    // Front block, in which the barrel sits like a lens in its mount.
    let front = [
        slice(-0.0425, 0.0145, SLEEVE + 0.0188, 0.005),
        slice(-0.0400, 0.0155, SLEEVE + 0.0200, 0.005),
        slice(-0.0270, 0.0145, SLEEVE + 0.0195, 0.005),
        slice(-0.0130, 0.0102, SLEEVE + 0.0180, 0.004),
    ];
    loft(batch, &front, |i, j| if i == 1 && j != 2 { PLATE } else { SHELL });
    // Rails left and right of the magazine.
    for s in [-1., 1.] {
        milled(batch, V(s * 0.0150, SLEEVE + 0.0062, -0.060), V(0.0030, 0.0070, 0.044), 0.0009, SHELL);
        socket(batch, V(s * 0.0158, SLEEVE + 0.0085, -0.086), X * s, 0.0017);
        socket(batch, V(s * 0.0158, SLEEVE + 0.0085, -0.100), X * s, 0.0017);
        // Cooling slits in the cut-off edges of the front block.
        for i in 0..3 {
            milled(batch, V(s * 0.0150, SLEEVE + 0.0098, -0.0385 + i as f32 * 0.0040), V(0.0016, 0.0060, 0.0015), 0.0004, INK);
        }
        // A hair-thin gas line from the cell to the front.
        let bend = [V(s * 0.0120, 0.0455, -0.116), V(s * 0.0185, 0.0445, -0.104), V(s * 0.0185, 0.0440, -0.034), V(s * 0.0110, 0.0460, -0.020)];
        for p in bend.windows(2) {
            tube(batch, p[0], p[1], 0.0013, 0.0013, COPPER, 8);
        }
    }
    // Barrel: a knurled ring, a slim tube, and a brake with a dark bore.
    let at = |z: f32| V(DRUM.0, DRUM.1, z);
    tube(batch, at(-0.0140), at(-0.0055), 0.0082, 0.0080, PLATE, 24);
    for i in 0..18 {
        let (s, k) = (i as f32 / 18. * std::f32::consts::TAU).sin_cos();
        milled(batch, at(-0.0098) + V(s, k, 0.) * 0.0080, V(0.0013, 0.0013, 0.0060), 0.0004, SHELL);
    }
    tube(batch, at(-0.0055), at(0.0060), 0.0054, 0.0054, BRIGHT, 20);
    tube(batch, at(-0.0040), at(-0.0028), 0.0059, 0.0059, c, 20);
    tube(batch, at(0.0050), at(MUZZLE.2 - 0.0012), 0.0068, 0.0068, SHELL, 20);
    tube(batch, at(MUZZLE.2 - 0.0012), at(MUZZLE.2), 0.0068, 0.0058, BRIGHT, 20);
    tube(batch, at(MUZZLE.2 - 0.0004), at(MUZZLE.2 + 0.0002), 0.0040, 0.0040, INK, 16);
    // Charge display: a strip of dark glass with a row of tiny lights in it.
    let top = SLEEVE + 0.0200;
    milled(batch, V(0., top - 0.0002, -0.0925), V(0.0105, 0.0016, 0.0250), 0.0005, INK);
    for i in 0..5 {
        milled(batch, V(0., top + 0.0007, -0.1022 + i as f32 * 0.0048), V(0.0052, 0.0006, 0.0018), 0.0002, c);
    }
    milled(batch, V(0., top - 0.0003, -0.0330), V(0.0030, 0.0016, 0.0080), 0.0005, BRIGHT);
}

/// The magazine, around an axis along Z through `at`: six short chambers that turn one place on
/// when a round is fired or another kind is chosen.
pub(super) fn drum(batch: &mut Batch, at: V, c: u32) {
    let rod = |batch: &mut Batch, p: V, from: f32, to: f32, r: f32, c: u32, n: usize| {
        tube(batch, at + p + Z * from, at + p + Z * to, r, r, c, n)
    };
    rod(batch, O, -0.0770, -0.0420, 0.0040, BRIGHT, 12);
    rod(batch, O, -0.0740, -0.0450, 0.0076, LEATHER, 18);
    for z in [-0.0745, -0.0475] {
        rod(batch, O, z, z + 0.0030, 0.0104, PLATE, 24);
    }
    for i in 0..6 {
        let (s, k) = (i as f32 / 6. * std::f32::consts::TAU).sin_cos();
        let p = V(s, k, 0.) * 0.0076;
        rod(batch, p, -0.0735, -0.0455, 0.0034, SHELL, 12);
        rod(batch, p, -0.0600, -0.0585, 0.0037, c, 12);
    }
}

/// The flash at the muzzle, for the instant of a shot. It is added to the picture,
/// so dark parts are clear. The origin is the muzzle.
pub(super) fn flare(batch: &mut Batch) {
    tube(batch, O, Z * 0.036, 0.0052, 0.0006, 0xffe2b0, 12);
    tube(batch, O, Z * 0.014, 0.0088, 0.0020, 0xffb066, 12);
    for i in 0..3 {
        let (s, k) = (i as f32 / 3. * std::f32::consts::TAU + 0.3).sin_cos();
        tube(batch, Z * 0.002, V(s, k, 0.) * 0.015 + Z * 0.010, 0.0022, 0.0003, 0xffb066, 6);
    }
}

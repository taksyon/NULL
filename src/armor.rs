//! Hard armour and weapons for security characters.
//!
//! The Rocketbox trooper supplies the fabric, webbing and boots. This file adds
//! the rigid pieces: helmet, plates, pads and a carbine. Each [`Part`] belongs to
//! exactly one bone, because metal should move without bending. actor.rs appends
//! the parts to the trooper's mesh, so an armoured guard is still one draw call.
//!
//! Limb parts are modelled in a simple local frame: the origin is the joint, -Y
//! runs down the limb and +Z faces forwards. [`Part::limb`] then lines that frame
//! up with the bone in the bind pose. Torso and helmet parts are modelled
//! directly at their bind-pose height. All sizes are metres.
use super::actor::{Bone, WEAPON};
use super::*;
use crate::motion::Look;

/// Rigid geometry attached to a single bone.
pub(super) struct Part {
    pub bone: usize,
    /// Places the part in the bind pose: position = origin + x*X + y*Y + z*Z.
    pub origin: V,
    pub axes: [V; 3],
    pub batch: Batch,
}

impl Part {
    /// A part already modelled in bind-pose coordinates.
    fn fixed(bone: usize, make: impl FnOnce(&mut Batch)) -> Self {
        let mut batch = Batch::default();
        make(&mut batch);
        Part {
            bone,
            origin: O,
            axes: [X, Y, Z],
            batch,
        }
    }

    /// A part modelled around a joint, with the limb running down -Y to `end`.
    fn limb(bone: usize, joint: V, end: V, scale: f32, make: impl FnOnce(&mut Batch)) -> Self {
        let up = (joint - end).unit();
        let forward = (Z - up * up.dot(Z)).unit();
        let side = cross(up, forward);
        Part {
            origin: joint,
            axes: [side, up, forward].map(|a| a * scale),
            ..Part::fixed(bone, make)
        }
    }
}

/// Colours and proportions that tell the security types apart at a distance.
struct Kit {
    /// Emissive accent, visible in the dark.
    trim: u32,
    plate: u32,
    dark: u32,
    /// Scale of the shoulder and limb plates.
    bulk: f32,
}

/// Colours and size for each security type.
fn kit(look: Look) -> Kit {
    let (trim, plate, dark, bulk) = match look {
        Look::Enforcer => (0xffa23c, 0x5d5a55, 0x2c2a2b, 1.28),
        Look::Marksman => (0xa77dff, 0x3d4658, 0x1f2430, 0.92),
        Look::Warden => (ICE, 0xaeb9c2, 0x3c4753, 1.06),
        Look::Protector => (0xffe2a0, 0x2a2a30, 0x141418, 1.),
        Look::Hunter => (0xb8ff3c, 0x35362c, 0x1d1d19, 1.),
        _ => (RED, STEEL, GRAPHITE, 1.),
    };
    Kit {
        trim,
        plate,
        dark,
        bulk,
    }
}

/// Every rigid piece for one security type. `joint` holds the bind-pose position
/// of each bone.
pub(super) fn suit(look: Look, joint: &[V]) -> Vec<Part> {
    let k = kit(look);
    if look == Look::Hunter {
        return harness(&k, joint);
    }
    if look == Look::Protector {
        return livery(&k, joint);
    }
    let heavy = look == Look::Enforcer;
    let mut parts = vec![
        Part::fixed(Bone::HEAD, |b| {
            helmet(b, &k);
            if look == Look::Marksman {
                rangefinder(b, &k);
            }
        }),
        Part::fixed(Bone::NECK, |b| collar(b, &k, heavy)),
        Part::fixed(Bone::CHEST, |b| chest(b, &k, heavy)),
        Part::fixed(WEAPON, |b| carbine(b, &k, look)),
    ];
    for (s, arm, leg) in [
        (1., Bone::L_ARM, Bone::L_LEG),
        (-1., Bone::R_ARM, Bone::R_LEG),
    ] {
        // The arm bones run clavicle, upper arm, forearm, hand. Legs run thigh,
        // calf, foot.
        let (shoulder, elbow, wrist) = (joint[arm + 1], joint[arm + 2], joint[arm + 3]);
        let (hip, knee, ankle) = (joint[leg], joint[leg + 1], joint[leg + 2]);
        parts.push(Part::limb(arm + 1, shoulder, elbow, 0.8 * k.bulk, |b| {
            pauldron(b, &k, s)
        }));
        parts.push(Part::limb(arm + 2, elbow, wrist, 1., |b| {
            bracer_plate(b, &k, s, heavy)
        }));
        parts.push(Part::limb(leg, hip, knee, k.bulk.max(1.), |b| {
            thigh_plate(b, &k, s)
        }));
        parts.push(Part::limb(leg + 1, knee, ankle, k.bulk.max(1.), |b| {
            shin_plate(b, &k)
        }));
    }
    parts
}

/// Colour of the lit shaft for each of the three bodies in the street, and for
/// the two in suits.
pub(super) const SHAFTS: [u32; 5] = [0x59e6ff, 0xff4f9a, 0xffb45a, 0xeaf2ff, 0xc9a2ff];

/// What somebody without armour can carry: an umbrella with a glowing shaft. It
/// hangs on the weapon slot with the shaft along +Y and the hand at the origin,
/// and actor.rs gives it no size while it is closed.
pub(super) fn umbrella(kind: usize) -> Vec<Part> {
    let glow = SHAFTS[kind % SHAFTS.len()];
    vec![Part::fixed(WEAPON, |b| {
        const TOP: f32 = 0.96;
        const RIBS: usize = 8;
        // The outline from the tip to the edge: distance from the shaft, height.
        const CURVE: [(f32, f32); 7] =
            [(0., 0.), (0.10, -0.012), (0.22, -0.045), (0.34, -0.100), (0.45, -0.175), (0.53, -0.255), (0.575, -0.325)];
        tube(b, Y * -0.10, Y * 0.07, 0.013, 0.011, INK, 10);
        tube(b, Y * 0.07, Y * (TOP - 0.02), 0.0085, 0.0085, glow, 10);
        tube(b, Y * (TOP - 0.02), Y * (TOP + 0.05), 0.008, 0.003, INK, 8);
        // Cloth sags between the ribs, so the edge is a star with eight points.
        let steps = RIBS * 4;
        let at = |i: usize, j: usize| {
            let (r, y) = CURVE[i];
            let turn = j as f32 / steps as f32 * std::f32::consts::TAU;
            let between = (turn * RIBS as f32 * 0.5).sin().abs();
            let r = r * (1. - 0.075 * between * r / 0.575);
            V(turn.cos() * r, TOP + y + 0.030 * between * r / 0.575, turn.sin() * r)
        };
        let normal = |i: usize, j: usize| {
            let along = at((i + 1).min(CURVE.len() - 1), j) - at(i.saturating_sub(1), j);
            let round = at(i.max(1), j + 1) - at(i.max(1), j + steps - 1);
            cross(round, along).unit()
        };
        for i in 0..CURVE.len() - 1 {
            for j in 0..steps {
                for side in [1., -1.] {
                    // The shaft lights the cloth from below, most near the top.
                    // Alpha tells actor.frag how much of its own light there is.
                    let mut corners = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
                    if side < 0. {
                        corners.reverse();
                    }
                    for (i, j) in corners {
                        let light = (1. - i as f32 / 6.).powf(1.4) * if side > 0. { 0.10 } else { 0.42 } + 0.02;
                        b.color(if side > 0. { 0x20242c } else { glow }, 1. - light * 0.5);
                        super::mesh::emit(b, at(i, j) + Y * (side * 0.0015), normal(i, j) * side);
                    }
                }
            }
        }
        // Ribs, and the struts that push them open.
        for k in 0..RIBS {
            let j = k * 4;
            for i in 0..CURVE.len() - 1 {
                tube(b, at(i, j) - Y * 0.004, at(i + 1, j) - Y * 0.004, 0.0022, 0.0018, 0x525a66, 5);
            }
            tube(b, Y * (TOP - 0.27), at(3, j) - Y * 0.006, 0.0022, 0.0022, 0x525a66, 5);
        }
    })]
}

/// The Retriever carries no weapon and hardly any armour. A sealed muzzle covers
/// the head, a harness feeds it, and there are blades where its fingers were.
fn harness(k: &Kit, joint: &[V]) -> Vec<Part> {
    let mut parts = vec![
        Part::fixed(Bone::HEAD, |b| muzzle(b, k)),
        Part::fixed(Bone::NECK, |b| {
            tube(b, Y * 1.385, Y * 1.515, 0.125, 0.092, INK, 24);
            // Ribbed hoses run from the muzzle to the pump on its back.
            for s in [-1., 1.] {
                let (a, c) = (V(s * 0.075, 1.53, 0.12), V(s * 0.145, 1.45, 0.02));
                tube(b, a, c, 0.017, 0.017, 0x2c2a22, 10);
                tube(b, c, V(s * 0.12, 1.38, -0.17), 0.017, 0.017, 0x2c2a22, 10);
            }
        }),
        Part::fixed(Bone::CHEST, |b| {
            // Straps across the chest, a buckle, and the number it goes by.
            for s in [-1., 1.] {
                tube(b, V(s * 0.12, 1.43, 0.06), V(s * -0.10, 1.17, 0.165), 0.021, 0.021, 0x7a3a1c, 8);
                tube(b, V(s * 0.12, 1.43, 0.06), V(s * 0.11, 1.38, -0.16), 0.021, 0.021, 0x7a3a1c, 8);
            }
            milled(b, V(0., 1.30, 0.166), V(0.11, 0.11, 0.03), 0.012, k.dark);
            sign(b, V(-0.022, 1.325, 0.183), "04", 0.0045, k.trim);
            // The pump, two bottles, and a crest of cooling fins down the spine.
            milled(b, V(0., 1.27, -0.18), V(0.2, 0.26, 0.09), 0.02, k.dark);
            for s in [-1., 1.] {
                let p = V(s * 0.082, 1.13, -0.215);
                tube(b, p, p + Y * 0.27, 0.036, 0.036, k.plate, 14);
                tube(b, p + Y * 0.205, p + Y * 0.22, 0.037, 0.037, k.trim, 14);
            }
            for i in 0..6 {
                let y = 1.10 + i as f32 * 0.058;
                let deep = 0.10 + 0.05 * (i as f32 * 0.55).sin();
                milled(b, V(0., y, -0.25 - deep * 0.5), V(0.012, 0.03, deep), 0.004, k.plate);
            }
        }),
    ];
    for (s, arm, leg) in [
        (1., Bone::L_ARM, Bone::L_LEG),
        (-1., Bone::R_ARM, Bone::R_LEG),
    ] {
        let (elbow, wrist) = (joint[arm + 2], joint[arm + 3]);
        let (hip, knee, ankle) = (joint[leg], joint[leg + 1], joint[leg + 2]);
        parts.push(Part::limb(arm + 2, elbow, wrist, 1., |b| {
            bracer_plate(b, k, s, false);
            // Cable along the forearm that drives the blades.
            tube(b, V(0., -0.05, 0.05), V(0., -0.23, 0.04), 0.012, 0.010, 0x7a3a1c, 8);
        }));
        // Three curved blades continue the line of the arm.
        parts.push(Part::limb(arm + 3, wrist, wrist + (wrist - elbow).unit(), 1., |b| {
            milled(b, V(0., -0.055, 0.), V(0.075, 0.085, 0.045), 0.012, k.dark);
            for j in [-1., 0., 1.] {
                let root = V(j * 0.026, -0.09, 0.012);
                let bend = V(j * 0.040, -0.205, 0.030);
                let tip = V(j * 0.044, -0.305, 0.004);
                tube(b, root, bend, 0.0095, 0.0075, 0x8d8f86, 6);
                tube(b, bend, tip, 0.0075, 0.0012, 0xb9bbb0, 6);
            }
        }));
        parts.push(Part::limb(leg, hip, knee, 1., |b| thigh_plate(b, k, s)));
        parts.push(Part::limb(leg + 1, knee, ankle, 1., |b| shin_plate(b, k)));
    }
    parts
}

/// Sections of the muzzle, from the neck up: height, half width, how far it goes
/// back and forwards (all in millimetres), and the colour.
const MUZZLE: [super::mesh::Section; 13] = [
    (1482, 0, 0, 0, INK),
    (1486, 62, -58, 96, INK),
    (1508, 74, -86, 150, 0x1d1d19),
    (1532, 80, -106, 206, 0x35362c),
    (1562, 84, -120, 222, INK),
    (1570, 85, -122, 222, 0x35362c),
    (1596, 92, -130, 196, 0x35362c),
    (1624, 104, -138, 158, 0x1d1d19),
    (1662, 112, -144, 146, 0x35362c),
    (1702, 108, -140, 132, 0x35362c),
    (1738, 90, -122, 104, 0x1d1d19),
    (1762, 56, -86, 62, 0x1d1d19),
    (1774, 0, 0, 0, INK),
];
fn muzzle(b: &mut Batch, k: &Kit) {
    shell(b, &MUZZLE, O);
    // Five small eyes instead of two, none of them where one expects them.
    for (x, y, z, r) in [
        (0.046, 1.640, 0.136, 0.017),
        (-0.046, 1.640, 0.136, 0.017),
        (0.078, 1.664, 0.104, 0.011),
        (-0.078, 1.664, 0.104, 0.011),
        (0.012, 1.690, 0.134, 0.009),
    ] {
        let p = V(x, y, z);
        let out = V(x * 3., 0.25, 1.).unit();
        tube(b, p - out * 0.01, p + out * 0.014, r * 1.45, r * 1.3, INK, 14);
        tube(b, p + out * 0.0142, p + out * 0.0165, r, r * 0.8, k.trim, 14);
    }
    // Slotted intake at the tip: this is what it hunts with.
    for i in 0..4 {
        milled(b, V(0., 1.520 + i as f32 * 0.013, 0.206), V(0.052, 0.005, 0.03), 0.002, INK);
    }
    for s in [-1., 1.] {
        // Filters at the cheeks, and swept back receivers like ears.
        let cheek = V(s * 0.070, 1.548, 0.105);
        tube(b, cheek, cheek + V(s * 0.03, 0., 0.02), 0.030, 0.026, k.dark, 14);
        tube(b, cheek + V(s * 0.03, 0., 0.02), cheek + V(s * 0.032, 0., 0.021), 0.018, 0.017, k.trim, 14);
        tube(b, V(s * 0.10, 1.69, -0.02), V(s * 0.135, 1.80, -0.15), 0.014, 0.004, k.plate, 8);
        tube(b, V(s * 0.108, 1.66, -0.04), V(s * 0.150, 1.72, -0.18), 0.010, 0.003, k.plate, 8);
    }
}

/// The Protector wears a suit. What is not a suit is the hardware that was cut out
/// of Project NULL: the coils down his spine, a cuff on the left arm like the
/// player's, a blade on the right. A blank porcelain mask covers all of his head.
fn livery(k: &Kit, joint: &[V]) -> Vec<Part> {
    let mut parts = vec![
        Part::fixed(Bone::HEAD, |b| {
            shell(b, &HOOD, O);
            mask(b, k);
            for s in [-1., 1.] {
                let ear = V(s * 0.112, 1.625, -0.005);
                tube(b, ear, ear + X * (s * 0.014), 0.030, 0.026, k.dark, 18);
                tube(b, ear + X * (s * 0.014), ear + X * (s * 0.016), 0.012, 0.011, k.trim, 14);
            }
        }),
        Part::fixed(Bone::NECK, |b| {
            tube(b, Y * 1.44, Y * 1.515, 0.088, 0.078, INK, 24);
            tube(b, Y * 1.478, Y * 1.483, 0.0845, 0.084, k.trim, 24);
        }),
        Part::fixed(Bone::CHEST, |b| {
            // Eight coils down the spine, held by two rails.
            for i in 0..8 {
                let y = 1.05 + i as f32 * 0.047;
                let z = -0.150 - 0.020 * (i as f32 * 0.42).sin();
                tube(b, V(0., y, z), V(0., y + 0.020, z), 0.044, 0.044, k.plate, 20);
                tube(b, V(0., y + 0.022, z), V(0., y + 0.030, z), 0.036, 0.036, k.trim, 20);
            }
            for s in [-1., 1.] {
                tube(b, V(s * 0.052, 1.03, -0.145), V(s * 0.052, 1.43, -0.150), 0.009, 0.009, k.dark, 8);
                tube(b, V(s * 0.052, 1.43, -0.150), V(s * 0.072, 1.475, -0.030), 0.009, 0.007, k.dark, 8);
            }
            // The company pin.
            milled(b, V(0.088, 1.335, 0.137), V(0.022, 0.010, 0.006), 0.002, k.trim);
        }),
    ];
    let mut cuff = Part::fixed(Bone::L_ARM + 2, |b| launcher(b, k.trim));
    cuff.origin = joint[Bone::L_ARM + 3];
    cuff.axes = super::actor::hero::mount(joint);
    parts.push(cuff);
    let (elbow, wrist) = (joint[Bone::R_ARM + 2], joint[Bone::R_ARM + 3]);
    parts.push(Part::limb(Bone::R_ARM + 2, elbow, wrist, 1., |b| {
        tube(b, Y * -0.06, Y * -0.225, 0.062, 0.050, k.dark, 18);
        milled(b, V(-0.056, -0.15, 0.), V(0.030, 0.150, 0.052), 0.008, k.plate);
        // The blade runs along the outside of the arm and past the hand.
        milled(b, V(-0.066, -0.400, 0.), V(0.007, 0.480, 0.040), 0.003, 0x8d939c);
        milled(b, V(-0.066, -0.665, 0.004), V(0.005, 0.070, 0.022), 0.002, 0x8d939c);
        milled(b, V(-0.066, -0.430, 0.021), V(0.004, 0.420, 0.003), 0.001, k.trim);
    }));
    parts
}
/// The dark hood behind the mask, and the mask itself, in the format of [`MUZZLE`].
const HOOD: [super::mesh::Section; 12] = [
    (1478, 0, 0, 0, INK),
    (1482, 68, -70, 80, 0x16161a),
    (1500, 80, -92, 110, 0x16161a),
    (1530, 90, -102, 136, 0x16161a),
    (1560, 98, -112, 146, 0x1b1b20),
    (1600, 111, -124, 154, 0x1b1b20),
    (1640, 116, -128, 152, 0x1b1b20),
    (1680, 114, -124, 142, 0x1b1b20),
    (1720, 105, -114, 132, 0x16161a),
    (1755, 84, -94, 112, 0x16161a),
    (1786, 48, -62, 72, 0x16161a),
    (1798, 0, 0, 0, INK),
];
/// Outline of the mask: height, half width and depth in front of the ears, in
/// metres. `mask` draws a smooth surface through these.
const PORCELAIN: u32 = 0xc9c3b4;
const FACE: [(f32, f32, f32); 11] = [
    (1.490, 0.020, 0.112),
    (1.500, 0.044, 0.132),
    (1.520, 0.064, 0.150),
    (1.545, 0.080, 0.160),
    (1.580, 0.093, 0.166),
    (1.615, 0.101, 0.169),
    (1.650, 0.104, 0.166),
    (1.685, 0.101, 0.158),
    (1.720, 0.088, 0.145),
    (1.748, 0.066, 0.126),
    (1.766, 0.034, 0.102),
];
/// A point on the mask at a height, and an angle from the middle.
fn face(y: f32, a: f32) -> V {
    let k = FACE.windows(2).position(|w| y <= w[1].0).unwrap_or(FACE.len() - 2);
    let at = |i: i32| FACE[(k as i32 + i).clamp(0, FACE.len() as i32 - 1) as usize];
    let t = ((y - FACE[k].0) / (FACE[k + 1].0 - FACE[k].0)).clamp(0., 1.);
    // A curve through the four outlines around this height.
    let curve = |f: fn((f32, f32, f32)) -> f32| {
        let [p, q, r, s] = [-1, 0, 1, 2].map(|i| f(at(i)));
        q + 0.5 * t * (r - p + t * (2. * p - 5. * q + 4. * r - s + t * (3. * (q - r) + s - p)))
    };
    let (wide, deep) = (curve(|s| s.1), curve(|s| s.2));
    // Only the idea of a face: a brow, the bridge of a nose, and hollows for the
    // eyes that go deep enough for the black of the hood to show.
    let bump = |y0: f32, sy: f32, a0: f32, sa: f32| (-((y - y0) / sy).powi(2) - ((a.abs() - a0) / sa).powi(2)).exp();
    let shape = -0.013 * bump(1.648, 0.017, 0.40, 0.21) + 0.004 * bump(1.678, 0.012, 0.34, 0.30)
        + 0.011 * bump(1.606, 0.022, 0., 0.13)
        + 0.006 * bump(1.640, 0.024, 0., 0.10)
        - 0.004 * bump(1.556, 0.012, 0., 0.34);
    let out = V(a.sin(), 0., a.cos());
    V(a.sin() * wide, y, a.cos() * deep) + out * shape
}
/// The Protector's mask, and the seam of light down its middle.
fn mask(b: &mut Batch, k: &Kit) {
    const ROWS: i32 = 44;
    const COLUMNS: i32 = 40;
    let (low, high) = (FACE[0].0, FACE[FACE.len() - 1].0);
    let corner = |i: i32, j: i32| {
        let y = low + (high - low) * i as f32 / ROWS as f32;
        let a = 1.62 * (2. * j as f32 / COLUMNS as f32 - 1.);
        const D: f32 = 0.004;
        let up = face((y + D).min(high), a) - face((y - D).max(low), a);
        let side = face(y, a + 0.03) - face(y, a - 0.03);
        (face(y, a), cross(up * -1., side).unit())
    };
    b.color(PORCELAIN, 1.);
    for i in 0..ROWS {
        for j in 0..COLUMNS {
            for (p, n) in [corner(i, j), corner(i, j + 1), corner(i + 1, j + 1), corner(i + 1, j)] {
                super::mesh::emit(b, p, n);
            }
        }
    }
    for i in 6..40 {
        let at = |i: i32| face(low + (high - low) * i as f32 / 46., 0.) + Z * 0.0008;
        tube(b, at(i), at(i + 1), 0.0019, 0.0019, k.trim, 6);
    }
    // It has been hit before.
    for line in [
        &[(1.742, 0.16), (1.722, 0.30), (1.706, 0.27), (1.690, 0.44), (1.668, 0.62)][..],
        &[(1.706, 0.27), (1.700, 0.13), (1.684, 0.07)][..],
        &[(1.560, -0.52), (1.574, -0.66), (1.566, -0.80), (1.588, -0.98)][..],
    ] {
        for pair in line.windows(2) {
            tube(b, face(pair[0].0, pair[0].1), face(pair[1].0, pair[1].1), 0.0011, 0.0009, INK, 5);
        }
    }
}

/// Sealed helmet with a lit visor. Shares its shell with the first-person era
/// guard in mesh.rs, moved down slightly to fit this body's neck.
fn helmet(b: &mut Batch, k: &Kit) {
    const DROP: f32 = -0.014;
    let at = |x: f32, y: f32, z: f32| V(x, y + DROP, z);
    let mut rows = HELMET.to_vec();
    for row in &mut rows {
        // Recolour the shell bands for the kit, leaving glass and seals alone.
        if row.4 == STEEL || row.4 == ARMOR {
            row.4 = k.plate;
        }
    }
    shell(b, &rows, Y * DROP);
    visor(b, k.trim, Y * DROP);
    // Forehead camera.
    milled(
        b,
        at(0., 1.718, 0.141),
        V(0.067, 0.048, 0.044),
        0.009,
        k.dark,
    );
    let optic = at(0., 1.718, 0.163);
    tube(b, optic, optic + Z * 0.01, 0.017, 0.013, EDGE, 12);
    // Respirator grille with a filter on each side.
    milled(
        b,
        at(0., 1.559, 0.157),
        V(0.116, 0.087, 0.054),
        0.019,
        k.dark,
    );
    milled(b, at(0., 1.559, 0.184), V(0.081, 0.054, 0.005), 0.002, INK);
    for i in 0..5 {
        let y = 1.539 + i as f32 * 0.01;
        milled(b, at(0., y, 0.188), V(0.068, 0.004, 0.006), 0.001, ARMOR);
    }
    // Rear latch with an identification light, so allies read from behind.
    milled(
        b,
        at(0., 1.641, -0.148),
        V(0.154, 0.049, 0.037),
        0.011,
        k.dark,
    );
    milled(
        b,
        at(0., 1.641, -0.167),
        V(0.092, 0.008, 0.004),
        0.002,
        k.trim,
    );
    for s in [-1., 1.] {
        let filter = at(s * 0.077, 1.562, 0.096);
        tube(b, filter, filter + Z * 0.05, 0.042, 0.036, k.plate, 12);
        tube(
            b,
            filter + Z * 0.05,
            filter + Z * 0.053,
            0.027,
            0.026,
            INK,
            12,
        );
        let ear = at(s * 0.121, 1.62, 0.);
        tube(b, ear, ear + X * (s * 0.04), 0.06, 0.05, INK, 20);
        tube(
            b,
            ear + X * (s * 0.039),
            ear + X * (s * 0.043),
            0.026,
            0.025,
            k.trim,
            16,
        );
    }
}

/// The marksman's extra optic over the right eye.
fn rangefinder(b: &mut Batch, k: &Kit) {
    let p = V(-0.062, 1.64, 0.15);
    milled(b, p, V(0.05, 0.052, 0.05), 0.01, k.dark);
    tube(b, p + Z * 0.02, p + Z * 0.075, 0.021, 0.024, k.plate, 16);
    tube(b, p + Z * 0.075, p + Z * 0.077, 0.018, 0.018, k.trim, 16);
}

/// Neck seal. It hides the open neck of the headless trooper mesh.
fn collar(b: &mut Batch, k: &Kit, heavy: bool) {
    tube(b, Y * 1.385, Y * 1.515, 0.125, 0.098, INK, 24);
    tube(b, Y * 1.455, Y * 1.461, 0.1135, 0.1125, k.trim, 24);
    if heavy {
        // Raised guard plates that shield the sides of the head.
        for s in [-1., 1.] {
            milled(
                b,
                V(s * 0.155, 1.475, -0.01),
                V(0.03, 0.12, 0.2),
                0.012,
                k.plate,
            );
        }
        milled(b, V(0., 1.475, -0.15), V(0.24, 0.13, 0.03), 0.012, k.plate);
    }
}

/// Front plate, shoulder straps and the backpack power unit.
fn chest(b: &mut Batch, k: &Kit, heavy: bool) {
    let z = if heavy { 0.196 } else { 0.176 };
    let w = if heavy { 1.16 } else { 1. };
    milled(b, V(0., 1.292, z), V(0.29 * w, 0.17, 0.05), 0.022, k.plate);
    milled(
        b,
        V(0., 1.195, z - 0.004),
        V(0.25 * w, 0.045, 0.045),
        0.014,
        k.dark,
    );
    milled(
        b,
        V(0., 1.302, z + 0.026),
        V(0.2, 0.082, 0.012),
        0.005,
        k.dark,
    );
    sign(b, V(-0.082, 1.32, z + 0.0335), "VNS 09", 0.0047, 0x9aa3a0);
    milled(
        b,
        V(0., 1.362, z + 0.024),
        V(0.075, 0.006, 0.006),
        0.002,
        k.trim,
    );
    for s in [-1., 1.] {
        milled(
            b,
            V(s * 0.122 * w, 1.27, z + 0.02),
            V(0.034, 0.09, 0.024),
            0.007,
            k.dark,
        );
        for y in [1.225, 1.355] {
            socket(b, V(s * 0.125 * w, y, z + 0.024), Z, 0.008);
        }
        // Straps over the shoulders tie the front plate to the pack.
        tube(
            b,
            V(s * 0.105, 1.365, z - 0.02),
            V(s * 0.112, 1.432, 0.02),
            0.026,
            0.028,
            k.dark,
            10,
        );
        tube(
            b,
            V(s * 0.112, 1.432, 0.02),
            V(s * 0.1, 1.37, -0.15),
            0.028,
            0.026,
            k.dark,
            10,
        );
    }
    let back = if heavy { -0.215 } else { -0.19 };
    let size = if heavy {
        V(0.31, 0.33, 0.13)
    } else {
        V(0.25, 0.28, 0.08)
    };
    milled(b, V(0., 1.268, back), size, 0.028, k.dark);
    let rear = back - size.2 * 0.5;
    for i in 0..4 {
        let y = 1.178 + i as f32 * 0.055;
        milled(
            b,
            V(0., y, rear),
            V(size.0 * 0.78, 0.04, 0.026),
            0.009,
            k.plate,
        );
    }
    milled(
        b,
        V(0., 1.268, rear - 0.014),
        V(0.012, 0.2, 0.008),
        0.003,
        k.trim,
    );
    if heavy {
        for s in [-1., 1.] {
            // Coolant bottles make the silhouette unmistakable.
            let p = V(s * 0.115, 1.15, rear - 0.02);
            tube(b, p, p + Y * 0.25, 0.042, 0.042, k.plate, 16);
            tube(b, p + Y * 0.2, p + Y * 0.21, 0.043, 0.043, k.trim, 16);
        }
    }
}

/// Domed shoulder cap. It rides on the upper arm so it lifts with the weapon.
fn pauldron(b: &mut Batch, k: &Kit, s: f32) {
    let mut rows = PAULDRON;
    for row in &mut rows {
        row.4 = match row.4 {
            STEEL | ARMOR => k.plate,
            GRAPHITE => k.dark,
            other => other,
        };
    }
    rows[2].4 = k.trim;
    let p = V(s * 0.016, 0.004, 0.);
    shell(b, &rows, p);
    milled(b, p + X * (s * 0.112), V(0.01, 0.05, 0.11), 0.004, k.dark);
    for j in [-1., 0., 1.] {
        let q = p + V(s * 0.118, 0., j * 0.028);
        milled(b, q, V(0.004, 0.022, 0.015), 0.001, k.trim);
    }
}

/// Forearm cuff with an elbow cap.
fn bracer_plate(b: &mut Batch, k: &Kit, s: f32, heavy: bool) {
    let r = if heavy { 1.2 } else { 1. };
    milled(
        b,
        V(0., -0.004, -0.052),
        V(0.084 * r, 0.1, 0.044 * r),
        0.018,
        k.plate,
    );
    tube(b, Y * -0.075, Y * -0.205, 0.068 * r, 0.053 * r, k.dark, 16);
    let outer = V(s * 0.052 * r, -0.14, 0.);
    milled(b, outer, V(0.03, 0.115, 0.066), 0.009, k.plate);
    milled(
        b,
        outer + X * (s * 0.016),
        V(0.005, 0.07, 0.007),
        0.002,
        k.trim,
    );
}

/// Plate on the outside of the thigh.
fn thigh_plate(b: &mut Batch, k: &Kit, s: f32) {
    let p = V(s * 0.103, -0.175, 0.028);
    milled(b, p, V(0.04, 0.17, 0.12), 0.014, k.plate);
    milled(b, p + X * (s * 0.018), V(0.012, 0.11, 0.07), 0.004, k.dark);
    socket(b, p + V(s * 0.02, 0.066, 0.042), X * s, 0.007);
}

/// Knee cap and shin guard. The gap between them is the bending line.
fn shin_plate(b: &mut Batch, k: &Kit) {
    milled(
        b,
        V(0., 0.008, 0.083),
        V(0.122, 0.125, 0.05),
        0.022,
        k.plate,
    );
    milled(b, V(0., 0.008, 0.11), V(0.07, 0.065, 0.012), 0.005, k.dark);
    milled(b, V(0., -0.165, 0.052), V(0.112, 0.175, 0.05), 0.02, k.dark);
    milled(
        b,
        V(0., -0.165, 0.076),
        V(0.066, 0.14, 0.016),
        0.006,
        k.plate,
    );
}

/// Two-handed weapon. The origin is the middle of the pistol grip, the barrel
/// points along +Z, and the foregrip sits at FORE from tools/actor_poses.py.
fn carbine(b: &mut Batch, k: &Kit, look: Look) {
    let long = look == Look::Marksman;
    let heavy = look == Look::Enforcer;
    let fat = if heavy { 1.55 } else { 1. };
    // Pistol grip, trigger guard and receiver.
    milled(b, V(0., -0.012, -0.004), V(0.032, 0.105, 0.046), 0.01, INK);
    milled(b, V(0., 0.012, 0.052), V(0.012, 0.008, 0.07), 0.003, k.dark);
    milled(
        b,
        V(0., 0.072, 0.035),
        V(0.05 * fat, 0.07, 0.33),
        0.013,
        k.plate,
    );
    milled(b, V(0., 0.112, 0.03), V(0.026, 0.016, 0.28), 0.004, INK);
    // Stock, ending where it meets the shoulder in the aiming clip.
    milled(b, V(0., 0.066, -0.165), V(0.042, 0.06, 0.09), 0.012, k.dark);
    milled(b, V(0., 0.045, -0.222), V(0.044, 0.125, 0.03), 0.01, INK);
    // Handguard over the coils, then the muzzle.
    let muzzle = if long { 0.86 } else { 0.46 };
    milled(
        b,
        V(0., 0.066, 0.28),
        V(0.046 * fat, 0.056, 0.17),
        0.012,
        k.dark,
    );
    milled(b, V(0., 0.028, 0.27), V(0.036, 0.022, 0.1), 0.008, INK);
    for s in [-1., 1.] {
        milled(
            b,
            V(s * 0.0245 * fat, 0.07, 0.27),
            V(0.004, 0.006, 0.13),
            0.001,
            k.trim,
        );
        milled(
            b,
            V(s * 0.0265 * fat, 0.075, 0.05),
            V(0.004, 0.03, 0.12),
            0.0015,
            k.dark,
        );
    }
    let bore = 0.013 * fat;
    tube(
        b,
        V(0., 0.072, 0.34),
        V(0., 0.072, muzzle),
        bore,
        bore,
        STEEL,
        14,
    );
    let brake = V(0., 0.072, muzzle);
    tube(
        b,
        brake - Z * 0.02,
        brake + Z * 0.045,
        bore * 1.75,
        bore * 1.6,
        INK,
        14,
    );
    // Magazine ahead of the grip. The enforcer carries a drum.
    if heavy {
        tube(
            b,
            V(-0.04, -0.005, 0.15),
            V(0.04, -0.005, 0.15),
            0.065,
            0.065,
            k.dark,
            20,
        );
        tube(
            b,
            V(-0.043, -0.005, 0.15),
            V(0.043, -0.005, 0.15),
            0.026,
            0.026,
            k.trim,
            16,
        );
    } else {
        milled(b, V(0., -0.012, 0.135), V(0.03, 0.12, 0.056), 0.008, INK);
    }
    // Sight. The marksman's scope is what gives the type away in silhouette.
    if long {
        tube(
            b,
            V(0., 0.155, -0.07),
            V(0., 0.155, 0.17),
            0.024,
            0.03,
            INK,
            16,
        );
        tube(
            b,
            V(0., 0.155, 0.17),
            V(0., 0.155, 0.172),
            0.024,
            0.024,
            k.trim,
            16,
        );
        milled(b, V(0., 0.128, 0.05), V(0.018, 0.03, 0.1), 0.004, k.dark);
    } else {
        milled(b, V(0., 0.136, 0.04), V(0.034, 0.034, 0.07), 0.008, k.dark);
        milled(
            b,
            V(0., 0.138, 0.0045),
            V(0.016, 0.014, 0.003),
            0.001,
            k.trim,
        );
    }
}

/// Where the player's sheath hangs on the unposed body: the middle of the blade's
/// handle, then its flat side, tip and cutting edge. The handle rises over the
/// right shoulder.
pub(super) const SHEATH: (V, [V; 3]) = {
    const S: f32 = 0.5;
    const C: f32 = 0.8660254;
    (V(-0.150, 1.500, -0.160), [V(0., 0., 1.), V(S, -C, 0.), V(C, S, 0.)])
};

/// The launcher in one piece, as it is worn on a body.
fn launcher(b: &mut Batch, c: u32) {
    arsenal::vector(b, c);
    arsenal::drum(b, arsenal::DRUM, c);
}

/// Weapons on the player's own body. The clothes and plates come with the mesh.
pub(super) fn kit_of_null(joint: &[V]) -> Vec<Part> {
    let mut launcher = Part::fixed(Bone::L_ARM + 2, |b| launcher(b, ICE));
    launcher.origin = joint[Bone::L_ARM + 3];
    launcher.axes = super::actor::hero::mount(joint);
    let mut sheath = Part::fixed(Bone::CHEST, arsenal::sheath);
    (sheath.origin, sheath.axes) = SHEATH;
    vec![Part::fixed(WEAPON, arsenal::razor), launcher, sheath]
}

/// Vector perpendicular to both inputs.
pub(super) fn cross(a: V, b: V) -> V {
    V(
        a.1 * b.2 - a.2 * b.1,
        a.2 * b.0 - a.0 * b.2,
        a.0 * b.1 - a.1 * b.0,
    )
}

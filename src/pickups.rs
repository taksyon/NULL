//! Models for the things to pick up.
//!
//! Each kind looks like what it is and lies on its surface: chips of credit, a
//! crystal in its cradle, a case of rounds. They are a little larger than life and
//! give off a short glint now and then, so that they are found in the dark without
//! floating or spinning. The origin is the middle of the underside.
use super::district::ring;
use super::mesh::{milled, tube};
use super::*;

const DARK: u32 = 0x1d2229;
const CASE: u32 = 0x3a424c;
const PAPER: u32 = 0xc9c4b4;
const INK_LINE: u32 = 0x3b3f48;

pub(super) struct Pickups {
    models: Vec<Mesh>,
}

impl Pickups {
    pub unsafe fn load(legacy: bool) -> Self {
        Self { models: Item::ALL.iter().map(|&i| Mesh::build(legacy, |b| model(b, i))).collect() }
    }
    /// Draw everything still lying around near the camera.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, metal: &lamps::Slots) {
        for l in &g.loot {
            let far = (l.p - camera.eye).len();
            if far > 45. || !camera.sees(l.p, 0.4) {
                continue;
            }
            metal.set(g, &lamps::at(g, l.p + Y * 0.3));
            glPushMatrix();
            glTranslatef(l.p.0, l.p.1, l.p.2);
            // Whoever put the appointment card there wanted it to be read.
            glRotatef(if l.item == Item::Pass { 8. } else { turn(l.p) }, 0., 1., 0.);
            self.models[l.item as usize].draw();
            glPopMatrix();
        }
    }
}

/// Bottles and cans (toss.rs), in four labels each.
pub(super) struct Trinkets {
    models: Vec<Mesh>,
}
const LABELS: usize = 4;

impl Trinkets {
    pub unsafe fn load(legacy: bool) -> Self {
        let kinds = toss::Junk::ALL.iter().flat_map(|&k| (0..LABELS).map(move |i| (k, i)));
        Self { models: kinds.map(|(k, i)| Mesh::build(legacy, |b| junk(b, k, i))).collect() }
    }
    unsafe fn mesh(&self, b: &toss::Bit) {
        self.models[b.kind as usize * LABELS + b.label as usize % LABELS].draw();
    }
    /// Draw those near the camera. They are small, so far away nobody misses them.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, metal: &lamps::Slots) {
        for b in &g.bits {
            if (b.p - camera.eye).len() > 26. || !camera.sees(b.p, 0.2) {
                continue;
            }
            metal.set(g, &lamps::at(g, b.p + Y * 0.08));
            // Two axes across, so that the model's Y points where the top points.
            let side = armor::cross(b.up, if b.up.1.abs() < 0.9 { Y } else { X }).unit();
            let front = armor::cross(side, b.up);
            let row = |v: V, w: f32| [v.0, v.1, v.2, w];
            let m: [[f32; 4]; 4] = [row(side, 0.), row(b.up, 0.), row(front, 0.), row(b.p, 1.)];
            glPushMatrix();
            glMultMatrixf(m.as_ptr() as *const f32);
            self.mesh(b);
            glPopMatrix();
        }
    }
    /// Draw the one in the player's hand. `grip` is the frame the blade would have.
    pub unsafe fn in_hand(&self, g: &Game, grip: &[f32; 16]) {
        let Some(b) = &g.held else { return };
        glPushMatrix();
        glMultMatrixf(grip.as_ptr());
        // A bottle is held by its neck, upside down like a club; a can in the fist.
        match b.kind {
            // Lit, it is the right way up: nobody wants burning fuel on their sleeve.
            toss::Junk::Bottle if b.lit > 0. => glTranslatef(0., WICK - 0.15, 0.),
            toss::Junk::Bottle => {
                glTranslatef(0., 0.075, 0.);
                glRotatef(180., 1., 0., 0.);
            }
            toss::Junk::Can => glTranslatef(0., 0.005, 0.004),
        }
        self.mesh(b);
        glPopMatrix();
    }
}

/// How far above the fist a lit bottle ends, and where its rag burns.
const WICK: f32 = 0.055;
/// The place of that flame, for the frame of the hand.
pub(super) fn rag(grip: &[f32; 16]) -> V {
    V(grip[12] + grip[4] * WICK, grip[13] + grip[5] * WICK, grip[14] + grip[6] * WICK)
}

/// A body of revolution around Y. `rows` are (height, radius) from the bottom up.
/// Edges stay sharp where a height or a radius appears twice.
fn lathe(b: &mut Batch, rows: &[(f32, f32)], color: u32, solid: f32) {
    const N: usize = 20;
    b.color(color, solid);
    for pair in rows.windows(2) {
        let ((y0, r0), (y1, r1)) = (pair[0], pair[1]);
        let slope = V(y1 - y0, r0 - r1, 0.).unit();
        for i in 0..N {
            for (k, y, r) in [(i, y0, r0), (i, y1, r1), (i + 1, y1, r1), (i + 1, y0, r0)] {
                let (s, c) = (k as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
                b.normal(c * slope.0, slope.1, s * slope.0);
                b.vertex(V(c * r, y, s * r));
            }
        }
    }
}

/// A bottle or a can around its own middle.
fn junk(b: &mut Batch, kind: toss::Junk, label: usize) {
    match kind {
        toss::Junk::Bottle => {
            // Beer brown, wine green, clear spirits, and something blue nobody asks about.
            let glass = [0x4a2408, 0x0e3a1c, 0x5f7a72, 0x123a66][label];
            let paper = [0xb8a070, 0xc9c2a8, 0x7a1f28, 0xd8dcd8][label];
            let body = [
                (-0.140, 0.), (-0.140, 0.032), (-0.134, 0.036), (0.022, 0.036), (0.040, 0.033), (0.060, 0.022), (0.076, 0.0145),
                (0.112, 0.0125), (0.112, 0.0150), (0.122, 0.0150), (0.122, 0.0125), (0.130, 0.0125),
            ];
            lathe(b, &body, glass, 0.5);
            lathe(b, &[(0.126, 0.0142), (0.140, 0.0142), (0.140, 0.)], [0x9a7a30, 0x5c1c1c, 0x8f9498, 0x20242a][label], 1.);
            lathe(b, &[(-0.088, 0.0364), (-0.010, 0.0364)], paper, 1.);
            lathe(b, &[(-0.070, 0.0367), (-0.052, 0.0367)], [0x5c1c12, 0x20301c, 0xc9c2a8, 0x1c4a8a][label], 1.);
            lathe(b, &[(-0.030, 0.0367), (-0.026, 0.0367)], [0x5c1c12, 0x20301c, 0xc9c2a8, 0x1c4a8a][label], 1.);
        }
        toss::Junk::Can => {
            let paint = [0x8a1420, 0x14506a, 0x2a6a34, 0x24262c][label];
            let stripe = [0xc9c4b4, 0xd89030, 0xc9c4b4, 0x3ad0c0][label];
            const TIN: u32 = 0xa9adb2;
            // A dished bottom, the shoulder, and a lid set a little lower than its rim.
            lathe(b, &[(-0.054, 0.), (-0.058, 0.021), (-0.061, 0.024), (-0.054, 0.033)], TIN, 1.);
            lathe(b, &[(-0.054, 0.033), (0.045, 0.033)], paint, 1.);
            lathe(b, &[(0.045, 0.033), (0.056, 0.027), (0.061, 0.0275), (0.061, 0.0258), (0.0555, 0.0250), (0.0555, 0.)], TIN, 1.);
            lathe(b, &[(-0.012, 0.0332), (0.016, 0.0332)], stripe, 1.);
            lathe(b, &[(0.022, 0.0332), (0.0245, 0.0332)], stripe, 1.);
            // It has been opened. That is why it was lying around.
            slab(b, V(0., 0.0558, -0.012), X * 0.007, Z * 0.008, 0.0003, 0x0c0d10);
            slab(b, V(0., 0.0568, 0.004), X * 0.0065, Z * 0.0105, 0.0006, 0x8f9498);
        }
    }
}

/// The way it would fly, as a row of dots, and a ring where it would land.
pub(super) fn arc(b: &mut Batch, g: &Game, camera: &hall::Camera) {
    if g.held.is_none() || g.frozen() || g.remote.is_some() {
        return;
    }
    let (mut p, mut v) = g.lob();
    // Only what is near the plane of the throw can be in the way.
    let flat = v.flat().unit();
    let side = V(-flat.2, 0., flat.0);
    let scene: Vec<Block> = g
        .scene()
        .into_iter()
        .filter(|s| ((s.p - p).dot(side)).abs() < s.h.0 + s.h.2 && (s.p - p).dot(flat) > -s.h.0 - s.h.2)
        .collect();
    const STEP: f32 = 1. / 20.;
    let up = armor::cross(camera.right, camera.forward);
    let n = camera.forward * -1.;
    for i in 0..50 {
        v.1 -= toss::DROP * STEP;
        let (d, far) = (v.unit(), v.len() * STEP);
        let hit = scene.iter().map(|s| (s.ray(p, d), s)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((t, s)) = hit.filter(|h| h.0 < far) {
            let at = p + d * t;
            let face = combat::face_of(s, at);
            let u = armor::cross(face, if face.1.abs() < 0.9 { Y } else { X }).unit();
            ring(b, at + face * 0.02, u, armor::cross(face, u), 0.10, 0.012, 0xffd9a0, 24);
            return;
        }
        p = p + d * far;
        let size = 0.0016 * (p - camera.eye).len();
        if i < 2 || size > 0.03 {
            continue;
        }
        b.color(0xffd9a0, 1.);
        b.normal(n.0, n.1, n.2);
        for q in [camera.right * -1., up * -1., camera.right, up] {
            b.vertex(p + q * size);
        }
    }
}

/// The same for a body, while FIRE is held: faint dots, and the outline of the place
/// where it comes down (heave.rs).
pub(super) fn landing(b: &mut Batch, g: &Game, camera: &hall::Camera) {
    if g.windup.is_none_or(|t| t < 0.16) || g.frozen() || g.remote.is_some() {
        return;
    }
    let (way, end) = g.arch();
    let up = armor::cross(camera.right, camera.forward);
    let n = camera.forward * -1.;
    const TINT: u32 = 0xffd9a0;
    for p in way.iter().skip(5) {
        let size = 0.0024 * (*p - camera.eye).len();
        b.color(TINT, 1.);
        b.normal(n.0, n.1, n.2);
        for q in [camera.right * -1., up * -1., camera.right, up] {
            b.vertex(*p + q * size);
        }
    }
    let (Some(at), Some(face)) = (way.last(), end) else { return };
    let u = armor::cross(face, if face.1.abs() < 0.9 { Y } else { g.dir().flat().unit() }).unit();
    ring(b, *at + face * 0.025, u, armor::cross(face, u), 0.42, 0.014, TINT, 40);
}

/// Which way a thing at this place lies, in degrees. Nobody put them down neatly.
fn turn(p: V) -> f32 {
    chance((p.0 * 131. + p.2 * 71. + p.1 * 17.) as i32 as u32) * 360.
}

/// The glint: a star with four points that opens and closes every few seconds. It
/// belongs to the stream of small things, whose bright colours shine by themselves.
pub(super) fn glints(b: &mut Batch, g: &Game, camera: &hall::Camera) {
    for l in &g.loot {
        let at = l.p + Y * 0.16;
        let far = (at - camera.eye).len();
        if far > 20. || far < 0.7 || !camera.sees(at, 0.3) {
            continue;
        }
        let phase = (g.clock * 0.38 + chance((l.p.0 * 53. + l.p.2 * 29.) as i32 as u32)).fract();
        let open = (phase * std::f32::consts::PI / 0.16).sin() * (phase < 0.16) as u8 as f32;
        if open <= 0.01 {
            continue;
        }
        let up = armor::cross(camera.right, camera.forward);
        let n = camera.forward * -1.;
        b.color(item_color(l.item), 1.);
        b.normal(n.0, n.1, n.2);
        // Two thin diamonds, one across and one upright.
        let size = open * (0.05 + 0.012 * far);
        for (long, thin) in [(camera.right, up), (up, camera.right)] {
            let (long, thin) = (long * size, thin * (size * 0.07));
            for q in [long * -1., thin * -1., long, thin] {
                b.vertex(at + q);
            }
        }
    }
}

/// A sheet with lines on it, turned by `angle` radians.
fn sheet(b: &mut Batch, y: f32, size: (f32, f32), angle: f32, paper: u32, ink: u32, lines: i32) {
    let (s, c) = angle.sin_cos();
    let (u, v) = (V(c, 0., s), V(-s, 0., c));
    let mut plate = |x: f32, z: f32, w: f32, d: f32, y: f32, color: u32| {
        b.color(color, 1.);
        b.normal(0., 1., 0.);
        b.quad(u * (x - w * 0.5) + v * (z - d * 0.5) + Y * y, v * d, u * w);
    };
    plate(0., 0., size.0, size.1, y, paper);
    for i in 0..lines {
        // Paragraphs of uneven length.
        let long = size.0 * (0.52 + 0.28 * chance(i as u32 * 7 + (y * 1e4) as u32));
        let z = size.1 * (-0.38 + 0.76 * i as f32 / lines as f32);
        plate(-size.0 * 0.40 + long * 0.5, z, long, size.1 * 0.016, y + 0.0006, ink);
    }
}

fn model(b: &mut Batch, item: Item) {
    let trim = item_color(item);
    match item {
        // Three chips, fanned out, each with a lit edge.
        Item::Credits => {
            for (i, a) in [-0.5f32, 0.1, 0.62].into_iter().enumerate() {
                let y = 0.007 + i as f32 * 0.011;
                let (s, c) = a.sin_cos();
                let (u, v) = (V(c, 0., s), V(-s, 0., c));
                let at = u * 0.020 * a + v * 0.012 * a + Y * y;
                for (d, color) in [(0.0045, CASE), (0.0052, trim)] {
                    // The body, then a thin line of light around it.
                    let (w, l) = if color == trim { (0.0375, 0.0595) } else { (0.036, 0.058) };
                    let h = if color == trim { 0.0012 } else { d };
                    slab(b, at, u * w, v * l, h, color);
                }
                slab(b, at + Y * 0.0046 + v * 0.022, u * 0.024, v * 0.008, 0.0006, trim);
            }
        }
        // A slate that is still switched on.
        Item::Intel => {
            slab(b, Y * 0.007, X * 0.105, Z * 0.075, 0.007, DARK);
            slab(b, Y * 0.0142, X * 0.092, Z * 0.062, 0.0004, 0x0d2830);
            for i in 0..6 {
                let long = 0.040 + 0.036 * chance(i * 5 + 3);
                slab(b, V(-0.084 + long, 0.0148, -0.046 + i as f32 * 0.017), X * long, Z * 0.0022, 0.0003, trim);
            }
        }
        // A crystal held by three claws.
        Item::Shard => {
            tube(b, Y * 0.0, Y * 0.022, 0.050, 0.044, DARK, 24);
            ring(b, Y * 0.0226, Z, X, 0.040, 0.004, trim, 28);
            for k in 0..3 {
                let a = k as f32 * std::f32::consts::TAU / 3. + 0.4;
                let out = V(a.cos(), 0., a.sin());
                tube(b, out * 0.040 + Y * 0.018, out * 0.044 + Y * 0.070, 0.0045, 0.0035, CASE, 8);
                tube(b, out * 0.044 + Y * 0.070, out * 0.024 + Y * 0.094, 0.0035, 0.002, CASE, 8);
            }
            crystal(b, Y * 0.030, V(0.08, 1., 0.05), 0.021, 0.165, trim);
            crystal(b, V(0.013, 0.030, 0.008), V(0.42, 1., 0.12), 0.011, 0.085, 0xff3aa6);
            crystal(b, V(-0.012, 0.030, -0.006), V(-0.5, 1., -0.2), 0.010, 0.070, 0xff3aa6);
        }
        // An appointment card, folded once and standing like a little tent, with the
        // time on it. The strip along the top is printed in ink that glows, which is
        // what makes somebody walking past look down.
        Item::Pass => {
            for s in [-1., 1.] {
                let (foot, top) = (V(0., 0.002, s * 0.050), Y * 0.135);
                let half = X * 0.105;
                let n = V(0., 0.38, s * 0.92);
                b.color(0xd8d2c0, 0.8);
                for (n, k) in [(n, 1.), (n * -1., -1.)] {
                    b.normal(n.0, n.1, n.2);
                    for p in [foot - half * k, foot + half * k, top + half * k, top - half * k] {
                        b.vertex(p + n * 0.0006);
                    }
                }
                let along = (top - foot).unit();
                for (up, wide, tall, tint) in [(0.112, 0.086, 0.014, 0x38f2f4), (0.076, 0.050, 0.020, INK_LINE), (0.046, 0.078, 0.004, INK_LINE), (0.032, 0.066, 0.004, INK_LINE)] {
                    let mid = foot + along * up + n * 0.0012;
                    b.color(tint, 0.7);
                    b.normal(n.0, n.1, n.2);
                    for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                        b.vertex(mid + X * (x * wide * s) + along * (y * tall * 0.5));
                    }
                }
            }
        }
        // A pass on its cord.
        Item::Card => {
            slab(b, Y * 0.004, X * 0.033, Z * 0.052, 0.002, 0xc8ced4);
            slab(b, V(0., 0.0064, -0.030), X * 0.033, Z * 0.011, 0.0004, 0x1f7f92);
            slab(b, V(-0.012, 0.0064, 0.006), X * 0.013, Z * 0.016, 0.0004, INK_LINE);
            slab(b, V(0.0, 0.0064, 0.040), X * 0.026, Z * 0.0025, 0.0004, trim);
            // The cord lies in a loose loop.
            let point = |i: i32| {
                let a = i as f32 / 26. * std::f32::consts::TAU;
                V(0.075 * a.sin() * (1. + 0.25 * (a * 2.).cos()), 0.004, -0.052 - 0.085 * (1. - a.cos()))
            };
            for i in 0..26 {
                tube(b, point(i), point(i + 1), 0.0028, 0.0028, 0x2a7f8f, 6);
            }
        }
        // A cell of Flux: a lit core between two caps, behind four rods.
        Item::Cell => {
            for (y, h) in [(0., 0.030), (0.155, 0.026)] {
                tube(b, Y * y, Y * (y + h), 0.042, 0.042, CASE, 24);
                tube(b, Y * (y + h * 0.35), Y * (y + h * 0.6), 0.0435, 0.0435, trim, 24);
            }
            tube(b, Y * 0.030, Y * 0.155, 0.017, 0.017, trim, 18);
            for k in 0..4 {
                let a = (k as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
                let out = V(a.cos(), 0., a.sin()) * 0.034;
                tube(b, out + Y * 0.028, out + Y * 0.158, 0.0042, 0.0042, 0x8a949c, 8);
            }
            tube(b, Y * 0.181, Y * 0.196, 0.014, 0.012, 0x9a6a3a, 14);
        }
        // An open case with one round of every sort.
        Item::Ammo => {
            milled(b, Y * 0.030, V(0.20, 0.060, 0.115), 0.008, CASE);
            slab(b, Y * 0.0602, X * 0.088, Z * 0.046, 0.0008, DARK);
            for (i, c) in ROUND_COLORS.iter().enumerate() {
                let at = V(-0.066 + (i % 5) as f32 * 0.033, 0.058, if i < 5 { -0.020 } else { 0.020 });
                tube(b, at, at + Y * 0.022, 0.0095, 0.0095, 0x8a8f96, 12);
                tube(b, at + Y * 0.022, at + Y * 0.036, 0.0085, 0.003, *c, 12);
            }
            slab(b, V(0., 0.030, 0.0582), X * 0.070, Y * 0.004, 0.0006, trim);
        }
        // A field dressing case.
        Item::Supplies => {
            milled(b, Y * 0.050, V(0.26, 0.10, 0.17), 0.014, 0x9aa3a8);
            slab(b, Y * 0.1005, X * 0.040, Z * 0.012, 0.0008, 0xff4060);
            slab(b, Y * 0.1005, X * 0.012, Z * 0.040, 0.0008, 0xff4060);
            slab(b, Y * 0.055, X * 0.1312, Z * 0.0862, 0.002, DARK);
            for x in [-0.075, 0.075] {
                slab(b, V(x, 0.056, 0.087), X * 0.012, Z * 0.003, 0.010, 0x59636c);
            }
            tube(b, V(-0.04, 0.066, 0.092), V(0.04, 0.066, 0.092), 0.006, 0.006, DARK, 10);
        }
        // A sealed drive with the seal of the company on it.
        Item::Evidence => {
            milled(b, Y * 0.022, V(0.15, 0.044, 0.105), 0.007, DARK);
            for i in 0..5 {
                slab(b, V(-0.048 + i as f32 * 0.014, 0.0444, 0.), X * 0.0035, Z * 0.036, 0.0008, CASE);
            }
            ring(b, V(0.040, 0.0452, 0.), Z, X, 0.022, 0.004, trim, 28);
            ring(b, V(0.040, 0.0452, 0.), Z, X, 0.009, 0.009, trim, 18);
            slab(b, V(0., 0.022, 0.0528), X * 0.055, Y * 0.003, 0.0006, trim);
        }
        // Loose pages.
        Item::Note => {
            sheet(b, 0.0016, (0.17, 0.235), 0.22, 0xa8a496, INK_LINE, 0);
            sheet(b, 0.0034, (0.17, 0.235), -0.10, 0xb8b3a4, INK_LINE, 0);
            sheet(b, 0.0052, (0.17, 0.235), 0.04, PAPER, INK_LINE, 12);
        }
        // A plan, half unrolled, with its drawing in light.
        Item::Blueprint => {
            slab(b, V(0., 0.0016, 0.055), X * 0.17, Z * 0.085, 0.0008, 0x17324c);
            for i in 0..7 {
                slab(b, V(-0.15 + i as f32 * 0.05, 0.0028, 0.055), X * 0.0007, Z * 0.078, 0.0002, 0x4f8fb4);
            }
            for i in 0..4 {
                slab(b, V(0., 0.0028, 0. + i as f32 * 0.037), X * 0.16, Z * 0.0007, 0.0002, 0x4f8fb4);
            }
            // The outline of a launcher.
            for (x, z, w, d) in [
                (-0.03, 0.040, 0.085, 0.0014),
                (-0.03, 0.078, 0.085, 0.0014),
                (-0.115, 0.059, 0.0014, 0.0195),
                (0.055, 0.050, 0.0014, 0.0100),
                (0.085, 0.060, 0.030, 0.0014),
                (0.085, 0.050, 0.030, 0.0014),
            ] {
                slab(b, V(x, 0.0032, z), X * w, Z * d, 0.0002, trim);
            }
            tube(b, V(-0.178, 0.027, -0.045), V(0.178, 0.027, -0.045), 0.026, 0.026, 0x1d3d5a, 22);
            for x in [-0.1, 0.1] {
                tube(b, V(x - 0.006, 0.027, -0.045), V(x + 0.006, 0.027, -0.045), 0.0275, 0.0275, trim, 22);
            }
        }
    }
}

/// A flat box from its middle, two half edges and half its height. Works for boxes
/// that stand on edge as well: the third axis follows from the first two.
fn slab(b: &mut Batch, at: V, u: V, v: V, h: f32, c: u32) {
    let n = armor::cross(v, u).unit() * h;
    b.color(c, 1.);
    for (a, p, q) in [(n, u, v), (u, v, n), (v, n, u)] {
        for s in [-1., 1.] {
            let face = a.unit() * s;
            b.normal(face.0, face.1, face.2);
            b.quad(at + a * s - p - q, p * 2., q * 2.);
        }
    }
}

/// A six-sided crystal that starts at `at` and points along `way`.
fn crystal(b: &mut Batch, at: V, way: V, r: f32, long: f32, c: u32) {
    let up = way.unit();
    let u = armor::cross(up, Z).unit();
    let v = armor::cross(up, u);
    // Where the outline is, as (radius, height): a waist, shoulders and a tip.
    let rows = [(0.55, 0.), (1., 0.28), (0.86, 0.70), (0., 1.)];
    let point = |k: usize, (w, h): (f32, f32)| {
        let a = k as f32 / 6. * std::f32::consts::TAU;
        at + up * (h * long) + (u * a.cos() + v * a.sin()) * (w * r)
    };
    for k in 0..6 {
        // Neighbouring faces differ a little, or the light would hide the edges. Red
        // stays full, because that is what makes the colour shine.
        let shade = [1., 0.45, 0.8, 0.3, 0.9, 0.6][k];
        let part = |s: u32| ((c >> s & 255) as f32 * shade) as u32;
        b.color(c & 0xff0000 | part(8) << 8 | part(0), 1.);
        for pair in rows.windows(2) {
            let q = [point(k, pair[0]), point(k + 1, pair[0]), point(k + 1, pair[1]), point(k, pair[1])];
            let n = armor::cross(q[1] - q[0], q[3] - q[0]).unit();
            let n = if n.dot(q[0] - at - up * (up.dot(q[0] - at))) < 0. { n * -1. } else { n };
            b.normal(n.0, n.1, n.2);
            q.into_iter().for_each(|p| b.vertex(p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_item_has_a_model_that_lies_on_its_surface() {
        for &item in Item::ALL {
            let mut b = Batch::default();
            model(&mut b, item);
            assert!(b.count() > 40 && b.count().is_multiple_of(4), "{item:?}");
            let (mut low, mut high, mut wide) = (9f32, 0f32, 0f32);
            for (p, n, _) in b.corners() {
                low = low.min(p[1]);
                high = high.max(p[1]);
                wide = wide.max(p[0].abs()).max(p[2].abs());
                // Very thin parts have short normals, which the shader stretches.
                let long = V(n[0], n[1], n[2]).len();
                assert!((0.05..1.01).contains(&long), "{item:?} normal {long}");
            }
            assert!((-0.004..0.004).contains(&low) && high < 0.24 && wide < 0.25, "{item:?} {low} {high} {wide}");
            // Something on it shines, except on plain paper.
            let lit = b.corners().any(|(_, _, c)| c[0].max(c[1]).max(c[2]) > 0.94);
            assert_eq!(lit, item != Item::Note, "{item:?}");
        }
    }
}

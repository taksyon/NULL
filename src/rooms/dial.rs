//! The lit scale of a radio that is on, and the pointer that slides to the next station.
use super::*;
use fittings::skin::GLOW;
use radio::{CRACKLE, STATIONS};

/// The window of the scale on the model: from left to right for whoever looks at it, and from bottom to
/// top above the underside, in metres. Then how far it lies in front of the middle.
const ACROSS: (f32, f32) = (-0.156, 0.130);
const UP: (f32, f32) = (0.200, 0.226);
const FRONT: f32 = 0.0965;
/// Warm light of a small bulb, and the pointer in front of it.
const LAMP: u32 = 0x5a3210;
const MARK: u32 = 0x9a6a30;
const POINTER: u32 = 0xff6a3a;
/// The ends of the scale, in megahertz.
const BAND: (f32, f32) = (86., 109.);

/// Where a station is on the scale, 0 to 1.
fn place(k: usize) -> f32 {
    let megahertz: f32 = STATIONS[k].0.parse().unwrap_or(BAND.0);
    (megahertz - BAND.0) / (BAND.1 - BAND.0)
}

/// Draw the scale of radio `i`. False if it is off or too far away for so small a thing.
pub fn show(batch: &mut Batch, g: &Game, i: usize, eye: V) -> bool {
    let (set, r) = (&radio::sets()[i], &g.radios[i]);
    let Some(k) = r.station.filter(|_| (set.p - eye).len() < 24.) else { return false };
    let (s, c) = set.turn.sin_cos();
    let (right, out) = (V(c, 0., -s), V(s, 0., c));
    if (eye - set.p).dot(out) < 0. {
        return false;
    }
    let mut quad = |from: f32, to: f32, low: f32, high: f32, lift: f32, ink: u32| {
        batch.tex(GLOW, 1., 0.);
        batch.color(ink, 1.);
        let at = |x: f32, y: f32| {
            let wide = ACROSS.0 + (ACROSS.1 - ACROSS.0) * x;
            set.p + right * wide + Y * (UP.0 + (UP.1 - UP.0) * y) + out * (FRONT + lift)
        };
        for p in [at(from, low), at(to, low), at(to, high), at(from, high)] {
            emit(batch, p, out);
        }
    };
    quad(0., 1., 0., 1., 0., LAMP);
    // Every two megahertz a mark, every fourth one longer.
    for n in 0..12 {
        let x = (n as f32 * 2. + 0.5) / (BAND.1 - BAND.0);
        quad(x, x + 0.006, if n % 4 == 0 { 0.35 } else { 0.6 }, 0.92, 0.0004, MARK);
    }
    // The dial is only ever turned upwards. From the end of the scale it comes back to the first station.
    let from = if k == 0 { 0. } else { place(k - 1) };
    let t = (r.since / CRACKLE).clamp(0., 1.);
    let x = from + (place(k) - from) * t * t * (3. - 2. * t);
    quad(x - 0.007, x + 0.007, 0.04, 0.96, 0.0008, POINTER);
    true
}

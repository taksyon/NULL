//! What the display shows at the grand piano: one quiet line of help, and on the keys the
//! names of the computer's keys that play them.
//!
//! The names fade once somebody has found the way around, and come back for a moment when the
//! octave changes. Everything else on the display would only be in the way of the music.
use super::*;
use piano::{beside, black, FOOT, HEIGHT};

/// Where the fingers of whoever plays would touch a key.
fn finger(key: u8) -> V {
    let (h, v) = if black(key) { (HEIGHT + 0.0115, -0.098) } else { (HEIGHT, -0.052) };
    V(FOOT.0 + v, FOOT.1 + h, FOOT.2 - beside(key))
}

pub(super) unsafe fn draw(g: &Game, set: &Settings, lens: &Lens) {
    let x = lens.width / 2.;
    let clear = g.piano.guidance();
    if clear > 0.02 {
        for (code, key) in g.piano.labels() {
            let (kx, ky, ahead) = lens.at(finger(key));
            let name = keys::name(code);
            if !ahead || name.len() > 2 {
                continue;
            }
            // The rest of the display is made of light, so names fade towards the colour below them.
            let (from, to) = if black(key) { (0x0b0b0cu32, 0xffc97au32) } else { (0xb0a489, 0x1c130c) };
            let mix = |s: u32| ((from >> s & 255) as f32 * (1. - clear) + (to >> s & 255) as f32 * clear) as u32;
            centered(kx, ky - 4., &name, if black(key) { 1.15 } else { 1.5 }, mix(16) << 16 | mix(8) << 8 | mix(0));
        }
    }
    if !g.piano.seated {
        return;
    }
    // Middle C is C4.
    let octave = format!("C{}", g.piano.base / 12 - 1);
    let row = |code: i32| keys::name(code);
    let parts = [
        (format!("{} - {}  AND  {} - {}", row(29), row(56), row(20), row(19)), "KEYS"),
        ("SPACE".into(), "PEDAL"),
        ("WHEEL".into(), octave.as_str()),
        ("UP DOWN".into(), g.piano.touch()),
        (row(9), "STAND UP"),
    ];
    let z = 1.4;
    let wide: f32 = parts.iter().map(|(a, b)| measure(a, z) + 10. + measure(b, z) + 30.).sum::<f32>() - 30.;
    let mut at = x - wide * 0.5;
    rect(at - 16., 682., wide + 32., 24., INK, 0.55);
    for (key, what) in &parts {
        text(at, 689., key, z, GOLD);
        at += measure(key, z) + 10.;
        text(at, 689., what, z, DIM);
        at += measure(what, z) + 30.;
    }
    if g.piano.pedal {
        rect(x - 60., 678., 120., 2., GOLD, 0.8);
    }
    if set.subtitles {
        subtitles(g, x, SPEECH);
    }
}

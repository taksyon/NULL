//! How the rooms are furnished in which people are asked, kept and forgotten: the consent room
//! with its mirror, the cells, and what the fire left of Project NULL.
//!
//! gear.rs says where each piece stands and what of it is solid, parts.rs has the small parts.
use super::parts::*;
use super::*;
use level::plans::gear::{Unit, Gear, UNITS};

pub fn build(b: &mut Builder) {
    for unit in UNITS {
        piece(b, unit);
    }
}
/// One of them, if it is described in this file.
pub fn piece(b: &mut Builder, unit: &Unit) {
    {
        let k = &mut bench(b, unit);
        match unit.what {
            Gear::Interview => interview(k),
            Gear::Mirror => mirror(k),
            Gear::Listening => listening(k),
            Gear::Tapes => tapes(k),
            Gear::Doorway => doorway(k),
            Gear::Blind(w) => blind(k, w),
            Gear::Bunk(state) => bunk(k, state),
            Gear::Basin => basin(k),
            Gear::Hatch(i) => hatch(k, i as usize),
            Gear::Post => post(k),
            Gear::Hooks => hooks(k),
            Gear::Bulkhead(color) => bulkhead(k, color),
            Gear::Tripod => tripod(k),
            Gear::Kennel => kennel(k),
            Gear::Stand => stand(k),
            Gear::Ruin => ruin(k),
            _ => {}
        }
        k.b.fine = false;
    }
}

const STEEL: Paint = metal(0x747b7f, 0.46);

/// A lamp for ships and for cells: cast iron, thick glass, a cage. Its cable runs up the wall.
fn bulkhead(k: &mut Bench, color: u32) {
    let h = 2.72;
    let iron = plain(0x3a4144, 0.7);
    // Turned on a lathe whose axis points out of the wall.
    let mut d = k.part(V(0., h, 0.), 0., -90.);
    d.lathe(O, &[(0.150, 0.), (0.152, 0.014), (0.128, 0.022), (0.128, 0.050), (0.118, 0.058), (0.102, 0.058)], iron, 22);
    d.lathe(Y * 0.052, &[(0.101, 0.), (0.101, 0.028), (0.090, 0.058), (0.060, 0.082), (0.0, 0.092)], Paint(GLOW, color, 1.), 20);
    for r in [(0.118, 0.066), (0.106, 0.106)] {
        d.hoop(Y * r.1, (X, Z), r.0, 0.0055, iron);
    }
    for i in 0..6 {
        let a = (30. + 60. * i as f32).to_radians();
        let p = |r: f32, y: f32| V(a.cos() * r, y, a.sin() * r);
        d.hose(&[p(0.119, 0.056), p(0.118, 0.090), p(0.100, 0.122), p(0.060, 0.148), p(0.012, 0.156)], 0.0055, iron);
    }
    d.b.fine = true;
    for i in 0..4 {
        let a = (45. + 90. * i as f32).to_radians();
        d.drum(V(a.cos() * 0.139, 0.012, a.sin() * 0.139), V(a.cos() * 0.139, 0.020, a.sin() * 0.139), (0.009, 0.008), ZINC, 8);
    }
    d.b.fine = false;
    k.pin(V(0., h + 0.12, 0.022), V(0., 4.6, 0.022), 0.010, ZINC);
    k.cuff(V(0., h + 0.115, 0.022), V(0., h + 0.165, 0.022), 0.016, iron);
    for y in [3.2, 3.8, 4.35] {
        k.block(V(0., y, 0.014), V(0.055, 0.018, 0.028), ZINC);
    }
}

/// Where the Retriever is kept between two hunts: a crate of steel with padding for its back,
/// clamps for its shoulders, and hoses that feed it. The tubes at the edges tell from afar
/// whether it is at home. Half of them have died.
fn kennel(k: &mut Bench) {
    let shell = Paint(PLATE, 0x4a5444, 0.85);
    let dark = plain(0x23271f, 0.75);
    k.board(V(0., 1.25, -0.495), V(1.10, 2.50, 0.15), 0.010, shell);
    k.board(V(0., 2.44, -0.02), V(0.90, 0.12, 0.80), 0.006, shell);
    for s in [-1., 1.] {
        k.board(V(s * 0.50, 1.25, -0.02), V(0.10, 2.50, 0.80), 0.010, shell);
        // Ribs pressed into the sheet, a rubber seal, and the hinges of a door that it tore off.
        for i in 0..6 {
            k.block(V(s * 0.553, 0.24 + 0.40 * i as f32, -0.04), V(0.008, 0.055, 0.66), shell);
        }
        k.block(V(s * 0.445, 1.22, 0.372), V(0.012, 2.30, 0.014), RUBBER);
        // One long channel for the tubes.
        let u = s * 0.503;
        k.block(V(u, 1.27, 0.384), V(0.040, 2.24, 0.010), dark);
        for i in 0..5 {
            let y = 0.22 + 0.44 * i as f32;
            let lit = !(s > 0. && i % 3 == 1 || s < 0. && i == 3);
            let glass = if lit { Paint(GLOW, 0xb6e84c, 1.) } else { plain(0x565a4c, 0.14) };
            k.pin(V(u, y + 0.022, 0.396), V(u, y + 0.398, 0.396), 0.0085, glass);
            for h in [y + 0.012, y + 0.408] {
                k.block(V(u, h, 0.395), V(0.024, 0.026, 0.022), plain(0x6d7067, 0.6));
            }
        }
    }
    for y in [0.42, 2.02] {
        k.drum(V(-0.562, y - 0.06, 0.365), V(-0.562, y + 0.06, 0.365), (0.016, 0.016), ZINC, 10);
        k.block(V(-0.553, y, 0.31), V(0.006, 0.10, 0.09), ZINC);
    }
    // Quilted padding, greasy from its back.
    let skin = hide(0x3d3022, 0.62);
    for i in 0..5 {
        for s in [-1., 1.] {
            k.pillow(V(s * 0.185, 0.40 + 0.385 * i as f32, -0.395), V(0.365, 0.38, 0.075), skin);
        }
    }
    // Two arms on each side, padded, with a piston each.
    for (y, reach) in [(1.45, 0.10), (0.78, 0.12)] {
        for s in [-1., 1.] {
            k.board(V(s * 0.415, y, -0.10), V(0.055, 0.085, 0.30), 0.008, plain(0x5e6350, 0.6));
            k.pillow(V(s * (0.40 - reach * 0.28), y, -0.06), V(0.045, 0.10, 0.20), RUBBER);
            k.pin(V(s * 0.446, y - 0.17, -0.20), V(s * 0.416, y - 0.02, -0.05), 0.012, CHROME);
            k.pin(V(s * 0.448, y - 0.22, -0.24), V(s * 0.440, y - 0.14, -0.17), 0.019, dark);
        }
    }
    // It stands on a grate, above a tray.
    k.block(V(0., 0.010, -0.02), V(0.88, 0.020, 0.76), plain(0x14150f, 0.9));
    k.stick(TILE_VENT, V(0., 0.0215, -0.02), (X * 0.86, Z * -0.74), 0x8d9180, 1.);
    // What it lives on: two hoses from the ceiling, four that end in plugs behind its neck.
    let green = plain(0x4a5138, 0.55);
    for s in [-1., 1.] {
        k.hose(&[V(s * 0.42, 4.6, -0.36), V(s * 0.40, 3.9, -0.34), V(s * 0.34, 3.2, -0.30), V(s * 0.30, 2.86, -0.28)], 0.034, green);
        k.cuff(V(s * 0.302, 2.86, -0.281), V(s * 0.307, 2.94, -0.284), 0.043, ZINC);
        k.hose(&[V(s * 0.25, 4.6, -0.40), V(s * 0.24, 3.8, -0.38), V(s * 0.20, 3.1, -0.24), V(s * 0.18, 2.86, -0.20)], 0.020, plain(0x6a3a20, 0.6));
        k.cuff(V(s * 0.181, 2.86, -0.202), V(s * 0.186, 2.91, -0.21), 0.027, ZINC);
        k.b.fine = true;
        for (i, u) in [0.07, 0.15].into_iter().enumerate() {
            let end = 2.03 - 0.05 * i as f32;
            k.hose(&[V(s * u, 2.38, -0.22), V(s * u * 0.9, 2.26, -0.26), V(s * u * 1.1, end + 0.08, -0.30), V(s * u, end, -0.285)], 0.010, if i == 0 { green } else { RUBBER });
            k.drum(V(s * u, end - 0.045, -0.280), V(s * u, end + 0.005, -0.285), (0.014, 0.016), CHROME, 10);
        }
        k.b.fine = false;
    }
    // The head: its name in stencil, a grille, and a lamp that turns when it goes out.
    k.board(V(0., 2.68, -0.05), V(1.08, 0.35, 0.68), 0.014, shell);
    k.print(RETRIEVER.part(0., 0., 0.625, 1.), V(-0.10, 2.725, 0.2907), (0.80, 0.11));
    k.print(RETRIEVER.part(0.625, 0., 0.375, 1.), V(-0.265, 2.575, 0.2907), (0.36, 0.0825));
    k.print(GRILLE, V(0.24, 2.575, 0.2907), (0.42, 0.085));
    for (u, y) in [(-0.51, 2.53), (0.51, 2.53), (-0.51, 2.83), (0.51, 2.83)] {
        k.drum(V(u, y, 0.288), V(u, y, 0.295), (0.011, 0.010), ZINC, 8);
    }
    k.lathe(V(0.40, 2.855, 0.16), &[(0.060, 0.), (0.060, 0.022), (0.050, 0.026)], dark, 18);
    k.lathe(V(0.40, 2.855, 0.16), &[(0.048, 0.024), (0.048, 0.080), (0.036, 0.105), (0., 0.114)], plain(0x6e4208, 0.12), 18);
}

/// A table of steel that nobody can throw. The front is the side of whoever signs.
fn interview(k: &mut Bench) {
    let (w, d, h) = (1.5, 0.76, 0.76);
    k.board(V(0., h - 0.015, 0.), V(w, 0.03, d), 0.009, STEEL);
    k.board(V(0., h - 0.05, 0.), V(w - 0.20, 0.045, d - 0.20), 0.004, IRON);
    for s in [-1., 1.] {
        let x = s * 0.50;
        k.board(V(x, (h - 0.07) * 0.5, 0.), V(0.09, h - 0.07, 0.09), 0.008, IRON);
        k.board(V(x, 0.007, 0.), V(0.30, 0.014, 0.44), 0.003, IRON);
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let p = V(x + a * 0.11, 0.013, b * 0.175);
            k.drum(p, p + Y * 0.004, (0.020, 0.020), ZINC, 14);
            k.drum(p, p + Y * 0.017, (0.013, 0.013), BRUSHED, 6);
        }
    }
    k.b.fine = true;
    // For those who change their minds.
    k.board(V(0., h + 0.002, 0.26), V(0.20, 0.006, 0.05), 0.002, ZINC);
    k.hose(&[V(-0.075, h, 0.26), V(-0.06, h + 0.035, 0.26), V(0., h + 0.045, 0.26), V(0.06, h + 0.035, 0.26), V(0.075, h, 0.26)], 0.007, CHROME);
    let t = Y * h;
    // The deed, a pen on a string, a box of tissues, half a cup of water.
    let mut q = k.part(t + V(-0.06, 0.0014, 0.02), -7., 0.);
    q.stick(DEED, O, (X * 0.21, Z * -0.294), 0xe2ded0, 1.2);
    q.stick(DEED, V(0.03, -0.0006, -0.02), (X * 0.21, Z * -0.294), 0xc8c4b6, 1.2);
    q.drum(V(0.06, 0.006, 0.06), V(0.17, 0.006, -0.02), (0.0045, 0.0035), plain(0x17202c, 0.4), 8);
    k.hose(&[t + V(0.02, 0.008, 0.07), t + V(0.10, 0.004, 0.16), t + V(0.26, 0.004, 0.08), t + V(0.34, 0.012, -0.08)], 0.0016, ZINC);
    k.board(t + V(0.36, 0.006, -0.10), V(0.05, 0.012, 0.05), 0.003, IRON);
    let mut b = k.part(t + V(-0.52, 0., -0.10), 24., 0.);
    b.board(V(0., 0.045, 0.), V(0.23, 0.09, 0.12), 0.003, plain(0x5c6a6c, 1.1));
    b.loft(cloth(0xb5b1a6), (8, 6), (8, 6), 0.002, &|s, t| {
        let a = (s - 0.5) * 0.12;
        V(-a, 0.088 + 0.075 * t * (0.8 + 0.3 * (s * 9.).sin()), 0.02 * (s * 7.).sin() * t + 0.03 * t * t)
    });
    k.lathe(t + V(0.24, 0., 0.20), &[(0.028, 0.), (0.030, 0.003), (0.036, 0.085), (0.0375, 0.088), (0.034, 0.085), (0.0305, 0.035), (0., 0.034)], plain(0xa9a69a, 0.7), 18);
    // The microphone stands on the other side and leans over.
    let m = t + V(0.10, 0., -0.24);
    k.lathe(m, &[(0.058, 0.), (0.060, 0.008), (0.052, 0.018), (0.012, 0.024), (0.010, 0.05)], IRON, 22);
    k.hose(&[m + Y * 0.04, m + V(0., 0.16, 0.), m + V(-0.01, 0.245, 0.045), m + V(-0.015, 0.255, 0.10)], 0.0055, CHROME);
    k.drum(m + V(-0.015, 0.256, 0.09), m + V(-0.02, 0.240, 0.15), (0.017, 0.019), BLACK, 14);
    k.led(m + V(0.045, 0.02, 0.03), 0.006, 0xff4433);
    k.hose(&[m + V(0., 0.01, -0.05), m + V(0.02, 0.005, -0.12), m + V(0.05, -0.05, -0.155), V(0.44, 0.35, -0.06), V(0.46, 0.02, -0.05), V(0.62, 0.008, -0.40), V(0.40, 0.008, -1.25)], 0.0045, RUBBER);
    k.b.fine = false;
}

/// Polished steel on one side, a window on the other. looking_glass.rs draws what the bright
/// side shows.
fn mirror(k: &mut Bench) {
    let (w, low, high) = (1.6, 0.95, 2.1);
    let frame = plain(0x3b4245, 0.5);
    for v in [-0.105, 0.105] {
        for (mid, size) in [
            (V(0., low + 0.025, v), V(w * 2. + 0.10, 0.07, 0.03)),
            (V(0., high - 0.025, v), V(w * 2. + 0.10, 0.07, 0.03)),
            (V(-w + 0.005, (low + high) * 0.5, v), V(0.07, high - low - 0.09, 0.03)),
            (V(w - 0.005, (low + high) * 0.5, v), V(0.07, high - low - 0.09, 0.03)),
        ] {
            k.board(mid, size, 0.006, frame);
        }
    }
    // The reveal between both frames.
    for (mid, size) in [
        (V(0., low + 0.01, 0.), V(w * 2., 0.02, 0.2)),
        (V(0., high - 0.01, 0.), V(w * 2., 0.02, 0.2)),
        (V(-w + 0.01, (low + high) * 0.5, 0.), V(0.02, high - low, 0.2)),
        (V(w - 0.01, (low + high) * 0.5, 0.), V(0.02, high - low, 0.2)),
    ] {
        k.block(mid, size, frame);
    }
    k.one_way(V(-w + 0.02, low + 0.02, 0.004), (w * 2. - 0.04, high - low - 0.04));
}

/// Half of a tape machine: panel, two reels, the tape between them. `mid` is the middle of the
/// panel, which is `w` wide.
fn machine(k: &mut Bench, mid: V, w: f32, full: f32) {
    let s = w / 640.;
    k.print(RECORDER, mid, (w, w * 0.7));
    for (i, (x, share)) in [(166., full), (474., 1. - full)].into_iter().enumerate() {
        let c = mid + V((x - 320.) * s, (224. - 150.) * s, 0.002);
        let r = 132. * s;
        // The wound tape, then the reel with its three windows in front of it.
        let tape = (36. + 88. * share.clamp(0., 1.).sqrt()) * s;
        k.drum(c + Z * 0.004, c + Z * 0.013, (tape, tape), plain(0x21150e, 0.25), 32);
        k.drum(c, c + Z * 0.004, (r, r), metal(0x868d90, 0.35), 32);
        k.hoop(c + Z * 0.016, (X, Y), r * 0.93, r * 0.07, metal(0x868d90, 0.35));
        k.drum(c + Z * 0.012, c + Z * 0.020, (r * 0.30, r * 0.28), metal(0x868d90, 0.35), 24);
        for j in 0..3 {
            let a = j as f32 * TAU / 3. + 0.5 + i as f32;
            let mut arm = k.part(c + Z * 0.0165, 0., 0.);
            let (x, y) = (a.cos(), a.sin());
            arm.hose(&[V(x * r * 0.2, y * r * 0.2, 0.), V(x * r * 0.55, y * r * 0.55, 0.), V(x * r * 0.93, y * r * 0.93, 0.)], r * 0.07, metal(0x868d90, 0.35));
        }
        k.drum(c + Z * 0.018, c + Z * 0.030, (0.010, 0.008), BLACK, 10);
    }
    let y = (224. - 262.) * s;
    let p = |x: f32, h: f32| mid + V((x - 320.) * s, h, 0.012);
    k.hose(&[p(62., (224. - 180.) * s), p(150., y - 0.010), p(290., y), p(350., y), p(490., y - 0.010), p(590., (224. - 170.) * s)], 0.0014, plain(0x21150e, 0.25));
}

/// Where somebody sits in the dark behind the mirror. The front is where the chair is.
fn listening(k: &mut Bench) {
    let (w, d, top) = (3.6, 0.8, 0.8);
    k.board(V(0., top - 0.02, 0.), V(w, 0.04, d), 0.005, plain(0x2f3536, 0.55));
    k.board(V(0., 0.44, -d * 0.5 + 0.03), V(w - 0.1, 0.68, 0.02), 0.003, ZINC);
    for u in [-1.74, 0., 1.74] {
        k.board(V(u, (top - 0.04) * 0.5, 0.0), V(0.045, top - 0.04, d - 0.10), 0.004, IRON);
    }
    // Drawers on one side.
    k.board(V(1.36, 0.47, 0.02), V(0.60, 0.58, d - 0.14), 0.004, plain(0x4a5150, 0.55));
    for i in 0..3 {
        k.board(V(1.36, 0.66 - 0.19 * i as f32, d * 0.5 - 0.045), V(0.575, 0.178, 0.018), 0.003, plain(0x4a5150, 0.5));
        k.bar(V(1.28, 0.70 - 0.19 * i as f32, d * 0.5 - 0.036), V(1.44, 0.70 - 0.19 * i as f32, d * 0.5 - 0.036), Z * 0.022, 0.004, BRUSHED);
    }
    k.b.fine = true;
    let t = Y * top;
    labware::monitor(k, t + V(-1.40, 0., -0.12), 22., (0.44, 0.275), SCREEN_WAVES, 0.8);
    k.board(t + V(1.42, 0.14, -0.14), V(0.42, 0.28, 0.32), 0.012, plain(0x4a4c46, 0.6));
    k.glass(SCREEN_CHAIR, t + V(1.40, 0.155, 0.0212), (0.33, 0.186), 0.8);
    k.stick(MONITOR_KEYS, t + V(1.42, 0.032, 0.0212), (X * 0.34, Y * 0.034), 0xb0b0a8, 1.);
    // The machine that keeps every word, tilted towards the chair.
    let mut m = k.part(t + V(0.42, 0.085, 0.02), 8., 62.);
    m.board(V(0., 0., -0.05), V(0.50, 0.36, 0.10), 0.012, plain(0x3a3d3a, 0.6));
    machine(&mut m, V(0., 0., 0.0012), 0.47, 0.7);
    let plug = t + V(0.70, 0.02, -0.10);
    k.hose(&[plug, plug + V(0.08, -0.01, -0.06), plug + V(0.20, -0.01, -0.20), plug + V(0.22, -0.10, -0.31)], 0.0045, RUBBER);
    // Headphones, taken off in a hurry.
    let mut h = k.part(t + V(-0.18, 0.030, 0.16), 34., 0.);
    for s in [-1., 1.] {
        h.drum(V(s * 0.085, 0., 0.05), V(s * 0.085, 0.025, 0.05), (0.040, 0.034), BLACK, 18);
        h.drum(V(s * 0.085, -0.026, 0.05), V(s * 0.085, 0., 0.05), (0.036, 0.042), hide(0x1c1a18, 0.7), 18);
    }
    h.hose(&[V(-0.085, 0.02, 0.05), V(-0.098, 0.022, -0.03), V(-0.06, 0.024, -0.105), V(0., 0.026, -0.125), V(0.06, 0.024, -0.105), V(0.098, 0.022, -0.03), V(0.085, 0.02, 0.05)], 0.007, IRON);
    h.hose(&[V(-0.085, 0., 0.09), V(-0.06, -0.022, 0.16), V(0.04, -0.024, 0.14), V(0.16, -0.024, 0.06), V(0.34, -0.024, 0.02), V(0.42, 0.0, -0.14)], 0.003, RUBBER);
    // What was said, in a hand nobody else can read; the cup of the last shift.
    let mut n = k.part(t + V(-0.62, 0., 0.14), -12., 0.);
    n.board(V(0., 0.006, 0.), V(0.22, 0.012, 0.30), 0.002, plain(0x23282b, 0.7));
    n.stick(HEADS, V(0., 0.0126, 0.), (X * 0.205, Z * -0.287), 0xd6d2c4, 1.2);
    n.drum(V(0.13, 0.005, 0.09), V(0.15, 0.005, -0.05), (0.0045, 0.0035), plain(0x5c1f1a, 0.4), 8);
    for (x, z, tint) in [(-0.92, 0.02, 0x8d897c), (0.02, 0.27, 0x3a4a52)] {
        k.lathe(t + V(x, 0., z), &[(0.034, 0.), (0.038, 0.006), (0.040, 0.092), (0.037, 0.092), (0.035, 0.03), (0., 0.028)], plain(tint, 0.3), 20);
        k.hose(&[t + V(x + 0.038, 0.075, z), t + V(x + 0.066, 0.068, z), t + V(x + 0.064, 0.036, z), t + V(x + 0.036, 0.026, z)], 0.0055, plain(tint, 0.3));
    }
    k.b.fine = false;
}

/// Three columns of machines and drawers. One of them is always running.
fn tapes(k: &mut Bench) {
    let (w, h, d) = (2., 2.2, 0.8);
    let case = plain(0x3a4240, 0.55);
    k.block(V(0., 0.05, -0.02), V(w - 0.06, 0.1, d - 0.10), DARK);
    k.block(V(0., 1.12, -0.12), V(w - 0.06, 2.0, d - 0.30), BLACK);
    k.board(V(0., h - 0.03, 0.), V(w, 0.06, d), 0.008, case);
    k.board(V(0., 0.12, 0.), V(w, 0.04, d), 0.006, case);
    for i in 0..4 {
        k.board(V(-w * 0.5 + 0.02 + (w - 0.04) * i as f32 / 3., h * 0.5 + 0.03, 0.), V(0.04, h - 0.16, d), 0.005, case);
    }
    let each = (w - 0.04) / 3.;
    for i in 0..3 {
        let u = -w * 0.5 + 0.02 + each * (i as f32 + 0.5);
        let f = 0.29;
        for j in 0..3 {
            k.board(V(u, 0.21 + 0.135 * j as f32, f + 0.045), V(each - 0.05, 0.128, 0.03), 0.004, case);
            k.print(INDEX_C, V(u, 0.21 + 0.135 * j as f32, f + 0.0612), (0.30, 0.118));
        }
        k.b.fine = true;
        machine(k, V(u, 0.83, f), each - 0.05, [0.8, 0.35, 0.96][i]);
        machine(k, V(u, 1.29, f), each - 0.05, [0.15, 0.6, 0.02][i]);
        k.b.fine = false;
        k.board(V(u, 1.535, f - 0.16), V(each - 0.04, 0.02, 0.44), 0.003, case);
        // Boxes with reels. Nobody has listened to most of them.
        let mut boxes = Vec::new();
        let mut x = -each * 0.5 + 0.05;
        let mut n = 0;
        while x < each * 0.5 - 0.06 {
            let q = k.dice(i as i32 * 40 + n);
            let wide = 0.018 + 0.014 * q;
            if q > 0.08 {
                let tall = 0.27 + 0.015 * k.dice(n * 3 + 7);
                boxes.push((V(u + x + wide * 0.5, 1.546 + tall * 0.5, f - 0.10 - 0.03 * k.dice(n + 90)), V(wide - 0.002, tall, 0.28), [0x6f695a, 0x4c4538, 0x7d7a70, 0x3a4448, 0x5c3a2c][(q * 37.) as usize % 5], 1.1));
            }
            x += wide;
            n += 1;
        }
        k.blocks(prints::SMOOTH, &boxes);
        k.board(V(u, 1.90, f - 0.16), V(each - 0.04, 0.02, 0.44), 0.003, case);
    }
    // Glass in front of two of the three.
    for i in [0, 2] {
        let u = -w * 0.5 + 0.02 + each * (i as f32 + 0.5);
        let mut g = k.part(V(u - each * 0.5 + 0.02, 0.62, 0.385), if i == 0 { 0. } else { 24. }, 0.);
        g.pane(O, (each - 0.04, 1.5));
        for (x, y, a, b) in [(0.5, 0.0, 1., 0.0), (0.5, 1.5, 1., 0.0)] {
            g.board(V((each - 0.04) * x, y, 0.), V((each - 0.04) * a, 0.022 + b, 0.012), 0.003, BRUSHED);
        }
        g.board(V(each - 0.07, 0.72, 0.01), V(0.014, 0.12, 0.014), 0.004, CHROME);
    }
    k.stick(SIGN_BIO, V(w * 0.5 + 0.0008, 1.6, 0.1), (Z * -0.13, Y * 0.13), 0xffffff, 1.);
}

/// The frame around a doorway without a door.
fn doorway(k: &mut Bench) {
    let frame = plain(0x3b4245, 0.5);
    for s in [-1., 1.] {
        k.board(V(s * 0.62, 1.27, 0.), V(0.06, 2.54, 0.25), 0.006, frame);
    }
    k.board(V(0., 2.53, 0.), V(1.30, 0.06, 0.25), 0.006, frame);
    k.board(V(0., 0.008, 0.), V(1.20, 0.016, 0.24), 0.004, ZINC);
    k.b.fine = true;
    // The door itself was carried away. Its hinges were not.
    for h in [0.3, 1.25, 2.2] {
        k.drum(V(-0.585, h - 0.05, -0.13), V(-0.585, h + 0.05, -0.13), (0.011, 0.011), BRUSHED, 10);
        k.block(V(-0.60, h, -0.11), V(0.004, 0.10, 0.05), BRUSHED);
    }
    k.b.fine = false;
}
/// Thin slats in front of a window, pulled up most of the way. The top is 3.1 m high.
fn blind(k: &mut Bench, w: f32) {
    let slat = plain(0x8c8a7e, 0.6);
    k.board(V(0., 3.12, 0.02), V(w, 0.05, 0.05), 0.004, slat);
    let n = 17;
    for i in 0..n {
        let u = if i > 13 { 0. } else { 0.004 * (i as f32 * 7.).sin() };
        // Towards the bottom they lie on top of each other. One end has lost its string.
        let h = if i < 12 { 3.07 - 0.040 * i as f32 } else { 2.60 - 0.007 * (i - 12) as f32 };
        let slack = if i > 6 { (i - 6) as f32 * 0.35 } else { 0. };
        let mut s = k.part(V(u, h, 0.02), 0., if i < 12 { 38. + 9. * (i as f32 * 2.3).sin() } else { 88. });
        s.block(O, V(w - 0.03, 0.026, 0.0012), slat);
        if i == 9 {
            let mut bent = s.part(V(w * 0.31, 0.005, 0.01), 0., 30. + slack);
            bent.block(O, V(0.24, 0.026, 0.0012), slat);
        }
    }
    k.b.fine = true;
    for u in [-w * 0.46, -w * 0.15, w * 0.15, w * 0.46] {
        k.pin(V(u, 2.55, 0.034), V(u, 3.10, 0.034), 0.0014, slat);
    }
    k.hose(&[V(w * 0.47, 3.10, 0.05), V(w * 0.472, 2.6, 0.055), V(w * 0.47, 1.75, 0.05)], 0.0022, slat);
    k.b.fine = false;
}

/// Steel, welded to the wall. The number says who has been here.
fn bunk(k: &mut Bench, state: u8) {
    let (w, d) = (2.0, 0.9);
    k.board(V(0., 0.335, 0.), V(w, 0.025, d), 0.004, metal(0x5d6468, 0.6));
    for v in [-d * 0.5 + 0.012, d * 0.5 - 0.012] {
        k.board(V(0., 0.345, v), V(w, 0.055, 0.022), 0.005, metal(0x5d6468, 0.5));
    }
    for s in [-1., 1.] {
        k.board(V(s * (w * 0.5 - 0.07), 0.16, d * 0.5 - 0.06), V(0.05, 0.32, 0.05), 0.004, IRON);
        k.board(V(s * (w * 0.5 - 0.07), 0.007, d * 0.5 - 0.06), V(0.12, 0.014, 0.12), 0.003, IRON);
        let mut arm = k.part(V(s * (w * 0.5 - 0.07), 0.20, -d * 0.25), 0., -42.);
        arm.board(O, V(0.035, 0.40, 0.035), 0.004, IRON);
    }
    let foam = hide([0x6d6f63, 0x5a6664, 0x74705f][state as usize % 3], 0.75);
    let (m, th) = (0.39, 0.085);
    if state == 1 {
        // Rolled up. This one has slept on the floor since they came back.
        k.drum(V(0.72, m + 0.13, -0.40), V(0.72, m + 0.13, 0.40), (0.17, 0.17), foam, 22);
        k.drum(V(0.72, m + 0.13, 0.40), V(0.72, m + 0.13, 0.404), (0.12, 0.05), DARK, 18);
        k.hose(&[V(0.55, m + 0.08, 0.1), V(0.60, m + 0.27, 0.1), V(0.74, m + 0.315, 0.1), V(0.88, m + 0.22, 0.1), V(0.90, m + 0.05, 0.1)], 0.012, cloth(0x3a3a30));
    } else {
        k.pillow(V(-0.01, m, 0.), V(w - 0.08, th, d - 0.08), foam);
    }
    let wool = cloth([0x4a4c48, 0x4c3f36, 0x3f4a50][state as usize % 3]);
    match state {
        // Kicked to the foot end, one corner on the floor.
        0 => {
            k.pillow(V(-0.72, m + 0.075, -0.04), V(0.36, 0.09, 0.56), cloth(0x8b887c));
            k.loft(wool, (26, 20), (6, 5), 0.010, &|s, t| {
                let u = 0.10 + 0.86 * s + 0.05 * (t * 5.).sin();
                let v = 0.58 - 1.0 * t + 0.05 * (s * 9.).sin();
                let heap = 0.09 * (s * 13. + t * 5.).sin().abs() + 0.05 * (s * 5. - t * 11.).sin().abs() + 0.02 * (s * 31.).sin().abs();
                let over = (v - 0.42).max(0.);
                V(u, (m + 0.05 + heap - over * 1.8).max(0.30), v.min(0.47 + 0.02 * (s * 21.).sin()))
            });
        }
        1 => {
            k.loft(wool, (22, 22), (6, 6), 0.010, &|s, t| {
                // A nest on the floor, in the corner.
                let (a, r) = (s * TAU, 0.18 + 0.34 * t);
                let h = 0.10 * (1. - (t - 0.35).abs() * 1.6).max(0.) * (1. + 0.5 * (a * 3.).sin()) + 0.02 * (a * 7. + t * 9.).sin().abs() + 0.012;
                V(-1.05 - a.cos() * r * 1.2, h, 1.25 + a.sin() * r)
            });
        }
        // Folded the way they teach it: something to do with one's hands.
        _ => {
            for i in 0..3 {
                k.pillow(V(-0.70 + 0.006 * i as f32, m + 0.055 + 0.032 * i as f32, 0.02), V(0.42, 0.036, 0.52), wool);
            }
            k.pillow(V(0.70, m + 0.065, 0.02), V(0.36, 0.08, 0.54), cloth(0x8b887c));
        }
    }
}
/// Basin, tap and the other thing, in one piece without an edge to break off.
fn basin(k: &mut Bench) {
    let steel = metal(0x7d8488, 0.40);
    k.board(V(0., 0.42, -0.19), V(0.46, 0.84, 0.32), 0.012, steel);
    k.board(V(0., 1.02, -0.335), V(0.46, 0.40, 0.03), 0.008, steel);
    let c = V(0., 0.852, -0.17);
    let bowl = |s: f32, t: f32| {
        let a = -s * TAU;
        let box_ = |x: f32| x.signum() * x.abs().powf(0.35);
        let (x, z) = (a.cos(), a.sin());
        if t < 0.35 {
            let q = t / 0.35;
            c + V((box_(x) * 0.23) * (1. - q) + x * 0.165 * q, 0.004 - 0.004 * q, (box_(z) * 0.165) * (1. - q) + z * 0.125 * q)
        } else {
            let q = (t - 0.35) / 0.65;
            c + V(x * 0.165 * (1. - q * q * 0.9), -0.11 * (q * PI * 0.5).sin(), z * 0.125 * (1. - q * q * 0.9))
        }
    };
    k.loft(steel, (32, 16), (8, 8), 0., &bowl);
    // The seat below it.
    k.lathe(V(0., 0., 0.12), &[(0.13, 0.), (0.13, 0.04), (0.115, 0.10), (0.15, 0.28), (0.195, 0.385), (0.205, 0.40), (0.200, 0.412), (0.140, 0.408), (0.115, 0.36), (0.06, 0.22), (0., 0.20)], steel, 30);
    k.b.fine = true;
    k.stick(DRAIN, c + V(0., -0.106, 0.), (X * 0.05, Z * -0.05), 0xffffff, 1.);
    k.hose(&[V(0., 0.98, -0.32), V(0., 1.01, -0.27), V(0., 1.00, -0.22), V(0., 0.975, -0.215)], 0.011, CHROME);
    for (x, h) in [(-0.10, 1.05), (0.10, 1.05), (0.15, 0.62)] {
        let v = if h > 0.9 { -0.32 } else { -0.03 };
        k.drum(V(x, h, v), V(x, h, v + 0.010), (0.024, 0.022), CHROME, 16);
        k.drum(V(x, h, v + 0.010), V(x, h, v + 0.017), (0.014, 0.013), BRUSHED, 14);
    }
    k.drum(V(-0.262, 0.60, -0.02), V(-0.262, 0.60, 0.09), (0.052, 0.052), plain(0x9a978b, 1.4), 18);
    k.hose(&[V(0.19, 0.30, -0.33), V(0.26, 0.24, -0.33), V(0.28, 0.10, -0.33), V(0.28, 0.0, -0.33)], 0.018, ZINC);
    k.b.fine = false;
}
/// What hangs next to the door of a cell: its number, the hatch with a shelf on both sides, and
/// the sheet of whoever is inside. The wall is 20 cm thick, `v` 0 is its outer face.
fn hatch(k: &mut Bench, i: usize) {
    k.print(CELLS.cell(i, 4, 1), V(0., 2.02, 0.0022), (0.36, 0.36));
    for side in 0..2 {
        let mut s = k.part(V(0., 0., -0.2 * side as f32), 180. * side as f32, 0.);
        s.board(V(0., 1.13, 0.008), V(0.48, 0.32, 0.016), 0.004, metal(0x4c5356, 0.6));
        s.print(HATCH, V(0., 1.13, 0.0168), (0.44, 0.28));
        s.board(V(0., 0.955, 0.10), V(0.46, 0.012, 0.20), 0.003, STEEL);
        s.board(V(0., 0.967, 0.196), V(0.46, 0.020, 0.008), 0.002, STEEL);
        for x in [-0.19, 0.19] {
            let mut arm = s.part(V(x, 0.89, 0.075), 0., 48.);
            arm.board(O, V(0.014, 0.18, 0.004), 0.001, STEEL);
        }
    }
    k.b.fine = true;
    // The sheet, in a pocket of clear plastic.
    k.board(V(0., 1.58, 0.003), V(0.235, 0.33, 0.006), 0.002, plain(0x23282b, 0.7));
    k.print([CHART, HEADS, CHART][i % 3], V(0., 1.58, 0.0064), (0.205, 0.287));
    if i != 1 {
        // A tray, eaten empty or not touched at all.
        let mut t = k.part(V(0.02, 0.963, 0.095), 6. - 9. * i as f32, 0.);
        t.board(V(0., 0.004, 0.), V(0.30, 0.008, 0.17), 0.003, plain(0x5c5a4e, 0.8));
        t.lathe(V(-0.06, 0.008, 0.), &[(0.025, 0.), (0.055, 0.03), (0.057, 0.032), (0.052, 0.030), (0.022, 0.006), (0., 0.005)], STEEL, 20);
        if i == 2 {
            t.lathe(V(-0.06, 0.008, 0.), &[(0.046, 0.022), (0.02, 0.027), (0., 0.028)], plain(0x6a5a3c, 1.), 16);
        }
        t.lathe(V(0.08, 0.008, 0.02), &[(0.027, 0.), (0.031, 0.075), (0.029, 0.075), (0.025, 0.01), (0., 0.01)], plain(0x7a7f7c, 0.6), 16);
        t.pin(V(0.02, 0.012, -0.05), V(0.03, 0.012, 0.06), 0.003, STEEL);
    }
    k.b.fine = false;
}
/// The guard's place in the corridor. Two pictures, one log, eleven hooks and nine keys.
fn post(k: &mut Bench) {
    let (w, d, top) = (1.3, 0.5, 0.76);
    k.board(V(0., top - 0.015, 0.), V(w, 0.03, d), 0.005, plain(0x3b4243, 0.55));
    for s in [-1., 1.] {
        k.board(V(s * (w * 0.5 - 0.03), (top - 0.03) * 0.5, 0.), V(0.04, top - 0.03, d - 0.05), 0.004, IRON);
    }
    k.board(V(0.36, 0.60, 0.02), V(0.48, 0.24, d - 0.10), 0.004, plain(0x4a5150, 0.55));
    k.bar(V(0.28, 0.64, 0.221), V(0.44, 0.64, 0.221), Z * 0.022, 0.004, BRUSHED);
    k.b.fine = true;
    let t = Y * top;
    for (u, yaw, p, bright) in [(-0.33, 10., SCREEN_DOOR, 0.9), (0.25, -8., SCREEN_CHAIR, 0.75)] {
        let mut m = k.part(t + V(u, 0., -0.06), yaw, 0.);
        m.board(V(0., 0.155, -0.02), V(0.44, 0.30, 0.26), 0.014, plain(0x4a4c46, 0.6));
        m.board(V(0., 0.165, 0.112), V(0.41, 0.265, 0.012), 0.006, BLACK);
        m.glass(p, V(0., 0.17, 0.1192), (0.35, 0.197), bright);
        for i in 0..4 {
            m.drum(V(0.04 + 0.035 * i as f32, 0.028, 0.10), V(0.04 + 0.035 * i as f32, 0.028, 0.122), (0.008, 0.007), BLACK, 8);
        }
        m.led(V(-0.17, 0.028, 0.1115), 0.005, 0x4adf7a);
    }
    let mut log = k.part(t + V(-0.10, 0., 0.15), 9., 0.);
    log.board(V(0., 0.008, 0.), V(0.30, 0.016, 0.17), 0.003, plain(0x2c1a16, 0.8));
    log.stick(ROTA, V(0., 0.0166, 0.), (X * 0.23, Z * -0.164), 0xd0ccbe, 1.2);
    log.drum(V(0.10, 0.021, 0.05), V(0.15, 0.021, -0.06), (0.0045, 0.0035), plain(0x17202c, 0.4), 8);
    k.lathe(t + V(0.52, 0., 0.12), &[(0.034, 0.), (0.038, 0.006), (0.040, 0.092), (0.037, 0.092), (0.035, 0.05), (0., 0.048)], plain(0x7a2a22, 0.3), 20);
    // Keys on a board above.
    k.board(V(-0.18, 1.62, -d * 0.5 + 0.012), V(0.62, 0.30, 0.02), 0.004, Paint(WOOD, 0x4a3828, 0.7));
    for i in 0..11 {
        let (x, h) = (-0.44 + 0.104 * (i % 6) as f32, 1.72 - 0.14 * (i / 6) as f32);
        let p = V(x, h, -d * 0.5 + 0.022);
        k.hose(&[p, p + V(0., 0.002, 0.018), p + V(0., -0.012, 0.022)], 0.0018, BRUSHED);
        if i != 3 && i != 8 {
            k.hoop(p + V(0., -0.022, 0.018), (X, Y), 0.011, 0.0012, BRUSHED);
            let mut key = k.part(p + V(0.002, -0.036, 0.019), 0., 0.);
            key.board(V(0., -0.022, 0.), V(0.007, 0.045, 0.0025), 0.0008, metal(0x8f7c4e, 0.5));
            key.board(V(0.004, -0.038, 0.), V(0.009, 0.010, 0.0025), 0.0008, metal(0x8f7c4e, 0.5));
            key.stick(TAPES.cell(i as usize, 2, 4), V(-0.004, 0.0, 0.004), (X * 0.032, Y * 0.014), 0xd0ccbe, 1.);
        }
    }
    k.print(NOTICE_CELLS, V(0.40, 1.62, -d * 0.5 + 0.0025), (0.225, 0.315));
    k.b.fine = false;
}
/// What people wore when they came. Every bag has a tag with a number.
fn hooks(k: &mut Bench) {
    k.board(V(0., 1.78, 0.014), V(1.36, 0.11, 0.022), 0.004, Paint(WOOD, 0x4a3828, 0.7));
    for i in 0..5 {
        let u = -0.54 + 0.27 * i as f32;
        k.b.fine = true;
        k.hose(&[V(u, 1.80, 0.022), V(u, 1.795, 0.075), V(u, 1.815, 0.090)], 0.005, BRUSHED);
        k.hose(&[V(u, 1.75, 0.022), V(u, 1.742, 0.055), V(u, 1.752, 0.065)], 0.005, BRUSHED);
        k.b.fine = false;
        match i {
            // A winter coat.
            0 => k.loft(cloth(0x33363c), (22, 24), (8, 6), 0.012, &|s, t| {
                let (a, y) = ((s - 0.5) * PI * 1.15, 1.80 - 1.02 * t);
                let wide = 0.05 + 0.155 * (t * 7.).min(1.).sqrt() + 0.035 * t;
                let deep = 0.055 + 0.075 * (t * 4.).min(1.) + 0.018 * (s * 30.).sin() * t;
                V(u - a.sin() * wide, y - 0.03 * (s * 6.3).cos() * (1. - t), 0.03 + a.cos().max(-0.1) * deep)
            }),
            3 => {} // taken along, or never brought anything
            _ => {
                let r = 0.105 + 0.025 * k.dice(i);
                let long = 0.42 + 0.10 * k.dice(i + 9);
                let tint = [0, 0x4a5552, 0x5a5248, 0, 0x3c4a55][i as usize];
                k.loft(plain(tint, 0.42), (18, 16), (6, 8), 0., &|s, t| {
                    let a = s * TAU;
                    let fat = r * ((t * 1.15).min(1.) * PI * 0.62).sin().powf(0.7) * (1. + 0.09 * (a * 4. + t * 7.).sin()) + 0.012;
                    V(u + a.cos() * fat, 1.72 - long * t - 0.02 * (a * 2.).sin() * t, (0.028 + fat * 0.72) + a.sin() * fat * 0.72)
                });
                k.b.fine = true;
                k.hose(&[V(u - 0.012, 1.71, 0.045), V(u - 0.02, 1.78, 0.082), V(u + 0.02, 1.78, 0.082), V(u + 0.012, 1.71, 0.045)], 0.004, cloth(0x6d6a5c));
                let mut tag = k.part(V(u + 0.03, 1.60, 0.06 + r * 1.30), 14., -8.);
                tag.board(O, V(0.055, 0.085, 0.0016), 0.0006, plain(0xa39c86, 1.2));
                tag.stick(CELLS.cell((i % 3) as usize, 4, 1), V(0., -0.008, 0.0012), (X * 0.045, Y * 0.045), 0xffffff, 1.);
                k.b.fine = false;
            }
        }
    }
    // Their shoes stand below, side by side.
    for i in 0..3 {
        for s in [-1., 1.] {
            let u = -0.42 + 0.40 * i as f32 + s * 0.055;
            let mut q = k.part(V(u, 0., 0.17), s * 4. + 5. * k.dice(i + 60), 0.);
            let tint = [0x241c17, 0x4a4d50, 0x1a1c20][i as usize];
            q.board(V(0., 0.012, 0.), V(0.085, 0.024, 0.27), 0.010, RUBBER);
            q.loft(hide(tint, 0.8), (12, 8), (6, 8), 0., &|a, t| {
                let v = 0.128 - 0.256 * a;
                let h = 0.045 + 0.055 * (a * 1.7).min(1.).powi(2);
                let x = (t * 2. - 1.) * 0.040 * (1. - 0.35 * (1. - a * 3.).max(0.).powi(2));
                V(-x, 0.024 + h * (1. - (t * 2. - 1.).powi(4) * 0.96), v)
            });
        }
    }
}

/// A builder's lamp on three legs. Somebody wanted to see the couch.
fn tripod(k: &mut Bench) {
    let paint = plain(0x7a641c, 0.6);
    for i in 0..3 {
        let a = i as f32 * TAU / 3. + 0.4;
        let foot = V(a.cos() * 0.36, 0.012, a.sin() * 0.36);
        k.drum(foot, V(a.cos() * 0.02, 0.86, a.sin() * 0.02), (0.012, 0.012), paint, 10);
        k.drum(V(a.cos() * 0.20, 0.38, a.sin() * 0.20), V(0., 0.34, 0.), (0.006, 0.006), ZINC, 8);
        k.drum(foot, foot + Y * 0.03, (0.016, 0.015), RUBBER, 10);
    }
    k.drum(V(0., 0.30, 0.), V(0., 1.10, 0.), (0.017, 0.017), paint, 12);
    k.drum(V(0., 1.10, 0.), V(0., 1.70, 0.), (0.011, 0.011), CHROME, 12);
    k.drum(V(0., 1.06, 0.), V(0., 1.13, 0.), (0.024, 0.024), BLACK, 12);
    let mut h = k.part(V(0., 1.78, 0.), 0., -24.);
    h.hose(&[V(-0.16, 0., 0.), V(-0.165, -0.09, -0.01), V(0., -0.10, -0.01), V(0.165, -0.09, -0.01), V(0.16, 0., 0.)], 0.007, IRON);
    h.board(V(0., 0., -0.02), V(0.30, 0.20, 0.09), 0.014, paint);
    for i in 0..7 {
        h.block(V(-0.12 + 0.04 * i as f32, 0., -0.075), V(0.006, 0.17, 0.03), paint);
    }
    h.board(V(0., 0., 0.027), V(0.27, 0.17, 0.012), 0.004, metal(0x9a9c98, 0.3));
    h.block(V(0., 0., 0.0345), V(0.245, 0.145, 0.004), Paint(GLOW, 0xffdcae, 1.));
    k.b.fine = true;
    for i in 0..6 {
        h = k.part(V(0., 1.78, 0.), 0., -24.);
        h.pin(V(-0.125 + 0.05 * i as f32, -0.09, 0.055), V(-0.125 + 0.05 * i as f32, 0.09, 0.055), 0.0018, IRON);
    }
    k.hose(&[V(0., 1.76, -0.10), V(0.05, 1.45, -0.10), V(0.02, 0.9, -0.03), V(0.06, 0.4, -0.05), V(0.16, 0.012, -0.22), V(0.60, 0.012, -0.40), V(1.00, 0.012, 0.15), V(1.7, 0.012, 0.25)], 0.006, plain(0x8a4a1c, 0.7));
    k.b.fine = false;
}
/// A small table on one leg, beside the couch. The note says: happy birthday.
fn stand(k: &mut Bench) {
    k.hose(&[V(-0.20, 0.03, 0.18), V(-0.20, 0.03, -0.16), V(0.20, 0.03, -0.16), V(0.20, 0.03, 0.18)], 0.013, CHROME);
    for (x, z) in [(-0.20, 0.18), (0.20, 0.18), (-0.20, -0.16), (0.20, -0.16)] {
        k.drum(V(x, 0., z), V(x, 0.03, z), (0.016, 0.014), RUBBER, 10);
    }
    k.drum(V(0., 0.03, -0.16), V(0., 0.90, -0.16), (0.014, 0.012), CHROME, 12);
    k.drum(V(0., 0.50, -0.16), V(0., 0.54, -0.16), (0.022, 0.022), BLACK, 12);
    k.board(V(0., 0.90, 0.), V(0.50, 0.008, 0.36), 0.003, STEEL);
    for (mid, size) in [(V(0., 0.909, 0.176), V(0.50, 0.018, 0.008)), (V(0., 0.909, -0.176), V(0.50, 0.018, 0.008)), (V(-0.246, 0.909, 0.), V(0.008, 0.018, 0.36)), (V(0.246, 0.909, 0.), V(0.008, 0.018, 0.36))] {
        k.board(mid, size, 0.003, STEEL);
    }
    k.b.fine = true;
    let t = V(0.06, 0.905, 0.01);
    k.lathe(t, &[(0.095, 0.), (0.105, 0.006), (0.108, 0.010), (0.09, 0.008), (0., 0.007)], plain(0xa09d92, 0.4), 28);
    // A small cake, dry as a stone, with one slice missing.
    let cake = |s: f32, q: f32| {
        let a = 0.55 + s * (TAU - 1.0);
        let (r, h) = if q < 0.5 { (0.068, 0.008 + 0.052 * (q * 2.)) } else { (0.068 * (2. - q * 2.), 0.060 + 0.004 * ((q - 0.5) * TAU).sin()) };
        t + V(a.cos() * r, h, -a.sin() * r)
    };
    k.loft(plain(0x8a7a60, 1.1), (26, 8), (13, 8), 0., &cake);
    for a in [0.55f32, 0.55 - 1.0] {
        let (x, z) = (a.cos(), -a.sin());
        k.loft(plain(0x4a2c1a, 1.4), (4, 3), (4, 3), 0.001, &|s, q| t + V(x * 0.068 * s, 0.008 + 0.051 * q, z * 0.068 * s));
    }
    let c = t + V(-0.02, 0.062, 0.01);
    k.drum(c, c + Y * 0.034, (0.0032, 0.0030), plain(0xb06a78, 0.5), 8);
    k.pin(c + Y * 0.034, c + V(0.0015, 0.041, 0.), 0.0007, BLACK);
    // Instruments, in the order in which they are needed.
    for i in 0..4 {
        let x = -0.19 + 0.030 * i as f32;
        k.pin(V(x, 0.909, -0.11), V(x + 0.004, 0.909, 0.10 - 0.02 * i as f32), 0.0032, CHROME);
        k.block(V(x + 0.004, 0.909, 0.10 - 0.02 * i as f32), V(0.008, 0.002, 0.03), CHROME);
    }
    k.b.fine = false;
}
/// What came down when the ceiling burned: its panels, a tray, boards, cables.
fn ruin(k: &mut Bench) {
    let coal = [plain(0x0d0c0b, 0.95), plain(0x1a1613, 1.), plain(0x2c2621, 1.1), plain(0x4a443c, 1.2)];
    for i in 0..30 {
        let r = |n: i32| k.dice(i * 11 + n);
        let (a, b, c, e, f) = (r(0), r(1), r(2), r(3), r(4));
        let near = 1. - (a - 0.5).abs() * 1.3;
        let foot = V((a - 0.5) * 1.5, 0.03 + 0.62 * b * near, (c - 0.5) * 0.85);
        let size = match i % 5 {
            0 => V(0.58, 0.018, 0.55),
            1 => V(0.06, 0.05, 0.7 + 0.5 * f),
            2 => V(0.35 + 0.3 * e, 0.018, 0.40),
            3 => V(0.9 + 0.4 * f, 0.035, 0.035),
            _ => V(0.20, 0.10 + 0.12 * e, 0.16),
        };
        let paint = coal[(e * 4.) as usize % 4];
        k.part(foot, f * 180., (b - 0.5) * 74. * near).board(O, size, 0.004, paint);
    }
    // One profile still hangs from above, and the cables with it.
    let mut p = k.part(V(-0.45, 1.75, -0.15), 34., 63.);
    p.board(O, V(0.05, 0.05, 2.5), 0.004, metal(0x3a3430, 0.8));
    for i in 0..9 {
        let (a, b, c) = (k.dice(i + 400), k.dice(i + 420), k.dice(i + 440));
        let top = V((a - 0.5) * 1.7, 4.58, (b - 0.5) * 1.1);
        let low = 0.7 + 1.9 * c;
        k.hose(&[top, top - V(0.02, 0.5, -0.03), V(top.0 + 0.12 * (c - 0.5), (4.58 + low) * 0.5, top.2 + 0.1 * (a - 0.5)), V(top.0 + 0.2 * (b - 0.5), low + 0.1, top.2 + 0.05), V(top.0 + 0.3 * (b - 0.5), low, top.2 + 0.14)], 0.005 + 0.007 * a, plain(0x0f0e0d, 0.9));
    }
}

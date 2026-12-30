//! The Memory Tree: a column of glass pipes through the whole tower, and the platforms that grow
//! out of it.
//!
//! What is cut out on the second floor gets dissolved, and this is its way up to the archive.
//! Nothing in here glows by itself. Every collar holds one lamp for each pipe, the liquid is
//! bright next to it and loses its light on the way to the next one. Where a lamp has died the
//! pipe stays dark, and some have been dry for years.
//!
//! The box around it (level.rs) is solid, and so are the platforms. Everything that sticks out
//! further is above every head and too thin to matter.
use super::parts::*;
use super::*;

/// Upper sides of the four platforms.
const PLATFORMS: [f32; 4] = [3.2, 7.6, 12.6, 17.6];
/// Half of a platform's width, and its thickness.
const HALF: f32 = 2.2;
const SLAB: f32 = 0.3;
/// From the axis to the middle of each pipe, and the radius of a pipe.
const OUT: f32 = 0.405;
const THICK: f32 = 0.060;
/// Half of the height of a collar.
const COLLAR: f32 = 0.055;
const COLD: u32 = 0x5cc8dc;
const PALE: u32 = 0x74c9c4;
const ROSE: u32 = 0xe0488a;
const EMBER: u32 = 0xe08a3a;
/// The liquid in each pipe, and how high it stands, in metres above the foot.
const PIPES: [(u32, f32); 12] = [
    (COLD, 99.), (PALE, 99.), (COLD, 11.30), (ROSE, 99.), (COLD, 99.), (PALE, 6.35),
    (EMBER, 14.90), (COLD, 99.), (PALE, 0.), (ROSE, 4.05), (COLD, 99.), (PALE, 16.20),
];
const FRAME: Paint = plain(0x2a3033, 0.58);
const POST: Paint = metal(0x4c5458, 0.60);
const ENAMEL: Paint = plain(0x3a4442, 0.50);

/// The heights of the collars above the foot, from the lowest to the one below the head. One of
/// them sits inside each platform, the others share the way in between.
fn collars(foot: f32, tall: f32) -> Vec<f32> {
    let (base, top) = ((tall * 0.24).min(0.92), tall - (tall * 0.16).min(0.50));
    let mut all = vec![base];
    let inside = PLATFORMS.iter().map(|y| y - SLAB * 0.5 - foot).filter(|y| *y > base + 0.5 && *y < top - 0.5);
    for stop in inside.chain([top]) {
        let from = all[all.len() - 1];
        let n = ((stop - from) / 1.65).round().max(1.);
        all.extend((1..=n as i32).map(|i| from + (stop - from) * i as f32 / n));
    }
    all
}

/// The column from its foot in the lobby to its head, or the short one that somebody keeps
/// upstairs.
pub fn trunk(b: &mut Builder, low: V, high: V) {
    let mid = (low + high) * 0.5;
    let (wide, tall) = ((high.0 - low.0) / 1.3, high.1 - low.1);
    let collars = collars(low.1, tall);
    let (base, head) = (collars[0], collars[collars.len() - 1]);
    let k = &mut Bench::new(b, V(mid.0, low.1, mid.2), 0.);
    root(k, base, wide);
    for (i, y) in collars.iter().enumerate() {
        collar(k, *y, wide, i as i32);
    }
    for i in 1..collars.len() {
        stretch(k, i as i32, (collars[i - 1], collars[i]), wide);
    }
    crown(k, head, tall, wide);
}

/// The foot: a drum with pumps in it, bolted to the floor.
fn root(k: &mut Bench, h: f32, s: f32) {
    let r = 0.60 * s;
    k.lathe(O, &[(r + 0.035, 0.), (r + 0.035, 0.022), (r + 0.02, 0.028), (r, 0.030), (r, h * 0.5 - 0.008), (r + 0.006, h * 0.5 - 0.004), (r + 0.006, h * 0.5 + 0.004), (r, h * 0.5 + 0.008), (r, h - 0.02)], ENAMEL, 40);
    let core = V(r * 0.70, 0., r * 0.70);
    let p = k.at(0., 0., 0.);
    k.b.solids_for_light.push(bake::Solid::new(p - core, p + core + Y * h, ENAMEL));
    let small = k.b.fine;
    k.b.fine = true;
    for i in 0..16 {
        let a = (i as f32 + 0.5) * TAU / 16.;
        k.block(V(a.cos() * (r + 0.018), 0.030, a.sin() * (r + 0.018)), V(0.016, 0.014, 0.016), ZINC);
    }
    if h > 0.7 {
        for side in 0..4 {
            let mut p = k.part(O, side as f32 * 90., 0.);
            // A flat cover on a round drum needs a deep frame.
            let (w, tall, z) = (0.44, 0.52, r + 0.012);
            p.board(V(0., 0.50, z - 0.035), V(w, tall, 0.07), 0.006, ENAMEL);
            match side {
                0 => {
                    for (x, dial) in [(-0.105, GAUGE_BAR), (0.105, GAUGE_KELVIN)] {
                        p.drum(V(x, 0.63, z - 0.004), V(x, 0.63, z + 0.020), (0.082, 0.078), DARK, 24);
                        p.print(dial, V(x, 0.63, z + 0.0208), (0.150, 0.150));
                    }
                    p.print(PIPE_TAGS.cell(0, 1, 4), V(0., 0.475, z + 0.001), (0.30, 0.032));
                    p.print(PIPE_TAGS.cell(2, 1, 4), V(0., 0.425, z + 0.001), (0.30, 0.032));
                    for (x, c) in [(-0.10, 0x6dff9a), (-0.06, 0x6dff9a), (-0.02, 0x3a1210)] {
                        p.led(V(x, 0.335, z + 0.002), 0.010, c);
                    }
                    p.print(SIGN_VOLT, V(0.10, 0.33, z + 0.001), (0.085, 0.085));
                }
                1 => p.print(GRILLE, V(0., 0.50, z + 0.001), (0.40, 0.225)),
                2 => p.print(HATCH, V(0., 0.50, z + 0.001), (0.40, 0.2545)),
                _ => {
                    // A wheel to shut everything off. Nobody would dare.
                    p.pin(V(0., 0.56, z), V(0., 0.56, z + 0.030), 0.018, IRON);
                    p.ring(V(0., 0.56, z + 0.030), (X, Y), 0.105, 0.009, plain(0x7a2a1c, 0.6));
                    for j in 0..3 {
                        let d = V((j as f32 * PI / 3.).cos(), (j as f32 * PI / 3.).sin(), 0.) * 0.104;
                        p.pin(V(0., 0.56, z + 0.030) - d, V(0., 0.56, z + 0.030) + d, 0.0055, plain(0x7a2a1c, 0.6));
                    }
                    p.print(PIPE_TAGS.cell(1, 1, 4), V(0., 0.355, z + 0.001), (0.30, 0.032));
                }
            }
        }
    }
    k.b.fine = small;
}

/// Two rings of steel plate with a hoop around them. They carry the pipes, and the lamps.
fn collar(k: &mut Bench, y: f32, s: f32, n: i32) {
    let r = 0.612 * s;
    k.lathe(V(0., y - COLLAR, 0.), &[(0.10 * s, 0.), (r - 0.006, 0.), (r, 0.006), (r, 0.030), (r - 0.012, 0.034), (r - 0.012, 0.076), (r, 0.080), (r, 0.104), (r - 0.006, 0.110), (0.10 * s, 0.110)], FRAME, 36);
    let small = k.b.fine;
    k.b.fine = true;
    for i in 0..12 {
        let mut p = k.part(V(0., y, 0.), i as f32 * 30. + 15., 0.);
        p.blocks(prints::SMOOTH, &[
            (V(0., 0., r - 0.004), V(0.020, 0.036, 0.018), ZINC.1, ZINC.2),
            (V(0., 0.060, r - 0.040), V(0.018, 0.012, 0.018), ZINC.1, ZINC.2),
        ]);
    }
    if n % 3 == 1 {
        let mut p = k.part(V(0., y, 0.), 27. + n as f32 * 41., 0.);
        p.board(V(0., 0., r + 0.001), V(0.30, 0.085, 0.006), 0.002, FRAME);
        p.print([PIPE_TAGS.cell(1, 1, 4), PIPE_TAGS.cell(2, 1, 4), PIPE_TAGS.cell(0, 1, 4)][(n / 3) as usize % 3], V(0., 0., r + 0.0046), (0.28, 0.030));
    }
    k.b.fine = small;
}

/// From one collar to the next.
fn stretch(k: &mut Bench, n: i32, (low, high): (f32, f32), s: f32) {
    let (a, z) = (low + COLLAR, high - COLLAR);
    let round = |deg: f32, r: f32| V(deg.to_radians().sin() * r * s, 0., deg.to_radians().cos() * r * s);
    // The mast that carries everything, and three pipes along it.
    k.cuff(Y * a, Y * z, 0.105 * s, IRON);
    for (deg, r, paint) in [(20., 0.024, metal(0x6a4a34, 0.6)), (140., 0.030, ZINC), (262., 0.020, plain(0x18191a, 0.7))] {
        k.cuff(round(deg, 0.19) + Y * a, round(deg, 0.19) + Y * z, r * s, paint);
    }
    let lamp = |k: &Bench, i: usize, n: i32| k.dice(i as i32 * 37 + n * 5 + 300) > 0.13;
    for (i, (hue, full)) in PIPES.into_iter().enumerate() {
        let lamps = (lamp(k, i, n - 1), lamp(k, i, n));
        k.pipe(round(i as f32 * 30., OUT) + Y * a, z - a, THICK * s, lamps, full - a, i as f32, hue);
    }
    // What it gives to the room. The box is thinner than the ring of pipes, so that they and
    // their frame are in its light.
    let p = k.at(0., 0., 0.);
    let slim = V(0.23 * s, 0., 0.23 * s);
    k.b.solids_for_light.push(bake::Solid::new(p + Y * a - slim, p + Y * z + slim, Paint(GLOW, 0x2b6a76, 1.)));
    for i in 0..6 {
        let mut post = k.part(O, i as f32 * 60. + 15., 0.);
        post.block(V(0., (a + z) * 0.5, 0.575 * s), V(0.034, z - a, 0.034), POST);
    }
    if s < 1. {
        return;
    }
    // Two of the six fields are braced, one after the other around the column.
    for side in [0, 3] {
        let at = |i: i32, y: f32| round((n + side + i) as f32 * 60. + 15., 0.575) + Y * y;
        k.pin(at(0, a + 0.02), at(1, z - 0.02), 0.0066, POST);
        k.pin(at(1, a + 0.02), at(0, z - 0.02), 0.0066, POST);
    }
    // Cables, tied to every collar and never quite straight.
    for (i, (r, c)) in [(0.011, 0x141516), (0.009, 0x7a6420), (0.013, 0x141516), (0.008, 0x24405c), (0.010, 0x57241c), (0.009, 0x141516)].into_iter().enumerate() {
        let deg = 98. + i as f32 * 2.7;
        let sway = 2.4 * (k.dice(n * 11 + i as i32) - 0.5);
        let bulge = 0.016 * k.dice(n * 13 + i as i32 + 50);
        let mid = round(deg + sway, 0.590 + bulge) + Y * (a + z) * 0.5;
        k.hose(&[round(deg, 0.588) + Y * (low - 0.02), round(deg, 0.612) + Y * (low + 0.09), mid, round(deg, 0.612) + Y * (high - 0.09), round(deg, 0.588) + Y * (high + 0.02)], r, plain(c, 0.7));
    }
    k.b.fine = true;
    for y in [a + 0.10, z - 0.10] {
        let mut p = k.part(Y * y, 104.7, 0.);
        p.block(V(0., 0., 0.606), V(0.19, 0.016, 0.036), ZINC);
    }
    k.b.fine = false;
}

/// The upper end: a lid like that of a pressure vessel, and hoses that lead back down.
fn crown(k: &mut Bench, low: f32, high: f32, s: f32) {
    let h = high - low;
    let r = 0.52 * s;
    let mut line = vec![(0.30 * s, COLLAR), (r, COLLAR), (r, h * 0.46), (r + 0.03, h * 0.47), (r + 0.03, h * 0.56), (r, h * 0.57)];
    line.extend((1..=6).map(|i| {
        let a = i as f32 / 6. * PI * 0.5;
        (r * a.cos().max(0.12), h * (0.57 + 0.33 * a.sin()))
    }));
    line.push((0., h * 0.90));
    k.lathe(V(0., low, 0.), &line, ENAMEL, 36);
    k.drum(V(0., low + h * 0.88, 0.), V(0., high - 0.01, 0.), (0.055 * s, 0.050 * s), IRON, 12);
    let p = k.at(0., low, 0.);
    let core = V(r * 0.70, 0., r * 0.70);
    k.b.solids_for_light.push(bake::Solid::new(p - core, p + core + Y * (h * 0.8), ENAMEL));
    for i in 0..4 {
        let deg = i as f32 * 90. + 45.;
        let out = |r: f32, y: f32| V(deg.to_radians().sin() * r * s, low + y * h, deg.to_radians().cos() * r * s);
        k.hose(&[out(0.24, 0.80), out(0.28, 0.98), out(0.46, 0.99), out(0.585, 0.78), out(0.590, 0.30), out(0.585, 0.)], 0.021 * s, RUBBER);
    }
    k.b.fine = true;
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        k.block(V(a.cos() * (r + 0.012), low + h * 0.60, a.sin() * (r + 0.012)), V(0.020, 0.030, 0.020), ZINC);
    }
    k.b.fine = false;
}

/// The platforms for whoever has to change a lamp: joists and struts below, a lip around the
/// edge, and short strips of light in a rail of aluminium.
pub fn branches(b: &mut Builder) {
    for (n, top) in PLATFORMS.into_iter().enumerate() {
        let k = &mut Bench::new(b, V(0., top, -52.), 0.);
        for side in 0..4 {
            let mut p = k.part(O, side as f32 * 90., 0.);
            edge(&mut p, (n * 4 + side) as i32);
            // The plate that closes the corner between the round column and its square hole.
            let mut q = p.part(O, 45., 0.);
            q.block(V(0., -0.012, 0.765), V(0.64, 0.020, 0.31), FRAME);
        }
        // Joists in both directions, and struts back to the column.
        for s in [-1., 1.] {
            joist(k, V(-HALF + 0.03, -SLAB, s * 0.80), V(HALF - 0.03, -SLAB, s * 0.80));
            joist(k, V(s * 1.62, -SLAB, -HALF + 0.03), V(s * 1.62, -SLAB, HALF - 0.03));
            for t in [-1., 1.] {
                k.pin(V(s * 0.50, -1.42, t * 0.32), V(s * 1.62, -SLAB - 0.09, t * 0.80), 0.024, POST);
                k.block(V(s * 1.62, -SLAB - 0.10, t * 0.80), V(0.16, 0.012, 0.12), POST);
            }
        }
        k.lathe(V(0., -1.48, 0.), &[(0.60, 0.), (0.630, 0.004), (0.630, 0.10), (0.60, 0.104)], POST, 32);
        for s in [-1., 1.] {
            k.block(V(s * 0.60, -1.43, 0.), V(0.09, 0.08, 0.70), POST);
        }
        // The feed of the lights, clipped to a joist.
        let z = 0.80 - 0.045;
        k.hose(&[V(0.45, -0.33, 0.40), V(0.62, -0.36, 0.62), V(0.80, -0.385, z), V(1.30, -0.385, z), V(1.90, -0.385, z), V(2.13, -0.36, z + 0.02), V(HALF + 0.012, -0.20, z + 0.05)], 0.009, RUBBER);
    }
    // Black and yellow along the edge, where the boots have left it.
    for y in PLATFORMS {
        for s in [-1., 1.] {
            for t in [-1.06, 1.06] {
                prints::mark(b, MARK_STRIPE, V(t, y + 0.003, -52. + s * 2.10), (X * 2.10, Z * -0.13), 0xb8b2a0, 0.8);
                prints::mark(b, MARK_STRIPE, V(s * 2.10, y + 0.003, -52. + t), (Z * 2.10, X * 0.13), 0xb8b2a0, 0.8);
            }
        }
    }
}
/// One side of a platform, seen from the front.
fn edge(p: &mut Bench, n: i32) {
    let wide = 2. * HALF + 0.044;
    p.blocks(FRAME.0, &[
        (V(0., -0.013, HALF + 0.011), V(wide, 0.026, 0.022), FRAME.1, FRAME.2),
        (V(0., -SLAB + 0.013, HALF + 0.011), V(wide, 0.026, 0.022), FRAME.1, FRAME.2),
    ]);
    for i in 0..5 {
        let x = -HALF + 0.02 + (2. * HALF - 0.04) * i as f32 / 4.;
        p.block(V(x, -SLAB * 0.5, HALF + 0.008), V(0.016, SLAB - 0.05, 0.016), FRAME);
    }
    for i in 0..4 {
        let x = -HALF + 0.55 + 1.10 * i as f32;
        p.block(V(x, -0.236, HALF + 0.011), V(0.98, 0.026, 0.020), ZINC);
        // Not two of them have the same age. One stutters, two have given up.
        let (hue, wild) = match n * 4 + i {
            6 | 41 => (0x0c1012, 1.),
            21 => (0x7fb8c2, 2.7),
            m => ([0x6fa9b4, 0x7fb8c2, 0x5f9cab, 0x86b3b4][(m * 7 % 4) as usize], 1.),
        };
        p.block(V(x, -0.236, HALF + 0.0216), V(0.94, 0.010, 0.0016), Paint(GLOW, hue, wild));
    }
}
/// A beam like an I, from end to end below a floor.
fn joist(k: &mut Bench, a: V, z: V) {
    let (mid, d) = ((a + z) * 0.5, z - a);
    let size = |w: f32, h: f32| if d.0.abs() > d.2.abs() { V(d.0.abs(), h, w) } else { V(w, h, d.2.abs()) };
    k.blocks(POST.0, &[
        (mid - Y * 0.045, size(0.010, 0.090), POST.1, POST.2),
        (mid - Y * 0.094, size(0.075, 0.010), POST.1, POST.2),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_platform_of_the_memory_tree_is_held_by_a_collar() {
        let columns: Vec<&Block> = level().w.iter().filter(|s| s.kind == Kind::Core && (s.p.2 + 52.).abs() < 0.1 && s.p.0.abs() < 0.1).collect();
        assert_eq!(columns.len(), 1, "the column in the atrium");
        let (foot, tall) = (columns[0].p.1 - columns[0].h.1, columns[0].h.1 * 2.);
        let all = collars(foot, tall);
        for top in PLATFORMS {
            let slab = level().w.iter().any(|s| (s.p.1 + s.h.1 - top).abs() < 0.01 && (s.p.1 - s.h.1 - top + SLAB).abs() < 0.01 && (s.h.0 - HALF).abs() < 0.01);
            assert!(slab, "nobody can stand on the platform at {top}");
            // Where a pipe goes through a floor nobody should see that it ends there.
            assert!(all.iter().any(|y| (foot + y - top + SLAB * 0.5).abs() < 0.01), "no collar at {top}");
        }
        assert!(all.windows(2).all(|w| (0.8..2.5).contains(&(w[1] - w[0]))), "{all:?}");
        assert!(all[all.len() - 1] < tall);
    }
}

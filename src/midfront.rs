//! The middle of the approach in detail: the foot of the terrace with the underpass, the
//! footbridge and the switch house. What is solid is in midway.rs.
use super::fittings::{skin::*, Builder, Paint};
use super::carpenter::{metal, plain};
use super::tenement::{bulbs, cable};
use super::westfront::{arm, downpipe, hazard, meters, painted, pier, pipes, portal, shut, wall, EAST, NORTH, SOUTH, WEST};
use super::*;
use crate::level::midway::{BOOTH, BRIDGE, BRIDGE_X, FRAMES, HEAD, LOOKOUT, SWITCH, SWITCH_TOP, TERRACE, UNDER};

const DARK: Paint = Paint(PLATE, 0x24292e, 1.);
const STEEL: Paint = Paint(PLATE, 0x3a4146, 1.);
const RUST: Paint = Paint(PLATE, 0x5e4030, 1.);
const STONE: Paint = Paint(CONCRETE, 0x3f4346, 1.);
const BLACK: Paint = Paint(PLATE, 0x0c0e10, 1.);

/// How the walls, the ceiling and the bridge are finished. `p` is a point just in front.
pub(super) fn finish(kind: Kind, n: V, p: V, _shade: f32) -> Paint {
    let [a, z, ..] = UNDER;
    let [x0, x1, z0, z1] = BOOTH;
    if p.0 > x0 - 0.05 && p.0 < x1 + 0.05 && p.2 > z0 - 0.05 && p.2 < z1 + 0.05 && p.1 < 3. {
        // The room of the gatekeeper: green paint, yellow from smoke towards the ceiling.
        return if n.1 > 0.5 {
            Paint(MOSAIC, 0x4a4840, 1.)
        } else if n.1 < -0.5 {
            Paint(PLASTER, 0x4d4633, 1.1)
        } else {
            Paint(PLASTER, 0x4f5746, 1.1)
        };
    }
    match kind {
        // Tiles in the underpass, as in every station of this line.
        Kind::Brick if n.0.abs() > 0.5 && p.0 > a - 0.1 && p.0 < z + 0.1 => Paint(TILES, 0x74807c, METRO + 0.75),
        Kind::Brick => Paint(CONCRETE, 0x434850, 1.),
        Kind::Steel if p.0 < SWITCH[1] + 0.05 && p.2 > SWITCH[2] - 0.05 => {
            if n.1 > 0.5 { Paint(CONCRETE, 0x33373a, 1.) } else { Paint(PLATE, 0x37443f, 1.05) }
        }
        Kind::Steel => RUST,
        Kind::Grid => Paint(TREAD, 0x43474a, 1.),
        _ => STONE,
    }
}

pub(super) fn build(b: &mut Builder) {
    south(b);
    north(b);
    flanks(b);
    bridge(b);
    switch_house(b);
    strung(b);
    number(b);
    b.fine = true;
    underpass(b);
    b.fine = false;
}

/// The side that whoever starts the game looks at.
fn south(b: &mut Builder) {
    let [x0, x1, _, s] = TERRACE;
    let [a, z, ..] = UNDER;
    let w = wall(SOUTH, s);
    for (p, q) in [(x0, a - 0.42), (z + 0.42, x1)] {
        w.slab(b, (p, 0., 0.), (q, 0.5, 0.07), STONE);
        w.slab(b, (p, 0.5, 0.), (q, 0.55, 0.03), DARK);
    }
    mouth(b, w);
    booth(b);
    w.text(b, 3.22, 2.50, 0.264, "GATE CLOSED", 0.018, 0x7a3020);
    shut(b, w, 4.75, 0., "GATE", 0x3a4038, 2);
    arm(b, w, 3.4, 2.75, 0.36);
    // On the other side only what a tower needs to keep going.
    ironwork::junction(&mut w.bench(b, -4.2, 0.), 2);
    painted(b, w, -4.6, 2.75, 0.02, "3.2 M", 0.03, 0x6a6a5c);
}

/// The gatekeeper's window and his room. There has been nobody behind it for a long time, but the
/// light is still on, and one of his screens as well.
fn booth(b: &mut Builder) {
    let [x0, x1, z0, z1] = BOOTH;
    let (at, wide, sill, h) = LOOKOUT;
    let alu = metal(0x565b5a, 0.8);
    {
        // From outside: two panes in an aluminium frame, a tray for papers, a grille of the kind
        // that rolls down when the shift is over. It has not been down since.
        let t = &mut wall(SOUTH, TERRACE[3]).bench(b, at, sill);
        for s in [-1., 1.] {
            t.board(V(s * (wide * 0.5 - 0.02), h * 0.5, -0.075), V(0.04, h, 0.15), 0.004, alu);
            t.board(V(0., h * 0.5 + s * (h * 0.5 - 0.02), -0.075), V(wide, 0.04, 0.15), 0.004, alu);
        }
        t.board(V(0.09, h * 0.5, -0.115), V(0.038, h - 0.06, 0.055), 0.004, alu);
        t.board(V(0., -0.045, 0.085), V(wide + 0.26, 0.075, 0.27), 0.010, STONE);
        t.board(V(-0.42, 0.001, 0.045), V(0.40, 0.014, 0.23), 0.004, metal(0x7a7d79, 0.5));
        // Where one speaks: a disc with holes, in the middle of the left pane.
        let ear = V(-0.42, 0.46, -0.070);
        t.drum(ear, ear + Z * 0.012, (0.078, 0.074), metal(0x868984, 0.5), 22);
        for k in 0..13 {
            let (r, a) = if k == 0 { (0., 0.) } else if k < 6 { (0.026, k as f32 * 1.257) } else { (0.052, k as f32 * 0.898) };
            let p = ear + V(a.cos() * r, a.sin() * r, 0.0125);
            t.drum(p, p + Z * 0.001, (0.0058, 0.0056), BLACK, 8);
        }
        ironwork::shutter(t, (wide, h), h - 0.12, 0x46443c, 9);
    }
    // Inside. The foot of this bench is in the middle of the back wall, `v` goes to the window.
    let (mid, half, deep) = ((x0 + x1) * 0.5, (x1 - x0) * 0.5, z1 - z0);
    let t = &mut carpenter::Bench::new(b, V(mid, 0.012, z0), 0.);
    let (wood, dark) = (Paint(WOOD, 0x4e3a28, 0.9), plain(0x17181a, 0.8));
    // The desk below the window, and three drawers.
    t.board(V(0., 0.830, deep - 0.275), V(half * 2. - 0.01, 0.036, 0.55), 0.006, wood);
    t.board(V(0., 0.42, deep - 0.03), V(half * 2. - 0.02, 0.80, 0.02), 0.003, wood);
    t.board(V(half - 0.24, 0.41, deep - 0.28), V(0.42, 0.80, 0.50), 0.004, wood);
    for k in 0..3 {
        let y = 0.17 + 0.25 * k as f32;
        t.board(V(half - 0.24, y, deep - 0.537), V(0.39, 0.23, 0.018), 0.004, Paint(WOOD, 0x57412d, 0.8));
        t.board(V(half - 0.24, y + 0.06, deep - 0.555), V(0.11, 0.014, 0.022), 0.004, alu);
    }
    // A shelf with what he looked at all night: the street, the ramp, the forecourt.
    let y = 1.36;
    t.board(V(-0.36, y - 0.014, 0.20), V(1.62, 0.028, 0.40), 0.004, wood);
    for u in [-1.05, -0.36, 0.33] {
        t.board(V(u, y - 0.11, 0.15), V(0.022, 0.17, 0.30), 0.003, metal(0x2a2d2f, 1.));
    }
    for (i, (u, turn)) in [(-0.90, 9.), (-0.37, -3.), (0.17, -12.)].into_iter().enumerate() {
        let mut w = t.part(V(u, y, 0.19), turn, 0.);
        w.board(V(0., 0.185, -0.03), V(0.42, 0.35, 0.28), 0.018, dark);
        w.board(V(0., 0.200, 0.118), V(0.44, 0.38, 0.030), 0.012, plain(0x24262a, 0.7));
        // Only the middle one still has a picture.
        let glass = if i == 1 { Paint(SCREEN, 0x4a8f86, 1.) } else { plain(0x0a0c0d, 0.15) };
        w.board(V(0., 0.215, 0.131), V(0.345, 0.265, 0.008), 0.003, glass);
        for k in 0..3 {
            w.drum(V(0.10 + 0.035 * k as f32, 0.040, 0.132), V(0.10 + 0.035 * k as f32, 0.040, 0.142), (0.008, 0.007), alu, 10);
        }
    }
    // Keys to doors that are gone, on a board with hooks.
    let hooks = V(0.86, 1.52, 0.012);
    t.board(hooks, V(0.44, 0.52, 0.018), 0.004, Paint(WOOD, 0x3c2c1e, 1.));
    for k in 0..20 {
        let r = |i: i32| chance((k * 13 + i) as u32);
        let p = hooks + V(-0.17 + 0.085 * (k % 5) as f32, 0.18 - 0.115 * (k / 5) as f32, 0.010);
        t.rod(p, p + Z * 0.018, 0.0022, alu);
        if r(0) < 0.65 {
            let mut w = t.part(p + V(0., -0.004, 0.012), 0., 0.);
            let lean = (r(1) - 0.5) * 0.02;
            w.ring(V(0., -0.010, 0.), (X, Y), 0.009, 0.0016, alu);
            w.board(V(lean, -0.034, 0.), V(0.008, 0.036, 0.003), 0.001, metal(0x8a7a48, 0.5));
            w.board(V(lean, -0.030, 0.004), V(0.020, 0.030, 0.002), 0.001, plain([0x8a2a20, 0x8f8a76, 0x2c4a6a][(r(2) * 2.99) as usize], 0.7));
        }
    }
    // The tube at the ceiling is dead. The lamp on the desk has to do.
    backstreet::batten(t, V(-0.1, 2.80, 0.85), 1.22, 2., 0.09, 0, None);
    // His jacket is on its hook, the way he left it.
    let coat = V(1.13, 1.78, 0.06);
    t.rod(coat - Z * 0.05, coat + Z * 0.03, 0.006, alu);
    let drape = |s: f32, k: f32| {
        // Around the front, wider and wider downwards, in folds.
        let a = (s - 0.5) * 2.9;
        let r = 0.045 + 0.13 * k.powf(0.6);
        let fold = 1. + 0.16 * k * (a * 6.3 + 0.7).sin();
        V(coat.0 + a.sin() * r * 1.05 * fold, coat.1 + 0.02 - 0.78 * k - 0.05 * (a * 1.1).cos() * k, 0.02 + (a.cos() + 0.25).max(0.) * r * 0.72 * fold)
    };
    backstreet::skin(t, (22, 9), CARPET, 4., &drape, &|s, _| if (s - 0.5).abs() < 0.03 { 0x16181b } else { 0x252b33 });
}

/// Frame and lintel around the way in, the same at both ends.
fn mouth(b: &mut Builder, w: westfront::Wall) {
    let [a, z, ..] = UNDER;
    portal(b, w, (a, z), (0., HEAD - 0.1), 0.4, RUST);
    for x in [a - 0.26, z + 0.26] {
        pier(b, w, x, 0., HEAD + 0.28);
        hazard(b, w, x, 0.135, (0.24, 1.6), 0.106);
    }
    // The gate that used to come down is rolled up in this box. Its last bar hangs out.
    let (mid, wide) = ((a + z) * 0.5, z - a);
    let t = &mut w.bench(b, mid, HEAD);
    t.board(V(0., 0.110, 0.170), V(wide + 0.20, 0.380, 0.340), 0.016, metal(0x3a4146, 1.05));
    ironwork::panel(t, ((-wide * 0.5 - 0.09, -0.065), (wide * 0.5 + 0.09, 0.285)), 0.3415, 0x3f464a, 0.48, 5);
    for k in 0..=6 {
        let u = -wide * 0.5 + wide * k as f32 / 6.;
        t.board(V(u, 0.110, 0.344), V(0.045, 0.350, 0.006), 0.002, DARK);
        for y in [-0.03, 0.25] {
            t.rod(V(u, y, 0.346), V(u, y, 0.354), 0.010, STEEL);
        }
    }
    t.board(V(0., -0.100, 0.230), V(wide - 0.06, 0.080, 0.050), 0.006, RUST);
    t.board(V(0., -0.146, 0.230), V(wide - 0.08, 0.016, 0.030), 0.004, plain(0x141517, 0.8));
    // Cold tubes below it. They are the only new thing here, and one of them is dead already.
    ironwork::tubes(t, (-wide * 0.5 + 0.02, wide * 0.5 - 0.02), -0.150, 0.110, 0xbfe8f4, if w.at(0., 0., 1.).2 > -12. { 2 } else { 0 });
}

/// Towards the forecourt of the tower.
fn north(b: &mut Builder) {
    let [x0, x1, n, _] = TERRACE;
    let [a, z, ..] = UNDER;
    let w = wall(NORTH, n);
    for (p, q) in [(x0, a - 0.42), (z + 0.42, x1)] {
        w.slab(b, (p, 0., 0.), (q, 0.5, 0.07), STONE);
    }
    mouth(b, w);
    ironwork::slats(&mut w.bench(b, 3.3, 0.), ((-1.2, 1.15), (1.2, 2.65)), 0., 0.075, 0x454b4e, 36);
    ironwork::junction(&mut w.bench(b, -4.1, 0.), 1);
    w.text(b, 3.35, 3., 0.03, "TO STREET", 0.022, 0x58c0a0);
}

/// The long sides. In the west the works lean against the southern half.
fn flanks(b: &mut Builder) {
    let [x0, x1, n, s] = TERRACE;
    let east = wall(EAST, x1);
    ironwork::shutter(&mut east.bench(b, -12.9, 0.), (2.24, 2.7), 0., 0x3f423a, 174);
    ironwork::junction(&mut east.bench(b, -16., 0.), 4);
    ironwork::slats(&mut east.bench(b, -19., 0.), ((-1.2, 1.15), (1.2, 2.65)), 0., 0.075, 0x454b4e, 209);
    east.slab(b, (n, 0., 0.), (s, 0.4, 0.05), STONE);
    let west = wall(WEST, x0);
    ironwork::slats(&mut west.bench(b, -19.2, 0.), ((-1.1, 1.15), (1.1, 2.65)), 0., 0.075, 0x454b4e, 211);
}

/// Truss, stencilled name and lamps of the footbridge.
fn bridge(b: &mut Builder) {
    let (x0, x1) = BRIDGE_X;
    let (north, south) = BRIDGE;
    let y = 4.;
    for (z, out) in [(north, NORTH), (south, SOUTH)] {
        let w = wall(out, z);
        // Two chords with a sheet between them: people below used to throw things.
        w.slab(b, (x0, y - 0.62, -0.09), (x1, y - 0.54, 0.05), RUST);
        w.slab(b, (x0, y - 0.03, -0.05), (x1, y + 0.05, 0.05), RUST);
        w.slab(b, (x0, y - 0.54, -0.03), (x1, y - 0.03, 0.), Paint(PLATE, 0x3f3a34, 1.05));
        let n = 13;
        for i in 0..=n {
            let x = x0 + (x1 - x0) * i as f32 / n as f32;
            w.slab(b, (x - 0.035, y - 0.58, 0.), (x + 0.035, y - 0.02, 0.045), RUST);
        }
        for r in [(0.13, 0.05), (0.21, 0.03)] {
            w.rod(b, (x0, y - 0.62 - r.0, -0.12), (x1, y - 0.62 - r.0, -0.12), r.1, 0x23272a);
        }
    }
    let w = wall(SOUTH, south);
    // Paint was not enough: no lamp shines on this side of the bridge, and it is the sign
    // that tells the way. Old bulbs, a long way from bright.
    w.text(b, -0.3, y - 0.12, 0.05, "MERIDIAN GATE", 0.045, 0x9a7a48);
    // Beams across, below the floor.
    for i in 0..=8 {
        let x = x0 + 0.1 + (x1 - x0 - 0.2) * i as f32 / 8.;
        b.slab(V(x - 0.05, y - 0.32, north), V(x + 0.05, y - 0.12, south), DARK);
    }
    // A lamp on a post of scaffolding pipe.
    let post = V(-1.9, y, north + 0.05);
    b.rod(post, post + Y * 2.5, 0.03, PLATE, 0x4a3628);
    b.rod(post + Y * 2.45, V(-1.9, y + 2.45, -8.35), 0.02, PLATE, 0x4a3628);
    // The frames it stands on, braced crosswise.
    for x in FRAMES {
        let (p, q) = (V(x, 0., north + 0.1), V(x, 0., south - 0.1));
        b.rod(p + Y * 1.9, q + Y * 3.4, 0.022, PLATE, 0x4a3628);
        b.rod(q + Y * 1.9, p + Y * 3.4, 0.022, PLATE, 0x4a3628);
        b.slab(V(x - 0.05, y - 0.62, north), V(x + 0.05, y - 0.5, south), RUST);
        for foot in [p, q] {
            b.brick(foot + Y * 0.04, V(0.34, 0.08, 0.34), DARK);
        }
        // Yellow and black at the height of a bumper.
        for k in 0..5 {
            let paint = if k % 2 == 0 { Paint(PLATE, 0x8a6620, 1.) } else { BLACK };
            for foot in [p, q] {
                b.brick(foot + Y * (0.42 + 0.2 * k as f32), V(0.172, 0.2, 0.172), paint);
            }
        }
    }
}

/// What has been strung across the street over the years. The two sides never had much to
/// say to each other, but they share their electricity.
fn strung(b: &mut Builder) {
    // Bulbs from terrace to terrace, and from the control room to the hotel.
    bulbs(b, V(-6.5, 5.6, 12.9), V(6.55, 5.3, 12.4), 0.5, 15);
    bulbs(b, V(-8.2, 7.5, 6.6), V(8.3, 7.2, 7.4), 0.9, 19);
    // Power, twice as much as allowed.
    for (k, (p, q, sag)) in [
        (V(-6.5, 7.2, 1.2), V(8.4, 7.4, -0.6), 0.7),
        (V(-6.5, 7.1, 1.35), V(8.4, 7.4, -0.3), 1.),
        (V(-6.5, 7.05, 1.2), V(6.9, 9.2, 3.0), 0.9),
        (V(-8.2, 7.4, 9.4), V(6.9, 9.4, 2.2), 0.8),
        (V(-6.5, 11.6, 2.8), V(6.9, 11.5, 0.6), 0.6),
        (V(-6.5, 11.5, 2.6), V(6.9, 11.4, 0.4), 0.9),
    ].into_iter().enumerate() {
        cable(b, p, q, sag, [0.018, 0.012, 0.022][k % 3]);
    }
}

/// Number on the first deck, on a plate of its own: nobody can read white on yellow.
fn number(b: &mut Builder) {
    let w = wall(SOUTH, 12.014);
    w.slab(b, (-2.35, 3.53, 0.), (-1.05, 3.92, 0.012), BLACK);
    painted(b, w, -1.7, 3.88, 0.018, "01", 0.044, 0xc4c2b0);
}

/// A steel box full of transformers. It hums.
fn switch_house(b: &mut Builder) {
    let [x0, x1, z0, z1] = SWITCH;
    let top = SWITCH_TOP;
    const GREEN: u32 = 0x3b4a45;
    for (w, a, z, seed) in [(wall(SOUTH, z1), x0, x1, 3), (wall(NORTH, z0), x0, x1, 11), (wall(EAST, x1), z0, z1, 19), (wall(WEST, x0), z0, z1, 27)] {
        let long = z - a;
        let t = &mut w.bench(b, (a + z) * 0.5, 0.);
        // A plinth of concrete, the edge of the roof, and sheets with a post at every joint.
        t.board(V(0., 0.11, 0.025), V(long + 0.10, 0.22, 0.05), 0.012, STONE);
        t.board(V(0., top - 0.05, 0.045), V(long + 0.18, 0.14, 0.09), 0.008, DARK);
        let n = (long / 0.95).round() as i32;
        for i in 0..=n {
            let u = -long * 0.5 + long * i as f32 / n as f32;
            t.board(V(u.clamp(-long * 0.5 + 0.035, long * 0.5 - 0.035), top * 0.5 + 0.05, 0.016), V(0.075, top - 0.34, 0.032), 0.005, metal(0x36423e, 1.));
            if i < n {
                ironwork::panel(t, ((u + 0.03, 0.23), (u + long / n as f32 - 0.03, top - 0.12)), 0.006, GREEN, 0.42, seed + i);
            }
        }
    }
    // Two doors with slats, and a lamp between them and the rain.
    let w = wall(SOUTH, z1);
    for (i, x) in [-4.2, -3.05].into_iter().enumerate() {
        let t = &mut w.bench(b, x, 0.235);
        t.part(V(0., 0., 0.028), 0., 0.).board(V(0., 1.06, -0.012), V(1.13, 2.2, 0.03), 0.004, DARK);
        ironwork::door(&mut t.part(V(0., 0., 0.012), 0., 0.), (0.94, 2.06), 0x44524b, 31 + i as i32);
        ironwork::slats(t, ((-0.30, 1.36), (0.30, 1.86)), 0.050, 0.036, 0x44524b, 41 + i as i32);
        ironwork::slats(t, ((-0.30, 0.36), (0.30, 0.76)), 0.050, 0.036, 0x44524b, 51 + i as i32);
        ironwork::flash(t, V(0., 1.17, 0.052), 0.105);
    }
    arm(b, w, -3.6, 2.7, 0.3);
    let w = wall(EAST, x1);
    meters(b, w, -5.55, 0., 2);
    downpipe(b, w, -6.7, 0., top - 0.1);
    ironwork::slats(&mut wall(NORTH, z0).bench(b, -3.6, 0.), ((-0.95, 1.), (0.95, 2.4)), 0.02, 0.075, 0x454b4e, 39);
}

/// Inside: pipes, cables, and the traces of everybody who has waited here.
fn underpass(b: &mut Builder) {
    let [a, z, n, s] = UNDER;
    let (west, east) = (wall(EAST, a), wall(WEST, z));
    pipes(b, west, (n + 0.5, s - 0.5), HEAD - 0.32, 3, Some(-14.2));
    // Cable trough along the other side.
    east.slab(b, (n + 0.45, HEAD - 0.5, 0.), (s - 0.45, HEAD - 0.42, 0.24), DARK);
    for (d, r, tint) in [(0.05, 0.03, 0x15181c), (0.11, 0.022, 0x3a1f1c), (0.17, 0.034, 0x1d2126)] {
        east.rod(b, (n + 0.45, HEAD - 0.4, d), (s - 0.45, HEAD - 0.4, d), r, tint);
    }
    for w in [west, east] {
        // Skirting, a dark band above the tiles, and one row in another colour.
        w.slab(b, (n + 0.42, 0., 0.), (s - 0.42, 0.16, 0.03), STONE);
        w.slab(b, (n + 0.42, 1.5, 0.), (s - 0.42, 1.58, 0.012), Paint(PLATE, 0x7a4a22, 0.9));
        w.slab(b, (n + 0.42, 2.42, 0.), (s - 0.42, 2.48, 0.02), DARK);
    }
    // Beams below the ceiling.
    for k in 0..4 {
        let at = s - 2. - 2.05 * k as f32;
        b.slab(V(a, HEAD - 0.16, at - 0.09), V(z, HEAD, at + 0.09), Paint(PLATE, 0x34383a, 1.));
    }
    // The gutter in the middle has not been emptied since the gate closed.
    b.slab(V(-0.86, 0.004, n + 0.2), V(-0.54, 0.02, s - 0.2), Paint(TREAD, 0x3c4042, 0.9));
    shut(b, east, -17.6, 0.02, "U2", 0x40463c, 1);
    ironwork::slats(&mut west.bench(b, -18.4, 0.), ((-0.65, 0.9), (0.65, 1.9)), 0., 0.075, 0x454b4e, 202);
}

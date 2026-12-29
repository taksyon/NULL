//! The middle of the approach in detail: the foot of the terrace with the underpass, the
//! footbridge and the switch house. What is solid is in midway.rs.
use super::fittings::{skin::*, Builder, Paint};
use super::stacks;
use super::tenement::{bulbs, cable};
use super::westfront::{arm, bars, downpipe, hazard, meters, painted, panes, pier, pipes, portal, shut, wall, EAST, NORTH, SOUTH, WEST};
use super::*;
use crate::level::midway::{BRIDGE, BRIDGE_X, FRAMES, HEAD, SWITCH, SWITCH_TOP, TERRACE, UNDER};

const DARK: Paint = Paint(PLATE, 0x24292e, 1.);
const STEEL: Paint = Paint(PLATE, 0x3a4146, 1.);
const RUST: Paint = Paint(PLATE, 0x5e4030, 1.);
const STONE: Paint = Paint(CONCRETE, 0x3f4346, 1.);
const BLACK: Paint = Paint(PLATE, 0x0c0e10, 1.);

/// How the walls, the ceiling and the bridge are finished. `p` is a point just in front.
pub(super) fn finish(kind: Kind, n: V, p: V, _shade: f32) -> Paint {
    let [a, z, ..] = UNDER;
    match kind {
        // Tiles in the underpass, as in every station of this line.
        Kind::Brick if n.0.abs() > 0.5 && p.0 > a - 0.1 && p.0 < z + 0.1 => Paint(TILES, 0x74807c, 0.75),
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
    // The gatekeeper's window. There has been nobody behind it for a long time, but the
    // light is still on.
    panes(b, w, (2.35, 4.1), (1.15, 2.25), 0xffc888, 5);
    bars(b, w, (2.35, 4.1), (1.15, 2.25));
    w.slab(b, (2.2, 1.02, 0.), (4.25, 1.1, 0.26), STEEL);
    w.text(b, 3.22, 2.62, 0.05, "GATE CLOSED", 0.018, 0x7a3020);
    shut(b, w, 4.75, 0., "GATE", 0x3a4038, 2);
    arm(b, w, 3.4, 2.75, 0.36);
    // On the other side only what a tower needs to keep going.
    let (side, u) = w.side(-4.2);
    stacks::junction(b, &side, u, 2);
    painted(b, w, -4.6, 2.75, 0.02, "3.2 M", 0.03, 0x6a6a5c);
}

/// Frame and lintel around the way in, the same at both ends.
fn mouth(b: &mut Builder, w: westfront::Wall) {
    let [a, z, ..] = UNDER;
    portal(b, w, (a, z), (0., HEAD - 0.1), 0.4, RUST);
    for x in [a - 0.26, z + 0.26] {
        pier(b, w, x, 0., HEAD + 0.28);
        hazard(b, w, x, 0.135, (0.24, 1.6), 0.106);
    }
    // The gate that used to come down is rolled up in this box.
    w.slab(b, (a - 0.1, HEAD - 0.08, 0.), (z + 0.1, HEAD + 0.3, 0.34), STEEL);
    w.slab(b, (a - 0.1, HEAD - 0.12, 0.05), (z + 0.1, HEAD - 0.08, 0.3), BLACK);
    for k in 0..9 {
        let x = a + 0.15 + (z - a - 0.3) * k as f32 / 8.;
        w.slab(b, (x - 0.02, HEAD - 0.06, 0.34), (x + 0.02, HEAD + 0.28, 0.355), DARK);
    }
    // A strip of cold light below it.
    w.slab(b, (a + 0.3, HEAD - 0.145, 0.12), (z - 0.3, HEAD - 0.12, 0.2), Paint(GLOW, 0xbfe8f4, 1.));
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
    let (side, u) = w.side(3.3);
    stacks::louvre(b, &side, u, 1.9, 2.4, 1.5);
    let (side, u) = w.side(-4.1);
    stacks::junction(b, &side, u, 1);
    w.text(b, 3.35, 3., 0.03, "TO STREET", 0.022, 0x58c0a0);
}

/// The long sides. In the west the works lean against the southern half.
fn flanks(b: &mut Builder) {
    let [x0, x1, n, s] = TERRACE;
    let east = wall(EAST, x1);
    let (side, u) = east.side(-12.9);
    stacks::shutter(b, &side, u, 0.6);
    let (side, u) = east.side(-16.);
    stacks::junction(b, &side, u, 4);
    let (side, u) = east.side(-19.);
    stacks::louvre(b, &side, u, 1.9, 2.4, 1.5);
    east.slab(b, (n, 0., 0.), (s, 0.4, 0.05), STONE);
    let west = wall(WEST, x0);
    let (side, u) = west.side(-19.2);
    stacks::louvre(b, &side, u, 1.9, 2.2, 1.5);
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
    for (w, a, z) in [(wall(SOUTH, z1), x0, x1), (wall(NORTH, z0), x0, x1), (wall(EAST, x1), z0, z1), (wall(WEST, x0), z0, z1)] {
        w.slab(b, (a - 0.02, 0., 0.), (z + 0.02, 0.22, 0.05), STONE);
        w.slab(b, (a - 0.06, top - 0.12, 0.), (z + 0.06, top + 0.02, 0.09), DARK);
        for s in [a + 0.05, z - 0.05] {
            w.slab(b, (s - 0.05, 0.22, 0.), (s + 0.05, top - 0.12, 0.03), STEEL);
        }
    }
    // Two doors with slats, and a lamp between them and the rain.
    let w = wall(SOUTH, z1);
    for x in [-4.2, -3.05] {
        w.slab(b, (x - 0.52, 0.24, 0.), (x + 0.52, 2.35, 0.04), Paint(PLATE, 0x46534c, 1.));
        let (side, u) = w.side(x);
        stacks::louvre(b, &side, u, 1.85, 0.8, 0.7);
        stacks::louvre(b, &side, u, 0.62, 0.8, 0.5);
        w.slab(b, (x + 0.38, 1.12, 0.04), (x + 0.44, 1.34, 0.08), Paint(PLATE, 0x7a7a70, 0.7));
    }
    arm(b, w, -3.6, 2.7, 0.3);
    painted(b, w, -3.05, 1.36, 0.046, "11 KV", 0.022, 0x8a6a20);
    let w = wall(EAST, x1);
    meters(b, w, -5.55, 0., 2);
    downpipe(b, w, -6.7, 0., top - 0.1);
    let w = wall(NORTH, z0);
    let (side, u) = w.side(-3.6);
    stacks::louvre(b, &side, u, 1.7, 1.9, 1.4);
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
    let (side, u) = west.side(-18.4);
    stacks::louvre(b, &side, u, 1.4, 1.3, 1.);
}

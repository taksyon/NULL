//! The top of the house on the roof: a cooling unit, a tray of cables, a hatch, a lamp, puddles.
//!
//! This is where the mission ends, and it was a field of felt with a mast at one end. A roof
//! like this carries what did not fit anywhere else: the unit that cools the rooms below, with
//! its fan on top, the cables of the mast in a tray on rubber blocks, and the hatch through
//! which all of it was carried up. Each is something to crouch behind or to step over. The
//! solid boxes are `TOP_ROOF` in plan_penthouse.rs.
use super::*;
use level::plans::penthouse::{TOP_LAMP, TOP_ROOF};

/// Is this one of the boxes that are drawn here?
pub fn owns(s: &Block) -> bool {
    TOP_ROOF.iter().any(|r| is(s, *r))
}

pub fn build(b: &mut Builder) {
    unit(b);
    hatch(b);
    for (low, high) in &TOP_ROOF[3..] {
        tray(b, *low, *high);
    }
    // Water stands where the felt has sunk between the joists. Each lies a hair higher than the last.
    let wet = plain(0x0b0c0c, 0.02);
    for (i, (x, z, w, d)) in [(-2.6, -52.2, 0.62, 0.38), (-1.9, -51.5, 0.3, 0.22), (3.3, -56.4, 0.44, 0.7), (-8.4, -48.6, 0.5, 0.32), (7.2, -47.6, 0.36, 0.26)].into_iter().enumerate() {
        puddle(b, V(x, UP + 0.006 + 0.0006 * i as f32, z), (w, d), wet, i as i32 + 20);
    }
}

/// The cooling unit: a box of sheet metal on two skids, slats on its long sides, the fan on top,
/// and beside it the only lamp up here, low enough that it is not seen from the street.
fn unit(b: &mut Builder) {
    let (low, high) = TOP_ROOF[0];
    let (mid, size) = ((low + high) * 0.5, high - low);
    b.solids_for_light.push(bake::Solid::new(low + V(0.06, 0., 0.06), high - V(0.06, 0.06, 0.06), SHEET));
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 0.);
    for s in [-1., 1.] {
        k.board(V(s * size.0 * 0.32, 0.04, 0.), V(0.12, 0.08, size.2), 0.004, IRON);
    }
    k.board(V(0., 0.08 + (size.1 - 0.08) * 0.5, 0.), V(size.0 - 0.02, size.1 - 0.08, size.2 - 0.02), 0.012, SHEET);
    for s in [-1., 1.] {
        // Slats, with the dark of the coil behind them.
        k.board(V(0., 0.6, s * (size.2 * 0.5 - 0.008)), V(size.0 - 0.3, 0.72, 0.004), 0.001, plain(0x070808, 1.));
        for i in 0..9 {
            k.board(V(0., 0.28 + 0.08 * i as f32, s * (size.2 * 0.5 - 0.002)), V(size.0 - 0.26, 0.022, 0.016), 0.001, ZINC);
        }
        weep(&mut k, V(0.5 * s, 0.22, s * (size.2 * 0.5 + 0.001)), 0.05, 0.16);
    }
    let fan_at = (TOP_ROOF[1].0 + TOP_ROOF[1].1) * 0.5 - V(mid.0, low.1, mid.2);
    fan(&mut k, V(fan_at.0, size.1, fan_at.2), 0.4);
    // A box with the switch, and the pipe with its wires down to the tray.
    let (u, v) = (TOP_ROOF[4].0 .0 + 0.15 - mid.0, -size.2 * 0.5 - 0.035);
    k.board(V(u, 0.78, v), V(0.26, 0.34, 0.07), 0.006, plain(0x55595a, 0.7));
    k.wire(V(u, 0.61, v), V(u, 0.16, v), 0.014, ZINC);
    // The lamp: a jar in a cage on the short side. It is lit all the time and never flickers.
    let p = TOP_LAMP - V(mid.0, low.1, mid.2);
    k.board(p - X * 0.07, V(0.05, 0.2, 0.26), 0.006, IRON);
    k.board(p - X * 0.02, V(0.07, 0.11, 0.17), 0.02, Paint(GLOW, 0xffc890, 1.));
    for i in 0..4 {
        let v = -0.09 + 0.06 * i as f32;
        k.wire(p + V(-0.05, -0.07, v), p + V(0.03, -0.07, v), 0.004, IRON);
        k.wire(p + V(0.03, -0.07, v), p + V(0.03, 0.07, v), 0.004, IRON);
    }
}

/// The way down: a kerb with a lid of zinc, a handle, two hinges and a padlock.
fn hatch(b: &mut Builder) {
    let (low, high) = TOP_ROOF[2];
    let (mid, size) = ((low + high) * 0.5, high - low);
    b.solids_for_light.push(bake::Solid::new(low + V(0.05, 0., 0.05), high - V(0.05, 0.05, 0.05), ZINC));
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 0.);
    k.board(V(0., (size.1 - 0.06) * 0.5, 0.), V(size.0 - 0.08, size.1 - 0.06, size.2 - 0.08), 0.008, Paint(CONCRETE, 0x1e2023, 0.8));
    k.board(V(0., size.1 - 0.03, 0.), V(size.0, 0.06, size.2), 0.008, ZINC);
    for s in [-1., 1.] {
        k.board(V(s * 0.28, size.1 - 0.025, -size.2 * 0.5), V(0.12, 0.05, 0.05), 0.004, IRON);
        k.wire(V(s * 0.14, size.1, size.2 * 0.3), V(s * 0.14, size.1 + 0.05, size.2 * 0.3), 0.007, IRON);
    }
    k.wire(V(-0.14, size.1 + 0.05, size.2 * 0.3), V(0.14, size.1 + 0.05, size.2 * 0.3), 0.007, IRON);
    k.board(V(0., size.1 - 0.06, size.2 * 0.5 + 0.012), V(0.06, 0.08, 0.024), 0.004, RUST);
    // Felt turned up against the kerb, and the dirt that the rain leaves around it.
    k.board(V(0., 0.004, 0.), V(size.0 + 0.3, 0.008, size.2 + 0.3), 0.001, Paint(CONCRETE, 0x141416, 0.5));
}

/// A tray of cables from one box to the other: a trough of zinc on blocks of rubber, three
/// cables in it. As high as a step, so one walks over it without thinking.
fn tray(b: &mut Builder, low: V, high: V) {
    let (mid, size) = ((low + high) * 0.5, high - low);
    let along = if size.0 > size.2 { X } else { Z };
    let across = if size.0 > size.2 { Z } else { X };
    let (long, wide) = (size.dot(along), size.dot(across));
    let foot = V(mid.0, low.1, mid.2);
    let n = (long / 1.4).ceil() as i32;
    for i in 0..=n {
        let p = foot + along * (long * (i as f32 / n as f32 - 0.5) * 0.96);
        b.slab(p - along * 0.06 - across * (wide * 0.5) , p + along * 0.06 + across * (wide * 0.5) + Y * 0.09, RUBBER);
    }
    let half = along * (long * 0.5);
    b.slab(foot - half - across * (wide * 0.5 - 0.01) + Y * 0.09, foot + half + across * (wide * 0.5 - 0.01) + Y * 0.105, ZINC);
    for s in [-1., 1.] {
        let side = across * (s * (wide * 0.5 - 0.016));
        b.slab(foot - half + side - across * 0.006 + Y * 0.105, foot + half + side + across * 0.006 + Y * (size.1 - 0.004), ZINC);
    }
    for (i, (r, tint)) in [(0.024, 0x101112), (0.017, 0x16181a), (0.02, 0x0d0e10)].into_iter().enumerate() {
        let side = across * (wide * (i as f32 - 1.) * 0.26);
        b.rod(foot - half + side + Y * (0.107 + r), foot + half + side + Y * (0.107 + r), r, RUBBER.0, tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tray_on_the_top_roof_is_a_step_and_the_unit_hides_whoever_crouches() {
        let l = level();
        for (i, (low, high)) in TOP_ROOF.into_iter().enumerate() {
            assert!(l.w.iter().any(|s| is(s, (low, high))), "box {i} is not in the level");
            // Everything stands on the felt of the upper roof or on the unit, and inside its edge.
            assert!(low.0 > -11. && high.0 < 11. && low.2 > -64. && high.2 < -42.);
        }
        // Somebody who crouches is 1.06 m tall, and walks up 0.36 m without a jump.
        assert!(TOP_ROOF[0].1 .1 - UP >= 1.06);
        assert!(TOP_ROOF[2..].iter().all(|(_, high)| high.1 - UP <= 0.36));
        // The lamp shines on the roof only: its light ends at the felt.
        let lamp = l.lamps.iter().find(|lamp| (lamp.p - TOP_LAMP).len() < 0.2).unwrap();
        assert!(lamp.min.1 >= UP && lamp.flicker == 0.);
    }
}

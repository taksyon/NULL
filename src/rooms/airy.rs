//! What chairs, stools and trolleys are to the light: a few small blocks instead of one closed box.
//!
//! The light of the level is worked out once, from boxes (bake.rs). A closed box in place of a
//! wheelchair leaves a black rectangle on the wall behind it and a black square on the floor. No
//! frame of thin tubes ever did that: light falls through between the spokes and under the seat.
use super::*;
use clutter::Piece::{self, *};
use fittings::skin;

/// Something that stops light, as shares of the width, height and depth of the whole piece: where
/// its middle is, and how far it reaches from end to end. The front looks to +z.
type Part = ([f32; 3], [f32; 3]);

/// The parts of a piece that stop light, or nothing if the piece is as good as a closed box.
fn parts(item: Piece) -> Vec<Part> {
    let board = |h: f32| ([0., h, 0.], [0.94, 0.05, 0.94]);
    let seat = |h: f32, wide: f32| ([0., h, 0.04], [wide, 0.07, wide]);
    let back = |low: f32, high: f32, z: f32| ([0., (low + high) * 0.5, z], [0.6, high - low, 0.07]);
    let stem = |h: f32| ([0., h * 0.5, 0.], [0.11, h, 0.11]);
    match item {
        Wheelchair => vec![
            ([0., 0.47, 0.02], [0.55, 0.05, 0.42]),
            back(0.5, 0.92, -0.2),
            ([-0.4, 0.28, -0.14], [0.05, 0.36, 0.4]),
            ([0.4, 0.28, -0.14], [0.05, 0.36, 0.4]),
        ],
        Labstool => vec![seat(0.58, 0.62), back(0.74, 1., -0.3), stem(0.55)],
        Highstool => vec![seat(0.7, 0.62), back(0.82, 1., -0.3), stem(0.68)],
        Taskchair | Execchair => vec![seat(0.46, 0.78), back(0.55, 1., -0.36), stem(0.42)],
        Rollstool => vec![seat(0.94, 0.9), stem(0.9)],
        Stool | Barstool => vec![seat(0.96, 0.8), stem(0.3)],
        Foldchair | Plainchair | Dining | Chair | Monobloc => vec![seat(0.56, 0.86), back(0.6, 1., -0.4)],
        Steelcart | Tubcart => vec![board(0.2), board(0.58), board(0.94)],
        Stepladder => vec![
            ([0., 0.24, 0.28], [0.8, 0.03, 0.2]),
            ([0., 0.5, 0.1], [0.8, 0.03, 0.2]),
            ([0., 0.76, -0.08], [0.8, 0.03, 0.2]),
        ],
        _ => Vec::new(),
    }
}

/// Hand an open piece to the light. The answer `false` means that it is a closed one, and that
/// somebody else has to do it.
pub fn shade(b: &mut Builder, t: &clutter::Thing) -> bool {
    /// No block is longer than this, so that a chair turned by half a right angle keeps its shape
    /// although every block stands straight.
    const GRAIN: f32 = 0.22;
    let parts = parts(t.item);
    let size = t.item.size();
    let (s, c) = t.turn.sin_cos();
    for (mid, reach) in &parts {
        let (wide, tall, deep) = (reach[0] * size.0, reach[1] * size.1, reach[2] * size.2);
        let count = |length: f32| (length / GRAIN).ceil().max(1.);
        let (nx, nz) = (count(wide), count(deep));
        let (w, d) = (wide / nx, deep / nz);
        let half = V((c * w).abs() + (s * d).abs(), tall, (s * w).abs() + (c * d).abs()) * 0.5;
        for i in 0..nx as i32 {
            for k in 0..nz as i32 {
                let x = mid[0] * size.0 - wide * 0.5 + w * (i as f32 + 0.5);
                let z = mid[2] * size.2 - deep * 0.5 + d * (k as f32 + 0.5);
                let p = t.p + V(c * x + s * z, mid[1] * size.1, c * z - s * x);
                b.solids_for_light.push(bake::Solid::new(p - half, p + half, fittings::Paint(skin::PLATE, 0x4a463f, 1.)));
            }
        }
    }
    !parts.is_empty()
}

/// The same for trolleys and steps, which are solid to people and bullets.
pub fn draws(b: &mut Builder, l: &Level, s: &Block) -> bool {
    s.kind == Kind::Prop
        && l.things.iter().any(|t| t.item.solid() && (t.bounds().p - s.p).len() < 0.01 && shade(b, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_falls_through_a_wheelchair() {
        let there = clutter::Thing { item: Wheelchair, p: O, turn: 0.6, fit: clutter::Fit::Free };
        let mut b = Builder::default();
        assert!(shade(&mut b, &there));
        let whole = there.bounds();
        let volume = |h: V| h.0 * h.1 * h.2;
        let mut filled = 0.;
        for block in &b.solids_for_light {
            let (mid, half) = ((block.low + block.high) * 0.5, (block.high - block.low) * 0.5);
            let off = mid - whole.p;
            assert!(off.0.abs() < whole.h.0 && off.1.abs() < whole.h.1 && off.2.abs() < whole.h.2);
            filled += volume(half);
        }
        assert!(filled < volume(whole.h) * 0.2, "{filled}");
        // A crate stays a crate.
        assert!(!shade(&mut b, &clutter::Thing { item: Crate, ..there }));
    }
}

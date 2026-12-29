//! The Glitch marker in the world: a ring where the feet will be, chevrons on
//! a ledge that can be climbed, and a plumb line when the jump ends in midair.
use super::*;

/// Chevrons on a ledge at the same time.
const CHEVRONS: usize = 4;
/// Distance between two of them.
const PITCH: f32 = 0.24;

pub(super) fn draw(batch: &mut Batch, g: &Game, r: &Reach, tint: u32) {
    let p = r.p + Y * 0.025;
    // The ring closes in on the spot again and again, which draws the eye.
    let beat = (g.clock * 1.6).fract();
    district::ring(batch, p, X, Z * -1., 0.34, 0.035, tint, 40);
    district::ring(batch, p, X, Z * -1., 0.34 + 0.3 * (1. - beat), 0.012, tint, 40);
    for i in 0..4 {
        let t = i as f32 * std::f32::consts::FRAC_PI_2 + g.clock * 1.4;
        let d = V(t.cos(), 0., t.sin());
        tube(batch, p + d * 0.38, p + d * 0.51, 0.022, 0.012, tint, 6);
    }
    if let Some((lip, face)) = r.ledge {
        climb(batch, g, lip, face, tint);
    } else if !r.ground {
        plumb(batch, g, r.p, tint);
    }
}

/// Arrows gliding up the wall and over its edge.
fn climb(batch: &mut Batch, g: &Game, lip: V, face: V, tint: u32) {
    let side = V(face.2.abs(), 0., face.0.abs());
    // Far away they'd be too small to read, so they grow with distance.
    let size = ((lip - g.eye()).len() * 0.1).clamp(0.8, 1.7);
    let glide = (g.clock * 1.7).fract();
    for i in 0..CHEVRONS {
        // 0 at the bottom of the run, 1 at the edge.
        let t = (i as f32 + glide) / CHEVRONS as f32;
        // Swell in from nothing and vanish over the edge.
        let swell = (t * 3.).min((1. - t) * 5.).clamp(0., 1.);
        let tip = lip + face * 0.05 + Y * ((t - 1.) * CHEVRONS as f32 * PITCH * size + 0.12);
        let (wing, drop, thick) = (0.21 * size, 0.15 * size, 0.07 * size * swell);
        if swell < 0.05 {
            continue;
        }
        batch.color(tint, 1.);
        batch.normal(face.0, 0., face.2);
        for s in [-1., 1.] {
            // One leaning bar per side. Both windings, so that it shows from
            // any angle.
            let foot = tip + side * (s * wing) - Y * drop;
            for q in [tip, tip - Y * thick, foot - Y * thick, foot] {
                batch.vertex(q);
            }
            for q in [foot, foot - Y * thick, tip - Y * thick, tip] {
                batch.vertex(q);
            }
        }
    }
    // The edge itself lights up where the hands would go.
    let a = lip + face * 0.03;
    tube(batch, a - side * (0.42 * size), a + side * (0.42 * size), 0.016, 0.016, tint, 6);
}

/// Two arrows sinking onto the head of whoever can be hit from above.
pub(super) fn prey(batch: &mut Batch, g: &Game, feet: V) {
    let side = g.right();
    batch.color(RED, 1.);
    batch.normal(0., 0., 1.);
    for i in 0..2 {
        let t = (g.clock * 1.4 + i as f32 * 0.5).fract();
        let tip = feet + Y * (2.35 - 0.4 * t);
        let thick = 0.055 * (t * 4.).min((1. - t) * 4.).clamp(0., 1.);
        for s in [-1., 1.] {
            let wing = tip + side * (s * 0.17) + Y * 0.12;
            for q in [tip, tip + Y * thick, wing + Y * thick, wing] {
                batch.vertex(q);
            }
            for q in [wing, wing + Y * thick, tip + Y * thick, tip] {
                batch.vertex(q);
            }
        }
    }
}

/// Dashes running down to whatever lies below a midair target.
fn plumb(batch: &mut Batch, g: &Game, p: V, tint: u32) {
    let me = bounds(p, HUMAN);
    // Straight below the feet, ignoring anything the body would miss.
    let floor = g
        .w
        .iter()
        .filter(|b| {
            (b.p.0 - me.p.0).abs() < b.h.0 + me.h.0
                && (b.p.2 - me.p.2).abs() < b.h.2 + me.h.2
                && b.top() <= p.1 + 0.01
        })
        .map(|b| b.top())
        .fold(p.1 - 30., f32::max);
    let drop = p.1 - floor;
    let dashes = (drop / 0.5).ceil().min(24.) as usize;
    let glide = (g.clock * 2.).fract() * 0.5;
    for i in 0..dashes {
        let y = i as f32 * 0.5 + glide;
        if y + 0.22 < drop {
            tube(batch, p - Y * y, p - Y * (y + 0.22), 0.014, 0.014, tint, 6);
        }
    }
    // Deep drops have no landing worth showing.
    if drop < 29. {
        let q = V(p.0, floor + 0.03, p.2);
        district::ring(batch, q, X, Z * -1., 0.22, 0.02, tint, 28);
    }
}

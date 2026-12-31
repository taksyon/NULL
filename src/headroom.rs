//! Keeps the eyes out of the ceiling.
//!
//! A body is a box, and its eyes are close below the lid of it: 14 cm for somebody who stands,
//! 6 cm for somebody who crouches. The picture begins up to 11 cm in front of the eye, measured
//! to its corners. So whoever jumps in a duct, or folds up while already running under a pipe,
//! would look into the metal for a moment. The head gives way instead, as a head does.
//!
//! That only helps against what is solid. Where a ceiling hangs lower than its solid, the solid is
//! wrong. blindspots.rs searches the whole mission for such places.
use super::*;

/// Metres that stay free between the eyes and whatever is above them.
const CLEAR: f32 = 0.125;
/// The same beside them, for somebody who leans. Panels, frames and pipes hang in front of the solid
/// wall, up to a hand's width.
const SIDE: f32 = 0.34;
/// As far from the middle of the body as something can be and still be above it.
const REACH: f32 = 0.31;

/// Metres above the feet below which something is in the way of the chest. Above that it only
/// concerns the head.
const BROW: f32 = 1.38;
/// Whatever ends below this can be climbed.
const LEDGE: f32 = 1.9;
/// Metres ahead at which the head goes down.
const AHEAD: f32 = 0.22;

/// Half the width of a head.
const HEAD: f32 = 0.14;

/// How far somebody can lean from `eye` along `d`, from 0 to 1, which is half a metre. The whole head
/// has to go there, not only its middle, or it ends up in a door post.
pub fn beside(w: &[Block], eye: V, d: V) -> f32 {
    let far = w
        .iter()
        .filter(|b| (b.p - eye).abs().1 < b.h.1 + HEAD && (b.p - eye).flat().len() < b.h.flat().len() + 2.)
        // More room below the eyes than above, or nobody could lean over a duct below a ceiling.
        .map(|b| Block { p: b.p + Y * 0.04, h: b.h + V(HEAD, 0.09, HEAD), ..*b }.ray(eye, d))
        .fold(999., f32::min);
    ((far + HEAD - SIDE) / 0.5).clamp(0., 1.)
}

/// Is there nothing in the way `along` but something at the height of the head? It takes no key
/// to get past that: under the vault of the station one stands in the middle and stoops at its sides.
/// A bar is there to keep people out, so that one does take a key, and what is low enough to climb
/// is for climbing.
pub fn stoop(w: &[Block], feet: V, along: V) -> bool {
    if along.len() < 0.5 {
        return false;
    }
    let there = bounds(feet + along * AHEAD, HUMAN);
    let mut met = near(w, feet, HUMAN, 0.5).into_iter().filter(|b| b.overlaps(there)).peekable();
    met.peek().is_some() && met.all(|b| b.kind != Kind::Rail && b.p.1 - b.h.1 > feet.1 + BROW && b.top() > feet.1 + LEDGE)
}

/// How far the eyes have to come down from `eye`, with the feet at `feet`.
///
/// Full below a solid and nothing at the side of the body, with an even way in between, so that the
/// view sinks while one walks under an edge and does not jump.
pub fn duck(local: &[Block], feet: V, eye: V) -> f32 {
    local
        .iter()
        .map(|b| {
            let low = b.p.1 - b.h.1;
            let beside = V((eye.0 - b.p.0).abs() - b.h.0, 0., (eye.2 - b.p.2).abs() - b.h.2);
            let far = V(beside.0.max(0.), 0., beside.2.max(0.)).len();
            if low < feet.1 + 1. || far >= REACH {
                return 0.;
            }
            let much = 1. - ((far - CLEAR) / (REACH - CLEAR)).max(0.);
            (eye.1 - (low - CLEAR)).max(0.) * much
        })
        .fold(0., f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Somebody walks north for a second, below or beside a solid.
    fn walked(solid: Block) -> Game {
        let mut g = crate::tests::arena();
        g.guards.truncate(1);
        g.b = body(V(0., 0., 30.));
        g.b.ground = true;
        (g.yaw, g.pitch) = (0., 0.);
        g.w.push(solid);
        let mut keys = [0u8; 512];
        keys[26] = 1;
        for _ in 0..120 {
            g.tick(1. / 120., &keys);
            let eye = g.eye();
            let lid = solid.p.1 - solid.h.1;
            let under = (eye.2 - solid.p.2).abs() < solid.h.2;
            assert!(!under || eye.1 < lid - 0.11 || lid < 1., "eyes at {eye:?} in something that begins at {lid}");
        }
        g
    }

    #[test]
    fn the_head_goes_down_below_a_beam_and_comes_up_behind_it() {
        // 1.4 m above the floor, and half a metre deep.
        let g = walked(Block::new(V(0., 1.95, 28.), V(3., 0.55, 0.25)));
        assert!(g.b.p.2 < 27.2 && !g.crouch, "stands at {:?}, crouch {}", g.b.p, g.crouch);
    }
    #[test]
    fn nobody_crawls_below_a_table_without_being_asked() {
        let g = walked(Block::new(V(0., 1.4, 28.), V(3., 0.25, 0.5)));
        assert!(g.b.p.2 > 28.75 && !g.crouch, "{:?}", g.b.p);
    }
    #[test]
    fn eyes_sink_evenly_towards_an_edge() {
        let lid = [Block::new(V(0., 3., 0.), V(1., 1.4, 1.))];
        let at = |x: f32| duck(&lid, O, V(x, 1.62, 0.));
        assert_eq!(at(1.4), 0.);
        assert!((at(0.9) - (1.62 - 1.6 + CLEAR)).abs() < 1e-4);
        for i in 0..100 {
            let x = 1. + i as f32 * 0.005;
            assert!(at(x) >= at(x + 0.005) && at(x) - at(x + 0.005) < 0.006);
        }
    }
}

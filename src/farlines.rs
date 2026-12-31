//! Keeps cables and railings in one piece from afar in low quality, where nothing averages the pictures.
//!
//! A cable is two centimetres thick. Forty metres away that is a third of a pixel, so the card
//! paints it in one pixel and leaves it out in the next two, and the dashes wander with every
//! step. FULL quality averages a dozen pictures and gets a calm grey line out of that. LOW has
//! no such thing. So every thin rod of the scenery gets a second, thicker shape here, with
//! four sides and no ends. It lives in chunks of its own, which only LOW draws, only from far
//! away and only faintly: wider and paler, which is what the eye makes of a thin line anyway.
//! The shader, the lamps and the fog are those of the rod itself.
use super::*;

/// Rods up to this radius get one, in metres. Thicker ones fill their pixels far enough.
const THIN: f32 = 0.03;
/// Shorter ones are bolts and hooks, which nobody misses from afar.
const LONG: f32 = 0.5;
/// Edge length of their chunks, in metres: three times that of the scenery.
const BLOCK: f32 = 21.;
/// So far away the thick shapes are still drawn.
pub(super) const REACH: f32 = 160.;

/// The radius of the thick shape. At forty metres three centimetres are a pixel and a half.
fn radius(r: f32) -> f32 {
    (r * 2.5).clamp(0.028, 0.05)
}

/// How much of the thick shapes of a chunk shows when its nearest corner is so far away:
/// nothing where the rod itself is wide enough, then more and more, but never all of it,
/// because it is wider than the rod.
pub(super) fn opacity(far: f32) -> f32 {
    ((far - 12.) / 10.).clamp(0., 1.) * 0.55
}

/// The thick shape for a rod from `from` to `to` that has just been built.
pub(super) fn add(b: &mut fittings::Builder, from: V, to: V, r: f32, skin: f32, tint: u32) {
    // What is only drawn from nearby never gets thinner than a pixel, and light is no rod.
    if b.fine || b.tiny || r > THIN || skin >= fittings::skin::GLOW || (to - from).len() < LONG {
        return;
    }
    let (mid, wide) = ((from + to) * 0.5, radius(r));
    let half = (to - from).abs() * 0.5 + V(wide, wide, wide);
    let shade = fittings::shelter(mid);
    b.far = true;
    // Nine chunks of the scenery share one here: every chunk is a call with lamps of its own,
    // and three hundred more of them cost a third of a millisecond in the street.
    let wide_cell = |x: f32| (x / BLOCK).floor() * BLOCK + 1.;
    let cell = b.cell(V(wide_cell(mid.0), mid.1, wide_cell(mid.2)), mid - half, mid + half);
    cell.batch.tex(skin, shade, 0.);
    carpenter::bar(&mut cell.batch, (from, to), (wide, wide), fittings::Paint(skin, tint, 1.), 4, false);
    b.far = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thick_shape_never_covers_a_rod_that_fills_its_pixels() {
        // A picture 1600 pixels high with the usual lens shows about 1400 pixels for a metre
        // at one metre. At 14 m the thinnest cable is two pixels wide.
        assert_eq!(opacity(5.), 0.);
        assert_eq!(opacity(12.), 0.);
        assert!(0.01 * 2. * 1400. / 12. >= 2.);
        // Far away it is wider than the rod and so never as dark.
        assert!(opacity(300.) <= 0.55 && opacity(40.) > 0.4);
        // And it is a pixel wide where it is needed most, as far away as the end of the street.
        assert!(radius(0.01) * 2. * 1400. / 70. >= 1.);
        assert!(radius(0.03) <= 0.05 + 1e-6);
    }

    #[test]
    fn only_thin_rods_of_the_far_scenery_get_a_thick_shape() {
        let mut b = fittings::Builder::new(&[]);
        b.rod(V(0., 3., 0.), V(4., 3., 0.), 0.01, 9., 0x202020);
        let far = |b: &fittings::Builder| b.cells.keys().filter(|k| k.1 >= fittings::FAR - 1).count();
        assert_eq!(far(&b), 1);
        b.rod(V(0., 3., 39.), V(4., 3., 39.), 0.08, 9., 0x202020);
        b.rod(V(0., 3., 78.), V(0.1, 3., 78.), 0.01, 9., 0x202020);
        b.fine = true;
        b.rod(V(0., 3., 117.), V(4., 3., 117.), 0.01, 9., 0x202020);
        assert_eq!(far(&b), 1, "a thick pipe, a hook and a wire that is only seen from nearby");
    }
}

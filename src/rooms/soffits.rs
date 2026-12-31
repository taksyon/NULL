//! Ceilings that hang lower than the slab above them: vaults, tunnels, tiles, slats and beams.
//!
//! What one sees below a ceiling used to be a mere picture. Whoever jumped on a girder of the
//! station had their eyes above the vault, in the hollow between the masonry and the street. So
//! everything wide that is drawn below a slab has a solid here, with the same numbers. Vaults are
//! made of steps, none of which hangs more than a hand's width lower than the curve.
//!
//! Nothing of this is drawn, because the files called look_* do that. fittings.rs leaves out
//! every solid from number `Level::soffits` on. blindspots.rs finds what is missing here.
use super::*;

/// The vaults of the station: where they begin, how much higher their middle is, and how far down the
/// girders between them reach.
pub const SPRING: f32 = -1.46;
pub const RISE: f32 = 0.42;
pub const GIRDER: f32 = SPRING - 0.12;
/// The same for the round tunnels.
pub const BOW: (f32, f32) = (UNDER + 1.12, 2.28);
/// The tiles below the ceiling of the offices.
pub const TILES: f32 = 9.42;

/// The third floor: its ceiling, and how far the beams of concrete hang down that carry the garden.
pub const TOP: f32 = FLOOR[4] - 0.4;
pub const DEEP: f32 = 0.26;
/// Distance between two beams, and where the first one is.
pub const APART: f32 = 1.2;
pub const FIRST: f32 = -17.3;
/// Pipes with wires in them, screwed below the beams of the third floor: from where to where,
/// along which line, and how many lie side by side. overhead.rs draws them from these numbers.
pub const CONDUITS: [((f32, f32), f32, usize); 2] = [((-17.8, 17.8), -37.35, 5), ((-17.8, 13.8), -58.72, 3)];
/// How far the thickest of them reaches below a beam, and how much room each takes sideways.
pub const CONDUIT: (f32, f32) = (0.06, 0.055);
/// Lamps and grilles in the tiles of the offices stand out this far below them.
const TROFFER: f32 = 0.17;

/// The plate on top of a lamp of the offices (`grille` in fixtures.rs): half its length and
/// width with a hand's breadth added, and how far above the tubes it lies.
const GRILLE: (f32, f32, f32) = (0.74 + 0.12, 0.155 + 0.12, 0.056);
/// Shorter beams across, which keep the long ones from bending.
pub const ACROSS: [f32; 5] = [-38., -42., -49.8, -53.4, -66.6];

/// Is there a floor above this point that rests on beams?
fn carried(l: &Level, x: f32, z: f32) -> bool {
    l.w.iter().any(|s| (s.p.1 - s.h.1 - TOP).abs() < 0.02 && s.h.1 < 0.3 && (x - s.p.0).abs() < s.h.0 && (z - s.p.2).abs() < s.h.2)
}
/// Every beam of the storey, by the two ends of its upper side. They stop where the stairs, the
/// lift and the hole in the middle are.
pub fn beams(l: &Level) -> Vec<(V, V)> {
    const STEP: f32 = 0.1;
    let mut out = Vec::new();
    let mut row = |from: V, way: V, long: f32| {
        let side = V(way.2, 0., way.0) * 0.1;
        let mut start = None;
        for i in 0..=(long / STEP) as i32 + 1 {
            let p = from + way * (i as f32 * STEP);
            let good = i as f32 * STEP <= long && [-1., 1.].iter().all(|s| carried(l, p.0 + side.0 * s, p.2 + side.2 * s));
            match (good, start) {
                (true, None) => start = Some(p),
                (false, Some(a)) => {
                    let z = p - way * STEP;
                    if (z - a).len() > 0.5 {
                        out.push((a, z));
                    }
                    start = None;
                }
                _ => {}
            }
        }
    };
    for i in 0..30 {
        row(V(FIRST + APART * i as f32, TOP, -69.85), Z, 35.7);
    }
    for z in ACROSS {
        row(V(-17.85, TOP, z), X, 35.7);
    }
    out
}

/// A vault in steps, from the corner `p`: `along` is its length, `span` leads from one side to the other.
/// `top` is the slab above it. The same curve as `barrel` in ironwork.rs.
fn vault(l: &mut Level, p: V, along: V, span: V, rise: f32, n: usize, top: f32) {
    let wide = span.len();
    let r = (wide * wide * 0.25 + rise * rise) / (2. * rise);
    let half = (wide * 0.5).atan2(r - rise);
    let at = |k: usize| {
        let t = half * (2. * k as f32 / n as f32 - 1.);
        p + span * (0.5 + t.sin() * r / wide) + Y * (rise - r + t.cos() * r)
    };
    for k in 0..n {
        let (a, b) = (at(k), at(k + 1));
        let low = a.1.min(b.1);
        l.solid(Kind::Fitting, V(a.0, low, a.2), V(b.0 + along.0, top, b.2 + along.2));
    }
}

/// Called last, when everything else stands.
pub fn build(l: &mut Level) {
    use plans::under::{BORE, COLUMN, COLUMNS, TUNNEL};
    // The shafts of airways.rs go through all of them.
    let shafts: Vec<Rect> = airways::RISERS.iter().map(|r| r.hole()).collect();
    let lid = |l: &mut Level, area: Rect, low: f32, top: f32| {
        for [x0, x1, z0, z1] in cut(area, &shafts) {
            l.solid(Kind::Fitting, V(x0, low, z0), V(x1, top, z1));
        }
    };
    // The station.
    let (west, east, north, south) = (-37.8, -19.2, -29.8, 0.3);
    let mut lines = vec![north];
    lines.extend(COLUMNS);
    lines.push(south);
    for w in lines.windows(2) {
        vault(l, V(west, SPRING, w[0]), X * (east - west), Z * (w[1] - w[0]), RISE, 10, -1.);
    }
    for z in COLUMNS {
        lid(l, [west, east, z - 0.2, z + 0.2], GIRDER, -1.);
        lid(l, [COLUMN - 0.6, COLUMN + 0.6, z - 0.6, z + 0.6], UNDER + 4.11, -1.);
    }
    let (spring, rise) = BOW;
    for (z0, z1) in [(TUNNEL.0, north), (south, TUNNEL.1)] {
        vault(l, V(BORE.0, spring, z0), Z * (z1 - z0), X * (BORE.1 - BORE.0), rise, 14, -2.4);
    }
    // The tarpaulin over the bed of the camp (`tarpaulin` in look_camp.rs) sags to head height
    // over the outer half of the pallets. Cloth gives way, a picture of cloth does not, so
    // whoever climbs on the bed stays bent under it.
    lid(l, [-36.8, -35.3, -11.3, -7.1], UNDER + 1.86, UNDER + 1.96);
    // Long pipes below the ceiling of the generator hall, on hangers.
    lid(l, [-17.7, 11.7, -52.45, -51.68], -0.95, -0.1);
    lid(l, [-17.7, 11.7, -44.84, -43.78], -1.02, -0.1);
    // Pipes along its north wall, and the one that crosses the duct on its way to the turbine.
    lid(l, [-13.4, 11.6, -55.8, -55.25], -2.8, -1.6);
    lid(l, [-10.5, -10.22, -55.25, -49.27], -1.9, -1.62);
    // Those of the pumps beside the basin.
    lid(l, [6.6, 11.26, -45.2, -44.96], -2.8, -2.54);
    // The thick ones in the corridor and in front of the goods lift.
    lid(l, [-27.75, -27.24, -43.65, -30.], -3.3, -2.53);
    lid(l, [-27.24, -19.3, -43.7, -43.22], -2.97, -2.53);
    lid(l, [-24.57, -24.15, -39.7, -30.1], -2.84, -2.6);
    lid(l, [-17.6, -17.24, -61.9, -56.2], -1.78, -1.1);
    lid(l, [12.15, 12.68, -69.85, -52.15], -2.05, -1.36);

    // Loose tiles in the offices. Where one is gone the hole is as deep as an arm, not as a body.
    for r in [[-17.85, 17.85, -45.88, -34.18], [9.12, 17.85, -57.85, -46.12], [-17.85, -9.12, -57.85, -46.12]] {
        lid(l, r, TILES - 0.01, FLOOR[2] - 0.4);
        // Whoever jumps on a cable tray would get the eyes into a lamp between the tiles otherwise.
        lid(l, r, TILES - TROFFER, TILES - 0.01);
    }
    // The lamps of the offices hang three metres above the floor, and the cloth walls between the
    // desks are high enough to stand on with the eyes in a housing. The plate that closes each
    // housing at the top is solid, and a little wider than drawn, so a head stays below it or
    // beside it. The tubes hang below the plate and shine as before.
    let plates: Vec<(V, V)> = l
        .lamps
        .iter()
        .chain(&l.dead)
        .filter(|lamp| lamp.circuit == Circuit::Offices && lamp.form == level::Form::Tube && lamp.p.1 < TILES - 1.)
        .map(|lamp| {
            let along = lamp.max.0 - lamp.min.0 > lamp.max.2 - lamp.min.2;
            let half = if along { V(GRILLE.0, 0., GRILLE.1) } else { V(GRILLE.1, 0., GRILLE.0) };
            (lamp.p + Y * GRILLE.2 - half, lamp.p + Y * (GRILLE.2 + 0.03) + half)
        })
        .collect();
    for (low, high) in plates {
        l.solid(Kind::Fitting, low, high);
    }
    // Beams on the third floor, and stronger ones around the hole in the middle of the tower.
    for (a, z) in beams(l) {
        let half = V(0.1, 0., 0.1);
        l.solid(Kind::Fitting, a - half - Y * DEEP, z + half);
    }
    for s in [-6.12, 6.12] {
        lid(l, [s - 0.12, s + 0.12, -58., -46.], TOP - 0.31, TOP);
    }
    for z in [-45.88, -58.12] {
        lid(l, [-6.24, 6.24, z - 0.12, z + 0.12], TOP - 0.31, TOP);
    }
    // The pipes below those beams can be reached from the trays, so a jump ends below them too.
    for ((from, to), z, n) in CONDUITS {
        let half = CONDUIT.1 * n as f32 * 0.5 + 0.03;
        lid(l, [from, to, z - half, z + half], TOP - DEEP - CONDUIT.0, TOP - DEEP);
    }
    // The trunk of cables above the wall of plugs in the network room (serverware.rs): its underside
    // is 70 cm above the cabinets, and nobody crouches on those with the head in the cables.
    lid(l, [-14.6, -10.85, -47.3, -46.25], 18.0, TOP);
    // The shelves and the hood above the counter of the kitchen: nobody crouches on the counter with
    // the head in the plates. Numbers as in kitchen_wall of look_penthouse.rs.
    let (low, high) = plans::penthouse::COUNTER;
    let (mid, floor) = ((low.2 + high.2) * 0.5, low.1);
    l.solid(Kind::Fitting, V(high.0 - 0.3, floor + 1.57, low.2 + 0.06), V(high.0, floor + 2.02, high.2 - 0.06));
    l.solid(Kind::Fitting, V(high.0 - 0.52, floor + 1.75, mid - 0.46), V(high.0, floor + 2., mid + 0.46));
    // Slats below the ceilings of the garden and the bar, coffers in the boardroom.
    let top = FLOOR[5] - 0.4;
    lid(l, [-17.85, 17.85, -45.9, -34.15], top - 0.14, top);
    lid(l, [9.1, 17.85, -57.9, -46.1], top - 0.09, top);
    // And slats in the penthouse.
    let roof = 29.6;
    for r in [[-10.85, 10.85, -58., -46.1], [-10.85, -2.1, -46.1, -42.15], [2.1, 10.85, -46.1, -42.15], [-2.9, 4.85, -63.85, -58.2]] {
        lid(l, r, roof - 0.12, roof);
    }
    let [w, e, n, s] = [-17.85, -9.1, -57.9, -46.1];
    for i in 0..5 {
        let x = w + (e - w) * i as f32 / 4.;
        lid(l, [(x - 0.1).max(w), (x + 0.1).min(e), n, s], top - 0.26, top);
    }
    for i in 0..6 {
        let z = n + (s - n) * i as f32 / 5.;
        lid(l, [w, e, (z - 0.1).max(n), (z + 0.1).min(s)], top - 0.24, top);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_crawls_over_a_girder_still_fits_below_every_ceiling() {
        // The ducts, girders and trays are ways through each storey. No lid may close one.
        let l = level();
        let lids = &l.w[l.soffits..];
        assert!(lids.len() > 100);
        for way in l.w[..l.soffits].iter().filter(|b| footing::overhead(b)) {
            // Nobody needs the last half metre in front of a wall.
            let along = if way.h.0 > way.h.2 { X } else { Z };
            let way = &Block { h: way.h - along * 0.6, ..*way };
            for lid in lids {
                let over = (way.p - lid.p).abs();
                let meet = over.0 < way.h.0 + lid.h.0 && over.2 < way.h.2 + lid.h.2;
                let room = lid.p.1 - lid.h.1 - way.top();
                assert!(!meet || room < -0.5 || room > 2. * LOW.1 + 0.01, "{room} between {way:?} and {lid:?}");
            }
        }
    }
}

//! What the streets are paved with: asphalt of three ages, gutters, slabs, iron lids, worn
//! paint, cracks, and where the rain stays standing.
//!
//! The ground of the level is one flat slab, and it stays that. Everything here only
//! changes what it looks like, in three steps from large to small:
//!
//! - `covers` cuts the slab into strips and patches, each with its own photograph. Real
//!   streets are dug up and closed again every few years, and never with the same asphalt.
//! - `lids` lays manhole covers and grates on top, cut out along their edges.
//! - `Survey` goes over the ground in steps of four centimetres, once while the game
//!   starts, and writes down how high it is, where there is paint, how far the next crack
//!   is and how dirty it has become; and more coarsely how much of the rain gets there and
//!   where tyres run. The water then finds the low places by itself: ruts, gutters, sunken
//!   lids. road.frag turns all that into wet asphalt.
//!
//! The photographs come from tools/pack_street.py. Without them simple patterns take their
//! place, made while the game starts.
use super::*;
use geometry::Batch;
use std::sync::OnceLock;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glTexImage3D(k: u32, l: i32, f: i32, w: i32, h: i32, d: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glCompressedTexImage3D(k: u32, l: i32, f: u32, w: i32, h: i32, d: i32, b: i32, size: i32, data: *const u8);
    fn glGenerateMipmap(kind: u32);
}
const ARRAY: u32 = 0x8c1a;
/// Texture units of the photographs (colours, finishes) and of the two surveys, and their
/// names.
const UNIT: u32 = slots::PAVING.unit;
const NAMES: u32 = slots::PAVING.name;

/// Photographs that repeat, in the order of tools/pack_street.py.
#[derive(Clone, Copy, PartialEq)]
enum Stuff {
    /// Asphalt with twenty winters behind it: grey, the stones laid bare.
    Old,
    /// The same with a net of cracks.
    Cracked,
    /// Black and fine: closed last year.
    Fresh,
    Bricks,
    Slabs,
    Concrete,
}
/// Things that lie in the ground, in the order of the sheets in tools/pack_street.py.
#[derive(Clone, Copy)]
enum Lid {
    Iron,
    Cobbled,
    Setts,
    Square,
    Grate,
    Drain,
    Plates,
    Broken,
    // What nobody picked up, soaked and trodden flat.
    News,
    Carton,
    Piece,
    Leaves,
}

/// A rectangle of one kind of ground. Later ones lie on top of earlier ones.
struct Cover {
    x: (f32, f32),
    z: (f32, f32),
    stuff: Stuff,
    /// Which way the photograph is turned, in degrees.
    turn: f32,
    tint: u32,
    /// Was it cut open and closed again? Then its edge is sealed with tar.
    sealed: bool,
    /// Yellow paint instead of white.
    yellow: bool,
}

fn cover(stuff: Stuff, x: (f32, f32), z: (f32, f32), tint: u32) -> Cover {
    Cover { x, z, stuff, turn: 0., tint, sealed: false, yellow: false }
}

/// Where the approach street has its gutters and curbs: from the middle outwards.
const GUTTER: (f32, f32) = (3.62, 4.02);
const CURB: f32 = 4.18;

fn covers() -> &'static [Cover] {
    static ALL: OnceLock<Vec<Cover>> = OnceLock::new();
    ALL.get_or_init(|| {
        use Stuff::*;
        let mut all = vec![
            // Under every roof, and wherever nothing better is known.
            cover(Concrete, (-60., 120.), (-120., 60.), 0x8a8a88),
            // The approach with the lanes that lead into it.
            cover(Old, (-5.6, 6.6), (-21.4, 24.), 0xffffff),
            cover(Concrete, (6.6, 21.), (7.8, 11.2), 0x9a9a96),
            cover(Cracked, (6.6, 21.), (-4.2, -1.3), 0xffffff),
            cover(Cracked, (5.6, 21.), (-12.8, -10.4), 0xe8e8e8),
            cover(Cracked, (-21., -5.6), (-4.3, -1.2), 0xf0f0f0),
            cover(Cracked, (-21., -5.6), (-24., -9.8), 0xe0e0e0),
            // The alley in the west and the market in the east go all the way round the tower.
            cover(Cracked, (-30., -21.), (-72., 24.), 0xffffff),
            cover(Cracked, (-21., -18.), (-72., -34.), 0xffffff),
            Cover { turn: 45., ..cover(Bricks, (21., 31.), (-19., 24.), 0xd8d0cc) },
            cover(Old, (21., 31.), (-34., -19.), 0xffffff),
            cover(Old, (18., 31.), (-72., -34.), 0xf0f0f0),
            // What the tower paid for: dark granite up to its doors.
            Cover { turn: 90., ..cover(Slabs, (-21., 21.), (-34., -21.), 0xffffff) },
        ];
        let mut patch = |stuff, x, z, tint| all.push(Cover { sealed: true, ..cover(stuff, x, z, tint) });
        // The approach, dug up for the main, for the cable, and for reasons nobody remembers.
        patch(Fresh, (-2.05, -1.35), (-10.8, 17.4), 0xffffff);
        patch(Cracked, (0.45, 3.4), (9.2, 14.1), 0xffffff);
        patch(Fresh, (-3.6, 3.6), (4.15, 4.85), 0xe0e0e0);
        patch(Fresh, (1.7, 2.9), (0.6, 2.5), 0xffffff);
        patch(Cracked, (-3.5, -2.2), (8.4, 11.6), 0xffffff);
        patch(Fresh, (0.2, 1.25), (-7.4, -4.8), 0xf0f0f0);
        patch(Fresh, (-0.9, 0.35), (12.3, 13.2), 0xffffff);
        // The alley.
        patch(Fresh, (-27.4, -26.7), (-70., -1.), 0xffffff);
        patch(Old, (-25.6, -22.2), (13.6, 18.2), 0xffffff);
        patch(Fresh, (-24.8, -23.4), (2.4, 5.2), 0xffffff);
        patch(Old, (-26.4, -22.8), (-16., -9.6), 0xf0f0f0);
        patch(Fresh, (-29.8, -21.2), (-23.1, -22.3), 0xe8e8e8);
        patch(Fresh, (-25.6, -23.2), (-48.4, -44.9), 0xffffff);
        // The way round on the east side.
        patch(Cracked, (24.6, 28.4), (-30.8, -25.2), 0xffffff);
        patch(Fresh, (22.4, 23.1), (-71., -19.), 0xf0f0f0);
        patch(Fresh, (24.2, 27.6), (-58.4, -55.8), 0xffffff);
        patch(Cracked, (24.4, 30.4), (-47.6, -40.2), 0xffffff);
        // Where bricks sank somebody filled up with asphalt.
        patch(Fresh, (24.6, 26.3), (6.7, 8.3), 0xffffff);
        patch(Fresh, (22.2, 23.4), (-7.6, -5.1), 0xffffff);
        let strip = |x, z, tint| cover(Concrete, x, z, tint);
        for s in [-1., 1.] {
            let side = |a: f32, b: f32| if s < 0. { (-b, -a) } else { (a, b) };
            let wall = if s < 0. { 5.6 } else { 6.6 };
            // Yellow lines run along the gutter, everything else on the road is white.
            all.push(Cover { yellow: true, ..cover(Old, side(3.2, GUTTER.0), (-10.8, 24.), 0xffffff) });
            all.push(Cover { turn: 90. * s, ..cover(Bricks, side(CURB, wall), (-11., 24.), 0xe6dcd8) });
            all.push(strip(side(GUTTER.0, GUTTER.1), (-11., 24.), 0xb8b8b4));
            all.push(strip(side(GUTTER.1, CURB), (-11., 24.), 0xe8e8e2));
        }
        // Lanes run across the pavement without a curb.
        for (x, z) in [((GUTTER.1, 6.6), (7.8, 11.2)), ((GUTTER.1, 6.6), (-4.2, -1.3)), ((-5.6, -GUTTER.1), (-4.3, -1.2))] {
            all.push(cover(Cracked, x, z, 0xffffff));
        }
        // Drains: one in the middle of the market, one along each long alley.
        all.push(strip((25.86, 26.14), (-19., 24.), 0xa8a8a4));
        all.push(strip((-21.5, -21.1), (-34., 24.), 0xa8a8a4));
        all.push(strip((-29.9, -29.5), (-72., 0.), 0xa8a8a4));
        all.push(strip((30.4, 30.8), (-72., -19.), 0xa8a8a4));
        all.push(strip((13., 13.24), (7.8, 11.2), 0x707070));
        // The slits that drain the forecourt.
        for z in [-23.4, -28.4] {
            all.push(cover(Fresh, (-21., 21.), (z, z + 0.09), 0x505050));
        }
        all
    })
}

/// Iron and concrete that lies in the ground: what, where, how wide and long, how turned.
#[rustfmt::skip]
const LIDS: &[(Lid, f32, f32, f32, f32, f32)] = {
    use Lid::*;
    &[
        (Iron, 0.62, 14.75, 0.86, 0.86, 20.), (Cobbled, -0.85, 9.3, 0.82, 0.82, 75.), (Iron, 1.1, -5.9, 0.86, 0.86, 130.),
        (Setts, -2.75, -0.55, 1.05, 1.05, 10.), (Square, 2.45, 16.9, 0.94, 0.94, 2.), (Plates, 5.35, 7.05, 0.62, 1.25, 90.),
        (Plates, -5.3, 5.2, 0.62, 1.25, 0.), (Square, -4.8, -7.3, 0.7, 0.7, 0.), (Cobbled, 0.2, -13.6, 0.82, 0.82, 200.),
        (Broken, -0.7, 5.75, 1.5, 1.1, 8.), (Broken, 2.1, 7.95, 1.2, 1.5, 95.), (Broken, 0.75, 1.0, 1.0, 1.4, 170.),
        (Broken, -2.6, 13.6, 1.1, 1.6, 40.), (Broken, 1.3, -9.3, 1.7, 1.3, 260.),
        // Gutters.
        (Grate, -3.82, 14.6, 0.46, 0.78, 90.), (Grate, -3.82, 8.3, 0.46, 0.78, 90.), (Grate, -3.82, 1.7, 0.46, 0.78, 90.),
        (Grate, -3.82, -5.2, 0.46, 0.78, 90.), (Grate, 3.82, 15.9, 0.46, 0.78, 90.), (Grate, 3.82, 6.9, 0.46, 0.78, 90.),
        (Grate, 3.82, 1.2, 0.46, 0.78, 90.), (Grate, 3.82, -6.8, 0.46, 0.78, 90.),
        // Fish Lane, the market.
        (Drain, 9.6, 9.5, 0.95, 0.95, 4.), (Drain, 17.2, 9.4, 0.95, 0.95, 93.), (Iron, 24.75, 12.7, 0.86, 0.86, 50.),
        (Setts, 27.3, -5.4, 1.05, 1.05, 0.), (Iron, 24.6, -12.2, 0.86, 0.86, 160.), (Plates, 22.1, 2.3, 0.62, 1.25, 0.),
        (Drain, 26., 18.4, 0.8, 0.8, 0.), (Drain, 26., 9.6, 0.8, 0.8, 90.), (Drain, 26., 0.4, 0.8, 0.8, 0.), (Drain, 26., -8.9, 0.8, 0.8, 180.),
        (Drain, 26., -17.2, 0.8, 0.8, 0.), (Cobbled, 25.2, -22.6, 0.82, 0.82, 0.), (Iron, 26.6, -38.4, 0.86, 0.86, 15.),
        (Square, 21.2, -50.2, 0.94, 0.94, 0.), (Cobbled, 26.4, -62.8, 0.82, 0.82, 110.), (Broken, 27.6, -36.2, 1.8, 1.4, 30.),
        (Broken, 24.8, -64.8, 1.4, 1.6, 200.),
        // The alley.
        (Iron, -26.1, 16.4, 0.86, 0.86, 75.), (Square, -23.2, 8.9, 0.94, 0.94, 1.), (Cobbled, -25.3, -6.4, 0.82, 0.82, 0.),
        (Drain, -21.3, 13.2, 0.7, 0.7, 0.), (Drain, -21.3, 1.4, 0.7, 0.7, 90.), (Drain, -21.3, -14.2, 0.7, 0.7, 0.),
        (Setts, -24.4, -19.6, 1.05, 1.05, 0.), (Iron, -25.4, -38.9, 0.86, 0.86, 0.), (Plates, -28.9, -30.4, 0.62, 1.25, 0.),
        (Cobbled, -24.1, -52.6, 0.82, 0.82, 35.), (Iron, -25.8, -64.4, 0.86, 0.86, 80.), (Broken, -24.2, -1.8, 1.8, 1.5, 10.),
        (Broken, -23.4, -35.6, 1.5, 1.9, 100.), (Broken, -26., 20.6, 1.3, 1.7, 190.),
        // The forecourt.
        (Square, 3.3, -26., 0.94, 0.94, 0.), (Square, -6.6, -31.7, 0.94, 0.94, 0.), (Iron, 13.2, -25.6, 0.86, 0.86, 0.),
    ]
};

/// Everything that lies on the ground: the lids, and litter where wind and brooms leave it,
/// along walls and in gutters, and rarely in the middle of the street.
fn laid() -> &'static [(Lid, f32, f32, f32, f32, f32)] {
    static ALL: OnceLock<Vec<(Lid, f32, f32, f32, f32, f32)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = LIDS.to_vec();
        // Around the start by hand, because everybody looks there first.
        all.extend([
            (Lid::News, -2.45, 15.7, 0.62, 0.62, 32.),
            (Lid::Carton, 2.75, 13.75, 1.05, 1.05, 112.),
            (Lid::Leaves, -3.95, 12.9, 0.7, 0.9, 180.),
            (Lid::Piece, 4.75, 9.9, 0.6, 0.6, 15.),
            (Lid::Piece, -3.2, 8.7, 0.7, 0.7, 70.),
        ]);
        let l = level();
        let standing: Vec<&Block> = l.w.iter().filter(|s| s.p.1 - s.h.1 < 0.25 && s.p.1 + s.h.1 > 0.35 && s.kind != Kind::Ground).collect();
        let free = |x: f32, z: f32, wide: f32| !standing.iter().any(|s| (s.p.0 - x).abs() < s.h.0 + wide && (s.p.2 - z).abs() < s.h.2 + wide);
        let street = |x: f32, z: f32| l.zones.iter().any(|zone| zone.open > 0.5 && zone.holds(V(x, 1., z))) && l.w.iter().any(|s| s.kind == Kind::Ground && (s.p.0 - x).abs() < s.h.0 && (s.p.2 - z).abs() < s.h.2);
        for (k, s) in standing.iter().enumerate() {
            let r = |i: i32| chance(k as i32 * 13 + 5, i);
            let round = 4. * (s.h.0 + s.h.2);
            // One piece for every ten metres of wall.
            for i in 0..(round / 10. + r(0)) as i32 {
                let r = |j: i32| r(i * 11 + j + 1);
                // Somewhere along one of the four sides, and which way that side looks.
                let side = (r(0) * 4.) as i32;
                let (x, z, out) = match side {
                    0 => (s.p.0 + s.h.0, s.p.2 + (r(1) * 2. - 1.) * s.h.2, 0.),
                    1 => (s.p.0 - s.h.0, s.p.2 + (r(1) * 2. - 1.) * s.h.2, 180.),
                    2 => (s.p.0 + (r(1) * 2. - 1.) * s.h.0, s.p.2 + s.h.2, 90.),
                    _ => (s.p.0 + (r(1) * 2. - 1.) * s.h.0, s.p.2 - s.h.2, 270.),
                };
                let (lid, size, gap, turn) = match (r(2) * 10.) as i32 {
                    0..=4 => (Lid::Leaves, 0.6 + 0.4 * r(3), 0.02, out + 180.),
                    5 | 6 => (Lid::Piece, 0.45 + 0.3 * r(3), 0.1 + 0.4 * r(4), 360. * r(5)),
                    7 | 8 => (Lid::News, 0.62, 0.1 + 0.7 * r(4), out + 40. * (r(5) - 0.5)),
                    _ => (Lid::Carton, 0.9 + 0.3 * r(3), 0.1 + 0.3 * r(4), out + 45. + 30. * (r(5) - 0.5)),
                };
                let away = gap + size * 0.5;
                let (x, z) = (x + away * (out as f32).to_radians().cos(), z + away * (out as f32).to_radians().sin());
                if street(x, z) && free(x, z, size * 0.36) && !all.iter().any(|o| (o.1 - x).hypot(o.2 - z) < 0.5 * (size + o.3)) {
                    all.push((lid, x, z, size, size, turn));
                }
            }
        }
        all
    })
}

/// Strips of paint: from one end to the other, and how wide.
fn paint() -> Vec<([f32; 2], [f32; 2], f32)> {
    let mut all = Vec::new();
    // A double yellow line along each gutter of the approach. Nobody has ever kept to it.
    for x in [-3.5, -3.32, 3.32, 3.5] {
        all.push(([x, -9.4], [x, 24.], 0.085));
    }
    // A crossing from Ladder Lane to the pump hall.
    for k in 0..8 {
        let x = -2.9 + 0.83 * k as f32;
        all.push(([x, -4.0], [x, -1.5], 0.42));
    }
    // Stop, before the street goes under the terrace.
    all.push(([-3.1, -9.1], [3.1, -9.1], 0.34));
    // Four letters as tall as a man, for somebody who comes up from the south.
    let mut word = |letters: &[&[(f32, f32)]], left: f32, foot: f32| {
        for (i, strokes) in letters.iter().enumerate() {
            let at = |&(u, v): &(f32, f32)| [left + 0.72 * i as f32 + 0.5 * u, foot - 2.3 * v];
            for pair in strokes.windows(2) {
                all.push((at(&pair[0]), at(&pair[1]), 0.12));
            }
        }
    };
    let s: &[(f32, f32)] = &[(1., 0.84), (0.8, 1.), (0.2, 1.), (0., 0.85), (0., 0.66), (0.2, 0.53), (0.8, 0.47), (1., 0.34), (1., 0.15), (0.8, 0.), (0.2, 0.), (0., 0.16)];
    let l: &[(f32, f32)] = &[(0., 1.), (0., 0.), (1., 0.)];
    let o: &[(f32, f32)] = &[(0.2, 0.), (0.8, 0.), (1., 0.15), (1., 0.85), (0.8, 1.), (0.2, 1.), (0., 0.85), (0., 0.15), (0.2, 0.)];
    let w: &[(f32, f32)] = &[(0., 1.), (0.22, 0.), (0.5, 0.72), (0.78, 0.), (1., 1.)];
    word(&[s, l, o, w], -1.33, 13.1);
    word(&[s, l, o, w], 23.4, -27.4);
    // Every stall has its corners marked, so that nobody takes more than what was paid for.
    for z in [16., 10., 4., -2., -8., -14.] {
        for x in [28.6, 23.6] {
            for (i, j) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let corner = [x + 1.35 * i, z + 1.75 * j];
                all.push((corner, [corner[0] - 0.42 * i, corner[1]], 0.075));
                all.push((corner, [corner[0], corner[1] - 0.42 * j], 0.075));
            }
        }
    }
    // Bays where the cars stand.
    for (x0, x1, z0, step, count) in [(-29.4, -27.3, -52., 5.6, 5), (27.1, 30.2, -70., 5.6, 5)] {
        for k in 0..count {
            let z = z0 + step * k as f32;
            all.push(([x0, z], [x1, z], 0.09));
        }
        let inner = if x0 < 0. { x1 } else { x0 };
        all.push(([inner, z0], [inner, z0 + step * (count - 1) as f32], 0.09));
    }
    all
}

/// Places where the ground gave way over the years: middle, how wide, how deep in metres.
#[rustfmt::skip]
const HOLLOWS: &[(f32, f32, f32, f32)] = &[
    // What the first picture of the game looks down on.
    (0.9, 15.4, 1.5, 0.026), (-1.7, 13.9, 1.2, 0.022), (2.7, 12.4, 1.1, 0.02), (-0.5, 11.2, 1.3, 0.021), (1.4, 8.5, 1.5, 0.026),
    (-2.9, 9.9, 1., 0.02), (-0.6, 6.6, 1.2, 0.022), (0.5, 2.7, 1.6, 0.025), (-2.6, 1.6, 1.1, 0.022), (2.5, -1., 1.4, 0.024),
    (-1.2, -5.9, 1.8, 0.028), (2.2, -7.8, 1.2, 0.022), (-0.6, -10.4, 1.4, 0.022), (5.3, 9.7, 0.9, 0.02), (5.6, -2.8, 1., 0.022),
    (8.4, 9.2, 0.9, 0.016), (12.2, 9.9, 1.1, 0.018), (16., 9.1, 0.8, 0.016), (9.8, -2.7, 1.2, 0.02), (15.4, -3., 1., 0.02),
    // The market, mostly where the stalls drain into the street.
    (26.1, 14.6, 1.7, 0.026), (25.2, 6.1, 1.3, 0.024), (26.6, 1.2, 1.5, 0.024), (25.4, -5.2, 1.6, 0.024), (26.3, -11.7, 1.4, 0.024),
    (23.2, 19.6, 1.2, 0.022), (24.9, -25.8, 2., 0.028), (27.4, -33.2, 1.7, 0.024), (25.4, -44.3, 2.2, 0.03), (26.1, -59.4, 2., 0.028),
    (28.2, -66.2, 1.6, 0.024), (21.6, -61.4, 1.5, 0.024),
    // The alley.
    (-24.6, 18.4, 1.6, 0.026), (-22.8, 11.2, 1.3, 0.024), (-23.6, -4.6, 1.8, 0.028), (-26.2, -11.4, 1.5, 0.024), (-24.2, -25.8, 2., 0.028),
    (-26.4, -36.8, 1.7, 0.026), (-25.6, -44.6, 1.9, 0.028), (-23.4, -57.2, 2., 0.028), (-26.8, -66.4, 1.5, 0.024),
    // Granite sinks as well, but less.
    (-2.8, -25.4, 1.5, 0.013), (5.6, -29.8, 1.9, 0.013), (-11.6, -27.8, 1.8, 0.013), (12.4, -31.2, 1.4, 0.012), (0.6, -31.9, 1.3, 0.012),
];

// ---------------------------------------------------------------------------
// The mesh
// ---------------------------------------------------------------------------

/// Pave the piece of ground from `low` to `high`. Everything ends up in one plane, and the
/// first thing that is drawn hides the rest: so the lids come first.
pub(super) fn lay(b: &mut Batch, low: V, high: V) {
    // Cut the covers out of each other: what is left of the earlier ones are rectangles too.
    let mut parts: Vec<([f32; 4], usize)> = vec![([low.0, high.0, low.2, high.2], 0)];
    for (k, c) in covers().iter().enumerate() {
        let mut rest = Vec::with_capacity(parts.len() + 4);
        for ([x0, x1, z0, z1], old) in parts {
            let (a0, a1) = (x0.max(c.x.0), x1.min(c.x.1));
            let (b0, b1) = (z0.max(c.z.0), z1.min(c.z.1));
            if a1 - a0 < 1e-4 || b1 - b0 < 1e-4 {
                rest.push(([x0, x1, z0, z1], old));
                continue;
            }
            let around = [[x0, a0, z0, z1], [a1, x1, z0, z1], [a0, a1, z0, b0], [a0, a1, b1, z1]];
            rest.extend(around.into_iter().filter(|r| r[1] - r[0] > 1e-4 && r[3] - r[2] > 1e-4).map(|r| (r, old)));
            rest.push(([a0, a1, b0, b1], k));
        }
        parts = rest;
    }
    let mut piece = |[x0, x1, z0, z1]: [f32; 4], k: usize, y: f32| {
        let c = &covers()[k];
        let (s, cos) = c.turn.to_radians().sin_cos();
        b.normal(cos, 0., s);
        let part = |shift: u32| ((c.tint >> shift) & 255) as f32 / 255.;
        b.tint([part(16), part(8), part(0), c.yellow as u8 as f32]);
        b.tag([c.stuff as i32 as f32, k as f32 * 0.381, 0., 1.]);
        b.quad(V(x0, y, z0), Z * (z1 - z0), X * (x1 - x0));
        // How far each corner is from the cut around the whole patch.
        let far = |x: f32, z: f32| if c.sealed { [x - c.x.0, c.x.1 - x, z - c.z.0, c.z.1 - z] } else { [50.; 4] };
        b.rims([far(x0, z0), far(x0, z1), far(x1, z1), far(x1, z0)]);
    };
    for &(rect, k) in &parts {
        piece(rect, k, 0.);
    }
    // Where the corner of one rectangle touches the side of another, single points can stay
    // open. Something of the same kind lies below, and shows only there.
    let largest = parts.iter().max_by(|a, b| {
        let size = |r: &[f32; 4]| (r[1] - r[0]) * (r[3] - r[2]);
        size(&a.0).total_cmp(&size(&b.0))
    });
    piece([low.0, high.0, low.2, high.2], largest.map_or(0, |p| p.1), -0.004);
    // On top of it whatever has a shape of its own. Litter lies on lids, so it comes last.
    for (k, &(lid, x, z, wide, long, turn)) in laid().iter().enumerate() {
        if x < low.0 || x >= high.0 || z < low.2 || z >= high.2 {
            continue;
        }
        let (s, c) = turn.to_radians().sin_cos();
        let (u, v) = (V(c, 0., s) * wide, V(-s, 0., c) * long);
        b.normal(c, 0., s);
        // Iron shines, pale concrete has long since taken on the colour of the street.
        let shade = match lid {
            Lid::Drain => 0.62,
            Lid::Broken => 0.55,
            Lid::News | Lid::Carton | Lid::Piece | Lid::Leaves => 1.25,
            _ => 1.9,
        };
        b.tint([shade, shade, shade, 0.]);
        b.tag([100. + lid as i32 as f32, 0., 0., 1.]);
        // A hair above the ground, or chance decides which of the two shows.
        let y = if k < LIDS.len() { 0.002 } else { 0.004 };
        b.quad(V(x, y, z) - (u + v) * 0.5, v, u);
        b.rims([[0., 0., wide, long], [0., 1., wide, long], [1., 1., wide, long], [1., 0., wide, long]]);
    }
}
/// Where the lids and the litter begin in what `lay` has laid. They are drawn after all the
/// ground, blended into it: a shader that cuts holes would keep the graphics card from
/// skipping the half of the street that stands behind walls, and cost twice as much.
pub(super) fn lids(b: &Batch) -> usize {
    (0..b.count()).find(|&i| b.place(i).1 > 0.001).unwrap_or(b.count())
}

// ---------------------------------------------------------------------------
// The survey
// ---------------------------------------------------------------------------

/// The part of the city that was surveyed, in metres, and how many samples there are per
/// metre in the fine and in the coarse one. road.frag has the first four as well.
const WEST: f32 = -32.;
const NORTH: f32 = -74.;
const WIDE: f32 = 64.;
const LONG: f32 = 100.;
const FINE: usize = 25;
const COARSE: usize = 5;

/// A made-up number between 0 and 1 for a point of a grid. Always the same one.
fn chance(x: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (z as u32).wrapping_mul(0x85eb_ca77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    ((h ^ (h >> 15)) & 0xffff) as f32 / 65535.
}
/// The same flowing softly from point to point.
fn cloud(x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor(), z.floor());
    let ease = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (ease(x - i), ease(z - j));
    let (i, j) = (i as i32, j as i32);
    let row = |j: i32| chance(i, j) + (chance(i + 1, j) - chance(i, j)) * u;
    row(j) + (row(j + 1) - row(j)) * v
}
fn soft(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// How far a point is from a line between two others.
fn away(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0., 1.);
    ((q[0] - d[0] * t).powi(2) + (q[1] - d[1] * t).powi(2)).sqrt()
}

/// How the ground of the streets really is, place by place.
struct Survey {
    /// Four bytes per place: how high (128 is where the water ends, 12 steps are a
    /// centimetre), paint (128 is its edge), cracks (255 is the middle of one), dirt.
    fine: Vec<u8>,
    /// Rain, tyres, oil, leaves.
    coarse: Vec<u8>,
}

/// Cracks wander along the road or across it, a hand's width at a time, and now and then
/// one of them forks.
fn cracks() -> Vec<([f32; 2], [f32; 2])> {
    let mut all = Vec::new();
    let streets = [(-3.5, 3.5, -10.5, 23., 26), (-29., -22., -70., 23., 60), (22., 30., -71., -19., 34), (7., 20.5, -4., -1.5, 7)];
    let mut seed = 0;
    for (x0, x1, z0, z1, count) in streets {
        for _ in 0..count {
            seed += 1;
            let r = |k: i32| chance(seed * 7 + 311, k);
            let mut at = [x0 + (x1 - x0) * r(0), z0 + (z1 - z0) * r(1)];
            let mut heading = if r(2) < 0.55 { std::f32::consts::FRAC_PI_2 } else { 0. } + (r(3) - 0.5) * 0.5;
            let steps = 14 + (r(4) * 46.) as i32;
            for k in 0..steps {
                heading += (r(10 + k) - 0.5) * 0.85;
                let next = [at[0] + heading.cos() * 0.13, at[1] + heading.sin() * 0.13];
                all.push((at, next));
                if r(100 + k) < 0.09 {
                    let (mut a, mut h) = (next, heading + if r(200 + k) < 0.5 { 0.9 } else { -0.9 });
                    for m in 0..5 {
                        h += (r(300 + k * 9 + m) - 0.5) * 0.9;
                        let b = [a[0] + h.cos() * 0.1, a[1] + h.sin() * 0.1];
                        all.push((a, b));
                        a = b;
                    }
                }
                at = next;
            }
        }
    }
    all
}

fn survey(l: &Level) -> Survey {
    let (paint, cracks) = (paint(), cracks());
    // What stands on the ground collects dirt at its feet, and what hangs above keeps the
    // rain off. The wind carries drops in below, further the higher the roof is.
    let (mut feet, mut roofs) = (Vec::new(), Vec::new());
    for s in &l.w {
        let (low, high) = (s.p - s.h, s.p + s.h);
        if matches!(s.kind, Kind::Ground | Kind::Grid) || low.0 > WEST + WIDE || high.2 < NORTH {
            continue;
        }
        if low.1 < 0.25 && high.1 > 0.35 {
            feet.push([low.0, high.0, low.2, high.2]);
        }
        if low.1 > 1.9 && low.1 < 30. && s.h.0.min(s.h.2) > 0.4 {
            roofs.push(([low.0, high.0, low.2, high.2], (low.1 * 0.14).min(1.4)));
        }
    }
    let outside = |r: &[f32; 4], x: f32, z: f32| {
        let (dx, dz) = ((r[0] - x).max(x - r[1]), (r[2] - z).max(z - r[3]));
        if dx > 0. && dz > 0. { (dx * dx + dz * dz).sqrt() } else { dx.max(dz) }
    };
    // Things are looked up by the metre they are in, or there would be millions of questions.
    let near = |list: &[[f32; 4]], reach: f32| -> Vec<Vec<u16>> {
        let mut cells = vec![Vec::new(); WIDE as usize * LONG as usize];
        for (k, r) in list.iter().enumerate() {
            let range = |a: f32, b: f32, from: f32, most: f32| ((a - reach - from).clamp(0., most - 1.) as usize, (b + reach - from).clamp(0., most - 1.) as usize);
            if r[1] + reach < WEST || r[0] - reach > WEST + WIDE || r[3] + reach < NORTH || r[2] - reach > NORTH + LONG {
                continue;
            }
            let ((i0, i1), (j0, j1)) = (range(r[0], r[1], WEST, WIDE), range(r[2], r[3], NORTH, LONG));
            for j in j0..=j1 {
                for i in i0..=i1 {
                    cells[j * WIDE as usize + i].push(k as u16);
                }
            }
        }
        cells
    };
    let hull = |a: &[f32; 2], b: &[f32; 2]| [a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1])];
    let paint_at = near(&paint.iter().map(|(a, b, _)| hull(a, b)).collect::<Vec<_>>(), 0.4);
    let cracks_at = near(&cracks.iter().map(|(a, b)| hull(a, b)).collect::<Vec<_>>(), 0.1);
    let feet_at = near(&feet, 0.7);
    let roof_rects: Vec<[f32; 4]> = roofs.iter().map(|r| r.0).collect();
    let roofs_at = near(&roof_rects, 0.);
    let hollows_at = near(&HOLLOWS.iter().map(|h| [h.0 - h.2, h.0 + h.2, h.1 - h.2, h.1 + h.2]).collect::<Vec<_>>(), 0.);
    let lids_at = near(&LIDS.iter().map(|k| [k.1 - 0.9, k.1 + 0.9, k.2 - 0.9, k.2 + 0.9]).collect::<Vec<_>>(), 0.);
    let cell = |x: f32, z: f32| (z - NORTH) as usize * WIDE as usize + (x - WEST) as usize;
    let approach = |x: f32, z: f32| (-5.6..6.6).contains(&x) && z > -21.4;
    let byte = |x: f32| (x.clamp(0., 1.) * 255. + 0.5) as u8;

    // Tyres keep to the same two tracks.
    let tyres = |x: f32, z: f32| {
        let track = |middle: f32| (-((x - middle).abs() - 0.78).powi(2) / 0.045).exp();
        let bend = 0.25 * (cloud(z * 0.11, 3.) - 0.5);
        if approach(x, z) {
            track(bend - 0.1)
        } else if x < -18. {
            track(-25.2 + bend * 2.)
        } else if x > 18. && z < -19. {
            track(24.9 + bend * 2.)
        } else {
            0.
        }
    };
    let fine = |x: f32, z: f32| -> [u8; 4] {
        let here = cell(x, z);
        // Slow waves, dents, and the camber that sends the water to the gutters.
        let mut high = 0.009 + 0.026 * (cloud(x * 0.36 + 9., z * 0.36) - 0.5) + 0.013 * (cloud(x * 1.3, z * 1.3 + 4.) - 0.5) + 0.004 * (cloud(x * 5.1, z * 5.1) - 0.5);
        high -= 0.009 * tyres(x, z);
        if approach(x, z) {
            let out = x.abs();
            high += if out < GUTTER.0 {
                0.014 * (1. - (out / GUTTER.0).powi(2)) - 0.004
            } else if out < GUTTER.1 {
                // It runs off here, more in some places than in others.
                -0.017 + 0.02 * cloud(z * 0.31, 7.)
            } else {
                0.007
            };
        }
        for r in [&(25.86, 26.14, -19., 24.), &(-21.5, -21.1, -34., 24.), &(-29.9, -29.5, -72., 0.), &(30.4, 30.8, -72., -19.)] {
            let d = outside(&[r.0, r.1, r.2, r.3], x, z);
            high -= 0.013 * soft(0.9, 0., d) * cloud(z * 0.4, x * 0.2 + 5.).max(0.35);
        }
        for &k in &hollows_at[here] {
            let (hx, hz, wide, deep) = HOLLOWS[k as usize];
            let d = ((x - hx).powi(2) + ((z - hz) * 0.8).powi(2)).sqrt() / wide;
            high -= deep * soft(1., 0.15, d + 0.55 * (cloud(x * 1.7 + 31., z * 1.7) - 0.5));
        }
        for &k in &lids_at[here] {
            let (lid, lx, lz, wide, ..) = LIDS[k as usize];
            let far = ((x - lx).powi(2) + (z - lz).powi(2)).sqrt();
            if let Lid::Broken = lid {
                high -= 0.016 * soft(0.95, 0.3, far); // a layer of it is gone
            } else {
                // The ground around a shaft sinks, the shaft does not.
                high -= 0.008 * soft(0.95, 0.5, far);
                let iron = soft(wide * 0.5 + 0.12, wide * 0.5 - 0.05, far);
                high += (high.max(0.008) - high) * iron;
            }
        }
        let mut colour: f32 = 0.;
        for &k in &paint_at[here] {
            let (a, b, wide) = paint[k as usize];
            let inside = wide * 0.5 - away([x, z], a, b);
            colour = colour.max(0.5 + inside / 0.16);
        }
        // Tyres rub it off, and whole stretches have simply gone.
        colour *= (1. - 0.34 * tyres(x, z)) * (0.72 + 0.5 * cloud(x * 0.7 + 50., z * 0.45));
        let mut gap: f32 = 1.;
        for &k in &cracks_at[here] {
            let (a, b) = cracks[k as usize];
            gap = gap.min(away([x, z], a, b));
        }
        let mut dirt: f32 = 0.12 * cloud(x * 0.5, z * 0.5 + 77.);
        for &k in &feet_at[here] {
            let d = outside(&feet[k as usize], x, z);
            dirt = dirt.max(soft(0.55, 0., d) * (0.6 + 0.4 * cloud(x * 2.3, z * 2.3 + 11.)));
        }
        [byte(0.5 + high / 0.085), byte(colour), byte(1. - gap / 0.1), byte(dirt)]
    };
    let coarse = |x: f32, z: f32| -> [u8; 4] {
        let mut rain: f32 = 1.;
        for &k in &roofs_at[cell(x, z)] {
            let (r, wind) = &roofs[k as usize];
            let inside = -outside(r, x, z) + 0.5 * (cloud(x * 1.1, z * 1.1 + 21.) - 0.5);
            // Shoes and wheels carry some of it in anyway.
            rain = rain.min(1. - 0.95 * soft(wind * 0.25, wind + 0.3, inside));
        }
        let mut oil: f32 = 0.;
        for (ox, oz, wide) in [(-28.2, -42.4, 1.3), (28.3, -61.4, 1.5), (3.1, 3.9, 0.9), (-2.8, 3.6, 0.8), (26.9, -30.2, 1.1), (1.1, 15.2, 0.7), (-24.6, -47., 1.)] {
            let d = ((x - ox).powi(2) + (z - oz).powi(2)).sqrt() / wide;
            oil = oil.max(soft(1., 0.2, d + 0.7 * (cloud(x * 2.1, z * 2.1) - 0.5)));
        }
        let mut leaves: f32 = 0.;
        for &k in &feet_at[cell(x, z)] {
            leaves = leaves.max(soft(0.6, 0.05, outside(&feet[k as usize], x, z)));
        }
        if approach(x, z) {
            leaves = leaves.max(soft(0.45, 0.1, (x.abs() - 0.5 * (GUTTER.0 + GUTTER.1)).abs()));
        }
        [byte(rain), byte(tyres(x, z)), byte(oil), byte(leaves * cloud(x * 0.6 + 3., z * 0.6))]
    };
    Survey { fine: sampled(FINE, &fine), coarse: sampled(COARSE, &coarse) }
}

/// Ask for every place, many at the same time.
fn sampled(density: usize, at: &(dyn Fn(f32, f32) -> [u8; 4] + Sync)) -> Vec<u8> {
    let (w, h) = (WIDE as usize * density, LONG as usize * density);
    let mut out = vec![0; w * h * 4];
    let rows = h.div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()));
    std::thread::scope(|s| {
        for (part, rows_out) in out.chunks_mut(rows * w * 4).enumerate() {
            s.spawn(move || {
                for (i, texel) in rows_out.chunks_mut(4).enumerate() {
                    let (x, z) = (i % w, part * rows + i / w);
                    let place = |k: usize| (k as f32 + 0.5) / density as f32;
                    texel.copy_from_slice(&at(WEST + place(x), NORTH + place(z)));
                }
            });
        }
    });
    out
}

// ---------------------------------------------------------------------------
// The graphics card
// ---------------------------------------------------------------------------

/// The program that draws the ground outside.
pub(super) struct Road {
    pub program: u32,
    slots: lamps::Slots,
}

impl Road {
    pub unsafe fn load(imported: bool) -> Self {
        let program = compile(include_str!("road.vert"), &lit(include_str!("road.frag")));
        let slots = lamps::Slots::find(program);
        glUseProgram(program);
        surface::sampler(program, "lightmap", hall::LIGHTMAP as i32);
        surface::sampler(program, "wear", 1);
        puddle::Puddle::samplers(program);
        for (i, name) in ["ground", "finish", "worn", "drench"].into_iter().enumerate() {
            surface::sampler(program, name, UNIT as i32 + i as i32);
        }
        let file = if imported { photographs() } else { None };
        match file {
            Some((data, count)) => {
                let half = data.len() / 2;
                pictures(0, &data[..half], count);
                pictures(1, &data[half..], count);
            }
            None => plain(),
        }
        let s = survey(level());
        for (i, (data, density)) in [(&s.fine, FINE), (&s.coarse, COARSE)].into_iter().enumerate() {
            glActiveTexture(0x84c0 + UNIT + 2 + i as u32);
            glBindTexture(3553, NAMES + 2 + i as u32);
            glTexImage2D(3553, 0, 0x8058, WIDE as i32 * density as i32, LONG as i32 * density as i32, 0, 6408, 5121, data.as_ptr());
            glGenerateMipmap(3553);
            for (name, value) in [(10241, 9987), (10240, 9729), (10242, 0x812f), (10243, 0x812f), (0x84fe, 4)] {
                glTexParameteri(3553, name, value);
            }
        }
        glActiveTexture(0x84c0);
        glUseProgram(0);
        assert_eq!(glGetError(), 0, "no ground to walk on");
        Self { program, slots }
    }

    /// `screen` is the size of the picture, and whether there is a mirror picture for it.
    pub unsafe fn draw(&self, g: &Game, hall: &hall::Hall, camera: &hall::Camera, screen: (i32, i32, bool)) {
        glUseProgram(self.program);
        let find = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        glUniform3f(find(b"eye\0"), camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(find(b"weather\0"), g.clock, 0., 0.);
        glUniform3f(find(b"screen\0"), screen.0 as f32, screen.1 as f32, screen.2 as u8 as f32);
        hall.streets(g, camera, &self.slots);
    }
}

/// Side of a photograph and bytes of one with all its smaller copies.
const SIDE: usize = 1024;
fn chain() -> impl Iterator<Item = (usize, usize)> {
    (0..=SIDE.ilog2()).map(|k| SIDE >> k).map(|side| (side, side.div_ceil(4).pow(2) * 16))
}

fn photographs() -> Option<(Vec<u8>, usize)> {
    let mut data = assets::find("street.ngd")?;
    let count = u32::from_le_bytes(data.get(4..8)?.try_into().ok()?) as usize;
    let one: usize = chain().map(|c| c.1).sum();
    if &data[..4] != b"NGD1" || data.len() != 8 + 2 * count * one {
        println!("street.ngd is damaged, the streets stay plain. ./get-assets.sh fetches it again.");
        return None;
    }
    data.drain(..8);
    Some((data, count))
}

unsafe fn bind(which: u32) {
    glActiveTexture(0x84c0 + UNIT + which);
    glBindTexture(ARRAY, NAMES + which);
    for (name, value) in [(10241, 9987), (10240, 9729), (10242, 10497), (10243, 10497), (0x84fe, 4)] {
        glTexParameteri(ARRAY, name, value);
    }
}

unsafe fn pictures(which: u32, data: &[u8], count: usize) {
    bind(which);
    let one: usize = chain().map(|c| c.1).sum();
    let mut from = 0;
    for (level, (side, size)) in chain().enumerate() {
        let mut out = Vec::with_capacity(size * count);
        for k in 0..count {
            out.extend_from_slice(&data[k * one + from..][..size]);
        }
        from += size;
        glCompressedTexImage3D(ARRAY, level as i32, 0x83f3, side as i32, side as i32, count as i32, 0, out.len() as i32, out.as_ptr());
    }
}

/// Simple patterns in place of the photographs, in the same order and with the same meaning.
unsafe fn plain() {
    const S: usize = 256;
    let (mut colours, mut finishes) = (Vec::new(), Vec::new());
    for kind in 0..9 {
        let height = |i: usize, j: usize| {
            let (x, y) = ((i % S) as f32 / S as f32, (j % S) as f32 / S as f32);
            let grain = chance((i % S) as i32, (j % S) as i32 + 1000 * kind);
            // The distance to the nearest joint, for everything that has some.
            let joint = |rows: f32, columns: f32| {
                let row = (y * rows).floor();
                let u = (x * columns + if row % 2. > 0. { 0.5 } else { 0. }).fract();
                let v = (y * rows).fract();
                (u.min(1. - u) / columns).min(v.min(1. - v) / rows)
            };
            match kind {
                3 => soft(0., 0.008, joint(24., 8.)) * (0.75 + 0.25 * grain),
                4 => soft(0., 0.004, joint(4., 2.)) * (0.9 + 0.1 * grain),
                // Sheets of four: rings, bars and a plate.
                6 | 7 => {
                    let (u, v) = ((x * 2.).fract() - 0.5, (y * 2.).fract() - 0.5);
                    let r = (u * u + v * v).sqrt();
                    let bars = if kind == 6 { (r * 34.).sin() } else { (u * 60.).sin() };
                    0.5 + 0.4 * bars.clamp(-1., 1.) * soft(0.47, 0.44, r.max(0.))
                }
                _ => 0.25 + 0.75 * grain,
            }
        };
        for j in 0..S {
            for i in 0..S {
                let h = height(i, j);
                let (dx, dy) = (height(i + S - 1, j) - height(i + 1, j), height(i, j + 1) - height(i, j + S - 1));
                let shade: [f32; 3] = [[0.44, 0.44, 0.45], [0.36, 0.36, 0.36], [0.24, 0.25, 0.27], [0.45, 0.38, 0.36], [0.27, 0.27, 0.27], [0.5, 0.5, 0.48], [0.33, 0.29, 0.26], [0.36, 0.36, 0.36], [0.42, 0.36, 0.28]][kind as usize];
                let (u, v) = ((i as f32 * 2. / S as f32).fract() - 0.5, (j as f32 * 2. / S as f32).fract() - 0.5);
                let there = kind < 6 || (kind == 6 && u * u + v * v < 0.2) || (kind >= 7 && u.abs() < 0.46 && v.abs() < 0.36);
                let alpha = if kind < 6 { h } else { there as u8 as f32 };
                colours.extend(shade.iter().map(|c| c * (0.6 + 0.5 * h)).chain([alpha]).map(|c| (c.clamp(0., 1.) * 255.) as u8));
                let iron = if kind == 6 { 1. } else { 0. };
                finishes.extend([0.8, 0.5 + 0.3 * dy, iron, 0.5 + 0.3 * dx].map(|c: f32| (c.clamp(0., 1.) * 255.) as u8));
            }
        }
    }
    for (which, data) in [colours, finishes].iter().enumerate() {
        bind(which as u32);
        glTexImage3D(ARRAY, 0, 0x8058, S as i32, S as i32, 9, 0, 6408, 5121, data.as_ptr());
        glGenerateMipmap(ARRAY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_fill_a_piece_of_ground_exactly_once() {
        let mut b = Batch::default();
        let (low, high) = (V(-2., 0., 8.), V(6., 0., 16.));
        lay(&mut b, low, high);
        let mut sum = 0.;
        for q in 0..b.count() / 4 {
            let (a, c) = (b.place(q * 4), b.place(q * 4 + 2));
            if a.1 == 0. {
                sum += ((c - a).0 * (c - a).2).abs();
            }
        }
        assert!((sum - 64.).abs() < 0.01, "{sum}");
    }
    #[test]
    fn water_stands_in_the_hollows_and_not_under_roofs() {
        let s = survey(level());
        let at = |data: &[u8], density: usize, x: f32, z: f32, k: usize| {
            let (i, j) = (((x - WEST) * density as f32) as usize, ((z - NORTH) * density as f32) as usize);
            data[(j * WIDE as usize * density + i) * 4 + k]
        };
        // In front of the player at the start there is a puddle, about a centimetre deep.
        let deepest = (0..40).map(|k| at(&s.fine, FINE, 0.4 + 0.05 * (k % 20) as f32, 15.3 + 0.4 * (k / 20) as f32, 0)).min();
        assert!(deepest < Some(100), "{deepest:?}");
        assert!(at(&s.coarse, COARSE, 0.9, 15.4, 0) > 200);
        // Below the terrace no rain falls.
        assert!(at(&s.coarse, COARSE, -0.8, -16., 0) < 60);
        // Not everything drowns, and not everything is dry.
        let wet = s.fine.chunks(4).filter(|t| t[0] < 128).count() as f32 / (s.fine.len() / 4) as f32;
        assert!((0.05..0.5).contains(&wet), "{wet}");
    }
    #[test]
    fn lids_lie_on_the_ground_and_not_below_a_wall() {
        for &(_, x, z, wide, long, _) in laid() {
            let inside = |s: &&Block| s.p.1 - s.h.1 < 0.3 && s.p.1 + s.h.1 > 0.5 && (s.p.0 - x).abs() < s.h.0 - wide * 0.5 && (s.p.2 - z).abs() < s.h.2 - long * 0.5;
            assert!(!level().w.iter().any(|s| inside(&s)), "a lid at {x} {z} is inside of something");
        }
    }
}

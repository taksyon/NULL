//! Every lamp as something one could buy: troughs with tubes, enamelled shades, bulkhead
//! lamps in a cage, lamps on a wire across the street.
//!
//! The level only says where light comes from, in which colour and how strongly. Here it gets
//! a housing, and something that holds the housing: a wire up to the ceiling, an arm from the
//! wall, a cable between two houses. So light never comes from nowhere, and no lamp floats.
//!
//! What shines about a lamp is small and very bright: the glass, and the white sheet metal
//! right next to it. Everything else is dark metal in front of its own light, which is what
//! a lamp at night looks like. How bright it is at this moment is not fixed here: the
//! shader (lampglass.glsl) looks up the light that belongs to it. So a lamp that is shot
//! out goes dark together with the room, and a tube with a loose contact flickers.
//!
//! Emergency lights hang by the doors of the tower. They are only for the eye: when the power
//! fails they are two glowing points that show where a door is. For the rules a dark room stays
//! dark, so nobody is seen because of them.
use super::*;
use carpenter::{metal, plain, Bench};
use fittings::{skin, Builder, Paint};
use mesh::{cross, emit};
use std::f32::consts::TAU;

/// Radiance of the glass, compared with white paper in a well-lit room. Real ones would be
/// brighter still, but past this the picture is white anyway.
const TUBE: f32 = 13.;
const BULB: f32 = 24.;
/// Corners of a large round shade. People stand right below them and look up, and with half
/// as many the rim looks cut with scissors.
const SIDES: usize = 40;
/// Half the length of a trough. The tubes in it are as long as lamps.rs says.
const LONG: f32 = 0.74;
/// In place of its strength, this tells lampglass.glsl that a lamp is an emergency light: dark
/// for as long as there is power, and glowing when there is none.
const SPARE: f32 = 900.;

/// Lamps that stand for the light of a neon sign or of something drawn elsewhere.
const SIGNS: [(f32, f32, f32); 9] = [
    (0., 22.6, -12.3),
    // The light well and the front of Lethe House.
    (50.8, 3.6, -19.4), (57.2, 8.6, -28.6), (50.8, 13.4, -20.), (57.2, 18.2, -19.6),
    (42.4, 21., -31.), (42.4, 21., -15.), (42.9, 6.8, -12.),
    // The lamp by the chessboard stands on the table.
    (46.3, 16.15, -17.2),
];
/// Does this light come from something that is no lamp?
pub(super) fn unseen(l: &level::Lamp) -> bool {
    l.form == Form::Bulb && (level::eastside::unseen(l.p) || SIGNS.iter().any(|s| (V(s.0, s.1, s.2) - l.p).len() < 0.01))
}

/// The light of one lamp, as the vertices carry it.
#[derive(Clone, Copy)]
struct Lit {
    /// Its colour, the strongest part 1.
    hue: V,
    /// What the shader gets to see as its light when it burns at full strength.
    full: f32,
    works: bool,
}
impl Lit {
    fn new(l: &level::Lamp, works: bool) -> Self {
        let c = lamps::light(l);
        let most = c.0.max(c.1).max(c.2);
        Self { hue: c * (1. / most), full: most, works }
    }
    fn skin(&self) -> f32 {
        if self.works { skin::GLOW } else { skin::PLASTER }
    }
    /// Colour of a spot that shines this much. Glass is hottest in the middle and white
    /// there, whatever its colour: `white` says how much of it that is.
    fn tint(&self, shine: f32, white: f32) -> [f32; 4] {
        if !self.works {
            // Cold glass and dusty enamel. The last number means smooth and dull (carpenter.rs).
            let grey = 0.22 + 0.08 * shine.min(2.5);
            return [grey, grey * 0.98, grey * 0.91, 3.8];
        }
        let c = self.hue.mix(V(1., 1., 1.), white) * shine;
        let root = |x: f32| x.max(0.).powf(1. / 2.2);
        [root(c.0), root(c.1), root(c.2), 10. + self.full]
    }
}
/// Paint in the form the vertices want it.
fn flat(Paint(_, tint, gloss): Paint) -> [f32; 4] {
    let c = |shift: u32| ((tint >> shift) & 255) as f32 / 255.;
    [c(16), c(8), c(0), gloss]
}

/// Black cable, thin steel wire, and the metal of small parts.
const CABLE: Paint = plain(0x101214, 0.75);
const WIRE: Paint = metal(0x6d7378, 0.8);
const SMALL: Paint = metal(0x33393f, 0.9);

/// A body of revolution around the upright axis of the bench: radius and height from bottom
/// to top. `inside` turns it towards the axis. `tint` colours it row by row and may look at
/// the direction (in the world) in which a point faces.
fn turned(w: &mut Bench, foot: V, profile: &[(f32, f32)], sides: usize, inside: bool, skin: f32, tint: &dyn Fn(usize, V) -> [f32; 4]) {
    lathe(w, foot, profile, (0, usize::MAX), sides, inside, skin, tint);
}
/// A shade from its rim to its neck, beginning at the point `first` of its profile. Only the
/// rim needs all the corners. Further up, where it is narrower, half of them will do.
fn spun(w: &mut Bench, profile: &[(f32, f32)], first: usize, inside: bool, skin: f32, tint: &dyn Fn(usize, V) -> [f32; 4]) {
    lathe(w, O, profile, (first, 3), SIDES, inside, skin, tint);
}
/// What both have in common. From the point `half` on there are half as many corners. The two
/// parts share every corner of the seam: a gap as thin as a hair, and light would come through.
#[allow(clippy::too_many_arguments)]
fn lathe(w: &mut Bench, foot: V, profile: &[(f32, f32)], (first, half): (usize, usize), sides: usize, inside: bool, skin: f32, tint: &dyn Fn(usize, V) -> [f32; 4]) {
    let p = w.at(foot.0, foot.1, foot.2);
    let (x, up, z) = (w.way(1., 0., 0.), w.way(0., 1., 0.), w.way(0., 0., 1.));
    let wide = profile.iter().map(|q| q.0).fold(0., f32::max) * 2.;
    let low = profile.iter().map(|q| q.1).fold(f32::MAX, f32::min);
    let high = profile.iter().map(|q| q.1).fold(f32::MIN, f32::max);
    let size = x.abs() * wide + z.abs() * wide + up.abs() * (high - low);
    let slope = |i: usize| {
        let (a, b) = (profile[i.saturating_sub(1)], profile[(i + 1).min(profile.len() - 1)]);
        V(b.1 - a.1, a.0 - b.0, 0.).unit()
    };
    let around = |row: usize| if row >= half { sides / 2 } else { sides };
    w.b.round(p + up * ((low + high) * 0.5), size, skin, |batch| {
        let mut face = |mut corners: [(usize, usize); 4]| {
            if inside {
                corners.reverse();
            }
            for (row, turn) in corners {
                let (s, c) = ((turn % around(row)) as f32 * TAU / around(row) as f32).sin_cos();
                let (out, (r, h), n) = (x * c + z * s, profile[row], slope(row));
                let n = (out * n.0 + up * n.1) * if inside { -1. } else { 1. };
                batch.tint(tint(row, out));
                emit(batch, p + out * r + up * h, n);
            }
        };
        for i in first..profile.len() - 1 {
            // How many corners of this row belong to one of the next.
            let n = around(i) / around(i + 1);
            for k in 0..around(i + 1) {
                face([(i, k * n), (i + 1, k), (i + 1, k + 1), (i, (k + 1) * n)]);
                if n == 2 {
                    face([(i, k * n), (i, (k + 1) * n), (i, k * n + 1), (i, k * n + 1)]);
                }
            }
        }
    });
}
/// Something long and round along any line: a tube, a wire, a bent pipe. Every point has its
/// own radius and colour.
fn hose(w: &mut Bench, skin: f32, points: &[(V, f32, [f32; 4])], sides: usize) {
    let q: Vec<V> = points.iter().map(|p| w.at(p.0 .0, p.0 .1, p.0 .2)).collect();
    let (mut low, mut high) = (q[0], q[0]);
    for p in &q {
        low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
        high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
    }
    let wide = points.iter().map(|p| p.1).fold(0., f32::max) * 2.;
    w.b.round((low + high) * 0.5, high - low + V(wide, wide, wide), skin, |batch| {
        let mut side = O;
        let mut before: Option<Vec<(V, V, [f32; 4])>> = None;
        for (i, p) in points.iter().enumerate() {
            let along = (q[(i + 1).min(q.len() - 1)] - q[i.saturating_sub(1)]).unit();
            // Carried on from point to point, so that the pipe does not twist.
            side = side - along * side.dot(along);
            if side.len() < 0.1 {
                side = cross(along, if along.1.abs() < 0.9 { Y } else { X });
            }
            side = side.unit();
            let other = cross(along, side);
            let ring: Vec<_> = (0..=sides)
                .map(|k| {
                    let (s, c) = ((k % sides) as f32 * TAU / sides as f32).sin_cos();
                    let n = side * c + other * s;
                    (q[i] + n * p.1, n, p.2)
                })
                .collect();
            if let Some(last) = before {
                for k in 0..sides {
                    for (p, n, tint) in [last[k], last[k + 1], ring[k + 1], ring[k]] {
                        batch.tint(tint);
                        emit(batch, p, n);
                    }
                }
            }
            before = Some(ring);
        }
    });
}
/// The same in one paint and one thickness.
fn wire(w: &mut Bench, points: &[V], r: f32, paint: Paint) {
    let all: Vec<_> = points.iter().map(|p| (*p, r, flat(paint))).collect();
    hose(w, paint.0, &all, if r < 0.003 { 3 } else if r < 0.006 { 4 } else { 7 });
}
/// A hoop of wire around the upright axis of the bench.
fn hoop(w: &mut Bench, h: f32, r: f32, thick: f32, paint: Paint) {
    let n = 20;
    let way: Vec<V> = (0..=n).map(|i| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        V(c * r, h, s * r)
    }).collect();
    wire(w, &way, thick, paint);
}
/// A box for parts so small that nobody sees whether their edges are rounded.
fn block(w: &mut Bench, mid: V, size: V, paint: Paint) {
    let half = size * 0.5;
    for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for s in [-1., 1.] {
            let of = |axis: V| axis * half.dot(axis);
            let (mid, u, v) = (mid + of(n) * s, of(u), of(v));
            let tint = flat(paint);
            leaf(w, paint.0, n * s, [(mid - u - v, tint), (mid + u - v, tint), (mid + u + v, tint), (mid - u + v, tint)]);
        }
    }
}
/// A leaf of metal or glass from its four corners in order, each with its own colour. Only
/// seen from the side that `towards` points to.
fn leaf(w: &mut Bench, skin: f32, towards: V, corners: [(V, [f32; 4]); 4]) {
    let mut q = corners.map(|(p, tint)| (w.at(p.0, p.1, p.2), tint));
    let mut n = cross(q[1].0 - q[0].0, q[3].0 - q[0].0).unit();
    if n.dot(w.way(towards.0, towards.1, towards.2)) < 0. {
        q.reverse();
        n = n * -1.;
    }
    let (mut low, mut high) = (q[0].0, q[0].0);
    for (p, _) in q {
        low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
        high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
    }
    w.b.round((low + high) * 0.5, high - low, skin, |batch| {
        for (p, tint) in q {
            batch.tint(tint);
            emit(batch, p, n);
        }
    });
}

/// A glowing tube along the front axis of the bench, with its caps and holders. The glass is
/// dark at both ends, where years of heat have burnt metal onto it.
fn tube(w: &mut Bench, u: f32, h: f32, lit: &Lit, old: f32) {
    const R: f32 = 0.0135;
    let end = LONG - 0.055;
    let burnt = 0.05 + 0.10 * old;
    let shine = |share: f32| if lit.works { lit.tint(TUBE * share, 0.62) } else { [0.42 * share.max(0.25), 0.42 * share.max(0.22), 0.40 * share.max(0.18), 3.3] };
    let at = |v: f32| V(u, h, v);
    hose(w, lit.skin(), &[
        (at(-end), R, shine(0.03)),
        (at(-end + burnt * 0.35), R, shine(0.22)),
        (at(-end + burnt), R, shine(0.85)),
        (at(-end + burnt + 0.12), R, shine(1.)),
        (at(end - burnt - 0.12), R, shine(1.)),
        (at(end - burnt * 0.8), R, shine(0.85)),
        (at(end - burnt * 0.3), R, shine(0.22)),
        (at(end), R, shine(0.03)),
    ], 8);
    for s in [-1., 1.] {
        w.drum(at(s * end), at(s * (end + 0.022)), (R * 1.04, R * 1.04), metal(0x9a9da0, 0.6), 8);
        block(w, V(u, h + 0.012, s * (end + 0.030)), V(0.026, 0.058, 0.018), plain(0xa9aaa4, 1.));
    }
}
/// Wires from the housing up to the ceiling, and the cable that feeds it: it goes up beside
/// one of them, never quite straight. `loose`: the wire on this side (-1 or 1) has snapped.
fn hung(w: &mut Bench, h: f32, out: f32, top: f32, loose: f32) {
    for s in [-1., 1.] {
        let v = s * out;
        w.drum(V(0., h, v), V(0., h + 0.035, v), (0.007, 0.005), SMALL, 5);
        w.drum(V(0., top - 0.012, v), V(0., top, v), (0.022, 0.022), SMALL, 8);
        if s == loose {
            // What is left of it, curled up.
            let curl: Vec<V> = (0..9).map(|i| {
                let t = i as f32 / 8.;
                V(0.05 * t * (t * 5.).sin(), top - 0.42 * t, v + 0.06 * t * (t * 4.).cos())
            }).collect();
            wire(w, &curl, 0.0024, WIRE);
        } else {
            wire(w, &[V(0., h + 0.03, v), V(0., top, v)], 0.0024, WIRE);
        }
    }
    let v = out - 0.10;
    let climb: Vec<V> = (0..=7).map(|i| {
        let t = i as f32 / 7.;
        let sway = (t * 3.1416).sin();
        V((w.dice(i + 40) - 0.5) * 0.030 * sway, h + (top - h) * t, v + (0.02 + 0.03 * w.dice(i + 60)) * sway)
    }).collect();
    wire(w, &climb, 0.0042, CABLE);
    w.drum(V(0., top - 0.032, v), V(0., top, v), (0.030, 0.042), plain(0x8f8f88, 1.1), 10);
}

/// A trough of bent sheet metal: a spine with the electrics, two wings that throw the light
/// down, and two tubes. White enamel inside, whatever colour somebody chose outside.
fn trough(w: &mut Bench, lit: &Lit, paint: Paint, second: bool) {
    let outside = flat(paint);
    w.board(V(0., 0.072, 0.), V(0.074, 0.052, LONG * 2.), 0.004, paint);
    // The wings from the spine down to the rim: across, height, how bright inside.
    const WING: [(f32, f32, f32); 4] = [(0.034, 0.046, 0.5), (0.075, 0.026, 1.25), (0.125, -0.004, 0.50), (0.165, -0.030, 0.20)];
    for s in [-1., 1.] {
        for pair in WING.windows(2) {
            let ((a, ha, la), (b, hb, lb)) = (pair[0], pair[1]);
            let corner = |u: f32, h: f32, v: f32, l: f32| (V(u * s, h, v), lit.tint(l, 0.30));
            leaf(w, lit.skin(), V(-s, -1., 0.), [corner(a, ha, -LONG, la * 0.8), corner(a, ha, LONG, la * 0.8), corner(b, hb, LONG, lb * 0.8), corner(b, hb, -LONG, lb * 0.8)]);
            let corner = |u: f32, h: f32, v: f32| (V((u + 0.002) * s, h + 0.003, v), outside);
            leaf(w, paint.0, V(s, 1., 0.), [corner(a, ha, -LONG), corner(a, ha, LONG), corner(b, hb, LONG), corner(b, hb, -LONG)]);
        }
        // The rim is folded over, and catches a line of light.
        wire(w, &[V(s * 0.1665, -0.030, -LONG), V(s * 0.1665, -0.030, LONG)], 0.0035, paint);
        // Both ends are closed.
        let v = s * LONG;
        let half = [(0.167, -0.032, 0.16), (0.036, 0.048, 0.5)];
        for (out, tint) in [(1., None), (-1., Some(()))] {
            let of = |l: f32| if tint.is_some() { lit.tint(l, 0.3) } else { outside };
            let kind = if tint.is_some() { lit.skin() } else { paint.0 };
            let (low, high) = (half[0], half[1]);
            let v = v + s * out * 0.002;
            leaf(w, kind, V(0., 0., s * out), [
                (V(-low.0, low.1, v), of(low.2)), (V(low.0, low.1, v), of(low.2)),
                (V(high.0, high.1, v), of(high.2)), (V(-high.0, high.1, v), of(high.2)),
            ]);
        }
    }
    let dead = Lit { works: false, ..*lit };
    tube(w, -0.055, 0.004, lit, w.dice(3));
    tube(w, 0.055, 0.004, if second { lit } else { &dead }, if second { w.dice(4) } else { 1. });
}

/// An office lamp: a flat box, open below, with a grille of white blades across it. From
/// the side one sees lit blades and no tube, and so nobody is dazzled at the desk.
fn grille(w: &mut Bench, lit: &Lit, paint: Paint, second: bool) {
    const HALF: f32 = 0.155;
    const LOW: f32 = -0.046;
    const HIGH: f32 = 0.052;
    let outside = flat(paint);
    // The lid, seen from above as a dull plate and from below as the brightest part.
    let lid = |h: f32, l: [f32; 4]| [(-HALF, -LONG), (HALF, -LONG), (HALF, LONG), (-HALF, LONG)].map(|(u, v)| (V(u, h, v), l));
    leaf(w, paint.0, Y, lid(HIGH + 0.003, outside));
    for (a, b, la, lb) in [(-HALF, -0.065, 0.45, 1.9), (-0.065, 0., 1.9, 1.0), (0., 0.065, 1.0, 1.9), (0.065, HALF, 1.9, 0.45)] {
        let of = |l: f32| lit.tint(l, 0.35);
        leaf(w, lit.skin(), Y * -1., [(V(a, HIGH, -LONG), of(la)), (V(b, HIGH, -LONG), of(lb)), (V(b, HIGH, LONG), of(lb)), (V(a, HIGH, LONG), of(la))]);
    }
    for s in [-1., 1.] {
        let side = |u: f32, inner: bool| {
            let of = |l: f32| if inner { lit.tint(l, 0.3) } else { outside };
            [(V(u, LOW, -LONG), of(0.20)), (V(u, LOW, LONG), of(0.20)), (V(u, HIGH, LONG), of(0.9)), (V(u, HIGH, -LONG), of(0.9))]
        };
        leaf(w, paint.0, V(s, 0., 0.), side(s * (HALF + 0.003), false));
        leaf(w, lit.skin(), V(-s, 0., 0.), side(s * HALF, true));
        wire(w, &[V(s * (HALF + 0.002), LOW, -LONG), V(s * (HALF + 0.002), LOW, LONG)], 0.003, paint);
        block(w, V(0., 0.003, s * (LONG + 0.004)), V(HALF * 2. + 0.012, 0.104, 0.009), paint);
    }
    // Blades: long ones between the tubes, short ones across.
    let mut blade = |a: V, b: V, n: V| {
        let (up, low) = (Y * 0.036, lit.tint(0.75, 0.3));
        let hot = lit.tint(3.2, 0.4);
        for s in [-1., 1.] {
            leaf(w, lit.skin(), n * s, [(a, low), (b, low), (b + up, hot), (a + up, hot)]);
        }
    };
    for u in [-0.105, 0., 0.105] {
        blade(V(u, LOW, -LONG), V(u, LOW, LONG), X);
    }
    for i in 0..15 {
        let v = (i as f32 - 7.) * 0.099;
        blade(V(-HALF, LOW, v), V(HALF, LOW, v), Z);
    }
    let dead = Lit { works: false, ..*lit };
    tube(w, -0.062, 0.022, lit, w.dice(3));
    tube(w, 0.062, 0.022, if second { lit } else { &dead }, 0.4);
}

/// The bulb of an ordinary lamp around the middle of the bench, its socket above it.
fn bulb(w: &mut Bench, lit: &Lit, r: f32) {
    let k = r / 0.032;
    let shape = [(0., -0.036), (0.016, -0.032), (0.028, -0.018), (0.032, 0.), (0.029, 0.016), (0.019, 0.036), (0.014, 0.048)].map(|(a, h)| (a * k, h * k));
    turned(w, O, &shape, 12, false, lit.skin(), &|i, _| lit.tint(BULB * [1., 1., 1., 0.95, 0.7, 0.4, 0.15][i], 0.55));
    w.drum(V(0., 0.046 * k, 0.), V(0., 0.10 * k.min(1.3), 0.), (0.018, 0.021), plain(0x17181a, 0.8), 12);
}
/// A shade of enamelled steel, white inside, with its bulb. `wide` is the radius of its rim.
/// `guard`: a wire cage below it, where somebody might swing a pipe.
fn shade(w: &mut Bench, lit: &Lit, wide: f32, paint: Paint, guard: bool) {
    let k = wide / 0.21;
    let shape = [(0.210, -0.052), (0.203, -0.030), (0.180, 0.018), (0.136, 0.064), (0.088, 0.094), (0.052, 0.112), (0.046, 0.150), (0.034, 0.172)].map(|(r, h)| (r * k, h * k));
    spun(w, &shape, 1, false, paint.0, &|_, _| flat(paint));
    let inner = shape.map(|(r, h)| (r - 0.003, h));
    spun(w, &inner[..6], 0, true, lit.skin(), &|i, _| lit.tint([0.20, 0.30, 0.55, 1.1, 1.8, 1.2][i], 0.25));
    lip(w, shape[0], shape[1], paint);
    w.drum(V(0., 0.165 * k, 0.), V(0., 0.165 * k + 0.045, 0.), (0.024, 0.014), SMALL, 12);
    bulb(w, lit, 0.032);
    if guard {
        for (r, h) in [(0.150, -0.105), (0.055, -0.140)] {
            hoop(w, h * k, r * k, 0.0022, WIRE);
        }
        for i in 0..6 {
            let (s, c) = (i as f32 * TAU / 6.).sin_cos();
            let bow = [(0.205, -0.054), (0.185, -0.082), (0.150, -0.105), (0.105, -0.127), (0.055, -0.140)];
            let bow = bow.map(|(r, h)| V(c * r * k, h * k, s * r * k));
            wire(w, &bow, 0.0022, WIRE);
        }
    }
}
/// The rim of a shade, rolled over a wire so that nobody cuts his fingers: from the inside at
/// `low` around the wire to the outside at `next`.
fn lip(w: &mut Bench, low: (f32, f32), next: (f32, f32), paint: Paint) {
    let r = 0.0036;
    let mut roll: Vec<(f32, f32)> = (0..=2).map(|i| {
        let (s, c) = (i as f32 / 2. * TAU * 0.62 - TAU * 0.46).sin_cos();
        (low.0 + r * c, low.1 + r * s)
    }).collect();
    roll.push(next);
    turned(w, O, &roll, SIDES, false, paint.0, &|_, _| flat(paint));
}
/// The cable of a hanging lamp from height `h` up to the ceiling, with the cup that hides
/// the connection. `stiff`: it hangs from a pipe instead.
fn pendant(w: &mut Bench, h: f32, top: f32, stiff: bool) {
    if stiff {
        w.drum(V(0., h, 0.), V(0., top, 0.), (0.0105, 0.0105), metal(0x565b5e, 1.), 9);
        w.drum(V(0., top - 0.05, 0.), V(0., top, 0.), (0.026, 0.040), metal(0x565b5e, 1.), 12);
        return;
    }
    let n = 6;
    let way: Vec<V> = (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        let sway = (t * 3.1416).sin();
        V((w.dice(i + 20) - 0.5) * 0.012 * sway, h + (top - h) * t, (w.dice(i + 30) - 0.5) * 0.012 * sway)
    }).collect();
    wire(w, &way, 0.0042, CABLE);
    w.drum(V(0., top - 0.045, 0.), V(0., top, 0.), (0.018, 0.046), plain(0x24272a, 1.), 12);
}
/// For rooms where somebody paid for the lamps: a dark bell of spun metal, brass inside,
/// with a ball of milk glass in it.
fn bell(w: &mut Bench, lit: &Lit, wide: f32, outside: Paint) {
    let k = wide / 0.26;
    let shape = [(0.260, -0.040), (0.252, -0.026), (0.215, 0.010), (0.150, 0.046), (0.088, 0.086), (0.052, 0.140), (0.034, 0.215), (0.022, 0.300)].map(|(r, h)| (r * k, h * k));
    spun(w, &shape, 1, false, outside.0, &|_, _| flat(outside));
    let inner = shape.map(|(r, h)| (r - 0.003, h));
    let brass = Lit { hue: V(lit.hue.0, lit.hue.1 * 0.72, lit.hue.2 * 0.40), ..*lit };
    spun(w, &inner[..6], 0, true, lit.skin(), &|i, _| brass.tint([0.13, 0.20, 0.42, 0.95, 1.6, 1.0][i], 0.08));
    lip(w, shape[0], shape[1], metal(0x7a5f34, 0.45));
    let r = 0.052 * k;
    let ball: Vec<(f32, f32)> = (0..=9).map(|i| {
        let a = i as f32 / 9. * TAU * 0.5 - TAU * 0.25;
        (r * a.cos(), r * a.sin())
    }).collect();
    turned(w, V(0., 0.004, 0.), &ball, 20, false, lit.skin(), &|i, _| lit.tint(11. * [0.9, 0.95, 1., 1., 0.97, 0.9, 0.75, 0.55, 0.4, 0.3][i], 0.5));
    w.drum(V(0., 0.290 * k, 0.), V(0., 0.290 * k + 0.05, 0.), (0.021, 0.010), metal(0x7a5f34, 0.45), 12);
}
/// A lamp for bad weather, screwed to a wall or a ceiling: thick glass on a cast foot, and
/// a cage over it. The upright axis of the bench points out of the wall. Dirt and dead
/// insects gather in the lower part of the glass.
fn bulkhead(w: &mut Bench, lit: &Lit, wide: f32) {
    let k = wide / 0.10;
    let cast = plain(0x2c3331, 1.);
    let foot = [(0.122, 0.), (0.121, 0.022), (0.094, 0.038)].map(|(r, h)| (r * k, h * k));
    turned(w, O, &foot, 26, false, cast.0, &|_, _| flat(cast));
    let glass = [(0.090, 0.036), (0.089, 0.062), (0.074, 0.088), (0.044, 0.102), (0., 0.106)].map(|(r, h)| (r * k, h * k));
    turned(w, O, &glass, 26, false, lit.skin(), &|i, out| {
        let dirt = 1. - 0.72 * (-out.1).max(0.).powi(2) * [1., 0.9, 0.55, 0.2, 0.][i];
        lit.tint([2.6, 4.2, 6.5, 8.5, 9.][i] * dirt, 0.42 * dirt)
    });
    for i in 0..3 {
        let (s, c) = (i as f32 * TAU / 6. + 0.26).sin_cos();
        let bow: Vec<V> = (0..=6).map(|j| {
            let (up, out) = (j as f32 / 6. * TAU * 0.5).sin_cos();
            V(c * out * 0.108, 0.026 + 0.098 * up.powf(0.7), s * out * 0.108) * k
        }).collect();
        wire(w, &bow, 0.0032, SMALL);
    }
    hoop(w, 0.078 * k, 0.099 * k, 0.0032, SMALL);
}
/// A flat floodlight with cooling fins, for the front of the tower. The bench stands on
/// what it is screwed to, its axis points to where the light goes.
fn flood(w: &mut Bench, lit: &Lit) {
    let body = metal(0x23282d, 1.);
    w.board(V(0., 0.055, 0.), V(0.42, 0.045, 0.28), 0.006, body);
    for i in 0..11 {
        block(w, V((i as f32 - 5.) * 0.036, 0.022, 0.), V(0.005, 0.03, 0.26), body);
    }
    let (u, v) = (0.180, 0.112);
    // Rows of diodes behind a sheet of glass: brighter in the middle than at the frame.
    for i in 0..4 {
        let (a, b) = (-u + u * 0.5 * i as f32 + 0.004, -u + u * 0.5 * (i + 1) as f32 - 0.004);
        for (z0, z1, l0, l1) in [(-v, 0., 5., 13.), (0., v, 13., 5.)] {
            let of = |l: f32| lit.tint(l, 0.55);
            leaf(w, lit.skin(), Y, [(V(a, 0.079, z0), of(l0)), (V(b, 0.079, z0), of(l0)), (V(b, 0.079, z1), of(l1)), (V(a, 0.079, z1), of(l1))]);
        }
    }
    for s in [-1., 1.] {
        w.board(V(s * 0.224, 0.028, 0.), V(0.010, 0.056, 0.05), 0.003, SMALL);
    }
}
/// A paper lantern with its ribs.
fn lantern(w: &mut Bench, lit: &Lit, r: f32) {
    let rows = 14;
    let shape: Vec<(f32, f32)> = (0..=rows).map(|i| {
        let a = (i as f32 / rows as f32 - 0.5) * 2.62;
        // Every second line is a hoop, and the paper sinks in a little between them.
        (r * a.cos() * if i % 2 == 0 { 1. } else { 0.965 }, r * 0.86 * a.sin())
    }).collect();
    turned(w, O, &shape, 30, false, lit.skin(), &|i, _| {
        let mid = 1. - (i as f32 / rows as f32 - 0.42).abs() * 1.5;
        lit.tint(1.5 * mid.max(0.12) * if i % 2 == 0 { 0.62 } else { 1. }, 0.08)
    });
    for s in [-1., 1.] {
        w.drum(V(0., s * r * 0.83, 0.), V(0., s * (r * 0.83 + 0.022), 0.), (r * 0.30, r * 0.30), plain(0x17110e, 0.9), 14);
    }
}

/// How far it is to the first solid thing in one of the six main directions.
fn gap(l: &Level, p: V, d: V, far: f32) -> Option<f32> {
    let mut best = far;
    let mut found = false;
    for b in l.w.iter().filter(|b| b.kind.floor() && b.kind != Kind::Glass) {
        let to = b.p - p;
        // Next to the line, or behind.
        let side = |axis: V| axis.dot(d) != 0. || to.dot(axis).abs() < b.h.dot(axis);
        let from = to.dot(d) - b.h.dot(d.abs());
        if side(X) && side(Y) && side(Z) && from > -0.02 && from < best {
            (best, found) = (from.max(0.), true);
        }
    }
    found.then_some(best)
}

/// What a shade looks like outside, by where it hangs.
fn enamel(p: V, dice: f32) -> Paint {
    let any = |list: &[u32]| list[(dice * list.len() as f32) as usize % list.len()];
    metal(
        match level().zones.iter().find(|z| z.holds(p)).map_or("", |z| z.name) {
            "MERIDIAN STATION" | "MAINTENANCE" => 0x1f3a30,
            "GENERATOR HALL" | "SERVICE LOBBY" => 0x4a5257,
            "PUMP HALL" | "LOADING DOCK" | "VALVE LANE" => 0x3c4a35,
            _ => any(&[0x1f3a30, 0x2a2d30, 0x5a1f18, 0x23384a, 0x77715f]),
        },
        0.75,
    )
}

/// Hang up every lamp of the level. Broken ones hang there too, dark and crooked.
/// `ceiling` finds what a cable ends at.
pub(super) fn hang(b: &mut Builder, l: &Level, ceiling: fn(&Level, V) -> f32) {
    let live = l.lamps.iter().map(|lamp| (lamp, true));
    // Fires are drawn in hearth.rs, the signals of cars in plumes.rs, and some rooms build the
    // housings of their lamps themselves.
    let live = live.filter(|(lamp, _)| lamp.flicker >= 0. && !unseen(lamp) && !looks::houses(lamp));
    for (lamp, works) in live.chain(l.dead.iter().map(|lamp| (lamp, false))) {
        let (p, lit) = (lamp.p, Lit::new(lamp, works));
        let top = ceiling(l, p) - p.1;
        match lamp.form {
            Form::Tube => tubes(b, lamp, &lit, top),
            Form::Shade => shaded(b, lamp, &lit, top),
            Form::Bulb => bare(b, l, lamp, &lit),
            Form::Glow | Form::Hood => {}
        }
    }
    // Lamps on a wire: from where to where it is stretched. A mast at the edge of the
    // platform holds the end that has no house.
    for (from, to, mast) in [
        (V(-20.72, 5.55, 15.2), V(-30.8, 5.25, 16.6), 5.4),
        (V(-20.72, 5.50, -12.7), V(-30.8, 5.25, -11.4), 5.4),
        (V(-18.12, 5.55, -41.3), V(-30.8, 5.25, -42.6), 5.4),
        (V(-18.12, 5.60, -61.2), V(-30.8, 5.25, -62.7), 5.4),
        (V(-18.05, 29.3, -38.), V(18.05, 29.3, -38.), 4.45),
        (V(-11., 29.1, -56.), V(-18.05, 28.9, -56.), 4.05),
        (V(11., 29.1, -54.), V(18.05, 28.9, -54.), 4.05),
        (V(-6.3, 7.6, -9.1), V(2.2, 7.3, -7.7), 3.4),
        (V(13.5, 7.7, -14.4), V(19.9, 7.4, -14.4), 0.),
        (V(53.2, 23.3, -36.2), V(58.8, 23.3, -36.2), 0.),
    ] {
        stretched(b, l, from, to, mast);
    }
}
fn tubes(b: &mut Builder, lamp: &level::Lamp, lit: &Lit, top: f32) {
    let along = lamps::tube(lamp).unwrap();
    let mut w = Bench::new(b, lamp.p, if along.0 > 0. { 90. } else { 0. });
    let (second, office) = (w.dice(1) > 0.16, lamp.circuit == Circuit::Offices);
    let paint = match lamp.circuit {
        Circuit::Offices => metal(0x8b8e8c, 1.),
        Circuit::Labs => metal(0x9aa1a3, 0.9),
        Circuit::Lobby => metal(0x22272c, 0.8),
        _ => metal(0x59625f, 1.),
    };
    // Right above a mirror or under a low ceiling it is screwed on, further down it hangs.
    if !lit.works {
        // One wire has snapped, and the housing hangs from the other.
        let side = if w.dice(2) > 0.5 { 1. } else { -1. };
        let tilt = 11f32;
        let drop = tilt.to_radians().sin() * 0.54;
        hung(&mut w, 0.10, 0.54, top, side);
        let mut w = w.part(V(0., -drop, 0.), 0., -side * tilt);
        if office { grille(&mut w, lit, paint, false) } else { trough(&mut w, lit, paint, false) }
        return;
    }
    hung(&mut w, 0.09, 0.54, top, 0.);
    if office { grille(&mut w, lit, paint, second) } else { trough(&mut w, lit, paint, second) }
}
fn shaded(b: &mut Builder, lamp: &level::Lamp, lit: &Lit, top: f32) {
    let mut w = Bench::new(b, lamp.p, 0.);
    // Nobody hung them all in the same week: cables are not equally straight, and a dead one
    // has been hit by something.
    let lean = if lit.works { 1.5 } else { 17. };
    let (turn, tilt) = (w.dice(5) * 360., (0.4 + 0.6 * w.dice(6)) * lean);
    match lamp.circuit {
        Circuit::Garden | Circuit::Penthouse => {
            pendant(&mut w, 0.33, top, false);
            let coat = if lamp.circuit == Circuit::Garden { metal(0x1b2420, 0.6) } else { metal(0x17181a, 0.5) };
            bell(&mut w.part(O, turn, tilt * 0.5), lit, if lamp.circuit == Circuit::Garden { 0.29 } else { 0.25 }, coat);
        }
        _ => {
            let place = level().zones.iter().find(|z| z.holds(lamp.p)).map_or("", |z| z.name);
            let hall = matches!(place, "GENERATOR HALL" | "PUMP HALL");
            let works = matches!(place, "MERIDIAN STATION" | "MAINTENANCE" | "GENERATOR HALL" | "SERVICE LOBBY" | "PUMP HALL" | "LOADING DOCK");
            pendant(&mut w, 0.21, top, hall && lit.works);
            let paint = enamel(lamp.p, w.dice(7));
            shade(&mut w.part(O, turn, tilt), lit, if hall { 0.27 } else { 0.20 }, paint, works);
        }
    }
}
/// What a lamp that shines to all sides is fixed to, and how far away that is.
enum Mount {
    /// A floodlight below the canopy of the tower.
    Flood(f32),
    /// The large lamp at the top of the atrium.
    Crown(f32),
    /// A paper lantern below the roof of the bridge to Lethe House.
    Lantern(f32),
    Ceiling(f32),
    /// Right on a wall, in this direction.
    Wall(V, f32),
    /// On an arm from the wall.
    Arm(V, f32),
    Cable(f32),
    Pole(f32),
    /// Below a cable between two houses (`stretched`).
    Wire,
}
fn mount(l: &Level, lamp: &level::Lamp) -> Mount {
    let p = lamp.p;
    let above = gap(l, p, Y, 1.6);
    if lamp.power > 1. {
        return if p.1 < 8. { Mount::Flood(above.unwrap_or(0.16)) } else { Mount::Crown(above.unwrap_or(0.58)) };
    }
    if (p.1 - 2.7).abs() < 0.01 && p.0 > 34. && p.0 < 43. {
        return Mount::Lantern(above.unwrap_or(0.4));
    }
    if let Some(up) = above.filter(|up| *up < 0.35) {
        return Mount::Ceiling(up);
    }
    let side = [X, X * -1., Z, Z * -1.].into_iter().filter_map(|d| gap(l, p, d, 1.05).map(|far| (d, far)));
    match side.min_by(|a, b| a.1.total_cmp(&b.1)) {
        Some((to, far)) if far < 0.42 => return Mount::Wall(to, far),
        Some((to, far)) => return Mount::Arm(to, far),
        None => {}
    }
    if let Some(up) = above {
        return Mount::Cable(up);
    }
    gap(l, p, Y * -1., 1.8).map_or(Mount::Wire, Mount::Pole)
}
/// Does a lamp that the level lets shine to all sides hang in a shade that is open only below?
pub(super) fn hooded(l: &Level, lamp: &level::Lamp) -> bool {
    if lamp.form != Form::Bulb || lamp.flicker < 0. || unseen(lamp) || looks::houses(lamp) {
        return false;
    }
    match mount(l, lamp) {
        Mount::Flood(_) | Mount::Arm(..) | Mount::Wire => true,
        Mount::Cable(_) => !bare_bulb(lamp.p),
        Mount::Crown(_) | Mount::Lantern(_) | Mount::Ceiling(_) | Mount::Wall(..) | Mount::Pole(_) => false,
    }
}
/// In the wash room and in the passage a bulb in its socket has to do.
fn bare_bulb(p: V) -> bool {
    p.1 < 3.5 && p.0 < -9.
}
/// Where the glass of a lamp is. The light of one on a wall comes from a point in front of it,
/// or it would only graze the wall. The haze around it (murk.rs) begins at the glass.
pub(super) fn glass(l: &Level, lamp: &level::Lamp) -> V {
    let p = lamp.p;
    if lamp.form != Form::Bulb || lamp.flicker < 0. || unseen(lamp) {
        return p;
    }
    if let Some(glass) = looks::under::seat(lamp) {
        return glass;
    }
    match mount(l, lamp) {
        Mount::Flood(up) | Mount::Ceiling(up) => p + Y * (up - 0.12).max(0.),
        Mount::Wall(to, far) => p + to * (far - 0.12).max(0.),
        _ => p,
    }
}
fn bare(b: &mut Builder, l: &Level, lamp: &level::Lamp, lit: &Lit) {
    let p = lamp.p;
    let paint = enamel(p, Bench::new(b, p, 0.).dice(7));
    match mount(l, lamp) {
        Mount::Flood(up) => flood(&mut Bench::new(b, p + Y * up, 0.).part(O, 0., 180.), lit),
        Mount::Crown(up) => crown(b, lamp, lit, up),
        Mount::Lantern(up) => {
            let mut w = Bench::new(b, p, 0.);
            pendant(&mut w, 0.17, up, false);
            lantern(&mut w, lit, 0.17);
        }
        Mount::Ceiling(up) => bulkhead(&mut Bench::new(b, p + Y * up, 0.).part(O, 0., 180.), lit, 0.11),
        Mount::Wall(to, far) => {
            let mut w = Bench::new(b, p + to * far, (-to.0).atan2(-to.2).to_degrees());
            // The pipe with its wires goes up the wall to a box.
            let long = (gap(l, p, Y, 1.6).unwrap_or(1.2) - 0.05).clamp(0.35, 1.15);
            wire(&mut w, &[V(0., 0.10, 0.014), V(0., long, 0.014)], 0.009, SMALL);
            for h in [0.24, long - 0.12] {
                block(&mut w, V(0., h, 0.010), V(0.045, 0.014, 0.022), SMALL);
            }
            w.board(V(0., long + 0.04, 0.022), V(0.085, 0.085, 0.042), 0.006, plain(0x3b403d, 1.));
            bulkhead(&mut w.part(O, 0., -90.), lit, 0.105);
        }
        Mount::Arm(to, far) => {
            let mut w = Bench::new(b, p + to * far, (-to.0).atan2(-to.2).to_degrees());
            // A swan's neck: straight out of the wall, up, over, and down into the shade.
            let mut neck = vec![V(0., 0.24, 0.), V(0., 0.24, 0.05)];
            neck.extend((0..=10).map(|i| {
                let (s, c) = (i as f32 / 10. * TAU * 0.5).sin_cos();
                let mid = 0.05 + (far - 0.05) * 0.5;
                V(0., 0.24 + 0.17 * s, mid - (far - 0.05) * 0.5 * c)
            }));
            neck.push(V(0., 0.17, far));
            wire(&mut w, &neck, 0.0115, SMALL);
            w.drum(V(0., 0.24, 0.), V(0., 0.24, 0.016), (0.052, 0.046), SMALL, 14);
            shade(&mut w.part(V(0., 0., far), 0., 0.), lit, 0.18, paint, false);
        }
        Mount::Cable(up) => {
            let mut w = Bench::new(b, p, 0.);
            pendant(&mut w, 0.10, up, false);
            if bare_bulb(p) {
                bulb(&mut w, lit, 0.034);
            } else {
                shade(&mut w, lit, 0.17, paint, false);
            }
        }
        Mount::Pole(down) => {
            let mut w = Bench::new(b, p, 0.);
            w.drum(V(0., -down, 0.), V(0., -0.05, 0.), (0.028, 0.021), SMALL, 10);
            w.drum(V(0., -down, 0.), V(0., -down + 0.02, 0.), (0.075, 0.070), SMALL, 14);
            bulkhead(&mut w.part(V(0., -0.05, 0.), 0., 0.), lit, 0.085);
        }
        Mount::Wire => {
            let mut w = Bench::new(b, p, 0.);
            w.drum(V(0., 0.21, 0.), V(0., 0.30, 0.), (0.012, 0.012), SMALL, 9);
            shade(&mut w, lit, 0.22, paint, false);
        }
    }
}
/// A steel cable between two points, with the lamps that happen to be below it. `mast` is
/// the height of the pole at its second end; without one it ends at a wall.
fn stretched(b: &mut Builder, l: &Level, from: V, to: V, mast: f32) {
    let below: Vec<(f32, V)> = l
        .lamps
        .iter()
        .filter(|k| k.form == Form::Bulb && !unseen(k))
        .filter_map(|k| {
            let t = (k.p - from).flat().dot((to - from).flat()) / (to - from).flat().dot((to - from).flat());
            let on = from + (to - from) * t;
            ((0.02..0.98).contains(&t) && (on - k.p).flat().len() < 0.25 && (on.1 - k.p.1).abs() < 2.5).then_some((t, k.p))
        })
        .collect();
    let long = (to - from).len();
    let mut w = Bench::new(b, O, 0.);
    // It is as low as the lamp's hook wherever a lamp hangs, and sags a little between.
    let mut points = vec![(0., from)];
    points.extend(below.iter().map(|(t, p)| (*t, V(p.0, p.1 + 0.30, p.2))));
    points.push((1., to));
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut line = Vec::new();
    for pair in points.windows(2) {
        let ((a, p), (b, q)) = (pair[0], pair[1]);
        let n = ((q - p).len() / 0.8).ceil().max(2.) as i32;
        let sag = 0.006 * long * (b - a);
        line.extend((0..n).map(|i| {
            let t = i as f32 / n as f32;
            p.mix(q, t) - Y * (sag * 4. * t * (1. - t))
        }));
    }
    line.push(to);
    wire(&mut w, &line, 0.0045, WIRE);
    // The cable with the power is tied to it, and hangs through between the ties.
    let mut feed: Vec<V> = Vec::new();
    for pair in line.windows(2) {
        feed.push(pair[0] - Y * 0.012);
        feed.push(pair[0].mix(pair[1], 0.5) - Y * (0.045 + 0.03 * chance((pair[0].0 * 91.) as i32 as u32)));
    }
    feed.push(to - Y * 0.012);
    wire(&mut w, &feed, 0.0055, CABLE);
    for (end, inward) in [(from, to - from), (to, from - to)] {
        let d = inward.unit();
        // A turnbuckle at each end.
        w.drum(end + d * 0.10, end + d * 0.34, (0.011, 0.011), SMALL, 8);
        w.drum(end - d * 0.01, end + d * 0.03, (0.035, 0.030), SMALL, 10);
    }
    if mast > 0. {
        let foot = V(to.0, to.1 + 0.12 - mast, to.2);
        w.drum(foot, V(to.0, to.1 + 0.12, to.2), (0.055, 0.036), metal(0x2d3236, 1.), 14);
        w.drum(foot, foot + Y * 0.03, (0.13, 0.125), metal(0x2d3236, 1.), 16);
    }
}
/// Emergency lights by the doors of the tower and of the cellars. They come last, when everything
/// else hangs on the walls, and take what is left: above the door if that can be seen from the
/// room, else next to it.
pub(super) fn spares(b: &mut Builder, l: &Level) {
    let mut done: Vec<V> = Vec::new();
    for d in &l.doors {
        let door = d.shut;
        // Nobody hangs a grey box into the home of the director.
        let other = matches!(d.circuit, Circuit::Street | Circuit::Homes | Circuit::Penthouse) || matches!(d.lock, Lock::Cell | Lock::Shaft);
        // Two leaves side by side share one.
        if other || door.kind != Kind::Door || done.iter().any(|p| (*p - door.p).len() < 2.8) {
            continue;
        }
        let (along, out) = if door.h.0 > door.h.2 { (X, Z) } else { (Z, X) };
        // The side with more room in front is where people stand and look for the way out.
        let room = |out: V| gap(l, door.p + out * 0.5, out, 40.).unwrap_or(40.);
        let out = if room(out) >= room(out * -1.) { out } else { out * -1. };
        let (wide, foot) = (door.h.dot(along), Y * -door.h.1);
        let places = [out, out * -1.].into_iter().flat_map(|out| {
            [(0., door.h.1 * 2. + 0.30), (wide + 0.44, 2.28), (-wide - 0.44, 2.28)].map(|(u, h)| (door.p + foot + along * u + Y * h, out))
        });
        let found = places.filter_map(|(p, out)| free(b, l, p, door.p.1 - door.h.1, (along, out)).map(|p| (p, out))).next();
        if let Some((p, out)) = found {
            done.push(door.p);
            spare(&mut Bench::new(b, p, out.0.atan2(out.2).to_degrees()));
        }
    }
}
/// Is there a bare piece of wall behind `p`, large enough for an emergency light, and can it be
/// seen? Then this is the place on it.
fn free(b: &Builder, l: &Level, p: V, floor: f32, (along, out): (V, V)) -> Option<V> {
    let far = gap(l, p + out, out * -1., 1.3)?;
    let back = p + out * (1. - far);
    let even = [-0.22, 0.22].iter().all(|u| [-0.12, 0.20].iter().all(|h| {
        gap(l, p + out + along * *u + Y * *h, out * -1., 1.3).is_some_and(|other| (other - far).abs() < 0.005)
    }));
    let open = [-0.10, 0.18].iter().all(|h| gap(l, back + out * 0.02 + Y * *h, out, 0.6).is_none());
    // Somebody who stands in front of the door has to see it, past ducts and beams.
    let eye = V(back.0, floor + 1.62, back.2) + out * 2.8;
    let seen = (1..=20).all(|i| {
        let q = (back + out * 0.12).mix(eye, i as f32 / 20.);
        !l.built().iter().any(|s| s.kind != Kind::Glass && (q - s.p).abs().0 < s.h.0 && (q - s.p).abs().1 < s.h.1 && (q - s.p).abs().2 < s.h.2)
    });
    let alone = l.lamps.iter().chain(&l.dead).all(|lamp| (lamp.p - back).len() > 0.9);
    if !(even && open && seen && alone && fittings::shelter(back + out * 0.4) > 0.5) {
        return None;
    }
    // Nothing that has been built so far may touch it: signs, notices, cables, frames.
    let (mid, half) = (back + Y * 0.04 + out * 0.09, along.abs() * 0.19 + Y * 0.14 + out.abs() * 0.087);
    let hit = |low: V, high: V| {
        let off = (low + high) * 0.5 - mid;
        let both = (high - low) * 0.5 + half;
        off.0.abs() < both.0 && off.1.abs() < both.1 && off.2.abs() < both.2
    };
    let taken = b.busy.iter().any(|s| hit(s.p - s.h, s.p + s.h))
        || b.cells.values().filter(|c| hit(c.low, c.high)).any(|c| {
            (0..c.batch.count() / 4).any(|face| {
                let q = [0, 1, 2, 3].map(|i| c.batch.place(face * 4 + i));
                let low = q.iter().fold(q[0], |a, p| V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2)));
                let high = q.iter().fold(q[0], |a, p| V(a.0.max(p.0), a.1.max(p.1), a.2.max(p.2)));
                hit(low, high)
            })
        });
    (!taken).then_some(back)
}
/// An emergency light: a box with a battery, two small lamps on top that can be turned, a diode
/// that says it is charged, and the button somebody has to press once a year. The batteries here
/// are as old as the paint, so when the power fails they glow more than they shine.
fn spare(w: &mut Bench) {
    let old = w.dice(3);
    let shell = plain([0x7d796b, 0x6f6e66, 0x858276][(old * 2.99) as usize], 0.75);
    w.board(V(0., 0., 0.034), V(0.33, 0.135, 0.068), 0.007, shell);
    // The lid, held by two screws, and a sticker with dates that nobody has filled in since.
    let dark = plain(0x23231f, 1.);
    for h in [-0.045, 0.045] {
        block(w, V(0., h, 0.0685), V(0.30, 0.0018, 0.001), dark);
    }
    for u in [-0.150, 0.150] {
        w.drum(V(u, 0., 0.067), V(u, 0., 0.0695), (0.0045, 0.0045), SMALL, 6);
    }
    block(w, V(-0.075, 0.002, 0.0686), V(0.090, 0.052, 0.0008), plain(0x9a9684, 1.));
    for (h, long) in [(0.017, 0.074), (0.006, 0.066), (-0.005, 0.070), (-0.016, 0.040)] {
        block(w, V(-0.112 + long * 0.5, h, 0.0692), V(long, 0.0030, 0.0006), dark);
    }
    w.drum(V(0.095, -0.020, 0.067), V(0.095, -0.020, 0.072), (0.0065, 0.0060), plain(0x5a1f18, 0.8), 8);
    // Charged. One in five no longer says so.
    let diode = if old * 7.3 % 1. > 0.2 { Paint(skin::GLOW, 0x3dff7a, 1.) } else { dark };
    block(w, V(0.095, 0.018, 0.0695), V(0.010, 0.010, 0.004), diode);
    // Its cable goes into the wall right below.
    wire(w, &[V(0.10, -0.066, 0.02), V(0.103, -0.085, 0.012), V(0.103, -0.088, 0.)], 0.0035, CABLE);
    for s in [-1., 1.] {
        let u = s * 0.105;
        w.drum(V(u, 0.066, 0.036), V(u, 0.088, 0.036), (0.013, 0.010), dark, 8);
        // Somebody has bumped into one of them with a ladder.
        let (aside, down) = (s * 24. + 26. * (w.dice(11) - 0.5), 112. + 22. * w.dice(12 + s as i32));
        let mut head = w.part(V(u, 0.118, 0.030), aside, -down);
        let cup = [(0.010, -0.024), (0.030, -0.018), (0.041, -0.002), (0.045, 0.022), (0.045, 0.030), (0.040, 0.031)];
        turned(&mut head, O, &cup, 18, false, shell.0, &|_, _| flat(shell));
        // A dented reflector, and in its middle the small glass with the bulb behind it.
        let mirror = metal([0x6a6d6e, 0x54575a, 0x7a7a74][(old * 5.3 % 1. * 2.99) as usize], 0.45);
        turned(&mut head, O, &[(0.040, 0.031), (0.030, 0.021), (0.019, 0.017)], 18, false, mirror.0, &|_, _| flat(mirror));
        let glass = [(0.019, 0.016), (0.017, 0.024), (0.010, 0.029), (0., 0.031)];
        turned(&mut head, O, &glass, 12, false, skin::GLOW, &|i, _| {
            let [r, g, b] = [[1.0, 0.60, 0.28], [1.5, 1.0, 0.55], [2.1, 1.7, 1.1], [2.3, 1.9, 1.3]][i];
            [r, g, b, 10. + SPARE]
        });
    }
}
/// The lamp above the Memory Tree: three rings of lit glass, one inside the other, hung
/// from the glass ceiling of the atrium.
fn crown(b: &mut Builder, lamp: &level::Lamp, lit: &Lit, up: f32) {
    let mut w = Bench::new(b, lamp.p, 20.);
    let frame = metal(0x2a2f34, 0.6);
    for (r, h, l) in [(1.15, 0.02, 5.5), (0.80, -0.16, 6.5), (0.45, -0.32, 7.5)] {
        // A box section of metal, open below, with the light in it.
        let ring = [(r - 0.045, h + 0.05), (r - 0.045, h), (r - 0.036, h)];
        turned(&mut w, O, &ring, 48, true, frame.0, &|_, _| flat(frame));
        let ring = [(r + 0.036, h), (r + 0.045, h), (r + 0.045, h + 0.05), (r - 0.045, h + 0.052)];
        turned(&mut w, O, &ring, 48, false, frame.0, &|_, _| flat(frame));
        turned(&mut w, O, &[(r - 0.036, h + 0.004), (r, h - 0.006), (r + 0.036, h + 0.004)], 48, false, lit.skin(), &|i, _| lit.tint([l * 0.5, l, l * 0.5][i], 0.4));
        for k in 0..3 {
            let (s, c) = (k as f32 * TAU / 3. + r).sin_cos();
            wire(&mut w, &[V(c * r, h + 0.05, s * r), V(c * r * 0.35, up, s * r * 0.35)], 0.003, WIRE);
        }
    }
    w.drum(V(0., up - 0.03, 0.), V(0., up, 0.), (0.46, 0.46), frame, 30);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything a lamp is made of, in a builder of its own.
    fn built() -> Builder {
        let mut b = Builder::default();
        hang(&mut b, level(), |_, p| p.1 + 1.55);
        b
    }
    #[test]
    fn every_lamp_has_a_glass_that_knows_its_light() {
        let b = built();
        // Some rooms bring lamps of their own shape, and their tests look after those.
        for l in level().lamps.iter().filter(|l| l.flicker >= 0. && l.form != Form::Glow && !unseen(l) && !looks::houses(l)) {
            let c = lamps::light(l);
            let full = 10. + c.0.max(c.1).max(c.2);
            let near = b.cells.values().any(|cell| {
                (0..cell.batch.count()).any(|i| {
                    let (p, tint) = cell.batch.corner(i);
                    (p - l.p).len() < lampglass_reach() && (tint[3] - full).abs() < 0.02
                })
            });
            assert!(near, "a lamp without a glass at {:?}", l.p);
        }
    }
    #[test]
    fn no_light_comes_through_the_seam_of_a_shade() {
        let mut b = Builder::default();
        let shape = [(0.21, -0.05), (0.20, -0.03), (0.18, 0.02), (0.14, 0.06), (0.09, 0.09), (0.05, 0.11)];
        for inside in [false, true] {
            spun(&mut Bench::new(&mut b, O, 0.), &shape, 0, inside, skin::PLASTER, &|_, _| [1.; 4]);
        }
        // Every edge between two faces is used once in each direction. Only the rim and the
        // neck are open.
        let round = |p: V| ((p.0 * 1e5).round() as i32, (p.1 * 1e5).round() as i32, (p.2 * 1e5).round() as i32);
        let mut edges = std::collections::HashMap::new();
        for cell in b.cells.values() {
            for face in 0..cell.batch.count() / 4 {
                for i in 0..4 {
                    let at = |i: usize| round(cell.batch.corner(face * 4 + i % 4).0);
                    if at(i) != at(i + 1) {
                        *edges.entry((at(i), at(i + 1))).or_insert(0) += 1;
                    }
                }
            }
        }
        let ends = [shape[0].1, shape[5].1].map(|h| (h * 1e5).round() as i32);
        let open = edges.iter().filter(|((a, b), n)| edges.get(&(*b, *a)) != Some(n) && !(a.1 == b.1 && ends.contains(&a.1)));
        assert_eq!(open.count(), 0, "a gap in the shade");
        assert!(edges.len() > 500);
    }
    #[test]
    fn emergency_lights_hang_by_the_doors_of_every_storey_and_in_front_of_nothing() {
        let l = level();
        let b = fittings::scenery(l);
        // The small bulb in the middle of every glass says where they are.
        let mut all: Vec<V> = Vec::new();
        for c in b.cells.values() {
            for (p, _) in (0..c.batch.count()).map(|i| c.batch.corner(i)).filter(|(_, tint)| tint[3] > SPARE) {
                if all.iter().all(|q| (*q - p).len() > 0.6) {
                    all.push(p);
                }
            }
        }
        assert!((20..=60).contains(&all.len()), "{} of them", all.len());
        for y in [-6., 0.3, 5., 10., 15., 20.] {
            assert!(all.iter().any(|p| p.1 > y + 2. && p.1 < y + 3.5), "none on the storey at {y}");
        }
        for s in &b.busy {
            let near = |p: &&V| (**p - s.p).abs().0 < s.h.0 && (**p - s.p).abs().1 < s.h.1 && (**p - s.p).abs().2 < s.h.2;
            assert!(!all.iter().any(|p| near(&p)), "in front of a sign at {:?}", s.p);
        }
        // The shader has to tell them from all other lamps.
        let most = l.lamps.iter().map(lamps::light).map(|c| c.0.max(c.1).max(c.2)).fold(0., f32::max);
        assert!(most < 400. && SPARE > 500. && include_str!("lampglass.glsl").contains("full>500."));
    }
    /// How far from the middle of a lamp its glass may be: the number in lampglass.glsl.
    fn lampglass_reach() -> f32 {
        let text = include_str!("lampglass.glsl");
        let at = text.find("#define GLASS ").expect("GLASS") + 14;
        text[at..].split_whitespace().next().unwrap().parse().unwrap()
    }
}

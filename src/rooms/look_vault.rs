//! The terrace in front of the tower, and the vault: where people sell what they remember, and
//! where a few of them come back to look for it.
//!
//! The door is the first thing of the tower that everybody sees, from as far as the street. So
//! it has the parts of a real one: plates with bolts, rings that were turned on a lathe, bars
//! that lock into the frame. What shines are tubes of glass, bent by hand, with black ends and
//! small holders. The door sinks into the ground as a whole, so that hall.rs draws it like the
//! other things that move.
use super::*;
use carpenter::{plain, Bench};
use fittings::{skin::*, Paint};
use joinery::*;
use level::plans::garden::{BOOTH, PLAQUES};
use mesh::emit;
use std::f32::consts::{PI, TAU};

const Y4: f32 = 20.;
/// Middle of the round part of the door, on its front.
const HUB: V = V(0., 22.71, -20.6);

/// Steel and bronze without a mirror image of the room. Between so many lamps nobody would see
/// it, but the card would look for it in half the picture. The mark for hall.frag is that the
/// kind of surface is an eighth below a whole number.
const fn metal(tint: u32, gloss: f32) -> Paint {
    Paint(PLATE - 0.125, tint, gloss)
}
const GUN: Paint = metal(0x3b3d40, 0.66);
const DULL: Paint = metal(0x26282b, 0.72);
const BRIGHT: Paint = metal(0x86888a, 0.30);
const BRONZE: Paint = metal(0x6a563a, 0.54);
const IRON: Paint = metal(0x17181a, 0.85);
const RUBBER: Paint = plain(0x0c0c0d, 0.9);
/// Lit gas in glass: yellow for the company, pink for everything it promises.
const AMBER: Paint = Paint(GLOW, 0xffc468, 1.);
const ROSE: Paint = Paint(GLOW, 0xff4c96, 1.);
/// A tube that has given up.
const SPENT: Paint = plain(0x3a3638, 0.12);

/// The neon of the door, the lamp of the booth and those above the plaques are built here.
/// Those of the bridge are part of its railing.
pub fn houses(lamp: &level::Lamp) -> bool {
    let p = lamp.p;
    p.1 > Y4 && p.1 < 26. && p.0.abs() < 5. && p.2 > -33. && p.2 < -14.
}

/// The line of light along a ledge on the front of the tower: tubes in tin channels, one after
/// the other, with a bit of cable from each to the next. Rain gets into all of them in the end.
pub fn ledge(b: &mut Builder, y: f32, tint: u32) {
    let each = 2.4;
    for i in 0..15 {
        let r = |j: i32| dice((y * 10.) as i32 * 17 + i * 7 + j);
        let x = -18. + each * i as f32;
        let (from, to) = (x + 0.03, x + each - 0.03);
        b.slab(V(from, y - 0.255, -33.33), V(to, y - 0.155, -33.30), IRON);
        for end in [from, to - 0.03] {
            b.slab(V(end, y - 0.25, -33.31), V(end + 0.03, y - 0.16, -33.262), IRON);
        }
        // Most shine, some are weak, and one here and there is dead.
        let paint = match r(0) {
            k if k < 0.09 => SPENT,
            k if k < 0.24 => Paint(GLOW, toned(tint, 0.45 + 0.25 * r(1)), 1.),
            _ => Paint(GLOW, tint, 1.),
        };
        b.slab(V(from + 0.03, y - 0.235, -33.305), V(to - 0.03, y - 0.175, -33.268), paint);
        if i > 0 {
            thread(b, V(x - 0.06, y - 0.25, -33.285), V(x, y - 0.285, -33.28), 0.008, RUBBER);
            thread(b, V(x, y - 0.285, -33.28), V(x + 0.06, y - 0.25, -33.285), 0.008, RUBBER);
        }
    }
}

pub fn draws(b: &mut Builder, _l: &Level, s: &Block) -> bool {
    let p = s.p;
    if p.0.abs() > 5.6 || p.2 < -21. || p.2 > -14. || p.1 < Y4 || p.1 > 25. {
        return false;
    }
    match s.kind {
        Kind::Stack if p.0.abs() > 4.5 && s.h.2 > 1. => boxes(b, s),
        Kind::Stack if s.h.0 < 0.6 => plinth(b, s),
        Kind::Fitting => booth(b),
        _ => return false,
    }
    true
}

pub fn build(b: &mut Builder, _l: &Level) {
    ring_in_the_floor(b);
    // What the door sinks into: a slot with an edge of steel, and rubber lips against the rain.
    for (z, wide, y, paint) in [(-20.36, 0.42, 0.004, RUBBER), (-20.12, 0.07, 0.010, metal(0x4a4c4e, 0.5))] {
        leaf(b, V(-4.70, Y4, z + wide * 0.5), X * 9.4, Z * -wide, y, paint);
    }
    let mut k = Bench::new(b, V(0., Y4, -20.12), 0.);
    for i in 0..18 {
        k.lathe(V((i as f32 - 8.5) * 0.53, 0.010, 0.), &[(0.011, 0.), (0.009, 0.004), (0.001, 0.005)], IRON, 8);
    }
    keepsakes(b);
}

// --- The door ---

/// The whole door where it stands when it is shut, as one or more meshes for hall.rs.
pub fn gate() -> Vec<(Side, geometry::Batch)> {
    let mut parts = Vec::new();
    for (front, build) in [(true, front as fn(&mut Builder)), (false, back)] {
        let mut b = Builder::default();
        build(&mut b);
        sill(&mut b);
        parts.extend(b.cells.into_iter().map(|(key, c)| (Side { front, reach: fittings::reach(key.1).1 }, c.batch)));
    }
    parts
}

/// A part of the door that is seen from the terrace only, or only from inside.
pub struct Side {
    front: bool,
    reach: f32,
}
impl Side {
    /// `eye` counts from the middle of the door.
    pub fn shows(&self, eye: V) -> bool {
        (eye.2 > 0.) == self.front && eye.len() < self.reach + 6.
    }
}

/// The upper edge. When the door is down it is what one steps over.
fn sill(b: &mut Builder) {
    let mut k = Bench::new(b, V(0., 26., -20.8), 0.);
    k.board(V(0., -0.02, 0.), V(11., 0.04, 0.40), 0.004, metal(0x55585a, 0.45));
    for t in [-1., 1.] {
        k.board(V(0., -0.012, t * 0.16), V(10.9, 0.035, 0.03), 0.004, RUBBER);
    }
}

/// Plates of steel in rows, bolted to what is behind them.
fn plates(b: &mut Builder, z: f32, out: f32, hide: f32) {
    let (nx, ny) = (5, 3);
    let (w, h) = (11. / nx as f32, 5.96 / ny as f32);
    let mut k = Bench::new(b, V(0., Y4 + 0.02, z), 0.);
    for i in 0..nx {
        for j in 0..ny {
            let r = dice(i * 5 + j * 17 + 60);
            let (u, y) = ((i as f32 + 0.5) * w - 5.5, (j as f32 + 0.5) * h);
            k.board(V(u, y, out * 0.012), V(w - 0.03, h - 0.03, 0.024), 0.007, metal(toned(GUN.1, 0.78 + 0.4 * r), GUN.2 * (0.85 + 0.4 * dice(i * 7 + j))));
            for q in 0..6 {
                for (du, dy) in [(-1., (q as f32 - 2.5) / 3.), (1., (q as f32 - 2.5) / 3.), ((q as f32 - 2.5) / 3., -1.), ((q as f32 - 2.5) / 3., 1.)] {
                    let (bu, by) = (u + du * (w * 0.5 - 0.07), y + dy * (h * 0.5 - 0.07));
                    if V(bu, by - 2.69, 0.).len() < hide {
                        continue;
                    }
                    k.stud(V(bu, by, out * 0.024), V(bu, by, out * 0.038), (0.021, 0.019), DULL, 6);
                }
            }
        }
    }
    k.board(V(0., 2.98, -out * 0.03), V(11., 5.96, 0.06), 0.002, metal(0x141517, 0.9));
}

fn front(b: &mut Builder) {
    // From the front to the back: whatever lies behind something else is then never painted.
    let mut k = Bench::new(b, HUB, 0.);
    // The round part. In here `h` points out of the door and `v` down.
    let mut d = k.part(O, 0., -90.);
    neon_of_the_door(&mut d);
    wheel(&mut d, V(1.66, 0.24, 0.));
    clocks(&mut d, V(-1.66, 0.24, 0.));
    // The plate of the maker, and a dial for the numbers.
    for (i, a) in [-0.62f32, 0.62].into_iter().enumerate() {
        let c = V(a.cos() * 1.66, 0.24, a.sin() * 1.66);
        d.lathe(c, &[(0.115, 0.), (0.115, 0.014), (0.100, 0.022), (0.088, 0.022), (0.084, 0.050), (0.074, 0.058), (0.001, 0.058)], metal(0x1a1b1d, 0.4), 32);
        for q in 0..20 {
            let t = q as f32 * TAU / 20. + i as f32;
            let at = |r: f32| c + V(t.cos() * r, 0.0235, t.sin() * r);
            d.wire(at(0.092), at(if q % 5 == 0 { 0.107 } else { 0.100 }), 0.0014, plain(0x9a9788, 0.5));
        }
        d.board(c + V(0., 0.062, 0.), V(0.020, 0.012, 0.12), 0.003, BRONZE);
    }
    d.board(V(0., 0.240, 1.66), V(0.52, 0.010, 0.17), 0.004, metal(0x7a6236, 0.40));
    for i in 0..4 {
        d.slip(V(0.02 * (i % 2) as f32, 0.2462, 1.612 + 0.032 * i as f32), V([0.36, 0.42, 0.24, 0.30][i], 0.0012, [0.018, 0.008, 0.008, 0.006][i]), plain(0x16120a, 0.8));
    }
    // The disc. Its face still has the grooves of the lathe, and every groove its own light.
    let mut turned = vec![(2.22, 0.03), (2.22, 0.20), (2.17, 0.235), (2.10, 0.235)];
    for i in 0..30 {
        let r = 2.06 - 0.74 * i as f32 / 30.;
        turned.push((r, 0.232 + 0.0022 * (i % 2) as f32));
    }
    turned.extend([(1.30, 0.235), (1.27, 0.20), (1.27, 0.09), (1.03, 0.09), (1.03, 0.225), (1.00, 0.25), (0.96, 0.25)]);
    // From the outside inwards the profile runs the other way round.
    d.lathe(O, &turned, metal(0xa6a8aa, 0.38), 96);
    d.lathe(O, &[(0.96, 0.25), (0.955, 0.232), (0.001, 0.231)], plain(0x070708, 0.9), 64);
    for i in 0..12 {
        let a = i as f32 * TAU / 12. + 0.13;
        d.lathe(V(a.cos() * 2.135, 0.235, a.sin() * 2.135), &[(0.026, 0.), (0.026, 0.010), (0.020, 0.016), (0.001, 0.016)], BRONZE, 14);
    }
    // Bolts as thick as an arm. They slide out of the disc into the ring.
    for i in 0..24 {
        let a = (i as f32 + 0.5) * TAU / 24.;
        let at = |r: f32| V(a.cos() * r, 0.095, a.sin() * r);
        d.drum(at(2.16), at(2.49), (0.052, 0.052), BRIGHT, 14);
        d.drum(at(2.19), at(2.225), (0.066, 0.066), BRONZE, 14);
    }
    d.lathe(O, &[(2.74, 0.02), (2.74, 0.12), (2.70, 0.17), (2.52, 0.17), (2.48, 0.13), (2.48, 0.03)], GUN, 96);
    d.lathe(O, &[(2.48, 0.03), (2.20, 0.03)], metal(0x0e0d0c, 0.6), 96);
    for i in 0..36 {
        let a = i as f32 * TAU / 36. + 0.04;
        d.lathe(V(a.cos() * 2.61, 0.17, a.sin() * 2.61), &[(0.040, 0.), (0.040, 0.018), (0.033, 0.026), (0.001, 0.027)], DULL, 6);
    }
    hinges(&mut k);
    // Bars run out to both sides, through guides, into the frame.
    for y in [-1.62, 1.62] {
        for t in [-1., 1.] {
            k.drum(V(t * 1.9, y, 0.13), V(t * 5.42, y, 0.13), (0.085, 0.085), BRIGHT, 20);
            for u in [2.95, 4.75] {
                k.board(V(t * u, y, 0.10), V(0.30, 0.34, 0.20), 0.018, GUN);
                for q in [-0.12, 0.12] {
                    for h in [-0.13, 0.13] {
                        k.stud(V(t * u + q, y + h, 0.20), V(t * u + q, y + h, 0.214), (0.017, 0.015), DULL, 6);
                    }
                }
            }
        }
    }
    for t in [-1., 1.] {
        channel(b, V(t * 3.86, Y4 + 0.42, HUB.2 + 0.03), t > 0.);
    }
    plates(b, HUB.2, 1., 2.7);
}

/// Two hinges on the left. The door has not used them since it sinks, but nobody took them off.
fn hinges(k: &mut Bench) {
    for y in [-0.86, 0.86] {
        k.board(V(-2.80, y, 0.13), V(0.62, 0.50, 0.20), 0.03, GUN);
        k.drum(V(-3.10, y - 0.34, 0.20), V(-3.10, y + 0.34, 0.20), (0.115, 0.115), metal(0x4c4e50, 0.42), 24);
        for t in [-1., 1.] {
            k.drum(V(-3.10, y + t * 0.34, 0.20), V(-3.10, y + t * 0.40, 0.20), (0.075, 0.055), BRONZE, 18);
            k.drum(V(-3.10, y + t * 0.115, 0.20), V(-3.10, y + t * 0.125, 0.20), (0.119, 0.119), IRON, 24);
        }
        for (u, h) in [(-2.92, -0.17), (-2.92, 0.17), (-2.66, -0.17), (-2.66, 0.17)] {
            k.stud(V(u, y + h, 0.23), V(u, y + h, 0.25), (0.030, 0.027), DULL, 6);
        }
        // Grease, and what sticks to it.
        k.slip(V(-3.10, y - 0.55, 0.026), V(0.10, 0.34, 0.001), metal(0x0c0a08, 0.4));
    }
}

/// The wheel that draws back the bolts, with five spokes.
fn wheel(d: &mut Bench, c: V) {
    d.lathe(c, &[(0.17, 0.), (0.17, 0.02), (0.13, 0.035), (0.075, 0.04), (0.07, 0.13), (0.055, 0.15), (0.001, 0.155)], GUN, 32);
    for i in 0..5 {
        let a = i as f32 * TAU / 5. + 0.35;
        let at = |r: f32, h: f32| c + V(a.cos() * r, h, a.sin() * r);
        d.stud(at(0.05, 0.10), at(0.30, 0.14), (0.021, 0.016), BRIGHT, 12);
        d.stud(at(0.30, 0.14), at(0.36, 0.145), (0.016, 0.019), BRIGHT, 12);
        d.lathe(at(0.385, 0.146), &[(0.001, -0.034), (0.024, -0.024), (0.034, 0.), (0.024, 0.024), (0.001, 0.034)], metal(0x8a6c3a, 0.35), 14);
    }
    let rim: Vec<(f32, f32)> = (0..=8).map(|i| i as f32 * TAU / 8.).map(|a| (0.265 + 0.017 * a.cos(), 0.135 - 0.017 * a.sin())).collect();
    d.lathe(c, &rim, BRIGHT, 40);
}

/// Three clocks behind one pane. The door can only be opened when all of them have run down.
fn clocks(d: &mut Bench, c: V) {
    d.board(c + V(0., 0.02, 0.), V(0.66, 0.05, 0.30), 0.012, metal(0x7a6236, 0.38));
    d.slip(c + V(0., 0.046, 0.), V(0.60, 0.004, 0.24), plain(0x0b0a09, 0.4));
    for (i, u) in [-0.19, 0., 0.19].into_iter().enumerate() {
        let p = c + V(u, 0.049, 0.);
        d.lathe(p, &[(0.086, 0.), (0.086, 0.008), (0.078, 0.010), (0.076, 0.002)], BRONZE, 28);
        d.lathe(p, &[(0.076, 0.002), (0.001, 0.0021)], plain(0x8e897a, 0.35), 28);
        for q in 0..12 {
            let a = q as f32 * TAU / 12.;
            let at = |r: f32| p + V(a.cos() * r, 0.003, a.sin() * r);
            d.rod(at(0.060), at(0.071), if q % 3 == 0 { 0.0020 } else { 0.0011 }, plain(0x0c0c0c, 0.6));
        }
        for (long, wide, a) in [(0.040, 0.0022, 0.7 + 1.3 * i as f32), (0.060, 0.0015, 4.1 - 0.9 * i as f32)] {
            d.rod(p + V(0., 0.0045, 0.), p + V(a.cos() * long, 0.0045, a.sin() * long), wide, plain(0x0c0c0c, 0.6));
        }
    }
}

/// A tube of gas along a line of points.
fn glass(d: &mut Bench, line: &[V], r: f32, paint: Paint) {
    let line: Vec<V> = line.iter().map(|p| d.at(p.0, p.1, p.2)).collect();
    let far = line.iter().map(|p| (*p - line[0]).len()).fold(0., f32::max);
    d.b.round(line[0], V(far, far, far) * 2., paint.0, |batch| {
        batch.color(paint.1, paint.2);
        skin_of_tube(batch, &line, r, 8);
    });
}

/// Points around a corner instead of the corner itself.
fn bent(line: &[V], r: f32) -> Vec<V> {
    let mut out = vec![line[0]];
    for w in line.windows(3) {
        let (back, on) = (w[0] - w[1], w[2] - w[1]);
        let r = r.min(back.len() * 0.45).min(on.len() * 0.45);
        let (a, c) = (w[1] + back.unit() * r, w[1] + on.unit() * r);
        for i in 0..=5 {
            let t = i as f32 / 5.;
            out.push(a.mix(w[1], t).mix(w[1].mix(c, t), t));
        }
    }
    out.push(line[line.len() - 1]);
    out
}

/// The light of a tube on what is right behind it: bright below the tube, dark a hand further.
/// Radii from the inside outwards, each with how bright it is there.
fn sheen(d: &mut Bench, h: f32, bands: &[(f32, f32)], tint: u32) {
    let (p, right, up, front) = (d.at(0., h, 0.), d.way(1., 0., 0.), d.way(0., 1., 0.), d.way(0., 0., 1.));
    let wide = bands[bands.len() - 1].0;
    d.b.round(p, V(wide, wide, 0.02) * 2., GLOW, |batch| {
        for i in 0..96 {
            let around = |k: i32| {
                let a = k as f32 * TAU / 96.;
                right * a.cos() + front * a.sin()
            };
            for w in bands.windows(2) {
                for ((r, k), turn) in [(w[1], i), (w[0], i), (w[0], i + 1), (w[1], i + 1)] {
                    batch.color(toned(tint, k), 1.);
                    emit(batch, p + around(turn) * r, up);
                }
            }
        }
    });
}

fn neon_of_the_door(d: &mut Bench) {
    // Two rings of three tubes each lie in the grooves, one behind the bolts, one around the middle.
    sheen(d, 0.034, &[(2.20, 0.03), (2.30, 0.20), (2.40, 0.34), (2.48, 0.16)], 0xb8742c);
    sheen(d, 0.094, &[(1.03, 0.16), (1.10, 0.34), (1.20, 0.34), (1.27, 0.14)], 0xb82a62);
    let arc = |r: f32, h: f32, from: f32, to: f32| -> Vec<V> {
        let n = ((to - from) * r / 0.13).ceil() as i32;
        (0..=n).map(|i| from + (to - from) * i as f32 / n as f32).map(|a| V(a.cos() * r, h, a.sin() * r)).collect()
    };
    for (radii, h, paint, parts) in [([2.363, 2.410, 2.457], 0.155, AMBER, 4), ([1.105, 1.150, 1.195], 0.145, ROSE, 3)] {
        for (j, r) in radii.into_iter().enumerate() {
            for i in 0..parts {
                // Every tube ends somewhere. The ends are painted black.
                let (from, to) = (i as f32 * TAU / parts as f32 + 0.21, (i + 1) as f32 * TAU / parts as f32 + 0.21);
                let gap = 0.035 / r;
                // Thin enough that a dark line stays between two of them, or they melt into one band.
                glass(d, &arc(r, h, from + gap, to - gap), 0.0125, if (i, j) == (2, 2) && parts == 4 { SPENT } else { paint });
                for (a, way) in [(from + gap, -1.), (to - gap, 1.)] {
                    let at = |a: f32, h: f32| V(a.cos() * r, h, a.sin() * r);
                    d.stud(at(a - way * 0.06 / r, h), at(a + way * 0.012 / r, h), (0.0145, 0.0145), plain(0x0a0a0b, 0.4), 10);
                    d.wire(at(a, h), at(a, h - 0.11), 0.009, plain(0x0a0a0b, 0.4));
                }
            }
        }
        // Holders: a stem and a clip across the three tubes.
        for i in 0..parts * 5 {
            let a = (i as f32 + 0.5) * TAU / (parts * 5) as f32;
            let at = |r: f32, h: f32| V(a.cos() * r, h, a.sin() * r);
            d.wire(at(radii[1], h - 0.10), at(radii[1], h - 0.018), 0.006, BRIGHT);
            d.wire(at(radii[0] - 0.02, h - 0.019), at(radii[2] + 0.02, h - 0.019), 0.0045, BRIGHT);
        }
    }
    // The letter. Three tubes follow each other around it, the way large signs are made.
    let y = 0.300;
    for (i, inset) in [0f32, 0.045, 0.090].into_iter().enumerate() {
        let (top, low, notch) = (-0.56 + inset, 0.80 - 1.97 * inset, 0.36 + 1.97 * inset);
        let (outer, inner) = (0.80 - 1.748 * inset, 0.545 + 0.572 * inset);
        let start = V(-(outer + inner) * 0.5, y, top);
        let line = [
            start, V(-inner, y, top), V(0., y, notch), V(inner, y, top), V(outer, y, top), V(0., y, low), V(-outer, y, top), start,
        ];
        glass(d, &bent(&line, 0.040), 0.0130, AMBER);
        if i == 0 {
            for p in [V(-0.58, y, -0.20), V(-0.30, y, 0.28), V(0.30, y, 0.28), V(0.58, y, -0.20), V(0.02, y, 0.76), V(-0.40, y, -0.32), V(0.40, y, -0.32)] {
                d.wire(V(p.0, 0.23, p.2), V(p.0, y - 0.015, p.2), 0.006, BRIGHT);
            }
        }
    }
    // Two wires leave through the disc.
    for t in [-1., 1.] {
        d.wire(V(t * 0.78, 0.232, -0.60), V(t * 0.78, y, -0.555), 0.008, plain(0x0a0a0b, 0.4));
    }
}

/// A trough of sheet metal with three long tubes in it, on each side of the door.
fn channel(b: &mut Builder, foot: V, right: bool) {
    let mut k = Bench::new(b, foot, 0.);
    let (wide, tall) = (0.50, 4.56);
    k.board(V(0., tall * 0.5, 0.015), V(wide, tall, 0.03), 0.004, DULL);
    for t in [-1., 1.] {
        k.board(V(t * (wide * 0.5 - 0.012), tall * 0.5, 0.075), V(0.024, tall, 0.13), 0.006, GUN);
        k.board(V(0., if t < 0. { 0.10 } else { tall - 0.10 }, 0.085), V(wide - 0.02, 0.22, 0.15), 0.010, GUN);
        for q in [-0.17, 0.17] {
            let h = if t < 0. { 0.10 } else { tall - 0.10 };
            k.stud(V(q, h, 0.16), V(q, h, 0.168), (0.010, 0.009), IRON, 6);
        }
    }
    // White enamel behind the tubes, brightest right behind them.
    let (p, u, v) = (k.at(-wide * 0.5 + 0.024, 0.21, 0.032), k.way(1., 0., 0.), k.way(0., tall - 0.42, 0.));
    k.b.round(p + u * 0.22 + v * 0.5, V(0.46, tall - 0.4, 0.02), GLOW, |batch| {
        let steps = [(0., 0.10), (0.10, 0.34), (0.226, 0.44), (0.352, 0.34), (0.452, 0.10)];
        for w in steps.windows(2) {
            for ((x, k), up) in [(w[0], 0.), (w[1], 0.), (w[1], 1.), (w[0], 1.)] {
                batch.color(toned(0xb82a62, k), 1.);
                emit(batch, p + u * x + v * up, Z);
            }
        }
    });
    for (i, u) in [-0.125, 0., 0.125].into_iter().enumerate() {
        // One of them has been dark for years, on the right side only.
        let paint = if right && i == 2 { SPENT } else { ROSE };
        k.stud(V(u, 0.16, 0.088), V(u, tall - 0.16, 0.088), (0.0175, 0.0175), paint, 12);
        for (h, way) in [(0.21, 1.), (tall - 0.21, -1.)] {
            k.stud(V(u, h, 0.088), V(u, h + way * 0.075, 0.088), (0.0195, 0.0195), plain(0x0a0a0b, 0.4), 12);
        }
    }
    for i in 0..5 {
        let h = 0.62 + (tall - 1.24) * i as f32 / 4.;
        k.slip(V(0., h, 0.068), V(wide - 0.05, 0.014, 0.004), BRIGHT);
        for u in [-0.125, 0., 0.125] {
            k.slip(V(u, h, 0.100), V(0.043, 0.012, 0.026), metal(0x5a5c5e, 0.5));
        }
    }
    // The transformer, warm and full of dust, and its cable.
    k.board(V(0., -0.12, 0.09), V(0.34, 0.20, 0.17), 0.010, metal(0x2f3133, 0.7));
    for i in 0..7 {
        k.slip(V(0., -0.18 + 0.02 * i as f32, 0.177), V(0.26, 0.006, 0.004), plain(0x050505, 1.));
    }
    k.wire(V(0.10, -0.02, 0.09), V(0.10, 0.02, 0.09), 0.014, RUBBER);
}

/// The side that looks at the bridge: beams, the rods that move the bolts, and dirt.
fn back(b: &mut Builder) {
    plates(b, -21.0, -1., 0.);
    let mut k = Bench::new(b, V(0., Y4, -21.02), 180.);
    for i in 0..6 {
        let u = (i as f32 - 2.5) * 2.2 * 0.985;
        let u = u.clamp(-5.40, 5.40);
        k.board(V(u, 2.97, 0.075), V(0.020, 5.8, 0.15), 0.003, metal(0x33363a, 0.62));
        k.board(V(u, 2.97, 0.155), V(0.16, 5.8, 0.018), 0.004, metal(toned(0x4a4238, 0.8 + 0.4 * dice(i + 3)), 0.62));
    }
    for h in [0.9, 4.33] {
        k.board(V(0., h, 0.045), V(10.7, 0.16, 0.05), 0.006, metal(0x3a3d40, 0.62));
        k.drum(V(-5.35, h + 0.20, 0.09), V(5.35, h + 0.20, 0.09), (0.045, 0.045), BRIGHT, 14);
    }
    // The gear in the middle, below a sheet with slots.
    k.drum(V(0., 2.71, 0.02), V(0., 2.71, 0.11), (0.62, 0.60), GUN, 40);
    k.drum(V(0., 2.71, 0.11), V(0., 2.71, 0.16), (0.20, 0.17), BRONZE, 28);
    for i in 0..8 {
        let a = i as f32 * TAU / 8. + 0.2;
        k.stud(V(a.cos() * 0.48, 2.71 + a.sin() * 0.48, 0.11), V(a.cos() * 0.48, 2.71 + a.sin() * 0.48, 0.125), (0.030, 0.027), DULL, 6);
        let (s, c) = (i as f32 * PI / 4.).sin_cos();
        k.stud(V(c * 0.55, 2.71 + s * 0.55, 0.06), V(c * 1.55, 2.71 + s * 1.55, 0.06), (0.028, 0.028), BRIGHT, 12);
    }
    // Two rams that carry the whole weight.
    for t in [-1., 1.] {
        k.drum(V(t * 4.86, 0., 0.10), V(t * 4.86, 2.6, 0.10), (0.095, 0.095), metal(0x2c2e30, 0.7), 20);
        k.drum(V(t * 4.86, 2.6, 0.10), V(t * 4.86, 5.4, 0.10), (0.052, 0.052), BRIGHT, 16);
        k.drum(V(t * 4.86, 2.56, 0.10), V(t * 4.86, 2.68, 0.10), (0.112, 0.105), IRON, 20);
        k.board(V(t * 4.86, 5.45, 0.09), V(0.30, 0.16, 0.18), 0.012, GUN);
    }
}

// --- The terrace ---

/// A tube under thick glass, let into the ground between two rings of steel. Every coat was
/// brushed by a million shoes, and at one place the water got in.
fn ring_in_the_floor(b: &mut Builder) {
    let mid = V(0., Y4, -17.63);
    let mut k = Bench::new(b, mid, 0.);
    for (r0, r1) in [(1.985, 2.025), (2.085, 2.125)] {
        k.lathe(O, &[(r1, 0.002), (r1 - 0.003, 0.0075), (r0 + 0.003, 0.0075), (r0, 0.002)], metal(0x5c5e60, 0.40), 120);
    }
    b.round(mid + Y * 0.005, V(4.2, 0.01, 4.2), GLOW, |batch| {
        for i in 0..120 {
            let at = |k: i32, r: f32| {
                let a = k as f32 * TAU / 120.;
                mid + V(a.cos() * r, 0.0058, a.sin() * r)
            };
            // One piece is dead, its neighbours are failing.
            let live = |k: i32| match (k + 120 - 78) % 120 {
                0..=9 => 0.05,
                10 | 119 => 0.35,
                _ => 0.80 + 0.2 * dice(k / 3 + 700),
            };
            for (k, r, edge) in [(i, 2.027, 0.45), (i, 2.055, 1.), (i + 1, 2.055, 1.), (i + 1, 2.027, 0.45), (i, 2.055, 1.), (i, 2.083, 0.45), (i + 1, 2.083, 0.45), (i + 1, 2.055, 1.)] {
                batch.color(toned(0xffc068, live(k) * edge), 1.);
                emit(batch, at(k, r), Y);
            }
        }
    });
}

/// A wall of deposit boxes. Whoever sold something got a number and a key.
fn boxes(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.slab(low, high, metal(0x191613, 0.8));
    let inward = X * -s.p.0.signum();
    let stone = Dress { rows: &[0.13, 1.45, 2.77, 4.09, 5.55], wide: 1.0, deep: 0.018, paint: NERO, foot: NERO, strip: NERO };
    for out in [inward * -1., Z] {
        panel(b, &Face::of(s, out), Y4, &stone);
    }
    let f = Face::of(s, inward);
    let side = 0.07;
    let bronze = |k: f32, gloss: f32| metal(toned(BRONZE.1, k), BRONZE.2 * gloss);
    // The frame around them, a plinth of stone and a ledge above.
    leaf(b, f.at(0., 0., 0.), f.right * f.wide, Y * 0.12, 0.05, NERO);
    for x in [0., f.wide - side] {
        leaf(b, f.at(x, 0.12, 0.), f.right * side, Y * 5.4, 0.035, bronze(0.7, 1.1));
    }
    leaf(b, f.at(0., 5.29, 0.), f.right * f.wide, Y * 0.24, 0.05, bronze(0.62, 1.2));
    let mut y = 0.125;
    let mut n = 0;
    for row in 0..20 {
        let (tall, columns) = match row { 0 | 1 => (0.44, 4), 2..=4 => (0.30, 8), 5..=16 => (0.205, 8), _ => (0.3067, 8) };
        let wide = (f.wide - 2. * side) / columns as f32;
        for i in 0..columns {
            n += 1;
            let r = |j: i32| dice(seed(f.p) + n * 11 + j);
            let p = f.at(side + wide * i as f32 + 0.003, y + 0.003, 0.);
            let (w, h) = (wide - 0.006, tall - 0.006);
            // Doors that somebody forgot, or came back for.
            let open = tall < 0.4 && r(0) < 0.035 && y < 3.4;
            if open {
                leaf(b, p, f.right * w, Y * h, 0.004, plain(0x040404, 1.));
                let hinge = f.at(side + wide * i as f32 + 0.006, y + 0.003, 0.004);
                let swing = 1.25 + 0.75 * r(1);
                let way = f.right * swing.cos() + f.out * swing.sin();
                let back = way * w;
                leaf(b, hinge, back, Y * h, 0.010, bronze(0.8, 1.2));
                leaf(b, hinge + back, back * -1., Y * h, 0.004, bronze(0.5, 1.4));
                if r(2) > 0.5 {
                    // The drawer has been pulled out, and it is empty.
                    let c = p + f.right * (w * 0.5) + Y * 0.045 + f.out * 0.07;
                    b.slab(c - f.right.abs() * (w * 0.43) - Y * 0.035 - f.out.abs() * 0.07, c + f.right.abs() * (w * 0.43) + Y * 0.035 + f.out.abs() * 0.07, metal(0x2c2e30, 0.5));
                }
                continue;
            }
            // No door hangs exactly like its neighbour, so each has its own light.
            let lean = (f.right * (r(3) - 0.5) + Y * (r(4) - 0.5)) * 0.014;
            let (u, v) = (f.right * w + f.out * (lean.dot(f.right) * w), Y * h + f.out * (lean.1 * h));
            let old = r(5);
            let paint = if old > 0.94 { metal(0x55585a, 0.5) } else { bronze(0.72 + 0.62 * r(6), 0.70 + 0.75 * r(7)) };
            leaf(b, p, u, v, 0.013, paint);
            b.fine = true;
            let on = |x: f32, y: f32| p + u * x + v * y + f.out * 0.012;
            let small = tall < 0.25;
            // Number and two keyholes.
            let q = on(0.30, if small { 0.60 } else { 0.72 }) + f.out * 0.0016;
            b.round(q, V(0.1, 0.05, 0.1), PLATE, |batch| {
                batch.color(0x9a8250, 0.45);
                batch.normal(f.out.0, f.out.1, f.out.2);
                batch.quad(q, f.right * (w * 0.30), Y * 0.030);
            });
            for (j, x) in [0.70, 0.84].into_iter().enumerate() {
                let c = on(x, if small { 0.36 } else { 0.30 });
                dot(b, c + f.out * 0.0030, f.out, 0.0125, metal(if j == 0 { 0x8a7446 } else { 0x55585a }, 0.7));
                dot(b, c + f.out * 0.0042, f.out, 0.0036, plain(0x050505, 1.));
            }
            b.fine = false;
        }
        y += tall;
    }
}

/// A block of black stone with a plaque, and a small lamp above it. The bust on top shows the
/// owner of the house, as he looked a hundred years ago.
fn plinth(b: &mut Builder, s: &Block) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    b.slab(low, high, plain(0x0a0a0b, 1.));
    let stone = Dress { rows: &[0.13, 0.98, 1.90], wide: 1.1, deep: 0.018, paint: NERO, foot: NERO, strip: NERO };
    for out in [X, X * -1., Z, Z * -1.] {
        panel(b, &Face::of(s, out), Y4, &stone);
    }
    let mut k = Bench::new(b, V(s.p.0, Y4, s.p.2), 0.);
    k.board(V(0., 1.955, 0.), V(1.17, 0.09, 1.17), 0.012, NERO);
    k.board(V(0., 1.895, 0.), V(1.13, 0.03, 1.13), 0.008, NERO);
    k.board(V(0., 0.03, 0.), V(1.20, 0.06, 1.20), 0.010, NERO);
    // The plaque: names in a language that only lawyers read.
    let v = 0.55 + 0.018;
    k.board(V(0., 1.30, v + 0.006), V(0.56, 0.40, 0.014), 0.004, metal(0x7c6438, 0.42));
    for (u, h) in [(-0.255, 1.475), (0.255, 1.475), (-0.255, 1.125), (0.255, 1.125)] {
        k.stud(V(u, h, v + 0.012), V(u, h, v + 0.020), (0.010, 0.007), BRONZE, 10);
    }
    for i in 0..9 {
        let long = if i == 0 { 0.30 } else { 0.40 - 0.10 * k.dice(i) };
        k.slip(V(if i == 0 { 0. } else { (long - 0.40) * 0.5 }, 1.435 - 0.033 * i as f32, v + 0.0134), V(long, if i == 0 { 0.018 } else { 0.007 }, 0.0010), plain(0x17120a, 0.8));
    }
    // Its lamp: a half tube of brass on two arms.
    let lamp = PLAQUES[(s.p.0 > 0.) as usize] - V(s.p.0, Y4, s.p.2);
    for u in [-0.12, 0.12] {
        k.cord(V(u, 1.56, v), V(u, lamp.1 + 0.018, lamp.2), -0.03, 0.006, BRASS);
    }
    k.drum(V(-0.17, lamp.1 + 0.020, lamp.2), V(0.17, lamp.1 + 0.020, lamp.2), (0.026, 0.026), BRASS, 16);
    k.stud(V(-0.15, lamp.1 + 0.004, lamp.2 - 0.004), V(0.15, lamp.1 + 0.004, lamp.2 - 0.004), (0.018, 0.018), Paint(GLOW, 0xffd8a0, 1.), 10);
}

/// The table of the clerk: green leather in a frame of brass, a lamp, and a tray for the box
/// that somebody has just brought.
fn booth(b: &mut Builder) {
    let (low, high) = BOOTH;
    let mid = (low + high) * 0.5;
    b.solids_for_light.push(bake::Solid::new(V(low.0, high.1 - 0.16, low.2), high, DULL));
    // It stands with its back to the wall of boxes in the west.
    let mut k = Bench::new(b, V(mid.0, low.1, mid.2), 90.);
    let (wide, deep, tall) = (high.2 - low.2, high.0 - low.0, high.1 - low.1);
    k.board(V(0., tall - 0.018, 0.), V(wide, 0.036, deep), 0.008, Paint(WOOD + WIPED, 0x2c2018, 0.5));
    k.slip(V(0., tall + 0.0005, 0.), V(wide - 0.14, 0.003, deep - 0.14), Paint(LEATHER, 0x17251c, 0.6));
    for t in [-1., 1.] {
        k.slip(V(0., tall - 0.018, t * (deep * 0.5 + 0.002)), V(wide + 0.008, 0.030, 0.006), BRASS);
        k.slip(V(t * (wide * 0.5 + 0.002), tall - 0.018, 0.), V(0.006, 0.030, deep), BRASS);
    }
    k.board(V(0., tall - 0.10, 0.), V(wide - 0.10, 0.12, deep - 0.10), 0.006, Paint(WOOD, 0x261b14, 0.6));
    for u in [-0.42, 0., 0.42] {
        k.board(V(u, tall - 0.10, deep * 0.5 - 0.042), V(0.36, 0.085, 0.012), 0.004, Paint(WOOD, 0x30231a, 0.55));
        k.lathe(V(u, tall - 0.112, deep * 0.5 - 0.02), &[(0.001, 0.), (0.010, 0.004), (0.010, 0.018), (0.001, 0.022)], BRASS, 10);
    }
    for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let (u, v) = (u * (wide * 0.5 - 0.07), v * (deep * 0.5 - 0.07));
        k.lathe(V(u, 0., v), &[(0.020, 0.), (0.026, 0.02), (0.020, 0.07), (0.028, 0.12), (0.034, 0.34), (0.030, 0.52), (0.038, 0.56), (0.038, tall - 0.16)], Paint(WOOD, 0x261b14, 0.55), 14);
    }
    k.board(V(0., 0.14, 0.), V(wide - 0.16, 0.022, 0.05), 0.004, Paint(WOOD, 0x261b14, 0.6));
    // The box on the tray, its lid open, and a ribbon that held something together.
    k.board(V(-0.42, tall + 0.012, 0.02), V(0.40, 0.018, 0.28), 0.004, BRONZE);
    let mut p = k.part(V(-0.42, tall + 0.021, 0.02), 7., 0.);
    p.board(V(0., 0.035, 0.), V(0.30, 0.07, 0.17), 0.003, metal(0x383a3c, 0.45));
    p.slip(V(0., 0.0705, 0.), V(0.286, 0.001, 0.156), plain(0x050505, 1.));
    let mut lid = p.part(V(0., 0.07, -0.085), 0., 112. - 90.);
    lid.slip(V(0., 0.085, 0.), V(0.30, 0.17, 0.004), metal(0x45484a, 0.42));
    k.cord(V(-0.30, tall + 0.004, 0.17), V(-0.12, tall + 0.004, 0.24), 0.0, 0.003, plain(0x4a1420, 0.6));
}

/// What people leave at the foot of the stone. Once a week a guard sweeps it away.
fn keepsakes(b: &mut Builder) {
    let foot = V(-3.0, Y4, -15.40);
    let mut k = Bench::new(b, foot, 0.);
    // Candles in jars, most of them burnt down.
    for i in 0..9 {
        let (u, v) = (-0.50 + 0.118 * i as f32 + 0.05 * (k.dice(i) - 0.5), 0.05 + 0.24 * k.dice(i + 20));
        let (r, h) = (0.030 + 0.008 * k.dice(i + 40), 0.075 + 0.05 * k.dice(i + 60));
        let burns = matches!(i, 1 | 4 | 7);
        let jar = [0x3a0f0c, 0x2a1c0c, 0x3a0f0c, 0x14181a][i as usize % 4];
        if burns {
            // The glass glows from within, most in the lower half.
            k.lathe(V(u, 0., v), &[(r, 0.0), (r, h * 0.62)], Paint(GLOW, toned(0xff7a28, 0.55), 1.), 14);
            k.lathe(V(u, 0., v), &[(r, h * 0.62), (r, h), (r - 0.003, h)], Paint(GLOW, toned(0xff7a28, 0.16), 1.), 14);
            k.lathe(V(u, h * 0.50, v), &[(0.001, 0.), (0.006, 0.010), (0.005, 0.022), (0.001, 0.036)], Paint(GLOW, 0xffd890, 1.), 8);
        } else {
            k.lathe(V(u, 0., v), &[(r - 0.002, 0.0), (r, 0.004), (r, h), (r - 0.003, h), (r - 0.004, h * 0.4), (0.001, h * 0.4)], plain(jar, 0.12), 14);
        }
    }
}

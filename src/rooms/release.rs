//! What one sees of the emergency releases: the red handle in its green box, on the inner side of
//! every locked door. Which side that is and what the handle does stands in latch.rs.
use super::*;
use carpenter::{metal, plain, steel, Bench};
use fittings::Builder;

/// The handle beside each of these doors, on the inner side and on the edge that opens: a red
/// bar in a green box, and above it a word that glows although nobody pays for its current.
pub fn build(b: &mut Builder, l: &Level) {
    let (green, red) = (metal(0x1f5a3a, 0.6), plain(0xb3201c, 0.6));
    // The doors of the lift have no wall inside that the cab would not scrape along.
    for d in l.doors.iter().filter(|d| d.inner != O && d.lock != Lock::Shaft) {
        let (foot, wide) = (d.shut.p - Y * d.shut.h.1, d.shut.h.0.max(d.shut.h.2));
        // Where the wall ends beside the door, measured from the middle of the door.
        let wall = |beside: V| {
            let holds = |t: &i32| [1.2, 1.6].iter().all(|h| {
                let q = foot + beside + Y * *h + d.inner * (*t as f32 * 0.01 - 0.005);
                l.w.iter().any(|w| !matches!(w.kind, Kind::Door | Kind::Prop | Kind::Glass) && w.holds(q))
            });
            (0..32).rev().find(holds).map(|t| t as f32 * 0.01)
        };
        let edge = d.slide.unit() * -(wide + 0.25);
        let Some((beside, deep)) = [edge, edge * -1.].into_iter().find_map(|e| Some((e, wall(e)?))) else { continue };
        // The walls of the penthouse wear a skin of veneer that the rules know nothing about.
        let veneer = if foot.1 > 24.5 && foot.0 > -12. { 0.021 } else { 0. };
        let foot = foot + beside + d.inner * (deep + veneer);
        let mut k = Bench::new(b, foot, d.inner.0.atan2(d.inner.2).to_degrees());
        // The box, open in front, with the bar in its hollow.
        k.board(V(0., 1.40, 0.005), V(0.150, 0.200, 0.010), 0.003, green);
        for x in [-1., 1.] {
            k.board(V(x * 0.069, 1.40, 0.026), V(0.012, 0.200, 0.036), 0.003, green);
            k.board(V(0., 1.40 + x * 0.094, 0.026), V(0.150, 0.012, 0.036), 0.003, green);
        }
        k.rail(&[V(-0.040, 1.355, 0.010), V(-0.040, 1.425, 0.052), V(0.040, 1.425, 0.052), V(0.040, 1.355, 0.010)], 0.012, 0.0085, red);
        k.b.fine = true;
        // Pivots, and a stripe of bare metal where hands have worn the paint off.
        k.drum(V(-0.052, 1.355, 0.014), V(0.052, 1.355, 0.014), (0.007, 0.007), steel(0x8b8f91, 0.5), 10);
        k.board(V(0.004, 1.302, 0.0445), V(0.050, 0.008, 0.001), 0., steel(0x9a9d9c, 0.4));
        k.b.fine = false;
        // The board of the word, and the word.
        k.board(V(0., 1.565, 0.006), V(0.300, 0.075, 0.012), 0.003, plain(0x10291c, 0.5));
        let (mid, right) = (k.at(0., 1.565, 0.014), k.way(1., 0., 0.));
        k.b.busy.push(Block { p: k.at(0., 1.45, 0.), h: V(0.18, 0.2, 0.18), kind: Kind::City });
        if neon::find("RELEASE").is_some() {
            let sign = k.b.neon("RELEASE", mid, right, 0.042, (0x4dffa0, 0x4dffa0));
            // It has soaked up light all day. No breaker can switch that off.
            sign.circuit = Circuit::Homes;
            sign.fault = 0.;
            sign.power = 0.34;
            sign.gap = 0.002;
        }
    }
}

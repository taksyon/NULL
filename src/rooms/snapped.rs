//! Dead tube lamps that hang from one wire: a solid for each in the lower storeys, so that no head gets into one.
//!
//! A tube that has gone out hangs askew (fixtures.rs): one wire has snapped, and one end of the
//! housing is a hand lower than the other. That end comes down to 2.8 m. Nobody on the floor
//! reaches it, but whoever climbs onto a counter stood with the eyes inside of the tin.
//!
//! Only below the laboratories. The storeys above have ducts and trays to crawl on right under
//! their lamps, and a box there would close a way. Down here the same holds next to a duct.
use super::*;
use level::{Form, Level};

/// Half the width of the housing, how far its low end hangs down, and how far its spine is above the lamp.
const ACROSS: f32 = 0.17;
const DROP: f32 = 0.3;
const SPINE: f32 = 0.13;
/// Up to here: the floor of the laboratories.
const TOP: f32 = 10.;
/// How much room a body needs around a way up there.
const ROOM: f32 = 1.2;

/// Half a tube, along the longer side of its room: the rule and the length that the picture uses (lamps.rs).
fn long(lamp: &level::Lamp) -> V {
    (if lamp.max.0 - lamp.min.0 > lamp.max.2 - lamp.min.2 { X } else { Z }) * 0.7
}

/// Called after the ceilings, so that nothing hangs its wire on these boxes.
pub fn build(l: &mut Level) {
    let tubes: Vec<(V, V)> = l.dead.iter().filter(|lamp| lamp.form == Form::Tube && lamp.p.1 < TOP).map(|lamp| (lamp.p, long(lamp))).collect();
    for (p, along) in tubes {
        let across = if along.0 > 0. { Z } else { X } * ACROSS;
        let (low, high) = (p - along - across - Y * DROP, p + along + across + Y * SPINE);
        // Beside a duct or a girder it stays a picture: one jumps up there, and pulls oneself past it.
        let near = |b: &Block| b.p.0 - b.h.0 - ROOM < high.0 && b.p.0 + b.h.0 + ROOM > low.0 && b.p.2 - b.h.2 - ROOM < high.2 && b.p.2 + b.h.2 + ROOM > low.2 && (b.top() - p.1).abs() < 2.;
        if !l.built().iter().any(|b| footing::overhead(b) && near(b)) {
            l.solid(Kind::Fitting, low, high);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_tubes_downstairs_are_solid_above_every_head_and_away_from_the_ducts() {
        let l = level::level();
        let boxes: Vec<&Block> = l.w[l.soffits..].iter().filter(|b| l.dead.iter().any(|lamp| lamp.form == Form::Tube && lamp.p.1 < TOP && b.holds(lamp.p))).collect();
        assert!(!boxes.is_empty());
        // The one over the counter of the cafe, which one can climb.
        assert!(boxes.iter().any(|b| (b.p - V(16., 3.3, -55.)).len() < 1.5), "{:?}", boxes.iter().map(|b| b.p).collect::<Vec<_>>());
        // Nobody on the floor may bump into one: they hang above every head.
        for b in &boxes {
            let floor = l.built().iter().filter(|w| w.top() < b.p.1 && (w.p - b.p).abs().0 < w.h.0 && (w.p - b.p).abs().2 < w.h.2 && w.h.0 > 1. && w.h.2 > 1.).map(|w| w.top()).fold(-99., f32::max);
            assert!(b.p.1 - b.h.1 - floor > 1.9, "the tube at {:?} hangs {} above the floor", b.p, b.p.1 - b.h.1 - floor);
        }
    }
}

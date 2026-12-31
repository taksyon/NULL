//! Ducts and trays beside a wall rest on an angle of steel instead of hanging on a rod there.
//!
//! Everything below a ceiling hangs on pairs of threaded rods (`hangers` in fittings.rs). One can
//! climb onto ducts and trays, and where one of them runs along a wall, the rods on that side
//! stood in a gap of half a metre between the edge and the wall: exactly where a body is pressed
//! against the wall, with its eyes inside the rod. A fitter would not hang a duct there either. He
//! screws an angle to the wall and lets the duct rest on it. So from the laboratories upwards a
//! rod that is closer than 62 cm to a wall, the width of a body, is left out, and an angle below
//! the edge takes its place. In front of glass there is neither: the next pair carries.
use super::fittings::*;
use super::*;

/// Closer than this to a wall there is no room for a rod and a shoulder.
const ROOM: f32 = 0.62;

/// What stands close enough to a hung box to count as a wall beside it. Other things that hang
/// do not count, nor what is only fitted.
pub fn walls(low: V, high: V) -> Vec<&'static Block> {
    // Below the laboratories the other rule holds: every rod is there.
    if storey(high.1) < 2 || high.0.abs() > 19. || high.2 > -33. || high.2 < -71. {
        return vec![];
    }
    let mid = (low + high) * 0.5;
    let reach = (high - low) * 0.5 + V(ROOM + 0.05, 1.7, ROOM + 0.05);
    level().built().iter().filter(|s| {
        let d = (s.p - mid).abs();
        !matches!(s.kind, Kind::Duct | Kind::Tray | Kind::Beam | Kind::Pipe | Kind::Fitting | Kind::Body | Kind::Rail | Kind::Prop | Kind::Lift | Kind::Door)
            && d.0 < s.h.0 + reach.0 && d.1 < s.h.1 + reach.1 && d.2 < s.h.2 + reach.2
    }).collect()
}

/// Is there a wall beside a rod that stands at `foot`, towards `out`? Answers what it is made of
/// and how far away it is.
pub fn beside(walls: &[&Block], foot: V, out: V) -> Option<(Kind, f32)> {
    (1..=(ROOM / 0.02) as i32).find_map(|i| {
        let far = 0.02 * i as f32;
        // At the height of a head on top of the box, and of a crouched one.
        [0.5, 1.2].iter().find_map(|up| {
            let p = foot + out * far + Y * *up;
            walls.iter().find(|s| (p.0 - s.p.0).abs() < s.h.0 && (p.1 - s.p.1).abs() < s.h.1 && (p.2 - s.p.2).abs() < s.h.2).map(|s| (s.kind, far))
        })
    })
}

/// The angle that takes the place of the rod: one leg under the box, one up the wall. Nothing in
/// front of glass.
pub fn bracket(b: &mut Builder, foot: V, out: V, (kind, far): (Kind, f32), steel: Paint) {
    if kind == Kind::Glass || far < 0.06 {
        return;
    }
    let along = V(out.2.abs(), 0., out.0.abs());
    // It ends a centimetre before the wall, which would lend it its darkness otherwise.
    let (a, z) = (foot - out * 0.05, foot + out * (far - 0.01));
    let corners = |p: V, q: V, half: V| (V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2)) - half, V(p.0.max(q.0), p.1.max(q.1), p.2.max(q.2)) + half);
    let (low, high) = corners(a - Y * 0.012, z - Y * 0.006, along * 0.02);
    b.slab(low, high, steel);
    let (low, high) = corners(z - out * 0.006 - Y * 0.16, z - Y * 0.006, along * 0.02);
    b.slab(low, high, steel);
}

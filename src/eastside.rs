//! The buildings between the approach and the night market: x 5.5 to 21, z -18 to 18.
//!
//! This file says what is solid and where things are. eastfront.rs draws the details.
use super::*;

pub fn build(l: &mut Level) {
    // Cooling stacks. Each step is within base Glitch range.
    for (i, (x, z)) in [(10., 14.), (15., 7.), (10., 0.), (15., -7.), (10., -14.)].into_iter().enumerate() {
        l.stack(x, 4. * (i + 1) as f32, z, 7., 26., 6.);
    }
    l.stack(6., 12., 0., 3., 0.45, 3.);
    l.stack(18., 8., 0., 1.8, 0.45, 9.);
    l.stack(6., 20., -14., 3., 0.5, 3.);
    l.stack(12., 5., 15., 2., 1., 2.);
    l.item(Item::Credits, 10., 4., 14., 0);
    l.item(Item::Intel, 15., 8., 6., 0);
    l.item(Item::Credits, 10., 12., 0., 0);
    // Neon on the stacks, a bulkhead light here and there.
    l.street_lamps(&[
        (6.2, 2.9, 14., 0x38d8ff, 9., 0.6, 0.),
        (6.2, 2.9, 1.5, 0x38d8ff, 8., 0.45, 0.),
        (11.2, 3., -7., 0x38d8ff, 8., 0.45, 0.4),
        (18.8, 3., 9., 0x9fd6ff, 7., 0.45, 0.9),
        (10., 6.8, 3.4, 0x38d8ff, 7., 0.5, 0.),
    ]);
}

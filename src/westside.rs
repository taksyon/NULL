//! The buildings between the approach and the west alley: x -21 to -5.5, z -18 to 18.
//!
//! This file says what is solid and where things are. westfront.rs draws the details.
use super::*;

pub fn build(l: &mut Level) {
    // Cooling stacks. Each step is within base Glitch range.
    for (i, (x, z)) in [(-10., 14.), (-15., 7.), (-10., 0.), (-15., -7.), (-10., -14.)].into_iter().enumerate() {
        l.stack(x, 4. * (i + 1) as f32, z, 7., 26., 6.);
    }
    l.stack(-6., 12., 0., 3., 0.45, 3.);
    l.stack(-18., 8., 0., 1.8, 0.45, 9.);
    l.stack(-6., 20., -14., 3., 0.5, 3.);
    l.stack(-12., 5., 15., 2., 1., 2.);
    l.item(Item::Intel, -9., 4., 14., 0);
    l.item(Item::Shard, -15., 8., 7., 0);
    l.item(Item::Supplies, -10., 20., -14., 0);
    // Neon on the stacks, a bulkhead light here and there.
    l.street_lamps(&[
        (-6.2, 2.9, 14., 0xff2f70, 9., 0.6, 0.),
        (-6.2, 2.9, -1.5, 0xff2f70, 8., 0.5, 0.7),
        (-11.2, 3., 7., 0xff2f70, 8., 0.4, 0.),
        (-18.8, 3., -4., 0xffa04a, 7., 0.45, 0.),
        (-10., 6.8, 3.4, 0xff2f70, 7., 0.5, 0.),
    ]);
}

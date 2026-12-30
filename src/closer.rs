//! How near things look through the lens in the mask, for everything that saves work far away.
//!
//! A guard forty metres off gets a coarse body, a railing across the gap is left out, and a
//! crate loses its bolts, because on the screen all of that is smaller than a dot. Eight
//! times magnified it is not. So whoever asks for a distance to find out how large something
//! looks asks here, and gets the distance at which the naked eye would see it like that.
//! What a distance does by itself, like haze or the reach of a lamp, has nothing to do with it.
use super::*;
use std::cell::Cell;

thread_local! {
    static POWER: Cell<f32> = const { Cell::new(1.) };
}
/// Once per picture: how many times closer everything looks.
pub(super) fn set(power: f32) {
    POWER.set(power.max(1.));
}
/// How many times closer everything looks in this picture.
pub(super) fn power() -> f32 {
    POWER.get()
}
/// Metres as they look.
pub(super) fn looks(metres: f32) -> f32 {
    metres / POWER.get()
}
impl hall::Camera {
    /// How far away something looks from here.
    pub fn away(&self, p: V) -> f32 {
        looks((p - self.eye).len())
    }
}

#[test]
fn eight_times_closer_a_guard_across_the_street_is_drawn_like_one_at_arms_length() {
    let c = hall::Camera::new(O, 0., 0., 1.6, 0.75);
    assert_eq!(c.away(Z * -40.), 40.);
    set(8.);
    assert_eq!(c.away(Z * -40.), 5.);
    set(1.);
}

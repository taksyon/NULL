//! How far the player's body is down in a slide, for the picture of it.
//!
//! The rules of the slide (game.rs) are a single number: seconds left. It jumps to 0.75 when the
//! slide begins and to nothing when it ends, and it can end at any moment: at a wall, below
//! walking speed, over an edge. A body cannot follow that. So this file keeps three weights that
//! never jump, and hero.rs makes the pose from them: the drop onto the floor, lying back, and
//! the way up again, either into the run or onto the feet in a crouch.
//!
//! A slide out of the landing of a sprint jump (skid.rs) is seen coming: on the way down the
//! legs already reach ahead, so that landing and drop are one movement and the rest of the way
//! to the floor is short. If it does not come after all, the legs go back as out of any slide.
//!
//! Nothing here is read by a rule. It is saved all the same, so that a game loaded in the
//! middle of a slide shows the picture it was saved with.

/// Seconds from the run to lying on the floor, and from the floor back onto the feet.
pub const DOWN: f32 = 0.24;
pub const UP: f32 = 0.36;
/// Seconds in which the body changes its mind between going down and getting up.
const TURN: f32 = 0.12;
/// How far down the body gets in the air before a slide out of a landing, and the seconds
/// that takes: the last part of the fall of a jump on the flat.
pub const AHEAD: f32 = 0.4;
const REACH: f32 = 0.18;

data! {
    #[derive(Copy, Default, Debug)]
    struct Glide {
        /// 0 on the feet, 1 on the floor.
        down: f32,
        /// 0 on the way down, 1 on the way up. Both ways pass through a pose of their own, and
        /// this says which of them.
        leave: f32,
        /// The way up: 1 into the run, 0 into the crouch.
        run: f32,
        /// Falling towards a landing that will be a slide. The arms go by it too (poise.rs).
        ahead: bool,
    }
}

impl Glide {
    /// One step. `sliding` and `crouched` are what the rules say right now, `coming` that the
    /// body is falling towards a landing that will be a slide.
    pub fn follow(&mut self, sliding: bool, coming: bool, crouched: bool, dt: f32) {
        self.ahead = coming && !sliding;
        if sliding {
            self.down = (self.down + dt / DOWN).min(1.);
            self.leave = (self.leave - dt / TURN).max(0.);
        } else if coming {
            // Never back up for it: out of a slide, over a kerb and into the next one the body
            // may be further down than this already.
            self.down = self.down.max((self.down + dt * AHEAD / REACH).min(AHEAD));
            self.leave = (self.leave - dt / TURN).max(0.);
        } else if self.down > 0. {
            let run = !crouched as u8 as f32;
            // The first step on the way up decides at once. After that a change of mind
            // (CROUCH let go, or pressed after all) takes a moment like everything else.
            if self.leave <= 0. {
                self.run = run;
            }
            self.run += (run - self.run) * (dt * 12.).min(1.);
            self.leave = (self.leave + dt / TURN).min(1.);
            self.down = (self.down - dt / UP).max(0.);
        } else {
            self.leave = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slide_that_ends_at_any_moment_never_moves_a_weight_by_more_than_a_step() {
        let dt = 1. / 120.;
        // Every length of slide from one step to a whole second, and both ways out.
        for steps in 1..120 {
            for crouched in [false, true] {
                let mut g = Glide::default();
                for i in 0..steps + 90 {
                    let before = g;
                    // The way out changes its mind once, a little later.
                    g.follow(i < steps, false, crouched != (i > steps + 10), dt);
                    // Once the body is up, which way it came up is forgotten and shows nowhere.
                    let shown = [(before.down, g.down), (before.leave, if g.down > 0. { g.leave } else { before.leave })];
                    for (a, b) in shown {
                        assert!((a - b).abs() <= dt / TURN + 1e-5, "{steps} steps: {a} to {b}");
                    }
                    // Which way up only counts once the body is on its way up.
                    if before.leave > 0. {
                        assert!((before.run - g.run).abs() <= 0.11, "{steps} steps: {} to {}", before.run, g.run);
                    }
                }
                assert!(g.down == 0. && g.leave == 0., "{steps} steps: still {g:?}");
            }
        }
    }

    #[test]
    fn a_slide_seen_coming_in_the_air_brings_the_legs_forward_and_no_further_and_shortens_the_drop() {
        let dt = 1. / 120.;
        // However long the fall takes, with the slide at its end or without.
        for air in [1, 5, 12, 24, 60] {
            for slides in [false, true] {
                let mut g = Glide::default();
                let mut on_the_floor = None;
                for i in 0..air + 150 {
                    let before = g;
                    g.follow(slides && i >= air, i < air, true, dt);
                    // Once the body is up, which way it came up is forgotten and shows nowhere.
                    let turned = if g.down > 0. { (before.leave - g.leave).abs() } else { 0. };
                    assert!((before.down - g.down).abs() <= dt / TURN + 1e-5 && turned <= dt / TURN + 1e-5, "{air} steps: {before:?} to {g:?}");
                    if i < air {
                        assert!(g.down <= AHEAD && g.ahead, "{air} steps: {g:?}");
                    }
                    if g.down >= 1. && on_the_floor.is_none() {
                        on_the_floor = Some(i - air);
                    }
                }
                if !slides {
                    assert!(g.down == 0. && g.leave == 0. && !g.ahead, "{air} steps: still {g:?}");
                } else if air >= 24 {
                    // 0.24 s from the feet, and little more than half of that from here.
                    assert!(on_the_floor.is_some_and(|n| n as f32 * dt < 0.16), "{air} steps: {on_the_floor:?}");
                }
            }
        }
    }

    #[test]
    fn a_second_slide_right_after_the_first_goes_down_again_from_where_the_body_is() {
        let dt = 1. / 120.;
        let mut g = Glide::default();
        for i in 0..200 {
            g.follow(i < 60 || i > 75, false, true, dt);
        }
        assert_eq!((g.down, g.leave), (1., 0.));
    }
}

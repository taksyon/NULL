//! ARC: a tool of the wrist launcher. While the trigger is held, a steady arc of
//! electricity burns between the launcher and the target.
//!
//! This file has the rules and the state of the arc.
use super::*;

data! {
    /// The arc right now.
    #[derive(Copy, Default, Debug, PartialEq)]
    struct Arc {
        /// How strongly it burns, 0..1. Eases in and out. The left arm is held out by
        /// the same share, and the sound follows it.
        on: f32,
        /// Where it ends, and whom it holds.
        at: V,
        who: Option<usize>,
    }
}

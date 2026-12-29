//! The clock of a Glitch. The body arrives at once; what the player sees takes a
//! little longer and runs in four beats:
//!
//! 1. **Tearing.** The picture breaks into blocks that slip and freeze.
//! 2. **Data.** The world shows what it is made of, while the camera flies.
//! 3. **Somebody looks back.** Voss's program shows itself for a few pictures:
//!    an eye, a face, a word, or people who are not there.
//! 4. **Reassembly.** The new place is put together from the middle outwards.
//!
//! This file only keeps time and picks who shows up. nightmare.rs and
//! nightmare.glsl draw it. The rules of the game never look at any of this.
use super::*;

/// Seconds from the press until the last trace is gone.
pub const LENGTH: f32 = 0.42;
/// The middle of the picture is whole again from here on.
pub const LANDING: f32 = 0.165;
/// How many kinds of visitors there are: eye, face, word, crowd.
pub const VISITORS: u32 = 4;
/// What the program has to say.
pub const WORDS: [&str; 8] =
    ["DEBT", "REMEMBER", "NOT YOURS", "YOU OWE", "WAKE UP", "STAY", "I SEE YOU", "RETURN IT"];

data! {
    /// The last Glitch, as far as the eye is concerned.
    struct Rift {
        /// Seconds since the press. Stops counting when everything is over.
        age: f32,
        /// A different number for every jump, so that no two look the same.
        seed: u32,
        /// Who shows up, 0 to 3, and which of the words.
        visitor: u32,
        word: u32,
        /// Where the feet arrive.
        at: V,
    }
}
impl Default for Rift {
    fn default() -> Self {
        Self { age: 9., seed: 0, visitor: 0, word: 0, at: O }
    }
}
impl Rift {
    /// Start over. Neither the visitor nor the word comes twice in a row.
    pub fn open(&mut self, seed: u32, at: V) {
        let pick = |last: u32, n: u32, k: u32| {
            (last + 1 + (chance(seed.wrapping_add(k)) * (n - 1) as f32) as u32) % n
        };
        self.visitor = pick(self.visitor, VISITORS, 11);
        self.word = pick(self.word, WORDS.len() as u32, 23);
        self.seed = seed;
        self.at = at;
        self.age = 0.;
    }
    /// Is there anything to see?
    pub fn active(&self) -> bool {
        self.age < LENGTH
    }
    /// Move on. True in the one step in which the world comes back together.
    pub fn step(&mut self, dt: f32) -> bool {
        if !self.active() {
            return false;
        }
        let before = self.age;
        self.age += dt;
        before < LANDING && self.age >= LANDING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One arrival per jump, everything over in time, and always somebody else.
    #[test]
    fn every_jump_lands_once_and_shows_somebody_new() {
        let mut r = Rift::default();
        assert!(!r.active() && !r.step(0.01));
        for i in 0..50 {
            let (visitor, word) = (r.visitor, r.word);
            r.open(i * 77, O);
            assert!(r.visitor != visitor && r.visitor < VISITORS);
            assert!(r.word != word && (r.word as usize) < WORDS.len());
            let landings = (0..60).filter(|_| r.step(1. / 120.)).count();
            assert!(landings == 1 && !r.active());
        }
    }

    /// The camera leaves softly, never turns back and ends at the body.
    #[test]
    fn the_flight_is_smooth_and_ends_at_the_body() {
        let mut g = Game::new();
        g.menu = false;
        g.pitch = 0.;
        let start = g.eye();
        assert!(g.glitch());
        assert!((g.eye() + g.warp.0 - start).len() < 0.01);
        let mut last = g.lag();
        assert!(last > 0.99);
        for _ in 0..30 {
            g.tick(1. / 120., &[0; 512]);
            assert!(g.lag() <= last && last - g.lag() < 0.13, "{last} {}", g.lag());
            last = g.lag();
        }
        assert_eq!(last, 0.);
    }
}

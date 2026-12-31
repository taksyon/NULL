//! Which finger strikes which key while the player sits at the grand piano.
//!
//! The lowest two rows of the computer's keyboard belong to the left hand, the others to the
//! right one, as the notes lie. A hand stays where it is as long as a finger can reach the next
//! key. Beyond the thumb or the little finger it moves on the way pianists do: the
//! thumb passes under, or a longer finger over it.
//!
//! None of this decides what is heard: a note sounds at the press (piano.rs), and the fingers
//! hurry to be there. keywork.rs bends them until they are.
use crate::piano::{beside, black};

/// Where the tips of the five fingers are from the middle of the hand, thumb first, in metres
/// towards the little finger.
pub const SPREAD: [f32; 5] = [-0.056, -0.025, 0., 0.024, 0.048];
/// A finger reaches this far to the side of its place without the hand moving.
const REACH: f32 = 0.013;
/// The two hands never come closer than this.
const APART: f32 = 0.17;
/// No key.
const NONE: u8 = 0;

data! {
/// One hand on the keyboard.
#[derive(Copy, Debug)]
struct Hand {
    /// Its middle, in metres to the right of the middle of the keyboard: now, and where it is going.
    u: f32,
    to: f32,
    /// How far it has moved in towards the black keys, 0 to 1.
    deep: f32,
    /// The key every finger is on or has just been on, whether it still holds it, and how far
    /// it is down, 0 to 1.
    keys: [u8; 5],
    holds: [bool; 5],
    press: [f32; 5],
}
}
impl Hand {
    pub fn over(key: u8) -> Self {
        let u = beside(key);
        Self { u, to: u, deep: 0., keys: [NONE; 5], holds: [false; 5], press: [0.; 5] }
    }
    /// Metres from the middle of the hand towards its little finger. `side` is 1 for the right
    /// hand and -1 for the left one.
    fn along(&self, key: u8, side: f32) -> f32 {
        (beside(key) - self.to) * side
    }
    /// The finger that strikes a single `key`, and how far the hand has to move for it, towards
    /// the little finger.
    fn choose(&self, key: u8, side: f32) -> (usize, f32) {
        let s = self.along(key, side);
        // A thumb is short: it does not like black keys.
        let cost = |f: usize| (s - SPREAD[f]).abs() + if f == 0 && black(key) { 0.02 } else { 0. };
        let f = (0..5).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(2);
        let off = s - SPREAD[f];
        if off.abs() <= REACH {
            return (f, off);
        }
        // Onwards with a finger that has the next ones in front of it.
        let f = match (off > 0., black(key)) {
            _ if off.abs() > 0.12 => 2,
            (true, false) => 0,
            (true, true) => 1,
            (false, _) => 3,
        };
        (f, s - SPREAD[f])
    }
    /// Fingers for a chord, and how far the hand has to move: in the order of the keys, as close
    /// to their places as possible, and with as few of them changed as possible.
    fn share(&self, chord: &[u8], side: f32) -> ([usize; 5], f32) {
        let n = chord.len();
        let mut best = ([0; 5], 0., f32::MAX);
        for set in (0u32..32).filter(|set| set.count_ones() as usize == n) {
            let mut fingers = [0; 5];
            (0..5).filter(|f| set >> f & 1 == 1).zip(&mut fingers).for_each(|(f, to)| *to = f);
            let off = |i: usize| self.along(chord[i], side) - SPREAD[fingers[i]];
            let way = (0..n).map(off).sum::<f32>() / n as f32;
            let cost: f32 = (0..n)
                .map(|i| {
                    let f = fingers[i];
                    let other = self.holds.iter().zip(self.keys).enumerate().any(|(o, (h, k))| *h && k == chord[i] && o != f);
                    (off(i) - way).abs() + other as u8 as f32 * 0.012 + (f == 0 && black(chord[i])) as u8 as f32 * 0.02
                })
                .sum();
            if cost < best.2 {
                best = (fingers, way, cost);
            }
        }
        (best.0, best.1)
    }
    pub fn strike(&mut self, key: u8, side: f32) {
        let mut chord: Vec<u8> = (0..5).filter(|f| self.holds[*f]).map(|f| self.keys[f]).filter(|k| *k != key).collect();
        // Nobody has a sixth finger. The key goes down without one.
        if chord.len() == 5 {
            return;
        }
        chord.push(key);
        chord.sort_by(|a, b| self.along(*a, side).total_cmp(&self.along(*b, side)));
        let (fingers, way) = if chord.len() > 1 {
            self.share(&chord, side)
        } else if let Some(f) = (0..5).find(|f| self.keys[*f] == key) {
            // The same key again: the same finger.
            ([f; 5], self.along(key, side) - SPREAD[f])
        } else {
            let (f, way) = self.choose(key, side);
            ([f; 5], way)
        };
        let was = *self;
        self.holds = [false; 5];
        for (key, f) in chord.iter().zip(fingers) {
            // Whoever takes over a key finds it as far down as it is.
            self.press[f] = (0..5).find(|o| was.keys[*o] == *key).map_or(0., |o| was.press[o]);
            (self.keys[f], self.holds[f]) = (*key, true);
        }
        if way.abs() > REACH * 0.5 {
            self.to += way * side;
        }
    }
    pub fn lift(&mut self, key: u8) {
        (0..5).filter(|f| self.keys[*f] == key).for_each(|f| self.holds[f] = false);
    }
    fn advance(&mut self, dt: f32) {
        // As fast as a hand can be. The note is sounding already.
        self.u += (self.to - self.u) * (1. - (-34. * dt).exp());
        let dark = (0..5).any(|f| self.holds[f] && black(self.keys[f]));
        self.deep += (dark as u8 as f32 - self.deep) * (1. - (-if dark { 30f32 } else { 5. } * dt).exp());
        for f in 0..5 {
            self.press[f] = if self.holds[f] { self.press[f] + dt / 0.030 } else { self.press[f] - dt / 0.090 }.clamp(0., 1.);
            if self.press[f] <= 0. {
                self.keys[f] = NONE;
            }
        }
    }
}

/// Which hand a key of the computer belongs to: 0 left, 1 right.
pub fn hand_of(scancode: i32) -> usize {
    // Z to / with the row above them.
    let low = [100, 29, 22, 27, 7, 6, 25, 10, 5, 17, 13, 16, 54, 15, 55, 51, 56];
    !(low.contains(&scancode) || scancode == 11) as usize
}
/// Both hands in front of the notes that the keyboard plays now. `base` is its lowest one.
pub fn ready(base: i32) -> [Hand; 2] {
    [7, 21].map(|n| Hand::over((base + n).clamp(24, 105) as u8))
}
/// One step. The right hand makes room for the left one, and the other way round: whoever
/// plays stays.
pub fn advance(hands: &mut [Hand; 2], dt: f32) {
    let missing = APART - (hands[1].to - hands[0].to);
    if missing > 0. {
        let playing = [0, 1].map(|i: usize| hands[i].holds.iter().any(|h| *h));
        match playing {
            [true, false] => hands[1].to += missing,
            [false, true] => hands[0].to -= missing,
            _ => {
                hands[0].to -= missing * 0.5;
                hands[1].to += missing * 0.5;
            }
        }
    }
    hands.iter_mut().for_each(|h| h.advance(dt));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tap(h: &mut Hand, key: u8) -> usize {
        h.strike(key, 1.);
        let f = (0..5).find(|f| h.holds[*f] && h.keys[*f] == key).expect("no finger");
        (0..12).for_each(|_| h.advance(1. / 120.));
        h.lift(key);
        (0..12).for_each(|_| h.advance(1. / 120.));
        f
    }
    #[test]
    fn a_scale_is_played_with_changing_fingers_and_the_thumb_passes_under() {
        let mut h = Hand::over(64);
        let used: Vec<usize> = [60, 62, 64, 65, 67, 69, 71, 72].map(|k| tap(&mut h, k)).to_vec();
        println!("{used:?}");
        assert!(used.windows(2).all(|w| w[1] == w[0] + 1 || w[1] <= 1), "{used:?}");
        assert!(used.windows(2).filter(|w| w[1] < w[0]).count() <= 2);
    }
    #[test]
    fn a_chord_has_a_finger_for_every_key_in_the_right_order() {
        for (chord, side) in [([60, 64, 67], 1.), ([61, 65, 68], 1.), ([60, 64, 72], 1.), ([48, 52, 55], -1.)] {
            for order in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
                let mut h = Hand::over(chord[1]);
                order.iter().for_each(|i| h.strike(chord[*i], side));
                let at = |k: u8| (0..5).find(|f| h.holds[*f] && h.keys[*f] == k).expect("no finger") as i32;
                let [a, b, c] = chord.map(at);
                assert!((a < b && b < c) == (side > 0.) && (a > b && b > c) == (side < 0.), "{chord:?} {order:?}: {a} {b} {c}");
                // Nobody has fingers of rubber.
                for k in chord {
                    let f = at(k) as usize;
                    assert!((h.along(k, side) - SPREAD[f]).abs() < 0.075, "{chord:?}: finger {f} is {} off", h.along(k, side) - SPREAD[f]);
                }
            }
        }
    }
    #[test]
    fn the_hands_do_not_run_into_each_other() {
        let mut hands = ready(48);
        for k in 48..72 {
            hands[0].strike(k, -1.);
            (0..20).for_each(|_| advance(&mut hands, 1. / 120.));
            hands[0].lift(k);
            (0..20).for_each(|_| advance(&mut hands, 1. / 120.));
            assert!(hands[1].u - hands[0].u > APART - 0.03, "{k}: {}", hands[1].u - hands[0].u);
        }
    }
}

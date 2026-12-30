//! What is broken about the Glitch marker and the figure on it right now: which parts are off
//! their place, how far apart the colours are, and where the shards fly.
//!
//! Both follow the interrupts of cipher.rs, so they break in the same picture. Between two
//! interrupts all of it holds still, broken as it is. When one comes, everything jumps: three
//! hard steps of a thirtieth of a second out and back, and then it lies there in another way.
//! There is no smooth movement in between, just as there is none in the jump that follows.
//!
//! Where the jump ends is never in doubt meanwhile. The points that say so (the tips of the
//! corners, the cross, the ends of every line) are not up for breaking at all. And with
//! LIGHTNING / SOFT the marker is broken in one way from the button to the jump.
use super::*;

/// Steps in a second while everything flies.
const PACE: f32 = 30.;
/// How far out the shards are in each step of an interrupt, and how far apart the colours are.
const OUT: [f32; 3] = [0.55, 1., 0.35];
const SPLIT: [f32; 3] = [2.2, 3., 1.8];
/// How far apart the colours are at rest, in lines of a display that has 900 of them.
const RESTING: f32 = 1.35;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fault {
    /// Another number for everything that has to look different.
    number: u32,
    /// Which step of an interrupt this is, or none between them.
    step: Option<usize>,
    /// Nothing is broken: a jump that is not going to happen.
    pub whole: bool,
}

impl Fault {
    pub fn now(c: &Cipher, calm: bool, frozen: bool) -> Self {
        if calm {
            return Self { number: c.asked, step: None, whole: false };
        }
        let (number, since) = c.last();
        // In a long pause it moves once, or it would look like a picture that got stuck.
        let twitched = since > 1. + 0.7 * chance(number.wrapping_mul(7));
        let step = Some((since * PACE) as usize).filter(|s| *s < OUT.len() && !frozen && c.age > 0.);
        Self { number: number.wrapping_mul(2).wrapping_add(twitched as u32), step, whole: false }
    }
    pub fn none() -> Self {
        Self { number: 0, step: None, whole: true }
    }
    /// The marker in the first pictures of a jump: nothing comes back any more.
    pub fn flung(seed: u32) -> Self {
        Self { number: seed, step: Some(1), whole: false }
    }

    pub fn luck(&self, k: u32) -> f32 {
        chance(self.number.wrapping_mul(389).wrapping_add(k))
    }
    /// A whole number below `n`.
    pub fn number(&self, n: u32) -> u32 {
        (self.luck(1) * n as f32) as u32 % n
    }
    /// Either way, with nothing in between that is too small to be seen.
    fn either(&self, k: u32, low: f32, high: f32) -> f32 {
        (low + (high - low) * self.luck(k)) * if self.luck(k + 1) < 0.5 { -1. } else { 1. }
    }
    pub fn flying(&self) -> bool {
        self.step.is_some()
    }
    /// How far apart the colours are.
    pub fn split(&self) -> f32 {
        match self.step {
            _ if self.whole => 0.,
            Some(s) => SPLIT[s],
            None => RESTING,
        }
    }
    /// The `i`th loose end of a sign: how far it is off its place, as a share of the sign, or
    /// nothing if it is where it belongs. More of them while everything flies, never all.
    pub fn end(&self, i: u32) -> Option<f32> {
        let often = if self.flying() { 0.62 } else { 0.18 };
        // One of them always is, or the marker would be whole once in a while and look dull.
        let sure = (self.luck(3) * 8.) as u32 % 8 == i % 8;
        (!self.whole && (sure || self.luck(100 + i * 3) < often)).then(|| {
            let far = self.either(101 + i * 3, 0.13, 0.24);
            if self.flying() { far * 1.7 } else { far }
        })
    }
    /// The same for a straight line: from where to where it is cut out, as shares of its
    /// length, and how far that part has slipped sideways, from -1 to 1. Both ends of the
    /// line stay where they are.
    pub fn cut(&self, i: u32) -> Option<(f32, f32, f32)> {
        let k = 200 + i * 5;
        let often = if self.flying() { 0.75 } else { 0.45 };
        (!self.whole && self.luck(k) < often).then(|| {
            let from = 0.16 + 0.36 * self.luck(k + 1);
            let to = from + 0.16 + 0.16 * self.luck(k + 2);
            (from, to, self.either(k + 3, 0.5, 1.))
        })
    }
    /// How far the `i`th shard is from where it broke off, from 0 to 1.
    pub fn away(&self, i: u32) -> f32 {
        match self.step {
            Some(s) => OUT[s] * (0.75 + 0.25 * self.luck(300 + i)),
            None => 0.10 + 0.14 * self.luck(300 + i),
        }
    }
    /// How many of them there are.
    pub fn shards(&self) -> u32 {
        match self.step {
            _ if self.whole => 0,
            Some(_) => 5,
            None => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(number: u32, step: Option<usize>) -> Fault {
        Fault { number, step, whole: false }
    }

    /// The marker always looks broken, and never so much that nothing of it is left.
    #[test]
    fn something_is_broken_all_the_time_but_never_everything() {
        for n in 0..3000 {
            for step in [None, Some(0), Some(1), Some(2)] {
                let f = at(n, step);
                let ends = (0..8).filter(|i| f.end(*i).is_some()).count();
                assert!((1..=8).contains(&ends));
                assert!((0..8).filter_map(|i| f.end(i)).all(|x| (0.12..0.45).contains(&x.abs())));
                for (from, to, slip) in (0..20).filter_map(|i| f.cut(i)) {
                    assert!(from > 0.15 && to < 0.85 && to - from < 0.33 && slip.abs() <= 1.);
                }
                assert!(f.shards() > 0 && (0..5).all(|i| (0. ..=1.).contains(&f.away(i))));
            }
        }
        let f = Fault::none();
        assert!((0..20).all(|i| f.end(i).is_none() && f.cut(i).is_none()) && f.shards() == 0 && f.split() == 0.);
    }

    /// Whatever moves does so in hard steps, a few of them, and then holds still until the
    /// next interrupt. With LIGHTNING / SOFT nothing moves at all.
    #[test]
    fn it_moves_in_steps_and_rests_in_between() {
        let mut c = Cipher::default();
        let (mut steps, mut soft) = (0, 0);
        let mut before = [Fault::none(); 2];
        for _ in 0..120 * 60 {
            c.follow(true, 0., 0., O, 1. / 120.);
            let now = [Fault::now(&c, false, false), Fault::now(&c, true, false)];
            steps += (now[0] != before[0]) as u32;
            soft += (now[1] != before[1]) as u32;
            before = now;
        }
        // At most four changes for each of at most four interrupts in a second.
        assert!((120..16 * 60).contains(&steps), "{steps} in a minute");
        assert!(soft <= 2, "{soft} with LIGHTNING / SOFT");
    }

    /// Behind a menu time stands still, and nothing may be caught in flight there.
    #[test]
    fn nothing_flies_while_the_game_is_stopped() {
        let mut c = Cipher::default();
        for _ in 0..600 {
            c.follow(true, 0., 0., O, 1. / 120.);
            assert!(!Fault::now(&c, false, true).flying() && !Fault::now(&c, true, false).flying());
        }
    }
}

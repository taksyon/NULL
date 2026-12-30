//! Keeps time for the figure at the target of a Glitch: a signal that nobody can decrypt.
//!
//! While a Glitch is being aimed, somebody stands where it would end and is not there: the
//! player, a moment from now. cryptogram.rs draws them, this file says when:
//!
//! * Most of the time somebody can be made out who has been cut into slices. They hold still.
//! * Now and then the signal breaks through ([`Burst`]), hard on and hard off, for less
//!   than a tenth of a second. These interrupts come in clusters with pauses in between. A
//!   regular beat would look like a lamp, and one gets used to a lamp.
//! * Two of them are certain: the answer to the button, and one just after the hand has come
//!   to rest. Whoever is in a hurry turns, presses and lets go within a third of a second,
//!   and would otherwise never find out that anybody is there.
//! * Once in a long while the key fits, and for a picture or two everything is right.
//! * Whoever turns the head or walks wants to see the place and not the figure. It backs
//!   off at once (`rest`), but never quite, and returns when the hand is calm again.
//! * The marker on the floor breaks in the same moments (fault.rs).
//!
//! All interrupts follow from the moment the button went down and the moment the hand came
//! to rest. So nothing has to be remembered, and a test can look at an hour of them. The
//! rules of the game never do.
use super::*;

data! {
    #[derive(Copy, Debug, Default, PartialEq)]
    struct Cipher {
        /// Seconds since the button went down, in the player's own time: a figure that
        /// got slow along with the world would stand there for good. 0 while nobody aims.
        age: f32,
        /// Another number for every time somebody aims, and for every time the hand comes to
        /// rest, so that no two look the same.
        key: u32,
        /// How calm hand and feet are: 0 while they move, 1 after a moment of rest.
        rest: f32,
        /// Seconds for which they have been calm.
        calm: f32,
        /// How fast they move, smoothed, because a mouse reports in jumps. 1 is too fast.
        haste: f32,
        /// The same for turning alone, in radians per second.
        spin: f32,
        /// The button went down and has not been answered yet. Or it was: so many seconds ago,
        /// and with this number.
        owed: bool,
        answer: f32,
        asked: u32,
        /// Seconds since the last interrupt that was certain to come, and how many of them
        /// there have been since the game began.
        sure: f32,
        met: u32,
        /// View and place in the step before.
        yaw: f32,
        pitch: f32,
        at: V,
    }
}

/// Turning (radians per second) and moving (metres per second) from which on the figure
/// backs off. Less than that is a hand that corrects its aim.
const TURN: f32 = 0.35;
const WALK: f32 = 0.7;
/// Whoever turns faster than that when pressing the button gets the answer when the turn is
/// over. Three pictures of somebody at three different places would only be a smear.
const FLICK: f32 = 1.6;
/// Seconds it takes to back off, and to return.
const AWAY: f32 = 0.05;
const BACK: f32 = 0.30;
/// From the moment the hand comes to rest to the interrupt that is certain. It is left out if
/// the last one was so many seconds ago, or a trembling hand would call it again and again.
const READY: f32 = 0.08;
const AGAIN: f32 = 0.6;
/// Seconds from the answer to the first interrupt that comes by itself, if the hand has been
/// calm all along, and by how much that varies.
const FIRST: f32 = 0.24;
const SPREAD: f32 = 0.34;
/// Most interrupts within any second, without the answer to the button.
const MOST: usize = 4;
/// How many out of a thousand interrupts show the whole body.
const FITS: f32 = 40.;

/// One moment in which the signal breaks through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    /// Its own number, to pick what it shows.
    pub number: u32,
    /// Seconds since it began, and how long it lasts.
    pub since: f32,
    pub long: f32,
    /// The key fits: the whole body, as it is.
    pub whole: bool,
    /// One of the certain ones, and which: they are seen more often than all others, so what
    /// they show is dealt out in turn.
    pub sure: Option<u32>,
}

/// All interrupts of a hand at rest, in order: the second each begins, and what it is. The
/// first one begins at once.
fn signal(key: u32) -> impl Iterator<Item = (f32, Burst)> {
    let luck = move |n: usize, what: u32| chance(key.wrapping_mul(7919).wrapping_add(n as u32 * 16 + what));
    let cluster = move |n: usize| 1 + (luck(n, 1) * 5.) as usize;
    let mut before = [-9.; MOST];
    let mut left = cluster(0);
    let mut next = 0f32;
    (0usize..).map(move |n| {
        let start = next.max(before[n % MOST] + 1.);
        before[n % MOST] = start;
        let whole = n > 2 && luck(n, 3) * 1000. < FITS;
        let long = match n {
            0 => 0.046 + 0.014 * luck(n, 4),
            _ if whole => 0.032,
            _ => 0.030 + 0.050 * luck(n, 4).powf(1.2),
        };
        left -= 1;
        let pause = if left > 0 {
            0.045 + 0.17 * luck(n, 5).powi(2)
        } else {
            left = cluster(n);
            0.27 + 1.9 * luck(n, 5).powi(3)
        };
        next = start + long + pause;
        (start, Burst { number: key.wrapping_mul(977).wrapping_add(n as u32), since: 0., long, whole, sure: None })
    })
}
/// The answer to the button.
fn answer(key: u32) -> Burst {
    let long = 0.046 + 0.014 * chance(key.wrapping_mul(7919).wrapping_add(9));
    Burst { number: key.wrapping_mul(977).wrapping_add(700), since: 0., long, whole: false, sure: None }
}

impl Cipher {
    /// Move on by `dt` seconds. `aim`: the button is down. `at` is where the player is.
    pub fn follow(&mut self, aim: bool, yaw: f32, pitch: f32, at: V, dt: f32) {
        let turn = poise::wrap(yaw - self.yaw).hypot(pitch - self.pitch) / dt.max(1e-6);
        let walk = (at - self.at).len() / dt.max(1e-6);
        (self.yaw, self.pitch, self.at) = (yaw, pitch, at);
        let ease = (dt * 22.).min(1.);
        self.spin += (turn.min(9.) - self.spin) * ease;
        self.haste += ((turn / TURN).hypot(walk / WALK).min(4.) - self.haste) * ease;
        let calm = self.haste < 1.;
        self.rest = (self.rest + if calm { dt / BACK } else { -dt / AWAY }).clamp(0., 1.);
        let since = self.calm;
        self.calm = if calm { (self.calm + dt).min(999.) } else { 0. };
        self.answer = (self.answer + dt).min(9.);
        self.sure = (self.sure + dt).min(9.);
        if !aim {
            self.age = 0.;
            return;
        }
        if self.age <= 0. {
            if self.key == 0 {
                // Every game begins with a series of its own.
                self.key = yaw.to_bits() ^ at.0.to_bits().rotate_left(9) ^ at.2.to_bits().rotate_left(18);
            }
            self.key = self.key.wrapping_add(1);
            self.owed = true;
        }
        self.age += dt;
        if self.owed && self.spin < FLICK {
            (self.owed, self.answer, self.asked, self.sure) = (false, 0., self.key, 0.);
            self.met = self.met.wrapping_add(1);
        } else if since == 0. && calm {
            self.key = self.key.wrapping_add(1);
        } else if since < READY && self.calm >= READY && self.sure > AGAIN {
            self.sure = 0.;
            self.met = self.met.wrapping_add(1);
        }
    }

    /// Seconds since the list of [`signal`] began, and whether it began because a hand has
    /// come to rest. One that was calm before the button went down has had its answer, and
    /// waits a little longer.
    fn ready(&self) -> (f32, bool) {
        let first = FIRST + SPREAD * chance(self.key.wrapping_mul(31));
        if self.calm > self.age { (self.age - first, false) } else { (self.calm - READY, true) }
    }

    /// Which interrupt was the last one, and how many seconds ago it began. In between hardly
    /// anything changes, so this is also what the time until the next one is known by.
    pub fn last(&self) -> (u32, f32) {
        let a = (answer(self.asked).number, self.answer);
        if self.calm <= 0. {
            return a;
        }
        let (t, _) = self.ready();
        signal(self.key).take_while(|(start, _)| *start <= t).last().map_or(a, |(start, b)| (b.number, t - start))
    }

    /// The interrupt that is going on right now.
    pub fn burst(&self) -> Option<Burst> {
        if self.age <= 0. || self.owed {
            return None;
        }
        let a = answer(self.asked);
        if self.answer < a.long {
            return Some(Burst { since: self.answer, sure: Some(self.met.wrapping_sub(1)), ..a });
        }
        if self.calm <= 0. {
            return None;
        }
        let (t, rested) = self.ready();
        let (n, (start, b)) = signal(self.key).enumerate().take_while(|(_, (start, _))| *start <= t).last()?;
        let since = t - start;
        // The first one after a rest is the certain one, unless there was one just before.
        let certain = n == 0 && rested;
        let counts = !certain || self.sure <= since + 0.02;
        let sure = certain.then(|| self.met.wrapping_sub(1));
        (since < b.long && counts).then_some(Burst { since, sure, ..b })
    }

    /// For pictures: go to the middle of an interrupt that fits, the `n`th one, or to `early`
    /// seconds before that.
    pub fn seek(&mut self, n: usize, early: f32, fits: impl Fn(&Burst) -> bool) {
        if let Some((start, b)) = signal(self.key).take(9000).filter(|(t, b)| *t > early && fits(b)).nth(n) {
            self.go(start + b.long * 0.5 - early);
        }
    }
    /// The same for the `n`th long pause: a moment before it ends.
    pub fn lull(&mut self, n: usize, early: f32) {
        let all: Vec<(f32, Burst)> = signal(self.key).take(9000).collect();
        let ends = all.windows(2).filter(|w| w[1].0 - w[0].0 > 0.5 && w[0].0 > early).map(|w| w[1].0);
        if let Some(end) = { ends }.nth(n) {
            self.go(end - 0.2 - early);
        }
    }
    fn go(&mut self, t: f32) {
        self.calm = READY + t;
        (self.age, self.rest, self.answer, self.owed) = (self.calm + 1., 1., 9., false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    /// Ten minutes of interrupts for each of a few aims: the second each begins, and it.
    fn all() -> Vec<Vec<(f32, Burst)>> {
        (1..40).map(|key| signal(key).take_while(|(t, _)| *t < 600.).collect()).collect()
    }
    /// The button is held while the hand turns as `turn` says, for so many seconds. Returns
    /// the second at which each interrupt began.
    fn played(c: &mut Cipher, seconds: f32, turn: impl Fn(f32) -> f32) -> Vec<f32> {
        let mut starts = Vec::new();
        let mut before = None;
        for i in 0..(seconds / DT) as u32 {
            let t = i as f32 * DT;
            let yaw = c.yaw + turn(t) * DT;
            c.follow(true, yaw, 0., O, DT);
            let now = c.burst().map(|b| b.number);
            if now.is_some() && now != before {
                starts.push(t);
            }
            before = now;
        }
        starts
    }

    /// Most of the time there is nothing, and what there is is short and hard.
    #[test]
    fn interrupts_are_short_and_mostly_there_are_none() {
        let mut share = 0.;
        for one in all() {
            let on: f32 = one.iter().map(|(_, b)| b.long).sum();
            share += on / 600. / all().len() as f32;
            assert!(one.iter().all(|(_, b)| (0.030..=0.0801).contains(&b.long)));
            // One never begins before the last is over.
            assert!(one.windows(2).all(|w| w[1].0 >= w[0].0 + w[0].1.long + 0.04));
        }
        assert!((0.12..0.18).contains(&share), "{share} of the time");
    }

    /// Flicker that is fast or regular is unpleasant to look at.
    #[test]
    fn interrupts_are_rare_and_have_no_beat() {
        for one in all() {
            assert!(one.windows(MOST + 1).all(|w| w[MOST].0 - w[0].0 >= 0.999));
            let gaps: Vec<f32> = one.windows(2).map(|w| w[1].0 - w[0].0).collect();
            let mean = gaps.iter().sum::<f32>() / gaps.len() as f32;
            let spread = (gaps.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / gaps.len() as f32).sqrt();
            assert!(spread > 0.6 * mean, "a beat: {spread} around {mean}");
            assert!(gaps.iter().any(|g| *g > 1.5) && gaps.iter().all(|g| *g < 2.7));
        }
    }

    /// The whole body shows up, but one has to wait for it.
    #[test]
    fn the_key_fits_once_in_a_long_while() {
        let whole: usize = all().iter().flatten().filter(|(_, b)| b.whole).count();
        let every = 600. * 39. / whole as f32;
        assert!((6. ..20.).contains(&every), "every {every} s");
    }

    /// Every press of the button is answered, however short it is.
    #[test]
    fn whoever_presses_the_button_sees_somebody_at_once() {
        let mut c = Cipher::default();
        let mut keys = Vec::new();
        for _ in 0..30 {
            c.follow(false, 0., 0., O, DT);
        }
        for _ in 0..50 {
            for i in 0..60 {
                c.follow(i < 24, 0., 0., O, DT);
                let on = (0..5).contains(&i);
                assert!(!on || c.burst().is_some_and(|b| b.sure.is_some()), "nothing after {i} steps");
                // And that is all of it for a jump that takes a fifth of a second.
                assert!(i < 8 || c.burst().is_none(), "still there after {i} steps");
            }
            keys.push(c.key);
        }
        keys.dedup();
        assert_eq!(keys.len(), 50);
    }

    /// Turn, press, turn on, stop and let go: the way one plays. There is an answer when the
    /// turn is slow enough to see it, and another one a moment after the hand has stopped.
    #[test]
    fn whoever_turns_and_stops_sees_somebody_where_the_turn_ends() {
        for (speed, long) in [(1., 0.5), (2.5, 0.3), (5., 0.2), (8., 0.4)] {
            let mut c = Cipher::default();
            // Turning before the button goes down.
            for i in 0..40 {
                c.follow(false, i as f32 * speed * DT, 0., O, DT);
            }
            let starts = played(&mut c, long + 0.35, |t| if t < long { speed } else { 0. });
            let late: Vec<f32> = starts.iter().copied().filter(|t| *t > long).collect();
            assert!(late.first().is_some_and(|t| *t < long + 0.22), "{speed}: {starts:?}");
            assert_eq!(starts.iter().filter(|t| **t <= long).count(), (speed < FLICK) as usize, "{speed}: {starts:?}");
        }
    }

    /// Turning or walking sends it away at once, and a calm hand brings it back.
    #[test]
    fn it_backs_off_while_the_player_moves() {
        let mut c = Cipher::default();
        let calm = played(&mut c, 5., |_| 0.05);
        assert!(c.rest == 1. && calm.len() > 5, "{calm:?}");
        let turning = played(&mut c, 5., |_| 0.8);
        assert!(c.rest == 0. && turning.iter().all(|t| *t < 0.07), "{turning:?}");
        _ = played(&mut c, 0.7, |_| 0.);
        assert_eq!(c.rest, 1.);
        // Walking does the same without turning.
        for i in 0..90 {
            c.follow(true, c.yaw, 0., X * (i as f32 * DT * 1.4), DT);
            assert!(i < 12 || c.burst().is_none());
        }
        assert_eq!(c.rest, 0.);
    }

    /// A hand that trembles at the limit, and one that hammers on the button.
    #[test]
    fn nobody_can_make_it_flicker_fast() {
        for rhythm in [0.1f32, 0.2, 0.3, 0.45, 0.7, 1.1] {
            let mut c = Cipher::default();
            let starts = played(&mut c, 60., |t| if (t / rhythm) as u32 % 2 == 0 { 1.2 } else { 0. });
            assert!(starts.windows(6).all(|w| w[5] - w[0] >= 0.99), "{rhythm}");
        }
        let mut c = Cipher::default();
        let mut on = 0;
        for i in 0..1200 {
            c.follow(i % 24 < 12, 0., 0., O, DT);
            on += c.burst().is_some() as u32;
        }
        assert!(on < 420, "{on} of 1200 steps");
    }

    /// The certain ones are dealt out in turn, and every game begins with another series.
    #[test]
    fn no_two_games_begin_alike() {
        let mut first = Vec::new();
        for i in 0..20 {
            let mut c = Cipher::default();
            for j in 0..31 {
                c.follow(j == 30, i as f32 * 0.01, 0., X * i as f32, DT);
            }
            assert_eq!(c.burst().unwrap().sure, Some(0));
            first.push(c.key);
        }
        first.sort();
        first.dedup();
        assert_eq!(first.len(), 20);
    }
}

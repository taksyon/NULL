//! Smooth movement on fast displays: pictures between two steps of the simulation.
//!
//! The world moves 120 times a second. A display that shows 240 pictures would get every place
//! twice, and one with 170 some of them once and some twice, which looks like a slight stutter
//! as soon as the player walks sideways past something. So the drawing gets a moment between
//! the last two steps, just as far along as the real time is.
//!
//! The rules never see any of this. What moves is put aside, shown a little earlier than it is,
//! and put back exactly as it was: [`Between::show`] and [`Between::hide`]. The mouse turns the
//! view at once, as before, except in scenes that turn it themselves. Only walking arrives up to one step later, less than a hundredth of
//! a second.
use super::{poise::wrap, *};

/// Faster than this many metres in one step nobody runs or falls. It is a jump: Glitch, a test
/// function, a new game. Those are not smeared.
const JUMP: f32 = 0.5;
/// Nor does a head turn by more than this in one step, in radians.
const FLIP: f32 = 0.3;

/// Between two values that belong together, `t` of the way.
trait Mix: Copy {
    fn mix(self, now: Self, t: f32) -> Self;
}
impl Mix for f32 {
    fn mix(self, now: Self, t: f32) -> Self {
        self + (now - self) * t
    }
}
impl Mix for V {
    fn mix(self, now: Self, t: f32) -> Self {
        self + (now - self) * t
    }
}
/// A clock counts up until something begins anew. Then nothing lies in between.
fn clock(was: f32, now: f32, t: f32) -> f32 {
    if now < was { now } else { was.mix(now, t) }
}
/// A clock that the step itself sets to nothing and then lets run, as the one of a slide: if it
/// began anew, it began when the step did, and the picture part of the way there shows that part
/// of it. Otherwise the picture half way into the first step of a slide would have the eyes
/// of the whole step on a body that is half way, and every second picture would stand still.
fn begun(was: f32, now: f32, t: f32) -> f32 {
    if now < was { now * t } else { was.mix(now, t) }
}
/// Part of a round, 0 to 1, by the shorter way.
fn round(was: f32, now: f32, t: f32) -> f32 {
    let way = (now - was + 0.5).rem_euclid(1.) - 0.5;
    (was + way * t).rem_euclid(1.)
}
fn turn(was: f32, now: f32, t: f32) -> f32 {
    now - wrap(now - was) * (1. - t)
}
/// Mix the named fields of two states of the same thing.
macro_rules! mix {
    ($was:expr, $now:expr, $t:expr; $($f:ident)*) => { $($now.$f = $was.$f.mix($now.$f, $t);)* };
    (clocks $was:expr, $now:expr, $t:expr; $($f:ident)*) => { $($now.$f = clock($was.$f, $now.$f, $t);)* };
}

/// What moves about somebody.
#[derive(Clone, Copy)]
struct Walker {
    p: V,
    face: V,
    cycle: f32,
    trail: f32,
    tread: tread::Tread,
}
impl Walker {
    fn of(b: &Guard) -> Self {
        Self { p: b.b.p, face: b.face, cycle: b.motion.cycle, trail: b.motion.trail, tread: b.motion.tread }
    }
    fn put(self, b: &mut Guard) {
        (b.b.p, b.face) = (self.p, self.face);
        (b.motion.cycle, b.motion.trail, b.motion.tread) = (self.cycle, self.trail, self.tread);
    }
    fn mix(self, mut now: Self, t: f32) -> Self {
        // Whoever stands still, which most do, is where they are.
        if (now.p - self.p).len() > JUMP {
            return now;
        }
        mix!(self, now, t; p trail);
        let face = self.face.mix(now.face, t);
        if face.len() > 0.3 {
            now.face = face.unit();
        }
        now.cycle = round(self.cycle, now.cycle, t);
        let (was, new) = (&self.tread, &mut now.tread);
        // On other floors or in another manner the numbers do not belong together.
        if was.manner == new.manner && was.known && new.known {
            if was.floored == new.floored {
                mix!(was, new, t; body);
            }
            mix!(was, new, t; going braced aside veer steep);
            // In another recording than a moment ago the numbers are about something else.
            let (old, play) = (&was.play, &mut new.play);
            if old.take == play.take {
                mix!(old, play, t; t share);
            }
            if old.old == play.old {
                mix!(old, play, t; old_t old_share);
            }
            new.hips = turn(was.hips, new.hips, t);
            for (was, new) in was.feet.iter().zip(&mut new.feet) {
                mix!(was, new, t; at should drawn up);
                new.yaw = turn(was.yaw, new.yaw, t);
            }
        }
        now
    }
}

/// Everything that moves, at one moment.
#[derive(Clone)]
struct Moment {
    clock: f32,
    p: V,
    low: f32,
    lean: f32,
    duck: f32,
    cycle: f32,
    trail: f32,
    poise: Poise,
    plunge: plunge::Plunge,
    finish: Option<finisher::Finish>,
    slay: Option<assassin::Slay>,
    /// Where the player looks: right and up. The mouse needs no smoothing, but a scene turns the
    /// head as well.
    view: (f32, f32),
    people: Vec<Walker>,
    bolts: Vec<V>,
}
impl Moment {
    fn of(g: &Game) -> Self {
        Self {
            clock: g.clock,
            p: g.b.p,
            low: g.low,
            lean: g.lean,
            duck: g.duck,
            cycle: g.motion.cycle,
            trail: g.motion.trail,
            poise: g.poise,
            plunge: g.plunge,
            finish: g.finish,
            slay: g.assassin.now,
            view: (g.yaw, g.pitch),
            people: g.guards.iter().map(Walker::of).collect(),
            bolts: g.bolts.iter().map(|b| b.p).collect(),
        }
    }
    fn put(&self, g: &mut Game) {
        (g.clock, g.b.p, g.low, g.lean, g.duck) = (self.clock, self.p, self.low, self.lean, self.duck);
        (g.motion.cycle, g.motion.trail) = (self.cycle, self.trail);
        (g.poise, g.plunge, g.finish, g.assassin.now) = (self.poise, self.plunge, self.finish, self.slay);
        (g.yaw, g.pitch) = self.view;
        g.guards.iter_mut().zip(&self.people).for_each(|(b, w)| w.put(b));
        g.bolts.iter_mut().zip(&self.bolts).for_each(|(b, p)| b.p = *p);
    }
    /// The moment that lies `t` of the way from this one to `now`.
    fn mix(&self, now: &Self, t: f32) -> Self {
        let mut to = now.clone();
        // Time itself goes on from the last step instead. Many things remember when they began,
        // and nothing may be seen before it has begun. Rain and fans only need it to be even.
        to.clock = now.clock + (now.clock - self.clock).clamp(0., 0.05) * t;
        if (now.p - self.p).len() < JUMP {
            mix!(self, to, t; p low lean duck trail);
            to.cycle = round(self.cycle, now.cycle, t);
            let (was, new) = (&self.poise, &mut to.poise);
            mix!(clocks was, new, t; clock swing shot fired cast landed tossed hurled click air tuck spent leisure);
            mix!(was, new, t; heft dive armed guard aim carry grab look dial prongs open dry fidget rush crept hung footing rise
                ledge lean turn step velocity);
            // What the eyes and the arms go by when the body crouches or slides (headwork.rs,
            // arms.rs). The eyes follow `low` by way of `bowed`: with one of the two blended and
            // the other not, they stood still in every second picture on a fast display.
            mix!(was, new, t; slid sunk bowed plain);
            new.skid = begun(was.skid, new.skid, t);
            new.lain = begun(was.lain, new.lain, t);
            // The head of a jump (headwork.rs `nod_leap`) begins with the step of the key.
            new.leap = begun(was.leap, new.leap, t);
            new.hips = turn(was.hips, new.hips, t);
            // The pose at the start of a deed belongs to the deed, not to the time.
            mix!(clocks self.plunge, to.plunge, t; cut landed down);
            let mut scene = false;
            // Head over heels, right becomes left within one step. Nothing lies between those.
            let flips = wrap(now.view.0 - self.view.0).abs() > FLIP;
            if let (Some(was), Some(new)) = (&self.finish, &mut to.finish) {
                if was.victim == new.victim && new.since >= was.since {
                    mix!(was, new, t; t since eye neck weight);
                    if !flips {
                        new.tumble.roll = turn(was.tumble.roll, new.tumble.roll, t);
                    }
                    scene = true;
                }
            }
            if let (Some(was), Some(new)) = (&self.slay, &mut to.slay) {
                if was.victim == new.victim && new.t >= was.t {
                    mix!(was, new, t; t eye weight);
                    scene = true;
                }
            }
            if scene && !flips {
                to.view = (turn(self.view.0, now.view.0, t), self.view.1.mix(now.view.1, t));
            }
        }
        if self.people.len() == now.people.len() {
            to.people = self.people.iter().zip(&now.people).map(|(a, b)| a.mix(*b, t)).collect();
        }
        // Shots come and go, and then the numbers in the list belong to others.
        if self.bolts.len() == now.bolts.len() {
            for (was, new) in self.bolts.iter().zip(&mut to.bolts) {
                if (*new - *was).len() < JUMP {
                    *new = was.mix(*new, t);
                }
            }
        }
        to
    }
}

/// Remembers the step before the last one, for the drawing alone.
#[derive(Default)]
pub struct Between {
    was: Option<Moment>,
    /// How things really are, while something else is shown.
    truth: Option<Moment>,
}
impl Between {
    /// Let the time run, and remember how it was before the last step of it.
    pub fn advance(&mut self, g: &mut Game, remainder: &mut f64, elapsed: f64, keys: &[u8]) {
        g.advance(remainder, elapsed, keys, |g| self.was = Some(Moment::of(g)));
    }
    /// Nothing moves, or somebody has loaded another state: show things as they are.
    pub fn forget(&mut self) {
        self.was = None;
    }
    /// Put everything where it is at this moment, between the last two steps. `part` is how much
    /// of the next step has gone by already.
    pub fn show(&mut self, g: &mut Game, part: f32) {
        let Some(was) = &self.was else { return };
        let truth = Moment::of(g);
        was.mix(&truth, part.clamp(0., 1.)).put(g);
        self.truth = Some(truth);
    }
    /// And back again, to the last bit.
    pub fn hide(&mut self, g: &mut Game) {
        if let Some(truth) = self.truth.take() {
            truth.put(g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: usize = 26;
    const D: usize = 7;

    fn whole(g: &Game) -> Vec<(&'static str, Vec<u8>)> {
        g.parts()
    }
    /// How unevenly the eyes move at a frame rate: the longest way from one picture to the next
    /// against the mean one.
    fn uneven(rate: f64, smooth: bool) -> f32 {
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(0., 0., 17.);
        g.cheats.unseen = true;
        let mut keys = [0; 512];
        keys[W] = 1;
        let (mut rest, mut between, mut last, mut ways) = (0., Between::default(), None, vec![]);
        for i in 0..rate as usize {
            between.advance(&mut g, &mut rest, 1. / rate, &keys);
            if smooth {
                between.show(&mut g, (rest / game::STEP) as f32);
            }
            let eye = g.sight().0.flat();
            between.hide(&mut g);
            // Not before the walk has got going.
            if let Some(before) = last.replace(eye).filter(|_| i > rate as usize / 2) {
                ways.push((eye - before).len());
            }
        }
        let mean = ways.iter().sum::<f32>() / ways.len() as f32;
        assert!(mean * rate as f32 > 1., "{} m/s", mean * rate as f32);
        ways.iter().copied().fold(0., f32::max) / mean
    }
    #[test]
    fn walking_looks_even_on_fast_displays() {
        for rate in [240., 170., 144., 90.] {
            let (plain, smooth) = (uneven(rate, false), uneven(rate, true));
            println!("{rate} pictures a second: the longest way is {plain:.2} times the mean, now {smooth:.2}");
            assert!(smooth < 1.12, "{rate}: {smooth}, it was {plain}");
        }
    }
    #[test]
    fn a_picture_between_two_steps_changes_nothing() {
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(0., 0.3, -30.);
        g.cheats.god = true;
        let mut keys = [0; 512];
        let mut between = Between::default();
        let mut rest = 0.;
        for i in 0..1200 {
            keys[W] = (i / 90 % 3 != 0) as u8;
            keys[D] = (i / 70 % 4 == 1) as u8;
            keys[44] = (i % 200 < 20) as u8;
            g.yaw += 0.02 * ((i / 60 % 5) as f32 - 2.);
            if i % 130 == 60 {
                g.attack(i % 260 > 130);
            }
            between.advance(&mut g, &mut rest, 1. / 120., &keys);
            g.sounds.clear();
            if i % 7 == 0 {
                let before = whole(&g);
                between.show(&mut g, (i % 11) as f32 / 10.);
                let (e, ..) = g.sight();
                assert!((e.0 + e.1 + e.2).is_finite());
                assert!(g.guards.iter().all(|b| b.b.p.len().is_finite() && (b.face.len() - 1.).abs() < 0.6));
                between.hide(&mut g);
                for (a, b) in before.iter().zip(whole(&g)) {
                    assert!(a.1 == b.1, "step {i}: {} is not what it was", a.0);
                }
            }
        }
    }
    #[test]
    fn a_jump_through_space_is_not_smeared() {
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(0., 0., 15.);
        let mut between = Between::default();
        between.advance(&mut g, &mut 0., 0.0084, &[0; 512]);
        g.b.p = V(0., 0., 5.);
        between.show(&mut g, 0.5);
        assert_eq!(g.b.p.2, 5.);
        between.hide(&mut g);
    }
    /// The roll at the end of a high fall, at 240 pictures a second. Without the smoothing
    /// every second picture would show the same view again.
    #[test]
    fn a_scene_turns_the_view_in_every_picture() {
        let still = |smooth: bool| {
            let mut g = finisher::tests::above(5.);
            g.nodding = 1.;
            g.choke();
            let (mut rest, mut between, mut last) = (0., Between::default(), V(0., 0., 0.));
            let (mut same, mut all) = (0, 0);
            for _ in 0..700 {
                between.advance(&mut g, &mut rest, 1. / 240., &[0; 512]);
                g.sounds.clear();
                if smooth {
                    between.show(&mut g, (rest / game::STEP) as f32);
                }
                let (view, rolls) = (g.dir(), g.rolling().is_some_and(|f| f.t > 0.1 && f.t < 0.9));
                between.hide(&mut g);
                if rolls {
                    all += 1;
                    same += ((view - last).len() < 1e-5) as i32;
                }
                last = view;
            }
            assert!(all > 100, "{all} pictures of a roll");
            same as f32 / all as f32
        };
        let (plain, smooth) = (still(false), still(true));
        println!("{:.0} % of the pictures were the same as before, now {:.0} %", plain * 100., smooth * 100.);
        assert!(plain > 0.3 && smooth < 0.05, "{plain} {smooth}");
    }
}

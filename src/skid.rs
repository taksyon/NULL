//! What the ground gives back to somebody who slides over it or runs hard: spray on the wet street, a scuff of dust indoors.
//!
//! All of it follows the speed. A slide begins with nothing, throws the most while it is
//! fast, and has thrown its last drop before it ends: nothing here may look switched on or
//! off. The sound of the slide (audio/skid.rs) reads the same number, so ear and eye agree.
//!
//! None of this is a rule. The drops are the water drops of stains.rs, which leave no mark,
//! and nobody hears or sees them but the player.
use crate::audio::{Cue, Floor};
use crate::level::level;
use crate::math::chance;
use crate::stains::Jet;
use crate::physics::{bounds, near};
use crate::{Block, Game, V, Y};

/// Seconds a slide lasts if nothing ends it before.
pub const LASTS: f32 = 0.75;
/// Below this speed a slide is over, in m/s.
pub const SLOWEST: f32 = 2.6;
/// Faster than this a slide can begin, in m/s, and the push it begins with.
pub const FAST: f32 = 6.2;
pub const PUSH: f32 = 2.2;
/// A slide out of the landing of a sprint jump is this part of one from the ground: of the
/// speed it begins with, push included, and of the time it lasts. At a sprint of 8 m/s that
/// is 9.2 m/s instead of 10.2, 0.68 s instead of 0.75 and 4.6 m of way instead of 5.6.
pub const LANDING: f32 = 0.9;
/// A jump that came down from higher than this, in metres from its highest point to the
/// landing, ends on the feet: that landing needs the knees. A jump on the flat falls 1.3 m,
/// one with AIR STEP 2.2 m.
pub const FALL: f32 = 3.;

/// Seconds after a slide was ended by a new press of CROUCH in which a new slide begins
/// without the push of a fresh start. A slide ended that way has lost nothing of its push
/// yet, so without this a key tapped fast would be a faster way to run than the sprint.
pub const DUG: f32 = 0.5;

/// Drops for each metre of a slide at full strength.
const DROPS: f32 = 200.;
/// Wisps of mist for each metre on the wet street, and of dust on dry stone.
const WISPS: f32 = 11.;
const DUST: f32 = 7.;
/// So many drops of water may be in the air at once. Blood has room for 720 (stains.rs),
/// and a slide through a fight must not take that room away: water stops here, and where
/// blood already fills the air there is no spray at all.
const WET: usize = 320;
/// Never more wisps than this.
const WAKE: usize = 150;
/// Seconds a wisp of mist hangs, and one of dust.
pub const MIST_LASTS: f32 = 0.3;
pub const DUST_LASTS: f32 = 0.85;
/// Dust of a slide: the part of the slide's speed it has at first, how fast it goes out to
/// the side in m/s, and how far ahead of the leading foot of the rules it is born at most
/// (the boot of the picture lies further out than that foot).
const DUST_ALONG: f32 = 0.5;
const DUST_OUT: f32 = 1.0;
const DUST_AHEAD: f32 = 0.5;
/// Seconds the legs need after a slide to be at a full run again, and what they add to the
/// speed meanwhile at most, in m/s for each second. At the end of a slide the speed is down to
/// about 5.5 m/s. Legs that were at 8 m/s again within a twentieth of a second made that a
/// slow-down and then a tug. Spread over a quarter of a second it is one pull.
pub const REGAIN: f32 = 0.25;
/// Switched off. The soft start took the tug out of the picture, but for its quarter second
/// the run could not turn a corner, and what it held back could begin a slide out of a slow
/// scrape along a wall (src/doubts18.rs has both as tests). Until those are repaired the
/// legs are as they always were, and the tests that need the soft start are set aside.
pub const SOFT_START: bool = false;
const PICK_UP: f32 = 13.;
/// The last part of that time, in which the limit opens up.
const LET_GO: f32 = 0.06;
#[cfg(test)]
thread_local!(static OLD_LEGS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

thread_local! {
    /// The latest answer of `rained_on`: the cell, the step it was found in, the answer.
    static KEPT: std::cell::Cell<((i32, i32, i32), u32, bool)> = const { std::cell::Cell::new(((i32::MIN, 0, 0), 0, false)) };
    /// How often the long way was gone, and a switch for tests that makes every question go it.
    static ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static FRESH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A wisp in `Game.wake`: its strength 0..1, whether it is dust, and a number of its own.
pub fn wisp(tag: u32) -> (f32, bool, f32) {
    ((tag & 255) as f32 / 255., tag & 256 != 0, (tag >> 9) as f32 / (1 << 23) as f32)
}

/// Which wisp of its slide this one is, counted round in fours (the last two bits of its number).
fn nth(tag: u32) -> u32 {
    (tag >> 9) & 3
}

impl Game {
    /// The ground is wet here: under the open sky, with nothing built above it, or within
    /// three metres of such a place. Under a footbridge across the street the water runs
    /// and blows in from both sides, and the street is drawn as wet there too.
    ///
    /// Finding that out goes through every solid of the world five times, and a slide asks
    /// on every step, its sound on every picture and a run on every footstep. So the answer
    /// is kept for the half metre the question was about, for a second at most: whoever
    /// slides across the street asks the world ten times and not a hundred.
    pub fn rained_on(&self, p: V) -> bool {
        let cell = ((p.0 * 2.).floor() as i32, (p.1 * 2.).floor() as i32, (p.2 * 2.).floor() as i32);
        let kept = KEPT.get();
        if kept.0 == cell && self.beat.wrapping_sub(kept.1) < 120 && !FRESH.get() {
            return kept.2;
        }
        // The middle of the cell, so that the answer is the same wherever in it one asks.
        let mid = V(cell.0 as f32 * 0.5 + 0.25, p.1, cell.2 as f32 * 0.5 + 0.25);
        let wet = self.open_sky(mid);
        KEPT.set((cell, self.beat, wet));
        wet
    }
    /// The long way to the answer of `rained_on`.
    fn open_sky(&self, p: V) -> bool {
        ASKED.set(ASKED.get() + 1);
        let open = level().zones.iter().find(|z| z.holds(p)).map_or(1., |z| z.open);
        let roofed = |p: V| {
            self.w.iter().any(|b| {
                b.p.1 - b.h.1 > p.1 + 1. && b.p.1 - b.h.1 < p.1 + 9. && (b.p.0 - p.0).abs() < b.h.0 && (b.p.2 - p.2).abs() < b.h.2
            })
        };
        open > 0.5 && (!roofed(p) || [V(3., 0., 0.), V(-3., 0., 0.), V(0., 0., 3.), V(0., 0., -3.)].iter().any(|d| !roofed(p + *d)))
    }
    /// What a body sliding at `p` lies on. Wet ground counts as water, whatever is below it.
    pub fn skid_floor(&self, p: V) -> Floor {
        match self.floor_at(p) {
            Floor::Carpet => Floor::Carpet,
            _ if self.rained_on(p) => Floor::Water,
            floor => floor,
        }
    }
    /// How hard the player is sliding at this moment, 0..1, and on what. `None` unless there
    /// is a slide on the ground.
    pub fn skidding(&self) -> Option<(Floor, f32)> {
        if self.slide <= 0. || !self.b.ground {
            return None;
        }
        let speed = self.b.v.flat().len();
        // It starts and ends at nothing: a tenth of a second to get the body down, and the
        // last sixth of a second it is already rising.
        let begun = ((LASTS - self.slide) / 0.09).clamp(0., 1.);
        let ending = (self.slide / 0.17).clamp(0., 1.);
        let fast = ((speed - SLOWEST) / 6.).clamp(0., 1.);
        Some((self.skid_floor(self.b.p), begun * ending * fast))
    }
    /// Just out of a slide the legs cannot add all the missing speed at once. Braking and
    /// turning are as quick as ever: only getting faster is held back.
    pub(crate) fn found_legs(&self, push: V, wish: V, dt: f32) -> V {
        let most = PICK_UP * dt;
        #[cfg(test)]
        if OLD_LEGS.get() {
            return push;
        }
        if self.regain <= 0. || !self.b.ground || wish.len() <= self.b.v.flat().len() || push.len() <= most {
            return push;
        }
        // The last moments let more and more through, so that legs still far from their
        // run (a slide that scraped along a wall) are not let go in one step at the end.
        let most = most * (LET_GO / self.regain).max(1.);
        if push.len() <= most {
            return push;
        }
        push.unit() * most
    }
    /// What the soft start holds back: the speed the legs would have had without it, less the
    /// speed they have. `push` is what they would add in this step at full strength, `soft`
    /// what they really add, `k` the share of the missing speed a step makes up. Both close
    /// in on the same run, so the debt shrinks by itself, and it is gone with the soft start.
    pub(crate) fn owes(&self, push: V, soft: V, k: f32) -> V {
        #[cfg(test)]
        if OLD_LEGS.get() {
            return V(0., 0., 0.);
        }
        if self.regain <= 0. {
            return V(0., 0., 0.);
        }
        self.owed * (1. - k) + push - soft
    }
    /// The speed a new slide is judged by and begins with: the real one, and on top what
    /// the soft start after the last slide holds back. Before the soft start there was
    /// nothing held back, so slides chain exactly as early as they did then. Somebody a wall
    /// has stopped is owed nothing: he is too slow for reasons of his own.
    pub(crate) fn slide_speed(&self) -> V {
        let real = self.b.v.flat();
        if self.regain > 0. && real.len() >= SLOWEST { real + self.owed } else { real }
    }
    /// The mist and dust of a slide drift on and thin out, also after it is over.
    pub(crate) fn wake_drifts(&mut self, dt: f32) {
        if self.wake.is_empty() {
            return;
        }
        for (p, v, age, tag) in &mut self.wake {
            let dust = wisp(*tag).1;
            *age += dt;
            *p = *p + *v * dt;
            // Air stops dust within a hand's breadth or two, and it sinks slowly. Water is
            // heavier: it flies a flat arc and is back at the ground when it is gone.
            *v = *v * (1. - if dust { 5. } else { 3.6 } * dt) - Y * (if dust { 0.12 } else { 4. } * dt);
        }
        self.wake.retain(|w| w.2 < if wisp(w.3).1 { DUST_LASTS } else { MIST_LASTS });
    }
    /// One step of a slide: whatever the ground throws up.
    pub(crate) fn skid(&mut self, dt: f32) {
        let Some((floor, much)) = self.skidding() else { return };
        let v = self.b.v.flat();
        let (speed, way) = (v.len(), v.unit());
        let side = V(-way.2, 0., way.0);
        let seed = self.beat.wrapping_mul(2971);
        let r = |k: u32| chance(seed.wrapping_add(k));
        // So many in this step: the part behind the point comes as a chance.
        let count = |each: f32, k: u32| {
            let n = each * much * speed * dt;
            n as usize + (r(k) < n.fract()) as usize
        };
        // The leading foot is the bow, the hip drags behind it.
        let foot = self.b.p + way * 0.72 + Y * 0.03;
        let hip = self.b.p + way * 0.08 + Y * 0.03;
        match floor {
            Floor::Water => {
                let deep: f32 = if self.pool_at(self.b.p).is_some() { 1.7 } else { 1. };
                // The first half is the bow wave: the feet plough into the water and push it
                // ahead and out, nearly as fast as the body. Later it only trails.
                let early = ((self.slide - 0.3) / 0.3).clamp(0., 1.);
                // Mist: a sheet along both sides that hangs in the light for a moment.
                for k in 0..count(WISPS * deep.sqrt(), 5) as u32 {
                    let q = |j: u32| r(70 + k * 9 + j);
                    // Wisps are counted through the whole slide, and the count travels in
                    // the wisp before: bow left, trail left, bow right, trail right. A step
                    // rarely makes more than one, so counting within a step gave nearly
                    // all of them the same part.
                    let nth = self.wake.last().map_or(0, |w| nth(w.3) + 1) % 4;
                    let hand = if nth < 2 { -1. } else { 1. };
                    // Every second one of the early ones is squirted out ahead of the feet
                    // and well out to its side, faster than the body: those are the ones
                    // the eyes see, low in the two corners of the picture and never in its
                    // middle. The others fall behind, and start beside the shin: from the
                    // toes they lay a while in the lower middle of the picture. All of it leaves the floor at a
                    // shallow angle, as water does that a body at this speed pushes aside,
                    // and none of it gets higher than a shin.
                    let bow = if nth % 2 == 0 { early } else { 0. };
                    let ahead = speed * (0.42 + 0.3 * q(0) + (0.65 + 0.45 * q(0)) * bow);
                    let v = way * ahead + side * (hand * (0.9 + 1.3 * q(1) + 2.6 * bow)) + Y * (0.6 + 0.6 * q(2) + 0.2 * bow);
                    let from = foot + side * (hand * (0.24 + 0.1 * q(3) + 0.14 * bow)) + way * (0.35 * bow - (0.35 + 0.5 * q(4)) * (1. - bow));
                    if self.wake.len() < WAKE {
                        let luck = (seed.wrapping_add(k * 977) % (1 << 23)) & !3 | nth;
                        self.wake.push((from, v, 0., (much * 255.) as u32 | luck << 9));
                    }
                }
                let n = count(DROPS * deep, 1).min(WET.saturating_sub(self.spurts.len()));
                if n == 0 {
                    return;
                }
                // A low fan to both sides at once: forwards and out from the foot, flat from
                // the hip. The bow fan leaves well to the side and stays low, so that it
                // passes the eyes at both sides and not through them. A step with a single
                // drop gives it to one side by chance.
                let first = if r(2) < 0.5 { -1. } else { 1. };
                for (hand, n) in [(first, n.div_ceil(2)), (-first, n / 2)] {
                    let bow = Jet {
                        way: way * (0.5 + 0.45 * early) + side * (1.15 * hand) + Y * (0.34 + 0.06 * early),
                        wide: 0.26,
                        pace: (0.14 * speed, (0.56 + 0.75 * early) * speed),
                        size: (2.6, 11. * deep),
                        many: n.div_ceil(2),
                        row: 1,
                    };
                    let drag = Jet {
                        way: way * 0.25 - side * hand + Y * 0.4,
                        wide: 0.3,
                        pace: (0.1 * speed, 0.38 * speed),
                        size: (2.4, 9. * deep),
                        many: n / 2,
                        row: 1,
                    };
                    self.gush(None, foot + side * (0.16 * hand), &[bow]);
                    self.gush(None, hip - side * (0.2 * hand), &[drag]);
                }
            }
            // Steel gives nothing to see. Sparks from buckles were written once and never
            // looked at in a picture, so they are off until somebody has judged them; the
            // sound of steel (audio/skid.rs) carries it alone.
            Floor::Metal | Floor::Duct => {}
            Floor::Carpet => {}
            Floor::Stone | Floor::Glass => {
                // Dry and swept: a little dust from under the boots, low, pale and soon gone.
                // It is a haze and no spark: nothing in it glows. The boot drags it along
                // for a moment and pushes it out to both sides, as it does the water
                // outside: born beside the boot and going most of its speed, a wisp stays in
                // the picture for a quarter of a second as a streak that falls behind.
                // Born under the knee and left lying, it was gone from the eyes' picture
                // after four pictures and only ever a smudge.
                for k in 0..count(DUST, 4) as u32 {
                    let q = |j: u32| r(40 + k * 7 + j) * 2. - 1.;
                    let out = if q(0) < 0. { -1. } else { 1. };
                    let v = way * (speed * (DUST_ALONG + 0.25 * q(3).abs())) + side * (out * DUST_OUT * (0.5 + 0.8 * q(0).abs())) + Y * (0.05 + 0.12 * q(1).abs());
                    if self.wake.len() < WAKE {
                        let tag = (much * 255.) as u32 | 256 | (seed.wrapping_add(k * 977) % (1 << 23)) << 9;
                        self.wake.push((foot + side * (out * (0.17 + 0.13 * q(2).abs())) + way * (DUST_AHEAD - 0.3 * q(3).abs()), v, 0., tag));
                    }
                }
            }
        }
    }
    /// The first step on the ground after a sprint jump, with the keys of a slide held
    /// (`held`: CROUCH, SPRINT and forward): does the landing go straight into a slide? Not
    /// with somebody over the shoulder, not from high up, and not when the fall ended in a
    /// cut, on somebody or in a scene: those landings are their own.
    pub(crate) fn lands_sliding(&self, held: bool) -> bool {
        let own = self.plunge.armed.is_some() || self.plunge.landed < 0.6 || self.pounce.is_some() || self.finish.is_some_and(|f| !f.over) || self.slays() || self.staged();
        self.dashed && held && !own && self.carry.is_none() && self.mantle.is_none() && self.plunge.top - self.b.p.1 <= FALL
    }
    /// Falling towards such a landing, with all its keys held and the ground a fifth of a
    /// second away: for the picture only, which lets the arms go back to those of the sprint
    /// and the legs reach ahead before the boots touch (glide.rs, poise.rs). The way up is a
    /// jump like any other, and so is the long way down from a roof.
    pub(crate) fn slide_comes(&self, keys: &[u8], w: &[Block]) -> bool {
        let held = self.crouch && keys[225] != 0 && keys[26] != 0;
        if self.b.ground || self.slide > 0. || self.b.v.1 > -3. || self.b.v.flat().len() <= FAST || !self.lands_sliding(held) {
            return false;
        }
        // As far as a fall of that speed gets in 0.2 s, felt out a hand's width at a time: how
        // far down the ground really is decides whether the whole fall is short enough.
        let reach = 0.45 - self.b.v.1 * 0.2;
        let near = near(w, self.b.p - Y * (reach * 0.5), self.stance(), reach);
        let fallen = self.plunge.top - self.b.p.1;
        (1..).map(|i| i as f32 * 0.1).take_while(|d| *d <= reach && fallen + d <= FALL + 0.1).any(|d| near.iter().any(|b| b.overlaps(bounds(self.b.p - Y * d, self.stance()))))
    }
    /// The moment a slide begins: the weight comes down.
    pub(crate) fn skid_begins(&mut self) {
        self.sounds.push(Cue::Skid(self.skid_floor(self.b.p)));
    }
    /// The moment a slide is over on the ground: a boot finds hold again. A jump out of it
    /// has its own sound.
    /// The slide is ended on purpose, into a crouch: the boots dig in.
    pub(crate) fn dig_in(&mut self) {
        // Crouched from this step on, or the key would count as the start of a new slide.
        self.crouch = true;
        self.slide = 0.;
        self.dug = DUG;
        self.skid_ends();
    }
    pub(crate) fn skid_ends(&mut self) {
        if self.b.ground {
            self.sounds.push(Cue::Foothold(self.skid_floor(self.b.p)));
        }
    }
    /// A foot comes down on wet ground: a few drops at a walk, a small splash at a run, none
    /// for somebody who creeps.
    pub(crate) fn kick_up(&mut self, sprint: bool) {
        if self.crouch || self.floor_at(self.b.p) == Floor::Carpet || !self.rained_on(self.b.p) {
            return;
        }
        let v = self.b.v.flat();
        let (speed, way) = (v.len(), v.unit());
        let side = V(-way.2, 0., way.0);
        let deep = self.pool_at(self.b.p).is_some();
        let hand = if chance(self.beat.wrapping_mul(613)) < 0.5 { -1. } else { 1. };
        let many = match (sprint, deep) {
            (true, true) => 26,
            (true, false) => 14,
            (false, true) => 10,
            (false, false) => 4,
        };
        // The sole pushes it out forwards and to the sides, and never up to the knee.
        let splash = Jet {
            way: way * 0.5 + Y * 0.7,
            wide: 0.95,
            pace: (0.06 * speed + 0.3, 0.22 * speed + 0.7),
            size: (0.6, if deep { 3.4 } else if sprint { 2.2 } else { 1.4 }),
            many,
            row: 1,
        };
        let splash = Jet { many: many.min(WET.saturating_sub(self.spurts.len())), ..splash };
        self.gush(None, self.b.p + side * (0.11 * hand) + way * 0.1 + Y * 0.03, &[splash]);
        if !deep {
            self.sounds.push(Cue::Wet(if sprint { 1. } else { 0.35 }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 26;
    const SHIFT: i32 = 225;
    const CTRL: i32 = 224;

    fn keys(held: &[i32]) -> [u8; 512] {
        let mut all = [0; 512];
        for k in held {
            all[*k as usize] = 1;
        }
        crate::keys::Keys::default().held(&all, 0)
    }

    /// Run north from `p` and slide. Returns the most drops, dust and sparks that were in
    /// the air, and every sound.
    fn slide_at(p: V, then: impl Fn(&mut Game, usize)) -> (Game, [usize; 3], Vec<Cue>) {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        (g.b.p, g.yaw) = (p, 0.);
        let (mut most, mut heard) = ([0; 3], Vec::new());
        for step in 0..300 {
            let held: &[i32] = match step {
                0..=129 => &[W, SHIFT],
                130..=160 => &[W, SHIFT, CTRL],
                _ => &[],
            };
            g.tick(1. / 120., &keys(held));
            then(&mut g, step);
            if step >= 130 {
                most = [most[0].max(g.spurts.len()), most[1].max(g.fx.len()), most[2].max(g.glints.len())];
                heard.extend(g.sounds.iter().copied());
            }
            g.sounds.clear();
        }
        (g, most, heard)
    }

    #[test]
    fn a_slide_on_the_wet_street_throws_spray_that_follows_the_speed_and_is_gone_soon_after() {
        let street = V(0., 0., 15.);
        assert!(Game::new().rained_on(street));
        let seen = std::cell::RefCell::new(Vec::new());
        let (g, most, heard) = slide_at(street, |g, step| {
            if g.slide > 0. {
                seen.borrow_mut().push((step, g.skidding().map_or(0., |s| s.1), g.spurts.len()));
            }
        });
        let seen = seen.into_inner();
        assert!(most[0] > 40 && most[0] < 600, "{most:?}");
        // Nothing in the first step and nothing in the last one: it begins and ends at nothing.
        let (first, last) = (seen[0], seen[seen.len() - 1]);
        assert!(first.1 < 0.15 && last.1 < 0.15, "{first:?} {last:?}");
        assert!(seen.iter().any(|s| s.1 > 0.6), "never strong");
        assert!(seen.windows(2).all(|w| (w[1].1 - w[0].1).abs() < 0.12), "a jump in strength");
        assert!(g.spurts.is_empty() && g.slide <= 0., "drops stay in the air");
        assert!(heard.contains(&Cue::Skid(Floor::Water)) && heard.contains(&Cue::Foothold(Floor::Water)), "{heard:?}");
        // No drop flies higher than a knee.
        assert!(g.stains.is_empty(), "water leaves marks");
    }

    #[test]
    fn the_mist_of_a_slide_goes_to_both_sides_in_turn_and_every_second_wisp_is_squirted_ahead() {
        let wisps = std::cell::RefCell::new(Vec::new());
        slide_at(V(0., 0., 15.), |g, _| {
            let mut all = wisps.borrow_mut();
            for w in g.wake.iter().filter(|w| w.2 < 0.009) {
                // Sideways speed (the run goes north, east is +x), and speed ahead as a share of the body's.
                all.push((w.1 .0, -w.1 .2 / g.b.v.flat().len(), g.slide));
            }
        });
        let all = wisps.into_inner();
        let early: Vec<_> = all.iter().filter(|w| w.2 > 0.45).collect();
        assert!(early.len() >= 6, "{} wisps in the first moments", early.len());
        let (left, right) = (all.iter().filter(|w| w.0 < 0.).count(), all.iter().filter(|w| w.0 > 0.).count());
        assert!(left.abs_diff(right) <= 2, "{left} to the left, {right} to the right");
        // The bow wisps keep up with the body or pass it, the others fall behind.
        let bow = early.iter().filter(|w| w.1 > 0.74).count();
        assert!(bow.abs_diff(early.len() - bow) <= 2, "{bow} of {} ahead", early.len());
        assert!(early.iter().any(|w| w.1 > 0.74 && w.0 < -2.) && early.iter().any(|w| w.1 > 0.74 && w.0 > 2.), "the bow wisps do not go out to both sides");
    }

    #[test]
    fn nobody_sliding_costs_nothing() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        for _ in 0..240 {
            g.tick(1. / 120., &keys(&[]));
        }
        assert!(g.skidding().is_none() && g.spurts.is_empty() && g.fx.is_empty());
    }

    #[test]
    fn indoors_a_slide_throws_no_water() {
        let mut g = Game::new();
        let lobby = crate::cheats::PLACES.iter().find(|p| p.0 == "LOBBY").expect("the lobby").1 - crate::Z * 2.;
        assert!(!g.rained_on(lobby), "rain in the lobby");
        // A slide through it, put there by hand: the hall is too full for a run-up.
        (g.menu, g.b.p, g.b.v, g.b.ground, g.slide) = (false, lobby, V(0., 0., -8.), true, 0.5);
        assert!(matches!(g.skidding(), Some((floor, much)) if floor != Floor::Water && much > 0.5));
        for _ in 0..30 {
            g.beat += 1;
            g.skid(1. / 120.);
        }
        assert!(g.spurts.is_empty(), "water indoors");
        g.kick_up(true);
        assert!(g.spurts.is_empty() && g.sounds.is_empty(), "a splash indoors");
    }

    #[test]
    fn a_slide_that_ends_in_a_jump_has_no_boot_scrape_and_its_spray_stops() {
        const SPACE: i32 = 44;
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        (g.b.p, g.yaw) = (V(0., 0., 15.), 0.);
        let mut heard = Vec::new();
        for step in 0..200 {
            let held: &[i32] = match step {
                0..=129 => &[W, SHIFT],
                130..=150 => &[W, SHIFT, CTRL],
                151..=154 => &[W, SHIFT, SPACE],
                _ => &[W],
            };
            if step == 151 {
                g.key(crate::keys::Keys::default().heard(SPACE, &g));
            }
            g.tick(1. / 120., &keys(held));
            if step == 156 {
                assert!(g.slide <= 0. && !g.b.ground && g.skidding().is_none());
            }
            heard.append(&mut g.sounds);
        }
        assert!(!heard.iter().any(|c| matches!(c, Cue::Foothold(_))), "{heard:?}");
    }

    #[test]
    fn a_sprint_on_the_wet_street_splashes_more_than_a_walk() {
        let drops = |held: &[i32]| {
            let mut g = Game::new();
            g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
            (g.b.p, g.yaw) = (V(0., 0., 15.), 0.);
            let (mut thrown, mut loud) = (0, 0f32);
            for _ in 0..240 {
                let before = g.spurts.len();
                g.tick(1. / 120., &keys(held));
                thrown += g.spurts.len().saturating_sub(before);
                for c in g.sounds.drain(..) {
                    if let Cue::Wet(l) = c {
                        loud = loud.max(l);
                    }
                }
            }
            (thrown, loud)
        };
        let (walk, run, creep) = (drops(&[W]), drops(&[W, SHIFT]), drops(&[W, CTRL]));
        assert!(walk.0 > 0 && run.0 > 3 * walk.0 && creep.0 == 0, "{walk:?} {run:?} {creep:?}");
        assert!(run.1 > walk.1 && walk.1 > 0.);
    }

    /// A slide with SPRINT held all the way. Returns how far the slide itself carried, how far
    /// the player is 0.3 s after it, the speed then, and the largest gain of speed in one
    /// step after the slide, in m/s.
    fn slide_and_run_on() -> (f32, f32, f32, f32) {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        (g.b.p, g.yaw) = (V(0., 0., 15.), 0.);
        let (mut from, mut slid, mut tug, mut left) = (0., 0., 0f32, 36);
        for step in 0..400 {
            let held: &[i32] = if (138..=174).contains(&step) { &[W, SHIFT, CTRL] } else { &[W, SHIFT] };
            let (was, before) = (g.slide, g.b.v.flat().len());
            g.tick(1. / 120., &keys(held));
            if was <= 0. && g.slide > 0. {
                from = g.b.p.2;
            }
            if from != 0. && g.slide <= 0. && left > 0 {
                if slid == 0. {
                    slid = from - g.b.p.2;
                }
                tug = tug.max(g.b.v.flat().len() - before);
                left -= 1;
                if left == 0 {
                    return (slid, from - g.b.p.2, g.b.v.flat().len(), tug);
                }
            }
        }
        panic!("no slide");
    }

    #[test]
    // Needs the soft start after a slide, which is switched off (skid::SOFT_START).
    #[ignore]
    fn after_a_slide_the_run_comes_back_as_one_pull_and_not_as_a_tug() {
        OLD_LEGS.set(true);
        let old = slide_and_run_on();
        OLD_LEGS.set(false);
        let new = slide_and_run_on();
        println!("slide m, after 0.3 s m, speed then, most gain a step: old {old:.3?} new {new:.3?}");
        // The slide itself is the same to the centimetre: only what follows is softer.
        assert!((new.0 - old.0).abs() < 0.01, "{old:?} {new:?}");
        // A third of a second later the run is back, and nearly where it was before.
        assert!(new.2 > 7.6, "still slow: {new:?}");
        assert!(old.1 - new.1 < 0.25 && new.1 <= old.1, "{old:?} {new:?}");
        // No step adds more than a quarter of what the old legs added in their hardest one.
        assert!(new.3 < 0.3 * old.3 && new.3 < 0.12, "{old:?} {new:?}");
    }

    /// Four slides in a row with SPRINT held all the time, CROUCH pressed for six steps each
    /// time, the next press `gap` steps after the slide before has ended. Returns for every
    /// slide that began the step it began at, how far it carried, how fast it began and
    /// how far from the start of the run.
    fn chain(gap: usize) -> Vec<(usize, f32, f32, f32)> {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        (g.b.p, g.yaw) = (V(0., 0., 15.), 0.);
        let (mut slides, mut from, mut press) = (Vec::new(), 0., 138);
        for step in 0..700 {
            let held: &[i32] = if (press..press + 6).contains(&step) { &[W, SHIFT, CTRL] } else { &[W, SHIFT] };
            let was = g.slide;
            g.tick(1. / 120., &keys(held));
            if was <= 0. && g.slide > 0. {
                from = g.b.p.2;
                slides.push((step, 0., g.b.v.flat().len(), 15. - g.b.p.2));
            }
            if was > 0. && g.slide <= 0. {
                slides.last_mut().unwrap().1 = from - g.b.p.2;
                press = step + 1 + gap;
            }
            if step == press + 5 && g.slide <= 0. || slides.len() == 4 && g.slide <= 0. {
                break;
            }
        }
        slides
    }

    /// The numbers of the old rules here were measured with the build of the day before the
    /// soft start came, and are the same as this build gives with the soft start taken out.
    #[test]
    fn slides_chain_as_early_and_carry_as_far_as_before_the_soft_start() {
        for gap in 0..8 {
            OLD_LEGS.set(true);
            let old = chain(gap);
            OLD_LEGS.set(false);
            let new = chain(gap);
            println!("{gap} steps after a slide: old {old:.3?}\n   new {new:.3?}");
            // Too early is too early in both, and early enough in both. (A third slide needs
            // a step more than a second one, because the second is slower: it always did.)
            assert_eq!(old.len(), [1, 1, 1, 2, 4, 4, 4, 4][gap], "the old rules at {gap} steps");
            assert_eq!(new.len(), old.len(), "{gap} steps after a slide");
            for (a, b) in old.iter().zip(&new) {
                assert_eq!(a.0, b.0, "{gap}: begins at another step");
                assert!((a.1 - b.1).abs() < 0.005, "{gap}: carries {} m and not {} m", b.1, a.1);
                assert!((a.2 - b.2).abs() < 0.005, "{gap}: begins at {} m/s and not {} m/s", b.2, a.2);
            }
            // All that is left of the soft start is the ground lost between two slides.
            for (n, (a, b)) in old.iter().zip(&new).enumerate() {
                let behind = a.3 - b.3;
                assert!(behind >= 0. && behind <= 0.09 * n as f32, "{gap}: slide {n} begins {behind} m behind");
            }
        }
    }

    /// Head first into the brick wall east of the start, then round and away.
    #[test]
    fn a_slide_that_a_wall_stopped_leaves_no_soft_start_and_the_run_away_is_the_old_one() {
        let run = || {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.cams.iter_mut().for_each(|c| c.dead = true);
            (g.b.p, g.yaw) = (V(0., 0., 15.), 90.0f32.to_radians());
            for step in 0..200 {
                let held: &[i32] = if (66..80).contains(&step) { &[W, SHIFT, CTRL] } else { &[W, SHIFT] };
                let was = g.slide;
                g.tick(1. / 120., &keys(held));
                if was > 0. && g.slide <= 0. {
                    assert!(was > 0.3 && g.b.p.0 > 5.5, "the wall did not end it: {was} s left at {:?}", g.b.p);
                    assert!(g.regain == 0., "a soft start of {} s after a wall", g.regain);
                    break;
                }
                assert!(step < 199, "no slide into the wall: {:?}", g.b.p);
            }
            g.yaw = 270.0f32.to_radians();
            (0..40).map(|_| { g.tick(1. / 120., &keys(&[W, SHIFT])); g.b.v.flat().len() }).collect::<Vec<f32>>()
        };
        OLD_LEGS.set(true);
        let old = run();
        OLD_LEGS.set(false);
        assert_eq!(old, run());
    }

    /// A slide that scraped along a wall can end by time at 3 m/s. The quarter of a second
    /// is too short for those legs, and they used to be let go with a jolt at its end.
    #[test]
    fn legs_far_from_their_run_are_let_go_little_by_little_and_not_in_one_step() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.iter_mut().for_each(|c| c.dead = true);
        (g.b.p, g.yaw) = (V(0., 0., 15.), 0.);
        g.tick(1. / 120., &keys(&[]));
        (g.b.v, g.regain) = (V(0., 0., -3.), REGAIN);
        let (mut most, mut jerk, mut last) = (0f32, 0f32, PICK_UP / 120.);
        for _ in 0..60 {
            let before = g.b.v.flat().len();
            g.tick(1. / 120., &keys(&[W, SHIFT]));
            let gain = g.b.v.flat().len() - before;
            (most, jerk, last) = (most.max(gain), jerk.max(gain - last), gain);
        }
        println!("most gain in a step {most}, most more than the step before {jerk}");
        assert!(g.b.v.flat().len() > 7.9 && g.regain == 0.);
        assert!(most < 0.4 && jerk < 0.1, "{most} {jerk}");
    }

    #[test]
    fn letting_go_after_a_slide_stops_as_quickly_as_ever() {
        let mut g = Game::new();
        g.menu = false;
        (g.b.p, g.b.v, g.b.ground, g.regain) = (V(0., 0., 15.), V(0., 0., -5.), true, REGAIN);
        let push = g.found_legs(V(0., 0., 1.), V(0., 0., 0.), 1. / 120.);
        assert_eq!(push.2, 1., "braking is held back");
        let push = g.found_legs(V(0., 0., -1.), V(0., 0., -8.), 1. / 120.);
        assert!(push.2 > -0.12 && push.2 < -0.1, "{push:?}");
        g.regain = 0.;
        assert_eq!(g.found_legs(V(0., 0., -1.), V(0., 0., -8.), 1. / 120.).2, -1.);
    }

    #[test]
    fn a_slide_never_takes_the_air_from_blood() {
        let mut g = Game::new();
        g.menu = false;
        // A slide through a deep pool, ten times over without a pause: far more than play can do.
        (g.b.p, g.b.v, g.b.ground) = (V(0., 0., 15.), V(0., 0., -9.), true);
        for _ in 0..600 {
            g.slide = 0.5;
            g.beat += 1;
            g.skid(1. / 120.);
            g.kick_up(true);
            assert!(g.spurts.len() <= WET + 26, "{} drops of water", g.spurts.len());
        }
        assert!(g.spurts.len() > WET / 2, "hardly any spray: {}", g.spurts.len());
        // Whatever bleeds now still finds room for all of its drops.
        let before = g.spurts.len();
        let blood = Jet { way: Y, wide: 0.5, pace: (1., 3.), size: (1., 4.), many: 300, row: 1 };
        g.gush(Some(1), V(0., 1., 15.), &[blood]);
        assert_eq!(g.spurts.len() - before, 300);
        assert!(g.wake.len() <= WAKE);
    }

    #[test]
    fn the_street_under_a_footbridge_is_wet_and_a_room_is_not() {
        let g = Game::new();
        for z in [15., 9., 5., 3., 1.] {
            assert_eq!(g.skid_floor(V(0., 0., z)), Floor::Water, "dry street at {z}");
        }
        let lobby = crate::cheats::PLACES.iter().find(|p| p.0 == "LOBBY").expect("the lobby").1;
        assert!(!g.rained_on(lobby) && !g.rained_on(lobby - crate::Z * 6.));
    }

    #[test]
    fn mist_hangs_for_a_moment_after_a_slide_and_then_it_is_gone() {
        let (g, ..) = slide_at(V(0., 0., 15.), |g, step| {
            if step == 150 {
                assert!(g.wake.len() > 12, "no mist in a slide: {}", g.wake.len());
                assert!(g.wake.iter().all(|w| !wisp(w.3).1), "dust on the wet street");
                // Some of it is ahead of the feet and off to both sides, where the eyes see it.
                let ahead = |hand: f32| g.wake.iter().any(|w| g.b.p.2 - w.0.2 > 0.9 && (w.0.0 - g.b.p.0) * hand > 0.35 && w.0.1 > 0.06);
                assert!(ahead(-1.) && ahead(1.), "nothing rises ahead");
                // And none of it in the middle of the picture: not in front of the eyes.
                assert!(!g.wake.iter().any(|w| g.b.p.2 - w.0.2 > 0.9 && (w.0.0 - g.b.p.0).abs() < 0.2 && w.0.1 > 0.5), "mist in the face");
            }
            // It is a low sheet and no cloud: never higher than a shin.
            assert!(g.wake.iter().all(|w| w.0.1 < 0.42), "mist above the shin at step {step}");
        });
        assert!(g.wake.is_empty(), "mist stays");
    }

    #[test]
    fn a_slide_asks_the_world_about_the_rain_a_few_times_and_not_on_every_step() {
        let slide = |fresh: bool| {
            FRESH.set(fresh);
            ASKED.set(0);
            let wet = std::cell::RefCell::new(Vec::new());
            let start = std::time::Instant::now();
            slide_at(V(0., 0., 15.), |g, _| {
                // The sound asks once more on every picture.
                wet.borrow_mut().push(g.skidding().map(|s| s.0));
            });
            FRESH.set(false);
            (ASKED.get(), wet.into_inner(), start.elapsed())
        };
        let (old, new) = (slide(true), slide(false));
        println!("questions to the world in a run-up and a slide: {} before, {} now; the whole run took {:?} before, {:?} now", old.0, new.0, old.2, new.2);
        assert!(old.0 > 100 && new.0 * 6 < old.0, "{} {}", old.0, new.0);
        // And the slide is on water from its first step to its last, as before.
        assert_eq!(old.1, new.1);
    }
}

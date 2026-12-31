//! Blood, and where it ends up.
//!
//! Whoever is cut or shot leaves something behind. A wound throws out drops, and each of
//! them flies by itself, falls, and leaves its own mark where it hits something: round if
//! it came straight down, long and pointed if it came in flat. That is why all tails point
//! away from the wound, why no pattern ever comes twice, and why nothing appears before a
//! drop is there. On a wall the heavy ones run down.
//!
//! Those who do not get up again lie in a pool that grows for half a minute. Under a roof
//! all of it stays for the rest of the night and dries. Rain and sprinklers wash it away.
//!
//! It is not a rule of the game: nobody looks at a stain or is alarmed by one. It is there
//! to be seen. A night without killing leaves a clean tower behind. splatter.rs draws it,
//! and BLOOD in the options switches the drawing off.
use super::*;
use crate::motion::Act;
use crate::ragdoll::{cross, SHOULDER};

/// How many wounds are remembered, and how many marks each of them leaves. The oldest go
/// first.
const MOST: usize = 40;
const MARKS: usize = 330;
/// How many drops are in the air at most.
const AIR: usize = 720;
/// How fast they fall, in m/s², and after how many seconds they are forgotten.
const HEAVY: f32 = 11.;
const LOST: f32 = 2.5;
/// Drops larger than this, in metres, burst when they hit something.
const CLOT: f32 = 0.0080;
/// Seconds a pool keeps growing.
const FLOW: f32 = 30.;
/// Seconds a body needs to come to rest before anything shows under it.
const FALL: f32 = 1.3;
/// The world stands still at the moment of a drop kill (finisher.rs). Blood does not, or
/// only a little: it is what moves in this moment. Out of a frozen picture it flies past.
const HOVER: f32 = 0.80;

data! {
    /// What [`Game::stain`] is asked for.
    enum Spill {
        /// Under a body.
        Pool,
        /// Thrown against a wall, from where it runs down.
        Wall,
        /// Drops on the floor, drawn out in the direction they flew.
        Floor,
    }
}
data! {
    /// The outline of a mark. The shapes themselves are in stains.frag.
    enum Form {
        /// One drop: an egg with a thin tail, and a last droplet beyond it.
        Drop,
        /// A lot at once: a ragged patch with fingers.
        Burst,
        /// A thread that runs down a wall.
        Run,
        /// Under a body.
        Pool,
        /// A veil of droplets too small to fly by themselves.
        Fine,
    }
}
data! {
    /// What one drop has left.
    #[derive(Copy, Debug)]
    struct Mark {
        form: Form,
        /// Where it hit, and which way that surface looks.
        p: V,
        n: V,
        /// Along the surface: the way it was flying. Its tail points there.
        way: V,
        /// Half its width and half its length in metres, without the tail. For a thread
        /// the whole length it gets.
        wide: f32,
        long: f32,
        /// When it hit, by the clock of its stain.
        born: f32,
        /// Makes every one look different, 0..1.
        luck: f32,
    }
}
data! {
    /// All that has come out of one wound.
    #[derive(Debug)]
    struct Stain {
        /// Tells them apart.
        nr: u32,
        kind: Spill,
        /// Where the wound was, or the middle of the pool.
        p: V,
        marks: Vec<Mark>,
        /// How far the floor goes on around a pool: left, down, right, up (`axes`).
        edge: [f32; 4],
        /// Seconds since the wound. A pool below zero is still waiting for the body.
        age: f32,
        /// What water has left of it, 1..0, and whether rain falls on it.
        left: f32,
        rain: bool,
        /// The body it still comes from.
        from: Option<usize>,
        /// Who has the wound, where on their body as it stands unposed (left, up, ahead),
        /// and how much blood there is on them in the end, 0..1.
        who: Option<usize>,
        cut: V,
        much: f32,
    }
}
data! {
    /// One drop in the air.
    #[derive(Copy, Debug)]
    struct Spurt {
        p: V,
        v: V,
        /// Its radius in metres.
        size: f32,
        age: f32,
        luck: f32,
        /// The stain it belongs to. Water belongs to none and leaves nothing behind.
        to: Option<u32>,
    }
}

data! {
    /// What has come back at the player.
    #[derive(Copy, Debug)]
    struct Smear {
        /// Seconds since drops of it got into the eyes, and any number, which decides where
        /// they hang (gore.rs).
        eyes: f32,
        luck: f32,
        /// Seconds since the blade went in from above. It stays wet for a while.
        blade: f32,
        /// Seconds since drops were heard coming down. Many of them are one sound.
        patter: f32,
    }
}
impl Default for Smear {
    fn default() -> Self {
        Self { eyes: 99., luck: 0., blade: 99., patter: 99. }
    }
}
/// When the player begins to blink the drops away, and how long that takes.
const BLINK: (f32, f32) = (0.8, 1.7);

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Smear {
    /// How much blood there is at the border of the view, 0..1. `calm`: nothing sudden.
    pub fn eyes(&self, calm: bool) -> f32 {
        let come = if calm { soft(self.eyes / 0.18) } else { (self.eyes / 0.02).min(1.) };
        come * (1. - soft((self.eyes - BLINK.0) / BLINK.1))
    }
    /// How much there is on the blade and on the glove that holds it, 0..1.
    pub fn blade(&self) -> f32 {
        (self.blade / 0.04).min(1.) * (1. - soft((self.blade - 12.) / 30.))
    }
}

/// Some drops that leave a wound together.
pub struct Jet {
    pub way: V,
    /// How far they spread: 0 is a line, 1 fills a quarter of all directions.
    pub wide: f32,
    /// Slowest and fastest in m/s, smallest and largest radius in millimetres.
    pub pace: (f32, f32),
    pub size: (f32, f32),
    pub many: usize,
    /// So many of them follow each other on the same line, like beads on a string.
    pub row: usize,
}

/// The two directions of a surface: to the right and up for somebody who looks at it.
pub fn axes(n: V) -> (V, V) {
    if n.1.abs() > 0.5 { (X, Z * -1.) } else { (V(n.2, 0., -n.0), Y) }
}

impl Mark {
    /// How much longer than wide it is, and how long its tail gets, in half widths. The
    /// flatter a drop comes in, the longer both are.
    pub fn shape(&self) -> (f32, f32) {
        let ratio = self.long / self.wide.max(1e-4);
        (ratio, ((ratio - 1.35) * 2.2).clamp(0., 5.5))
    }
    /// How far it reaches: ahead, back and to each side, in half widths.
    pub fn reach(&self) -> (f32, f32, f32) {
        let (ratio, tail) = self.shape();
        match self.form {
            Form::Drop => (ratio + tail * 1.4 + 0.4, ratio * 1.25, 1.35),
            Form::Burst => (ratio * 2.2, ratio * 1.2, 1.65),
            Form::Run => (ratio, 2., 5.),
            Form::Pool => (1., 1., 1.),
            Form::Fine => (ratio, ratio, 1.),
        }
    }
    /// The way across it.
    pub fn side(&self) -> V {
        cross(self.n, self.way)
    }
}
impl Stain {
    /// How far a pool has spread, 0..1. Fast at first.
    pub fn grown(&self) -> f32 {
        (self.age / FLOW).clamp(0., 1.).powf(0.42)
    }
    /// How dry it is, 0..1.
    pub fn dry(&self) -> f32 {
        ((self.age - 45.) / 240.).clamp(0., 1.)
    }
}

impl Guard {
    /// A direction in the world as seen by somebody who stands: to their left, up, ahead.
    fn upright(&self, d: V) -> V {
        let face = self.face.flat().unit();
        V(d.dot(cross(Y, face)), d.1, d.dot(face))
    }
}
/// Where the chest of somebody who has fallen lies, seen from their feet.
pub fn chest(g: &Guard) -> V {
    // The same people fall on their backs as in actor.rs.
    let back = match g.motion.supine {
        0 => matches!(g.look, Look::Voss | Look::Enforcer | Look::Scientist(_)),
        k => k > 0,
    };
    g.face.flat().unit() * if back { -0.46 } else { 0.46 }
}
/// Make a mark smaller until none of it hangs over an edge or goes into a wall.
fn fit(mut m: Mark, solids: &[(usize, Block)]) -> Option<Mark> {
    let solid = |q: V| solids.iter().any(|(_, b)| b.holds(q));
    let side = m.side();
    for _ in 0..5 {
        let (ahead, back, across) = m.reach();
        // The outermost fingers of a burst are hair-thin. They may.
        let k = m.wide * if m.form == Form::Burst { 0.55 } else { 0.9 };
        let ends = [m.way * (ahead * k), m.way * (-back * k), side * (across * k), side * (-across * k)];
        if ends.iter().all(|e| solid(m.p + *e - m.n * 0.02) && !solid(m.p + *e + m.n * 0.02)) {
            return Some(m);
        }
        (m.wide, m.long) = (m.wide * 0.66, m.long * 0.58);
        m.long = m.long.max(m.wide);
    }
    None
}

impl Game {
    // --- wounds ---------------------------------------------------------------

    /// Somebody was cut or shot. `push` is the direction of the blow, or nothing if the
    /// blade came from above. `cut` for a blade, `dead` if they will not get up again.
    pub fn bleed(&mut self, i: usize, push: V, cut: bool, dead: bool) {
        let g = &self.guards[i];
        // Whoever has only begun to fall is still upright: the edge arrives a moment after the
        // rule has let them die (cuts.rs).
        let lying = g.motion.act == Act::Fall && g.motion.time > 0.25;
        let from = g.b.p + Y * if lying { 0.2 } else { 1.32 };
        let luck = chance(self.beat.wrapping_mul(97).wrapping_add(i as u32));
        let way = push.flat();
        if way.len() > 0.1 && !lying {
            let way = way.unit();
            let turn = if luck > 0.5 { 1. } else { -1. };
            let side = V(-way.2, 0., way.0) * turn;
            let n = |k: f32| (k * if dead { 1. } else { 0.4 }).round() as usize;
            let nr = self.wound(from);
            // On the side the blow came from.
            self.wounds(i, V(0., 1.32, 0.) + self.guards[i].upright(way * -0.13), if dead { 0.85 } else { 0.5 });
            // Most of it flies on behind them, some comes back at whoever did it.
            let mut jets = vec![
                Jet { way: way + Y * 0.10, wide: 0.42, pace: (2.5, 8.), size: (2., 11.), many: n(40.), row: 1 },
                Jet { way: way + Y * 0.25, wide: 0.45, pace: (3., 7.), size: (2.4, 7.), many: n(3.) * 7, row: 7 },
                Jet { way: way * 0.8 + Y * 0.1, wide: 0.6, pace: (1.5, 4.5), size: (18., 40.), many: n(6.), row: 1 },
                Jet { way: Y * 0.6 - way * 0.7, wide: 0.7, pace: (0.8, 2.6), size: (1.6, 5.), many: n(12.), row: 1 },
            ];
            if cut {
                // A blade also draws an arc to its side.
                jets.push(Jet { way: side + Y * 0.45 + way * 0.25, wide: 0.30, pace: (2.5, 7.), size: (2., 8.), many: n(3.) * 9, row: 9 });
            }
            self.gush(Some(nr), from, &jets);
        }
        if dead {
            self.pool_under(i, from, luck, if lying { 0. } else { -FALL });
        }
    }
    /// The blade goes in from above, with the whole weight of a body behind it: beside the
    /// neck at `at`, on somebody who falls towards `ahead`. The blood comes up around it and
    /// past the eyes of whoever did it, and the first of it flies far ahead.
    pub fn slice(&mut self, i: usize, at: V, ahead: V, right: V) {
        // Nobody loses more than this one.
        if let Some(pool) = self.stains.iter_mut().find(|s| s.from == Some(i)) {
            pool.marks[0].wide = 0.92 + 0.16 * pool.marks[0].luck;
        }
        let nr = self.wound(at);
        let side = self.guards[i].upright(right * 0.10);
        self.smear = Smear { eyes: 0., luck: chance(self.beat.wrapping_mul(61)), blade: 0., ..self.smear };
        self.wounds(i, V(side.0, 1.46, side.2 - 0.02), 1.);
        let (a, r) = (ahead, right);
        // The head is in the way of whatever goes up. It comes out under both its sides.
        for (from, out) in [(at + r * 0.08, r), (at - r * 0.26, r * -1.)] {
            self.past_the_eyes(nr, from, out, 7);
            self.gush(Some(nr), from, &[
                // Some more a little farther away.
                Jet { way: Y * 0.9 - a * 0.20 + out * 0.66, wide: 0.28, pace: (3., 9.), size: (3., 9.), many: 15, row: 5 },
                // Half a crown around the blade.
                Jet { way: Y + out * 0.8, wide: 0.7, pace: (1.4, 3.8), size: (1.6, 9.), many: 12, row: 3 },
            ]);
        }
        self.gush(Some(nr), at, &[
            // As far as there is room, and a lot at once for a wall that is close.
            Jet { way: a + Y * 0.16, wide: 0.62, pace: (3.5, 9.), size: (2.4, 14.), many: 20, row: 1 },
            Jet { way: a + r * 0.2 + Y * 0.10, wide: 0.45, pace: (3., 6.), size: (22., 46.), many: 6, row: 1 },
            Jet { way: a + r * 0.1 + Y * 0.12, wide: 0.30, pace: (5., 8.), size: (34., 60.), many: 4, row: 1 },
            Jet { way: a * 0.9 + r * 0.25 + Y * 0.30, wide: 0.75, pace: (4., 9.), size: (2.2, 9.), many: 32, row: 8 },
        ]);
    }
    /// What comes straight at the player and just misses the eyes, on the side `out`. Every
    /// string of drops is aimed at a place a hand's width or two beside them: whatever passes
    /// there is a broad streak and gone at once, while half a metre away it would be a hair.
    /// The middle of the view stays free.
    fn past_the_eyes(&mut self, nr: u32, at: V, out: V, strings: u32) {
        const ROW: u32 = 6;
        let eye = self.eye();
        let up = cross(self.right(), self.dir());
        let seed = self.beat.wrapping_mul(4409).wrapping_add(self.spurts.len() as u32 * 977);
        for k in 0..strings {
            let r = |j: u32| chance(seed.wrapping_add(k * 61 + j));
            let (sin, cos) = (1.5 * r(0) - 0.7).sin_cos();
            let way = eye + (out * cos + up * sin) * (0.13 + 0.20 * r(1)) - at;
            let pace = 6. + 3.5 * r(2);
            for j in 0..ROW {
                // The first ones are the fastest, the thick ones come last.
                let late = j as f32 / ROW as f32;
                let off = V(r(10 + j), r(20 + j), r(30 + j)) * 2. - V(1., 1., 1.);
                let v = (way.unit() + off * 0.035).unit() * (pace * (1. - 0.55 * late));
                let size = 0.001 * (4.5 + 8. * r(40 + j) * r(50 + j)) * (0.75 + 0.5 * late);
                if self.spurts.len() < AIR {
                    self.spurts.push(Spurt { p: at + v * 0.016, v, size, age: 0., luck: r(60 + j), to: Some(nr) });
                }
            }
        }
    }
    /// The wound that is still open after a drop kill.
    pub fn fresh(&self, at: V) -> Option<u32> {
        self.stains.iter().rev().find(|s| s.kind != Spill::Pool && (s.p - at).len() < 3.).map(|s| s.nr)
    }
    /// On the way down it goes on, and now everything flies flat and to the front.
    pub fn gash(&mut self, at: V, ahead: V, right: V) {
        let Some(nr) = self.fresh(at) else { return };
        let (a, r) = (ahead, right);
        for (from, out) in [(at + r * 0.08, r), (at - r * 0.26, r * -1.)] {
            // The heart beats against the blade, and it goes past the eyes again.
            self.past_the_eyes(nr, from, out, 2);
            self.gush(Some(nr), from, &[
                Jet { way: Y * 0.9 - a * 0.10 + out * 0.60, wide: 0.42, pace: (3., 7.5), size: (2., 7.), many: 10, row: 5 },
            ]);
        }
        self.gush(Some(nr), at, &[
            Jet { way: a - Y * 0.22, wide: 0.55, pace: (4., 9.), size: (2.2, 14.), many: 10, row: 5 },
            Jet { way: r * 0.9 + a * 0.4 - Y * 0.10, wide: 0.55, pace: (3., 8.), size: (2.2, 13.), many: 8, row: 4 },
            Jet { way: a * 0.4 - r * 0.9 - Y * 0.10, wide: 0.5, pace: (3., 7.), size: (2., 11.), many: 4, row: 4 },
        ]);
    }
    /// Then the floor stops them. What has gathered under the collar is thrown out to all
    /// sides, so low that every drop leaves a long thin tail.
    pub fn crash(&mut self, at: V, ahead: V, right: V) {
        let Some(nr) = self.fresh(at) else { return };
        let mut jets = Vec::new();
        for k in 0..14 {
            // All around, except to where the bodies lie. Each one is a line of drops.
            let (sin, cos) = ((k as f32 - 6.5) * 0.34).sin_cos();
            let out = ahead * cos + right * sin;
            jets.push(Jet { way: out + Y * 0.17, wide: 0.17, pace: (0.8, 8.2), size: (2.2, 14.), many: 6, row: 6 });
        }
        jets.push(Jet { way: ahead + right * 0.5 + Y * 0.6, wide: 1.1, pace: (0.7, 2.8), size: (2., 13.), many: 22, row: 1 });
        // Some of it slides over the floor and is drawn out into broad smears,
        jets.push(Jet { way: ahead + right * 0.2 + Y * 0.20, wide: 0.95, pace: (2.4, 5.6), size: (16., 38.), many: 8, row: 1 });
        // but the bulk of it does not get far.
        jets.push(Jet { way: ahead * 0.9 + right * 0.6 + Y * 0.5, wide: 0.8, pace: (1.1, 2.9), size: (20., 46.), many: 8, row: 1 });
        jets.push(Jet { way: ahead * 0.4 - right + Y * 0.4, wide: 0.6, pace: (1.1, 2.6), size: (18., 36.), many: 3, row: 1 });
        // And right under the wound.
        jets.push(Jet { way: Y * -1., wide: 0.5, pace: (1., 2.), size: (34., 48.), many: 3, row: 1 });
        self.gush(Some(nr), at, &jets);
    }
    /// The blade is torn out again, up and to the right, and throws a string of drops after
    /// itself.
    pub fn tear(&mut self, at: V, ahead: V, right: V) {
        let nr = self.fresh(at).unwrap_or_else(|| self.wound(at));
        let (a, r) = (ahead, right);
        self.gush(Some(nr), at, &[
            Jet { way: r + Y * 0.75 + a * 0.05, wide: 0.20, pace: (2.2, 6.6), size: (2.4, 9.), many: 24, row: 12 },
            Jet { way: r * 0.7 + Y * 0.9 - a * 0.25, wide: 0.30, pace: (2., 5.), size: (1.8, 7.), many: 14, row: 1 },
            Jet { way: r + a * 0.3 + Y * 0.15, wide: 0.45, pace: (1., 3.4), size: (15., 24.), many: 4, row: 1 },
        ]);
    }
    /// With every beat of the heart a little more comes out around the blade.
    pub fn ooze(&mut self, at: V, ahead: V, right: V) {
        let nr = self.fresh(at);
        if nr.is_some() {
            self.gush(nr, at, &[Jet { way: Y * 0.8 + right * 0.5 + ahead * 0.5, wide: 0.6, pace: (0.8, 2.4), size: (1.4, 5.), many: 9, row: 3 }]);
        }
    }
    /// Two bodies hit a wet floor at `at`.
    pub fn slosh(&mut self, at: V, hard: f32) {
        self.sounds.push(Cue::Splash(at));
        for k in 0..14 {
            let turn = k as f32 * std::f32::consts::TAU / 14.;
            let out = V(turn.cos(), 0., turn.sin());
            self.gush(None, at + out * 0.32, &[
                Jet { way: out + Y * 0.80, wide: 0.35, pace: (1.4, 3. + 2.4 * hard), size: (2., 8.), many: 8, row: 1 },
                Jet { way: out + Y * 0.25, wide: 0.15, pace: (2., 3.6 + 2.6 * hard), size: (2., 5.), many: 4, row: 4 },
            ]);
        }
    }
    /// Begin a new stain for a wound at `at`.
    pub fn wound(&mut self, at: V) -> u32 {
        let nr = self.stains.iter().map(|s| s.nr).max().unwrap_or(0) + 1;
        let rain = self.drenched(at);
        let empty = Stain { nr, kind: Spill::Floor, p: at, marks: Vec::new(), edge: [0.; 4], age: 0., left: 1., rain, from: None, who: None, cut: O, much: 0. };
        self.keep(empty);
        nr
    }
    /// The latest stain comes out of this place on somebody's body.
    pub fn wounds(&mut self, i: usize, cut: V, much: f32) {
        if let Some(s) = self.stains.last_mut() {
            (s.who, s.cut, s.much) = (Some(i), cut, much);
        }
    }
    /// Where the picture has to show blood on somebody, and how much: the latest wound.
    pub fn wound_on(&self, i: usize) -> [f32; 4] {
        self.stains.iter().rev().find(|s| s.who == Some(i)).map_or([0.; 4], |s| {
            let much = s.much * (s.age / 0.22).clamp(0., 1.).sqrt() * s.left.sqrt();
            [s.cut.0, s.cut.1, s.cut.2, much]
        })
    }
    /// Throw drops into the air.
    pub fn gush(&mut self, to: Option<u32>, at: V, jets: &[Jet]) {
        let mut seed = self.beat.wrapping_mul(7919).wrapping_add(self.spurts.len() as u32 * 131);
        let mut r = || {
            seed = seed.wrapping_add(1);
            chance(seed)
        };
        for jet in jets {
            let way = jet.way.unit();
            let side = cross(way, if way.1.abs() < 0.9 { Y } else { X }).unit();
            let up = cross(side, way);
            let mut line = (way, 1.);
            for k in 0..jet.many {
                if k % jet.row == 0 {
                    // Anywhere in the cone, not more often in its middle.
                    let (turn, out) = (r() * std::f32::consts::TAU, r().sqrt() * jet.wide);
                    line = ((way + side * (turn.cos() * out) + up * (turn.sin() * out)).unit(), 0.55 + 0.45 * r());
                }
                // On a string the first ones are the fastest. All others as it comes.
                let share = if jet.row > 1 { line.1 * (1. - 0.62 * (k % jet.row) as f32 / jet.row as f32) } else { r().powf(0.8) };
                let pace = jet.pace.0 + (jet.pace.1 - jet.pace.0) * share;
                // Many small ones, and few that are large. The first ones on a string are the
                // smaller ones.
                let beads = if jet.row > 1 { 0.65 + 0.6 * (k % jet.row) as f32 / jet.row as f32 } else { 1. };
                let size = 0.001 * beads * (jet.size.0 + (jet.size.1 - jet.size.0) * r().powi(3));
                let d = (line.0 + side * (0.05 * (r() - 0.5)) + up * (0.05 * (r() - 0.5))).unit();
                if self.spurts.len() < AIR {
                    // They have a little way behind them already, each a different one.
                    let v = d * pace;
                    self.spurts.push(Spurt { p: at + v * (0.014 * r()), v, size, age: 0., luck: r(), to });
                }
            }
        }
    }

    // --- landing ----------------------------------------------------------------

    /// Every drop flies on by itself until it hits something.
    fn spatter(&mut self, dt: f32) {
        self.smear.patter += dt;
        let Some(first) = self.spurts.first() else { return };
        let (mut a, mut b) = (first.p, first.p);
        for s in &self.spurts {
            a = V(a.0.min(s.p.0), a.1.min(s.p.1), a.2.min(s.p.2));
            b = V(b.0.max(s.p.0), b.1.max(s.p.1), b.2.max(s.p.2));
        }
        let zone = Block::new((a + b) * 0.5, (b - a) * 0.5 + V(0.5, 0.5, 0.5));
        let solids: Vec<(usize, Block)> =
            self.w.iter().copied().enumerate().filter(|(_, s)| s.kind != Kind::Rail && s.overlaps(zone)).collect();
        let mut n = 0;
        while n < self.spurts.len() {
            let mut s = self.spurts[n];
            s.age += dt;
            // The air slows down the small ones most.
            s.v = s.v * (1. - (0.0022 / s.size).clamp(0.12, 1.6) * dt) - Y * (HEAVY * dt);
            let (far, d) = (s.v.len() * dt, s.v.unit());
            let hit = solids
                .iter()
                .map(|(i, b)| (b.ray(s.p, d), *i, b))
                .filter(|h| h.0 <= far && !h.2.holds(s.p))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((t, i, _)) = hit {
                if s.to.is_some() && s.size > 0.003 && self.smear.patter > 0.5 {
                    // The first of them. The recording has the others in it.
                    self.smear.patter = 0.;
                    self.sounds.push(Cue::Spatter(s.p, self.spurts.len() as f32 / 220.));
                }
                self.spurts.swap_remove(n);
                self.land(&s, s.p + d * t, i, &solids);
            } else if s.age > LOST {
                self.spurts.swap_remove(n);
            } else {
                s.p = s.p + d * far;
                self.spurts[n] = s;
                n += 1;
            }
        }
    }
    /// Drop `s` hits solid number `i` at `p` and becomes a mark.
    fn land(&mut self, s: &Spurt, p: V, i: usize, solids: &[(usize, Block)]) {
        let Some(k) = s.to.and_then(|nr| self.stains.iter().position(|q| q.nr == nr)) else { return };
        let (d, born) = (s.v.unit(), self.stains[k].age);
        let n = self.w[i].face(p, d);
        if !self.takes(i, n) {
            return;
        }
        // Straight on it spreads to all sides. At a slant it is drawn out.
        let steep = (-d.dot(n)).clamp(0.2, 1.);
        let along = d - n * d.dot(n);
        let turn = s.luck * 40.;
        let (right, up) = axes(n);
        let way = if along.len() > 0.12 { along.unit() } else { right * turn.cos() + up * turn.sin() };
        let form = if s.size > CLOT { Form::Burst } else { Form::Drop };
        // A lot that hits a wall has nowhere to go but to the sides.
        let flat = if form == Form::Burst && n.1.abs() < 0.5 { 1.5 } else { 1. };
        // The large ones spread less, for their size.
        let wide = s.size * flat * (0.0050 / s.size).powf(0.15) * (2.5 + 1.2 * steep * (s.v.len() / 5.).min(1.4));
        // A little more than it really would, because the tails tell where the blow was.
        let long = wide * steep.powf(-1.3).min(if form == Form::Burst { 1.8 } else { 4.4 });
        let Some(mark) = fit(Mark { form, p, n, way, wide, long, born, luck: s.luck }, solids) else { return };
        self.add(k, mark);
        let r = |j: u32| chance((s.luck * 65535.) as u32 + j * 31);
        if r(5) < if form == Form::Burst { 0.5 } else { 0.09 } {
            // Among the drops that are large enough to be followed fly countless others.
            let wide = 0.06 + 0.08 * r(6);
            let veil = Mark { form: Form::Fine, wide, long: wide * (long / mark.wide.max(wide * 0.1)).clamp(1., 2.4), luck: r(7), ..mark };
            if let Some(veil) = fit(veil, solids) {
                self.add(k, veil);
            }
        }
        if n.1.abs() < 0.3 && mark.wide > 0.013 {
            for j in 0..if form == Form::Burst { 3 } else { 1 } {
                if form == Form::Drop && r(50) > 0.45 {
                    continue;
                }
                let top = p + mark.side() * ((r(j + 60) - 0.5) * mark.wide) * mark.side().dot(right).abs();
                let thick = 0.0028 + 0.0036 * r(j + 70);
                self.trickle(k, top, n, thick, mark.wide * (7. + 16. * r(j + 80)), born + 0.25 + 0.7 * r(j + 90), solids);
            }
        }
    }
    /// A thread of blood that runs down a wall from `top`, as far as the wall goes.
    fn trickle(&mut self, k: usize, top: V, n: V, thick: f32, far: f32, born: f32, solids: &[(usize, Block)]) {
        let solid = |q: V| solids.iter().any(|(_, b)| b.holds(q));
        let mut long = 0.;
        while long < far {
            let q = top - Y * (long + 0.04);
            if !solid(q - n * 0.02) || solid(q + n * 0.02) {
                break;
            }
            long += 0.04;
        }
        if long > 0.05 {
            let luck = (top.0 * 17.3 + top.1 * 9.1 + top.2 * 13.7).fract().abs();
            self.add(k, Mark { form: Form::Run, p: top, n, way: Y * -1., wide: thick, long, born, luck });
        }
    }
    fn add(&mut self, k: usize, mark: Mark) {
        let s = &mut self.stains[k];
        if s.marks.len() < MARKS {
            if mark.n.1.abs() < 0.5 {
                s.kind = Spill::Wall;
            }
            s.marks.push(mark);
        }
    }
    /// Does blood stay on this face of a solid? Not on things that move or break: it would
    /// stay behind in the air. And furniture is not as square as the box around it, only
    /// its top is where the box ends.
    fn takes(&self, i: usize, n: V) -> bool {
        use Kind::*;
        let moves = self.doors.iter().any(|q| q.block == i) || self.lifts.iter().any(|q| q.block == i) || self.slings.iter().any(|q| q.block == i);
        !moves
            && match self.w[i].kind {
                Glass | Vent | Rail | Door | Lift | Pipe => false,
                Seat | Planter | Bed | Rack | Machine | Stall | Core | Fitting => n.1 > 0.5,
                _ => true,
            }
    }
    /// Put a whole patch where a lot of blood that flew along `d` hits something at `p`.
    /// `size` is half its width when it is finished, and an `age` below zero says how many
    /// seconds it is still on its way.
    pub fn stain(&mut self, kind: Spill, p: V, d: V, size: f32, age: f32, luck: f32) {
        let zone = Block::new(p, V(size, size * 2.5, size) + V(0.2, 0.2, 0.2));
        let solids: Vec<(usize, Block)> = self.w.iter().copied().enumerate().filter(|(_, s)| s.overlaps(zone)).collect();
        let Some((i, _)) = solids.iter().find(|(_, b)| b.holds(p + d.unit() * 0.01)) else { return };
        let (i, n) = (*i, crate::combat::face_of(&self.w[*i], p));
        if kind == Spill::Pool || !self.takes(i, n) {
            return;
        }
        let nr = self.wound(p + n * 0.05);
        let (k, born, luck) = (self.stains.len() - 1, -age.min(0.), luck.fract());
        let along = d - n * d.dot(n);
        let (right, up) = axes(n);
        let way = if along.len() > 0.05 { along.unit() } else { right * (luck * 40.).cos() + up * (luck * 40.).sin() };
        let side = cross(n, way);
        let slant = along.len().min(1.);
        let r = |j: u32| chance((luck * 65535.) as u32 + j * 31);
        let put = |g: &mut Game, m: Mark| {
            if let Some(m) = fit(m, &solids) {
                g.add(k, m);
            }
        };
        let main = Mark { form: Form::Burst, p, n, way, wide: size * 0.34, long: size * (0.34 + 0.22 * slant), born, luck };
        put(self, main);
        for j in 0..34 {
            let turn = (r(j) - 0.5) * (6.28 - 4.4 * slant);
            let far = r(j + 100).powf(0.8);
            let out = way * turn.cos() + side * turn.sin();
            // The furthest ones are the smallest and the longest.
            let wide = size * (0.012 + 0.052 * r(j + 200).powi(3) * (1.2 - far));
            let long = wide * (1.1 + 2.8 * far * slant);
            put(self, Mark { form: Form::Drop, p: p + out * (size * (0.15 + 0.9 * far)), way: out, wide, long, luck: r(j + 300), born: born + 0.03 * far, ..main });
        }
        if n.1.abs() < 0.3 {
            for j in 0..5 {
                let top = p + right * (size * 0.5 * (r(j + 400) - 0.5));
                self.trickle(k, top, n, 0.0022 + 0.003 * r(j + 410), size * (0.3 + 1.3 * r(j + 420)), born + 0.2 + 0.8 * r(j + 430), &solids);
            }
        }
        debug_assert!(self.stains[k].nr == nr);
    }

    // --- pools ------------------------------------------------------------------

    /// From now on a pool forms under this body, as soon as it lies still.
    pub fn pool_under(&mut self, i: usize, at: V, luck: f32, age: f32) {
        let nr = self.wound(at);
        let mark = Mark { form: Form::Pool, p: at, n: Y, way: X, wide: 0.74 + 0.20 * luck, long: 1., born: 0., luck };
        if let Some(s) = self.stains.last_mut().filter(|s| s.nr == nr) {
            (s.kind, s.age, s.rain, s.from) = (Spill::Pool, age, false, Some(i));
            s.marks.push(mark);
        }
    }
    /// Where the wound of somebody on the floor is, and whether they have come to rest.
    fn opened(&self, i: usize) -> (V, bool) {
        let g = &self.guards[i];
        match self.limp(i) {
            Some(l) => (l.joints.mid(SHOULDER), l.still || l.age > 0.5 && l.joints.speed().len() < 0.35),
            None => (g.b.p + chest(g) + Y * 0.12, g.b.ground && g.b.v.len() < 0.3),
        }
    }
    /// How far the floor goes on around `p`, up to `size` metres to each side. Nothing for a
    /// floor that moves or breaks.
    pub fn around(&self, p: V, size: f32) -> Option<[f32; 4]> {
        let at = self.w.iter().position(|b| b.holds(p - Y * 0.01))?;
        if !self.takes(at, Y) {
            return None;
        }
        let close = near(&self.w, p - Y * size, V(size, size, size), 0.2);
        let solid = |q: V| close.iter().any(|b| b.holds(q));
        let (right, up) = axes(Y);
        Some([right * -1., up * -1., right, up].map(|way| {
            const STEP: f32 = 0.04;
            let mut far = 0.;
            while far < size {
                let q = p + way * (far + STEP);
                // Over the edge, or against something that stands on it.
                if !solid(q - Y * 0.02) || solid(q + Y * 0.02) {
                    break;
                }
                far += STEP;
            }
            far.min(size)
        }))
    }
    fn keep(&mut self, stain: Stain) {
        if self.stains.len() >= MOST {
            self.stains.remove(0);
        }
        self.stains.push(stain);
    }
    /// Everything about blood that has to happen each tick.
    pub fn seep(&mut self, dt: f32) {
        // While the world holds its breath, drops go on a little.
        let dt = self.held_breath().map_or(dt, |real| dt.max(real * HOVER));
        self.spatter(dt);
        for k in 0..self.stains.len() {
            let (was, from) = (self.stains[k].age, self.stains[k].from);
            self.stains[k].age += dt;
            if let Some(i) = from {
                let (at, still) = self.opened(i);
                let carried = self.carry == Some(i) || self.guards[i].hp > 0;
                // A limp body has done with falling when it says so.
                let limp = self.limp(i).is_some();
                if was < 0. {
                    if carried {
                        // Picked up before anything could be seen.
                        self.stains[k].left = 0.;
                    } else if limp && still || self.stains[k].age >= 0. {
                        // It shows as soon as they lie still.
                        self.stains[k].age = -0.001;
                        if still {
                            let size = self.stains[k].marks[0].wide;
                            let down = below(&self.w, at + Y * 0.2, 1.);
                            let p = at + Y * (0.2 - down);
                            let edge = self.around(p, size).filter(|_| down < 1.);
                            let rain = self.drenched(p + Y * 0.05);
                            let s = &mut self.stains[k];
                            match edge {
                                Some(edge) => {
                                    (s.p, s.marks[0].p, s.edge, s.age, s.rain) = (p, p, edge, 0., rain);
                                }
                                None => s.left = 0.,
                            }
                        }
                    }
                } else if carried || (at - self.stains[k].p).flat().len() > 0.5 {
                    // Whoever is carried away leaves behind what there is.
                    let s = &mut self.stains[k];
                    s.marks[0].wide *= s.grown();
                    s.age = s.age.max(FLOW);
                    s.from = None;
                }
            }
            let s = &self.stains[k];
            if s.age > 0. && (s.rain || k == self.beat as usize % MOST && self.showered(s.p)) {
                // Tested in turns, so that counts for all of them.
                let loss = if s.rain { dt / 70. } else { dt * MOST as f32 / 25. };
                self.stains[k].left -= loss;
            }
        }
        self.stains.retain(|s| s.left > 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A guard on a floor, with a wall this far behind them.
    fn room(behind: f32) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![
            Block::new(V(0., -0.5, 0.), V(30., 0.5, 30.)),
            Block::new(V(0., 2., -behind - 0.2), V(30., 2., 0.2)),
            // A roof, or the rain would wash it all away.
            Block::new(V(0., 6., 0.), V(30., 0.2, 30.)),
        ];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.guards.truncate(1);
        g.guards[0].b = body(O);
        g.guards[0].face = Z;
        g.b = body(V(0., 0., 1.4));
        g
    }
    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 120.) as usize {
            g.tick(1. / 120., &[0; 512]);
        }
    }
    /// All marks that did not come from a pool.
    fn marks(g: &Game) -> Vec<Mark> {
        g.stains.iter().filter(|s| s.kind != Spill::Pool).flat_map(|s| s.marks.clone()).collect()
    }
    /// The player five metres above the guard, with the blade.
    fn dropped(up: f32) -> Game {
        let mut g = room(9.);
        g.w.truncate(1);
        g.b = body(V(0., up, 0.6));
        g.cloak = 9.;
        (g.yaw, g.pitch) = (0., -1.2);
        g.guards[0].wait = 99.;
        g.attack(true);
        while g.finish.is_none() {
            wait(&mut g, 0.01);
        }
        g
    }
    #[test]
    fn drops_land_on_the_wall_behind_and_run_down() {
        let mut g = room(1.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        assert!(!g.spurts.is_empty() && marks(&g).is_empty(), "nothing is there before a drop has arrived");
        wait(&mut g, 1.);
        let wall: Vec<_> = marks(&g).into_iter().filter(|m| m.n == Z).collect();
        assert!(wall.len() > 15 && wall.iter().all(|m| (m.p.2 + 1.).abs() < 0.01), "{}", wall.len());
        let runs: Vec<_> = wall.iter().filter(|m| m.form == Form::Run).collect();
        assert!(!runs.is_empty() && runs.iter().all(|m| m.way == Y * -1. && m.p.1 - m.long > -0.05), "{runs:?}");
        wait(&mut g, 2.);
        assert!(g.spurts.is_empty());
    }
    #[test]
    fn without_a_wall_they_land_on_the_floor() {
        let mut g = room(9.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        wait(&mut g, 2.);
        let drops = marks(&g);
        let behind = drops.iter().filter(|m| m.n == Y && m.p.1.abs() < 0.01 && m.p.2 < -0.5).count();
        assert!(behind > 25 && behind * 2 > drops.len(), "{behind} of {}", drops.len());
    }
    /// What a drop kill leaves: a wide fan, no two marks alike, the long ones pointing away
    /// from the wound, and some flew past whoever did it.
    #[test]
    fn a_drop_kill_leaves_a_fan_that_points_away_from_the_wound() {
        for up in [3., 6.] {
            let mut g = dropped(up);
            let past = |g: &Game, side: f32| {
                let (e, r) = (g.eye(), g.right());
                g.spurts.iter().any(|s| (s.p - e).len() < 0.6 && (s.p - e).dot(r) * side > 0.05)
            };
            let mut seen = [false; 2];
            for _ in 0..60 {
                wait(&mut g, 0.009);
                seen = [seen[0] | past(&g, -1.), seen[1] | past(&g, 1.)];
            }
            assert!(seen == [true; 2], "{up} m: past the eyes on both sides: {seen:?}");
            wait(&mut g, 2.);
            let (all, wound) = (marks(&g), g.stains[0].p);
            let mut far: Vec<_> = all.iter().map(|m| (m.p - wound).flat().len()).collect();
            far.sort_by(f32::total_cmp);
            let (most, last) = (far[far.len() * 85 / 100], far[far.len() - 1]);
            assert!(all.len() > 200 && (1.4..3.).contains(&most) && last < 6.5, "{up} m: {} marks, most within {most} m, all within {last} m", all.len());
            let wide = |f: fn(f32, f32) -> f32, o: f32| all.iter().map(|m| m.wide).fold(o, f);
            assert!(wide(f32::max, 0.) > 12. * wide(f32::min, 9.), "large ones and small ones");
        }
        // Every tail points the way its drop flew. Thrown out close above the floor, as when
        // two bodies hit it, most of them have one.
        let (mut g, wound) = (room(9.), V(0., 0.2, 0.));
        let nr = g.wound(wound);
        let round = (0..8).map(|k| (k as f32 * 0.785).sin_cos());
        let jets: Vec<_> = round.map(|(a, b)| Jet { way: V(a, 0.1, b), wide: 0.3, pace: (2., 7.), size: (2., 9.), many: 12, row: 1 }).collect();
        g.gush(Some(nr), wound, &jets);
        wait(&mut g, 2.5);
        let long: Vec<_> = marks(&g).into_iter().filter(|m| m.long > m.wide * 1.7 && (m.p - wound).flat().len() > 0.6).collect();
        let away = long.iter().filter(|m| m.way.dot((m.p - wound).flat().unit()) > 0.9).count();
        assert!(long.len() > 12 && away == long.len(), "{away} of {} point away", long.len());
    }
    /// Bare hands draw no blood, and neither does a blade that slips off.
    #[test]
    fn the_first_burst_just_misses_the_eyes_on_both_sides() {
        for up in [3., 5., 9.] {
            let mut g = dropped(up);
            let (mut left, mut right, mut middle) = (Vec::new(), Vec::new(), 0);
            for _ in 0..14 {
                let (eye, look, across) = (g.eye(), g.dir(), g.right());
                for s in g.spurts.iter().filter(|s| s.to.is_some()) {
                    let d = s.p - eye;
                    let (ahead, beside) = (d.dot(look), d.dot(across));
                    if ahead > 0.05 && d.len() < 0.30 {
                        // How far beside the line of sight, as the tangent of the angle.
                        let off = (d - look * ahead).len() / ahead;
                        let side = if beside < 0. { &mut left } else { &mut right };
                        if off > 0.35 && !side.contains(&s.luck) {
                            side.push(s.luck);
                        }
                        middle += (off < 0.12) as usize;
                    }
                }
                wait(&mut g, 1. / 120.);
            }
            println!("from {up} m: {} left, {} right, {middle} times in the middle", left.len(), right.len());
            assert!(left.len() >= 12 && right.len() >= 12, "{up} m: {} left, {} right", left.len(), right.len());
            assert!(middle < 6, "{up} m: {middle} times right before the eyes");
        }
    }
    #[test]
    fn a_quiet_drop_leaves_nothing() {
        let mut g = room(9.);
        g.b = body(V(0., 4., 0.6));
        g.cloak = 9.;
        (g.yaw, g.pitch) = (0., -1.2);
        g.guards[0].wait = 99.;
        g.choke();
        wait(&mut g, 3.);
        assert!(g.guards[0].sleep && g.stains.is_empty());
        assert!(g.spurts.is_empty());
    }
    #[test]
    fn no_mark_hangs_over_an_edge() {
        let mut g = room(9.);
        // A narrow deck, high above the floor.
        g.w.push(Block::new(V(0., 3., 0.), V(0.6, 0.1, 0.9)));
        g.guards[0].b.p = V(0., 3.1, 0.);
        for n in 0..6 {
            g.beat = n * 77;
            g.bleed(0, Z * -4., true, true);
            g.bleed(0, X * 4., true, true);
        }
        wait(&mut g, 2.5);
        let deck: Vec<_> = marks(&g).into_iter().filter(|m| m.n == Y && m.p.1 > 3.).collect();
        assert!(deck.len() > 20);
        for m in deck {
            let (ahead, back, across) = m.reach();
            let k = m.wide * if m.form == Form::Burst { 0.55 } else { 0.9 };
            for e in [m.way * (ahead * k), m.way * (-back * k), m.side() * (across * k), m.side() * (-across * k)] {
                let q = m.p + e;
                assert!(q.0.abs() < 0.605 && q.2.abs() < 0.905, "{m:?}");
            }
        }
    }
    #[test]
    fn the_dead_lie_in_a_pool_that_grows_and_stays_when_they_are_carried_off() {
        let mut g = room(9.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        wait(&mut g, 8.);
        let pool = |g: &Game| g.stains.iter().find(|s| s.kind == Spill::Pool).expect("no pool").clone();
        let early = pool(&g);
        assert!((early.p - g.guards[0].b.p).flat().len() < 0.6 && early.p.1.abs() < 0.01);
        assert!(early.age > 0. && early.grown() < 0.6);
        wait(&mut g, 8.);
        assert!(pool(&g).grown() > early.grown() + 0.1);
        let wide = pool(&g).marks[0].wide * pool(&g).grown();
        g.guards[0].b.p.0 += 4.;
        wait(&mut g, 1.);
        let end = pool(&g);
        assert!(end.from.is_none() && (end.marks[0].wide * end.grown() - wide).abs() < 0.03);
    }
    /// After a drop kill it forms under the neck of the limp body, not where a clip would
    /// have put it.
    #[test]
    fn the_pool_of_a_limp_body_is_under_its_shoulders() {
        let mut g = dropped(4.);
        wait(&mut g, 4.);
        let s = g.stains.iter().find(|s| s.kind == Spill::Pool).expect("no pool");
        let neck = g.limp(0).expect("not limp").joints.mid(SHOULDER);
        assert!(s.age > 1. && (s.p - neck).flat().len() < 0.15, "{:?} {neck:?} {}", s.p, s.age);
    }
    #[test]
    fn sleepers_machines_and_fire_leave_nothing_behind() {
        let mut g = room(1.);
        g.subdue(0);
        wait(&mut g, 2.);
        g.guards[0].sleep = false;
        g.strike(0, 99, O, false);
        assert!(g.stains.is_empty() && g.spurts.is_empty());
        let mut g = room(1.);
        g.guards[0].role = Role::Drone;
        g.strike(0, 99, Z * -4., true);
        assert!(g.stains.is_empty());
    }
    #[test]
    fn rain_washes_it_away_and_old_ones_make_room() {
        let mut g = room(9.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        for s in &mut g.stains {
            (s.rain, s.from, s.age) = (true, None, 1.);
        }
        for _ in 0..75 * 30 {
            g.seep(1. / 30.);
        }
        assert!(g.stains.is_empty());
        for k in 0..200 {
            g.stain(Spill::Floor, V(k as f32 * 0.1 - 10., 0., 3.), Y * -1., 0.3, 0., 0.5);
        }
        assert_eq!(g.stains.len(), MOST);
        assert!((g.stains[MOST - 1].p.0 - 9.9).abs() < 0.01 && g.stains[MOST - 1].marks.len() > 20);
    }
}

//! The cuts with the blade: which one comes next, what it met, and how the eyes go along.
//!
//! The rules of a cut are in combat.rs and know nothing of all this: somebody in reach is
//! hit at the press of the key, and the next cut is possible [`BEAT`] seconds later. What the
//! player sees needs three pictures longer. The edge crosses the middle of the view after
//! [`CROSS`] seconds, and only then the blade visibly meets something: blood, sparks, the
//! jerk of the body and the sound all wait for it.
//!
//! Six cuts take turns, each in another direction, and each begins where the last one ended.
//! Whoever holds the rhythm sees one long movement from side to side:
//!
//! ```text
//!   Down   falls from the upper right to the lower left
//!   Back   from the left to the right, level with the throat
//!   Sweep  low from the right to the left, the point hanging down
//!   Up     rises from the lower left to the upper right
//!   Over   over the head and straight down
//!   Cross  the wrist rolls, and it falls from the upper left to the lower right
//!   Thrust straight ahead, when somebody is close or out of a sprint. The rest goes on after it
//! ```
//!
//! The arm itself moves in tools/arm_right.py (first person) and tools/player_poses.py
//! (third person). A cut that is interrupted by the next one is not forgotten: for a few
//! hundredths of a second both are mixed, so that the arm never jumps.
//!
//! All of them are made after the cut at the end of a fall (raised.rs). What makes that one
//! swift is how little happens besides the cut: no long wind-up, the whole view crossed in
//! three pictures, and then an arm that stands still where everybody can see it. The head is
//! thrown after the blade and is back where the mouse holds it before the next one. In a
//! body the steel sticks for an instant, and arm and head with it: only the picture waits,
//! never the rules.
use super::*;
use crate::headwork::Nod;
use crate::stains::Jet;

data! {
    enum Stroke {
        Down,
        Back,
        Over,
        Up,
        Thrust,
        // At the end, because saved games count from the top.
        Sweep,
        Cross,
    }
}
data! {
    /// What the blade ran into.
    enum Met {
        /// Nothing: it swings all the way through.
        Air,
        /// A body: it sticks for an instant, then goes on.
        Flesh,
        /// Armour, a wall: it bounces off.
        Steel,
    }
}
data! {
    /// One cut.
    #[derive(Copy, Debug, PartialEq)]
    struct Cut {
        stroke: Stroke,
        met: Met,
    }
}
data! {
    /// What a hit still has to do to somebody's body when the edge arrives. Whether they
    /// live, and that they know, was settled at the press of the key.
    #[derive(Copy, Debug, PartialEq)]
    struct Owed {
        who: usize,
        /// The way they are thrown, in metres per second.
        push: V,
        bleeds: bool,
        dead: bool,
    }
}
data! {
    /// The latest cut, whose time is `Poise::swing`, and the one before it.
    #[derive(Copy, Debug, PartialEq)]
    struct Cuts {
        now: Cut,
        last: Cut,
        /// How old the one before was when the latest began.
        age: f32,
        /// The one before still kept the left arm away when the latest began: no shot and
        /// no power had fetched it back in the meantime.
        apart: bool,
        /// What stopped it was a wall, not somebody's armour.
        wall: bool,
        /// Whether whoever the latest one hit can bleed.
        wet: bool,
        /// Where the latest one meets something, and that it still has to: [`Game::cut_lands`].
        spot: V,
        due: bool,
        owed: Option<Owed>,
        /// The key was pressed shortly before the next cut was allowed ([`EAGER`]).
        asked: bool,
        /// Blood on the steel when the latest one began, 0..1. See [`Cuts::red`].
        blood: f32,
    }
}
impl Default for Cuts {
    fn default() -> Self {
        // As if it had all gone before: the first cut of a mission comes from above.
        let cross = Cut { stroke: Stroke::Cross, met: Met::Air };
        Self { now: cross, last: Cut { stroke: Stroke::Over, ..cross }, age: 99., apart: true, wall: false, wet: false, spot: O, due: false, owed: None, asked: false, blood: 0. }
    }
}

/// Seconds from one cut to the next. The rules in combat.rs ask for it.
pub const BEAT: f32 = 0.31;
/// Seconds a cut takes, with the whole way back. CUT in tools/arm_right.py.
pub const CUT: f32 = 0.64;
/// When the edge crosses the middle of the picture.
pub const CROSS: f32 = 0.050;
/// From here on the arm lets go of the cut, bit by bit.
const EASE: f32 = 0.46;
/// How long the blade sticks in a body, and how fast it moves meanwhile.
const BITE: f32 = 0.036;
const CRAWL: f32 = 0.06;
/// Seconds into the way back until the arm is no longer late from the bite.
const CAUGHT_UP: f32 = 0.20;
/// After a pause this long the hand is back at rest and a new series begins. A cut from the
/// left would first have to carry the blade all the way over there again.
const PAUSE: f32 = 0.51;
/// A press this many seconds before the next cut is allowed still counts, so that nobody
/// has to hit the exact moment to keep a series going.
pub const EAGER: f32 = 0.16;
/// The left arm makes room until here, and needs this long to come back. The backhand must
/// never go through it.
const ASIDE: f32 = 0.42;
const RETURN: f32 = 0.30;
/// The same for a cut that leaves this side: the edge is gone from there when it crosses.
const LEFT: f32 = 0.060;
const SWUNG: f32 = 0.20;
/// Farther away than this, a wall is out of reach of the steel: the cut goes through.
const REACH: f32 = 1.75;

/// 0 to 1 with a soft start and a soft end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Stroke {
    /// What follows in a series.
    fn after(self) -> Stroke {
        use Stroke::*;
        match self {
            Down => Back,
            Back => Sweep,
            Sweep => Up,
            Up => Over,
            Over => Cross,
            Cross | Thrust => Down,
        }
    }
    /// It takes the blade to the left side, where only a backhand can go on.
    fn ends_left(self) -> bool {
        matches!(self, Stroke::Down | Stroke::Sweep | Stroke::Over)
    }
    /// How the edge goes up, seen by the player: -1 straight down.
    fn rises(self) -> f32 {
        match self {
            Stroke::Down => -0.45,
            Stroke::Back | Stroke::Thrust => 0.10,
            Stroke::Sweep => -0.10,
            Stroke::Over => -0.80,
            Stroke::Up => 0.75,
            Stroke::Cross => -0.50,
        }
    }
    /// Which way it throws whoever it hits: to the right and ahead, as the player sees it.
    fn throws(self) -> (f32, f32) {
        match self {
            Stroke::Down => (-0.85, 0.45),
            Stroke::Back => (0.90, 0.35),
            Stroke::Over => (-0.25, 0.85),
            Stroke::Up => (0.65, 0.70),
            Stroke::Thrust => (0.10, 1.),
            Stroke::Sweep => (-0.95, 0.30),
            Stroke::Cross => (0.75, 0.50),
        }
    }
}

impl Cut {
    /// Which moment of the clip is to be seen `t` seconds after the press.
    pub fn moment(self, t: f32) -> f32 {
        let past = t - CROSS;
        if past <= 0. {
            return t;
        }
        match self.met {
            Met::Air => t,
            Met::Flesh if past < BITE => CROSS + past * CRAWL,
            Met::Flesh if t < CAUGHT_UP => {
                let from = CROSS + BITE * CRAWL;
                from + (past - BITE) * (CAUGHT_UP - from) / (CAUGHT_UP - CROSS - BITE)
            }
            Met::Flesh => t,
            // Thrown back the way it came, quickly at first.
            // A thrust not so far, or the fist would leave the picture.
            Met::Steel => {
                let far = if self.stroke == Stroke::Thrust { 0.011 } else { 0.016 };
                CROSS - far * (1. - (-past / 0.018).exp())
            }
        }
    }
    /// How much of the arm the cut still has, apart from its beginning.
    fn grasp(self, t: f32) -> f32 {
        match self.met {
            Met::Steel => 1. - smooth((t - CROSS - 0.03) / 0.22),
            _ => 1. - smooth((t - EASE) / (CUT - EASE)),
        }
    }
    /// The hand trembles from a blow against something hard, -1..1.
    fn ringing(self, t: f32) -> f32 {
        let past = t - CROSS;
        if self.met != Met::Steel || past <= 0. {
            return 0.;
        }
        (past * 95.).sin() * (-past / 0.055).exp()
    }
    /// How far head and shoulders are into the cut: a touch against it while the arm winds
    /// up, then 1 all at once, then back like on a hard spring.
    fn along(self, t: f32) -> f32 {
        if t > 1. {
            return 0.;
        }
        let at = self.moment(t);
        let back = |t: f32| {
            let t = t.max(0.);
            (-19. * t).exp() * ((17. * t).cos() + 19. / 17. * (17. * t).sin())
        };
        let windup = -0.20 * smooth(t / 0.022) * (1. - smooth((t - 0.022) / 0.022));
        const FULL: f32 = 0.074;
        windup
            + match self.met {
                // Stopped halfway. The head springs back sooner than the arm.
                Met::Steel => smooth((t - 0.028) / 0.034) * 0.58 * back(t - 0.062),
                _ => smooth((at - 0.026) / (FULL - 0.026)) * back(at - FULL),
            }
    }
    /// The left arm is thrown the other way, a moment later than the head and longer, or
    /// the whole body would spin around with the blade.
    fn counter(self, t: f32) -> f32 {
        if t > 3. {
            return 0.;
        }
        smooth((t - 0.020) / 0.065) * (-(t - 0.085).max(0.) / 0.09).exp()
    }
    /// Where the left arm goes to make room, in metres to the left, up and forward from its
    /// pose beside the ribs: just far enough for the blade to pass above it. The back of the
    /// hand stays in the corner of the picture, because an arm that vanishes looks cut off.
    fn aside(self) -> V {
        match self.stroke {
            Stroke::Down => V(0.090, -0.020, 0.010),
            Stroke::Sweep => V(0.105, -0.050, 0.),
            Stroke::Over => V(0.065, 0.045, 0.030),
            // The blade leaves this side: the hand opens after it.
            Stroke::Back => V(0.065, 0.030, 0.010),
            Stroke::Up => V(0.055, 0.010, 0.010),
            Stroke::Cross => V(0.075, 0.030, 0.),
            Stroke::Thrust => V(0.035, -0.020, -0.080),
        }
    }
    /// How far the counterweight swings beyond that.
    fn flung(self) -> V {
        match self.stroke {
            Stroke::Down => V(0.060, 0.035, -0.090),
            Stroke::Over => V(0.030, -0.070, -0.070),
            Stroke::Back => V(0.090, 0.030, -0.030),
            Stroke::Up => V(0.050, -0.080, -0.040),
            Stroke::Thrust => V(0.040, 0.010, -0.110),
            Stroke::Sweep => V(0.050, -0.010, -0.080),
            Stroke::Cross => V(0.060, 0.040, -0.030),
        }
    }
    /// How the head goes along: a touch against the cut while the arm winds up, then it is
    /// thrown after it, then back like on a spring. On top of that it trembles for a few
    /// pictures, and harder if the blade was stopped by something. `wall`: by a wall.
    fn nod(self, t: f32, wall: bool) -> Nod {
        if t > 1. {
            return Nod::NONE;
        }
        // Small, because in a series there are three of them in a second.
        // Degrees up, right, tilted right. Centimetres right, up, forward.
        let (turn, shift) = match self.stroke {
            Stroke::Down => (V(-2.1, -2.6, -4.0), V(-1.2, -1.7, 4.4)),
            Stroke::Back => (V(-0.5, 2.9, 3.9), V(1.4, -0.5, 4.0)),
            Stroke::Over => (V(-3.7, -0.7, -1.6), V(-0.5, -2.6, 4.8)),
            Stroke::Up => (V(2.8, 1.8, 3.2), V(1.0, 1.3, 3.5)),
            Stroke::Thrust => (V(-0.9, -0.8, -2.4), V(-0.8, -1.0, 9.0)),
            Stroke::Sweep => (V(-1.4, -2.8, -3.7), V(-1.4, -1.4, 4.0)),
            Stroke::Cross => (V(-1.8, 2.3, 3.9), V(1.2, -1.6, 4.0)),
        };
        let nod = Nod { up: turn.0, turn: turn.1, roll: turn.2, shift: shift * 0.01 }.times(self.along(t));
        let past = t - CROSS;
        // The air itself, torn: one hard tremble while the blade is at its fastest.
        let gust = if past > -0.02 { smooth((past + 0.02) / 0.016) * (-(past + 0.004).max(0.) / 0.026).exp() } else { 0. };
        let mut nod = nod
            + Nod {
                up: (t * 146.).sin() * 0.42 * gust,
                turn: (t * 121. + 1.).sin() * 0.30 * gust,
                roll: (t * 158. + 2.).sin() * 0.50 * gust,
                shift: O,
            };
        if past > 0. && self.met != Met::Air {
            // Each has its own feeling. A body: one deep thud. Armour: a hard, high ringing.
            // A wall: a shorter and duller one that goes through the whole arm.
            let (hard, length, tremble, fast) = match (self.met, wall) {
                (Met::Steel, false) => (1.80, 0.046, 1.15, 172.),
                (Met::Steel, true) => (2.10, 0.036, 0.85, 128.),
                _ => (1.45, 0.046, 0.70, 112.),
            };
            let blow = smooth(past / 0.014) * (-past / length).exp();
            let (shake, twist) = ((past * fast).sin() * tremble * blow, (past * fast * 0.83).cos() * tremble * blow);
            nod = nod
                + Nod {
                    up: 0.9 * hard * blow + shake,
                    turn: -turn.1.signum() * 0.7 * hard * blow + 0.5 * twist,
                    roll: -turn.2.signum() * 1.0 * hard * blow + 0.9 * twist,
                    shift: Z * (-0.022 * hard * blow),
                };
        }
        Nod { up: nod.up.to_radians(), turn: nod.turn.to_radians(), roll: nod.roll.to_radians(), shift: nod.shift }
    }
}

impl Cuts {
    /// What is to be seen `t` seconds after the latest press: both cuts, each with its
    /// moment in the clip and how much of the arm it has. The older one comes first.
    pub fn layers(&self, t: f32) -> [(Cut, f32, f32); 2] {
        let old = t + self.age;
        [
            (self.last, self.last.moment(old), self.last.grasp(old)),
            (self.now, self.now.moment(t), smooth(t / 0.024) * self.now.grasp(t)),
        ]
    }
    /// How busy the arm is with cutting, 0..1.
    pub fn weight(&self, t: f32) -> f32 {
        1. - self.layers(t).iter().map(|l| 1. - l.2).product::<f32>()
    }
    /// How far the left arm is out of the way, 0..1. While the blade rests on its side it
    /// waits. A backhand takes the blade away from there, and the arm comes back at once, as
    /// the counterweight of what the other one does.
    pub fn opened(&self, t: f32) -> f32 {
        let stays = |cut: Cut, t: f32| {
            let (from, long) = if cut.stroke.ends_left() { (ASIDE, RETURN) } else { (LEFT, SWUNG) };
            1. - smooth((t - from) / long)
        };
        let before = if self.apart { stays(self.last, t + self.age) } else { 0. };
        1. - (1. - before) * (1. - smooth(t / 0.07) * stays(self.now, t))
    }
    /// The head follows both of them, too.
    pub fn nod(&self, t: f32) -> Nod {
        self.last.nod(t + self.age, false) + self.now.nod(t, self.wall)
    }
    /// The view opens a little while the blade tears through the picture, 0..1, and closes
    /// again at once. Most of all behind a thrust.
    pub fn lunge(&self, t: f32) -> f32 {
        let much = if self.now.stroke == Stroke::Thrust { 1. } else { 0.65 };
        smooth((t - 0.026) / 0.034) * (1. - smooth((t - 0.064) / 0.110)) * much
    }
    /// What the left arm does meanwhile, in metres to the left, up and forward.
    pub fn balance(&self, t: f32) -> V {
        // From where the cut before left it to its new place, and it swings a little.
        let way = self.last.aside() + (self.now.aside() - self.last.aside()) * smooth(t / 0.08);
        way * self.opened(t) + self.last.flung() * self.last.counter(t + self.age) + self.now.flung() * self.now.counter(t)
    }
    /// The trembling of the right hand, -1..1.
    pub fn ringing(&self, t: f32) -> f32 {
        self.now.ringing(t)
    }
    /// Blood on the steel, 0..1. Every cut that hits nobody flings most of it off, and what
    /// is left runs down and dries.
    pub fn red(&self, t: f32) -> f32 {
        if self.now.met == Met::Flesh && self.wet {
            return self.blood.max(smooth((t - CROSS) / 0.05)) * (1. - smooth((t - 14.) / 30.));
        }
        self.blood * (1. - 0.7 * smooth((t - 0.03) / 0.08)) * (1. - smooth((t - 6.) / 20.))
    }
    /// Which one flows out of the latest, `t` seconds after its beginning.
    fn next(&self, t: f32, thrust: bool) -> Stroke {
        // The arm is on the left: there is only one way.
        let left = t < PAUSE && self.now.stroke.ends_left();
        let thrusts = self.now.stroke == Stroke::Thrust;
        if thrust && !left && !thrusts {
            return Stroke::Thrust;
        }
        // After a thrust comes what would have come without it.
        let next = if thrusts { self.last.stroke } else { self.now.stroke }.after();
        // With the arm on the right or at rest, a backhand has nowhere to begin.
        if !left && !next.ends_left() { next.after() } else { next }
    }
}

impl Game {
    /// Begin the next cut. Called when the rules have allowed one. What it meets is told
    /// afterwards, by [`Game::cut_meets`].
    pub fn next_cut(&mut self) {
        let d = self.dir();
        // Somebody right in front of the point, or the weight of a sprint behind it.
        let near = self.guards.iter().any(|g| {
            let to = g.b.p + Y * (g.size().1 * 1.4) - self.eye();
            g.up() && to.len() < 1.9 && to.flat().unit().dot(d.flat().unit()) > 0.975
        });
        let rushing = self.motion.speed > 6.7 && self.b.ground;
        // The cut at the end of a fall leaves the blade where a low one does, so the series goes
        // on from there. Its edge crosses later after its beginning than the others.
        let fell = self.plunge.cut;
        if fell < crate::plunge::CUT && fell < self.poise.swing {
            let p = &mut self.poise;
            p.cuts.blood = p.cuts.red(p.swing);
            p.cuts.now = Cut { stroke: Stroke::Sweep, met: Met::Air };
            p.swing = (fell - 0.062).max(0.);
        }
        let stroke = self.poise.cuts.next(self.poise.swing, near || rushing);
        self.cut_as(stroke);
    }
    /// Begin a certain cut.
    pub fn cut_as(&mut self, stroke: Stroke) {
        self.cut_pays();
        let p = &mut self.poise;
        p.cuts.blood = p.cuts.red(p.swing);
        (p.cuts.wet, p.cuts.wall, p.cuts.due) = (false, false, false);
        p.cuts.last = p.cuts.now;
        p.cuts.age = p.swing;
        p.cuts.apart = p.shot.min(p.cast) >= p.swing;
        p.cuts.now = Cut { stroke, met: Met::Air };
        p.swing = 0.;
        p.left = matches!(stroke, Stroke::Back | Stroke::Up | Stroke::Cross);
    }
    /// The latest cut ran into something, `far` metres from the eyes. Whether that bleeds
    /// is `Cuts::wet`.
    pub fn cut_meets(&mut self, met: Met, far: f32) {
        if met != Met::Steel || far < REACH {
            self.poise.cuts.now.met = met;
            // Somebody's armour is always in reach: combat.rs tells no distance for it.
            self.poise.cuts.wall = met == Met::Steel && far > 0.;
            // On the line of sight, unless somebody knows better (`cut_as` forgets it).
            self.poise.cuts.spot = self.eye() + self.dir() * if far > 0. { far - 0.05 } else { 1.2 };
            self.poise.cuts.due = met != Met::Air;
        }
    }
    /// What flies when the edge arrives: once per step, after the clock of the cut has moved.
    /// The rules have settled everything at the press of the key, but sparks and drops that are
    /// there before the blade is would give that away. All of it follows the edge.
    pub fn cut_lands(&mut self) {
        if self.poise.swing >= CROSS {
            self.cut_pays();
        }
        let c = self.poise.cuts;
        // Sparks come with the blow. Out of a body the steel first has to come free again, and
        // then it tears everything along: what the blow itself throws flew when it got there.
        let flesh = c.now.met == Met::Flesh && c.wet;
        if !c.due || self.poise.swing < CROSS + if flesh { BITE * 0.8 } else { 0. } {
            return;
        }
        self.poise.cuts.due = false;
        let (aside, ahead) = c.now.stroke.throws();
        let (right, d) = (self.right(), self.dir().flat().unit());
        let rise = c.now.stroke.rises();
        if flesh {
            // A string of drops torn along by the steel, and a little that comes back.
            let way = right * aside + d * (ahead * 0.6) + Y * (rise * 0.7 + 0.15);
            let to = self.stains.last().map(|s| s.nr);
            self.gush(to, c.spot, &[
                Jet { way, wide: 0.16, pace: (3., 9.5), size: (3., 11.), many: 36, row: 12 },
                Jet { way: way + Y * 0.3, wide: 0.5, pace: (1.6, 6.), size: (3., 14.), many: 22, row: 1 },
                Jet { way: Y * 0.35 - d, wide: 0.6, pace: (0.7, 2.2), size: (1.6, 4.5), many: 8, row: 1 },
            ]);
            return;
        }
        // Steel on something hard. The sparks fly on the way the edge was going, off the
        // surface and back at whoever struck, and the hottest ones die last.
        let way = right * aside - d * 0.45 + Y * rise;
        for k in 0..34u32 {
            let r = |n: u32| chance(self.beat.wrapping_mul(31).wrapping_add(k * 11 + n));
            let loose = (right * (r(0) - 0.5) + Y * (r(1) - 0.35) + d * (r(2) - 0.6)) * 1.5;
            let pace = 1.6 + 7.5 * r(3) * r(3);
            let from = c.spot + (right * aside + Y * rise) * (0.16 * (r(4) - 0.5));
            self.fx.push((from, (way + loose).unit() * pace, 0.07 + 0.26 * r(5) * r(5), [0xfff0d0, 0xffc88a, 0xff9a4a][(k % 3) as usize]));
        }
        if c.wall {
            self.sounds.push(Cue::Notch);
        }
    }
    /// Whoever the edge has reached is thrown back and bleeds.
    fn cut_pays(&mut self) {
        let Some(o) = self.poise.cuts.owed.take().filter(|o| o.who < self.guards.len()) else { return };
        if o.bleeds {
            self.bleed(o.who, o.push, true, o.dead);
        }
        let b = &mut self.guards[o.who].b;
        b.v = o.push;
        b.ground = false;
    }
    /// The body of whoever was just hit jerks along with the blade once it arrives.
    pub fn cut_jolts(&mut self, i: usize) {
        let cut = self.poise.cuts.now;
        let (aside, ahead) = cut.stroke.throws();
        let hard = if cut.met == Met::Steel { 0.35 } else { 1. };
        let way = self.right() * aside + self.dir().flat().unit() * ahead;
        self.guards[i].motion.struck(way * hard, CROSS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long fight: never the same cut twice in a row, and all of them turn up.
    #[test]
    fn cuts_flow_and_never_repeat() {
        for (pause, thrust) in [(BEAT, false), (BEAT, true), (3., false), (3., true)] {
            let mut g = Game::new();
            let mut seen = Vec::new();
            for _ in 0..12 {
                let next = g.poise.cuts.next(pause, thrust);
                assert_ne!(next, g.poise.cuts.now.stroke);
                g.cut_as(next);
                seen.push(next);
            }
            let kinds = Stroke::ALL.iter().filter(|s| seen.contains(s)).count();
            assert!(kinds >= match (pause < PAUSE, thrust) { (true, false) => 6, (true, true) => 7, _ => 3 }, "{pause} {thrust}: {seen:?}");
            assert_eq!(seen.contains(&Stroke::Thrust), thrust);
        }
        // The first one of a mission comes from the upper right.
        assert_eq!(Cuts::default().next(99., false), Stroke::Down);
    }

    /// Whatever the blade meets, the clip runs without jumps and ends at rest.
    #[test]
    fn a_hit_changes_the_picture_without_a_jump() {
        for &met in Met::ALL {
            let cut = Cut { stroke: Stroke::Down, met };
            let mut last = 0.;
            for i in 1..140 {
                let t = i as f32 / 120.;
                let at = cut.moment(t);
                assert!((at - last).abs() < 1.6 / 120., "{met:?} at {t}: {last} {at}");
                last = at;
            }
            // Everybody reaches the middle at the same time.
            assert_eq!(cut.moment(CROSS), CROSS);
            assert!(cut.grasp(CROSS + 0.03) > 0.99 && cut.grasp(CUT) == 0.);
        }
        // It sticks in a body, and bounces off a wall.
        let at = |met: Met, t: f32| Cut { stroke: Stroke::Down, met }.moment(t);
        assert!(at(Met::Flesh, CROSS + 0.04) < CROSS + 0.01);
        assert!(at(Met::Steel, CROSS + 0.04) < CROSS - 0.012);
    }

    /// Blood shows when the edge arrives, never before, and two cuts into the air later
    /// there is hardly any left.
    #[test]
    fn blood_is_flung_off() {
        let mut g = Game::new();
        g.cut_as(Stroke::Down);
        g.cut_meets(Met::Flesh, 1.);
        assert_eq!(g.poise.cuts.red(1.), 0.);
        g.poise.cuts.wet = true;
        assert!(g.poise.cuts.red(CROSS) == 0. && g.poise.cuts.red(0.3) == 1.);
        for left in [0.31, 0.1] {
            g.poise.swing = 0.5;
            let before = g.poise.cuts.red(0.5);
            g.cut_as(Stroke::Back);
            assert_eq!(g.poise.cuts.red(0.), before);
            assert!(g.poise.cuts.red(0.5) < left);
        }
        assert_eq!(g.poise.cuts.red(60.), 0.);
    }

    /// Steel throws sparks and flesh throws drops when the edge is there, not at the press of
    /// the key. A cut into the air throws nothing.
    #[test]
    fn what_a_cut_throws_flies_when_the_edge_arrives() {
        for (met, far) in [(Met::Steel, 0.), (Met::Steel, 1.2), (Met::Steel, 2.4), (Met::Flesh, 1.), (Met::Air, 0.)] {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            for _ in 0..10 {
                g.tick(1. / 120., &[0; 512]);
            }
            (g.fx, g.spurts) = Default::default();
            g.cut_as(Stroke::Down);
            g.cut_meets(met, far);
            g.poise.cuts.wet = met == Met::Flesh;
            let hard = met == Met::Steel && far < REACH;
            let mut when = None;
            let mut rung = 0;
            for i in 1..40 {
                g.sounds.clear();
                g.tick(1. / 120., &[0; 512]);
                rung += g.sounds.iter().filter(|s| **s == Cue::Notch).count();
                let thrown = if met == Met::Flesh { g.spurts.len() } else { g.fx.len() };
                if when.is_none() && thrown > 0 {
                    when = Some(i as f32 / 120.);
                }
            }
            assert_eq!(when.is_some(), hard || met == Met::Flesh, "{met:?} at {far} m");
            let at = CROSS + if met == Met::Flesh { BITE * 0.8 } else { 0. };
            assert!(when.is_none_or(|t| (at - 0.001..at + 0.02).contains(&t)), "{met:?}: after {when:?}");
            assert_eq!(rung, (hard && far > 0.) as usize, "only a wall is heard from here");
        }
    }

    /// Down from a jump with a cut, and the next one follows from the side on which the blade
    /// is. The arms belong to it at once.
    #[test]
    fn the_series_goes_on_after_the_cut_at_the_end_of_a_fall() {
        let mut g = crate::tests::arena();
        g.menu = false;
        g.guards.truncate(1);
        let step = |g: &mut Game, n: usize| (0..n).for_each(|_| g.tick(1. / 120., &[0; 512]));
        g.b.p = V(0., 1.5, 20.);
        g.b.ground = false;
        step(&mut g, 2);
        g.key(9);
        while g.cool <= 0. || !g.b.ground {
            step(&mut g, 1);
        }
        assert!(g.plunge.cut < 0.2 && g.slicing() == 1. && g.poise.swing > g.plunge.cut, "{} {} {}", g.plunge.cut, g.slicing(), g.poise.swing);
        while g.cool > 0. {
            step(&mut g, 1);
        }
        g.key(9);
        assert_eq!((g.poise.cuts.last.stroke, g.poise.cuts.now.stroke), (Stroke::Sweep, Stroke::Up));
        step(&mut g, 4);
        assert_eq!(g.slicing(), 0.);
    }

    /// Somebody who is cut is dead at the press of the key, but until the edge is there nothing
    /// is to be seen of it: no blood, and nobody flies away from a blade that is still coming.
    #[test]
    fn a_body_moves_and_bleeds_only_when_the_edge_is_there() {
        for hp in [1, 9] {
            let mut g = crate::tests::arena();
            g.menu = false;
            g.guards.truncate(1);
            g.yaw = 0.;
            let me = g.b.p;
            let foe = &mut g.guards[0];
            (foe.b.p, foe.face, foe.alert, foe.hp, foe.role, foe.mind) = (me - Z * 1.4, Z, 1., hp, Role::Guard, Mind::Combat);
            foe.b.v = O;
            g.attack(true);
            assert_eq!(g.guards[0].hp, hp - 1, "the rule decides at once");
            let mut when = None;
            for i in 1..30 {
                let before = g.guards[0].b.v;
                g.tick(1. / 120., &[0; 512]);
                let thrown = (g.guards[0].b.v - before).len() > 2.5;
                assert!(when.is_some() || thrown == !g.spurts.is_empty(), "{hp} step {i}: thrown {thrown}, drops {}, {before:?} {:?}", g.spurts.len(), g.guards[0].b.v);
                if thrown && when.is_none() {
                    when = Some(i as f32 / 120.);
                }
            }
            assert!(when.is_some_and(|t| (CROSS - 0.001..CROSS + 0.012).contains(&t)), "{hp}: {when:?}");
        }
    }

    /// `dev/test -v how_long_a_fight_takes`: against each kind that needs more than one cut,
    /// face to face, somebody who walks at them and cuts as often as `pause` allows. Prints
    /// seconds until they are down and what it cost, over many beginnings.
    #[test]
    #[ignore]
    fn how_long_a_fight_takes() {
        for role in [Role::Warden, Role::Hunter, Role::Protector, Role::Enforcer] {
            for pause in [0.40, BEAT] {
                let (mut time, mut lost, mut won) = (0., 0., 0);
                const ROUNDS: usize = 40;
                for round in 0..ROUNDS {
                    let mut g = crate::tests::arena();
                    let far = 2. + 6. * round as f32 / ROUNDS as f32;
                    g.b.p = V(0., 0., far);
                    g.beat = round as u32 * 7919;
                    let foe = &mut g.guards[1];
                    (foe.role, foe.hp, foe.alert, foe.face, foe.mind) = (role, role.stats().hp, 1., Z, Mind::Combat);
                    let mut down = [0; 512];
                    down[26] = 1;
                    g.hp = 100.;
                    let mut t = 0.;
                    while t < 12. && g.hp > 0. && g.guards[1].up() {
                        let to = g.guards[1].b.p + Y * 1.2 - g.eye();
                        (g.yaw, g.pitch) = (to.0.atan2(-to.2), (to.1 / to.flat().len().max(0.1)).atan());
                        if to.len() < 2.6 && g.poise.swing >= pause {
                            g.attack(true);
                        }
                        g.tick(1. / 120., &down);
                        t += 1. / 120.;
                    }
                    won += !g.guards[1].up() as usize;
                    time += t;
                    lost += 100. - g.hp.max(0.);
                }
                let n = ROUNDS as f32;
                println!("{role:?} a cut every {pause} s: {won} of {ROUNDS} won, {:.2} s, {:.0} hp lost", time / n, lost / n);
            }
        }
    }

    /// A press just before the cut before is over is remembered, an early one is not.
    #[test]
    fn a_press_a_little_too_early_counts() {
        for (early, cuts) in [(0.08, 2), (0.22, 1)] {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.key(9);
            let mut presses = 1;
            for i in 0..72 {
                if i == ((BEAT - early) * 120.) as i32 {
                    g.key(9);
                    assert!(g.poise.swing > 0.05, "the rules did not wait");
                }
                let before = g.poise.swing;
                g.tick(1. / 120., &[0; 512]);
                presses += (g.poise.swing < before) as i32;
            }
            assert_eq!(presses, cuts, "{early}");
        }
    }

    /// The left arm is away whenever a backhand can come, because that begins on its side. As
    /// soon as the blade has left, it is back, and in the end it always is.
    #[test]
    fn the_left_arm_waits_for_the_blade_to_leave_its_side() {
        let mut g = Game::new();
        for &stroke in Stroke::ALL {
            g.poise.swing = 9.;
            g.cut_as(stroke);
            let c = &g.poise.cuts;
            assert!(c.opened(0.) < 1e-3 && c.balance(0.).len() < 1e-3);
            if stroke.ends_left() {
                assert!((7..36).all(|i| c.opened(i as f32 * 0.01) > 0.99), "{stroke:?}");
            } else {
                assert!(c.opened(0.055) > 0.8 && c.opened(0.26) < 0.01, "{stroke:?}");
            }
            assert!(c.opened(1.) == 0. && c.balance(1.).len() < 0.02);
        }
    }

    /// The next key press may come long before the arm is back.
    #[test]
    fn a_new_cut_takes_over_smoothly() {
        let mut g = Game::new();
        g.cut_as(Stroke::Down);
        g.poise.swing = BEAT;
        let before = g.poise.cuts.weight(BEAT);
        g.cut_as(Stroke::Back);
        assert!((g.poise.cuts.weight(0.) - before).abs() < 1e-4 && before > 0.99);
        let mut last = before;
        for i in 0..120 {
            let w = g.poise.cuts.weight(i as f32 / 120.);
            assert!((w - last).abs() < 0.12);
            last = w;
        }
        assert_eq!(last, 0.);
    }
}

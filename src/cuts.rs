//! The cuts with the blade: which one comes next, what it met, and how the eyes go along.
//!
//! The rules of a cut are in combat.rs and know nothing of all this: somebody in reach is
//! hit at the press of the key, and the next cut is possible 0.4 seconds later. What the
//! player sees needs a little longer. The edge crosses the middle of the picture after
//! [`CROSS`] seconds, and only then the blade visibly meets something.
//!
//! Five cuts take turns, and each begins where the last one ended:
//!
//! ```text
//!   Down   from the upper right to the lower left     then Back
//!   Back   from the left to the right                 then Over or Thrust
//!   Over   over the head and down                     then Up
//!   Up     from the lower left to the upper right     then Down or Thrust
//!   Thrust straight ahead, when somebody is close or out of a sprint
//! ```
//!
//! The arm itself moves in tools/arm_right.py (first person) and tools/player_poses.py
//! (third person). A cut that is interrupted by the next one is not forgotten: for a few
//! hundredths of a second both are mixed, so that the arm never jumps.
use super::*;
use crate::headwork::Nod;

data! {
    enum Stroke {
        Down,
        Back,
        Over,
        Up,
        Thrust,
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
        /// Whether whoever the latest one hit can bleed.
        wet: bool,
        /// The key was pressed shortly before the next cut was allowed ([`EAGER`]).
        asked: bool,
        /// Blood on the steel when the latest one began, 0..1. See [`Cuts::red`].
        blood: f32,
    }
}
impl Default for Cuts {
    fn default() -> Self {
        // As if it had all gone before: the first cut of a mission comes from above.
        let up = Cut { stroke: Stroke::Up, met: Met::Air };
        Self { now: up, last: Cut { stroke: Stroke::Over, ..up }, age: 99., apart: true, wet: false, asked: false, blood: 0. }
    }
}

/// Seconds a cut takes, with the whole way back. CUT in tools/arm_right.py.
pub const CUT: f32 = 0.70;
/// When the edge crosses the middle of the picture.
pub const CROSS: f32 = 0.088;
/// From here on the arm lets go of the cut, bit by bit.
const EASE: f32 = 0.42;
/// How long the blade sticks in a body, and how fast it moves meanwhile.
const BITE: f32 = 0.046;
const CRAWL: f32 = 0.14;
/// Seconds into the way back until the arm is no longer late from the bite.
const CAUGHT_UP: f32 = 0.40;
/// After a pause this long the hand is back at rest and a new series begins.
const PAUSE: f32 = 0.75;
/// A press this many seconds before the next cut is allowed still counts, so that nobody
/// has to hit the exact moment to keep a series going.
pub const EAGER: f32 = 0.16;
/// The left arm stays out of the way until here, and needs this long to come back. That is
/// longer than PAUSE: the backhand must never go through it.
const ASIDE: f32 = 0.80;
const RETURN: f32 = 0.45;
/// Farther away than this, a wall is out of reach of the steel: the cut goes through.
const REACH: f32 = 1.75;

/// 0 to 1 with a soft start and a soft end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Stroke {
    /// Which way it throws whoever it hits: to the right and ahead, as the player sees it.
    fn throws(self) -> (f32, f32) {
        match self {
            Stroke::Down => (-0.85, 0.45),
            Stroke::Back => (0.90, 0.35),
            Stroke::Over => (-0.25, 0.85),
            Stroke::Up => (0.65, 0.70),
            Stroke::Thrust => (0.10, 1.),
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
                let far = if self.stroke == Stroke::Thrust { 0.022 } else { 0.040 };
                CROSS - far * (1. - (-past / 0.030).exp())
            }
        }
    }
    /// How much of the arm the cut still has, apart from its beginning.
    fn grasp(self, t: f32) -> f32 {
        match self.met {
            Met::Steel => 1. - smooth((t - CROSS - 0.05) / 0.30),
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
    /// up, then 1, then back like on a spring.
    fn along(self, t: f32) -> f32 {
        let at = self.moment(t);
        let back = |t: f32, stiff: f32, fast: f32| {
            let t = t.max(0.);
            (-stiff * t).exp() * ((fast * t).cos() + stiff / fast * (fast * t).sin())
        };
        let windup = -0.35 * smooth(at / 0.034) * (1. - smooth((at - 0.034) / 0.045));
        const FULL: f32 = 0.135;
        let along = match self.met {
            _ if t > 3. => 0.,
            // Stopped halfway. The head springs back sooner than the arm.
            Met::Steel => smooth((t - 0.045) / 0.075) * 0.55 * back(t - 0.12, 13., 14.),
            _ => smooth((at - 0.045) / (FULL - 0.045)) * back(at - FULL, 7.5, 9.),
        };
        windup + along
    }
    /// Where the left arm goes to keep the balance, in metres to the left, up and forward.
    fn aside(self) -> V {
        match self.stroke {
            // The blade comes down on the left: well out of its way.
            Stroke::Down => V(0.075, -0.060, -0.045),
            Stroke::Over => V(0.065, -0.070, -0.040),
            Stroke::Back => V(0.060, 0.010, -0.030),
            Stroke::Up => V(0.045, -0.030, -0.020),
            Stroke::Thrust => V(0.030, -0.015, -0.090),
        }
    }
    /// How the head goes along: a touch against the cut while the arm winds up, then with
    /// it, then back like on a spring.
    fn nod(self, t: f32) -> Nod {
        // Degrees up, right, tilted right. Centimetres right, up, forward.
        let (turn, shift) = match self.stroke {
            Stroke::Down => (V(-1.3, -1.7, -2.5), V(-1.2, -1.2, 3.5)),
            Stroke::Back => (V(-0.4, 1.8, 2.3), V(1.3, -0.5, 3.0)),
            Stroke::Over => (V(-2.1, -0.6, -1.3), V(-0.5, -2.0, 4.5)),
            Stroke::Up => (V(1.5, 1.2, 2.1), V(1.0, 0.9, 3.0)),
            Stroke::Thrust => (V(-0.6, -0.6, -1.5), V(-0.6, -0.8, 8.0)),
        };
        let mut nod = Nod { up: turn.0, turn: turn.1, roll: turn.2, shift: shift * 0.01 };
        nod = nod.times(self.along(t));
        // The blow itself: short and hard, against the direction of the cut.
        let past = t - CROSS;
        if past > 0. && past < 1. && self.met != Met::Air {
            let steel = self.met == Met::Steel;
            let (hard, length) = if steel { (1., 0.085) } else { (0.55, 0.055) };
            let blow = smooth(past / 0.014) * (-past / length).exp() * hard;
            let shake = (past * 100.).sin() * blow;
            nod = nod
                + Nod {
                    up: 0.9 * blow + 0.35 * shake,
                    turn: -turn.1.signum() * 0.5 * blow,
                    roll: -turn.2.signum() * 0.7 * blow + 0.5 * shake,
                    shift: Z * (-0.022 * blow),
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
            (self.now, self.now.moment(t), smooth(t / 0.036) * self.now.grasp(t)),
        ]
    }
    /// How busy the arm is with cutting, 0..1.
    pub fn weight(&self, t: f32) -> f32 {
        1. - self.layers(t).iter().map(|l| 1. - l.2).product::<f32>()
    }
    /// How far the left arm is out of the way, 0..1. It needs a little longer than the
    /// right one, or it would jump. Between cuts in a slow rhythm it stays there.
    pub fn opened(&self, t: f32) -> f32 {
        let stays = |t: f32| 1. - smooth((t - ASIDE) / RETURN);
        let before = if self.apart { stays(t + self.age) } else { 0. };
        1. - (1. - before) * (1. - smooth(t / 0.10) * stays(t))
    }
    /// The head follows both of them, too.
    pub fn nod(&self, t: f32) -> Nod {
        self.last.nod(t + self.age) + self.now.nod(t)
    }
    /// What the left arm does meanwhile, in metres to the left, up and forward.
    pub fn balance(&self, t: f32) -> V {
        // From where the cut before left it to its new place, and it swings a little.
        let way = self.last.aside() + (self.now.aside() - self.last.aside()) * smooth(t / 0.10);
        way * self.opened(t) + self.last.aside() * (0.3 * self.last.along(t + self.age)) + self.now.aside() * (0.3 * self.now.along(t))
    }
    /// The trembling of the right hand, -1..1.
    pub fn ringing(&self, t: f32) -> f32 {
        self.now.ringing(t)
    }
    /// Blood on the steel, 0..1. Every cut that hits nobody flings most of it off, and what
    /// is left runs down and dries.
    pub fn red(&self, t: f32) -> f32 {
        if self.now.met == Met::Flesh && self.wet {
            return self.blood.max(smooth((t - CROSS) / 0.07)) * (1. - smooth((t - 14.) / 30.));
        }
        self.blood * (1. - 0.7 * smooth((t - 0.06) / 0.10)) * (1. - smooth((t - 6.) / 20.))
    }
    /// Which one flows out of the latest, `t` seconds after its beginning.
    fn next(&self, t: f32, thrust: bool) -> Stroke {
        use Stroke::*;
        match (self.now.stroke, t < PAUSE) {
            // The arm is on the left: there is only one way.
            (Down, true) => Back,
            (Over, true) => Up,
            // The arm is on the right or at rest.
            (last, _) if thrust && last != Thrust => Thrust,
            (Down | Back, _) => Over,
            (Over | Up, _) => Down,
            // What would have come without the thrust.
            (Thrust, _) if matches!(self.last.stroke, Down | Back) => Over,
            (Thrust, _) => Down,
        }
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
        let stroke = self.poise.cuts.next(self.poise.swing, near || rushing);
        self.cut_as(stroke);
    }
    /// Begin a certain cut.
    pub fn cut_as(&mut self, stroke: Stroke) {
        let p = &mut self.poise;
        p.cuts.blood = p.cuts.red(p.swing);
        p.cuts.wet = false;
        p.cuts.last = p.cuts.now;
        p.cuts.age = p.swing;
        p.cuts.apart = p.shot.min(p.cast) >= p.swing;
        p.cuts.now = Cut { stroke, met: Met::Air };
        p.swing = 0.;
        p.left = matches!(stroke, Stroke::Back | Stroke::Up);
    }
    /// The latest cut ran into something, `far` metres from the eyes. Whether that bleeds
    /// is `Cuts::wet`.
    pub fn cut_meets(&mut self, met: Met, far: f32) {
        if met != Met::Steel || far < REACH {
            self.poise.cuts.now.met = met;
        }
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
        for (pause, thrust) in [(0.4, false), (0.4, true), (3., false), (3., true)] {
            let mut g = Game::new();
            let mut seen = Vec::new();
            for _ in 0..12 {
                let next = g.poise.cuts.next(pause, thrust);
                assert_ne!(next, g.poise.cuts.now.stroke);
                g.cut_as(next);
                seen.push(next);
            }
            let kinds = Stroke::ALL.iter().filter(|s| seen.contains(s)).count();
            assert!(kinds >= if pause < PAUSE { 4 } else { 2 }, "{pause} {thrust}: {seen:?}");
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
            assert!(cut.grasp(0.1) > 0.99 && cut.grasp(CUT) == 0.);
        }
        // It sticks in a body, and bounces off a wall.
        let at = |met: Met, t: f32| Cut { stroke: Stroke::Down, met }.moment(t);
        assert!(at(Met::Flesh, CROSS + 0.04) < CROSS + 0.01);
        assert!(at(Met::Steel, CROSS + 0.04) < CROSS - 0.02);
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

    /// A press just before the cut before is over is remembered, an early one is not.
    #[test]
    fn a_press_a_little_too_early_counts() {
        for (early, cuts) in [(0.08, 2), (0.30, 1)] {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.key(9);
            let mut presses = 1;
            for i in 0..96 {
                if i == ((0.4 - early) * 120.) as i32 {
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

    /// The left arm is away whenever the backhand or the rising cut can come, and comes
    /// back in the end.
    #[test]
    fn the_left_arm_waits_for_the_series_to_end() {
        let mut g = Game::new();
        g.cut_as(Stroke::Down);
        let c = &g.poise.cuts;
        assert!(c.opened(0.) < 1e-3 && c.balance(0.).len() < 1e-3);
        assert!((12..75).all(|i| c.opened(i as f32 * 0.01) > 0.99));
        assert!(c.opened(1.3) == 0. && c.balance(1.3).len() < 0.02);
    }

    /// The next key press may come long before the arm is back.
    #[test]
    fn a_new_cut_takes_over_smoothly() {
        let mut g = Game::new();
        g.cut_as(Stroke::Down);
        g.poise.swing = 0.4;
        let before = g.poise.cuts.weight(0.4);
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

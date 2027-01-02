//! Hands and feet while climbing: which rung each of them is on, and where a ledge is
//! gripped.
//!
//! pipes.rs and `mantle_goal` move the body. This file moves the four limbs that would
//! have to do it: a hand stays exactly where it is on its rung while the body rises past
//! it, and only when it gets too low does it let go, reach past the other one and close
//! around the next. How far it reaches depends on the speed.
//!
//! Nothing here changes where the player goes. It is part of the simulation all the same,
//! because the sound of a grab, the pull of the arms and the pictures have to agree.
//!
//! The way to a picture: [`Game::grips`] says for one hand what it holds, in the world.
//! grasp.rs bends the arm to match, for the arms in front of the camera and for the body
//! seen from outside alike. `nod_climb` in headwork.rs moves the head along.
use super::*;
use pipes::{Make, Route, OFF, ROUTES};

/// Ladders: height of the first rung above the foot, and from one to the next.
pub const RUNG: (f32, f32) = (0.32, 0.3);
/// Pipes and bundles have pegs on alternating sides, the first one on the left.
pub const PEG: (f32, f32) = (0.45, 0.32);
/// Length of a link of a chain.
pub const LINK: f32 = 0.16;
/// How far to the side the hands and feet are on a ladder, and the feet on pegs.
const ASIDE: f32 = 0.105;
const STEP: f32 = 0.128;

/// The four limbs, in the order of `Climber::limbs`.
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;

/// Where a hand takes hold and where it lets go, above the soles. The eyes are at 1.62.
const HAND: (f32, f32) = (1.90, 1.18);
/// The same on pipes and chains. Both hands are in the middle there, and higher up they
/// would leave the picture and drag an elbow in front of the eyes.
const FIST: (f32, f32) = (1.80, 1.14);
/// The same for the feet.
const FOOT: (f32, f32) = (0.66, -0.04);

data! {
    /// One hand or foot on a pipe. Heights are in the world.
    #[derive(Copy, Default, Debug, PartialEq)]
    struct Limb {
        /// The hold it left, and the one it is on or on its way to.
        from: f32,
        to: f32,
        /// How far it has come: 0 letting go, 1 arrived.
        t: f32,
        /// How much it belongs to the wall at all, 0..1. A hand that shoots does not.
        w: f32,
    }
}
data! {
    /// The ledge that is being climbed, or was a moment ago. The hands need it a little
    /// longer than the body does.
    #[derive(Copy, Default, Debug)]
    struct Ledge {
        /// A point on the edge straight in front of the player, and the way in.
        edge: V,
        ahead: V,
        /// How far the edge goes on to the left and to the right of that point, and how
        /// deep the surface behind it is.
        span: [f32; 2],
        deep: f32,
        /// Metres to climb when it began, and how far the body then moves forwards.
        tall: f32,
        far: f32,
        /// How fast the player was when the hands caught it.
        jolt: V,
        /// How much of the way up and of the way over is done, 0..1 each.
        up: f32,
        over: f32,
        /// Seconds since the hands went up, and since the body arrived.
        t: f32,
        after: f32,
        /// Still climbing. Before that: seconds for which the player is known to fly
        /// towards it with the hands already on their way.
        on: bool,
        soon: f32,
        /// How much the hands belong to the ledge, 0..1, and how fast that changes. A hand
        /// on its way up does not turn back at once.
        w: [f32; 2],
        pace: [f32; 2],
        /// The sound of the effort has been made.
        heard: bool,
    }
}

/// What a hand closes around. The first six are clips in null_climb.nac.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Rung,
    Pipe,
    Chain,
    /// Fingers over an edge, the palm against the wall below it.
    Edge,
    /// Leaning on the open hand.
    Flat,
}

/// One hand on something, in the world.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    /// What is held, or how it changes from one to the other: 0 is the first, 1 the second.
    pub shape: (Shape, Shape, f32),
    /// The place in the middle of the thing, where the hand closes around it.
    pub at: V,
    /// The way from the wrist to the knuckles, and the side of the thumb.
    pub fingers: V,
    pub thumb: V,
    /// How far each finger is open, thumb first.
    pub open: [f32; 5],
    /// Where the elbow points.
    pub elbow: V,
    /// How much of all this counts, 0..1.
    pub w: f32,
}

/// Where a foot stands.
#[derive(Clone, Copy, Debug)]
pub struct Tread {
    /// Under the ball of the foot.
    pub at: V,
    /// The way the toes point, level.
    pub toes: V,
    /// How far the heel is up, in radians.
    pub heel: f32,
    /// Where the knee points.
    pub knee: V,
    pub w: f32,
}

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Up and down again between `a` and `b`.
fn hump(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0., 1.).mul_add(std::f32::consts::PI, 0.).sin()
}
/// Turn `a` towards `b` (both of length 1 and at right angles) by an angle.
fn tip(a: V, b: V, angle: f32) -> V {
    a * angle.cos() + b * angle.sin()
}

impl Limb {
    /// Off to another hold.
    fn go(&mut self, to: f32) {
        *self = Limb { from: self.to, to, t: 0., w: self.w };
    }
    pub fn rests(&self) -> bool {
        self.t >= 1.
    }
    /// Height right now: slow at both ends, as arms move.
    fn height(&self) -> f32 {
        self.from + (self.to - self.from) * soft((self.t - 0.10) / 0.74)
    }
    /// Fingers open one after the other, the little one first, and close from the index
    /// finger on.
    fn open(&self) -> [f32; 5] {
        std::array::from_fn(|k| {
            let late = [1.5, 3., 2., 1., 0.][k];
            let early = [4., 0., 1., 2., 3.][k];
            soft((self.t - 0.018 * late) / 0.13) * (1. - soft((self.t - 0.76 - 0.022 * early) / 0.15))
        })
    }
}

/// How far a rung hangs down in the middle. One in a while is bent.
pub fn sag(id: usize, y: f32) -> f32 {
    let x = ((id as i32 * 131 + (y * 20.) as i32 * 7 + 3) as f32 * 73.273).sin() * 3571.13;
    if x.fract().abs() > 0.86 { 0.022 } else { 0. }
}

impl Route {
    /// The player's left, facing the wall.
    pub fn left(&self) -> V {
        V(-self.out.2, 0., self.out.0)
    }
    /// Where a hand takes hold and where it lets go here, above the soles.
    fn span(&self) -> (f32, f32) {
        if self.make == Make::Ladder { HAND } else { FIST }
    }
    /// The hold next to a height for one of the four limbs.
    fn hold(&self, limb: usize, y: f32) -> f32 {
        let foot = limb > RIGHT;
        let (first, step) = match self.make {
            Make::Ladder => RUNG,
            Make::Chain => (0.02 + LINK * 0.5, LINK),
            // Right above a peg, where nothing slips. The feet are on the pegs.
            _ if !foot => (PEG.0 + 0.065, PEG.1),
            _ => (PEG.0 + PEG.1 * (limb % 2) as f32, PEG.1 * 2.),
        };
        let y = y - self.foot.1;
        if foot && y < first * 0.6 {
            return self.foot.1; // Still on the floor.
        }
        let room = self.top - if self.make == Make::Ladder { 0.03 } else { 0.17 } - self.foot.1;
        let last = ((room - first) / step).floor().max(0.);
        self.foot.1 + first + step * ((y - first) / step).round().clamp(0., last)
    }
    /// The middle of what a limb holds at some height.
    fn spot(&self, id: usize, limb: usize, y: f32) -> V {
        let s = if limb.is_multiple_of(2) { 1. } else { -1. };
        let aside = match (self.make, limb > RIGHT) {
            (Make::Ladder, _) => ASIDE,
            (Make::Chain, true) => 0.05,
            (_, true) => STEP,
            _ => 0.,
        };
        // The bent ones are lowest in the middle, and straight near the rails.
        let low = if self.make == Make::Ladder { sag(id, y) * 0.63 } else { 0. };
        V(self.foot.0, y - low, self.foot.2) + self.out * OFF + self.left() * (s * aside)
    }
}

impl Game {
    /// Is a hand needed for something better, left and right? The other one holds on.
    pub fn hands_busy(&self) -> [bool; 2] {
        let p = &self.poise;
        // Off again a little before the movement is over, or the hand would drop first.
        [self.aim || self.block || p.shot < 0.40 || p.cast < 0.40, self.block || p.swing < 0.32]
    }
    /// Right after taking hold: both hands fly to the nearest holds above the eyes. On a
    /// ladder they catch the same rung.
    pub fn grab_holds(&mut self, r: &Route) {
        let y = self.b.p.1;
        let c = &mut self.climber;
        let hands = if r.make == Make::Ladder { [1.88, 1.88] } else { [1.48, 1.48 + PEG.1] };
        for (i, reach) in [hands[0], hands[1], 0.12, 0.40].into_iter().enumerate() {
            let mut to = r.hold(i, y + reach);
            if i == RIGHT && r.make != Make::Ladder && (to - c.limbs[LEFT].to).abs() < 0.1 {
                to = r.hold(i, to - 0.3);
            }
            // The right hand has to put the blade away first.
            c.limbs[i] = Limb { from: to, to, t: if i == RIGHT { 0.35 } else { 0.5 }, w: c.limbs[i].w };
        }
        (c.caught, c.rest) = (0., 0.);
    }
    /// One step of all four limbs. `v` is how fast the body moves up. Part of `scale`.
    pub fn hand_over_hand(&mut self, r: &Route, v: f32, dt: f32) {
        let busy = self.hands_busy();
        let y = self.b.p.1;
        let (top, bottom) = r.span();
        // How much lower than on a ladder everything is.
        let less = HAND.0 - top;
        let c = &mut self.climber;
        let pace = 1. / (0.30 - 0.045 * v.abs().min(3.));
        let mut grabbed = false;
        for (i, l) in c.limbs.iter_mut().enumerate() {
            if l.t < 1. {
                // Feet are a little slower than hands.
                l.t = (l.t + dt * pace * if i > RIGHT { 0.92 } else { 1. }).min(1.);
                grabbed |= l.t >= 1. && i <= RIGHT && c.caught > 0.2;
            }
        }
        for i in [LEFT, RIGHT] {
            let l = &mut c.limbs[i];
            if busy[i] {
                l.w = (l.w - dt / 0.12).max(0.);
            } else {
                if l.w <= 0. && c.caught > 0.05 {
                    // Back from something else: the old hold is long out of reach.
                    let to = r.hold(i, y + 1.66 - less + v * 0.15);
                    *l = Limb { from: to, to, t: 0.3, w: 0. };
                }
                l.w = (l.w + dt / 0.13).min(1.);
            }
        }
        for l in &mut c.limbs[2..] {
            l.w = (l.w + dt / 0.16).min(1.);
        }
        // Whoever turns around on the way does not reach on in the old direction.
        for i in [LEFT, RIGHT] {
            let (l, other) = (c.limbs[i], c.limbs[1 - i]);
            let rel = l.to - y;
            if l.t < 0.8 && (v < -0.05 && l.to > l.from && rel > 1.5 - less || v > 0.05 && l.to < l.from && rel < 1.6 - less) {
                let near = |reach: f32| r.hold(i, y + v * 0.2 + reach);
                let to = if v < 0. { near(bottom) } else { near(1.75 - less) };
                if (to - other.to).abs() > 0.1 {
                    c.limbs[i] = Limb { from: l.height(), to, t: l.t.min(0.10), w: l.w };
                }
            }
        }
        // Who goes next: the lower hand on the way up, the upper one on the way down.
        let [a, b] = [c.limbs[LEFT], c.limbs[RIGHT]];
        let up = v > 0.05 || v > -0.05 && c.climbed >= 0.;
        let first = if (a.to <= b.to) == up { LEFT } else { RIGHT };
        // Without the other hand it has to do all the work alone.
        let turns = if busy[first] { [1 - first; 2] } else { [first, 1 - first] };
        let ahead = v / pace;
        for (n, i) in turns.into_iter().enumerate() {
            let (l, other) = (c.limbs[i], c.limbs[1 - i]);
            let rel = l.to - y;
            // Too low on the way up or too high on the way down. The second hand only
            // follows when it is far out, as after a fall.
            let slack = if n == 0 { 0. } else { 0.25 };
            // After a catch or a change of direction both hands are close together. Then
            // the first one reaches out early, and the two get out of step.
            let gap = (l.to - other.to).abs();
            let early = |near: f32| if n == 0 && gap < near { 0.34 } else { 0. };
            let mut due = v > 0.05 && rel < bottom + early(0.35) - slack || v < -0.05 && rel > top - early(0.5) + slack;
            // Nobody hangs around with one hand at the hip. After a moment it comes up to
            // the other one.
            let pole = r.make != Make::Ladder;
            let lazy = c.rest > 0.35 && l.to < other.to && rel < if pole { 1.22 } else { 1.36 };
            // And nobody rests with an arm stretched up: on a pipe it would hang right in
            // front of the eyes. Between the two limits there is room for two steps, or the
            // hands would take turns forever.
            let tired = pole && c.rest > 0.25 && l.to > other.to && rel > 1.88;
            due |= lazy || tired;
            let up = lazy || up && !tired;
            let lost = !(bottom - 0.30..top + 0.30).contains(&rel);
            let steady = other.t > 0.90 || busy[1 - i] || lost;
            if !(due || lost) || !l.rests() || !steady || busy[i] {
                continue;
            }
            let goal = y + ahead + if lazy || tired { if pole { 1.55 } else { 1.60 } } else if v < -0.05 { bottom } else { top };
            let mut to = r.hold(i, goal);
            // Both hands take steps of the same length, or the climb would limp. The
            // faster it goes, the farther they reach.
            let stagger = if v.abs() > 1. { 0.6 } else { 0.3 } * if up { 1. } else { -1. };
            let even = r.hold(i, other.to + stagger);
            if (even - goal).abs() < 0.38 && !lazy && !tired && !busy[1 - i] {
                to = even;
            }
            // Two hands do not fit on the same place of a pipe.
            if (to - other.to).abs() < 0.1 && !busy[1 - i] {
                let past = if up { 0.3 } else { -0.3 };
                to = r.hold(i, to + past);
                if (to - other.to).abs() < 0.1 {
                    to = r.hold(i, to - past);
                }
            }
            if (to - l.to).abs() < 0.05 || (to > l.to) != up && !lost {
                continue;
            }
            c.limbs[i].go(to);
            if tired {
                break;
            }
            // The foot on the other side goes along.
            let k = 3 - i;
            let goal = y + ahead * 1.1 + if up { FOOT.0 } else { FOOT.1 };
            let step = r.hold(k, goal);
            if (step - c.limbs[k].to).abs() > 0.05 {
                c.limbs[k].go(step);
            }
            break;
        }
        // Feet left behind, by a slide down or a Glitch.
        for k in 2..4 {
            let rel = c.limbs[k].to - y;
            if c.limbs[k].rests() && !(-0.30..0.95).contains(&rel) {
                let to = r.hold(k, y + 0.3);
                if to != c.limbs[k].to {
                    c.limbs[k].go(to);
                }
            }
        }
        // The body leans over to the arm that carries it.
        let [a, b] = [c.limbs[LEFT], c.limbs[RIGHT]];
        let carries = if !a.rests() { -1. } else if !b.rests() { 1. } else { 0. };
        c.sway += (carries - c.sway) * (dt * if carries == 0. { 5. } else { 10. }).min(1.);
        let still = v.abs() < 0.1 && a.rests() && b.rests();
        c.rest = if still { c.rest + dt } else { (c.rest - dt * 4.).clamp(0., 1.) };
        if grabbed {
            self.sounds.push(Cue::Rung);
        }
    }
    /// How hard the arms pull right now, 0..1: most right after a grab, least while a
    /// hand is in the air.
    pub fn pull(&self) -> f32 {
        let [a, b, ..] = self.climber.limbs;
        let t = a.t.min(b.t);
        if t >= 1. { 1. } else { 1. - hump(t, 0.05, 1.) }
    }
    /// Everything that happens to the hands whether or not the player hangs on something.
    /// Part of `walk`, after the movement.
    pub fn mind_the_hands(&mut self, dt: f32) {
        let hangs = self.climber.on.is_some();
        let rides = self.climber.line.is_some();
        let c = &mut self.climber;
        c.caught = (c.caught + dt).min(99.);
        if !hangs {
            for (i, l) in c.limbs.iter_mut().enumerate() {
                let stays = rides && i <= RIGHT;
                l.w = if stays { (l.w + dt / 0.10).min(1.) } else { (l.w - dt / 0.17).max(0.) };
            }
            c.sway -= c.sway * (dt * 6.).min(1.);
            c.rest = 0.;
        }
        if rides {
            let busy = self.hands_busy();
            for i in [LEFT, RIGHT] {
                let l = &mut self.climber.limbs[i];
                l.t = 1.;
                if busy[i] {
                    l.w = (l.w - dt / 0.10 - dt / 0.12).max(0.);
                }
            }
        }
        let busy = self.hands_busy();
        // The right hand cannot hold a blade and a rung.
        let l = &mut self.ledge;
        let needed = !busy[RIGHT] && (hangs || rides || l.on && !l.done(RIGHT));
        let s = &mut self.climber.stow;
        // Whoever strikes from a ladder needs it at once.
        // After a ledge it is back quickly too, so that the picture is not empty of arms
        // between the hand that pushed off and the one that holds the blade.
        *s = if needed { (*s + dt / 0.24).min(1.) } else { (*s - dt / if busy[RIGHT] { 0.09 } else if l.tall > 0. { 0.16 } else { 0.34 }).max(0.) };
        if l.tall <= 0. {
            return;
        }
        l.t += dt;
        if self.mantle.is_some() {
            let left = l.edge.1 - self.b.p.1;
            l.up = (1. - left / l.tall).clamp(l.up, 1.);
            let gone = (self.b.p - l.edge).dot(l.ahead) + NEAR;
            l.over = if l.up > 0.995 { (gone / l.far.max(0.1)).clamp(l.over, 1.) } else { 0. };
            // The groan comes with the effort, when the arms have to lift the whole weight.
            if !l.heard && l.tall > 0.60 && l.t > 0.06 {
                l.heard = true;
                self.sounds.push(Cue::Haul);
            }
        } else if l.soon > 0. {
            l.soon -= dt;
            l.t = 0.;
        } else {
            l.on = false;
            l.after += dt;
        }
        // The hands: up at once, and off again one after the other.
        for i in [LEFT, RIGHT] {
            let off = l.done(i) || busy[i] || !l.on && l.soon <= 0.;
            let to = if off { -1. / 0.17 } else { 1. / if l.soon > 0. { 0.14 } else { 0.10 } };
            l.pace[i] += (to - l.pace[i]) * (dt * 60.).min(1.);
            let w = l.w[i] + l.pace[i] * dt;
            if !(0. ..=1.).contains(&w) {
                l.pace[i] = 0.;
            }
            l.w[i] = w.clamp(0., 1.);
        }
        if l.after > 0.6 {
            *l = Ledge::default();
        }
    }
    /// Remember the ledge that ends at `goal`, for hands and eyes. `f` is the way there.
    pub fn grab_ledge(&mut self, goal: V, f: V, w: &[Block]) {
        self.find_ledge(self.b.p, goal, f, w);
    }
    /// The player flies towards a ledge with the keys for climbing held: the hands go up
    /// before they are needed, and running into it becomes one movement. Looks a quarter
    /// of a second ahead.
    pub fn reach_ahead(&mut self, f: V, w: &[Block]) {
        if !self.beat.is_multiple_of(3) {
            return;
        }
        let local = near(w, self.b.p, HUMAN, 3.);
        let mut b = self.b;
        for _ in 0..8 {
            if let Some((goal, _)) = mantle_goal(b.p, f, &local).filter(|(goal, _)| too_high(goal.1 - b.p.1, b.v.1)) {
                self.find_ledge(b.p, goal, f, &local);
                self.ledge.soon = 0.06;
                return;
            }
            step(&mut b, HUMAN, &local, 1. / 30.);
            if b.ground {
                return;
            }
        }
    }
    /// Is an edge this far above the soles out of reach for the jump alone?
    pub fn needs_hands(&self, rise: f32) -> bool {
        too_high(rise, self.b.v.1)
    }
    fn find_ledge(&mut self, from: V, goal: V, f: V, w: &[Block]) {
        let (edge, ahead, span, deep) = brink(from, f, goal.1, w);
        // Hands that are already up stay there.
        let near = (self.ledge.edge - edge).len() < 0.25;
        let (before, pace) = if self.ledge.soon > 0. || near { (self.ledge.w, self.ledge.pace) } else { ([0.; 2], [0.; 2]) };
        self.ledge = Ledge {
            w: before,
            pace,
            edge,
            ahead,
            span,
            deep,
            tall: (goal.1 - from.1).max(0.05),
            far: (goal - from).flat().len(),
            jolt: self.b.v * (5. / self.b.v.len().max(5.)),
            on: true,
            ..Ledge::default()
        };
    }
    /// How fast the body moves on a ledge, when `d` is the way that is left. It hangs for a
    /// moment, comes up fast, and slows down where the weight goes over the edge. All in
    /// all this takes as long as an even 5 m/s up and 4 m/s across, give or take a tenth.
    pub fn pull_up(&self, d: V, dt: f32) -> V {
        let l = &self.ledge;
        let part = |left: f32, all: f32| (1. - left / all.max(0.05)).clamp(0., 1.);
        let bow = |t: f32| (t * std::f32::consts::PI).sin();
        // One millimetre higher than needed, or the feet would run into the edge.
        if d.1 > -0.0005 {
            return Y * ((d.1 + 0.001) / dt).min(2.3 + 4.9 * bow(part(d.1, l.tall).powf(1.5)));
        }
        let left = d.flat().len();
        d.flat().unit() * (left / dt).min(2.6 + 2.4 * bow(part(left, l.far)))
    }
    /// How low the player is while climbing over an edge, 0..1 like a crouch. The body
    /// comes up fast, but the eyes stay a hand's breadth above the edge, near the hands,
    /// until the knees are on it. They rise at the end.
    pub fn kneeling(&self) -> f32 {
        let l = &self.ledge;
        if !l.on {
            return 0.;
        }
        let rel = l.edge.1 - self.b.p.1;
        let near = if l.soon > 0. { 1. - soft(l.gap(self.b.p) / 0.8) } else { 1. };
        near * ((1.62 - 0.28 - rel) / 0.62).clamp(0., 0.95)
    }
    /// How much the arms in front of the camera belong to the world and not to the eyes,
    /// 0..1. render.rs then draws them through the same lens as everything else.
    pub fn on_the_wall(&self) -> f32 {
        let l = &self.climber.limbs;
        let most = l[LEFT].w.max(l[RIGHT].w).max(self.ledge.w[0]).max(self.ledge.w[1]);
        soft(most * 1.4)
    }

    /// What one hand holds on to right now, from the least to the most important. The
    /// first one is a pipe or a rope, the second one a ledge.
    pub fn grips(&self, hand: usize) -> [Option<Grip>; 2] {
        let l = self.climber.limbs[hand];
        let pipe = (l.w > 0.).then(|| self.grip_of_route(hand, l)).flatten();
        let ledge = (self.ledge.w[hand] > 0.).then(|| self.grip_of_ledge(hand));
        [pipe, ledge]
    }
    fn grip_of_route(&self, hand: usize, l: Limb) -> Option<Grip> {
        let s = if hand == LEFT { 1. } else { -1. };
        if let Some((id, along)) = self.climber.line {
            // Fists on the rope above, one in front of the other, just where the eyes
            // can still see them.
            let (a, b) = lines::LINES[id];
            let way = (b - a).unit();
            let side = V(way.2, 0., -way.0).unit() * s;
            let at = a + way * (along + if hand == LEFT { 0.42 } else { 0.27 });
            return Some(Grip {
                shape: (Shape::Rung, Shape::Rung, 0.),
                at,
                fingers: (Y + side * -0.25 - way * 0.1).unit(),
                thumb: way * -1.,
                open: [0.; 5],
                elbow: side - Y * 0.5,
                w: soft(l.w),
            });
        }
        let id = self.climber.last;
        let r = ROUTES.get(id)?;
        let (into, left) = (r.out * -1., r.left());
        let side = left * s;
        let y = l.height();
        // On the way: off the wall, outwards around the other arm, and down onto the
        // next hold from above.
        let far = ((l.to - l.from).abs() / 0.9).min(1.);
        let travel = hump(l.t, 0.04, 0.96) * far;
        let at = r.spot(id, hand, y) + r.out * (0.085 * travel) + side * (0.075 * travel) + Y * (0.035 * hump(l.t, 0.45, 1.) * far);
        // How high it is, seen from the shoulder: the forearm comes from there.
        let high = at.1 - (self.b.p.1 + 1.40);
        let (shape, fingers, thumb) = if r.make == Make::Ladder {
            // Up beside the head the knuckles point up. Down at the hips the hand lies
            // on the rung from above.
            let a = 0.35 + 1.15 * soft((high + 0.22) / 0.62);
            (Shape::Rung, tip(into, Y, a), (side * -1. + Y * 0.05).unit())
        } else {
            // Around the pipe from the front and outside, thumb up.
            let round = if r.make == Make::Chain { 0.30 } else { 0.42 };
            let level = tip(into, side, round);
            let a = (0.12 + 0.9 * high).clamp(-0.25, 0.50);
            let shape = if r.make == Make::Chain { Shape::Chain } else { Shape::Pipe };
            (shape, tip(level, Y, a), tip(Y, level * -1., a))
        };
        // The wrist comes first, the fingers follow.
        let drag = 0.35 * hump(l.t, 0.05, 0.7) * far;
        let palm = into * fingers.dot(Y) - Y * fingers.dot(into);
        Some(Grip {
            shape: (shape, shape, 0.),
            at,
            fingers: tip(fingers, palm.unit(), drag),
            thumb,
            open: l.open(),
            // Close to the ribs on a pipe, or it would cover half the view.
            elbow: side * if r.make == Make::Ladder { 0.75 } else { 0.30 } - Y - into * 0.35,
            w: soft(l.w),
        })
    }
    fn grip_of_ledge(&self, hand: usize) -> Grip {
        let l = &self.ledge;
        let s = if hand == LEFT { 1. } else { -1. };
        let left = V(l.ahead.2, 0., -l.ahead.0);
        let side = left * s;
        // Shoulder width, but not past the corner of a crate.
        let room = (l.span[hand] - 0.055).max(-0.05);
        let rel = l.edge.1 - self.b.p.1;
        // Hanging below the edge, then leaning on it.
        let press = if l.high() { 1. - soft((rel - 1.12) / 0.42) } else { 1. };
        // The left forearm goes over first and lies across the surface, while the right
        // arm presses down on the edge.
        let over = if hand == LEFT && l.high() { press } else { 0. };
        let aside = room.min(if l.high() { 0.21 - 0.09 * over } else { 0.17 });
        // Still in the air the hands come from above, where the eyes can see them.
        let gap = if l.soon > 0. { l.gap(self.b.p) } else { 0. };
        let raised = Y * (0.42 * soft(gap / 0.55)) + left * (s * -0.04 * soft(gap / 0.4));
        // As soon as the chest is up there, the left hand lets go once more and lands an
        // arm's length farther in, to pull the body over. There the eyes can see it work.
        let crawl = if hand == LEFT && l.high() { l.crawl() } else { 0. };
        // Thin things like railings are held at the edge.
        let far = if l.high() { 0.07 + 0.13 * over + 0.26 * soft(crawl) } else { 0.27 };
        let inside = far.min(l.deep * 0.4);
        let hop = Y * (0.07 * hump(crawl, 0., 1.) * (inside / far));
        // The body then goes over the hands, and they would end up under the chest where
        // no eye can follow. So they push off and stay ahead of it, a little above the
        // surface, until they let go.
        let push = soft((l.over - 0.12) / 0.5);
        let lead = (self.b.p - l.edge).dot(l.ahead) + 0.46;
        let ahead = (inside * press).max(lead * push);
        let at = l.edge + side * aside + l.ahead * ahead + raised + hop + Y * (0.20 * push);
        let hang = tip(l.ahead, Y, 1.40);
        let lean = tip(l.ahead, side * -1., 0.25 + 0.80 * over);
        let fingers = (hang * (1. - press) + lean * press).unit();
        let thumb = side * -1.;
        let thumb = (thumb - fingers * fingers.dot(thumb)).unit();
        let slap = l.t / 0.10;
        let open = std::array::from_fn(|k| (1. - soft(slap - 0.7 - 0.12 * k as f32)) * (1. - press));
        Grip {
            shape: (Shape::Edge, Shape::Flat, press),
            at,
            fingers,
            thumb,
            open,
            elbow: side * (0.8 + 0.4 * over) - Y * (1. - 1.3 * press + 0.6 * over) - l.ahead * (0.3 + 0.5 * press - 0.4 * over),
            w: soft(l.w[hand]),
        }
    }
    /// Where a foot stands while climbing. 0 is the left one.
    pub fn tread(&self, foot: usize) -> Option<Tread> {
        let s = if foot == 0 { 1. } else { -1. };
        if self.ledge.on && self.ledge.soon <= 0. {
            return self.tread_of_ledge(s);
        }
        let l = self.climber.limbs[2 + foot];
        if l.w <= 0. || self.climber.line.is_some() {
            return None;
        }
        let id = self.climber.last;
        let r = ROUTES.get(id)?;
        let far = ((l.to - l.from).abs() / 0.8).min(1.);
        let travel = hump(l.t, 0.04, 0.96) * far;
        let y = l.height();
        let half = if r.make == Make::Ladder { 0.0155 } else { 0.0125 };
        let at = r.spot(id, 2 + foot, y) + Y * (half + 0.03 * travel) + r.out * (0.13 * travel);
        // The lower the foot, the more it stands on its toes.
        let low = at.1 - self.b.p.1;
        let heel = 0.10 + 0.75 * (1. - soft((low + 0.10) / 0.40)) + 0.5 * travel;
        let into = r.out * -1.;
        Some(Tread { at, toes: (into + r.left() * (0.22 * s)).unit(), heel, knee: into * 0.7 + r.left() * s, w: soft(l.w) })
    }
    fn tread_of_ledge(&self, s: f32) -> Option<Tread> {
        let l = &self.ledge;
        let left = V(l.ahead.2, 0., -l.ahead.0);
        let rel = l.edge.1 - self.b.p.1;
        let w = soft(l.t / 0.12);
        // First the soles push against the wall. Then the right knee comes up beside the
        // hands and the foot steps onto the edge.
        let knee = l.ahead * 0.8 + left * (0.7 * s);
        let step = if s < 0. { soft((0.92 - rel) / 0.34) } else { soft((l.over - 0.30) / 0.45) };
        let push = l.edge + left * (s * 0.12) - l.ahead * 0.05 - Y * (rel - if s < 0. { 0.34 } else { 0.10 });
        let top = l.edge + left * (s * 0.11) + l.ahead * if s < 0. { 0.16 } else { l.far - NEAR };
        // Over the edge, not through it.
        let lift = Y * (0.16 * hump(step, 0., 1.)) - l.ahead * (0.10 * hump(step, 0., 0.6));
        Some(Tread { at: push.mix(top, step) + lift, toes: (l.ahead + left * (0.15 * s)).unit(), heel: 0.9 * (1. - step), knee, w })
    }
}

/// How far the edge usually is from the middle of the body, when it is touched.
const NEAR: f32 = 0.33;

impl Ledge {
    /// So high that it takes both hands. Lower ones are vaulted with one.
    pub fn high(&self) -> bool {
        self.tall > 0.60
    }
    /// How far the left hand has come on its second reach, 0..1. It starts while the body
    /// still rises and lands when that is up.
    fn crawl(&self) -> f32 {
        ((self.up - 0.62) / 0.36).clamp(0., 1.)
    }
    /// Metres to go until the body touches it.
    fn gap(&self, p: V) -> f32 {
        ((self.edge - p).dot(self.ahead) - NEAR).max(0.)
    }
    /// The right hand held on to this ledge and has pushed off: from here on it may take
    /// the blade out again (poise.rs).
    pub fn let_go(&self) -> bool {
        self.tall > 0. && self.high() && self.done(RIGHT)
    }
    /// Has this hand nothing left to do?
    fn done(&self, hand: usize) -> bool {
        if hand == RIGHT && !self.high() {
            return true;
        }
        // Both press down until the body is nearly over: letting go earlier left a moment
        // with no arms in the picture at all. The left one lies farther in and goes last.
        self.over > if hand == LEFT { 0.90 } else { 0.72 }
    }
}

/// Moving upwards at `v`, will the feet stay below an edge that is `rise` metres higher?
/// Slow or falling players always take their hands.
fn too_high(rise: f32, v: f32) -> bool {
    v <= 3.5 || rise > v * v / 44. + 0.12
}

/// Find the edge of whatever is climbed at the height `top`, seen from `p` in the
/// direction `f`: a point on it, the way in, how far it goes on to the left and right,
/// and how deep the surface is.
fn brink(p: V, f: V, top: f32, w: &[Block]) -> (V, V, [f32; 2], f32) {
    let mut best: Option<(f32, (V, V, [f32; 2], f32))> = None;
    for b in w {
        if (b.top() - top).abs() > 0.07 {
            continue;
        }
        let d = b.p - p;
        for n in [X, X * -1., Z, Z * -1.] {
            // The side that faces the player, and the way along it.
            let along = V(n.2, 0., -n.0);
            let gap = d.dot(n) - b.h.dot(n.abs());
            let (at, half) = (d.dot(along), b.h.dot(along.abs()));
            if n.dot(f) < 0.5 || !(-0.25..0.9).contains(&gap) || at.abs() > half + 0.31 {
                continue;
            }
            let miss = gap.abs() + (at.abs() - half).max(0.);
            if best.is_none_or(|(least, _)| miss < least) {
                let edge = V(p.0, b.top(), p.2) + n * gap;
                best = Some((miss, (edge, n, [half + at, half - at], 2. * b.h.dot(n.abs()))));
            }
        }
    }
    best.map_or((V(p.0, top, p.2) + f * 0.36, f, [0.5; 2], 0.5), |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::arena;
    const DT: f32 = 1. / 120.;
    const W: usize = 26;
    const S: usize = 22;
    const SPACE: usize = 44;

    fn tick(g: &mut Game, keys: &[usize]) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        g.tick(DT, &down);
    }

    #[test]
    fn hands_stay_on_real_holds_and_never_both_let_go() {
        for id in [0, 1, 3, 8] {
            let r = &ROUTES[id];
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.cams.clear();
            g.b = body(r.hang(r.foot.1 + 0.02) + r.out * 0.25);
            (g.yaw, g.pitch) = ((-r.out.0).atan2(r.out.2), 0.2);
            let mut grabs = [0; 2];
            for i in 0..720 {
                let before = g.climber;
                // Up, down, and hanging still.
                tick(&mut g, match i { 0..360 => &[W], 360..600 => &[S], _ => &[] });
                let c = g.climber;
                if c.on.is_none() || c.caught < 0.4 {
                    continue;
                }
                // At 0.9 the first fingers are closed.
                assert!(c.limbs[..2].iter().any(|l| l.t >= 0.9 && l.open()[1] < 0.1 && l.w >= 1.), "{id}: {:?}", c.limbs);
                for hand in [LEFT, RIGHT] {
                    let (l, was) = (c.limbs[hand], before.limbs[hand]);
                    grabs[hand] += (l.rests() && !was.rests()) as usize;
                    if !l.rests() {
                        continue;
                    }
                    assert!((r.hold(hand, l.to) - l.to).abs() < 0.001, "{id}: nothing to hold at {}", l.to);
                    let rel = l.to - g.b.p.1;
                    assert!((0.5..2.35).contains(&rel), "{id}: hand {hand} is {rel} m above the soles");
                    assert!(!was.rests() || was.to == l.to);
                }
            }
            // Both do their share.
            assert!(grabs[0] > 4 && grabs[0].abs_diff(grabs[1]) < 3, "{id}: {grabs:?}");
            assert!(g.climber.stow >= 1.);
        }
    }

    #[test]
    fn hands_come_to_rest() {
        for id in [0, 1, 3, 8] {
            for part in 0..12 {
                let r = &ROUTES[id];
                let mut g = Game::new();
                g.menu = false;
                g.guards.truncate(1);
                g.b = body(r.hang(r.foot.1 + 2. + 0.037 * part as f32) + r.out * 0.1);
                (g.yaw, g.pitch) = ((-r.out.0).atan2(r.out.2), 0.2);
                for i in 0..60 + part * 7 {
                    tick(&mut g, &[if part % 3 == 0 && i > 50 { S } else { W }]);
                }
                (0..300).for_each(|_| tick(&mut g, &[]));
                let before = g.climber.limbs;
                assert!(g.climber.on.is_some() && before.iter().all(|l| l.rests()), "{id} {part}: {before:?}");
                (0..120).for_each(|_| tick(&mut g, &[]));
                assert!(before == g.climber.limbs, "{id} {part}: {before:?} {:?}", g.climber.limbs);
            }
        }
    }

    #[test]
    fn ledges_are_gripped_at_their_edge_and_take_as_long_as_ever() {
        // Flying against a wall this high, with the soles here.
        for (top, soles) in [(0.9, 0.4), (1.3, 0.5), (1.7, 0.1), (2.2, 0.5), (2.8, 1.)] {
            let mut g = arena();
            g.guards.truncate(1);
            g.b = body(V(0., soles, 24.5));
            (g.yaw, g.pitch) = (0., 0.);
            g.w.push(Block::new(V(0., top * 0.5, 20.), V(4., top * 0.5, 4.)));
            let (mut start, mut time, mut held, mut groans) = (None, 0., 0., 0);
            for _ in 0..240 {
                tick(&mut g, if start.is_none() { &[W, SPACE] } else { &[] });
                groans += g.sounds.iter().filter(|c| matches!(c, Cue::Haul)).count();
                g.sounds.clear();
                let Some((goal, _)) = g.mantle else { continue };
                let from = *start.get_or_insert(g.b.p);
                time += DT;
                // The old speeds: 5 m/s up, then 4 m/s across.
                held = (goal.1 - from.1) / 5. + (goal - from).flat().len() / 4.;
                // Once the body goes over them they have pushed off (the test below).
                for grip in [LEFT, RIGHT].into_iter().filter_map(|hand| g.grips(hand)[1]).filter(|_| g.ledge.over < 0.12) {
                    let in_there = 24. - grip.at.2;
                    assert!((-0.02..0.08).contains(&(grip.at.1 - top)) && (-0.01..0.48).contains(&in_there), "{top}: {:?}", grip.at);
                }
            }
            assert!((g.b.p.1 - top).abs() < 0.01 && start.is_some(), "{top}: {:?}", g.b.p);
            assert!(time < held * 1.15 + 2. * DT, "{top}: {time} s instead of {held} s");
            assert_eq!(groans, (top - soles > 0.62) as usize, "{top}");
            assert!(g.ledge.tall == 0. && g.climber.stow == 0.);
        }
    }

    #[test]
    fn the_hands_stay_ahead_of_the_body_until_it_is_over_the_ledge() {
        for (top, soles) in [(1.7, 0.1), (2.2, 0.5), (2.8, 1.)] {
            let mut g = arena();
            g.guards.truncate(1);
            g.b = body(V(0., soles, 24.5));
            (g.yaw, g.pitch) = (0., 0.);
            g.w.push(Block::new(V(0., top * 0.5, 20.), V(4., top * 0.5, 4.)));
            let mut seen = 0;
            for _ in 0..240 {
                tick(&mut g, if seen == 0 { &[W, SPACE] } else { &[] });
                if g.mantle.is_none() {
                    continue;
                }
                seen += 1;
                // Not one moment of the climb without a hand that holds, and none with a
                // hand under the chest or behind the back, where the eyes cannot follow.
                let held: Vec<Grip> = [LEFT, RIGHT].into_iter().filter_map(|hand| g.grips(hand)[1]).filter(|grip| grip.w > 0.5).collect();
                assert!(seen < 12 || !held.is_empty(), "{top}: no hand on it after {seen} steps");
                for grip in held {
                    let ahead = g.b.p.2 - grip.at.2;
                    assert!(ahead > 0.2 && grip.at.1 - top < 0.21, "{top}: {:?} with the body at {:?}", grip.at, g.b.p);
                }
            }
            assert!(seen > 20, "{top}: never climbed");
        }
    }

    #[test]
    fn a_hand_that_shoots_lets_go_and_comes_back() {
        let r = &ROUTES[1];
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.b = body(r.hang(r.foot.1 + 3.) + r.out * 0.1);
        (g.yaw, g.pitch) = ((-r.out.0).atan2(r.out.2), 0.);
        for _ in 0..90 {
            tick(&mut g, &[W]);
        }
        g.attack(false);
        (0..30).for_each(|_| tick(&mut g, &[]));
        let c = g.climber;
        assert!(c.on.is_some() && c.limbs[LEFT].w == 0. && c.limbs[RIGHT].w == 1., "{:?}", c.limbs);
        (0..120).for_each(|_| tick(&mut g, &[]));
        assert!(g.climber.limbs[LEFT].w == 1.);
    }
    /// At hundreds of random edges of the real level: every climb ends, and the eyes never
    /// look out of the inside of a wall.
    #[test]
    fn climbing_anywhere_ends_and_keeps_the_eyes_outside() {
        let mut seed = 12345u32;
        let mut dice = |sides: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize % sides
        };
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        let mut climbs = 0;
        for _ in 0..900 {
            // Next to one side of a solid, somewhat below its top.
            let b = g.w[dice(g.w.len())];
            let side = [X, X * -1., Z, Z * -1.][dice(4)];
            let rise = 0.3 + dice(200) as f32 * 0.01;
            let p = V(b.p.0, b.top() - rise, b.p.2) + side * (b.h.dot(side.abs()) + 0.45);
            if b.top() > 60. || g.w.iter().any(|o| o.overlaps(bounds(p, HUMAN))) {
                continue;
            }
            (g.b, g.mantle, g.hp) = (body(p), None, 100.);
            (g.yaw, g.pitch) = ((-side.0).atan2(side.2), 0.);
            let mut held = 0;
            for i in 0..150 {
                tick(&mut g, if i < 60 { &[W, SPACE] } else { &[W] });
                held = if g.mantle.is_some() { held + 1 } else { 0 };
                climbs += (held == 1) as usize;
                assert!(held < 110, "stuck at {:?}", g.b.p);
                if g.ledge.tall > 0. {
                    let head = bounds(g.sight().0, V(0.05, 0.05, 0.05));
                    assert!(!g.w.iter().any(|o| o.overlaps(head)), "eyes in a wall at {:?}: {:?}", head.p, g.ledge);
                }
            }
        }
        assert!(climbs > 40, "{climbs}");
    }
}

//! What a drop assassination looks like: a short, violent scene played on top of the
//! rules.
//!
//! pounce.rs decides who dies, what is heard and what is said, all at the moment of
//! impact. From then on this file is the director, for less than a second:
//!
//! 1. The blow. For a twentieth of a second the world stands nearly still, while the
//!    blade goes in up to the fist ([`Game::stretch`]). Then it runs on at full speed.
//! 2. The weight. Two bodies crash to the floor. The victim is limp by now (ragdoll.rs),
//!    and [`Game::press`] pushes the shoulders down the path of [`Finish::neck_at`].
//!    Arms, legs and head follow by themselves, as they would.
//! 3. The blade is torn out, and the eyes come up again. From [`CANCEL`] on, walking or
//!    striking ends the scene at once.
//!
//! The hands are not placed here. clinch.rs reaches for the victim's real collar
//! when the picture is drawn, and uses [`Game::clasp`] and the times below. How the
//! blow throws the player's head about is in headwork.rs, the blood is in stains.rs.
//!
//! From high up, bare hands do not strike but roll over with the victim. That scene is in
//! tackle.rs and only borrows the clocks, the fall and the end from here.
//!
//! The scene never decides anything.
use super::*;
use crate::ragdoll::{Joints, ANKLE, ELBOW, HAND, HEAD, HIP, KNEE, SHOULDER, TOE, WAIST};

data! {
    /// Which scene is played.
    enum Blow {
        /// The blade goes in beside the neck.
        Blade,
        /// A fist beside the neck, and the weight on top. They wake up some time later.
        Choke,
        /// Heavy armour: the blade slips off and the player jumps clear.
        Glance,
        /// From high up with bare hands: both roll over each other (tackle.rs).
        Tackle,
    }
}
impl Blow {
    /// Without the blade.
    pub fn bare(self) -> bool {
        matches!(self, Blow::Choke | Blow::Tackle)
    }
}
data! {
    #[derive(Copy)]
    struct Finish {
        victim: usize,
        /// Somebody standing next to them, who gets a spike from the launcher.
        second: Option<usize>,
        blow: Blow,
        /// Seconds since the impact. They stand nearly still with the world at first.
        t: f32,
        /// The same by a clock that never stops: head, blade and drops of blood move on
        /// in that first moment.
        since: f32,
        /// How long the last step was, by that clock and for the scene. Whoever the player
        /// lies on moves in the player's time, even if the rest of the world is slowed down.
        real: f32,
        lapse: f32,
        /// How hard the landing on them was, 0..1.
        hard: f32,
        /// They looked at the player, so they fall on their back.
        front: bool,
        /// Horizontal direction the victim falls, which is where the player looks.
        ahead: V,
        /// The victim's feet at the impact, and their neck right now.
        spot: V,
        neck: V,
        /// The way of the neck to the floor: how high it begins and ends above the feet,
        /// how far ahead it gets, in how many seconds, which part of the way the speed at
        /// the beginning would do alone, and how far both slide on after that.
        high: f32,
        low: f32,
        far: f32,
        fall: f32,
        start: f32,
        slide: f32,
        /// Where the eyes and the view were at the impact.
        eye0: V,
        yaw0: f32,
        pitch0: f32,
        /// How fast eyes and view were moving, so that the scene goes on from there: m/s,
        /// and radians per second (yaw, pitch).
        rush: V,
        turning: V,
        /// Where the scene looked in the step before, how fast that was turning, and how
        /// far the view still has to come up when the player has it back.
        gaze: V,
        coast: V,
        lift: f32,
        /// How high above the victim's feet the boots met them, and how far hands and
        /// blade were raised already.
        perch: f32,
        ready: f32,
        /// Where the eyes are now, and how much that counts (1 all, 0 not at all).
        eye: V,
        weight: f32,
        /// The player has control again and the scene is fading out.
        over: bool,
        /// Only for a roll.
        tumble: tackle::Tumble,
    }
}

/// How long the world stands still at the impact, and how fast it still goes meanwhile.
/// Both by the clock that never stops.
pub const STOP: f32 = 0.05;
const STILL: f32 = 0.05;
/// By the same clock: when the blade is in up to the fist.
pub const IN: f32 = 0.040;
/// Seconds after the impact when the blade starts to come out.
pub const OUT: f32 = 0.40;
/// From here on moving or striking ends the scene.
const CANCEL: f32 = 0.46;
/// Seconds the last part takes, when the player's own eyes take over again.
const FADE: f32 = 0.28;
/// When the spike for a second victim is fired.
pub const SPIKE: f32 = 0.24;
/// When a little more blood comes out around the blade. The first ones are parts of the
/// way down, the others seconds.
const DOWN: [f32; 3] = [0.25, 0.50, 0.75];
const BEATS: [f32; 2] = [0.24, 0.33];
/// Height the boots have above the feet of somebody they land on.
pub const PERCH: f32 = 1.2;
/// How far apart two victims may stand.
const PAIR: f32 = 1.4;
/// The view on the way down to somebody: the fastest it turns (rad/s, 400 degrees), how
/// eagerly it closes what is left (1/s), and how quickly it gets going (rad/s²).
const SWING: (f32, f32, f32) = (7., 12., 65.);
/// Height of the neck of somebody who stands, and of somebody who lies there. And how far
/// ahead of where the feet were it comes to lie.
const NECK: (f32, f32, f32) = (1.434, 0.14, 0.72);
/// How fast two bodies are after one has fallen on the other, compared with the one
/// before, and the pull on them from then on, in m/s².
const SHARE: f32 = 0.5;
const DRAG: f32 = 26.;
/// The eyes have caught up with the neck after this part of the fall. The arms are only so
/// long.
const CATCH: f32 = 0.85;
/// Shortest and longest time they need to the floor.
const FALLING: (f32, f32) = (0.16, 0.27);

/// How dark the lights on somebody's armour are `t` seconds after the blow from above: 1 is
/// off, 0 as always, below that they are brighter. The blade makes them flare, the floor
/// makes them stutter, then there is nobody left to wear them. `calm` is LIGHTNING / SOFT:
/// they only fade.
pub fn last_light(t: f32, calm: bool) -> f32 {
    const OFF: f32 = 0.96;
    /// Until when, and how dark.
    const LIFE: [(f32, f32); 8] =
        [(0.04, -0.8), (0.08, 0.5), (0.17, 0.), (0.20, 0.75), (0.26, 0.1), (0.30, -0.5), (0.34, 0.9), (0.40, 0.4)];
    if calm {
        return OFF * (t / 0.45).clamp(0., 1.);
    }
    LIFE.iter().find(|l| t < l.0).map_or(OFF, |l| l.1)
}

/// A number that looks random, 0..1.
fn rand(i: u32) -> f32 {
    ((i % 9973) as f32 * 73.273).sin().mul_add(3571.13, 0.).fract().abs()
}
fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Finish {
    /// Seconds after the impact when both reach the floor.
    pub fn down(&self) -> f32 {
        self.fall
    }
    /// When the scene ends by itself.
    fn end(&self) -> f32 {
        match self.blow {
            Blow::Blade => 0.80,
            Blow::Choke => 0.76,
            Blow::Glance => 0.30,
            Blow::Tackle => tackle::END,
        }
    }
    /// How much of the way to the floor lies behind them, 0..1.
    pub fn sunk(&self, t: f32) -> f32 {
        let s = (t / self.fall).clamp(0., 1.);
        self.start * s + (1. - self.start) * s * s
    }
    /// The neck `t` seconds after the impact: straight down at first, then more and more
    /// ahead, and from high up a little further along the floor.
    pub fn neck_at(&self, t: f32) -> V {
        let p = self.sunk(t);
        let on = self.slide * (1. - (-(t - self.fall).max(0.) / 0.09).exp());
        self.spot + Y * (self.high + (self.low - self.high) * p) + self.ahead * (self.far * p * p.sqrt() + on)
    }
    /// The same for the eyes. Knees and arms give way when the floor comes, so the head
    /// does not stop as suddenly as the body under it.
    pub fn neck_calm(&self) -> V {
        (-7..=7).fold(O, |sum, k| sum + self.neck_at(self.t + k as f32 * 0.0085) * (1. / 15.))
    }
    /// The path of something that still has its old speed at first and rests at the end:
    /// how many seconds of that speed to add.
    fn glide(&self) -> f32 {
        let long = self.fall * CATCH;
        let s = (self.t / long).clamp(0., 1.);
        long * s * (1. - s) * (1. - s)
    }
    /// Right of the direction the victim falls.
    pub fn right(&self) -> V {
        V(-self.ahead.2, 0., self.ahead.0)
    }
}

impl Game {
    /// True while the scene has the player's body in its hands.
    pub fn staged(&self) -> bool {
        self.finish.is_some_and(|f| !f.over)
    }
    /// The eyes during the scene, blended with where they would be otherwise.
    pub fn staged_eye(&self, usual: V) -> V {
        self.finish.map_or(usual, |f| usual + (f.eye - usual) * soft(f.weight))
    }
    /// How much the arms belong to the scene, 0..1. They are raised during the fall.
    pub fn clasp(&self) -> f32 {
        // Whoever cuts right before the landing still has both arms down. They are swept
        // along within a few pictures. Without that they would be up there all at once.
        let swept = self.slicing() * soft(self.plunge.cut / 0.10);
        let raised = 1. - (1. - soft(self.poise.dive)) * (1. - swept);
        match self.finish {
            Some(f) => ((f.ready + (1. - f.ready) * soft(f.since / 0.07)) * soft(f.weight) * f.held()).max(if f.over { raised } else { 0. }),
            // Around an ankle on the edge above, until they are past.
            _ => self.haul.map_or(raised, |h| soft(h.2 / 0.08) * (1. - soft((h.2 - 0.22) / 0.2))),
        }
    }
    /// Bare hands during the quiet version.
    pub fn blade_out(&self) -> bool {
        match (self.finish, self.pounce) {
            (Some(f), _) if !f.over => !f.blow.bare(),
            (_, Some(p)) => p.1,
            (Some(f), _) if self.plunge.armed.is_none() => !f.blow.bare(),
            _ => self.plunge.armed != Some(false),
        }
    }
    /// Who the hands reach for.
    pub fn clasped(&self) -> Option<usize> {
        self.finish.map(|f| f.victim).or(self.pounce.map(|p| p.0)).or(self.haul.map(|h| h.0))
    }
    /// How fast everything runs because of the scene. At the impact the world stands nearly
    /// still for a moment and then goes on at full speed, all at once: that is what makes
    /// a blow feel heavy. `dt` is the real length of this step.
    pub fn stretch(&mut self, dt: f32) -> f32 {
        let Some(f) = self.finish.as_mut() else { return 1. };
        f.since += dt;
        f.real = dt;
        if f.over || f.since > STOP { 1. } else { STILL }
    }
    /// While the world stands still: how long this step really is.
    pub fn held_breath(&self) -> Option<f32> {
        self.finish.filter(|f| !f.over && f.since <= STOP).map(|f| f.real)
    }

    /// Turn the view softly towards the neck of whoever the player leaps at.
    pub fn lock_on(&mut self, i: usize, dt: f32) {
        let to = self.guards[i].b.p + Y * 1.42 - self.eye();
        // Somebody falling past at arm's length is quick to lose sight of.
        let Some(h) = self.haul else {
            // From a leap the view arrives where the scene begins: the neck ahead and
            // below, not straight under the chin.
            let to = to + self.dir().flat().unit() * 0.20;
            return self.swing_to(to, dt);
        };
        let k = (dt * (3. + 14. * (0.2 + h.2 * 1.6))).min(1.);
        self.turn_to(to, k, k);
    }
    /// The view on the way down. With somebody behind the player there is half a turn to
    /// make in less than half a second. A head gets going, keeps an even pace and slows
    /// down again; what is left of the turn at the moment of impact is not made up for,
    /// because the two of them fall the way the player faces by then (`drop_way`).
    fn swing_to(&mut self, to: V, dt: f32) {
        let was = self.plunge.turning;
        let lowest = if self.third { -0.74 } else { -1.35 };
        let mut off = V(0., to.unit().1.asin().clamp(lowest, 1.2) - self.pitch, 0.);
        if to.flat().len() > 0.12 {
            // Straight behind either way is as good, and the one begun stays the one.
            off.0 = poise::wrap(to.0.atan2(-to.2) - self.yaw);
            if off.0.abs() > 2.6 && off.0 * was.0 < 0. {
                off.0 = -off.0;
            }
        }
        // Round and down share one pace, or the two together would be too much again.
        let at_most = |v: V, most: f32| if v.len() > most { v.unit() * most } else { v };
        let turning = was + at_most(at_most(off * SWING.1, SWING.0) - was, SWING.2 * dt);
        self.yaw += turning.0 * dt;
        self.pitch += turning.1 * dt;
    }
    /// Turn the view part of the way towards a direction.
    fn turn_to(&mut self, to: V, yaw: f32, pitch: f32) {
        // From behind one wants to see both people, not the tops of their heads.
        let lowest = if self.third { -0.74 } else { -1.35 };
        if to.flat().len() > 0.12 {
            self.yaw += poise::wrap(to.0.atan2(-to.2) - self.yaw) * yaw;
        }
        self.pitch += (to.unit().1.asin().clamp(lowest, 1.2) - self.pitch) * pitch;
    }

    /// Somebody else close enough to die in the same moment.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        let at = self.guards[i].b.p;
        (0..self.guards.len())
            .filter(|&j| j != i)
            .filter(|&j| {
                let g = &self.guards[j];
                let plated = matches!(g.role, Role::Enforcer | Role::Warden) && !self.has(Upgrade::Terminal);
                g.up() && g.hostile() && !g.machine() && !plated
                    && !matches!(g.role, Role::Hunter | Role::Protector)
                    && (g.b.p - at).len() < PAIR
                    && clear(&self.w, at + Y * 1.3, g.b.p + Y * 1.3)
            })
            .min_by(|&a, &b| {
                let far = |j: usize| (self.guards[j].b.p - at).len();
                far(a).total_cmp(&far(b))
            })
    }

    /// Where two bodies fall after a leap at this one: mostly the way the player looks, a
    /// little the way they flew.
    pub fn drop_way(&self, i: usize) -> V {
        let toward = (self.guards[i].b.p - self.b.p).flat();
        (self.dir().flat().unit() + toward * 0.6).unit()
    }
    /// Begin the scene. Called at the moment of impact, before the rules put the
    /// victim down.
    /// `strip` is the room for a roll: which way they fall, which way they roll, and how far.
    pub fn stage(&mut self, i: usize, blow: Blow, second: Option<usize>, strip: Option<(V, V, f32)>) {
        let (eye, spot, face) = (self.eye(), self.guards[i].b.p, self.guards[i].face.flat().unit());
        let wish = self.drop_way(i);
        let (ahead, side, long) = strip.unwrap_or_else(|| (self.free_way(spot, wish), O, 0.));
        // Pulled off an edge it is the victim who falls, otherwise the player.
        let speed = if self.haul.is_some() { -self.guards[i].b.v.1 } else { -self.b.v.1 }.max(0.);
        let hard = if self.b.ground && self.haul.is_none() { 0. } else { (speed / 17.).clamp(0.3, 1.) };
        let ready = self.clasp();
        // After a leap the view was turning already.
        let turning = if self.b.ground || self.haul.is_some() { O } else { self.plunge.turning };
        let w = self.scene();
        // Somebody who comes down from an edge is still in the air.
        let air = if self.haul.is_some() { (below(&w, spot + Y * 0.05, 1.) - 0.05).clamp(0., 0.9) } else { 0. };
        let spot = spot - Y * air;
        // The way to the floor: not into a wall, and onto whatever stands there.
        let room = wall(&w, spot + Y * 0.45, ahead) - 0.30;
        let far = NECK.2.min(room).max(0.15);
        let floor = 0.9 - below(&w, spot + ahead * far + Y * 0.9, 1.5);
        let floor = if (-0.55..0.85).contains(&floor) { floor } else { 0. };
        let (high, low) = (NECK.0 + air - 0.35 * self.guards[i].seated, floor + NECK.1);
        let deep = (high - low).max(0.3);
        let begin = (speed * SHARE).clamp(1.2, 5.5);
        let fall = ((begin * begin + 2. * DRAG * deep).sqrt() - begin) / DRAG;
        let fall = fall.clamp(FALLING.0, FALLING.1);
        self.finish = Some(Finish {
            victim: i,
            second,
            blow,
            t: 0.,
            since: 0.,
            real: 0.,
            lapse: 0.,
            hard,
            front: face.dot(ahead) < 0.,
            ahead,
            spot,
            neck: spot + Y * high,
            high,
            low,
            far,
            fall,
            start: (begin * fall / deep).min(1.),
            // From high up there is too much speed left to stop at once.
            slide: ((hard - 0.4).max(0.) * 0.45).min((room - far).max(0.)),
            eye0: eye,
            yaw0: self.yaw,
            pitch0: self.pitch,
            rush: if self.b.ground { O } else { self.b.v * (0.7 * 14. / self.b.v.len().max(14.)) },
            turning,
            gaze: V(self.yaw, self.pitch, 0.),
            coast: O,
            lift: 0.,
            perch: (self.b.p.1 - spot.1).clamp(0., PERCH),
            ready,
            eye,
            weight: 1.,
            over: false,
            tumble: tackle::Tumble { side, long, wish, ..tackle::Tumble::default() },
        });
        self.b.v = O;
        self.lean = 0.;
        self.aim = false;
        self.block = false;
    }
    /// The victim has no strength any more: from now on their body falls by itself, and
    /// [`Game::press`] pushes it. Called by the rules after the blow has landed.
    pub fn crumple(&mut self, i: usize) {
        let Some(f) = self.finish else { return };
        let g = &self.guards[i];
        let mut joints = Joints::standing(g.b.p, g.face.flat().unit());
        // The knees give way and the arms fly up.
        let r = |k: u32| rand(self.beat.wrapping_mul(13).wrapping_add(k)) * 2. - 1.;
        for side in 0..2 {
            let k = side as u32 * 9;
            joints.v[KNEE + side] = Y * -2. + f.right() * (1.1 * r(k + 1));
            // Outwards, or their weapon would lie across the picture.
            let out = (joints.p[HAND + side] - joints.core()).flat().dot(f.right()).signum();
            joints.v[ELBOW + side] = Y * (1.0 + 0.8 * r(k + 2)) + f.right() * (out * 2.2);
            joints.v[HAND + side] = Y * (2.2 + 1.4 * r(k + 3)) + f.ahead * (1.2 * r(k + 4)) + f.right() * (out * (4.2 + r(k + 5)));
        }
        // The thud belongs to this scene, not to the body.
        self.go_limp(i, joints, None, 0.7);
        self.limps.last_mut().unwrap().grip = true;
        if f.blow == Blow::Blade {
            self.slice(i, f.neck + f.right() * 0.09 + Y * 0.04, f.ahead, f.right());
        }
    }
    /// Does the player lie on this one right now?
    pub fn pressed_down(&self, i: usize) -> bool {
        self.finish.is_some_and(|f| f.victim == i && !f.over && !(f.rolls() && f.pushes(f.t)))
    }
    /// Push the shoulders of limp body number `n` down to where the scene wants them.
    /// Returns how long this step is for a victim, nothing for everybody else.
    pub fn press(&mut self, n: usize) -> Option<f32> {
        let f = self.finish.filter(|f| f.victim == self.limps[n].who && !f.over)?;
        if f.rolls() {
            return Some(self.roll_along(n, &f));
        }
        let dt = f.lapse.max(1e-5);
        // Torn out, the blade pulls them up a little. After that nobody holds them.
        let torn = f.t - OUT;
        if torn > 0.10 {
            return Some(dt);
        }
        let up = if torn > 0. && f.blow == Blow::Blade { 0.07 * soft(torn / 0.09) } else { 0. };
        let p = f.sunk(f.t);
        // From the neck down to between the shoulders. The back follows the way it falls.
        let spine = (Y * (1. - p) + f.ahead * (0.25 + p)).unit();
        let j = &mut self.limps[n].joints;
        let goal = f.neck + Y * up - spine * 0.075;
        let v = (goal - j.mid(SHOULDER)) * (1. / dt);
        let v = v * (22. / v.len().max(22.));
        // Hardest on the shoulders. The hips hang on to them, the head nods after.
        for k in [SHOULDER, SHOULDER + 1] {
            j.v[k] = v;
        }
        j.v[WAIST] = j.v[WAIST] * 0.6 + v * 0.4;
        // With so much weight on top the feet slip away, backwards, one more than the other.
        // Without that they would fold up like a knife, with their boots beside their head.
        let slip = 3.4 * (1. - soft((f.t - f.fall * 0.7) / 0.10));
        if slip > 0. {
            let one = rand(f.victim as u32 * 7 + self.beat / 600);
            for side in 0..2 {
                let v = f.ahead * (-slip * (0.75 + 0.5 * if side == 0 { one } else { 1. - one }));
                for (k, share) in [(ANKLE, 1.), (TOE, 1.), (KNEE, 0.55), (HIP, 0.1)] {
                    let u = &mut j.v[k + side];
                    *u = V(u.0 + (v.0 - u.0) * share, u.1, u.2 + (v.2 - u.2) * share);
                }
            }
        }
        // The arms are thrown out to the sides. Somebody who falls on their back would
        // otherwise raise them, and their weapon, right between the eyes and the wound.
        let push = if f.front { 0.35 } else { 0.10 };
        for side in 0..2 {
            let out = f.right() * (j.p[SHOULDER + side] - j.p[SHOULDER + 1 - side]).dot(f.right()).signum();
            for (k, far) in [(ELBOW, 0.42), (HAND, 0.68)] {
                let want = ((far - (j.p[k + side] - f.neck).dot(out)) * 14.).clamp(0., 7.);
                let v = &mut j.v[k + side];
                *v = *v + out * ((want - v.dot(out)).max(0.) * push);
                if f.front && want > 0. {
                    v.1 = v.1.min(0.5);
                }
            }
        }
        if f.t > f.fall {
            // And stays under the weight.
            j.v[HEAD] = j.v[HEAD] * 0.8;
        }
        Some(dt)
    }
    /// The direction closest to `wish` in which a body has room to fall.
    fn free_way(&self, at: V, wish: V) -> V {
        let right = V(-wish.2, 0., wish.0);
        let ways = [0f32, 0.6, -0.6, 1.2, -1.2, 1.9, -1.9, 2.6, -2.6];
        ways.into_iter()
            .map(|a| wish * a.cos() + right * a.sin())
            .find(|&d| {
                let end = at + d * 1.15;
                clear(&self.w, at + Y * 0.6, end + Y * 0.6)
                    && clear(&self.w, at + Y * 1.5, end + Y * 1.5)
                    && !clear(&self.w, end + Y * 0.6, end - Y * 0.5)
            })
            .unwrap_or(wish)
    }

    /// Steer the player's body through the scene. Runs just before it moves.
    pub fn ride(&mut self, dt: f32) {
        let Some(f) = self.finish.filter(|f| !f.over) else { return };
        if f.rolls() {
            return self.ride_along(dt);
        }
        // On the shoulders first, then with both knees beside the body on the floor.
        let p = f.sunk(f.t);
        let goal = if f.blow == Blow::Glance {
            f.spot - f.ahead * 0.2 + Y * f.perch
        } else {
            let at = f.neck_at(f.t) - f.ahead * (0.22 + 0.24 * p);
            V(at.0, f.spot.1 + f.perch * (1. - p) + (f.low - NECK.1).max(0.) * p, at.2)
        };
        let to = goal - self.b.p;
        let pace = (to.len() / dt.max(1e-5)).min(16.);
        // The physics add gravity, so take it out beforehand.
        self.b.v = to.unit() * pace + Y * (22. * dt);
        if p >= 1. {
            // Let the floor carry them again.
            self.b.v.1 = -1.;
        }
    }

    /// Everything else, once per step after the characters have moved. `dt` is the
    /// player's own time.
    pub fn finishing(&mut self, dt: f32) {
        // What is in the player's eyes does not wait for the world.
        let real = self.held_breath().unwrap_or(dt);
        (self.smear.eyes, self.smear.blade) = (self.smear.eyes + real, self.smear.blade + real);
        let Some(mut f) = self.finish else { return };
        let before = f.t;
        f.t += dt;
        f.lapse = dt;
        let passed = |at: f32| before < at && f.t >= at;
        f.neck = if f.blow == Blow::Glance { self.guards[f.victim].b.p + Y * 1.45 } else { f.neck_at(f.t) };
        self.beats(&f, &passed);

        // The eyes: close above the shoulder, following the neck to the floor.
        let sink = f.sunk(f.t);
        // Farther from heavy armour, to see the blade slip.
        let room = if f.blow == Blow::Glance { 0.14 } else { 0. };
        // Brought down from the ground, one does not look over their head at first.
        let short = (1. - f.perch / PERCH) * (1. - sink);
        let (back, up) = (0.30 + 0.06 * sink + room + 0.16 * short, 0.62 - 0.02 * sink + room - 0.40 * short);
        let neck = if f.blow == Blow::Glance { f.neck } else { f.neck_calm() };
        let goal = neck - f.ahead * back + Y * up;
        let reach = soft(f.t / (f.fall * CATCH));
        let mut eye = f.eye0 + (goal - f.eye0) * reach + f.rush * f.glide();
        // Never through a wall, whatever the scene would like.
        let chest = self.b.p + Y * 0.8;
        let way = eye - chest;
        let room = wall(&self.scene(), chest, way.unit()) - 0.16;
        if room < way.len() {
            eye = chest + way.unit() * room.max(0.);
        }
        if !f.rolls() {
            f.eye = eye;
        }
        if !f.over && f.rolls() {
            self.tumbling(&mut f, dt);
            let gaze = V(self.yaw, self.pitch, 0.);
            f.coast = V(poise::wrap(gaze.0 - f.gaze.0), gaze.1 - f.gaze.1, 0.) * (1. / dt.max(1e-4));
            f.gaze = gaze;
            if f.t >= f.end() || f.tumble.air > 0.2 || self.hp <= 0. {
                self.release_scene(&mut f);
            }
        } else if !f.over {
            let rise = soft((f.t - (f.end() - 0.30)) / 0.44);
            // On the way there the view turns to what it will look at from there.
            let to = neck + f.ahead * 0.10 - Y * 0.06 - goal.mix(eye, reach);
            let ahead = f.ahead * 1. - Y * 0.15;
            let to = to.unit() * (1. - rise) + ahead.unit() * rise;
            let on = f.glide();
            (self.yaw, self.pitch) = (f.yaw0 + f.turning.0 * on, f.pitch0 + f.turning.1 * on);
            // Sideways the view follows the fall, not the neck: right after the impact
            // the neck is straight below, where its direction means nothing.
            self.turn_to(f.ahead, reach, 0.);
            self.turn_to(to, 0., reach);
            let gaze = V(self.yaw, self.pitch, 0.);
            f.coast = V(poise::wrap(gaze.0 - f.gaze.0), gaze.1 - f.gaze.1, 0.) * (1. / dt.max(1e-4));
            f.gaze = gaze;
            if f.t >= f.end() {
                self.release_scene(&mut f);
            }
        } else {
            // The view was still on its way up, or had not even begun because the player
            // walked on. Nobody runs along staring at the floor, so it comes up and to
            // rest within the next moment. This only pushes it: the mouse is free again.
            let way = |weight: f32| {
                let s = ((1. - weight) / 0.9).min(1.);
                f.coast * (0.9 * FADE * s * (1. - s) * (1. - s)) + Y * (f.lift * soft(s))
            };
            let left = (f.weight - dt / FADE).max(0.);
            let on = way(left) - way(f.weight);
            self.yaw += on.0;
            self.pitch = (self.pitch + on.1).clamp(-1.52, 1.52);
            f.weight = left;
        }
        self.finish = (f.weight > 0.).then_some(f);
    }
    /// Give the body back to the player. The picture follows softly.
    fn release_scene(&mut self, f: &mut Finish) {
        f.over = true;
        f.lift = (-0.15 - self.pitch).max(0.);
        if f.blow == Blow::Glance {
            // Off their shoulders, backwards.
            self.b.v = f.ahead * -2.8 + Y * 2.4;
            self.sounds.push(Cue::Mantle);
        } else {
            self.b.v = O;
        }
        self.cool = 0.;
    }
    /// The player wants to go on: pressed a key or walks. Tells whether the scene
    /// still says no.
    pub fn hurry(&mut self) -> bool {
        let Some(mut f) = self.finish.filter(|f| !f.over) else { return false };
        if f.t < if f.rolls() { tackle::CANCEL } else { CANCEL } {
            return true;
        }
        self.release_scene(&mut f);
        self.finish = Some(f);
        false
    }

    /// Sounds and sparks, each at its moment. Blood: stains.rs, dust: plumes.rs.
    fn beats(&mut self, f: &Finish, passed: &dyn Fn(f32) -> bool) {
        if let (true, Some(j)) = (passed(SPIKE), f.second) {
            // The launcher on the wrist is already pointing at the second one.
            self.ammo[0] = (self.ammo[0] - 1).max(0);
            self.poise.fires();
            self.flash = 0.06;
            self.sounds.push(Cue::Vector);
            let away = (self.guards[j].b.p - f.spot).flat().unit();
            self.strike(j, 99, away * 1.6 + Y * 0.8, true);
            self.harvest(j);
            self.say("DOUBLE DROP KILL");
        }
        if f.rolls() {
            return self.grunts(f, passed);
        }
        if passed(f.down()) && f.blow != Blow::Glance {
            // Thrown down with somebody on top. SUBDUE lets them down. Both are quieter than
            // such a fall would be alone, because the ear is still full of the slice.
            self.sounds.push(if f.blow == Blow::Blade { Cue::Slam(f.neck, 0.) } else { Cue::Body(f.neck) });
            let floor = self.floor_at(self.b.p);
            self.sounds.push(Cue::Land(floor, 0.15 + 0.2 * f.hard));
            if self.drenched(f.neck + Y * 0.3) {
                // The street is wet. Whoever falls on it splashes.
                self.slosh(f.neck - f.ahead * 0.25 - Y * (NECK.1 - 0.04), f.hard);
            }
        }
        if f.blow != Blow::Blade {
            return;
        }
        let wound = f.neck + f.right() * 0.09 + Y * 0.05;
        if DOWN.iter().any(|part| passed(f.down() * part)) {
            self.gash(wound, f.ahead, f.right());
        }
        if passed(f.down()) {
            self.crash(wound, f.ahead, f.right());
        }
        // The heart goes on beating for a moment.
        if BEATS.iter().any(|at| passed(*at)) {
            self.ooze(wound, f.ahead, f.right());
        }
        if passed(OUT) {
            self.sounds.push(Cue::Rend);
        }
        // The point is still in when the hand is on its way already.
        if passed(OUT + 0.035) {
            self.tear(wound, f.ahead, f.right());
        }
    }
    /// The blade slips off a plate: sparks, all to one side.
    pub fn glance_off(&mut self) {
        let Some(f) = self.finish else { return };
        let beat = self.beat;
        let r = |k: u32| rand(beat.wrapping_mul(31).wrapping_add(k)) * 2. - 1.;
        let entry = f.neck + f.right() * 0.08 - f.ahead * 0.02;
        for k in 0..30 {
            let v = f.right() * (1.9 + 1.7 * r(k)) + Y * (1.0 + 1.6 * r(k + 40)) + f.ahead * (1.5 * r(k + 80));
            self.fx.push((entry, v * 1.7, 0.18 + 0.12 * r(k + 120), 0xffc27a));
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Two guards on a wide floor, the player above the first one.
    pub fn above(up: f32) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![Block::new(V(0., -0.5, 0.), V(30., 0.5, 30.))];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.guards.retain(|b| b.role == Role::Guard);
        g.guards.truncate(2);
        for (b, x) in g.guards.iter_mut().zip([0., 0.9]) {
            b.b = body(V(x, 0., -1.));
            b.face = Z * -1.;
            b.wait = 99.;
            // Dazed people stay where they are.
            b.stun = 9.;
        }
        g.b = body(V(0., up, 0.));
        // Nobody sees it coming and walks away.
        g.cloak = 9.;
        g.pitch = -1.2;
        g.yaw = 0.;
        g
    }
    fn run(g: &mut Game, seconds: f32, keys: &[usize]) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        for _ in 0..(seconds * 120.) as i32 {
            g.tick(1. / 120., &down);
        }
    }

    #[test]
    fn a_neighbour_dies_by_the_spike() {
        let mut g = above(4.5);
        let spikes = g.ammo[0];
        g.attack(true);
        run(&mut g, 3., &[]);
        let left: Vec<_> = g.guards.iter().map(|b| (b.hp, b.b.p, b.hostile())).collect();
        assert!(g.guards.iter().all(|b| b.hp <= 0) && g.ammo[0] == spikes - 1, "{left:?}");
        // Not without a spike, and not from farther away.
        for far in [false, true] {
            let mut g = above(4.5);
            if far { g.guards[1].b.p.0 = 2. } else { g.ammo[0] = 0 }
            g.attack(true);
            run(&mut g, 3., &[]);
            assert!(g.guards[0].hp <= 0 && g.guards[1].hp > 0);
        }
    }
    /// The air first, then all of the blow in one sound, the floor, and at the end the
    /// blade that is torn out. Nothing covers the slice.
    #[test]
    fn a_drop_is_heard_in_the_right_order() {
        let mut g = above(4.5);
        g.guards.truncate(1);
        g.sounds.clear();
        g.attack(true);
        run(&mut g, 3., &[]);
        let at = |c: Cue| g.sounds.iter().position(|s| *s == c);
        let floor = g.sounds.iter().position(|s| matches!(s, Cue::Slam(..)));
        let order = [at(Cue::Dive), at(Cue::Slice), floor, at(Cue::Rend)];
        assert!(order.iter().all(|i| i.is_some()) && order.is_sorted(), "{:?}", g.sounds);
        for other in [Cue::Razor, Cue::Contact, Cue::Tackle] {
            assert!(at(other).is_none(), "{other:?} would cover the slice");
        }
    }
    #[test]
    fn the_scene_ends_by_itself_or_when_the_player_walks_on() {
        let time = |keys: &[usize]| {
            let mut g = above(4.5);
            g.attack(true);
            let (mut n, mut last) = (0, g.eye());
            for _ in 0..500 {
                let down = if g.staged() { keys } else { &[] };
                run(&mut g, 1. / 119., down);
                n += g.staged() as i32;
                // The picture never jumps.
                assert!((g.eye() - last).len() < 0.2, "{} m in one step", (g.eye() - last).len());
                last = g.eye();
            }
            assert!(g.finish.is_none() && g.b.ground && g.guards[0].hp <= 0);
            n as f32 / 120.
        };
        let (whole, short) = (time(&[]), time(&[26]));
        // Quick and violent, and whoever wants to go on may do so after half a second.
        assert!((0.8..1.).contains(&whole) && (0.45..0.56).contains(&short), "{whole} {short}");
    }
    /// At the end the view is still turning up. It runs out softly, and so do the eyes,
    /// whether the scene ends by itself or the player walks on.
    #[test]
    fn the_picture_never_stops_dead_at_the_end_of_the_scene() {
        const DT: f32 = 1. / 120.;
        for (up, lethal, keys) in [(4.5, true, &[][..]), (3., false, &[]), (9., true, &[]), (4.5, true, &[26])] {
            let mut g = above(up);
            g.guards.truncate(1);
            g.nodding = 0.;
            if lethal { g.attack(true) } else { g.choke() }
            for _ in 0..400 {
                // The crash on the floor may shake the picture. After that it is calm.
                if g.finish.is_some_and(|f| f.t >= f.down() + 0.12) {
                    break;
                }
                g.tick(DT, &[0; 512]);
            }
            assert!(g.finish.is_some(), "{up} m: nobody was hit");
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            let mut last = g.sight();
            g.tick(DT, &down);
            let mut speed = (g.sight().0 - last.0) * (1. / DT);
            let mut turn = (g.sight().2 - last.2) * (1. / DT);
            last = g.sight();
            for _ in 0..150 {
                g.tick(DT, &down);
                let now = g.sight();
                let (v, r) = ((now.0 - last.0) * (1. / DT), (now.2 - last.2) * (1. / DT));
                assert!((r - turn).abs() < 0.9, "{up} m, {:?}: the turn goes from {turn} to {r}", g.finish.map(|f| f.t));
                assert!((v - speed).len() < 1., "{up} m, {:?}: the eyes go from {speed:?} to {v:?}", g.finish.map(|f| f.t));
                (last, speed, turn) = (now, v, r);
            }
            assert!(g.finish.is_none() && (-0.25..0.).contains(&g.pitch), "it ends looking at {}", g.pitch);
        }
    }
    #[test]
    fn the_lights_of_the_victim_flare_stutter_and_go_out_or_only_fade_when_flashes_are_off() {
        let mut g = above(5.);
        g.attack(true);
        let mut seen = Vec::new();
        for _ in 0..240 {
            g.tick(1. / 120., &[0; 512]);
            if let Some(d) = g.drooping(0) {
                assert!(d.grip && !d.awake, "this is not somebody struck from above");
                seen.push((last_light(d.age, false), last_light(d.age, true)));
            }
        }
        assert!(seen.len() > 90, "nobody was hit");
        assert!(seen[0].0 < 0. && seen[0].1 < 0.05, "at the blow they are at {:?}", seen[0]);
        let turns = seen.windows(2).filter(|w| w[0].0 > w[1].0).count();
        assert!(turns >= 2, "they do not stutter");
        assert!(seen.windows(2).all(|w| (0.0..0.03).contains(&(w[1].1 - w[0].1))), "with flashes off they jump");
        assert_eq!(seen[80], (0.96, 0.96), "two thirds of a second later they are still on");
    }
    #[test]
    fn walls_keep_the_player_and_the_eyes_in_the_room() {
        for up in [4.5, 9.] {
            let mut g = above(up);
            g.w.push(Block::new(V(0., 5., -2.), V(9., 5., 0.4)));
            g.attack(true);
            for _ in 0..360 {
                run(&mut g, 1. / 119., &[]);
                assert!(g.eye().2 > -1.6 && g.b.p.2 > -1.31 && g.b.p.1 > -0.01, "{:?} {:?}", g.eye(), g.b.p);
            }
            assert!(g.guards[0].hp <= 0);
        }
    }
}

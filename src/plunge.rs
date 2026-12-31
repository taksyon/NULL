//! Falling with the blade raised.
//!
//! Whoever presses BLADE in the air (after a jump, past an edge, out of a Glitch, off a
//! rope) raises the blade and keeps it up until the boots touch the ground. During all
//! of that time this file looks for somebody who can be reached, and as soon as there is
//! one, the fall bends towards them. SUBDUE does the same with bare hands. The rest of
//! the way works like this:
//!
//! 1. [`Game::pressed`] is asked first when one of the two keys goes down. It also knows
//!    presses that came a little too early (still on the ledge) or a little too late (the
//!    boots are down already).
//! 2. [`Game::quarry`] finds the victim. It flies the whole leap ahead of time with the
//!    real physics, walls and decks included. So whoever gets the red mark can be hit,
//!    and nobody else.
//! 3. From then on the world pulls harder at the player ([`tug`]) and throws them down.
//!    pounce.rs steers the leap with [`course`] and [`bend`] and settles the rules at the
//!    impact. finisher.rs plays the scene.
//! 4. If there was nobody, [`Game::touchdown`] ends the fall with a cut across the ground.
//!
//! Only a real fall kills outright: its highest point has to be [`DEEP`] metres above the
//! victim. A hop on level ground is not enough, that ends in the cut.
use super::*;

/// How far the highest point of the fall has to be above the victim's feet.
const DEEP: f32 = 1.45;
/// How far the player's feet still have to be above theirs when the leap begins.
const LOWEST: f32 = 0.9;
/// How far somebody may stand beside the place where the player would land: if they are
/// in view or straight below, how much farther for every second of fall if they are
/// right under the crosshair, and if the player looks somewhere else.
const HELP: (f32, f32, f32) = (2.5, 2., 1.2);
/// A bystander is only hit on purpose: this close to the crosshair, or to the place
/// where the player would land anyway.
const GUEST: f32 = 0.8;
/// The strongest pull of the curve in m/s², and its highest speed along the ground. The
/// harder the world pulls down, the less time there is to get across.
const PULL: f32 = 155.;
const SPEED: f32 = 13.;
/// Gravity, as in physics.rs.
const FALL: f32 = 22.;
/// How much more of it there is during a leap, and the seconds until all of that is there.
/// It has to feel like a hand that closes, not like a blow.
const GRIP: f32 = 0.5;
const CLOSE: f32 = 0.10;
/// The boots aim this far short of the middle of somebody. So the neck is ahead of the
/// eyes and not right below the chin, where nobody could see it.
const SHORT: f32 = 0.22;
/// Seconds before the impact in which the body folds up and the arm comes down.
const FOLD: f32 = 0.20;
const STRIKE: f32 = 0.10;
/// A press this long before the edge still counts, and this long after the landing.
const EARLY: f32 = 0.28;
const LATE: f32 = 0.15;
/// How far the cut at the end of an empty fall reaches.
const SWEEP: f32 = 1.6;
/// The falling cut begins this long before the boots touch the ground, and is over this
/// long after it began.
const AHEAD: f32 = 0.10;
pub const CUT: f32 = 0.60;
/// Something that happened long ago.
pub const PAST: f32 = 99.;

data! {
    #[derive(Copy)]
    struct Plunge {
        /// Ready to land on somebody: true with the blade, false with bare hands.
        armed: Option<bool>,
        /// In the air during the last step, and the highest point of the feet since then.
        aloft: bool,
        top: f32,
        /// Seconds on the ground since the last fall.
        down: f32,
        /// Where the keys want to go, m/s. It decides where a fall leads.
        wish: V,
        /// A press on the ground that hit nobody: which one, and seconds since.
        early: bool,
        since: f32,
        /// During a leap: seconds left until the impact, and how fast the view turns
        /// (yaw and pitch, radians per second). The scene goes on from there.
        left: f32,
        turning: V,
        /// Metres per second that a leap has added to the fall. If it hits nobody after
        /// all, this part of the landing does not hurt.
        haste: f32,
        /// Seconds since the falling cut began, and since it met the ground.
        cut: f32,
        landed: f32,
        /// The ground is hard enough for sparks.
        sparks: bool,
    }
}
impl Default for Plunge {
    fn default() -> Self {
        Self {
            armed: None,
            aloft: false,
            top: 0.,
            down: PAST,
            wish: O,
            early: false,
            since: PAST,
            left: PAST,
            turning: O,
            haste: 0.,
            cut: PAST,
            landed: PAST,
            sparks: false,
        }
    }
}

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// How much harder than usual the world pulls `since` seconds after a leap began, in m/s².
pub fn tug(since: f32) -> f32 {
    FALL * GRIP * (since / CLOSE).clamp(0., 1.)
}
/// What that has added until then: metres per second, and metres.
fn tugged(since: f32) -> (f32, f32) {
    let (a, t) = (FALL * GRIP, since.max(0.));
    if t < CLOSE {
        (a * t * t / (2. * CLOSE), a * t * t * t / (6. * CLOSE))
    } else {
        (a * (t - CLOSE / 2.), a * (t * (t - CLOSE) / 2. + CLOSE * CLOSE / 6.))
    }
}
/// Seconds until something that moves up at `up` has come down by `fall` metres, `since`
/// seconds into a leap. Nothing if it never gets that high.
fn falling(up: f32, fall: f32, since: f32) -> Option<f32> {
    let root = up * up + 2. * FALL * fall;
    let mut t = (root >= 0. && up + root.sqrt() >= 0.).then(|| (up + root.sqrt()) / FALL)?;
    // The stronger pull makes it shorter. There is no formula for that, but whoever
    // corrects the time by what is too much, over and over, is there after three times.
    let (v0, s0) = tugged(since);
    let over = |t: f32| 0.5 * FALL * t * t - up * t + tugged(since + t).1 - s0 - v0 * t - fall;
    for _ in 0..3 {
        t = (t - over(t) / (FALL * t - up + tugged(since + t).0 - v0).max(0.5)).max(0.);
    }
    (over(t).abs() < 0.05).then_some(t)
}
/// How long the way to a victim takes. `to` leads from the player's feet to theirs, `v`
/// is the speed relative to them, `height` is where the boots belong, above their feet,
/// and `since` is how long the leap lasts already. If there is no time to get across
/// before that, the leap ends lower: at the hips, or at the knees. Nothing if they
/// cannot be reached at all.
pub fn course(to: V, v: V, height: f32, since: f32) -> Option<f32> {
    let side = to.flat();
    if on_them(to, height) {
        return Some(0.);
    }
    (0..4).map(|k| height - 0.4 * k as f32).filter(|at| *at > 0.25).find_map(|at| {
        let t = falling(v.1, -to.1 - at, since)?;
        if t > 1.9 {
            return None;
        }
        let miss = ((side - v.flat() * t).len() - 0.3).max(0.);
        // Nothing can be made up for in the last instant, so do not ask for it. But the time
        // itself goes down to nothing: the hands reach for where the neck will be by then.
        let most = t.max(0.04);
        (3. * miss / (most * most) < PULL && (v.flat() + (side - v.flat() * most) * (1.5 / most)).len() < SPEED).then_some(t)
    })
}
/// The speed along the ground after another step of a leap that has `t` seconds left.
/// It begins with whatever speed there is and arrives above the victim: the gentlest
/// curve that does both.
pub fn bend(v: V, to: V, t: f32, dt: f32) -> V {
    let t = t.max(0.05);
    let pull = (to.flat() - v.flat() * t) * (3. / (t * t));
    let pull = pull * (PULL / pull.len().max(PULL));
    let v = v.flat() + pull * dt;
    v * (SPEED / v.len().max(SPEED))
}

impl Game {
    /// Neither feet nor hands hold on to anything.
    pub fn aloft(&self) -> bool {
        !self.b.ground && !self.holding() && self.mantle.is_none() && !self.staged()
    }
    /// How high above the feet of somebody the boots hit. The knees are drawn up by then,
    /// so shins and knees meet the shoulders, and the neck is within reach of the blade.
    pub fn shoulders(&self, i: usize) -> f32 {
        let g = &self.guards[i];
        match g.role {
            Role::Drone => 0.42,
            Role::Turret => 1.3,
            _ => 1.2 - 0.35 * g.seated,
        }
    }
    /// How fast they move, measured with the player's clock.
    pub fn pace_of(&self, i: usize) -> V {
        self.guards[i].b.v.flat() * self.world_rate()
    }
    /// Where the boots go, if `to` is the way to the feet of somebody.
    pub fn short_of(&self, to: V) -> V {
        to - self.dir().flat().unit() * SHORT
    }

    /// Whoever a player in the air would land on. `lethal` is with the blade, which also
    /// goes through machines.
    pub fn quarry(&self, lethal: bool) -> Option<usize> {
        let (eye, d) = (self.eye(), self.dir());
        // The crosshair belongs to the picture, which in third person is taken elsewhere.
        let lens = if self.third { self.camera() } else { eye };
        let v = self.b.v;
        // The highest point of this fall, which may still be ahead.
        let apex = self.b.p.1 + v.1.max(0.).powi(2) / (2. * FALL);
        let top = self.plunge.top.max(apex);
        let mut found: Vec<(f32, usize)> = Vec::new();
        for (i, g) in self.guards.iter().enumerate() {
            let to = g.b.p - self.b.p;
            // Whoever has been knocked over lies there already.
            if !g.up() || self.limp(i).is_some() || g.machine() && (!lethal || g.turned > 0.) || to.len() > 45. {
                continue;
            }
            if top - g.b.p.1 < DEEP || apex - g.b.p.1 < LOWEST {
                continue;
            }
            let walk = self.pace_of(i);
            let Some(t) = course(to, v - walk, self.shoulders(i), 0.) else { continue };
            // Where the fall would lead by itself, with the keys held as they are.
            let drift = self.plunge.wish * t + (v.flat() - self.plunge.wish) * ((1. - (-7. * t).exp()) / 7.);
            // Anybody between there and the spot straight below is on the way.
            let at = to.flat() + walk * t;
            let along = (at.dot(drift) / drift.dot(drift).max(0.01)).clamp(0., 1.);
            let miss = (at - drift * along).len();
            let aimed = (g.b.p + Y * 1.2 - eye).unit().dot(d);
            let ahead = to.flat().unit().dot(d.flat().unit());
            let help = if aimed > 0.92 {
                HELP.0 + HELP.1 * t
            } else if aimed > 0.55 || (ahead > 0.3 || to.flat().len() < 1.1) && d.1 < 0.6 {
                HELP.0
            } else {
                HELP.2
            };
            // Nobody kills a bystander because they stood next to a guard.
            let guest = !g.hostile() && !g.boss || g.turned > 0.;
            // Metres between the crosshair and the nearest part of them.
            let off = [0.3, 1., 1.6].map(|h| {
                let to = g.b.p + Y * h - lens;
                (to - d * to.dot(d).max(0.)).len()
            });
            let off = off.into_iter().fold(3., f32::min);
            if miss > help || guest && off > GUEST && miss > GUEST {
                continue;
            }
            // Among several the crosshair decides, and then who is closer to the fall.
            found.push((miss * 0.5 + off + guest as u8 as f32, i));
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        if found.is_empty() {
            return None;
        }
        let w = self.scene();
        found.into_iter().map(|f| f.1).find(|&i| self.arrives(i, &w))
    }
    /// Fly the leap ahead of time. Does it end on them, or against a wall or a deck?
    fn arrives(&self, i: usize, w: &[Block]) -> bool {
        const H: f32 = 1. / 60.;
        let (mut at, walk, height) = (self.guards[i].b.p, self.pace_of(i), self.shoulders(i));
        let size = self.stance();
        let local = near(w, self.b.p, size, (at - self.b.p).len() + 1.5);
        let mut b = self.b;
        for n in 0..120 {
            let (to, since) = (at - b.p, n as f32 * H);
            if on_them(to, height) {
                // Not through the wall or the glass they stand behind.
                return clear(&local, b.p + Y * 0.9, at + Y * (height - 0.3));
            }
            if -to.1 < 0.1 || b.ground {
                return false;
            }
            let aim = self.short_of(to);
            if let Some(t) = course(aim, b.v - walk, height, since) {
                b.v = bend(b.v - walk, aim, t, H) + walk + Y * b.v.1;
            }
            b.v.1 -= tug(since) * H;
            step(&mut b, size, &local, H);
            at = at + walk * H;
        }
        false
    }
    /// Somebody right beside a player who comes down at `feet`, from high enough.
    fn beside(&self, feet: V, lethal: bool) -> Option<usize> {
        let (eye, d) = (self.eye(), self.dir());
        (0..self.guards.len())
            .filter_map(|i| {
                let g = &self.guards[i];
                let to = g.b.p - feet;
                let side = to.flat().len();
                let ahead = to.flat().unit().dot(d.flat().unit());
                let sure = g.hostile() && g.turned <= 0. || g.boss || (g.b.p + Y * 1.2 - eye).unit().dot(d) > 0.8;
                let near = side < SWEEP && to.1.abs() < 0.8 && (ahead > 0.2 || side < 0.9);
                let fits = g.up() && self.limp(i).is_none() && !g.machine() && sure && near && self.plunge.top - g.b.p.1 >= DEEP;
                (fits && (lethal || !g.machine()) && clear(&self.w, feet + Y * 0.9, g.b.p + Y * 1.1)).then_some((side, i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|f| f.1)
    }
    /// Something that an ordinary cut would hit right now, so there is no reason to wait
    /// for the ground: a person or a machine, a rope, a pane, a grille.
    fn cut_ready(&self) -> bool {
        let (e, d) = (self.eye(), self.shot());
        let person = |g: &Guard| {
            let v = g.b.p + Y * g.size().1 - e;
            g.up() && v.len() < 2.5 && v.unit().dot(d) > 0.63 && visible(&self.w, e, g.b.p + Y)
        };
        let far = wall(&self.w, e, d);
        let brittle = |b: &Block| matches!(b.kind, Kind::Glass | Kind::Vent) && b.ray(e, d) <= far + 0.001;
        self.guards.iter().any(person) || far < 2.5 && self.w.iter().any(brittle) || self.tempting() == Some(true)
    }

    /// BLADE or SUBDUE was pressed. Tells whether this file takes care of it.
    pub fn pressed(&mut self, lethal: bool) -> bool {
        let busy = self.grab.is_some() || self.held.is_some() || self.carry.is_some() || self.remote.is_some();
        if busy || self.staged() || self.pounce.is_some() || self.haul.is_some() {
            return false;
        }
        if self.mantle.is_some() {
            // On the way over a railing. Behind it there may be a fall.
            (self.plunge.early, self.plunge.since) = (lethal, 0.);
            return false;
        }
        if !(self.aloft() && self.plunge.aloft && self.poise.air > 0.02) {
            // Pressed a moment too late.
            if self.plunge.down < LATE {
                if let Some(i) = self.beside(self.b.p, lethal) {
                    self.land_beside(i, lethal);
                    return true;
                }
            }
            // Perhaps a moment too early.
            (self.plunge.early, self.plunge.since) = (lethal, 0.);
            return false;
        }
        if self.plunge.armed.is_none() {
            if let Some(i) = self.quarry(lethal) {
                self.sounds.push(Cue::Mantle);
                self.leap_at(i, lethal);
                return true;
            }
            // Within arm's length there is nothing to wait for.
            if self.dangling().is_some() || lethal && self.cool <= 0. && self.cut_ready() {
                return false;
            }
        }
        self.arm(lethal);
        true
    }
    /// Raise the blade, or the bare hands.
    fn arm(&mut self, lethal: bool) {
        if self.plunge.armed.is_none() && lethal {
            self.sounds.push(Cue::Draw);
        }
        self.plunge.armed = Some(lethal);
        self.plunge.since = PAST;
        self.block = false;
    }
    /// Bend the fall towards them from now on.
    fn leap_at(&mut self, i: usize, lethal: bool) {
        self.plunge.armed = None;
        self.plunge.since = PAST;
        self.plunge.turning = O;
        self.plunge.left = PAST;
        self.plunge.haste = 0.;
        self.block = false;
        self.pounce = Some((i, lethal));
        self.leap = 0.;
        self.sounds.push(Cue::Dive);
        self.slide = 0.;
    }
    /// Down already, and they are right here.
    fn land_beside(&mut self, i: usize, lethal: bool) {
        self.plunge.armed = None;
        self.plunge.turning = O;
        self.pounce = None;
        self.leap = 0.;
        self.bring_down(i, lethal);
    }

    /// Look out for somebody during the fall. Runs once per step before the body moves.
    /// `wish` is where the keys want to go.
    pub fn lurk(&mut self, dt: f32, wish: V) {
        self.plunge.wish = wish;
        for t in [&mut self.plunge.cut, &mut self.plunge.landed] {
            *t = (*t + dt).min(PAST);
        }
        if self.mantle.is_none() {
            self.plunge.since = (self.plunge.since + dt).min(PAST);
        }
        if self.pounce.is_some() || !self.aloft() || self.staged() {
            return;
        }
        // Pressed just before the edge: that was meant for the fall.
        if self.plunge.armed.is_none() && self.plunge.since < EARLY && self.carry.is_none() && self.held.is_none() {
            let lethal = self.plunge.early;
            if let Some(i) = self.quarry(lethal) {
                return self.leap_at(i, lethal);
            }
            if self.b.v.1 < 0. && below(&self.w, self.b.p, 3.) > DEEP {
                self.arm(lethal);
            }
        }
        let Some(lethal) = self.plunge.armed else { return };
        if self.block || self.grab.is_some() || self.carry.is_some() || self.held.is_some() {
            self.plunge.armed = None;
            return;
        }
        // While the grapple pulls, the way is not the player's to choose.
        if self.grapple.pulls() {
            return;
        }
        if let Some(i) = self.quarry(lethal) {
            return self.leap_at(i, lethal);
        }
        // Nobody there. The cut begins right before the ground, to meet it with the boots.
        let room = below(&self.w, self.b.p + Y * 0.05, 4.);
        let soon = self.b.p + self.b.v.flat() * AHEAD - Y * room;
        if lethal && self.plunge.cut > CUT && self.b.v.1 < -2. && room < -self.b.v.1 * AHEAD && self.beside(soon, true).is_none() {
            self.plunge.cut = 0.;
            self.sounds.push(Cue::Razor);
        }
    }
    /// Keep count of the fall, and end it when the boots are down. Runs once per step
    /// after the body has moved.
    pub fn touchdown(&mut self, dt: f32) {
        let aloft = self.aloft();
        self.scrape();
        let p = &mut self.plunge;
        if aloft {
            p.top = if p.aloft { p.top.max(self.b.p.1) } else { self.b.p.1 };
            p.aloft = true;
            return;
        }
        p.haste = 0.;
        p.down = if p.aloft { 0. } else { (p.down + dt).min(PAST) };
        let fell = p.top - self.b.p.1;
        p.aloft = false;
        let Some(lethal) = p.armed.take().or(self.pounce.filter(|_| self.b.ground).map(|p| p.1)) else { return };
        // Hands on a ledge, a pipe or a rope: that was it, unless it is only a railing.
        if !self.b.ground {
            if self.mantle.is_some() {
                (self.plunge.early, self.plunge.since) = (lethal, 0.);
            }
            return;
        }
        if let Some(i) = self.beside(self.b.p, lethal) {
            return self.land_beside(i, lethal);
        }
        // The leap may still go on over the edge it started from.
        if self.pounce.is_some() {
            return;
        }
        if lethal {
            self.sweep_ground(fell);
        } else if self.holdable().is_some() {
            self.choke();
        }
    }
    /// The end of a fall that met nobody: low on one knee, with the blade going across
    /// the ground in front.
    fn sweep_ground(&mut self, fell: f32) {
        if self.plunge.cut > AHEAD * 1.5 {
            self.plunge.cut = AHEAD * 0.7;
            self.sounds.push(Cue::Razor);
        }
        self.plunge.landed = 0.;
        self.slash = 0.34;
        self.cool = 0.32;
        self.menace = 8.;
        self.noise.push((self.b.p, 3.));
        let (e, ahead) = (self.b.p + Y * 1.1, self.dir().flat().unit());
        let w = self.scene();
        let hits: Vec<usize> = (0..self.guards.len())
            .filter(|&i| {
                let g = &self.guards[i];
                let to = g.b.p - self.b.p;
                let side = to.flat().len();
                let level = -0.9 < to.1 + g.size().1 && to.1 < 1.3;
                g.up() && level && side < SWEEP + 0.1 && (to.flat().unit().dot(ahead) > 0.3 || side < 0.6)
                    && visible(&w, e, g.b.p + Y * g.size().1)
            })
            .collect();
        for &i in &hits {
            self.blade_hit(i, ahead);
        }
        let low = (ahead - Y * 0.6).unit();
        let t = wall(&w, e, low).min(2.);
        self.exterminate(e, low, t, true);
        self.sever(e, low, t, true);
        if hits.is_empty() {
            self.cut_scenery(&w, e, low, t);
        }
        // Steel on stone or iron.
        let floor = self.floor_at(self.b.p);
        self.plunge.sparks = fell > 0.8 && !matches!(floor, Floor::Carpet | Floor::Water);
    }
    /// The tip scrapes from the right to the left, and sparks fly where it is.
    fn scrape(&mut self) {
        let t = self.plunge.landed / 0.15;
        if t > 1. || !self.plunge.sparks {
            return;
        }
        let (ahead, right) = (self.dir().flat().unit(), self.right());
        for k in 0..2u32 {
            let r = |n: u32| chance(self.beat.wrapping_mul(17).wrapping_add(k * 7 + n));
            let at = self.b.p + ahead * (0.66 + 0.22 * (t * 3.1).sin()) + right * (0.45 - t + 0.1 * r(0)) + Y * 0.03;
            let v = right * (-2.4 - 2.2 * r(1)) + Y * (0.4 + 1.5 * r(2)) + ahead * (1.2 * r(3) - 0.3);
            self.fx.push((at, v, 0.10 + 0.13 * r(4), 0xffc88a));
        }
    }
    /// How far down on one knee the player is after such a landing, 0..1.
    pub fn kneel(&self) -> f32 {
        let t = self.plunge.landed;
        soft(t / 0.07) * (1. - soft((t - 0.26) / 0.30))
    }
    /// How much of the arms belongs to the falling cut, 0..1.
    pub fn slicing(&self) -> f32 {
        // An ordinary cut that began after it takes the arms away at once.
        let newer = if self.poise.swing < self.plunge.cut { soft(self.poise.swing / 0.024) } else { 0. };
        (1. - soft((self.plunge.cut - CUT + 0.24) / 0.24)) * (1. - newer)
    }
    /// How close the impact of a leap is: 0 is far away, 1 is now.
    pub fn hush(&self) -> f32 {
        if self.pounce.is_none() { 0. } else { soft((0.17 - self.plunge.left) / 0.15) }
    }
    /// How far the body has folded up for the impact, and how far the arm has come down
    /// for it, 0..1.
    pub fn folded(&self) -> f32 {
        if self.pounce.is_none() { 0. } else { soft((FOLD - self.plunge.left) / (FOLD - 0.03)) * soft(self.leap / 0.13) }
    }
    pub fn striking(&self) -> f32 {
        if self.pounce.is_none() { 0. } else { ((STRIKE - self.plunge.left) / STRIKE).clamp(0., 1.) }
    }
    /// How firmly the world has the player in its grip, 0..1: from the moment a leap
    /// begins until the very moment of the impact, and more the faster it goes. The
    /// picture (gore.rs) and the wind in the ears (listen.rs) follow this. Half of it is
    /// felt by somebody who stands below and pulls a guard off an edge.
    pub fn seized(&self) -> f32 {
        if let Some((_, _, since)) = self.haul {
            return 0.5 * soft(since / 0.12);
        }
        if self.pounce.is_none() {
            return 0.;
        }
        let fast = ((-self.b.v.1 - 1.) / 14.).clamp(0., 1.);
        soft(self.leap / 0.12) * (0.45 + 0.55 * fast)
    }
}
/// The boots have reached them. `to` leads from the player's feet to theirs.
pub fn on_them(to: V, height: f32) -> bool {
    to.flat().len() < 0.85 && (0. ..height + 0.05).contains(&-to.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    /// Scancodes of the keys used below.
    const W: usize = 26;
    const SPACE: usize = 44;
    const SHIFT: usize = 225;
    const CTRL: usize = 224;

    /// A deck that ends at z = 0, `up` metres above a wide floor, the player some steps
    /// behind its edge, and a guard on the floor `gap` metres past it. Everybody looks
    /// north, which is the way down.
    fn ledge(up: f32, gap: f32) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![
            Block::new(V(0., -0.5, 0.), V(40., 0.5, 40.)),
            Block::new(V(0., up - 0.15, 10.), V(6., 0.15, 10.)),
        ];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        // The walls are gone, so the camera of the street would see all of this and say so.
        g.cams.clear();
        g.guards.retain(|b| b.role == Role::Guard);
        g.guards.truncate(2);
        for (b, x) in g.guards.iter_mut().zip([0., 20.]) {
            b.b = body(V(x, 0., -gap));
            b.b.ground = true;
            b.face = Z * -1.;
            b.wait = 99.;
            // Dazed people stay where they are.
            b.stun = 60.;
        }
        g.b = body(V(0., up, 3.));
        g.b.ground = true;
        (g.yaw, g.pitch) = (0., -0.5);
        g
    }
    /// Hold some keys for one step, and check that nothing the player sees jumps.
    fn step_on(g: &mut Game, keys: &[usize]) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        let (eye, at, v, leaping) = (g.eye(), g.b.p, g.b.v, g.pounce.is_some());
        g.tick(DT, &down);
        // Nothing gets farther in one step than its speed carries it.
        let far = (v.len() * DT + 0.07).max(0.2);
        assert!((g.eye() - eye).len() < far, "eyes jump {:?} at {v:?}", g.eye() - eye);
        assert!((g.b.p - at).len() < far, "body jumps {:?} at {v:?}", g.b.p - at);
        if leaping && g.pounce.is_some() {
            // Only a wall may stop it at once.
            let fine = |a: f32, b: f32| (a - b).abs() < PULL * DT + 0.05 || b == 0.;
            assert!(fine(v.0, g.b.v.0) && fine(v.2, g.b.v.2), "speed jumps {:?} {:?}", v, g.b.v);
        }
    }
    /// Walk with some keys until the feet have left the deck for `after` seconds, press,
    /// and watch the rest. Tells whether the first guard is dead.
    fn drop_with(g: &mut Game, keys: &[usize], after: f32) -> bool {
        for _ in 0..600 {
            step_on(g, keys);
            if g.plunge.aloft && g.poise.air >= after {
                break;
            }
        }
        assert!(!g.b.ground);
        g.attack(true);
        let keys: Vec<usize> = keys.iter().copied().filter(|&k| k != SPACE).collect();
        finish(g, &keys)
    }
    fn finish(g: &mut Game, keys: &[usize]) -> bool {
        for _ in 0..480 {
            step_on(g, if g.staged() { &[] } else { keys });
        }
        assert!(g.pounce.is_none() && g.plunge.armed.is_none() && g.b.ground, "{:?}", g.b);
        g.guards[0].hp <= 0
    }

    #[test]
    fn it_works_from_every_height_and_at_every_pace() {
        for up in [1.5, 3., 8.] {
            for (keys, gap) in [(&[W][..], 0.9), (&[W], 2.), (&[W, SHIFT], 1.2), (&[W, SHIFT], 2.5), (&[W, SHIFT], 3.5)] {
                for after in [0.03, 0.12] {
                    let mut g = ledge(up, gap);
                    assert!(drop_with(&mut g, keys, after), "{up} m, {keys:?}, {gap} m, {after} s");
                    assert_eq!(g.hp, 100.);
                    assert_eq!(g.msg, "DROP KILL");
                }
            }
        }
    }
    /// All over the place: whoever the player looks at in the air, within a few steps of
    /// the edge, is hit. Looking straight ahead is enough for those on the way.
    #[test]
    fn nobody_in_reach_gets_away() {
        for up in [1.5, 2., 2.5, 3., 4., 6., 8., 12.] {
            for keys in [&[W][..], &[W, SHIFT], &[W, SPACE], &[W, SHIFT, SPACE]] {
                for (x, gap) in [0., 0.8, 1.6].into_iter().flat_map(|x| [0.6, 1.2, 2., 3.].map(|gap| (x, gap))) {
                    for looking in [true, false] {
                        if !looking && (x > 0.8 || up < 2. && x > 0.) {
                            continue;
                        }
                        let mut g = ledge(up, gap);
                        g.guards[0].b.p.0 = x;
                        // Jump only at the edge.
                        let run: Vec<usize> = keys.iter().copied().filter(|&k| k != SPACE).collect();
                        while !g.plunge.aloft || g.poise.air < 0.1 {
                            let edge = g.b.p.2 < 0.3;
                            step_on(&mut g, if edge { keys } else { &run });
                        }
                        if looking {
                            let to = g.guards[0].b.p + Y - g.eye();
                            (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.unit().1.asin().max(-1.4));
                        }
                        g.attack(true);
                        for _ in 0..240 {
                            if g.guards[0].hp > 0 {
                                step_on(&mut g, &[W]);
                            }
                        }
                        assert!(g.guards[0].hp <= 0, "{up} m, {keys:?}, {x} m aside, {gap} m away, looking {looking}");
                    }
                }
            }
        }
    }
    #[test]
    fn a_press_may_come_early_or_late() {
        // On the last steps before the edge.
        for before in [0.05, 0.15, 0.24] {
            let mut g = ledge(3., 1.8);
            while g.b.p.2 > -0.31 + 5. * before {
                step_on(&mut g, &[W]);
            }
            g.attack(true);
            assert!(finish(&mut g, &[W]), "{before} s early");
        }
        // Just before the ground, and just after it.
        for up in [1.5, 3.] {
            for late in [-0.06, 0.02, 0.05, 0.10, 0.14] {
                let mut g = ledge(up, 1.6);
                let mut since = 0.;
                while since < late || !g.plunge.aloft && since == 0. || g.plunge.aloft && (late > 0. || g.b.p.1 > 0.5) {
                    step_on(&mut g, &[W]);
                    since += if g.b.p.1 < 0.01 { DT } else { 0. };
                }
                // Right beside them.
                g.guards[0].b.p = g.b.p.flat() + V(0.2, 0., -1.1);
                g.attack(true);
                assert!(finish(&mut g, &[]), "{up} m, {late} s late");
            }
        }
        // Half a second later it is an ordinary cut.
        let mut g = ledge(3., 30.);
        while g.plunge.down > 0.7 || g.plunge.down < 0.5 {
            step_on(&mut g, &[W]);
        }
        g.attack(true);
        assert!(g.finish.is_none() && g.slash > 0.);
    }
    #[test]
    fn jumps_slides_and_a_toggled_crouch_make_no_difference() {
        // Off the edge with a jump, and with a second one in midair.
        for double in [false, true] {
            let mut g = ledge(1.5, 3.);
            g.owned[Upgrade::AirStep as usize] = true;
            while g.b.p.2 > 0.2 {
                step_on(&mut g, &[W]);
            }
            if double {
                while !g.stepped {
                    step_on(&mut g, &[W, SPACE]);
                }
            }
            assert!(drop_with(&mut g, &[W, SPACE], 0.1), "{double}");
        }
        // Sliding over it.
        let mut g = ledge(3., 3.);
        g.b.p.2 = 6.;
        while g.b.p.2 > 1.5 {
            step_on(&mut g, &[W, SHIFT]);
        }
        step_on(&mut g, &[W, SHIFT, CTRL]);
        assert!(g.slide > 0.);
        assert!(drop_with(&mut g, &[W, SHIFT, CTRL], 0.05));
        // Sneaking over it.
        let mut g = ledge(3., 1.2);
        g.sneak = true;
        assert!(drop_with(&mut g, &[W], 0.1));
        assert!(g.sneak);
    }
    #[test]
    fn a_glitch_into_the_air_is_a_fall_like_any_other() {
        let mut g = ledge(3., 2.);
        g.w.truncate(1);
        g.b = body(V(0., 0., -9.));
        g.b.ground = true;
        g.yaw = std::f32::consts::PI;
        g.pitch = 0.45;
        step_on(&mut g, &[]);
        g.power(0);
        let mut down = [0; 512];
        down[0] = 0;
        g.tick(DT, &down);
        assert!(g.b.p.1 > 2. && !g.b.ground, "{:?}", g.b);
        g.guards[0].b.p = g.b.p.flat() + V(0.4, 0., 1.8);
        g.pitch = -0.6;
        for _ in 0..3 {
            step_on(&mut g, &[]);
        }
        g.attack(true);
        assert!(finish(&mut g, &[]));
    }
    #[test]
    fn letting_go_of_a_pipe_is_a_fall_too() {
        let r = &pipes::ROUTES[0];
        let mut g = ledge(3., 2.);
        g.w.truncate(1);
        g.b = body(r.hang(r.foot.1 + 3.6));
        g.climber.on = Some(0);
        (g.yaw, g.pitch) = (r.out.0.atan2(-r.out.2), -0.8);
        g.guards[0].b.p = g.b.p.flat() + r.out * 1.2;
        for _ in 0..30 {
            step_on(&mut g, &[]);
        }
        assert!(g.holding());
        for i in 0..20 {
            // Beginning to crouch lets go.
            step_on(&mut g, if i < 2 { &[CTRL] } else { &[] });
        }
        assert!(!g.holding() && g.aloft(), "{:?}", g.b);
        g.attack(true);
        assert!(finish(&mut g, &[]));
    }
    #[test]
    fn over_a_railing_and_down() {
        // The key goes down in the jump, or while the hands are on the railing.
        for vaulting in [false, true] {
            let mut g = ledge(3., 1.9);
            g.w.push(Block { kind: Kind::Rail, ..Block::new(V(0., 3.55, 0.05), V(4., 0.55, 0.03)) });
            let mut pressed = false;
            for _ in 0..200 {
                let keys = if g.staged() || g.pounce.is_some() { &[][..] } else { &[W, SPACE] };
                step_on(&mut g, keys);
                let now = if vaulting { g.mantle.is_some() } else { g.plunge.aloft && g.poise.air > 0.05 };
                if now && !pressed {
                    g.attack(true);
                    pressed = true;
                }
            }
            assert!(pressed && g.guards[0].hp <= 0, "{vaulting} {:?}", g.b);
        }
    }
    /// The left hand can still shoot, and Glitch, with the blade raised.
    #[test]
    fn a_raised_blade_leaves_the_other_hand_free() {
        let mut g = ledge(8., 30.);
        while !g.plunge.aloft || g.poise.air < 0.1 {
            step_on(&mut g, &[W]);
        }
        g.attack(true);
        step_on(&mut g, &[]);
        let spikes = g.ammo[0];
        g.cool = 0.;
        g.attack(false);
        step_on(&mut g, &[]);
        assert!(g.ammo[0] == spikes - 1 && g.plunge.armed == Some(true));
    }
    #[test]
    fn targets_may_walk_and_turn() {
        for way in [X * 1.9, Z * -1.9, Z * 1.6, X * -1.5 - Z] {
            let mut g = ledge(3.5, 2.5);
            while !g.plunge.aloft {
                step_on(&mut g, &[W]);
            }
            for _ in 0..12 {
                step_on(&mut g, &[W]);
            }
            g.attack(true);
            for _ in 0..200 {
                if g.finish.is_none() {
                    let a = g.beat as f32 * 0.05;
                    g.guards[0].b.v = way + Y * g.guards[0].b.v.1;
                    g.guards[0].face = V(a.sin(), 0., a.cos());
                }
                step_on(&mut g, &[]);
            }
            assert!(g.guards[0].hp <= 0, "{way:?}");
        }
    }
    #[test]
    fn of_two_people_the_one_in_view_is_hit() {
        for side in [-1., 1.] {
            let mut g = ledge(4., 2.);
            g.guards[0].b.p = V(side * 1.3, 0., -2.);
            g.guards[1].b.p = V(side * -1.3, 0., -2.);
            g.yaw = side * 0.45;
            g.pitch = -0.9;
            g.ammo[0] = 0;
            assert!(drop_with(&mut g, &[W], 0.1) && g.guards[1].hp > 0, "{side}");
        }
        // A bystander is only hit on purpose.
        let mut g = ledge(3., 1.6);
        g.guards[1].role = Role::Civilian;
        g.guards[1].b.p = V(0.9, 0., -1.2);
        g.ammo[0] = 0;
        assert!(drop_with(&mut g, &[W], 0.1) && g.guards[1].hp > 0);
    }
    /// In a crowd the one under the crosshair is hit, not the one who happens to stand
    /// closer to the fall. And nobody is, if only a bystander stands somewhere near.
    #[test]
    fn the_crosshair_decides_in_a_crowd() {
        for third in [false, true] {
            for role in [Role::Guard, Role::Civilian] {
                for up in [2.5, 4., 6.] {
                    let mut g = ledge(up, 2.);
                    g.third = third;
                    g.ammo[0] = 0;
                    g.guards.iter_mut().for_each(|b| b.role = role);
                    g.guards[1].b.p = V(-0.9, 0., -1.1);
                    g.guards[0].b.p = V(1., 0., -1.9);
                    while !g.plunge.aloft || g.poise.air < 0.1 {
                        step_on(&mut g, &[W]);
                    }
                    // Turn until the crosshair is on them, wherever the camera hangs.
                    for _ in 0..8 {
                        let to = g.guards[0].b.p + Y - g.camera();
                        (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.unit().1.asin().max(-1.4));
                    }
                    g.attack(true);
                    assert!(finish(&mut g, &[]) && g.guards[1].hp > 0, "{third} {role:?} {up}");
                }
            }
        }
        let mut g = ledge(4., 2.);
        g.guards.truncate(1);
        g.guards[0].role = Role::Civilian;
        g.guards[0].b.p = V(1.9, 0., -1.5);
        assert!(!drop_with(&mut g, &[W], 0.1) && g.pounce.is_none());
    }
    #[test]
    fn a_deck_protects_and_the_landing_is_a_cut() {
        let mut g = ledge(5., 2.);
        g.w.push(Block::new(V(0., 2.2, -3.), V(4., 0.05, 3.)));
        assert!(!drop_with(&mut g, &[W], 0.1));
        assert!(g.finish.is_none() && g.tally.kills == 0);
    }
    #[test]
    fn nobody_there_means_a_cut_across_the_ground() {
        let mut g = ledge(3., 20.);
        g.sounds.clear();
        drop_with(&mut g, &[W], 0.1);
        let at = |c: Cue| g.sounds.iter().position(|s| *s == c);
        assert!(at(Cue::Draw).is_some() && at(Cue::Draw) < at(Cue::Razor), "{:?}", g.sounds);
        // The one raised arm is not a second cut.
        assert_eq!(g.sounds.iter().filter(|s| **s == Cue::Razor).count(), 1);
        // From a hop on level ground nobody dies outright, but the cut reaches them.
        let mut g = ledge(3., 20.);
        g.b = body(V(0., 0., -6.));
        g.b.ground = true;
        g.guards[0].b.p = V(0., 0., -10.);
        g.guards[0].hp = 9;
        for i in 0..8 {
            step_on(&mut g, if i < 3 { &[W, SPACE] } else { &[W] });
        }
        g.attack(true);
        assert!(g.plunge.armed == Some(true) && g.pounce.is_none());
        assert!(!finish(&mut g, &[W]));
        assert!(g.guards[0].hp < 9 && g.finish.is_none());
    }
    #[test]
    fn armour_and_machines() {
        for role in [Role::Enforcer, Role::Warden] {
            let mut g = ledge(3., 1.8);
            g.guards[0].role = role;
            g.guards[0].hp = 6;
            g.guards[0].stun = 0.;
            g.cloak = 9.;
            drop_with(&mut g, &[W], 0.1);
            // The blade slips off, as in every drop on them.
            assert!(g.guards[0].hp == 4, "{role:?} {}", g.guards[0].hp);
        }
        for (role, up) in [(Role::Turret, 0.), (Role::Drone, 1.6)] {
            let mut g = ledge(4., 1.8);
            g.guards[0].role = role;
            g.guards[0].b.p.1 = up;
            g.cloak = 9.;
            assert!(drop_with(&mut g, &[W], 0.1), "{role:?}");
            assert_eq!(g.msg, "DESTROYED");
        }
        // Bare hands cannot put a machine to sleep.
        let mut g = ledge(4., 1.8);
        g.guards[0].role = Role::Turret;
        while !g.plunge.aloft || g.poise.air < 0.1 {
            step_on(&mut g, &[W]);
        }
        g.choke();
        assert!(g.pounce.is_none() && g.plunge.armed == Some(false));
        finish(&mut g, &[]);
        assert!(g.guards[0].up());
    }
    #[test]
    fn walls_and_railings_beside_them_do_not_matter() {
        // Close to a wall ahead, in a corner, behind a railing.
        let wall = Block::new(V(0., 4., -2.75), V(9., 4., 0.4));
        let side = Block::new(V(0.75, 4., -4.), V(0.4, 4., 4.));
        let rail = Block { kind: Kind::Rail, ..Block::new(V(0., 0.55, -1.55), V(4., 0.55, 0.03)) };
        for (blocks, up) in [(vec![wall], 3.), (vec![wall, side], 3.), (vec![rail], 3.), (vec![rail], 1.8), (vec![wall, side, rail], 8.)] {
            for keys in [&[W][..], &[W, SHIFT]] {
                let mut g = ledge(up, 2.);
                g.w.extend(&blocks);
                assert!(drop_with(&mut g, keys, 0.06), "{} blocks, {up} m, {keys:?}", blocks.len());
            }
        }
    }
    #[test]
    fn third_person_and_overclock_change_nothing() {
        for (third, slow) in [(true, 0.), (false, 9.), (true, 9.)] {
            let mut g = ledge(3., 2.);
            (g.third, g.slow) = (third, slow);
            assert!(drop_with(&mut g, &[W, SHIFT], 0.08), "{third} {slow}");
        }
    }
    #[test]
    fn bare_hands_put_them_to_sleep_out_of_any_fall() {
        for up in [1.5, 3., 8.] {
            let mut g = ledge(up, 1.8);
            while !g.plunge.aloft || g.poise.air < 0.08 {
                step_on(&mut g, &[W]);
            }
            g.choke();
            finish(&mut g, &[]);
            assert!(g.guards[0].sleep && g.guards[0].hp > 0, "{up}");
        }
    }
    /// A press in the very last moment of a jump finds both arms still down. They are swept
    /// along with the cut instead of being up there from one picture to the next.
    #[test]
    fn a_cut_just_before_the_landing_takes_the_arms_along_softly() {
        for late in [0.02, 0.06, 0.09] {
            let mut g = crate::tests::arena();
            g.guards.truncate(1);
            g.b = body(V(0., 1.2, 20.));
            while g.b.p.1 > -g.b.v.1 * late || g.b.v.1 > -2. {
                step_on(&mut g, &[]);
            }
            assert!(g.clasp() == 0. && !g.b.ground);
            g.attack(true);
            let (mut last, mut most) = (g.clasp(), 0f32);
            for i in 0..90 {
                step_on(&mut g, &[]);
                assert!((g.clasp() - last).abs() < 0.16, "{late} {i}: {last} {}", g.clasp());
                last = g.clasp();
                most = most.max(if i < 14 { last } else { 0. });
            }
            assert!(most > 0.95 && last == 0., "{late}: {most} {last}");
        }
    }
    /// The blade is up well before the impact, and is where the scene needs it.
    #[test]
    fn hands_are_ready_when_the_boots_hit() {
        let mut g = ledge(3., 1.8);
        while !g.plunge.aloft || g.poise.air < 0.1 {
            step_on(&mut g, &[W]);
        }
        g.attack(true);
        let mut last = g.clasp();
        while !g.staged() {
            step_on(&mut g, &[]);
            assert!((g.clasp() - last).abs() < 0.12);
            last = g.clasp();
        }
        assert!(last > 0.95);
    }
    /// From the press on the world pulls half as hard again, but nobody can feel a jump.
    #[test]
    fn a_leap_is_a_faster_fall_and_begins_softly() {
        for up in [3., 6., 10.] {
            let fall = |leap: bool| {
                let mut g = ledge(up, 1.8);
                while !g.plunge.aloft || g.poise.air < 0.05 {
                    step_on(&mut g, &[W]);
                }
                if leap {
                    g.attack(true);
                    assert!(g.pounce.is_some());
                }
                let (mut steps, mut pull) = (0, FALL);
                while g.b.p.1 > 1.36 && g.finish.is_none() {
                    let before = g.b.v.1;
                    step_on(&mut g, &[]);
                    if g.finish.is_none() {
                        let now = (before - g.b.v.1) / DT;
                        assert!((now - pull).abs() < 1.2, "{up} m: the pull goes from {pull} to {now}");
                        pull = now;
                    }
                    steps += 1;
                }
                (steps as f32 * DT, pull / FALL)
            };
            let ((slow, one), (fast, more)) = (fall(false), fall(true));
            assert!((one - 1.).abs() < 0.01 && (1.35..1.6).contains(&more), "{up} m: {one} {more}");
            assert!(fast < slow * 0.9, "{up} m: {slow} s became {fast} s");
        }
    }
    /// The blow: for 40 to 60 ms the picture stands still, then it runs on at full speed.
    #[test]
    fn the_world_stands_still_for_a_moment_at_the_impact() {
        for (up, lethal) in [(2., true), (4., true), (9., true), (4., false)] {
            let mut g = ledge(up, 1.8);
            while !g.plunge.aloft || g.poise.air < 0.08 {
                step_on(&mut g, &[W]);
            }
            if lethal { g.attack(true) } else { g.choke() }
            while g.finish.is_none() {
                step_on(&mut g, &[]);
            }
            let (mut still, mut clock, mut eye) = (0, g.clock, g.eye());
            loop {
                step_on(&mut g, &[]);
                if (g.eye() - eye).len() > 0.004 {
                    break;
                }
                still += 1;
                (clock, eye) = (g.clock, g.eye());
            }
            let ms = still as f32 * DT * 1000.;
            assert!((40. ..=60.).contains(&ms), "{up} m: still for {ms} ms");
            assert!(g.clock - clock > DT * 0.99, "{up} m: and then time goes on as always");
        }
    }
    /// If they get away in the last moment, the harder fall does not hurt more than usual.
    #[test]
    fn a_leap_that_hits_nobody_hurts_no_more_than_a_fall() {
        let mut g = ledge(8.8, 1.8);
        while !g.plunge.aloft || g.poise.air < 0.08 {
            step_on(&mut g, &[W]);
        }
        g.attack(true);
        while g.b.p.1 > 2.5 {
            step_on(&mut g, &[]);
        }
        g.guards[0].b.p = V(20., 0., -20.);
        for _ in 0..120 {
            step_on(&mut g, &[]);
        }
        assert!(g.b.ground && g.hp == 100. && g.plunge.haste == 0., "{}", g.hp);
    }
    /// From the press to the end the camera moves like one thing: neither its speed nor the
    /// turning of the view changes at once. Except for the blow, and the floor.
    #[test]
    fn no_jerk_except_where_something_hits() {
        for (up, keys, gap, after) in [(1.5, &[W][..], 1.4, 0.08), (3., &[W], 1.7, 0.12), (3.5, &[W, SHIFT], 3.2, 0.05), (8., &[W], 2.5, 0.1)] {
            let mut g = ledge(up, gap);
            while !g.plunge.aloft || g.poise.air < after {
                step_on(&mut g, keys);
            }
            // What the blow does to the head comes on top of that, see headwork.rs.
            g.nodding = 0.;
            let mut last = g.sight();
            step_on(&mut g, keys);
            let mut speed = (g.sight().0 - last.0) * (1. / DT);
            let mut turn = (g.sight().2 - last.2) * (1. / DT);
            last = g.sight();
            g.attack(true);
            while g.finish.is_none_or(|f| f.t < 0.45) {
                let struck = g.finish.is_none();
                step_on(&mut g, keys);
                let now = g.sight();
                let (v, r) = ((now.0 - last.0) * (1. / DT), (now.2 - last.2) * (1. / DT));
                let since = g.finish.map(|f| f.since);
                // The step in which it hits, and those in which time stops and goes on.
                let blow = struck && since.is_some() || since.is_some_and(|s| s < DT * 2.5 || (s - finisher::STOP).abs() < DT * 2.);
                // Knees and arms take up the crash on the floor, within a few pictures.
                let floor = g.finish.is_some_and(|f| (f.t - f.down()).abs() < 0.08);
                if !blow {
                    assert!((v - speed).len() < if floor { 2.2 } else { 1.6 }, "{up} m, {since:?}: {speed:?} {v:?}");
                    assert!((r - turn).abs() < 1.1, "{up} m, {since:?}: {turn} {r}");
                }
                (last, speed, turn) = (now, v, r);
            }
        }
    }
    /// Somebody straight behind the player: the view comes round at a pace the eye can
    /// follow, never the long way, and the leap takes as long as one straight ahead.
    #[test]
    fn a_leap_at_somebody_behind_swings_the_view_round_without_a_whirl_and_without_delay() {
        for lethal in [true, false] {
            for up in [2.8, 4.5, 8.] {
                let mut usual = 0.;
                for behind in [0., 1.6, 2.4, -2.4, 3.1, -3.1] {
                    let mut g = ledge(up, 2.);
                    g.nodding = 0.;
                    g.w.truncate(1);
                    g.guards.truncate(1);
                    g.guards[0].b.p = V(0., 0., -20.);
                    g.b.p = V(0., up, -18.5);
                    g.b.ground = false;
                    (g.yaw, g.pitch) = (behind, -0.5);
                    step_on(&mut g, &[]);
                    g.pounce = Some((0, lethal));
                    (g.leap, g.plunge.turning) = (0., O);
                    let (mut took, mut fastest, mut swung) = (0., 0f32, 0.);
                    while g.finish.is_none() {
                        let was = (g.yaw, g.pitch);
                        step_on(&mut g, &[]);
                        let turn = V(poise::wrap(g.yaw - was.0), g.pitch - was.1, 0.);
                        fastest = fastest.max(turn.len() / DT);
                        swung += turn.0;
                        took += DT;
                        assert!(took < 2., "never arrived from {up} m, {behind}");
                    }
                    if behind == 0. {
                        usual = took;
                    }
                    assert!((took - usual).abs() < 0.05, "{up} m, {behind}: {took} s, straight ahead {usual} s");
                    assert!(fastest < 7.5, "{up} m, {behind}: {} degrees a second", fastest.to_degrees());
                    assert!(swung.abs() < 3.4 && swung * behind <= 0.01, "{up} m, {behind}: {swung}");
                }
            }
        }
    }
}

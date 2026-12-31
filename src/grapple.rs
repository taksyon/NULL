//! The line of the launcher, round GRAPPLE: a claw that flies, bites, and pulls.
//!
//! The claw takes its time, although not much: 70 metres per second. What happens
//! then depends on what it meets, and [`Game::prospect`] says so before the shot, by
//! the same rules, for the sign beside the crosshair.
//!
//! * Something that stays where it is pulls the player there. A wall with an edge
//!   within reach is climbed in one go: up, over, and out onto the roof. Under a
//!   ceiling or at a bare wall the player hangs, and can swing, climb and leap.
//! * Whoever is light loses their footing and comes along the floor. The heavy ones
//!   stay, and the player goes to them.
//! * Crates slide, small things fly into the hand, grilles and cameras come off.
//! * Nothing in reach: the claw falls, and holds on to what it lands on (stray.rs). If
//!   there is nothing either, it comes back, and so does the round.
//!
//! JUMP lets go and keeps the speed, CROUCH only lets go. The line gives up by itself
//! as soon as the player gets no closer. Nothing here waits for a picture or a sound.
use super::*;
use crate::audio::Winding;
use crate::stray::Stray;

/// Metres of line, and how fast the claw flies.
pub const LINE: f32 = 32.;
pub const PACE: f32 = 70.;
/// Closer than this there is nothing to pull.
pub const CLOSE: f32 = 1.7;
/// The motor: metres per second, and how fast it gets there. For a moment it only
/// takes up the slack.
pub const TOP: f32 = 19.;
const FORCE: f32 = 42.;
const BRAKE: f32 = 45.;
const SLACK: f32 = 0.07;
/// Sideways speed that the keys add on the way.
const STEER: f32 = 5.;
/// An edge at most this far above the claw is one to climb over.
const OVER: f32 = 2.6;
/// Seconds without getting closer until the line gives up, and the longest pull.
const SNAG: f32 = 0.24;
const LONGEST: f32 = 4.5;
/// How fast people, crates and small things come.
const DRAGS: f32 = 10.5;
const SLIDES: f32 = 8.5;
const HANDS: f32 = 17.;
/// How far in front of the player somebody comes to a stop, and a crate does.
const FEET: f32 = 1.6;
const EDGE: f32 = 1.95;
/// Hanging: metres per second up and down the line.
const CLIMBS: f32 = 3.2;
/// Marks of the claw that are remembered.
const MARKS: usize = 24;

data! {
    /// What the line is doing.
    #[derive(Default)]
    enum Phase {
        #[default] Idle,
        /// The claw is on its way.
        Flight,
        /// The player is.
        Pull,
        /// Hanging on it.
        Hang,
        /// Somebody or something else is.
        Fetch,
        /// It winds back in.
        Back,
        /// The claw has missed and falls (stray.rs).
        Fall,
    }
}
data! {
    /// What the claw has got hold of, or would.
    #[derive(Default)]
    enum Catch {
        #[default] Nothing,
        /// A part of the world, and somebody too heavy to come.
        Solid, Heavy,
        /// Somebody on their feet, and somebody who is not.
        Person, Body,
        Crate, Loot,
        /// These two come off the wall.
        Camera, Grille,
    }
}
data! {
    /// What the claw bit into, for the ears and the sparks.
    enum Stuff { Metal, Stone, Wood, Soft }
}
data! {
    /// An edge to climb over: where it is, how far in front of it the way up is free, and
    /// whether one has to duck up there.
    #[derive(Copy, Debug)]
    struct Edge {
        at: V,
        gap: f32,
        tight: bool,
    }
}
data! {
    #[derive(Debug, Default)]
    struct Grapple {
        phase: Phase,
        /// Seconds in this phase, and since the line went taut.
        t: f32,
        taut: f32,
        /// The claw, the way it flies, and metres of line that have run out.
        tip: V,
        way: V,
        out: f32,
        /// What it is after or has caught, and its number in the list it belongs to.
        what: Catch,
        index: usize,
        /// The surface it holds on to, and where the claw is as seen from the middle of
        /// that solid. Doors, lifts and hanging loads move.
        normal: V,
        held: V,
        /// Where the feet are going, as seen from the claw. With `over` they go across an
        /// edge there, and `above` is true once they are higher than it.
        seat: V,
        over: Option<Edge>,
        above: bool,
        /// Metres per second at which the line runs now, and how hard it pulls, 0..1.
        speed: f32,
        load: f32,
        /// The least distance so far, and seconds without getting any closer.
        best: f32,
        stuck: f32,
        /// Length of the line while hanging, and seconds with both feet on something.
        long: f32,
        stood: f32,
        /// The round goes back into the drum when the claw is home.
        spare: bool,
        /// Seconds since letting go in midair. The speed lasts for a while.
        free: f32,
        /// How much the left arm follows the line, and how fast it feels. Both glide, 0..1,
        /// and only the picture looks at them.
        arm: f32,
        rush: f32,
        /// Where the player was after the last step. A leap means a Glitch or the like.
        last: V,
        /// How it falls after a miss, and where the line is bent since then.
        stray: Stray,
        /// Where it has bitten: place and the way the surface looks.
        marks: Vec<(V, V)>,
    }
}
impl Grapple {
    /// Is the launcher busy with the line?
    pub fn out(&self) -> bool {
        self.phase != Phase::Idle
    }
    /// Does the line carry the player?
    pub fn pulls(&self) -> bool {
        matches!(self.phase, Phase::Pull | Phase::Hang)
    }
    /// How much of the keys counts in midair, if the line has a say in it.
    pub fn drift(&self) -> Option<f32> {
        match self.phase {
            Phase::Pull | Phase::Hang => Some(0.),
            _ => (self.free > 0.).then_some(1.2),
        }
    }
    pub fn turn(&mut self, phase: Phase) {
        (self.phase, self.t, self.stuck, self.best) = (phase, 0., 0., 999.);
    }
}

/// What a shot with the line would do right now.
#[derive(Clone, Copy, Debug)]
pub struct Prospect {
    pub what: Catch,
    pub index: usize,
    pub at: V,
    pub normal: V,
    /// Metres from the eye.
    pub far: f32,
    /// A pane is in the way and will not be afterwards.
    pub glass: bool,
    /// The edge that the pull leads across.
    pub over: Option<Edge>,
    /// Under a ceiling: there is enough air below it to hang in.
    pub hangs: bool,
    /// It misses, and this is where the claw falls (stray.rs).
    pub falls: bool,
    /// Why it would hold nothing.
    pub why: &'static str,
}
impl Prospect {
    /// Will something come of it?
    pub fn good(&self) -> bool {
        self.what != Catch::Nothing
    }
    /// Two or three words for the sign beside the crosshair.
    pub fn words(&self) -> &'static str {
        match self.what {
            Catch::Nothing => self.why,
            Catch::Solid if self.over.is_some() => "PULL OVER THE EDGE",
            Catch::Solid if self.hangs => "PULL UP AND HANG",
            Catch::Solid => "PULL ME THERE",
            Catch::Heavy => "TOO HEAVY   /   PULL ME THERE",
            Catch::Person => "PULL OFF THEIR FEET",
            Catch::Body => "DRAG OVER HERE",
            Catch::Crate => "FETCH CRATE",
            Catch::Loot => "FETCH",
            Catch::Camera | Catch::Grille => "TEAR OFF",
        }
    }
}

/// What a solid is made of, as far as a claw can tell.
pub fn stuff(kind: Kind) -> Stuff {
    use Kind::*;
    match kind {
        Wood | Desk | Seat | Bed | Stall | Fitting | Planter => Stuff::Wood,
        Carpet => Stuff::Soft,
        k if arc::metal(k) => Stuff::Metal,
        Machine | Core => Stuff::Metal,
        _ => Stuff::Stone,
    }
}
/// Too heavy to be pulled off their feet.
pub fn heavy(g: &Guard) -> bool {
    g.boss || matches!(g.role, Role::Enforcer | Role::Turret | Role::Warden | Role::Protector | Role::Hunter)
}

impl Game {
    /// Where the line ends on the player's side, for the rules: the left shoulder's height
    /// in the middle of the body. The picture lets it start at the launcher.
    pub fn reel_in(&self) -> V {
        self.b.p + Y * (1.3 - 0.5 * self.low)
    }

    // --- before the shot ----------------------------------------------------

    /// What the crosshair is on, as the claw would see it.
    pub fn prospect(&self) -> Prospect {
        let (e, d, w) = (self.eye(), self.shot(), self.scene());
        let p = self.seek(e, d, &w);
        // Nothing there that it could hold on to: then it falls, and what is below counts.
        if !self.would_fall(&p) {
            return p;
        }
        self.foresee(e, d, p.far, (p.far <= LINE).then_some(p.normal), &w).unwrap_or_else(|why| Prospect { why, ..p })
    }
    /// The same without a look at where a claw falls that has missed.
    pub fn at_once(&self) -> Prospect {
        self.seek(self.eye(), self.shot(), &self.scene())
    }
    pub fn would_fall(&self, p: &Prospect) -> bool {
        !p.good() && p.far >= CLOSE && p.why != "TOO CLOSE"
    }
    fn seek(&self, e: V, d: V, w: &[Block]) -> Prospect {
        let none = |why, far| Prospect { what: Catch::Nothing, index: 0, at: e + d * far, normal: d * -1., far, glass: false, over: None, hangs: false, falls: false, why };
        let (mut far, mut block) = (999f32, None);
        let mut pane = 999f32;
        for (i, b) in w.iter().enumerate() {
            let t = b.ray(e, d);
            if b.kind == Kind::Glass {
                pane = pane.min(t);
            } else if t < far {
                (far, block) = (t, Some(i));
            }
        }
        let glass = pane < far;
        let mut who = None;
        for i in 0..self.guards.len() {
            if self.guards[i].dormant || self.carry == Some(i) {
                continue;
            }
            let t = self.figure(i).ray(e, d);
            if t < far {
                (far, who) = (t, Some(i));
            }
        }
        // Small things need not be hit exactly: a card through the bars, a crystal on a ledge.
        let along = |p: V| (p - e).dot(d);
        let small = |p: V, wide: f32| along(p) > 0.6 && along(p) < (far + 0.6).min(LINE) && (e + d * along(p) - p).len() < wide;
        let loot = (0..self.loot.len())
            .filter(|&i| small(self.loot[i].p + Y * 0.3, 0.45))
            .min_by(|a, b| along(self.loot[*a].p).total_cmp(&along(self.loot[*b].p)));
        let find = |what, index, at: V, normal| Prospect { what, index, at, normal, far: (at - e).len(), glass: pane < (at - e).len(), over: None, hangs: false, falls: false, why: "" };
        if let Some(i) = loot {
            return find(Catch::Loot, i, self.loot[i].p + Y * 0.12, Y);
        }
        let camera = (0..self.cams.len()).find(|&i| !self.cams[i].dead && small(self.cams[i].p, 0.22));
        if let Some(i) = camera {
            return find(Catch::Camera, i, self.cams[i].p, d * -1.);
        }
        if far > LINE {
            return none("NOTHING IN REACH", far.min(99.));
        }
        let at = e + d * far;
        if let Some(i) = who {
            let g = &self.guards[i];
            let what = match g.up() {
                false => Catch::Body,
                true if heavy(g) => Catch::Heavy,
                true => Catch::Person,
            };
            return Prospect { glass, ..find(what, i, at, d * -1.) };
        }
        let Some(i) = block else { return none("NOTHING IN REACH", 99.) };
        let normal = w[i].face(at, d);
        if let Some(k) = i.checked_sub(self.w.len()) {
            // Nobody can fetch what they stand on.
            if (bounds(self.boxes[k].p, BOX).top() - self.b.p.1).abs() < 0.1 && (self.boxes[k].p - self.b.p).flat().len() < 1. {
                return none("TOO CLOSE", far);
            }
            return find(Catch::Crate, k, at, normal);
        }
        match w[i].kind {
            Kind::City => Prospect { normal, ..none("NOTHING TO HOLD ON TO", far) },
            Kind::Vent => find(Catch::Grille, i, at, normal),
            _ if far < CLOSE => none("TOO CLOSE", far),
            _ => Prospect { over: self.edge_above(i, at, normal, w), hangs: normal.1 < -0.5 && below(w, at - Y * 0.05, 3.6) > 3.5, ..find(Catch::Solid, i, at, normal) },
        }
    }
    /// The edge above a place on a wall, if it is within reach and there is room up there and
    /// on the way.
    pub fn edge_above(&self, i: usize, at: V, n: V, w: &[Block]) -> Option<Edge> {
        if n.1.abs() > 0.5 {
            return None;
        }
        let near: Vec<Block> = near(w, at, V(1.5, 0., 1.5), 5.);
        let free = |zone: Block| !near.iter().any(|b| b.overlaps(zone));
        let inside = at - n * 0.5;
        let mut top = w[i].top();
        // Copings, gutters and railings on top of it.
        for _ in 0..6 {
            if top - at.1 > OVER {
                return None;
            }
            let body = |size: V| bounds(V(inside.0, top + 0.03, inside.2), size);
            let Some(b) = near.iter().find(|b| b.overlaps(body(LOW))) else {
                // On the other side there must be something to stand on, and not far down.
                if below(w, V(inside.0, top + 0.1, inside.2), 2.4) >= 2.4 {
                    return None;
                }
                let at = V(at.0, top, at.2);
                // Up there the player crosses the edge standing, or else ducking. Below, eaves
                // may stick out: then the way up leads around them.
                let tight = !free(body(HUMAN));
                let size = if tight { LOW } else { HUMAN };
                let gap = [0.40, 0.65, 0.95, 1.35].into_iter().find(|out| {
                    let (low, high) = (top - 1.2, top + 0.25 + 2. * size.1);
                    let shaft = Block { p: at + n * *out + Y * ((low + high) * 0.5 - top), h: V(size.0, (high - low) * 0.5, size.2), kind: Kind::Body };
                    let across = Block { p: at + n * (*out * 0.5) + Y * (0.06 + size.1), h: size + n.abs() * (*out * 0.5), kind: Kind::Body };
                    free(shaft) && free(across)
                })?;
                return Some(Edge { at, gap, tight });
            };
            if b.top() <= top + 0.001 {
                return None;
            }
            top = b.top();
        }
        None
    }

    // --- the shot -----------------------------------------------------------

    /// FIRE with the grapple chosen.
    pub fn cast_line(&mut self) {
        if self.grapple.out() || self.remote.is_some() {
            return;
        }
        if self.ammo[HOOK] <= 0 {
            self.say("EMPTY   /   [NEXT ROUND] TO CYCLE");
            self.poise.clicks();
            return;
        }
        self.ammo[HOOK] -= 1;
        self.tally.casts[5] += 1;
        self.poise.fires();
        self.poise.drum += 1.;
        self.cool = if self.has(Upgrade::Cycle) { 0.28 } else { 0.55 };
        self.block = false;
        let (e, d) = (self.eye(), self.shot());
        // Compressed air, not powder: quieter than a round.
        self.noise.push((e, if self.has(Upgrade::Suppressor) { 4. } else { 8. }));
        if self.cloak > 0. && !self.has(Upgrade::VeilStrike) {
            self.cloak = self.cloak.min(0.6);
        }
        self.sounds.push(Cue::Cast);
        let p = self.seek(e, d, &self.scene());
        let g = &mut self.grapple;
        g.turn(Phase::Flight);
        (g.tip, g.way, g.out, g.speed, g.load, g.free) = (e + d * 0.25, d, 0.25, PACE, 0., 0.);
        (g.what, g.index, g.spare, g.taut, g.last) = (p.what, p.index, false, 9., self.b.p);
        g.stray = Stray::default();
    }
    /// The place on what the claw is after. People walk on while it flies.
    fn after_what(&self) -> Option<V> {
        let g = &self.grapple;
        let i = g.index;
        match g.what {
            Catch::Person | Catch::Body | Catch::Heavy => self.guards.get(i).map(|b| match self.limp(i) {
                Some(l) => l.joints.core(),
                None if !b.up() => b.b.p + Y * 0.2,
                None => b.b.p + Y * (b.size().1 * if b.machine() { 1. } else { 1.45 }),
            }),
            Catch::Crate => self.boxes.get(i).map(|b| b.p + Y * BOX.1),
            Catch::Loot => self.loot.get(i).map(|l| l.p + Y * 0.12),
            Catch::Camera => self.cams.get(i).map(|c| c.p),
            _ => None,
        }
    }

    // --- every step ---------------------------------------------------------

    /// The line, part of `walk`. `f` is ahead, `wish` where the keys want to go; `leaps` and
    /// `drops` are JUMP and CROUCH, pressed just now.
    pub fn grappling(&mut self, dt: f32, f: V, wish: V, (leaps, drops): (bool, bool), w: &[Block]) {
        let ours = self.b.p;
        let jumped = (ours - self.grapple.last).len() > 1.6 + self.b.v.len() * dt * 3.;
        let g = &mut self.grapple;
        g.last = ours;
        g.free = (g.free - dt).max(0.);
        // The arm is up at once and comes down in its own time.
        let (arm, pace) = if matches!(g.phase, Phase::Idle | Phase::Back) { (0., if g.out() { 3. } else { 7. }) } else { (1., 16.) };
        g.arm += (arm - g.arm) * (1. - (-pace * dt).exp());
        if g.arm < 0.002 && arm == 0. {
            g.arm = 0.;
        }
        let rush = if g.phase == Phase::Pull || g.free > 0.6 { ((self.b.v.len() - 5.) / (TOP - 5.)).clamp(0., 1.) } else { 0. };
        g.rush += (rush - g.rush) * (1. - (-if rush > g.rush { 9. } else { 5. } * dt).exp());
        if self.b.ground {
            g.free = 0.;
        }
        if !g.out() {
            return;
        }
        g.t += dt;
        g.taut += dt;
        // Somewhere else all of a sudden: nobody pulls a line through a Glitch.
        let elsewhere = jumped || self.remote.is_some();
        let busy = self.line_busy();
        let g = &self.grapple;
        if g.pulls() && (elsewhere || busy) || elsewhere && matches!(g.phase, Phase::Fetch | Phase::Fall) {
            self.wind_in(g.phase == Phase::Fall);
        }
        match self.grapple.phase {
            Phase::Idle => {}
            Phase::Flight => self.claw_flies(dt, w),
            Phase::Pull => self.pulled(dt, wish, (leaps, drops), w),
            Phase::Hang => self.hanging(dt, f, wish, (leaps, drops), w),
            Phase::Fetch => self.fetching(dt, w),
            Phase::Fall => self.claw_falls(dt, drops, w),
            Phase::Back => {
                let home = self.reel_in();
                let g = &mut self.grapple;
                g.speed = (g.speed + 160. * dt).clamp(18., 60.);
                g.load = 0.;
                // Back over the corners that it lies on.
                if g.stray.bends.last().is_some_and(|b| (b.at - g.tip).len() < 0.2 + g.speed * dt) {
                    g.tip = g.stray.bends.pop().unwrap().at;
                }
                let d = g.stray.bends.last().map_or(home, |b| b.at) - g.tip;
                g.out = d.len();
                if g.stray.bends.is_empty() && d.len() < 0.35 + g.speed * dt || g.t > 1.4 {
                    self.stow();
                } else {
                    (g.way, g.tip) = (d.unit(), g.tip + d.unit() * (g.speed * dt));
                }
            }
        }
    }
    /// What the winch on the wrist is heard doing (audio/winch.rs).
    pub fn winch_runs(&self) -> Option<Winding> {
        let g = &self.grapple;
        g.out().then(|| Winding { speed: g.speed, load: g.load, motor: g.phase != Phase::Flight && (g.phase != Phase::Fall || g.stray.lies > 0.) })
    }
    /// Both arms are needed, or somebody else decides where the player goes.
    pub fn line_busy(&self) -> bool {
        self.carry.is_some() || self.grab.is_some() || self.pounce.is_some() || self.haul.is_some() || self.staged() || self.slays()
    }
    /// The claw is back in the launcher.
    fn stow(&mut self) {
        let g = &mut self.grapple;
        if g.spare {
            self.ammo[HOOK] += 1;
        }
        (g.phase, g.spare, g.what, g.speed, g.out) = (Phase::Idle, false, Catch::Nothing, 0., 0.);
        g.load = 0.;
        g.stray = Stray::default();
        self.sounds.push(Cue::Latch);
    }
    /// At once and without a sound: death, or the player is put somewhere else.
    pub fn drop_line(&mut self) {
        let g = &mut self.grapple;
        if g.out() && g.spare {
            self.ammo[HOOK] += 1;
        }
        *g = Grapple { marks: std::mem::take(&mut g.marks), last: self.b.p, arm: g.arm, rush: g.rush, ..Grapple::default() };
    }
    /// What the line does to the head: a jerk towards the claw at the first tug, and a tilt
    /// into the curve while it pulls. Added up in headwork.rs.
    pub fn nod_line(&self) -> headwork::Nod {
        use headwork::Nod;
        let l = &self.grapple;
        if l.arm <= 0. && l.rush <= 0. {
            return Nod::NONE;
        }
        let (d, r) = (self.dir(), self.right());
        let up = V(r.1 * d.2 - r.2 * d.1, r.2 * d.0 - r.0 * d.2, r.0 * d.1 - r.1 * d.0);
        let mut n = Nod::NONE;
        if matches!(l.phase, Phase::Pull | Phase::Hang | Phase::Fetch | Phase::Fall) {
            let way = (l.hold() - self.eye()).unit();
            // The left shoulder goes first, and the head swings back once.
            let t = l.taut;
            let k = (t / 0.03).min(1.) * (-t * 8.).exp() * (t * 17.).cos() * if l.phase == Phase::Fall { 0.45 } else { 1. };
            n.shift = V(way.dot(r), way.dot(up), way.dot(d)) * (0.045 * k);
            n.roll = -0.030 * k;
            n.turn = -0.010 * k;
        }
        // Like a passenger in a curve, and with the wind in the face.
        let aside = self.b.v.dot(r) / TOP;
        let t = self.poise.clock * std::f32::consts::TAU;
        n.roll += (0.055 * aside - 0.018) * l.rush;
        n.shift = n.shift + V((t * 5.3).sin(), (t * 7.1).sin(), 0.) * (0.0022 * l.rush);
        if l.phase == Phase::Hang {
            n.roll -= 0.035 * (self.b.v.dot(r) / 3.).clamp(-1., 1.) * l.arm;
        }
        n
    }
    /// Let go of whatever it is. With `spare` the shot costs nothing.
    pub fn wind_in(&mut self, spare: bool) {
        let g = &mut self.grapple;
        g.spare |= spare;
        g.speed = 6.;
        g.turn(Phase::Back);
        self.sounds.push(Cue::Unhook(g.tip));
    }

    fn claw_flies(&mut self, dt: f32, w: &[Block]) {
        let prey = self.after_what();
        let g = &mut self.grapple;
        // It follows whoever it was aimed at. In a few hundredths of a second nobody gets
        // far, and a shot that was right when it was fired should be right when it arrives.
        if let Some(p) = prey {
            let to = p - g.tip;
            if to.unit().dot(g.way) > 0.8 {
                g.way = to.unit();
            }
        }
        let (tip, way, reach, what, index) = (g.tip, g.way, PACE * dt, g.what, g.index);
        // Panes on the way break. They are gone from `self.w` before the claw arrives.
        for i in 0..self.w.len() {
            if self.w[i].kind == Kind::Glass && self.w[i].ray(tip, way) <= reach {
                let at = tip + way * self.w[i].ray(tip, way);
                self.shatter(i, shards::Blow::new(at, way * 11., 0.10));
            }
        }
        let ahead = w
            .iter()
            .enumerate()
            .filter(|(_, b)| b.kind != Kind::Glass)
            .map(|(i, b)| (b.ray(tip, way), i))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let solid = ahead.filter(|s| s.0 <= reach);
        let person = (0..self.guards.len())
            .filter(|&i| !self.guards[i].dormant && self.carry != Some(i))
            .map(|i| (self.figure(i).ray(tip, way), i))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|p| p.0 <= reach && solid.is_none_or(|s| p.0 < s.0));
        // Small things: close enough, or right behind the bars that stopped it.
        if let (Catch::Loot | Catch::Camera, Some(p)) = (what, prey) {
            if (p - tip).len() <= reach + if solid.is_some() { 0.6 } else { 0. } && person.is_none() {
                return self.bite(p, what, index, w);
            }
        }
        if let Some((t, i)) = person {
            let b = &self.guards[i];
            let what = match b.up() {
                false => Catch::Body,
                true if heavy(b) => Catch::Heavy,
                true => Catch::Person,
            };
            return self.bite(tip + way * t, what, i, w);
        }
        if let Some((t, i)) = solid {
            let at = tip + way * t;
            self.grapple.normal = w[i].face(at, way);
            self.grapple.out += t;
            return match i.checked_sub(self.w.len()) {
                Some(k) => self.bite(at, Catch::Crate, k, w),
                None if w[i].kind == Kind::Vent => self.bite(at, Catch::Grille, i, w),
                None if w[i].kind == Kind::City => {
                    // Too smooth. It rebounds, and falls.
                    let n = self.grapple.normal;
                    self.sounds.push(Cue::Clatter(at, stuff(w[i].kind), 1.));
                    self.sparks_fly(at, n, stuff(w[i].kind));
                    self.noise.push((at, 6.));
                    self.grapple.tip = at + n * 0.012;
                    self.goes_astray(Some(n))
                }
                None if self.grapple.out < CLOSE => self.bite(at, Catch::Nothing, i, w),
                None => self.bite(at, Catch::Solid, i, w),
            };
        }
        let g = &mut self.grapple;
        (g.tip, g.out) = (tip + way * reach, g.out + reach);
        // Whatever it was meant for, there is nothing left ahead.
        let next = if g.what == Catch::Nothing { ahead.map_or(999., |a| a.0 - reach) } else { 0. };
        if Stray::begins(g.out, next) {
            self.goes_astray(None);
        }
    }

    /// The claw closes on something.
    pub fn bite(&mut self, at: V, what: Catch, i: usize, w: &[Block]) {
        let way = self.grapple.way;
        {
            let g = &mut self.grapple;
            (g.tip, g.what, g.index, g.taut) = (at, what, i, 0.);
            (g.over, g.above, g.load) = (None, false, 1.);
        }
        let n = self.grapple.normal;
        match what {
            Catch::Nothing => {
                self.sounds.push(Cue::Bite(at, stuff(w[i].kind)));
                self.sparks_fly(at, n, stuff(w[i].kind));
                self.noise.push((at, 5.));
                self.say("TOO CLOSE");
                return self.wind_in(true);
            }
            Catch::Solid => {
                let made = stuff(w[i].kind);
                self.sounds.push(Cue::Bite(at, made));
                self.sounds.push(Cue::Taut);
                self.noise.push((at, if made == Stuff::Metal { 8. } else { 6. }));
                self.sparks_fly(at, n, made);
                self.crack_lamp(at);
                self.jolt(at, 0.3);
                self.startle(at, 0.3);
                let marks = &mut self.grapple.marks;
                if marks.len() >= MARKS {
                    marks.remove(0);
                }
                marks.push((at, n));
                // A load on a cable swings towards whoever tugs at it.
                self.buffet(at, 0., |_| way * -4.);
                self.grapple.held = at - self.w[i].p;
                self.grapple.over = self.edge_above(i, at, n, w);
                // Where the feet end up: on a floor, or below the claw, with the hands at it,
                // but never inside whatever is down there.
                self.grapple.seat = if n.1 > 0.5 {
                    Y * 0.25
                } else if n.1 < -0.5 {
                    Y * -2.2
                } else {
                    let out = n * 0.4;
                    out - Y * (below(w, at + out, 2.1).min(2.1) - 0.05)
                };
            }
            Catch::Heavy => {
                self.sounds.push(Cue::Bite(at, if self.guards[i].machine() { Stuff::Metal } else { Stuff::Soft }));
                self.sounds.push(Cue::Taut);
                self.noise.push((at, 7.));
                let from = self.b.p;
                let g = &mut self.guards[i];
                if g.hostile() && !g.freed {
                    (g.known, g.focus, g.attention) = (from, from + Y, 4.);
                    g.alert = 1.;
                }
                g.stun = g.stun.max(0.7);
                if !g.machine() {
                    g.motion.set(Act::Stagger);
                }
                self.menace = 8.;
                self.say("TOO HEAVY   /   PULLED TO THEM");
            }
            Catch::Person | Catch::Body => {
                self.sounds.push(Cue::Bite(at, if self.guards[i].machine() { Stuff::Metal } else { Stuff::Soft }));
                self.sounds.push(Cue::Taut);
                self.hook_person(i, way * -1.);
            }
            Catch::Crate => {
                self.sounds.push(Cue::Bite(at, Stuff::Wood));
                self.sounds.push(Cue::Taut);
                self.noise.push((at, 6.));
                self.sparks_fly(at, n, Stuff::Wood);
                self.boxes[i].v = self.boxes[i].v + Y * 2.2;
                self.boxes[i].ground = false;
            }
            Catch::Loot => self.sounds.push(Cue::Bite(at, Stuff::Metal)),
            Catch::Camera => {
                self.cams[i].dead = true;
                self.cams[i].mine = 0.;
                self.sounds.push(Cue::Bite(at, Stuff::Metal));
                self.sounds.push(Cue::Spark(at));
                self.noise.push((at, 6.));
                self.sparks_fly(at, way * -1., Stuff::Metal);
                self.say("CAMERA TORN OFF");
                return self.wind_in(false);
            }
            Catch::Grille => {
                self.sounds.push(Cue::Bite(at, Stuff::Metal));
                self.shatter(i, shards::Blow::new(at, way * -6., 0.3));
                self.say("GRILLE TORN OFF");
                return self.wind_in(false);
            }
        }
        if !matches!(what, Catch::Solid | Catch::Heavy) {
            return self.grapple.turn(Phase::Fetch);
        }
        self.grapple.turn(Phase::Pull);
        // Off the ladder, off the ledge, up from the knees.
        self.mantle = None;
        (self.climber.on, self.climber.line, self.climber.pause) = (None, None, 0.35);
        self.slide = 0.;
        (self.jump_grace, self.jump_buffer) = (0., 0.);
        if self.sneak && !w.iter().any(|b| b.overlaps(bounds(self.b.p, HUMAN))) {
            self.sneak = false;
        }
    }
    /// Somebody gets a claw in the vest. `pull` is the way to the player.
    fn hook_person(&mut self, i: usize, pull: V) {
        let from = self.b.p;
        let at = self.guards[i].b.p;
        self.noise.push((at, 5.));
        let g = &mut self.guards[i];
        g.glued = 0.;
        if !g.up() {
            return;
        }
        self.menace = 8.;
        (g.alert, g.known) = (1., from);
        g.path.clear();
        g.aim = 0.;
        g.seated = 0.;
        if g.machine() {
            g.stun = g.stun.max(3.);
            return;
        }
        g.stun = g.stun.max(3.4);
        if self.limp(i).is_none() {
            // The chest goes first, the feet stay behind.
            let mut joints = ragdoll::Joints::standing(at, self.guards[i].face);
            for (k, v) in joints.v.iter_mut().enumerate() {
                *v = *v + pull * if k < ragdoll::HEAD { 3.4 } else { 0.6 } + Y * 1.2;
            }
            self.go_limp(i, joints, None, 0.25);
            if let Some(l) = self.limps.last_mut() {
                // Railings don't hold them: they go across.
                (l.grip, l.over, l.from) = (true, true, Some(at));
            }
        }
        if let Some(l) = self.limps.iter_mut().find(|l| l.who == i) {
            l.daze = l.daze.max(2.6);
        }
        self.speak(i, Bark::Pain);
        if !self.guards[i].hostile() {
            self.panic(i, from);
        } else if self.guards[i].mind != Mind::Combat && self.guards[i].turned <= 0. {
            self.think(i, Mind::Search);
        }
    }
    /// Sparks from metal, dust from stone, splinters from wood.
    pub fn sparks_fly(&mut self, at: V, n: V, made: Stuff) {
        let r = |k: u32| chance(self.beat.wrapping_mul(17).wrapping_add(k)) * 2. - 1.;
        let (hot, dust, color) = match made {
            Stuff::Metal => (9, 3, 0x9aa4b0),
            Stuff::Stone => (4, 9, 0x8d8a86),
            Stuff::Wood => (0, 8, 0x8a6a48),
            Stuff::Soft => (0, 4, 0x6a6470),
        };
        for k in 0..hot {
            let v = n * (1.6 + r(k * 7)) + V(r(k * 7 + 1), r(k * 7 + 2) + 0.4, r(k * 7 + 3)) * 2.6;
            self.glints.push(arc::Glint { p: at + n * 0.03, v, left: 0.35 + 0.4 * r(k * 7 + 4).abs() });
        }
        for k in 100..100 + dust {
            let v = n * (0.8 + 0.6 * r(k * 5)) + V(r(k * 5 + 1), r(k * 5 + 2), r(k * 5 + 3)) * 0.9;
            self.fx.push((at + n * 0.03, v, 0.28 + 0.12 * r(k * 5 + 4), color));
        }
    }

    // --- the player on the line ----------------------------------------------

    /// Follow whatever the claw holds on to. False if that is gone.
    fn still_holds(&mut self) -> bool {
        let g = &self.grapple;
        let now = match g.what {
            Catch::Heavy => self.guards.get(g.index).filter(|b| b.up()).and_then(|_| self.after_what()),
            _ => self.w.get(g.index).filter(|b| b.h != O).map(|b| b.p + g.held),
        };
        if let Some(p) = now {
            if let Some(edge) = &mut self.grapple.over {
                edge.at = edge.at + (p - self.grapple.tip);
            }
            self.grapple.tip = p;
        }
        now.is_some()
    }
    fn pulled(&mut self, dt: f32, wish: V, (leaps, drops): (bool, bool), w: &[Block]) {
        if !self.still_holds() {
            return self.wind_in(false);
        }
        if leaps {
            return self.leap_off();
        }
        if drops || self.grapple.t > LONGEST {
            return self.wind_in(false);
        }
        self.unbend(w);
        let home = self.reel_in();
        self.grapple.out = (self.grapple.hold() - home).len();
        self.b.ground = false;
        self.jump_grace = 0.;
        // For a moment the line only gets tight. The feet leave the floor with the first tug.
        if self.grapple.t < SLACK {
            self.grapple.speed = 0.;
            return;
        }
        let g = &self.grapple;
        let feet = self.b.p;
        let bent = !g.stray.bends.is_empty();
        let goal = match (g.what, g.over) {
            (_, None) if bent => self.pass_by(),
            (Catch::Heavy, _) if !bent => {
                let from = (feet - g.tip).flat().unit();
                self.guards[g.index].b.p + from * 1.5 + Y * 0.1
            }
            (_, Some(edge)) if g.above => edge.at - g.normal * 0.75 + Y * 0.12,
            (_, Some(edge)) => edge.at + g.normal * edge.gap + Y * 0.20,
            _ => g.tip + g.seat,
        };
        let d = goal - feet;
        let (far, u) = (d.len(), d.unit());
        let (over, above, normal) = (g.over, g.above, g.normal);
        // Higher than the edge: the way leads across it now.
        if let (Some(edge), false) = (over, above) {
            if feet.1 > edge.at.1 + 0.03 {
                let g = &mut self.grapple;
                (g.above, g.best, g.stuck) = (true, 999., 0.);
                return self.pulled(0., wish, (false, false), w);
            }
        }
        // Only a crouched body fits. `walk` stands it up again as soon as there is room.
        if over.is_some_and(|edge| edge.tight && (above || far < 1.)) {
            self.crouch = true;
        }
        if above && over.is_some_and(|edge| (feet - edge.at).dot(normal) < -0.36) {
            // Across, and on at a run.
            self.b.v = normal * -(5.2f32.min(self.b.v.len().max(3.5))) + Y * self.b.v.1.clamp(-1., 1.2);
            self.sounds.push(Cue::Haul);
            return self.wind_in(false);
        }
        if far < 0.35 && over.is_none() && !bent {
            return self.pull_ends(u, w);
        }

        // Along the line: as fast as the motor can, and slower before the end. At an edge
        // some speed has to be left, for the way across.
        let along = self.b.v.dot(u);
        let spare: f32 = if over.is_some() { 5.5 } else { 3. };
        let cap = (2. * BRAKE * far + spare * spare).sqrt().min(if above { 7.5 } else { TOP });
        let next = if along < cap { (along + FORCE * dt).min(cap) } else { (along - 95. * dt).max(cap) };
        // Across it: what the player brings along fades, and the keys add a little.
        let aside = self.b.v - u * along;
        let steer = wish.unit() - u * wish.unit().dot(u);
        let calm = if above { 13. } else { 5.5 };
        let aside = aside.mix(steer * (STEER * (far / 5.).min(1.)), 1. - (-calm * dt).exp());
        self.b.v = u * next + aside;
        // Low things in the way are taken with a hop, and beams with the head down.
        let ahead = u.flat();
        if ahead.len() > 0.25 {
            let size = self.stance();
            // The faster, the sooner.
            let sight = ahead.unit() * (0.1 + 0.04 * next);
            let zone = Block { p: feet + sight + Y * size.1, h: size + sight.abs(), kind: Kind::Body };
            let ours = bounds(feet, size);
            let anchor = self.grapple.index;
            for (i, b) in w.iter().enumerate().filter(|(_, b)| b.overlaps(zone) && !b.overlaps(ours)) {
                if b.kind == Kind::Glass || i == anchor && over.is_none() {
                    continue;
                }
                if (0.02..1.35).contains(&(b.top() - feet.1)) {
                    self.b.v.1 = self.b.v.1.max(6.);
                } else if b.p.1 - b.h.1 - feet.1 > 1.05 && i != anchor {
                    // `walk` has everybody stand up again as soon as there is room.
                    self.b.v.1 = self.b.v.1.min(-2.);
                    self.crouch = true;
                }
            }
            // A pane holds nobody who comes at that speed.
            if self.b.v.len() > 6. {
                self.through_panes(w);
            }
        }
        let g = &mut self.grapple;
        g.load = ((next - along) / (FORCE * dt).max(1e-6)).clamp(0.25, 1.);
        g.speed = next;
        // Closer than ever before? Otherwise something is in the way.
        if far < g.best - 0.02 {
            (g.best, g.stuck) = (far, 0.);
        } else {
            g.stuck += dt;
        }
        let stuck = g.stuck > SNAG;
        if stuck {
            return self.pull_ends(u, w);
        }
        // Gravity comes later in this step. The line carries that.
        self.b.v.1 += 22. * dt;
        if self.beat.is_multiple_of(36) {
            self.noise.push((feet + Y, if self.has(Upgrade::Suppressor) { 3.5 } else { 5. }));
        }
    }
    fn through_panes(&mut self, w: &[Block]) {
        let v = self.b.v;
        let next = bounds(self.b.p + v * 0.03, self.stance());
        for i in 0..self.w.len().min(w.len()) {
            if self.w[i].kind == Kind::Glass && self.w[i].overlaps(next) {
                self.shatter(i, shards::Blow::on(&self.w[i], self.b.p + Y, v * 0.8, 0.5));
            }
        }
    }
    /// The end of a pull, or something is in the way. Hands up, if there is a ledge.
    fn pull_ends(&mut self, u: V, w: &[Block]) {
        let n = self.grapple.normal;
        let what = self.grapple.what;
        let ahead = if n.1.abs() < 0.5 && (what == Catch::Solid || !self.grapple.stray.bends.is_empty()) { n * -1. } else { u.flat().unit() };
        let short = self.grapple.stuck > SNAG && self.grapple.t < SLACK + SNAG + 0.1;
        if self.carry.is_none() {
            if let Some((goal, low)) = mantle_goal(self.b.p, ahead, w).filter(|m| m.0.1 > self.b.p.1 + 0.3) {
                self.wind_in(false);
                self.b.v = O;
                self.jump_buffer = 0.;
                self.mantle = Some((goal, low));
                self.sounds.push(Cue::Mantle);
                return self.grab_ledge(goal, ahead, w);
            }
        }
        // Nothing to stand on: the line stays, and the player hangs on it.
        if what == Catch::Solid && n.1 < 0.5 && below(w, self.b.p + Y * 0.05, 1.4) > 1.4 && !short {
            let long = (self.grapple.hold() - self.reel_in()).len().clamp(0.7, LINE);
            let g = &mut self.grapple;
            g.turn(Phase::Hang);
            (g.long, g.stood, g.speed, g.load) = (long, 0., 0., 0.4);
            self.b.v = self.b.v * 0.35;
            self.sounds.push(Cue::Taut);
            return;
        }
        // On a floor the feet go on for a few steps.
        let v = self.b.v;
        self.b.v = v.flat().unit() * (v.flat().len() * 0.5).min(5.5) + Y * v.1.clamp(-4., 2.);
        self.wind_in(short);
    }
    /// JUMP on the line: off into the air, with all the speed there is.
    fn leap_off(&mut self) {
        let v = self.b.v;
        let flat = v.flat() + self.dir().flat().unit() * 1.5;
        self.b.v = flat.unit() * flat.len().min(15.) + Y * (v.1.clamp(-4., 9.) + 4.6).min(11.5);
        (self.jump_buffer, self.jump_grace) = (0., 0.);
        (self.leapt, self.stepped) = (false, false);
        self.wind_in(false);
        self.grapple.free = 1.3;
    }
    /// Hanging: the body is a weight on a string.
    fn hanging(&mut self, dt: f32, f: V, wish: V, (leaps, drops): (bool, bool), w: &[Block]) {
        if !self.still_holds() || drops {
            return self.wind_in(false);
        }
        self.unbend(w);
        if leaps {
            // Off the wall or out of the swing, the way the player looks.
            self.b.v = self.b.v + f * 5. + Y * 1.5;
            return self.leap_off();
        }
        self.jump_grace = 0.;
        // With both feet on something there is no reason to hang.
        self.grapple.stood = if self.b.ground { self.grapple.stood + dt } else { 0. };
        if self.grapple.stood > 0.12 {
            return self.wind_in(false);
        }
        let hand = self.reel_in();
        let to = self.grapple.hold() - hand;
        let u = to.unit();
        // Ahead and back wind the line, to the sides is a push.
        let wind = if wish == O { 0. } else { wish.unit().dot(f) };
        let wind = if wind.abs() > 0.5 { wind.signum() } else { 0. };
        let g = &mut self.grapple;
        let least = if g.normal.1 < -0.5 { 0.95 } else { 0.7 };
        g.long = (g.long - wind * CLIMBS * dt).clamp(least, LINE);
        (g.speed, g.load, g.out) = (wind * CLIMBS, 0.4 + 0.3 * wind.max(0.), to.len());
        let long = g.long;
        let side = V(-f.2, 0., f.0);
        let push = if wish == O { O } else { side * (wish.unit().dot(side) * 6.5) };
        self.b.v = self.b.v + push * dt;
        // Swings die down slowly.
        self.b.v = self.b.v - self.b.v.flat() * (0.5 * dt);
        let far = to.len();
        if far > long {
            // Gravity comes later in the step, so the line takes it off now, as much of it
            // as pulls on the line. Then nothing may move away from the claw.
            self.b.v.1 -= 22. * dt;
            let out = self.b.v.dot(u);
            let back = ((far - long) / dt * 0.25).min(6.);
            if out < back {
                self.b.v = self.b.v + u * (back - out);
            }
            self.b.v.1 += 22. * dt;
        }
        // At the top of the line the hands may reach an edge after all.
        if wind > 0. && long <= least + 0.05 {
            let n = self.grapple.normal;
            let ahead = if n.1.abs() < 0.5 { n * -1. } else { f };
            if let Some((goal, low)) = mantle_goal(self.b.p, ahead, w).filter(|m| m.0.1 > self.b.p.1 + 0.3) {
                self.wind_in(false);
                self.b.v = O;
                self.mantle = Some((goal, low));
                self.sounds.push(Cue::Mantle);
                self.grab_ledge(goal, ahead, w);
            }
        }
    }

    // --- somebody or something on the line -----------------------------------

    fn fetching(&mut self, dt: f32, w: &[Block]) {
        let (what, i) = (self.grapple.what, self.grapple.index);
        // Things move up in their list when another one is taken.
        if what == Catch::Loot && self.loot.get(i).is_none_or(|l| (l.p + Y * 0.12 - self.grapple.tip).len() > 0.6) {
            let tip = self.grapple.tip;
            match (0..self.loot.len()).find(|&k| (self.loot[k].p + Y * 0.12 - tip).len() < 0.6) {
                Some(k) => self.grapple.index = k,
                None => return self.wind_in(false),
            }
        }
        let i = if what == Catch::Loot { self.grapple.index } else { i };
        let Some(at) = self.after_what().filter(|_| self.carry != Some(i) || what == Catch::Loot || what == Catch::Crate) else { return self.wind_in(false) };
        let home = self.drag_to(at, w);
        // Around a corner it goes on at full speed. Only at the feet it has to stop.
        let bent = !self.grapple.stray.bends.is_empty();
        let f = self.dir().flat().unit();
        let g = &mut self.grapple;
        g.tip = at;
        g.out = (home - at).len();
        if g.t < SLACK * 0.6 {
            return;
        }
        // Closer than ever before, or stuck?
        let to = home - at;
        let far = to.flat().len();
        if to.len() < g.best - 0.02 {
            (g.best, g.stuck) = (to.len(), 0.);
        } else {
            g.stuck += dt;
        }
        let stuck = g.stuck > 0.45 || g.t > 4.;
        let ramp = |top: f32, force: f32| (force * g.t).min(top);
        match what {
            Catch::Loot => {
                let speed = ramp(HANDS, 90.);
                (g.speed, g.load) = (speed, 0.25);
                if to.len() < 0.55 + speed * dt && !bent || g.t > 3. {
                    self.wind_in(false);
                    // Whatever is used up at once waits at the feet until it is wanted.
                    if matches!(self.loot[i].item, Item::Supplies | Item::Cell | Item::Note) {
                        self.loot[i].p = self.b.p + f * 0.55 + Y * 0.05;
                        return self.say("FETCHED");
                    }
                    return self.take(i);
                }
                self.loot[i].p = self.loot[i].p + to.unit() * (speed * dt);
            }
            Catch::Crate => {
                let speed = ramp(SLIDES, 30.).min(3. + (far - EDGE).max(0.) * 4. + if bent { 5. } else { 0. });
                (g.speed, g.load) = (speed, 0.8);
                if far < EDGE && !bent || stuck {
                    return self.wind_in(false);
                }
                let b = &mut self.boxes[i];
                let v = to.flat().unit() * speed;
                b.v = V(v.0, b.v.1, v.2);
                // Up to somebody on a roof it hangs on the line.
                if to.1 > 2. {
                    b.v.1 = (to.unit().1 * SLIDES).max(2.) + 22. * dt;
                }
            }
            _ => {
                let speed = ramp(DRAGS, 46.).min(2.5 + (far - FEET).max(0.) * 5. + if bent { 6. } else { 0. });
                (g.speed, g.load) = (speed, 0.7);
                if far < FEET + 0.1 && to.1.abs() < 2. && !bent || stuck {
                    // The blade may have been quicker, and nobody strikes the dead.
                    if what == Catch::Person && !bent && self.guards[i].up() {
                        self.say("REELED IN   /   STRIKE NOW");
                    }
                    return self.wind_in(false);
                }
                // A little upwards, so that they skid and tumble instead of ploughing.
                let wanted = to.flat().unit() * speed + Y * if to.1 > 2.2 { to.unit().1 * speed } else { 0. };
                if let Some(l) = self.limps.iter_mut().find(|l| l.who == i) {
                    let now = l.joints.speed();
                    let more = (wanted - now) * (dt * 16.).min(1.) + Y * if to.1 > 2.2 { 9.8 * dt } else { 5. * dt };
                    for (k, v) in l.joints.v.iter_mut().enumerate() {
                        *v = *v + more * if k < ragdoll::HEAD { 1.15 } else { 0.55 };
                    }
                    (l.still, l.rest) = (false, 0.);
                    l.daze = l.daze.max(1.9);
                    self.guards[i].stun = self.guards[i].stun.max(2.8);
                } else {
                    let b = &mut self.guards[i].b;
                    let lift = if to.1 > 2.2 { wanted.1 } else { b.v.1.max(-3.) };
                    b.v = V(wanted.0, lift, wanted.2);
                    b.ground = false;
                }
            }
        }
        if self.beat.is_multiple_of(36) {
            self.noise.push((home, if self.has(Upgrade::Suppressor) { 3. } else { 4.5 }));
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    /// A yard high above the town: a floor of 60 by 60 metres, nobody around but one guard,
    /// and whatever the test puts there.
    pub fn yard(more: &[Block]) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.round = HOOK;
        g.ammo[HOOK] = 3;
        g.boxes.clear();
        g.loot.clear();
        g.w.push(Block::new(V(0., 199.5, 0.), V(30., 0.5, 30.)));
        g.w.extend_from_slice(more);
        g.b = body(V(0., 200., 0.));
        g.b.ground = true;
        for b in &mut g.guards {
            (b.sleep, b.found, b.missed) = (true, true, true);
        }
        for c in &mut g.cams {
            c.off = 9999.;
        }
        g.spend(0.1, &[]);
        g
    }
    pub fn look(g: &mut Game, at: V) {
        let d = (at - g.eye()).unit();
        (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
    }
    impl Game {
        pub fn spend(&mut self, seconds: f32, keys: &[usize]) {
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            for _ in 0..(seconds / DT).round() as usize {
                self.tick(DT, &down);
            }
        }
        /// Until the line is where it belongs, and how long that took.
        pub fn wait_home(&mut self) -> f32 {
            for i in 0..1200 {
                if !self.grapple.out() {
                    return i as f32 * DT;
                }
                self.tick(DT, &[0; 512]);
            }
            panic!("the line never comes home: {:?} at {:?}", self.grapple, self.b);
        }
        pub fn wait_for(&mut self, phase: Phase) {
            for _ in 0..600 {
                if self.grapple.phase == phase {
                    return;
                }
                self.tick(DT, &[0; 512]);
            }
            panic!("never {phase:?}: {:?} at {:?}", self.grapple, self.b);
        }
    }
    /// A block of flats, `tall` metres high, whose front is twelve metres to the north.
    pub fn house(tall: f32) -> Block {
        Block::new(V(0., 200. + tall * 0.5, -18.), V(8., tall * 0.5, 6.))
    }

    #[test]
    fn the_sign_promises_a_place_to_hang_only_where_the_feet_leave_the_floor() {
        for (high, words) in [(3.2, "PULL ME THERE"), (6., "PULL UP AND HANG")] {
            let mut g = yard(&[Block::new(V(0., 200. + high + 0.5, -4.), V(6., 0.5, 6.))]);
            look(&mut g, V(0., 200. + high, -4.));
            assert_eq!(g.prospect().words(), words);
            g.attack(false);
            let mut hung = false;
            for _ in 0..240 {
                g.spend(DT, &[]);
                hung |= g.grapple.phase == Phase::Hang;
            }
            assert_eq!(hung, high > 5., "{high}");
        }
    }

    /// Twelve metres from a house that is nine metres high, aiming at its edge.
    pub fn before_a_house() -> Game {
        let mut g = yard(&[house(9.)]);
        look(&mut g, V(0., 208.4, -12.));
        g
    }

    #[test]
    fn the_claw_takes_its_time_and_the_player_waits_for_it() {
        let mut g = yard(&[house(20.)]);
        look(&mut g, V(0., 206., -12.));
        g.attack(false);
        assert!(g.grapple.phase == Phase::Flight && g.ammo[HOOK] == 2);
        let from = g.b.p;
        g.spend(0.1, &[]);
        assert!(g.grapple.phase == Phase::Flight && (g.b.p - from).len() < 0.01);
        g.spend(0.12, &[]);
        assert_eq!(g.grapple.phase, Phase::Pull);
        assert!((g.grapple.tip - V(0., 206., -12.)).len() < 0.1 && g.grapple.marks.len() == 1);
    }

    #[test]
    fn a_wall_with_an_edge_ends_on_the_roof() {
        for up in [0.2, 1., 2.3] {
            for aside in [0., 5., -7.] {
                let mut g = yard(&[house(9.)]);
                look(&mut g, V(aside, 209. - up, -12.));
                assert_eq!(g.prospect().words(), "PULL OVER THE EDGE");
                g.attack(false);
                let long = g.wait_home();
                g.spend(1., &[]);
                assert!(g.b.ground && (g.b.p.1 - 209.).abs() < 0.01, "{up} {aside}: ended at {:?}", g.b.p);
                assert!(long < 2. && g.hp == 100., "{long} s, {} left", g.hp);
            }
        }
    }

    #[test]
    fn the_pull_gathers_speed_and_a_floor_far_away_is_reached_on_foot() {
        let mut g = yard(&[]);
        look(&mut g, V(0., 200., -24.));
        g.attack(false);
        g.wait_for(Phase::Pull);
        let mut speeds = Vec::new();
        while g.grapple.phase == Phase::Pull {
            g.spend(DT, &[]);
            speeds.push(g.b.v.len());
        }
        let most = speeds.iter().copied().fold(0., f32::max);
        assert!(speeds[6] < 3. && most > 16. && most < 20., "{speeds:?}");
        g.spend(0.6, &[]);
        assert!(g.b.ground && (g.b.p - V(0., 200., -24.)).len() < 3.5, "{:?}", g.b.p);
        assert_eq!(g.hp, 100.);
    }

    #[test]
    fn under_a_ceiling_the_player_hangs_climbs_swings_and_leaps() {
        let roof = Block::new(V(0., 210.5, -8.), V(6., 0.5, 6.));
        let hung = || {
            let mut g = yard(&[roof]);
            look(&mut g, V(0., 210., -6.));
            assert_eq!(g.prospect().words(), "PULL UP AND HANG");
            g.attack(false);
            g.wait_for(Phase::Hang);
            g
        };
        // It stays like that, for as long as the player likes.
        let mut g = hung();
        g.spend(20., &[]);
        assert!(g.grapple.phase == Phase::Hang && g.b.p.1 > 206. && g.b.v.len() < 0.3, "{:?}", g.b);
        // Down the line to the floor, and off it.
        g.spend(3., &[22]);
        assert!(g.b.ground && !g.grapple.out() && g.hp == 100.);
        // Swinging to the side.
        let mut g = hung();
        let x = g.b.p.0;
        g.spend(0.5, &[22]);
        g.spend(0.8, &[7]);
        assert!(g.b.p.0 > x + 0.4 && g.grapple.phase == Phase::Hang, "{:?}", g.b.p);
        // Off it, forwards.
        let mut g = hung();
        g.key(44);
        g.spend(0.3, &[]);
        assert!(g.b.v.flat().len() > 3. && !g.grapple.pulls());
        // And straight down.
        let mut g = hung();
        g.key(keys::SNEAK);
        g.spend(0.25, &[]);
        assert!(!g.grapple.pulls() && g.b.v.1 < -1. && g.b.v.flat().len() < 1., "{:?} {:?}", g.b, g.grapple);
    }

    #[test]
    fn jump_keeps_the_speed_and_crouch_only_lets_go() {
        for leap in [true, false] {
            let mut g = yard(&[house(30.)]);
            look(&mut g, V(0., 212., -12.));
            g.attack(false);
            g.wait_for(Phase::Pull);
            g.spend(0.4, &[]);
            let v = g.b.v;
            assert!(v.len() > 9.);
            g.key(if leap { 44 } else { keys::SNEAK });
            g.spend(DT * 2., &[]);
            assert_eq!(g.grapple.phase, Phase::Back);
            assert_eq!(g.b.v.1 > v.1 + 1., leap, "{v:?} became {:?}", g.b.v);
            // The speed lasts, although no key is held.
            let flat = g.b.v.flat().len();
            g.spend(0.25, &[]);
            assert!(leap == (g.b.v.flat().len() > flat * 0.6), "{flat} became {:?}", g.b.v);
        }
    }

    #[test]
    fn a_shot_from_too_close_costs_nothing() {
        let mut g = yard(&[house(20.)]);
        g.b.p.2 = -11.;
        look(&mut g, V(0., 201.6, -12.));
        assert_eq!(g.prospect().words(), "TOO CLOSE");
        g.attack(false);
        g.wait_home();
        assert_eq!(g.ammo[HOOK], 3);
    }

    #[test]
    fn a_guard_falls_and_comes_along_the_floor() {
        let mut g = yard(&[]);
        let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        g.guards[i].sleep = false;
        g.guards[i].b.p = V(0., 200., -14.);
        look(&mut g, V(0., 201., -14.));
        assert_eq!(g.prospect().words(), "PULL OFF THEIR FEET");
        g.attack(false);
        g.wait_for(Phase::Fetch);
        assert!(g.limp(i).is_some(), "still standing");
        let long = g.wait_home();
        assert!((g.guards[i].b.p - g.b.p).flat().len() < 2.6, "only came to {:?}", g.guards[i].b.p);
        assert!(long < 2.6 && g.guards[i].hp > 0 && g.guards[i].stun > 1.);
        // On their feet again after a while, and not amused.
        g.cloak = 0.;
        g.spend(6., &[]);
        assert!(g.limp(i).is_none() && g.guards[i].up());
    }

    #[test]
    fn the_heavy_ones_stay_and_the_player_goes_to_them() {
        let mut g = yard(&[]);
        let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        g.guards[i].sleep = false;
        (g.guards[i].role, g.guards[i].hp) = (Role::Enforcer, 5);
        g.guards[i].b.p = V(0., 200., -14.);
        look(&mut g, V(0., 201., -14.));
        g.attack(false);
        g.wait_for(Phase::Pull);
        assert!(g.limp(i).is_none());
        g.wait_home();
        assert!((g.guards[i].b.p - g.b.p).flat().len() < 3.5, "{:?} and {:?}", g.guards[i].b.p, g.b.p);
    }

    #[test]
    fn crates_and_small_things_come_and_bodies_are_dragged() {
        let mut g = yard(&[]);
        g.boxes.push(body(V(0., 200., -12.)));
        look(&mut g, V(0., 200.5, -12.));
        g.attack(false);
        g.wait_home();
        let far = (g.boxes[0].p - g.b.p).flat().len();
        assert!((1.4..2.8).contains(&far), "the crate is {far} m away");
        // A card flies into the hand.
        let mut g = yard(&[]);
        g.loot.push(Loot { p: V(2., 200., -12.), item: Item::Card, id: 0 });
        look(&mut g, V(2., 200.3, -12.));
        g.attack(false);
        g.wait_home();
        assert!(g.card && g.loot.is_empty());
        // Medicine is not wasted on the healthy.
        let mut g = yard(&[]);
        g.loot.push(Loot { p: V(2., 200., -12.), item: Item::Supplies, id: 0 });
        look(&mut g, V(2., 200.3, -12.));
        g.attack(false);
        g.wait_home();
        assert!((g.loot[0].p - g.b.p).len() < 1.);
        // Somebody asleep.
        let mut g = yard(&[]);
        let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        g.guards[i].b.p = V(0., 200., -10.);
        look(&mut g, V(0., 200.3, -10.));
        assert_eq!(g.prospect().words(), "DRAG OVER HERE");
        g.attack(false);
        g.wait_home();
        assert!((g.guards[i].b.p - g.b.p).flat().len() < 2.6 && g.guards[i].sleep, "{:?}", g.guards[i].b.p);
    }

    #[test]
    fn a_pane_in_the_way_breaks_and_the_player_goes_through_the_hole() {
        let pane = Block { p: V(0., 202., -5.), h: V(2., 2., 0.03), kind: Kind::Glass };
        let mut g = yard(&[house(20.), pane]);
        look(&mut g, V(0., 202., -12.));
        assert!(g.prospect().glass);
        g.attack(false);
        g.wait_home();
        assert!(g.breaks.len() == 1 && g.b.p.2 < -9., "{:?}", g.b.p);
    }

    #[test]
    fn low_walls_and_beams_do_not_end_the_pull_but_a_wall_does() {
        // A wall up to the chest, and a beam at the height of the head.
        for thing in [Block::new(V(0., 200.5, -6.), V(4., 0.5, 0.2)), Block::new(V(0., 201.9, -6.), V(4., 0.3, 0.2))] {
            let mut g = yard(&[thing]);
            look(&mut g, V(0., 200., -14.));
            if g.prospect().at.2 > -13. {
                look(&mut g, V(0., 200., -20.));
            }
            assert!(g.prospect().at.2 < -10., "{:?}", g.prospect());
            g.attack(false);
            g.wait_home();
            assert!(g.b.p.2 < -8., "stopped at {:?} by {thing:?}", g.b.p);
        }
        // Something that comes down behind the claw: the line gives up, nothing sticks.
        let mut g = yard(&[]);
        look(&mut g, V(0., 200., -24.));
        g.attack(false);
        g.wait_for(Phase::Pull);
        g.w.push(Block::new(V(0., 205., -10.), V(20., 5., 0.5)));
        let long = g.wait_home();
        assert!(long < 2.5 && g.b.p.2 > -9.5 && g.hp == 100., "{long} s, {:?}", g.b.p);
    }

    #[test]
    fn a_glitch_a_teleport_death_and_the_open_drop_end_it() {
        let pulled = || {
            let mut g = yard(&[house(30.)]);
            look(&mut g, V(0., 214., -12.));
            g.attack(false);
            g.wait_for(Phase::Pull);
            g.spend(0.2, &[]);
            g
        };
        let mut g = pulled();
        look(&mut g, V(10., 200., 5.));
        g.power(0);
        g.spend(DT, &[]);
        assert!(!g.grapple.pulls());
        let mut g = pulled();
        g.teleport(1);
        assert!(!g.grapple.out());
        let mut g = pulled();
        g.wounded(500., None);
        g.spend(DT, &[]);
        assert!(!g.grapple.out());
        let mut g = pulled();
        g.b.p.1 = -13.9;
        g.spend(1., &[]);
        assert!(!g.grapple.out() && g.hp <= 0.);
        // Behind the pause menu it waits.
        let mut g = pulled();
        g.key(41);
        let at = g.b.p;
        g.spend(2., &[]);
        assert!(g.grapple.phase == Phase::Pull && g.b.p == at);
        g.key(41);
        g.spend(2., &[]);
        assert!(g.grapple.phase == Phase::Hang && g.b.p.1 > 211., "{:?}", g.b.p);
    }

    #[test]
    fn a_saved_game_goes_on_in_the_middle_of_a_pull() {
        for wait in [2, 12, 30, 60, 100] {
            for person in [false, true] {
                let mut g = yard(&[house(12.)]);
                let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
                if person {
                    g.guards[i].sleep = false;
                    g.guards[i].b.p = V(0., 200., -9.);
                }
                look(&mut g, V(0., if person { 201. } else { 211. }, if person { -9. } else { -12. }));
                g.attack(false);
                g.spend(wait as f32 * DT, &[]);
                assert!(g.grapple.out(), "{wait}: already over");
                g.sounds.clear();
                let mut h: Game = store::decode(&store::encode(&g)).unwrap();
                for _ in 0..240 {
                    g.tick(DT, &[0; 512]);
                    h.tick(DT, &[0; 512]);
                }
                assert!(g.b.p == h.b.p && g.b.v == h.b.v && g.guards[i].b.p == h.guards[i].b.p, "{wait} {person}: {:?} and {:?}", g.b, h.b);
                assert_eq!((g.grapple.phase, g.ammo), (h.grapple.phase, h.ammo));
            }
        }
    }

    #[test]
    fn the_first_and_the_third_person_reach_the_same_place() {
        for third in [false, true] {
            let mut g = yard(&[house(9.)]);
            g.third = third;
            g.spend(1., &[]);
            look(&mut g, V(0., 208., -12.));
            assert!(g.prospect().good(), "{:?}", g.prospect());
            g.attack(false);
            g.wait_home();
            g.spend(1., &[]);
            assert!((g.b.p.1 - 209.).abs() < 0.01, "third {third}: {:?}", g.b.p);
        }
    }

    /// The real town: from dozens of places in the streets, up to the roofs around them.
    #[test]
    fn from_the_streets_the_line_leads_onto_real_roofs() {
        let mut start = Game::new();
        start.menu = false;
        start.guards.iter_mut().for_each(|b| (b.sleep, b.found, b.missed) = (true, true, true));
        start.cams.iter_mut().for_each(|c| c.off = 9999.);
        (start.round, start.ammo[HOOK]) = (HOOK, 9);
        let (mut tried, mut failed) = (0, Vec::new());
        for x in (-40..60).step_by(8) {
            for z in (-60..30).step_by(8) {
                let p = V(x as f32, 0.02, z as f32);
                if start.w.iter().any(|b| b.overlaps(bounds(p, HUMAN))) || below(&start.w, p + Y * 0.1, 1.) > 0.5 {
                    continue;
                }
                for k in 0..12 {
                    let mut g = start.clone();
                    g.b = body(p);
                    g.b.ground = true;
                    (g.yaw, g.pitch) = (k as f32 * 0.5236, 0.55);
                    let q = g.prospect();
                    let Some(edge) = q.over.map(|e| e.at).filter(|e| e.1 > 4.) else { continue };
                    tried += 1;
                    g.attack(false);
                    let mut long = 0.;
                    while g.grapple.out() && g.grapple.phase != Phase::Hang {
                        g.spend(DT, &[]);
                        long += DT;
                        assert!(long < 6., "{p:?}: the line never comes home");
                    }
                    let high = g.b.p.1;
                    g.spend(1.2, &[]);
                    // On the other side of the edge, perhaps behind its railing.
                    if g.b.p.1 < edge.1 - 1.7 || (g.b.p - edge).dot(q.normal) > 0. || !g.b.ground || g.hp < 100. {
                        failed.push(format!("{p:?} to {:?}, edge {edge:?}: home after {long:.1} s at height {high:.1}, then {:?}", q.at, g.b.p));
                    }
                }
            }
        }
        assert!(tried > 30 && failed.len() * 10 < tried, "{} of {tried} failed:\n{}", failed.len(), failed.join("\n"));
    }
}

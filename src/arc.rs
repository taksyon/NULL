//! ARC: a tool of the wrist launcher. While the trigger is held, a steady arc of
//! electricity burns between the launcher and the target.
//!
//! It has no rounds but a battery of its own, which fills up again by itself.
//!
//! * People are held in cramps. After a while they pass out, and whoever does not let
//!   go then, kills them.
//! * Cameras, drones, turrets and the locks of staff doors burn out.
//! * Water carries it to everybody who stands in it, and fuel catches fire.
//! * Glass keeps it out, and so does every wall.
//!
//! This file has the rules and the state of the arc. What it looks like is in
//! arclight.rs, how a body shakes in cramp.rs.
use super::*;

/// The longest arc, in metres.
pub const REACH: f32 = 13.;
/// Seconds of burning in a full battery, the pause before it charges again, and how
/// long that takes.
const BURNS: f32 = 5.;
const PAUSE: f32 = 1.1;
const FILLS: f32 = 9.;
/// It takes this much charge to strike at all.
const SPARE: f32 = 5.;
/// Seconds until somebody passes out: an ordinary person, somebody in heavy armour,
/// and those who are half machine. This many seconds more are deadly.
const FAINT: f32 = 1.2;
const PLATED: f32 = 2.2;
const WIRED: f32 = 3.;
const DEADLY: f32 = 2.;
/// What the player reads while somebody hangs in the arc.
const HOLDING: &str = "KEEP HOLDING   /   THEY CANNOT MOVE";
/// Seconds until a camera, a drone or a turret has had enough, and a lock.
const FRIES: f32 = 0.7;
const MELTS: f32 = 1.;
/// How far a side arc jumps to a second person.
const JUMPS: f32 = 2.5;
/// How far away the crackling is heard, and the light noticed.
const LOUD: f32 = 10.;
const BRIGHT: f32 = 22.;
/// Sparks in the air and burnt places on the walls, at most.
const GLINTS: usize = 110;
const BURNT: usize = 40;

data! {
    /// What the arc ends on.
    #[derive(Default)]
    enum Struck {
        /// Nothing within reach. It feels about in the air.
        #[default] Air,
        /// People, drones and turrets. `Arc::who` tells which.
        Body,
        Camera,
        /// The lock of a staff door.
        Lock,
        Metal,
        Water,
        /// It spreads over a pane and gets no further.
        Glass,
        Wall,
    }
}
data! {
    /// The arc right now.
    #[derive(Copy, Debug, PartialEq)]
    struct Arc {
        /// How strongly it burns, 0..1. Eases in and out. The left arm is held out by
        /// the same share, and the sound follows it.
        on: f32,
        /// Where it ends, and whom it holds.
        at: V,
        who: Option<usize>,
        /// A second person, caught by a side arc.
        side: Option<usize>,
        /// Its middle. It follows the aim later than the end does, so the arc bends.
        bow: V,
        /// What it ends on, which way that surface looks, and the number of the camera
        /// or door.
        what: Struck,
        normal: V,
        index: usize,
        /// Seconds on the same thing, and where that began.
        dwell: f32,
        /// Seconds until the fist is closed and it may begin to burn.
        due: f32,
        since: V,
        /// It burns. `down` is the trigger during the last step, `armed` means that the
        /// press began while this tool was in use and is good for an arc.
        lit: bool,
        down: bool,
        armed: bool,
        /// 0..100, and seconds until it begins to fill up again.
        charge: f32,
        rest: f32,
    }
}
impl Default for Arc {
    fn default() -> Self {
        Self {
            on: 0.,
            at: O,
            who: None,
            side: None,
            bow: O,
            what: Struck::Air,
            normal: Y,
            index: 0,
            dwell: 0.,
            due: 0.,
            since: O,
            lit: false,
            down: false,
            armed: false,
            charge: 100.,
            rest: 0.,
        }
    }
}
impl Arc {
    /// Does it end on something, or only in the air?
    pub fn grounded(&self) -> bool {
        self.what != Struck::Air
    }
}
data! {
    /// A glowing drop of metal: it falls, bounces and goes out. Only for the eye.
    #[derive(Copy, Debug, PartialEq)]
    struct Glint {
        p: V,
        v: V,
        left: f32,
    }
}
data! {
    /// A place where the arc has burnt a surface. Also only for the eye.
    #[derive(Copy, Debug, PartialEq)]
    struct Burn {
        p: V,
        /// The way the surface looks.
        n: V,
        /// How black it is, and how hot it still is, both 0..1.
        deep: f32,
        hot: f32,
    }
}

/// What the crosshair found.
struct Find {
    at: V,
    what: Struck,
    normal: V,
    index: usize,
    who: Option<usize>,
}

/// How close a ray comes to the line from `a` to `b`: the gap, how far along the ray
/// that is, and the closest point of the line.
fn approach(e: V, d: V, a: V, b: V) -> (f32, f32, V) {
    let (u, w) = (b - a, e - a);
    let (du, uu) = (d.dot(u), u.dot(u).max(1e-6));
    let s = ((u.dot(w) - du * d.dot(w)) / (uu - du * du).max(1e-6)).clamp(0., 1.);
    let p = a + u * s;
    let along = (p - e).dot(d).max(0.);
    ((e + d * along - p).len(), along, p)
}
/// Solids that conduct.
pub fn metal(kind: Kind) -> bool {
    use Kind::*;
    matches!(
        kind,
        Steel | Grid | Rail | Vent | Door | Vault | Lift | Rack | Machine | Duct | Beam | Tray | Pipe | Prop | Stack
    )
}

impl Guard {
    /// The line through the middle of the body, from the feet to the head, and how thick
    /// the body is around it.
    pub fn axis(&self) -> (V, V, f32) {
        let p = self.b.p;
        match self.role {
            Role::Drone => (p + Y * 0.12, p + Y * 0.2, 0.22),
            Role::Turret if self.up() => (p + Y * 0.3, p + Y * 1.2, 0.2),
            _ if self.up() => (p + Y * 0.3, p + Y * 1.5, 0.17),
            _ => {
                // On the floor. Their feet are a little on the other side of where they stood.
                let way = stains::chest(self).unit();
                // The collapse takes a good second, and the arc goes down with them.
                let down = if self.motion.act == Act::Fall { (self.motion.time - 0.15) / 0.95 } else { 0. };
                let down = down.clamp(0., 1.).powf(1.4);
                let (feet, head) = (p + Y * 0.3, p + Y * 1.5);
                (feet.mix(p + Y * 0.16 - way * 0.5, down), head.mix(p + Y * 0.16 + way * 0.75, down), 0.16)
            }
        }
    }
    /// Seconds of current this one can take.
    fn limit(&self) -> f32 {
        match self.role {
            Role::Drone | Role::Turret => FRIES,
            Role::Enforcer | Role::Warden | Role::Voss => PLATED,
            Role::Protector | Role::Hunter => WIRED,
            _ => FAINT,
        }
    }
}

impl Game {
    /// Does the trigger belong to the arc? With something in the hands it is there to
    /// throw it, and through a hijacked camera it means nothing.
    fn for_the_arc(&self) -> bool {
        let busy = self.carry.is_some() || self.held.is_some() || self.grab.is_some() || self.pounce.is_some() || self.haul.is_some();
        self.round == ARC && !busy && self.remote.is_none()
    }
    /// Is the left hand free to hold the arc?
    fn steady(&self) -> bool {
        let casting = self.poise.cast < 0.25 && matches!(self.poise.power, 0 | 3);
        let hanging = self.mantle.is_some() || self.holding() || self.grapple.out();
        self.for_the_arc() && !hanging && !casting && !self.staged() && !self.slays() && !self.aim && !self.block
    }

    /// Everything about the arc that happens in one step. `keys` as in `tick`.
    pub fn arcing(&mut self, dt: f32, keys: &[u8], w: &[Block]) {
        let held = keys.get(keys::FIRE as usize).is_some_and(|k| *k != 0);
        let fresh = !std::mem::replace(&mut self.arc.down, held) && held;
        let steady = self.steady();
        // The arm is still busy right after a Glitch, or behind a block. A press that comes
        // then is not lost: whoever keeps the trigger down gets the arc as soon as it can burn.
        self.arc.armed = held && self.for_the_arc() && (self.arc.armed || fresh);
        if self.arc.lit && (!self.arc.armed || !steady || self.arc.charge <= 0.) {
            let empty = self.arc.charge <= 0.;
            self.arc_out();
            if empty {
                self.say("BATTERY EMPTY   /   IT CHARGES BY ITSELF");
            }
        }
        // The arm is thrust at the target and the fist closes before anything burns, as with
        // every other round (trigger.rs).
        if fresh && self.arc.armed && steady && self.cool <= 0. && self.arc.charge >= SPARE {
            let need = self.reach_time();
            self.poise.raises(trigger::REACH - need);
            self.arc.due = need;
        }
        self.arc.due -= dt;
        if self.arc.armed && steady && !self.arc.lit && self.cool <= 0. && self.arc.due < 0.0005 {
            if self.arc.charge < SPARE {
                self.arc.armed = false;
                self.sounds.push(Cue::Denied);
                self.say("BATTERY EMPTY   /   IT CHARGES BY ITSELF");
            } else {
                self.arc.lit = true;
                self.arc.dwell = 0.;
                self.sounds.push(Cue::Arc(true));
                if self.cloak > 0. && !self.has(Upgrade::VeilStrike) {
                    self.cloak = self.cloak.min(0.6);
                }
            }
        }
        if self.arc.lit {
            self.menace = 8.;
            let small = if self.has(Upgrade::Capacity) { 0.7 } else { 1. };
            self.arc.charge = (self.arc.charge - dt * small * 100. / BURNS).max(0.);
            self.arc.rest = PAUSE;
            let found = self.feel(w);
            self.arc_follow(&found, dt);
            self.burn_on(dt);
        } else {
            self.arc.rest = (self.arc.rest - dt).max(0.);
            if self.arc.rest <= 0. {
                self.arc.charge = (self.arc.charge + dt * 100. / FILLS).min(100.);
            }
        }
        let (goal, pace) = if self.arc.lit { (1., 16.) } else { (0., 11.) };
        self.arc.on += (goal - self.arc.on) * (pace * dt).min(1.);
        if !self.arc.lit && self.arc.on < 0.01 {
            self.arc.on = 0.;
        }
        // The display shows it in place of a number of rounds.
        self.ammo[ARC] = self.arc.charge.ceil() as i32;
        self.recover(dt);
        self.litter_of_sparks(dt, w);
    }
    /// Break it off at once: the trigger came up, a menu opened, the player was hit.
    /// Only a new press lights it again.
    pub fn arc_out(&mut self) {
        // Behind a menu time stands still, and it would hang in the air and hum.
        let still = self.frozen();
        let a = &mut self.arc;
        if still {
            a.on = 0.;
        }
        (a.armed, a.down, a.dwell) = (false, true, 0.);
        (a.who, a.side) = (None, None);
        if std::mem::replace(&mut a.lit, false) {
            self.cool = self.cool.max(0.2);
            self.sounds.push(Cue::Arc(false));
            // Nobody holds anything any more, and whoever it was may be coming.
            if self.msg == HOLDING {
                self.timer = self.timer.min(0.2);
            }
        }
    }

    /// What is under the crosshair? An arc looks for the easiest way into the ground, so
    /// people and cameras draw it a little.
    fn feel(&self, w: &[Block]) -> Find {
        let (e, d) = (self.eye(), self.shot());
        let mut far = wall(w, e, d);
        let free = |p: V| clear(&self.w, e, p);
        // Whoever is in it already stays in it, also while they fall.
        let mut best: Option<(f32, usize, V)> = None;
        for (i, g) in self.guards.iter().enumerate() {
            let (a, b, thick) = g.axis();
            if (a - e).len() > REACH + 2. {
                continue;
            }
            let (gap, along, p) = approach(e, d, a, b);
            let mine = self.arc.who == Some(i);
            let slack = if mine { 0.95 } else { thick + 0.10 + 0.012 * along };
            if gap > slack || along > REACH || !g.up() && !mine && gap > thick {
                continue;
            }
            let score = if mine { gap - 9. } else { gap + along * 0.02 };
            if best.is_some_and(|b| b.0 <= score) {
                continue;
            }
            // Where the line of sight enters the body.
            let off = e + d * along - p;
            let off = off * (thick * 0.8 / off.len().max(thick * 0.8));
            let out = (thick * thick - off.dot(off)).max(0.).sqrt();
            let q = p + off + (e - p).unit() * out;
            if free(q) {
                best = Some((score, i, q));
            }
        }
        if let Some((_, i, q)) = best {
            let g = &self.guards[i];
            let out = (q - g.b.p).flat().unit();
            return Find { at: q, what: Struck::Body, normal: if g.up() { out } else { Y }, index: i, who: Some(i) };
        }
        let near = |c: &Cam| approach(e, d, c.p - Y * 0.02, c.p + Y * 0.12);
        let cam = (0..self.cams.len())
            .filter(|&i| {
                let (gap, along, p) = near(&self.cams[i]);
                gap < 0.20 + 0.012 * along && along < REACH && free(p - d * 0.35)
            })
            .min_by(|&a, &b| near(&self.cams[a]).0.total_cmp(&near(&self.cams[b]).0));
        if let Some(i) = cam {
            return Find { at: self.cams[i].p - d * 0.08, what: Struck::Camera, normal: d * -1., index: i, who: None };
        }
        // The surface of water is no solid.
        let mut wet = false;
        for (low, high) in &level().pools {
            let t = (high.1 - e.1) / d.1.min(-1e-4);
            let q = e + d * t;
            if t > 0. && t < far && q.0 > low.0 && q.0 < high.0 && q.2 > low.2 && q.2 < high.2 {
                (far, wet) = (t, true);
            }
        }
        let at = e + d * far;
        if far > REACH {
            return Find { at: e + d * 3.2, what: Struck::Air, normal: d * -1., index: 0, who: None };
        }
        if wet {
            return Find { at, what: Struck::Water, normal: Y, index: 0, who: None };
        }
        let hit = w.iter().position(|b| (b.ray(e, d) - far).abs() < 0.001);
        let Some(k) = hit else { return Find { at, what: Struck::Wall, normal: d * -1., index: 0, who: None } };
        let normal = w[k].face(at, d);
        let door = self.doors.iter().position(|door| door.block == k && door.lock != Lock::Free && door.lock != Lock::Shaft);
        let (what, index) = match (w[k].kind, door) {
            (_, Some(i)) => (Struck::Lock, i),
            (Kind::Glass, _) => (Struck::Glass, k),
            // Crates come last in the list. They are made of sheet metal.
            (kind, _) if metal(kind) || k >= self.w.len() => (Struck::Metal, k),
            _ => (Struck::Wall, k),
        };
        Find { at: at + normal * 0.012, what, normal, index, who: None }
    }
    /// Lead the arc to what was found: quickly at its end, later in the middle.
    fn arc_follow(&mut self, f: &Find, dt: f32) {
        let from = self.muzzle();
        let a = &mut self.arc;
        if a.on < 0.03 {
            (a.at, a.bow) = (f.at, (from + f.at) * 0.5);
        }
        let same = a.what == f.what && a.index == f.index && (f.what == Struck::Body || (f.at - a.since).len() < 0.45);
        if !same {
            (a.dwell, a.since) = (0., f.at);
        }
        a.at = a.at.mix(f.at, (dt * 24.).min(1.));
        a.bow = a.bow.mix((from + a.at) * 0.5, (dt * 8.).min(1.));
        // However fast somebody turns, the arc stays an arc and does not become a whip.
        let mid = (from + a.at) * 0.5;
        let most = (a.at - from).len() * 0.07;
        let off = a.bow - mid;
        a.bow = mid + off * (most / off.len().max(most));
        (a.what, a.normal, a.index, a.who) = (f.what, f.normal, f.index, f.who);
    }

    /// What the current does where it goes in.
    fn burn_on(&mut self, dt: f32) {
        let before = self.arc.dwell;
        self.arc.dwell += dt;
        let a = self.arc;
        let passed = |t: f32| before < t && a.dwell >= t;
        // Everything slow is looked at ten times a second.
        let beat = self.beat.is_multiple_of(12);
        let (e, d) = (self.eye(), self.shot());
        self.arc.side = None;
        match a.what {
            Struck::Body => {
                if let Some(i) = a.who {
                    let first = !self.guards.iter().any(|g| g.sleep);
                    if first && passed(0.02) && self.guards[i].up() && !self.guards[i].machine() {
                        self.say(HOLDING);
                    }
                    self.shake(i, dt);
                    let second = self.neighbour_of(i);
                    if let Some(j) = second {
                        self.shake(j, dt * 0.8);
                    }
                    self.arc.side = second;
                }
            }
            Struck::Camera => {
                let c = &mut self.cams[a.index];
                c.off = c.off.max(0.5);
                if passed(FRIES) && !c.dead {
                    let p = c.p;
                    c.dead = true;
                    self.sounds.push(Cue::Spark(p));
                    self.shower(p, O, 26);
                    self.say("CAMERA BURNT OUT");
                }
            }
            Struck::Lock if passed(MELTS) => {
                let at = a.at;
                let door = &mut self.doors[a.index];
                if door.lock == Lock::Staff {
                    (door.lock, door.hold) = (Lock::Free, 4.);
                    self.sounds.push(Cue::Spark(at));
                    self.noise.push((at, 14.));
                    self.shower(at, a.normal, 40);
                    self.say("LOCK BURNT OUT");
                } else {
                    self.sounds.push(Cue::Denied);
                    self.say("SHIELDED   /   THIS LOCK DOES NOT CARE");
                }
            }
            Struck::Air | Struck::Glass => {}
            _ => self.scorch_on(beat, &passed),
        }
        if beat && a.grounded() {
            let far = (a.at - e).len();
            self.exterminate(e, d, far, false);
            self.wet_ground(a);
            if a.what != Struck::Glass {
                self.rattle_near(a.at, e, d, far);
            }
        }
        if self.beat.is_multiple_of(30) {
            // It crackles at both ends, and it can be seen from afar.
            let hush = if self.has(Upgrade::Suppressor) { 0.6 } else { 1. };
            self.noise.push((e, LOUD * 0.8 * hush));
            if a.grounded() {
                self.noise.push((a.at, LOUD * hush));
            }
            self.catch_eyes(a.at);
        }
        self.throw_sparks(a);
    }
    /// Scenery: fuel, lamps, breakers, magnets, cars and machines.
    fn scorch_on(&mut self, beat: bool, passed: &dyn Fn(f32) -> bool) {
        let a = self.arc;
        if passed(0.25) {
            self.startle(a.at, 0.15);
            self.crack_lamp(a.at);
        }
        if passed(0.8) {
            self.rattle(a.at, 0.5);
            self.demagnetise(a.at, 0.8);
            for dev in level().devices.iter().filter(|dev| dev.kind == Gadget::Breaker && (dev.p - a.at).len() < 0.45) {
                if self.power[dev.circuit as usize] {
                    self.switch(dev.circuit, false, dev.p);
                    self.say("BREAKER TRIPPED");
                }
            }
        }
        if !beat || a.dwell < 0.4 {
            return;
        }
        let barrel = (0..PROPS.len()).find(|&k| self.props[k] && bounds(PROPS[k].1, PROPS[k].0.half() + V(0.06, 0.06, 0.06)).holds(a.at));
        if let Some(k) = barrel {
            self.ignite(k);
        }
        let dry = !self.drenched(a.at);
        for (k, f) in blaze::fuels().iter().enumerate() {
            let hull = Block { p: f.p + Y * f.h.1, h: f.h + V(0.08, 0.08, 0.08), kind: Kind::Body };
            if self.singe[k] < 1. && hull.holds(a.at) && (dry || !matches!(f.nature, blaze::Nature::Burns(_))) {
                self.catch(k);
            }
        }
    }
    /// Water, and floors below a sprinkler, are live as long as the arc is in them.
    fn wet_ground(&mut self, a: Arc) {
        let mut spots = vec![a.at, a.at - Y * 0.1];
        spots.extend(a.who.map(|i| self.guards[i].b.p));
        for p in spots {
            if let Some(k) = self.pool_at(p).filter(|&k| self.charged[k] < 4.2) {
                self.charge(k);
            }
            self.electrify(p, 0.2);
        }
    }
    /// Bottles burst into flames, cans hop about.
    fn rattle_near(&mut self, at: V, e: V, d: V, far: f32) {
        let touched = |b: &toss::Bit| {
            let along = (b.p - e).dot(d);
            (b.p - at).len() < 0.22 || along > 0. && along < far + 0.1 && (e + d * along - b.p).len() < 0.10
        };
        if let Some(i) = self.bits.iter().position(|b| b.kind == toss::Junk::Bottle && touched(b)) {
            let b = self.bits.swap_remove(i);
            self.burst(b.p, true);
        }
        let seed = self.beat;
        for (k, b) in self.bits.iter_mut().enumerate() {
            let near = 1. - (b.p - at).len() / 1.3;
            let r = |n: u32| chance(seed.wrapping_mul(7) + k as u32 * 13 + n);
            if b.kind == toss::Junk::Can && near > 0. && r(0) < 0.5 {
                b.shove(V(r(1) - 0.5, 0., r(2) - 0.5) * 1.6 + Y * (0.5 + 1.1 * near), seed + k as u32);
                self.sounds.push(Cue::Can(b.p, 0.15 + 0.2 * near));
            }
        }
    }
    /// Guards who look this way notice a light like that.
    fn catch_eyes(&mut self, at: V) {
        for i in 0..self.guards.len() {
            let g = &self.guards[i];
            let to = at - g.head();
            let calm = matches!(g.mind, Mind::Routine | Mind::Errand | Mind::Suspicious);
            let able = g.up() && g.hostile() && !g.machine() && g.stun <= 0. && g.turned <= 0. && !g.freed;
            if !able || !calm || to.len() > BRIGHT || g.face.dot(to.flat().unit()) < 0.2 || !visible(&self.w, g.head(), at + (g.head() - at).unit() * 0.3) {
                continue;
            }
            let g = &mut self.guards[i];
            (g.focus, g.attention) = (at, 2.4);
            if g.mind != Mind::Suspicious {
                self.think(i, Mind::Suspicious);
            }
        }
    }
    /// How brightly it lights somebody at `p`, on the scale of `lamplight`.
    pub fn arc_light(&self, p: V) -> f32 {
        if self.arc.on <= 0. {
            return 0.;
        }
        let near = |q: V, reach: f32| (1. - (q - p).len() / reach).max(0.);
        self.arc.on * (0.75 * near(self.muzzle(), 5.) + 0.8 * near(self.arc.at, 7.) * self.arc.grounded() as u8 as f32)
    }

    // --- in the current -----------------------------------------------------

    /// The nearest other person a side arc can jump to.
    fn neighbour_of(&self, i: usize) -> Option<usize> {
        let mid = |g: &Guard| g.b.p + Y * if g.role == Role::Drone { 0.1 } else { 1.05 };
        let from = mid(&self.guards[i]);
        let far = |j: usize| (mid(&self.guards[j]) - from).len();
        (0..self.guards.len())
            .filter(|&j| j != i && self.guards[j].up() && !self.guards[j].dormant && far(j) < JUMPS)
            .filter(|&j| clear(&self.w, from, mid(&self.guards[j])))
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }
    /// Somebody has the current in them for `dt` seconds.
    fn shake(&mut self, i: usize, dt: f32) {
        let from = self.b.p;
        let g = &mut self.guards[i];
        if g.hp <= 0 {
            return;
        }
        if g.dormant {
            return self.rouse(i);
        }
        let (limit, before) = (g.limit(), g.volts);
        g.volts += dt;
        let over = |t: f32| before < t && before + dt >= t;
        if g.up() {
            // Drones would drop out of the arc at once. They stay up, shaking, until
            // they have had enough.
            let fly = g.role == Role::Drone;
            (g.stun, g.aim) = (if fly { g.stun } else { g.stun.max(0.35) }, 0.);
            g.fire = g.fire.max(0.6);
            (g.alert, g.known, g.lost) = (g.alert.max(0.9), from, 0.);
            if g.role == Role::Protector {
                // His coils and his field do not like it either.
                (g.coil, g.bare) = (g.coil.max(3.), g.bare.max(3.));
            }
            let at = g.b.p + Y;
            if over(limit) {
                if g.machine() {
                    self.strike(i, 99, O, false);
                    self.shower(at, Y, 40);
                    self.say("BURNT OUT");
                } else {
                    let boss = g.boss;
                    self.subdue(i);
                    // About him there is something more important to say.
                    if !boss {
                        self.say("OUT COLD   /   LET GO, OR IT KILLS");
                    }
                }
            }
        } else if over(limit + DEADLY) {
            self.strike(i, 99, O, false);
            self.report_hit(i, false);
        }
    }
    /// The cramp comes over a body quickly and leaves it slowly.
    fn recover(&mut self, dt: f32) {
        let a = self.arc;
        for (i, g) in self.guards.iter_mut().enumerate() {
            let held = a.lit && (a.who == Some(i) || a.side == Some(i));
            // Water does the same to them.
            let wet = g.stun > 2.2 && g.up() && !g.machine() && g.motion.cramp > 0.;
            if !held {
                g.volts = (g.volts - dt * 0.4).max(0.);
            }
            let goal = if held { 1. } else if wet { 0.5 } else { 0. };
            let m = &mut g.motion;
            if goal > 0. || m.cramp > 0. {
                m.cramp += (goal - m.cramp) * (dt * if goal > m.cramp { 18. } else { 3.2 }).min(1.);
                if goal <= 0. && m.cramp < 0.01 {
                    m.cramp = 0.;
                }
            }
        }
    }

    // --- sparks and burnt places --------------------------------------------

    /// Glowing drops in all directions, most of them along `out`.
    fn shower(&mut self, p: V, out: V, many: u32) {
        for k in 0..many {
            let r = |n: u32| chance(self.beat.wrapping_mul(31).wrapping_add(k * 7 + n)) * 2. - 1.;
            let v = V(r(0), r(1) * 0.8 + 0.35, r(2)) * (1.2 + 1.6 * r(3).abs()) + out * (1.2 + r(4));
            if self.glints.len() < GLINTS {
                self.glints.push(Glint { p, v, left: 0.45 + 0.6 * r(5).abs() });
            }
        }
    }
    fn throw_sparks(&mut self, a: Arc) {
        // Unevenly: a few at a time and then none for a moment.
        let burst = chance(self.beat / 9 + 77) > 0.45;
        let rate = match a.what {
            Struck::Air | Struck::Glass => 0.,
            Struck::Water | Struck::Wall => 0.2,
            Struck::Body => 0.25,
            _ => 0.6,
        };
        if burst && a.on > 0.4 && chance(self.beat.wrapping_mul(3)) < rate {
            self.shower(a.at + a.normal * 0.02, a.normal, 1);
        }
        if !self.beat.is_multiple_of(6) || a.on < 0.5 || !matches!(a.what, Struck::Wall | Struck::Metal | Struck::Lock) {
            return;
        }
        // Stay on one spot and it gets blacker, wander and it draws a line.
        let near = self.burns.iter_mut().rev().take(6).find(|b| (b.p - a.at).len() < 0.13 && b.n.dot(a.normal) > 0.9);
        if let Some(b) = near {
            b.deep = (b.deep + 0.05).min(1.);
            b.hot = (b.hot + 0.25).min(1.);
        } else {
            if self.burns.len() >= BURNT {
                self.burns.remove(0);
            }
            self.burns.push(Burn { p: a.at, n: a.normal, deep: 0.2, hot: 0.4 });
        }
    }
    /// Drops of metal fall and bounce, burnt places cool down.
    fn litter_of_sparks(&mut self, dt: f32, w: &[Block]) {
        for b in &mut self.burns {
            b.hot = (b.hot - dt * (0.15 + 0.6 * b.hot)).max(0.);
        }
        let Some(first) = self.glints.first() else { return };
        let ground = near(w, first.p, V(1.2, 1.2, 1.2), 1.2);
        for g in &mut self.glints {
            g.left -= dt;
            g.v.1 -= 13. * dt;
            let step = g.v * dt;
            let to = g.p + step;
            if let Some(b) = ground.iter().find(|b| b.holds(to) && !b.holds(g.p)) {
                let n = b.face(g.p, step.unit());
                g.v = (g.v - n * (1.45 * g.v.dot(n))) * 0.72;
            } else {
                g.p = to;
            }
        }
        self.glints.retain(|g| g.left > 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// The arena with the arc chosen and a guard `far` metres ahead, looking away.
    fn ready(far: f32) -> Game {
        let mut g = arena();
        g.round = ARC;
        g.b.p = V(0., 0., far);
        g.yaw = 0.;
        g.guards[1].b.p = O;
        g.guards[1].face = Z * -1.;
        look(&mut g, V(0., 1.1, 0.));
        g
    }
    fn look(g: &mut Game, at: V) {
        let v = (at - g.eye()).unit();
        (g.yaw, g.pitch) = (v.0.atan2(-v.2), v.1.asin());
    }
    /// Hold the trigger, or not, for some seconds.
    fn hold(g: &mut Game, fire: bool, seconds: f32) {
        let mut keys = [0u8; 512];
        keys[keys::FIRE as usize] = fire as u8;
        for _ in 0..(seconds * 120.).round() as usize {
            g.tick(1. / 120., &keys);
        }
    }

    #[test]
    fn it_holds_then_stuns_then_kills() {
        let mut g = ready(5.);
        hold(&mut g, true, 0.6);
        let b = &g.guards[1];
        assert!(g.arc.who == Some(1) && g.arc.on > 0.9 && b.up() && b.stun > 0. && b.motion.cramp > 0.8);
        assert!((g.arc.at - b.b.p - Y * 1.1).len() < 0.6, "it ends on the body: {:?}", g.arc.at);
        hold(&mut g, true, 0.8);
        assert!(g.guards[1].sleep && g.guards[1].hp > 0);
        // Follow the body down and go on.
        for _ in 0..24 {
            let p = g.guards[1].b.p;
            look(&mut g, p + Y * 0.2);
            hold(&mut g, true, 0.1);
        }
        assert!(g.guards[1].hp <= 0 && g.arc.charge > 0.);
    }

    #[test]
    fn it_finds_somebody_on_the_floor() {
        for look_ in [Look::Guard, Look::Enforcer] {
            let mut g = ready(4.);
            g.guards[1].look = look_;
            g.subdue(1);
            hold(&mut g, false, 2.);
            let at = g.guards[1].b.p + stains::chest(&g.guards[1]) + Y * 0.15;
            look(&mut g, at);
            hold(&mut g, true, 0.3);
            assert!(g.arc.who == Some(1), "{look_:?} {:?}", g.arc);
        }
    }

    #[test]
    fn letting_go_ends_it() {
        let mut g = ready(5.);
        hold(&mut g, true, 0.5);
        g.sounds.clear();
        hold(&mut g, false, 0.6);
        assert!(g.arc.on == 0. && g.arc.who.is_none() && g.guards[1].up());
        assert_eq!(g.sounds.iter().filter(|c| matches!(c, Cue::Arc(false))).count(), 1);
        hold(&mut g, false, 1.);
        assert!(g.guards[1].motion.cramp < 0.05 && g.guards[1].mind != Mind::Routine, "awake, and knows it");
    }

    #[test]
    fn the_battery_runs_out_and_fills_up_again() {
        let mut g = ready(30.);
        hold(&mut g, true, 4.8);
        assert!(g.arc.lit && !g.arc.grounded() && g.arc.at.len() > 20., "nobody within reach");
        hold(&mut g, true, 0.6);
        assert!(!g.arc.lit && g.ammo[ARC] == 0);
        // Keeping the trigger down does not light it again.
        hold(&mut g, true, 4.);
        assert!(!g.arc.lit && g.ammo[ARC] > 10);
        hold(&mut g, false, 8.);
        assert_eq!(g.ammo[ARC], 100);
    }

    #[test]
    fn walls_and_glass_keep_it_out() {
        for kind in [Kind::Glass, Kind::Concrete] {
            let mut g = ready(5.);
            g.w.push(Block { p: V(0., 1.5, 2.5), h: V(3., 1.5, 0.05), kind });
            hold(&mut g, true, 1.5);
            assert!(g.arc.who.is_none() && g.guards[1].up() && g.arc.at.2 > 2.4, "{kind:?}");
            assert_eq!(g.arc.what == Struck::Glass, kind == Kind::Glass);
        }
    }

    #[test]
    fn a_blow_a_menu_or_another_round_breaks_it() {
        let ends: [fn(&mut Game); 4] = [|g| g.wounded(9., None), |g| g.arc_out(), |g| g.cycle(1), |g| g.aim = true];
        for (k, end) in ends.iter().enumerate() {
            let mut g = ready(5.);
            hold(&mut g, true, 0.4);
            assert!(g.arc.lit);
            end(&mut g);
            hold(&mut g, true, 0.3);
            assert!(!g.arc.lit && g.guards[1].up(), "{k}");
            // He would shoot back now.
            g.guards[1].stun = 9.;
            (g.round, g.aim) = (ARC, false);
            hold(&mut g, true, 0.3);
            assert!(!g.arc.lit, "{k}: only a new press lights it");
            hold(&mut g, false, 0.1);
            hold(&mut g, true, 0.3);
            assert!(g.arc.lit, "{k}");
        }
    }

    /// Behind somebody with a Glitch, and the trigger is down before the arm is back.
    #[test]
    fn a_press_that_comes_too_early_waits_until_the_arm_is_free() {
        let busy: [(fn(&mut Game), fn(&mut Game)); 4] = [
            (|g| g.power(0), |_| ()),
            (|g| g.poise.casts(3, false), |_| ()),
            (|g| g.guard_up(true), |g| g.guard_up(false)),
            (|g| g.aim = true, |g| g.aim = false),
        ];
        for (k, (begin, end)) in busy.iter().enumerate() {
            let mut g = ready(9.);
            hold(&mut g, false, 0.5);
            begin(&mut g);
            hold(&mut g, true, 0.1);
            assert!(!g.arc.lit, "{k}: the arm is busy");
            end(&mut g);
            hold(&mut g, true, 0.4);
            assert!(g.arc.lit, "{k}: the trigger has been down all the time");
        }
        // Not so when the press meant something else: that hand was holding somebody.
        let mut g = ready(5.);
        g.grab = Some((1, 0.));
        hold(&mut g, true, 0.1);
        g.grab = None;
        hold(&mut g, true, 0.4);
        assert!(!g.arc.lit);
    }

    #[test]
    fn a_second_person_close_by_is_caught() {
        let mut g = ready(5.);
        let mut other = g.guards[1].clone();
        other.b.p = V(1.8, 0., -0.4);
        g.guards.push(other.clone());
        other.b.p = V(6., 0., 0.);
        g.guards.push(other);
        hold(&mut g, true, 0.6);
        assert!(g.arc.side == Some(2) && g.guards[2].stun > 0. && g.guards[3].stun <= 0.);
        hold(&mut g, true, 1.2);
        assert!(g.guards[2].sleep && g.guards[3].up());
    }

    #[test]
    fn cameras_drones_and_locks_burn_out() {
        let mut g = ready(5.);
        g.guards[1].role = Role::Drone;
        g.guards[1].b.p = V(0., 1.5, 0.);
        look(&mut g, V(0., 1.7, 0.));
        hold(&mut g, true, 1.);
        assert!(g.guards[1].hp <= 0, "{:?} {:?}", g.arc, g.guards[1].b.p);

        let mut g = Game::new();
        g.menu = false;
        g.round = ARC;
        let c = g.cams.iter().position(|c| !c.dead).unwrap();
        let p = g.cams[c].p;
        // Somewhere below it with a clear view.
        let spot = (0..64)
            .map(|k| p + V((k as f32 * 0.4).cos(), 0., (k as f32 * 0.4).sin()) * (2. + k as f32 * 0.03) - Y * 2.4)
            .find(|&q| clear(&g.w, q + Y * 1.6, p) && below(&g.w, q + Y, 3.) < 2.9)
            .unwrap();
        g.b.p = spot + Y * (1. - below(&g.w, spot + Y, 3.));
        look(&mut g, p);
        hold(&mut g, true, 1.2);
        assert!(g.cams[c].dead, "{:?}", g.arc);

        let mut g = Game::new();
        g.menu = false;
        g.round = ARC;
        for v in &mut g.guards {
            v.hp = 0;
        }
        let k = g.doors.iter().position(|d| d.lock == Lock::Staff).unwrap();
        let door = g.w[g.doors[k].block];
        let across = if door.h.0 < door.h.2 { X } else { Z };
        g.b.p = door.p + across * 1.6 - Y * (door.h.1 - 0.02);
        look(&mut g, door.p);
        hold(&mut g, true, 1.4);
        assert!(g.doors[k].lock == Lock::Free, "{:?}", g.arc);
    }

    #[test]
    fn water_carries_it() {
        let mut g = arena();
        g.round = ARC;
        let (low, high) = level().pools[0];
        // Nothing but the water and the ground below it.
        g.w[0].p.1 = low.1 - 0.5;
        g.b.p = low.mix(high, 0.5) + Y * (high.1 - low.1) * 0.5;
        g.pitch = -1.2;
        hold(&mut g, true, 0.4);
        assert!(g.arc.what == Struck::Water && g.charged[0] > 3., "{:?}", g.arc);
    }

    #[test]
    fn fuel_catches_fire() {
        let mut g = arena();
        g.round = ARC;
        let k = PROPS.iter().position(|(kind, _)| *kind == Prop::Barrel).unwrap();
        let p = PROPS[k].1;
        // Only the ground and the barrel, which is a solid like any other.
        g.w[0].p = p - Y * 0.5;
        g.w.push(Block { kind: Kind::Prop, ..bounds(p, PROPS[k].0.half()) });
        g.b.p = p + X * 3.;
        look(&mut g, p + Y * 0.4);
        assert!(g.props[k]);
        hold(&mut g, true, 0.3);
        assert!(g.arc.what == Struck::Metal && g.props[k], "not at once: {:?}", g.arc);
        hold(&mut g, true, 0.9);
        assert!(!g.props[k], "it went up: {:?}", g.arc);
    }

    #[test]
    fn armour_and_the_boss_take_longer_and_turrets_burn_out() {
        for (role, limit) in [(Role::Enforcer, PLATED), (Role::Voss, PLATED), (Role::Protector, WIRED)] {
            let mut g = ready(5.);
            g.guards[1].role = role;
            hold(&mut g, true, limit - 0.2);
            assert!(g.guards[1].up() && g.guards[1].stun > 0., "{role:?} {:?}", g.arc);
            hold(&mut g, true, 0.4);
            assert!(!g.guards[1].up() && g.guards[1].hp > 0, "{role:?} {:?}", g.arc);
        }
        let mut g = ready(5.);
        g.guards[1].role = Role::Turret;
        hold(&mut g, true, 0.9);
        assert!(g.guards[1].hp <= 0, "{:?}", g.arc);
    }

    #[test]
    fn it_trips_breakers() {
        let mut g = arena();
        g.round = ARC;
        let dev = level().devices.iter().find(|d| d.kind == Gadget::Breaker).unwrap();
        g.w[0].p.1 = dev.p.1 - 1.6;
        let floor = g.w[0].p.1 + g.w[0].h.1;
        g.w.push(Block { p: dev.p, h: V(0.2, 0.3, 0.1), kind: Kind::Machine });
        g.b.p = V(dev.p.0, floor, dev.p.2 + 3.);
        look(&mut g, dev.p);
        assert!(g.power[dev.circuit as usize]);
        hold(&mut g, true, 1.);
        assert!(!g.power[dev.circuit as usize], "{:?}", g.arc);
    }

    #[test]
    fn a_menu_leaves_no_arc_hanging_in_the_air() {
        let mut g = ready(5.);
        hold(&mut g, true, 0.5);
        g.menu = true;
        g.arc_out();
        assert!(!g.arc.lit && g.arc.on == 0.);
        g.menu = false;
        hold(&mut g, true, 0.3);
        assert!(!g.arc.lit, "the trigger was down all the time");
        // Switched on or not, it survives being saved.
        hold(&mut g, false, 0.1);
        hold(&mut g, true, 0.3);
        g.sounds.clear();
        let copy: Game = store::decode(&store::encode(&g)).unwrap();
        assert!(copy.arc == g.arc);
    }

    #[test]
    fn it_is_heard_and_seen() {
        let mut g = ready(5.);
        g.guards[1].b.p = V(7., 0., 2.);
        g.guards[1].face = V(-1., 0., 0.);
        g.w.push(Block { p: V(0., 1.5, 0.), h: V(1., 1.5, 0.1), kind: Kind::Concrete });
        look(&mut g, V(0., 1.4, 0.));
        hold(&mut g, true, 0.8);
        assert!(g.arc.grounded() && g.guards[1].mind != Mind::Routine);
        assert!(g.arc_light(g.arc.at + Z) > 0.4 && g.burns.len() == 1);
        run(&mut g, 2.);
        assert!(g.glints.is_empty() && g.arc_light(g.arc.at) == 0.);
    }
}

//! Throwing somebody who hangs over the player's shoulder.
//!
//! FIRE winds up, letting go of it throws. The longer it was held, up to a bit more than
//! half a second, the farther it goes. What leaves the shoulder is a limp body
//! (ragdoll.rs) that obeys the same walls, stairs, panes and railings as everybody else.
//! Whoever it hits goes down with it for a few seconds and gets up again, angry.
//! Enforcers and their like only stagger.
//!
//! A sleeper stays asleep, unless the fall was deep or ended in a fire. Then it was the
//! player who killed them, and the tally and a line on the screen say so.
use super::*;
use crate::ragdoll::{Blow, Joints};

data! {
    /// Somebody whose body goes wherever it is thrown: in flight, sliding, or lying
    /// where it ended up.
    struct Limp {
        /// Whose body, as a number in `Game::guards`.
        who: usize,
        joints: Joints,
        /// Where the rules thought the body was after the last step. If somebody else
        /// moved it since then, like a lift, the joints follow.
        at: V,
        /// Seconds since it began, seconds without moving, and whether it lies still.
        age: f32,
        rest: f32,
        still: bool,
        /// Seconds it hangs in the air without falling, by a hand or a foot.
        hang: f32,
        /// Thrown by the player and not at rest yet: from where? And was it lifted across
        /// a railing there? Arms and legs don't get caught on that one.
        from: Option<V>,
        over: bool,
        /// Whom it has hit already.
        met: Vec<usize>,
        /// Height it last fell from, and seconds until the next thud may be heard.
        top: f32,
        hush: f32,
        /// Somebody awake who was knocked over: seconds they stay down, and then how
        /// far they have got up, in seconds.
        daze: f32,
        rise: f32,
        /// The weapon is still in the hand, not on the back.
        grip: bool,
        /// On the back when they lie down: the way they get up.
        supine: bool,
        /// Somebody else moves the joints for now: the hands of an assassin (assassin.rs).
        led: bool,
    }
}
/// What the picture needs to know about a limp body. Travels along in [`Motion`].
#[derive(Clone, Copy, Debug)]
pub struct Droop {
    pub p: [V; ragdoll::JOINTS],
    /// 1 shows only the limp body, 0 only the ordinary animation.
    pub share: f32,
    /// Getting up: how much of somebody on one knee there is, and then of somebody who
    /// stands.
    pub knee: f32,
    pub stand: f32,
    /// Holding on to the weapon.
    pub grip: bool,
    /// Eyes open and the lights of the armour on: only knocked over.
    pub awake: bool,
    /// How far the head is turned on its neck, in radians.
    pub twist: f32,
    /// Seconds since the joints took over.
    pub age: f32,
}

/// Seconds FIRE has to be held for the farthest throw, and the shortest wind-up there is.
pub const FULL: f32 = 0.6;
pub const LEAST: f32 = 0.13;
/// Metres per second off the shoulder: a short press, a long one, and both with the
/// upgrade Strength.
const PACE: [(f32, f32); 2] = [(6.7, 7.9), (8.9, 10.2)];
/// Falling farther than this kills, in metres, counted from the top of the arc. So one
/// storey is survived, two are not. That is easy to learn, and whoever wants nobody dead can
/// still throw a sleeper off a gallery. Water breaks any fall.
const DEADLY: f32 = 7.;
/// Height of the middle of the body on the shoulder, and how far above a railing it has to
/// pass.
const SEAT: f32 = 1.42;
const OVER: f32 = 0.35;
/// How much of its speed a body loses on the floor, per second.
const DRAG: f32 = 0.8;
/// Faster than this it knocks people over, slower than this nobody notices.
const TOPPLE: f32 = 3.4;
const BUMP: f32 = 1.6;
/// Seconds somebody stays on the floor, and seconds it takes to get up.
const DOWN: f32 = 3.2;
const RISE: f32 = 1.9;
/// The part of that until they are on one knee, and how much of it can still be undone by
/// just letting go.
const KNEEL: f32 = 1.0;
pub(crate) const MELT: f32 = 0.45;

impl Poise {
    /// How far the body leans back to throw somebody, and how far it has gone into the
    /// throw. Both are 0 when nothing is thrown.
    pub fn throw(&self) -> (f32, f32) {
        let t = self.hurled;
        (smooth(self.heft), smooth(t / 0.13) * (1. - smooth((t - 0.16) / 0.46)))
    }
}

/// Too heavy or too well balanced to fall over.
fn sturdy(role: Role) -> bool {
    matches!(role, Role::Enforcer | Role::Warden | Role::Protector | Role::Hunter)
}

impl Game {
    // --- winding up and letting go ------------------------------------------

    /// FIRE while somebody hangs over the shoulder.
    pub fn wind_up(&mut self) {
        if self.windup.is_none() {
            self.windup = Some(0.);
            self.block = false;
        }
    }
    /// How much force has been gathered, 0..1.
    pub fn force(&self) -> f32 {
        self.windup.map_or(0., |t| ((t - LEAST) / (FULL - LEAST)).clamp(0., 1.))
    }
    /// Is anybody limp, and where are the joints?
    pub fn limp(&self, i: usize) -> Option<&Limp> {
        self.limps.iter().find(|l| l.who == i)
    }
    /// How the body would leave the shoulder with the force gathered so far.
    pub fn cast_off(&self) -> V {
        let d = self.shot();
        let (short, long) = PACE[self.has(Upgrade::Strength) as usize];
        let pace = short + (long - short) * self.force();
        // Lifting costs strength, and an arm always throws a little upwards.
        let pace = pace * (1. - 0.32 * d.1.max(0.));
        let mut v = d * pace + Y * (2.3 * (1. - d.1.abs())) + self.b.v.flat() * 0.4;
        // Whoever stands at a railing and looks at the street below wants the body down
        // there, not against the rail and back at their own feet. So it is lifted across.
        if let Some((far, top)) = self.rail_ahead(v) {
            // Never so slow that it would come down on the rail.
            let along = v.flat().len().max(2.8);
            let t = (far + 0.1) / along;
            let up = (top + OVER - (SEAT - 0.5 * self.low)) / t + 0.5 * ragdoll::PULL * t;
            v = v.flat().unit() * along + Y * v.1.max(up.min(5.));
        }
        v
    }
    /// A railing right in front of somebody who throws along `v`, with a drop behind it:
    /// how far away it is, and how high above the feet it ends.
    fn rail_ahead(&self, v: V) -> Option<(f32, f32)> {
        let way = v.flat().unit();
        let knee = self.b.p + Y * 0.6;
        let near = |b: &&Block| b.kind == Kind::Rail && (0.6..1.3).contains(&(b.top() - self.b.p.1));
        let rail = self.w.iter().filter(near).map(|b| (b.ray(self.b.p + Y * (b.top() - self.b.p.1 - 0.05), way), b));
        let (far, b) = rail.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|r| r.0 < 1.3)?;
        // The way across has to be free, and the floor has to end there.
        let beyond = knee + way * (far + 0.7);
        let high = V(beyond.0, b.top() + 0.5, beyond.2);
        let open = clear(&self.w, self.b.p + Y * (SEAT - 0.5 * self.low), high) && below(&self.w, V(beyond.0, self.b.p.1 + 0.1, beyond.2), 3.) > 0.9;
        open.then_some((far, b.top() - self.b.p.1))
    }
    /// The way of the middle of the body through the air, up to the first thing in it:
    /// points a twentieth of a second apart, and which way the surface looks at the end.
    pub fn arch(&self) -> (Vec<V>, Option<V>) {
        const STEP: f32 = 0.05;
        let w = self.scene();
        let f = self.dir().flat().unit();
        let mut p = self.b.p + Y * (SEAT - 0.5 * self.low) - self.right() * 0.1 + f * 0.1;
        let mut v = self.cast_off();
        // Only what is near the plane of the throw can be in the way.
        let flat = v.flat().unit();
        let side = V(-flat.2, 0., flat.0);
        let w: Vec<Block> = w
            .into_iter()
            .filter(|s| {
                let (d, reach) = (s.p - p, s.h.0 + s.h.2 + 0.1);
                d.dot(side).abs() < reach && d.dot(flat) > -reach
            })
            .collect();
        let mut way = vec![p];
        for _ in 0..70 {
            let next = p + v * STEP - Y * (0.5 * ragdoll::PULL * STEP * STEP);
            v.1 -= ragdoll::PULL * STEP;
            let d = next - p;
            let near = w.iter().map(|b| (b.ray(p, d.unit()), b)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((t, b)) = near.filter(|n| n.0 < d.len()) {
                let at = p + d.unit() * t;
                way.push(at);
                return (way, Some(b.face(at, d.unit())));
            }
            way.push(next);
            p = next;
        }
        (way, None)
    }
    /// Gather force while FIRE is held, throw when it is let go.
    pub fn winding(&mut self, dt: f32, keys: &[u8]) {
        let Some(t) = self.windup else { return };
        let busy = self.grab.is_some() || self.remote.is_some() || self.pounce.is_some() || self.haul.is_some();
        if self.carry.is_none() || busy || self.hp <= 0. {
            self.windup = None;
            return;
        }
        self.windup = Some((t + dt).min(9.));
        let held = keys.get(keys::FIRE as usize).is_some_and(|k| *k != 0);
        if t + dt >= LEAST && !held {
            self.heave();
        }
    }
    /// Let somebody slide off the shoulder, onto the floor right ahead.
    pub fn lay_down(&mut self, i: usize) {
        let f = self.dir().flat().unit();
        let mut joints = Joints::slung(self.b.p - Y * 0.5, f);
        joints.squeeze(self.b.p + Y * 0.9, &self.scene());
        joints.push(f * 1.5 + self.b.v.flat() * 0.5);
        joints.spin(self.right() * -1.2 + Y * 0.8);
        // Quietly: the hands stay on it until it lies there.
        self.go_limp(i, joints, None, 1.2);
        self.guards[i].face = f;
    }
    /// From now on the joints decide where this body is. No thud for `hush` seconds.
    pub fn go_limp(&mut self, i: usize, joints: Joints, from: Option<V>, hush: f32) {
        self.let_drop(i);
        self.limps.push(Limp {
            who: i,
            at: joints.place(),
            top: joints.core().1,
            joints,
            age: 0.,
            rest: 0.,
            still: false,
            hang: 0.,
            from,
            over: false,
            met: Vec::new(),
            hush,
            daze: 0.,
            rise: 0.,
            grip: false,
            supine: false,
            led: false,
        });
        self.guards[i].motion.set(Act::Fall);
        // The rules learn at once where it is, or it would look as if a lift had moved it.
        self.follow(self.limps.len() - 1);
    }
    /// Off the shoulder.
    fn heave(&mut self) {
        let v = self.cast_off();
        self.windup = None;
        let Some(i) = self.carry.take() else { return };
        let (d, f) = (self.dir(), self.dir().flat().unit());
        let seat = self.b.p - Y * (0.62 * self.low);
        let mut joints = Joints::slung(seat, f);
        // The space the player stands in is free. From there outwards.
        let (over, from) = (self.rail_ahead(v).is_some(), self.b.p);
        let mut scene = self.scene();
        scene.retain(|b| !(over && railing_at(b, from)));
        joints.squeeze(self.b.p + Y * (1.25 - 0.45 * self.low), &scene);
        joints.push(v);
        // Like a sack: it turns crosswise, belly down, and rolls a little. Turned over the
        // head it would fly along upright, and nobody without strength does that.
        let r = |k: u32| chance(self.beat.wrapping_mul(7).wrapping_add(k)) * 2. - 1.;
        joints.spin(self.right() * (0.5 + 0.9 * r(1)) + Y * (3.4 + 1.0 * r(2)) + f * (1.4 * r(3)));
        self.go_limp(i, joints, Some(self.b.p), 0.);
        self.limps.last_mut().unwrap().over = over;
        // Nobody has found this body yet: it is somewhere else now.
        self.guards[i].found = false;
        self.guards[i].face = f;
        self.poise.hurled = 0.;
        self.cool = 0.45;
        self.b.v = self.b.v - d.flat() * 0.7;
        self.sounds.push(Cue::Heave);
        self.noise.push((self.b.p, 4.));
    }
    /// This body is an ordinary one again: carried, or on its feet.
    pub fn let_drop(&mut self, i: usize) {
        self.limps.retain(|l| l.who != i);
    }

    // --- limp bodies --------------------------------------------------------

    /// Move everybody who is limp by one step.
    pub fn droop(&mut self, dt: f32, scene: &[Block]) {
        if dt <= 0. {
            return;
        }
        let mut n = 0;
        while n < self.limps.len() {
            // Somebody else takes over: picked up, or grabbed while on the floor.
            let i = self.limps[n].who;
            let taken = self.carry == Some(i)
                || self.grab.is_some_and(|g| g.0 == i);
            if taken || i >= self.guards.len() || self.limps[n].rise >= RISE {
                self.limps.remove(n);
                continue;
            }
            // Whoever the player has just landed on is pushed to the floor (finisher.rs).
            let dt = self.press(n).unwrap_or(dt);
            self.flop(n, dt, scene);
            n += 1;
        }
    }
    /// Somebody loses all strength in the middle of getting up. Early on they are still
    /// more limp than not and simply stay that way. Later the ordinary fall takes over,
    /// from the very pose they had reached.
    fn sink(&mut self, n: usize, dt: f32) {
        let l = &mut self.limps[n];
        (l.daze, l.still, l.rest) = (0., true, 1.);
        if l.rise < MELT {
            l.rise = (l.rise - dt * 3.).max(0.);
        } else {
            l.rise = RISE;
            // From the knees down again.
            let m = &mut self.guards[l.who].motion;
            (m.last, m.last_time, m.time, m.blend) = (Act::Cower, 0., 0.25, 0.);
        }
    }
    /// Tell the rules where body number `n` is.
    fn follow(&mut self, n: usize) {
        let l = &mut self.limps[n];
        l.at = l.joints.place();
        let g = &mut self.guards[l.who];
        g.b.p = l.at;
        g.b.v = O;
        g.b.ground = l.still;
    }

    fn flop(&mut self, n: usize, dt: f32, scene: &[Block]) {
        let i = self.limps[n].who;
        let awake = self.guards[i].up();
        if !awake && self.limps[n].rise > 0. {
            // Struck down again while getting up: back to the floor, not up for a bow.
            return self.sink(n, dt);
        }
        if self.limps[n].rise > 0. || awake && self.limps[n].still && self.limps[n].daze <= 0. {
            return self.get_up(n, dt, scene);
        }
        let g = &self.guards[i];
        let (moved, pushed) = (g.b.p - self.limps[n].at, g.b.v);
        let l = &mut self.limps[n];
        if l.led {
            l.age += dt;
            // The dead on a chair stay there until something pushes them.
            if !l.still || moved.len() < 1e-4 && pushed.len() < 0.6 {
                return self.follow(n);
            }
            l.led = false;
        }
        // Lifts move bodies, explosions and Impulse push them.
        if moved.len() > 1e-4 {
            l.joints.shift(moved);
        }
        if pushed.len() > 0.05 {
            l.joints.push(pushed);
            l.joints.spin(V(pushed.2, 0., -pushed.0) * 0.25);
            (l.still, l.rest) = (false, 0.);
        }
        // Flames (blaze.rs) kill whoever lands in them. Say so, it was the player's throw.
        let at = l.at;
        if self.guards[i].hp > 0 && self.fires.iter().any(|f| f.vigor() > 0.4 && f.touches(at, 0.22)) {
            self.strike(i, 99, O, false);
            if !self.guards[i].boss && !self.guards[i].machine() {
                self.say("BURNED TO DEATH");
            }
        }
        let l = &mut self.limps[n];
        l.hush = (l.hush - dt).max(0.);
        l.daze = (l.daze - dt).max(0.);
        if l.still {
            // Now and then look whether the ground is still there.
            let look = (self.beat + i as u32 * 5).is_multiple_of(30);
            if look && (!l.joints.supported(scene) || l.joints.buried(scene)) {
                (l.still, l.rest) = (false, 0.);
                l.top = l.joints.core().1;
            }
            return self.follow(n);
        }
        l.age += dt;
        let speed = l.joints.speed();
        let mut near = l.joints.around(scene);
        if let (true, Some(from)) = (l.over && l.age < 0.9, l.from) {
            near.retain(|(_, b)| !railing_at(b, from));
        }
        let (blow, touches) = l.joints.step(&near, dt);
        l.top = l.top.max(l.joints.core().1);
        let slope = if touches >= 2 && l.age < 8. { l.joints.downhill(&near) } else { None };
        if let Some(way) = slope.filter(|_| speed.len() > 0.35) {
            // Down a flight of stairs it keeps tumbling, faster the steeper it is, and
            // over the side it happens to lie on.
            if speed.dot(way.unit()) < 2.4 {
                l.joints.push(way * (7.5 * dt));
                l.joints.spin(ragdoll::cross(Y, way) * (9. * dt));
            }
            l.rest = 0.;
        } else if touches >= 2 {
            // Clothes and slack limbs drag on the floor: a body does not roll like a barrel.
            l.joints.soothe(DRAG * dt);
        }
        // The longer it lies there, the less it moves. Nothing twitches forever.
        if touches >= 3 && l.joints.speed().len() < 1.2 {
            l.rest += dt;
            l.joints.soothe((0.6 + 5. * l.rest) * dt);
        } else {
            l.rest = (l.rest - dt * 2.).max(0.);
        }
        let done = l.rest > 0.35 && l.joints.calm() || l.rest > 2.6;
        let core = l.joints.core();
        // Nobody limp can hold on to anything. A body that dangles from a ledge or a railing,
        // by a hand or a foot on the far side of it, comes free and falls.
        let hangs = touches > 0 && l.joints.speed().1.abs() < 0.8 && below(scene, core, 1.2) > 1.2;
        l.hang = if hangs { l.hang + dt } else { 0. };
        if l.hang > 0.3 {
            l.hang = 0.;
            l.joints.squeeze(core, &near.iter().map(|(_, b)| *b).collect::<Vec<_>>());
        }
        self.follow(n);
        if let Some(b) = blow {
            self.thud(n, b, speed, scene.len());
        }
        self.collide(n, speed);
        // Water takes the speed out of everything, and it splashes with the first limb.
        let deep = self.limps[n].joints.p.iter().filter(|p| self.pool_at(**p).is_some()).count();
        if deep > 0 {
            let l = &mut self.limps[n];
            if speed.1 < -2.5 && l.hush <= 0. {
                l.hush = 0.4;
                self.sounds.push(Cue::Splash(core));
                self.noise.push((core, 8.));
            }
            let l = &mut self.limps[n];
            l.joints.soothe(5. * dt * deep as f32 / ragdoll::JOINTS as f32);
            l.top = core.1;
        }
        if self.limps[n].from.is_some() && (self.beat + i as u32).is_multiple_of(6) {
            self.witness(n);
        }
        // The open drop between the towers. Nobody comes back from there.
        if core.1 < -14. {
            self.lost(n);
        } else if done {
            let l = &mut self.limps[n];
            (l.still, l.from) = (true, None);
            l.joints.v = [O; ragdoll::JOINTS];
            self.guards[i].b.ground = true;
        }
    }
    /// Gone for good. The body stays down there, out of everybody's way.
    fn lost(&mut self, n: usize) {
        let i = self.limps[n].who;
        let ours = self.limps[n].from.is_some();
        let l = &mut self.limps[n];
        (l.still, l.from) = (l.joints.core().1 < -40., None);
        if self.guards[i].hp > 0 {
            self.strike(i, 99, O, false);
            if !self.guards[i].boss {
                self.say("LOST TO THE DEPTHS   /   NOBODY SURVIVES THAT");
            }
        } else if ours {
            self.say("LOST TO THE DEPTHS");
        }
    }

    /// The body hits something solid.
    fn thud(&mut self, n: usize, b: Blow, speed: V, count: usize) {
        let i = self.limps[n].who;
        // The scene has its own thud, and nobody is pushed through a pane.
        if self.pressed_down(i) {
            return;
        }
        let from = self.limps[n].from;
        // Knocked over by the player, and then down the shaft: that is their doing too.
        let dazed = self.limps[n].daze > 0.;
        let crates = count - self.boxes.len();
        // Panes and grilles give way. Most of the speed is still there afterwards.
        if b.block < self.w.len() {
            let kind = self.w[b.block].kind;
            if kind == Kind::Glass && b.speed > 2.2 || kind == Kind::Vent && b.speed > 5. {
                self.shatter(b.block, wade::barge(&self.w[b.block], &self.limps[n], speed));
                let l = &mut self.limps[n];
                l.joints.v = [speed * 0.78; ragdoll::JOINTS].map(|v| v);
                l.joints.spin(V(b.normal.2, 0., -b.normal.0) * 1.6);
                l.rest = 0.;
                return;
            }
        } else if let Some(k) = b.block.checked_sub(crates).filter(|k| *k < self.boxes.len()) {
            // A crate is heavier than a person.
            let push = b.normal * -(b.speed * 0.3).min(3.);
            self.boxes[k].v = self.boxes[k].v + V(push.0, push.1.max(0.), push.2);
        }
        if b.speed > 2.5 {
            self.crack_lamp(b.at);
            self.jolt(b.at, 0.5);
            for c in &mut self.cams {
                if (c.p - b.at).len() < 0.55 && !c.dead {
                    c.off = c.off.max(12.);
                    c.mine = 0.;
                    self.sounds.push(Cue::Spark(c.p));
                }
            }
        }
        // How deep was that? Counted from the last time it lay on something.
        let floor = b.normal.1 > 0.6;
        let core = self.limps[n].joints.core();
        let fallen = self.limps[n].top - core.1;
        if floor && b.speed > 1. {
            self.limps[n].top = core.1;
        }
        if self.limps[n].hush <= 0. && b.speed > 1.8 {
            let loud = (b.speed / 11.).clamp(0.1, 1.);
            self.limps[n].hush = 0.16;
            self.sounds.push(if b.speed > 6.5 { Cue::Slam(b.at, loud) } else { Cue::Body(b.at) });
            self.noise.push((b.at, 3. + 9. * loud));
        }
        if floor && fallen > DEADLY && b.speed > 6. && self.pool_at(b.at + Y * 0.1).is_none() {
            // Glass floors do not hold that either.
            self.shatter_near(b.at, 0.4, 5.);
            if self.guards[i].hp > 0 {
                self.strike(i, 99, O, false);
                if (from.is_some() || dazed) && !self.guards[i].boss {
                    self.say("THE FALL KILLED THEM");
                }
            }
        }
    }

    /// The body flies into somebody.
    fn collide(&mut self, n: usize, speed: V) {
        let l = &self.limps[n];
        let Some(from) = l.from else { return };
        let pace = speed.len();
        if pace < BUMP {
            return;
        }
        let hit = (0..self.guards.len()).find(|&j| {
            let g = &self.guards[j];
            if j == l.who || !g.up() || l.met.contains(&j) || self.limp(j).is_some() {
                return false;
            }
            // As thick as an arm at least, or it would slip past a drone.
            let zone = bounds(g.b.p - Y * 0.13, g.size() + V(0.13, 0.13, 0.13));
            // Only somebody it moves towards.
            (g.b.p + Y * g.size().1 - l.joints.core()).flat().dot(speed) > 0. && l.joints.p.iter().any(|p| zone.holds(*p))
        });
        let Some(j) = hit else { return };
        self.limps[n].met.push(j);
        let at = self.guards[j].b.p + Y;
        // Two people share the speed of one.
        let kept = if sturdy(self.guards[j].role) { 0.72 } else { 0.5 };
        self.limps[n].joints.push(speed * -kept);
        self.sounds.push(Cue::Body(at));
        self.noise.push((at, 7.));
        self.bowl_over(j, speed, from);
    }
    /// Somebody gets a whole person in the chest.
    fn bowl_over(&mut self, j: usize, speed: V, from: V) {
        let pace = speed.len();
        let push = speed.flat() * 0.45 + Y * 1.2;
        let g = &self.guards[j];
        if g.freed {
            return;
        }
        if g.machine() {
            self.sounds.push(Cue::Crash(g.b.p, 0.4));
            self.batter(j, if pace > TOPPLE { 2 } else { 1 }, push, true);
            let g = &mut self.guards[j];
            g.stun = g.stun.max(3.);
            if self.guards[j].hp <= 0 {
                self.say("DESTROYED");
            }
            return;
        }
        if g.dormant {
            return self.rouse(j);
        }
        let heavy = sturdy(g.role);
        let puppet = g.turned > 0.;
        let civil = !g.hostile();
        let role = g.role;
        let g = &mut self.guards[j];
        if !puppet {
            // They have seen where it came from.
            g.known = from;
            g.focus = from + Y;
            g.attention = 4.;
            g.alert = g.alert.max(if civil { 0.6 } else { 0.9 });
        }
        g.path.clear();
        g.aim = 0.;
        if heavy || pace < TOPPLE {
            // The mighty take one step back.
            let sway = if heavy { 1.3 } else { 1. };
            g.stun = g.stun.max(sway * (pace / 5.).clamp(0.5, 1.));
            g.b.v = push * if heavy { 0.4 } else { 0.8 };
            g.motion.set(Act::Stagger);
            if role == Role::Enforcer {
                self.say("ENFORCER STAGGERED");
            }
        } else {
            let mut joints = Joints::standing(g.b.p, g.face);
            joints.push(push);
            // The blow lands on the trunk. Head, arms and legs are left behind, so the
            // body folds around it instead of tipping over like a plank.
            for (k, v) in joints.v.iter_mut().enumerate() {
                *v = *v + push.flat() * if k < ragdoll::HEAD { 0.45 } else { -0.35 };
            }
            // Hit high up, so the feet stay behind for a moment.
            let out = speed.flat().unit();
            joints.spin(V(out.2, 0., -out.0) * (1.4 + 0.25 * pace).min(3.4));
            let daze = DOWN + (pace - TOPPLE).min(4.) * 0.35;
            g.stun = daze + RISE + 0.2;
            g.seated = 0.;
            self.go_limp(j, joints, None, 0.1);
            if let Some(l) = self.limps.last_mut() {
                (l.daze, l.grip) = (daze, true);
            }
            self.say("KNOCKED DOWN");
        }
        self.speak(j, Bark::Pain);
        if puppet {
            return;
        }
        if civil {
            self.panic(j, from);
        } else if self.guards[j].mind != Mind::Combat {
            self.think(j, Mind::Search);
        }
    }

    /// Whoever sees a person fly through the air knows that something is wrong.
    fn witness(&mut self, n: usize) {
        let l = &self.limps[n];
        let (i, at, Some(from)) = (l.who, l.joints.core(), l.from) else { return };
        if l.joints.speed().len() < 1.5 || self.guards[i].found {
            return;
        }
        let who = (0..self.guards.len()).find(|&j| {
            let g = &self.guards[j];
            let to = at - g.head();
            j != i
                && g.up()
                && !g.machine()
                && !g.dormant
                && !g.freed
                && g.stun <= 0.
                && g.turned <= 0.
                && g.role != Role::Subject
                && to.len() < 18.
                && (g.face.dot(to.flat().unit()) > 0.25 || to.len() < 2.5)
                && visible(&self.w, g.head(), at)
        });
        let Some(j) = who else { return };
        self.guards[i].found = true;
        self.tally.found += 1;
        if !self.guards[j].hostile() {
            return self.panic(j, from);
        }
        self.speak(j, Bark::BodyFound);
        let g = &mut self.guards[j];
        g.known = from;
        g.focus = at;
        g.attention = 4.;
        g.alert = g.alert.max(0.8);
        self.heat = (self.heat + 1).min(3);
        if self.guards[j].mind != Mind::Combat {
            self.think(j, Mind::Search);
        }
    }

    // --- getting up again ---------------------------------------------------

    /// Somebody who was only knocked over finds their feet: from the way they lie there
    /// onto one knee, with the hips where they are, and then upright.
    fn get_up(&mut self, n: usize, dt: f32, scene: &[Block]) {
        let l = &mut self.limps[n];
        let i = l.who;
        if l.rise <= 0. {
            let j = &l.joints;
            let (hips, chest) = j.fronts();
            l.supine = (hips + chest).1 > 0.;
            // Falling on the back the head lies behind, falling forwards it lies ahead.
            let up = (j.p[ragdoll::HEAD] - j.mid(ragdoll::HIP)).flat().unit();
            let face = if up == O { self.guards[i].face } else { up * if l.supine { -1. } else { 1. } };
            let hips = j.mid(ragdoll::HIP);
            let g = &mut self.guards[i];
            g.face = face;
            g.b.p = foothold(scene, hips, g.b.p);
            g.b.v = O;
        }
        l.rise += dt;
        let g = &mut self.guards[i];
        g.stun = g.stun.max(RISE - l.rise + 0.05);
        g.motion.act = Act::Fall;
        g.motion.last = Act::Fall;
        g.motion.blend = 1.;
        g.motion.supine = if l.supine { 1 } else { -1 };
        (g.motion.time, g.motion.last_time) = (1.3, 1.3);
        l.at = g.b.p;
        // Ordinary physics from here on, in case the floor leaves.
        let near = near(scene, g.b.p, HUMAN, 0.9);
        step(&mut g.b, HUMAN, &near, dt);
        g.b.v = Y * g.b.v.1;
        l.at = g.b.p;
        if l.rise >= RISE {
            g.stun = 0.;
            g.motion.supine = 0;
            // Exactly the pose they have by now, so there is nothing to fade.
            (g.motion.act, g.motion.last) = (Act::Alert, Act::Alert);
            (g.motion.time, g.motion.last_time) = (0., 0.);
        }
    }
    /// The space somebody takes up for a shot: people who lie there are low and long.
    pub fn figure(&self, i: usize) -> Block {
        match self.limp(i) {
            Some(l) if l.rise < MELT => l.joints.extent(),
            _ => bounds(self.guards[i].b.p, self.guards[i].size()),
        }
    }
    /// What the picture shows of somebody limp, relative to where they are drawn.
    pub fn drooping(&self, i: usize) -> Option<Droop> {
        let l = self.limp(i)?;
        let quick = if self.finish.is_some_and(|f| f.victim == i) { 0.05 } else { 0.12 };
        let fresh = if l.grip || self.last(i).is_some() { smooth(l.age / quick) } else { 1. };
        let knee = smooth((l.rise - 0.05) / (KNEEL - 0.05));
        let stand = smooth((l.rise - KNEEL * 0.92) / (RISE - KNEEL * 0.92));
        let at = self.guards[i].b.p;
        Some(Droop { p: l.joints.p.map(|p| p - at), share: fresh, knee, stand, grip: l.grip, awake: self.guards[i].up(), twist: self.last(i).map_or(0., |l| l.twist), age: l.age })
    }
}

/// Is this the railing right in front of somebody who stands at `from`?
fn railing_at(b: &Block, from: V) -> bool {
    let d = (b.p - from).abs() - b.h;
    b.kind == Kind::Rail && V(d.0.max(0.), d.1.max(0.), d.2.max(0.)).len() < 1.5
}
/// Slow start, slow end.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A place to stand near somebody who lies with the hips at `q`: as close as possible,
/// with room for a whole person and a floor below.
pub fn foothold(scene: &[Block], q: V, or: V) -> V {
    let mut best: Option<(f32, V)> = None;
    for ring in 0..7 {
        let far = ring as f32 * 0.16;
        for k in 0..if ring == 0 { 1 } else { 12 } {
            let a = k as f32 * std::f32::consts::TAU / 12.;
            let at = q + V(a.sin(), 0., a.cos()) * far + Y * 0.25;
            let drop = below(scene, at, 2.2);
            if drop >= 2.2 {
                continue;
            }
            let p = at - Y * (drop - 0.002);
            let cost = far + drop * 0.3;
            if best.is_none_or(|b| cost < b.0) && !scene.iter().any(|s| s.overlaps(bounds(p, HUMAN))) && clear(scene, q, at) {
                best = Some((cost, p));
            }
        }
    }
    best.map_or(or, |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    const HOUSE: usize = 1;

    /// An empty stage: a big floor high above the town, somebody asleep over the
    /// player's shoulder, and room for walls.
    fn stage() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.pitch = 0.;
        g.guards.truncate(3);
        g.boxes.clear();
        g.w.push(Block::new(V(0., 199.5, 0.), V(30., 0.5, 30.)));
        g.b.p = V(0., 200., 0.);
        g.b.ground = true;
        for i in 0..3 {
            g.guards[i].b.p = V(-20. - i as f32 * 2., 200., 20.);
            g.guards[i].role = Role::Guard;
            g.guards[i].hp = 2;
            g.guards[i].wait = 999.;
        }
        g.guards[HOUSE].sleep = true;
        g.carry = Some(HOUSE);
        g.run(0.2, &[]);
        g
    }
    impl Game {
        fn run(&mut self, seconds: f32, keys: &[usize]) {
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            for _ in 0..(seconds / DT).round() as usize {
                self.tick(DT, &down);
            }
        }
        /// Hold FIRE that long, then watch until the body lies still.
        fn throw(&mut self, held: f32) {
            self.attack(false);
            self.run(held, &[keys::FIRE as usize]);
            self.lie_still();
        }
        fn lie_still(&mut self) {
            for i in 0..1200 {
                self.tick(DT, &[0; 512]);
                if i > 30 && self.limps.iter().all(|l| l.still) {
                    return;
                }
            }
            panic!("it never comes to rest: {:?}", self.limps.iter().map(|l| (l.rest, l.joints.speed(), l.joints.core())).collect::<Vec<_>>());
        }
        /// The farthest throw, at once.
        fn cast_far(&mut self) {
            self.windup = Some(FULL);
            self.heave();
        }
        fn thrown(&self) -> V {
            self.limp(HOUSE).map_or(self.guards[HOUSE].b.p, |l| l.joints.core())
        }
    }

    #[test]
    fn a_longer_wind_up_and_strength_throw_farther() {
        // Never twice the same, so look at a dozen throws each: the middle of them, and the
        // shortest and the longest.
        for (strong, held, least, most) in [(false, 0., 4., 5.2), (false, 0.6, 5., 6.2), (true, 0., 6.3, 7.6), (true, 0.6, 7.4, 9.)] {
            let mut all: Vec<f32> = (0..12)
                .map(|n| {
                    let mut g = stage();
                    g.owned[Upgrade::Strength as usize] = strong;
                    g.run(0.05 * n as f32, &[]);
                    g.throw(held);
                    let far = (g.thrown() - V(0., 200., 0.)).flat();
                    assert!(far.unit().dot(g.dir()) > 0.94, "straight ahead: {far:?}");
                    assert!(g.carry.is_none() && g.windup.is_none() && g.guards[HOUSE].sleep, "still asleep");
                    assert_eq!((g.tally.kills, g.tally.civilians), (0, 0));
                    far.len()
                })
                .collect();
            all.sort_by(f32::total_cmp);
            let middle = all.iter().sum::<f32>() / 12.;
            println!("strong {strong}, held {held}: {middle:.2} {all:.1?}");
            assert!((least..most).contains(&middle), "strong {strong}, held {held}: {middle} m");
            assert!(all[0] > middle * 0.65 && all[11] < middle * 1.55, "strong {strong}, held {held}: {all:.1?}");
        }
        // Upwards it does not get as far.
        let mut g = stage();
        g.pitch = 0.9;
        g.throw(0.6);
        assert!((g.thrown() - g.b.p).flat().len() < 4.);
    }

    #[test]
    fn a_body_at_rest_lies_flat_in_one_piece() {
        for turn in 0..12 {
            let mut g = stage();
            g.yaw = turn as f32 * 0.52;
            g.throw(0.05 * turn as f32);
            let j = g.limps[0].joints;
            assert!(j.p.iter().all(|p| (199.99..200.75).contains(&p.1)), "{turn}: {:?}", j.p);
            let (hips, neck) = (j.mid(ragdoll::HIP), j.mid(ragdoll::SHOULDER));
            assert!((0.34..0.56).contains(&(hips - neck).len()), "{turn}: a back of {} m", (hips - neck).len());
            for (a, b, long) in [(0, 10, 0.381), (10, 12, 0.378), (3, 6, 0.272), (6, 8, 0.33), (11, 13, 0.378)] {
                let now = (j.p[a] - j.p[b]).len();
                assert!((now - long).abs() < 0.05, "{turn}: bone {a}-{b} is {now} m");
            }
            // And it stays exactly like that.
            g.run(2., &[]);
            assert!((g.limps[0].joints.core() - j.core()).len() < 0.02, "{turn}: it creeps");
        }
    }

    #[test]
    fn nobody_ends_up_in_or_behind_a_wall() {
        for turn in 0..16 {
            let mut g = stage();
            // A small room with thin walls and a post, and the player close to one of them.
            let house = V(0., 201., 0.);
            for (p, h) in [(X * 1.6, V(0.05, 1., 1.8)), (X * -1.6, V(0.05, 1., 1.8)), (Z * 1.8, V(1.6, 1., 0.05)), (Z * -1.8, V(1.6, 1., 0.05)), (V(0.8, 0., 0.8), V(0.1, 1., 0.1))] {
                g.w.push(Block::new(house + p, h));
            }
            g.w.push(Block::new(house + Y * 1.3, V(1.7, 0.2, 1.9)));
            g.b.p = V(-1.2, 200., -1.3);
            g.yaw = turn as f32 * 0.4;
            g.throw(0.6);
            let j = g.limps[0].joints;
            for p in j.p {
                assert!(p.0.abs() < 1.56 && p.2.abs() < 1.76 && (200. ..202.2).contains(&p.1), "{turn}: {p:?}");
            }
        }
    }

    #[test]
    fn it_goes_through_glass_over_railings_and_off_edges() {
        let mut g = stage();
        let n = g.w.len();
        g.w.push(Block { kind: Kind::Glass, ..Block::new(V(0., 201.2, -2.), V(2., 1.2, 0.02)) });
        g.throw(0.6);
        assert_eq!(g.w[n].p, Block::GONE.p, "the pane holds");
        assert!(g.thrown().2 < -2.6, "{:?}", g.thrown());
        // Over a railing with a drop of two metres behind it.
        let mut g = stage();
        g.w.pop();
        g.w.push(Block::new(V(0., 199.5, 0.), V(5., 0.5, 2.)));
        g.w.push(Block { kind: Kind::Rail, ..Block::new(V(0., 200.55, -1.97), V(5., 0.55, 0.03)) });
        g.w.push(Block::new(V(0., 197.5, 0.), V(30., 0.5, 30.)));
        g.b.p.2 = -0.9;
        g.throw(0.6);
        assert!(g.thrown().1 < 198.8 && g.thrown().2 < -2.2, "{:?}", g.thrown());
        assert!(g.guards[HOUSE].hp > 0 && g.guards[HOUSE].sleep, "that much one survives");
    }

    /// At a railing, looking at somebody in the street below: whatever the angle and the
    /// force, the body gets across and comes down where the ring was.
    #[test]
    fn a_railing_is_no_obstacle_for_whoever_looks_down_over_it() {
        for (pitch, gap, held) in [(-0.2, 0.4, 0.6), (-0.6, 0.4, 0.6), (-1., 0.4, 0.6), (-1.2, 0.6, 0.6), (-0.6, 0.9, 0.), (-0.35, 0.7, 0.3), (-0.8, 0.5, 0.)] {
            for n in 0..6 {
                let mut g = stage();
                g.w.pop();
                g.w.push(Block::new(V(0., 199.5, 0.), V(5., 0.5, 2.)));
                g.w.push(Block { kind: Kind::Rail, ..Block::new(V(0., 200.55, -1.97), V(5., 0.55, 0.03)) });
                g.w.push(Block::new(V(0., 195.5, 0.), V(30., 0.5, 30.)));
                g.b.p.2 = -1.94 + gap;
                g.pitch = pitch;
                g.run(0.05 * n as f32, &[]);
                g.windup = Some(held);
                let (way, _) = g.arch();
                let ring = *way.last().unwrap();
                assert!(ring.1 < 196.1, "the ring is at {ring:?} for {pitch} {gap} {held}");
                g.heave();
                g.run(2., &[]);
                let end = g.thrown();
                // A flat throw slides on for a bit after it has come down.
                let on = ring.2 - end.2;
                assert!(end.1 < 196.6 && (-1.2..2.8).contains(&on) && end.0.abs() < 1.5, "{pitch} {gap} {held}: the ring is at {ring:?}, the body at {end:?}");
            }
        }
    }

    #[test]
    fn deep_falls_kill_and_count() {
        // One storey hurts, two kill.
        let mut g = stage();
        g.w.push(Block::new(V(0., 194.5, 0.), V(60., 0.5, 60.)));
        g.b.p.2 = -29.2;
        g.throw(0.6);
        assert!(g.guards[HOUSE].hp > 0 && g.guards[HOUSE].sleep && g.tally.kills == 0, "{}", g.msg);
        let mut g = stage();
        g.w.push(Block::new(V(0., 189.5, 0.), V(60., 0.5, 60.)));
        g.b.p.2 = -29.2;
        g.throw(0.6);
        assert!(g.guards[HOUSE].hp <= 0 && g.tally.kills == 1);
        assert!(g.msg.contains("KILLED"), "{}", g.msg);
        // Voss counts as killed, and a dead body is not killed twice.
        let mut g = stage();
        g.w.push(Block::new(V(0., 189.5, 0.), V(60., 0.5, 60.)));
        g.guards[0].sleep = true;
        g.guards[0].boss = true;
        g.guards[HOUSE].hp = 0;
        g.b.p.2 = -29.2;
        g.throw(0.6);
        assert_eq!(g.tally.kills, 0);
        g.carry = Some(0);
        g.throw(0.6);
        assert_eq!((g.fate, g.tally.kills), (Fate::Killed, 1));
        // Into the depths between the towers.
        let mut g = stage();
        g.b.p = V(60., 0.5, -90.);
        g.w.fill(Block::GONE);
        g.w.push(Block::new(V(60., 0., -90.), V(1., 0.5, 1.)));
        g.b.p.1 = 0.5;
        g.throw(0.6);
        assert!(g.guards[HOUSE].hp <= 0 && g.msg.contains("DEPTHS"), "{}", g.msg);
    }

    #[test]
    fn whoever_is_hit_goes_down_and_gets_up_again() {
        let mut g = stage();
        g.cloak = 0.;
        g.guards[2].b.p = V(0., 200., -2.6);
        g.guards[2].face = Z * -1.;
        g.owned[Upgrade::Strength as usize] = true;
        g.attack(false);
        g.run(0.6, &[keys::FIRE as usize]);
        g.run(1., &[]);
        assert!(g.guards[2].up() && g.guards[2].stun > 1. && g.limp(2).is_some());
        assert!(g.guards[2].head().1 - 1.45 < 200.4 && g.limp(2).unwrap().joints.p[ragdoll::HEAD].1 < 200.8, "on the floor");
        let mut last = g.guards[2].b.p;
        for _ in 0..(8. / DT) as usize {
            g.cloak = 9.;
            g.tick(DT, &[0; 512]);
            // Afterwards a guard who searches may find him at his feet and shake him awake.
            assert!(g.guards[HOUSE].sleep || g.guards[2].stun <= 0., "the one who was thrown sleeps on");
            assert!((g.guards[2].b.p - last).len() < 0.6);
            last = g.guards[2].b.p;
        }
        assert!(g.limp(2).is_none() && g.guards[2].up() && g.guards[2].stun <= 0.);
        assert_ne!(g.guards[2].mind, Mind::Routine);
        assert!((g.guards[2].b.p.1 - 200.).abs() < 0.05);
        // An Enforcer stays on his feet, a drone does not.
        for role in [Role::Enforcer, Role::Drone] {
            let mut g = stage();
            g.guards[2].b.p = V(0., 200. + if role == Role::Drone { 1.4 } else { 0. }, -2.4);
            g.guards[2].role = role;
            g.attack(false);
            g.run(0.6, &[keys::FIRE as usize]);
            let before = g.guards[2].hp;
            g.run(0.7, &[]);
            assert!(g.limp(2).is_none() && g.guards[2].stun > 0., "{role:?}");
            assert_eq!(g.guards[2].hp < before, role == Role::Drone, "{role:?}");
        }
    }

    #[test]
    fn whoever_is_struck_while_down_or_getting_up_stays_down() {
        // Seconds after the hit, and whether they are still on the floor then.
        for after in [1.5, 4.6, 5.8] {
            let mut g = stage();
            g.guards[2].b.p = V(0., 200., -2.6);
            g.guards[2].face = Z * -1.;
            g.cloak = 99.;
            g.owned[Upgrade::Strength as usize] = true;
            g.attack(false);
            g.run(0.6, &[keys::FIRE as usize]);
            for _ in 0..(after / DT) as usize {
                g.cloak = 99.;
                g.tick(DT, &[0; 512]);
            }
            assert!(g.guards[2].up() && g.limp(2).is_some(), "{after}");
            // Shots find them where they lie, not where they would stand.
            if after < 2. {
                assert!(g.figure(2).top() < 201., "{:?}", g.figure(2));
            }
            g.strike(2, 99, O, false);
            for i in 0..600 {
                g.tick(DT, &[0; 512]);
                assert_eq!(g.guards[2].motion.act, Act::Fall, "{after} {i}");
                assert!(!g.guards[2].up());
            }
            assert_eq!(g.tally.kills, 1);
        }
        // And whoever lies there can be put to sleep at once.
        let mut g = stage();
        g.carry = None;
        g.guards[2].b.p = V(0., 200., -1.3);
        g.bowl_over(2, Z * -5., g.b.p);
        g.run(0.8, &[]);
        g.pitch = -0.6;
        g.choke();
        assert!(g.guards[2].sleep && g.grab.is_none() && g.limp(2).is_some());
    }

    #[test]
    fn a_flying_body_alarms_and_can_be_found() {
        let mut g = stage();
        g.guards[2].b.p = V(-8., 200., -4.);
        g.guards[2].face = X;
        g.attack(false);
        g.run(0.2, &[]);
        g.cloak = 9.;
        g.run(0.3, &[]);
        assert!(g.guards[HOUSE].found && g.tally.found == 1 && g.guards[2].mind != Mind::Routine);
        // Somebody at rest can be picked up again.
        let mut g = stage();
        g.throw(0.);
        let at = g.guards[HOUSE].b.p;
        g.b.p = V(at.0, 200., at.2 + 1.);
        g.pitch = -0.9;
        g.run(0.1, &[]);
        assert!(matches!(g.target_use(), Some(world::Use::Lift(HOUSE))), "{:?} from {:?}", at, g.b.p);
        g.interact();
        g.run(0.1, &[]);
        assert!(g.carry == Some(HOUSE) && g.limps.is_empty());
    }

    #[test]
    fn a_save_in_the_middle_of_a_flight_goes_on_the_same_way() {
        let mut a = stage();
        a.attack(false);
        a.run(0.45, &[]);
        assert!(!a.limps[0].still);
        let mut bytes = Vec::new();
        a.sounds.clear();
        a.put(&mut bytes);
        let mut b = Game::get(&mut &bytes[..]).unwrap();
        a.run(1.5, &[]);
        b.run(1.5, &[]);
        assert!((a.thrown() - b.thrown()).len() < 1e-4);
    }

    #[test]
    fn fire_kills_and_water_does_not() {
        // A fire in the middle of the way, the largest one there is.
        let mut g = Game::new();
        let solid = |f: &blaze::Fuel| matches!(f.nature, blaze::Nature::Burns(s) if s > 9.);
        let k = blaze::fuels().iter().position(solid).unwrap();
        g.menu = false;
        g.catch(k);
        // Well alight, and with enough left to burn.
        let fire = g.fires.last_mut().unwrap();
        (fire.age, fire.left) = (3., 9.);
        let fire = *fire;
        g.guards.truncate(3);
        g.guards[HOUSE].sleep = true;
        g.go_limp(HOUSE, Joints::slung(fire.p + Y * 0.2, Z), Some(fire.p), 0.);
        g.msg.clear();
        let kills = g.tally.kills;
        for _ in 0..180 {
            g.beat += 1;
            let w = g.scene();
            g.droop(DT, &w);
        }
        assert!(g.guards[HOUSE].hp <= 0 && g.tally.kills == kills + 1, "{:?} next to {:?} {:?}", g.thrown(), fire.p, fire.h);
        assert!(g.msg.contains("BURNED"), "{}", g.msg);
        // A pool breaks a fall that would kill on stone.
        let mut g = stage();
        let (a, b) = level().pools[0];
        // The middle of it is taken by a wreck.
        let mid = V((a.0 + b.0) * 0.5, b.1, -5.);
        g.w = level().w.clone();
        g.carry = None;
        g.go_limp(HOUSE, Joints::slung(mid, Z), Some(mid), 0.);
        g.limps[0].top += 9.;
        g.limps[0].joints.push(Y * -9.);
        let mut splash = false;
        for _ in 0..600 {
            g.tick(DT, &[0; 512]);
            splash |= g.sounds.iter().any(|s| matches!(s, Cue::Splash(_)));
        }
        assert!(splash && g.guards[HOUSE].hp > 0 && g.guards[HOUSE].sleep, "{splash} {:?} {}", g.thrown(), g.guards[HOUSE].hp);
    }

    #[test]
    fn it_pushes_crates_and_people_hear_it() {
        let mut g = stage();
        g.boxes.push(body(V(0., 200., -2.2)));
        g.run(0.3, &[]);
        let before = g.boxes[0].p;
        g.throw(0.6);
        assert!((g.boxes[0].p - before).len() > 0.05, "the crate does not care");
        // Somebody with the back to it hears it land.
        let mut g = stage();
        g.guards[2].b.p = V(3.5, 200., -5.);
        g.guards[2].face = Z * -1.;
        g.cloak = 9.;
        g.throw(0.6);
        assert_ne!(g.guards[2].mind, Mind::Routine);
        // Putting somebody down is quiet: a guard on the other side of a wall notices nothing.
        let mut g = stage();
        g.w.push(Block::new(V(0., 202., -1.9), V(20., 2., 0.05)));
        g.guards[2].b.p = V(3.5, 200., -3.);
        g.guards[2].face = Z * -1.;
        g.cloak = 9.;
        g.carry = None;
        g.lay_down(HOUSE);
        g.lie_still();
        assert_eq!(g.guards[2].mind, Mind::Routine);
        assert!((g.thrown() - g.b.p).flat().len() < 1.3, "{:?}", g.thrown());
    }

    #[test]
    fn on_steps_it_lies_on_the_steps() {
        let mut g = stage();
        g.w.fill(Block::GONE);
        g.w.push(Block::new(V(0., 199.5, 0.), V(5., 0.5, 2.)));
        for i in 0..14 {
            let top = 200. - 0.18 * (i + 1) as f32;
            g.w.push(Block::new(V(0., top - 1., -2.15 - 0.3 * i as f32), V(5., 1., 0.15)));
        }
        g.w.push(Block::new(V(0., 197.48 - 1., -30.), V(5., 1., 23.8)));
        g.b.p.2 = -1.2;
        g.throw(0.2);
        let j = g.limps[0].joints;
        assert!(j.core().1 < 199.6, "it stops on top: {:?}", j.core());
        for p in j.p {
            assert!(!g.w.iter().any(|b| b.holds(p)), "{p:?} is inside a step");
            assert!(below(&g.w, p, 2.) < 0.7, "{p:?} hangs in the air");
        }
        assert!(g.guards[HOUSE].hp > 0);
    }

    /// Beside a high deck, with one hand still on the inner side of its railing.
    #[test]
    fn nobody_dangles_by_one_hand() {
        let mut g = stage();
        g.w.fill(Block::GONE);
        g.w.push(Block::new(V(0., 199.8, 0.), V(5., 0.2, 3.)));
        g.w.push(Block::new(V(0., 200.55, 2.97), V(5., 0.55, 0.03)));
        g.w.push(Block::new(V(0., 193., 0.), V(20., 1., 20.)));
        g.throw(0.);
        let l = &mut g.limps[0];
        l.joints = Joints::standing(V(0., 198.4, 3.35), Z);
        l.joints.p[ragdoll::HAND] = V(0.2, 200.1, 2.8);
        l.at = l.joints.place();
        g.guards[HOUSE].b.p = g.limps[0].at;
        g.run(0.6, &[]);
        assert!(g.thrown().1 > 198.8, "the hand was never caught, so this proves nothing: {:?}", g.thrown());
        g.lie_still();
        assert!(g.thrown().1 < 194.5 && g.thrown().0.abs() < 1.5, "{:?}", g.thrown());
    }

    /// Everywhere in the real building, wherever somebody has their post: it comes to
    /// rest, in no wall, on something solid, and can be reached again.
    #[test]
    fn it_works_all_over_the_building() {
        let posts: Vec<V> = Game::new().guards.iter().filter(|g| !g.machine()).map(|g| g.b.p).collect();
        let mut bad = Vec::new();
        for (n, at) in posts.iter().enumerate().skip(3) {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(3);
            g.guards[HOUSE].sleep = true;
            g.guards.iter_mut().for_each(|g| g.hp = g.hp.max(1));
            g.b.p = *at;
            g.yaw = n as f32 * 2.4;
            g.carry = Some(HOUSE);
            g.cast_far();
            for _ in 0..1500 {
                g.beat += 1;
                let w = g.scene();
                g.droop(DT, &w);
                if g.limps[0].still {
                    break;
                }
            }
            let j = g.limps[0].joints;
            let w = g.scene();
            let core = j.core();
            let lost = core.1 < -14.;
            let inside = j.p.iter().filter(|p| w.iter().any(|b| b.holds(**p))).count();
            if !g.limps[0].still || inside > 0 || !lost && below(&w, core, 3.) > 1.2 || !core.len().is_finite() {
                bad.push(format!("post {n} {at:?} yaw {}: still {} inside {inside} at {core:?} {:?}", g.yaw, g.limps[0].still, j.speed()));
            }
        }
        assert!(bad.is_empty(), "{} of {}: {bad:#?}", bad.len(), posts.len());
    }

    #[test]
    fn a_floor_that_rises_takes_the_body_along() {
        let mut g = stage();
        g.throw(0.);
        let slab = g.w.len() - 1;
        let before = g.thrown().1;
        for _ in 0..240 {
            g.w[slab].p.1 += 1.1 * DT;
            g.b.p.1 += 1.1 * DT;
            g.run(DT, &[]);
        }
        g.lie_still();
        assert!((g.thrown().1 - before - 2.2).abs() < 0.12, "{} {}", before, g.thrown().1);
    }

    #[test]
    fn letting_go_of_the_body_ends_the_wind_up() {
        let mut g = stage();
        g.attack(false);
        g.run(0.3, &[keys::FIRE as usize]);
        assert!(g.force() > 0.2);
        g.carry = None;
        g.run(0.1, &[keys::FIRE as usize]);
        assert!(g.windup.is_none() && g.limps.is_empty());
    }
}

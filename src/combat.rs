//! Blade, launcher, enemy fire and everything that hurts.
//!
//! Damage to characters always goes through `strike`, damage to the player
//! always goes through `wounded`. That keeps statistics, sounds and special
//! rules (armour, blocking, the Reflex upgrade) in one place.
use super::*;

/// Which face of a box the point `p` lies on, as the direction it looks in.
pub fn face_of(hit: &Block, p: V) -> V {
    let offset = p - hit.p;
    let gap = |v: V| (offset.dot(v).abs() - hit.h.dot(v)).abs();
    let axis = [X, Y, Z].into_iter().min_by(|a, b| gap(*a).total_cmp(&gap(*b))).unwrap();
    axis * offset.dot(axis).signum()
}

impl Game {
    // --- hurting characters -------------------------------------------------

    /// Take `damage` hit points from a character and throw it by `push`.
    /// `known` tells whether the victim learns where the attack came from.
    pub fn strike(&mut self, i: usize, damage: i32, push: V, known: bool) {
        // Blades and bolts draw blood. Fire and long falls do not.
        let g = &self.guards[i];
        if g.hp > 0 && damage > 0 && !g.machine() && (known || push != O) {
            let dead = g.hp <= damage;
            self.bleed(i, push, known, dead);
        }
        self.batter(i, damage, push, known);
    }
    /// The same without blood: Impulse, or a body that flies into somebody.
    pub fn batter(&mut self, i: usize, damage: i32, push: V, known: bool) {
        let g = &mut self.guards[i];
        if g.hp <= 0 {
            return;
        }
        // The dead are not re-killed, but sleepers can still be murdered.
        g.hp -= damage;
        if push != O {
            g.b.v = push;
            g.b.ground = false;
        }
        if g.hp > 0 {
            if g.dormant && !g.sleep {
                self.rouse(i);
            }
            let g = &mut self.guards[i];
            if known && !g.sleep && !self.cheats.unseen {
                g.alert = 1.;
                g.known = self.b.p;
                g.lost = 0.;
            }
            if g.up() {
                self.speak(i, Bark::Pain);
            }
            return;
        }
        g.path.clear();
        g.motion.set(Act::Fall);
        let (at, civilian, machine, boss) = (g.b.p, g.civilian(), g.machine(), g.boss);
        g.sleep = false;
        if civilian {
            self.tally.civilians += 1;
        } else if !machine {
            self.tally.kills += 1;
        }
        if machine {
            self.sounds.push(Cue::Spark(at));
            self.noise.push((at, 9.));
        } else {
            self.sounds.push(Cue::Body(at));
            self.noise.push((at, 4.));
        }
        if boss {
            self.fate = Fate::Killed;
            self.sounds.push(Cue::Objective);
        }
    }
    /// Put a character to sleep without lasting harm.
    pub fn subdue(&mut self, i: usize) {
        let g = &mut self.guards[i];
        if !g.up() {
            return;
        }
        g.sleep = true;
        g.path.clear();
        g.motion.set(Act::Fall);
        let boss = g.boss;
        let at = g.b.p;
        self.tally.subdued += 1;
        self.sounds.push(Cue::Body(at));
        self.noise.push((at, 2.5));
        self.say(match (boss, self.exposed) {
            (true, true) => "VOSS ASLEEP   /   SEVER HIS NEURAL LINK",
            (true, false) => "VOSS ASLEEP   /   EVIDENCE NOT YET BROADCAST",
            _ => "SUBDUED",
        });
        self.spare(i);
        // Close enough to touch: catch their last thought.
        if (at - self.b.p).len() < 4. {
            self.recall(i);
        }
    }

    // --- hurting the player -------------------------------------------------

    /// Hurt the player. `from` is the attacker's position for things that can
    /// be blocked, and `None` for fire, falls and the like.
    pub fn wounded(&mut self, mut damage: f32, from: Option<V>) {
        if self.cheats.god {
            return;
        }
        if let Some(from) = from {
            let facing = self.dir().flat().unit().dot((from - self.b.p).flat().unit());
            if self.block && facing > 0.3 && self.energy > 4. {
                self.energy -= 6.;
                damage *= 0.25;
                self.sounds.push(Cue::Clang);
            }
        }
        // Reflex: time slows down just before a hit that would kill.
        if self.hp - damage <= 0.
            && self.has(Upgrade::Reflex)
            && self.slow <= 0.
            && self.energy >= 38.
        {
            self.energy -= 38.;
            self.slow = 4.;
            self.sounds.push(Cue::Overclock(true));
            self.hp = self.hp.min(12.);
            return;
        }
        self.hp -= damage;
        self.hit = 0.25;
        if self.hp <= 0. {
            self.drop_line();
            self.fold_now();
        }
        // Being hit loosens the grip on a victim.
        self.grab = None;
        if damage > 2. {
            self.sounds.push(Cue::Hurt);
            self.arc_out();
        }
    }

    // --- enemy attacks ------------------------------------------------------

    /// An enemy fires at a point. Bolts are slow enough to dodge or parry.
    pub fn enemy_shot(&mut self, i: usize, at: V, damage: f32, friendly: bool) {
        let g = &self.guards[i];
        let from = g.head() - Y * 0.15 + g.face * 0.35;
        // Aim is worse against a moving target and at long range.
        let speed = self.b.v.len();
        let error = if friendly { 0.01 } else { 0.008 + 0.0035 * speed };
        let r = |k: u32| chance(self.beat.wrapping_mul(3) + k + i as u32 * 11) * 2. - 1.;
        let dir = ((at - from).unit() + V(r(0), r(1) * 0.7, r(2)) * error).unit();
        let pace = if g.role == Role::Marksman { 85. } else { 34. };
        self.bolts.push(Bolt {
            p: from,
            v: dir * pace,
            life: 1.6,
            damage,
            friendly,
            owner: i,
        });
        let hard = match self.guards[i].role {
            Role::Marksman => 1.6,
            Role::Enforcer => 1.35,
            _ => 1.,
        };
        self.guards[i].motion.drill.fired(hard);
        self.sounds.push(Cue::Guard(from));
        self.noise.push((from, 17.));
    }
    /// A baton swing lands, unless it is parried.
    pub fn enemy_blow(&mut self, i: usize, damage: f32, heavy: bool) {
        let from = self.guards[i].b.p;
        let facing = self.dir().flat().unit().dot((from - self.b.p).flat().unit());
        if self.parry > 0. && facing > 0.2 {
            self.sounds.push(Cue::Parry);
            self.guards[i].stun = 1.9;
            self.guards[i].motion.drill.parried();
            self.guards[i].fire = 1.5;
            self.noise.push((self.b.p, 9.));
            self.say("PARRIED   /   STRIKE NOW");
            return;
        }
        self.wounded(damage, Some(from));
        if heavy {
            self.b.v = self.b.v + (self.b.p - from).flat().unit() * 8. + Y * 3.;
            self.b.ground = false;
        }
    }
    /// Raise the blade. The first moments count as a parry.
    pub fn guard_up(&mut self, up: bool) {
        if up && !self.block && self.carry.is_none() {
            self.trigger.lowers();
            self.poise.cuts.asked = false;
            self.parry = 0.24;
        }
        self.block = up && self.carry.is_none();
    }

    /// Move all bolts and see what they hit.
    pub fn projectiles(&mut self, dt: f32, scene: &[Block]) {
        // The hologram fades here because it only matters to aiming enemies.
        if let Some((p, t)) = self.decoy {
            self.decoy = (t > dt).then_some((p, t - dt));
        }
        self.scout(scene);
        let mut bolts = std::mem::take(&mut self.bolts);
        bolts.retain_mut(|b| self.fly_bolt(b, dt, scene));
        self.bolts.extend(bolts);
    }
    /// Advance one bolt. Returns whether it is still flying.
    fn fly_bolt(&mut self, b: &mut Bolt, dt: f32, scene: &[Block]) -> bool {
        let d = b.v.unit();
        let step = b.v.len() * dt;
        let mut reach = step;
        let mut solid = None;
        for (i, s) in scene.iter().enumerate() {
            let t = s.ray(b.p, d);
            if t < reach {
                reach = t;
                solid = Some(i);
            }
        }
        if !b.friendly {
            if bounds(self.b.p, self.stance()).ray(b.p, d) < reach {
                let facing = self.dir().dot(d * -1.);
                if self.parry > 0. && facing > 0.4 {
                    // Straight back to the sender.
                    self.sounds.push(Cue::Parry);
                    let to = self.guards[b.owner].b.p + Y;
                    b.v = (to - b.p).unit() * b.v.len();
                    b.friendly = true;
                    b.life = 1.6;
                    return true;
                }
                self.wounded(b.damage, Some(b.p - d * 3.));
                return false;
            }
        } else {
            let hit = (0..self.guards.len()).find(|&i| {
                let g = &self.guards[i];
                // A reflected bolt may hit its own shooter; a puppet's may not.
                (i != b.owner || g.turned <= 0.)
                    && g.up()
                    && self.struck(i, b.p, d) < reach
            });
            if let Some(i) = hit {
                self.strike(i, 2, d * 3. + Y, false);
                return false;
            }
        }
        if let Some(i) = solid {
            self.impact(i, b.p + d * reach, d);
            return false;
        }
        b.p = b.p + d * step;
        b.life -= dt;
        b.life > 0.
    }
    /// Side effects of a shot hitting solid number `i` of the scene.
    fn impact(&mut self, i: usize, at: V, d: V) {
        for k in 0..6u32 {
            let r = |j: u32| chance(self.beat + k * 3 + j) * 2. - 1.;
            self.fx
                .push((at - d * 0.05, V(r(0), r(1) + 0.6, r(2)) * 2., 0.22, 0xffd08a));
        }
        if i >= self.w.len() {
            return;
        }
        match self.w[i].kind {
            Kind::Glass => self.shatter(i, shards::Blow::new(at, d * 9., 0.12)),
            Kind::Prop => {
                let p = self.w[i].p;
                let prop = PROPS.iter().position(|(k, f)| (*f + Y * k.half().1 - p).len() < 0.1);
                if let Some(k) = prop {
                    self.ignite(k);
                }
            }
            _ => {}
        }
        self.crack_lamp(at);
        self.jolt(at, 0.45);
    }
    /// A hit on a lamp puts it out for good.
    pub fn crack_lamp(&mut self, at: V) {
        if let Some(k) = level().lamps.iter().position(|l| (l.p - at).len() < 0.55 && l.flicker >= 0.) {
            if !self.dark[k] {
                self.dark[k] = true;
                self.changed(at, vigil::What::Lamp);
                self.sounds.push(Cue::Spark(at));
                self.noise.push((at, 7.));
            }
        }
    }

    // --- player attacks -----------------------------------------------------

    /// The end of the launcher's barrel: under the left palm, low beside the view. Seen
    /// from outside the arm is stretched out at the height of the chest.
    ///
    /// The arms have a lens of their own. In the first person this is therefore not where
    /// the barrel is, but the place in the world that is behind it on the screen.
    pub fn muzzle(&self) -> V {
        let (d, r) = (self.dir(), self.right());
        let up = V(d.1 * -r.2, r.2 * d.0 - r.0 * d.2, r.0 * d.1);
        match self.third {
            true => self.eye() + d * 0.58 - r * 0.08 - Y * 0.10,
            // The arms have their own lens. This is where the port is on the screen.
            false => self.eye() + d * 0.42 - r * 0.110 - up * 0.052,
        }
    }
    /// Swing the blade (`blade`), or a round leaves the launcher right now. The key for FIRE
    /// goes through `fire` in trigger.rs, which thrusts the arm at the target first.
    pub fn attack(&mut self, blade: bool) {
        // In the air the blade goes up and waits for somebody to land on (plunge.rs).
        if blade && self.pressed(true) {
            return;
        }
        // A press of FIRE that came first gets the arm.
        if blade && self.trigger.pulled() {
            return;
        }
        let wait = if blade { self.blade_waits() } else { self.cool };
        if wait > 0. || self.grab.is_some() || self.hurry() || self.intent() {
            return;
        }
        if self.held.is_some() {
            return self.toss();
        }
        if self.carry.is_some() {
            if blade {
                self.say("HANDS FULL   /   [FIRE] TO THROW   [USE] TO PUT DOWN");
            } else {
                self.wind_up();
            }
            return;
        }
        if self.pounce.is_some() || self.haul.is_some() || blade && (self.pounce(true) || self.haul_down(true) || self.assassinate()) {
            return;
        }
        if !blade && self.round == ARC {
            // Held, not fired: see arc.rs.
            return;
        }
        if !blade && self.grapple.out() {
            // The launcher holds the line. A claw that has missed can be called back.
            return self.call_back();
        }
        if !blade && self.round == HOOK {
            return self.cast_line();
        }
        let e = self.eye();
        let d = self.shot();
        let w = self.scene();
        let mut t = wall(&w, e, d).min(if blade { 2.7 } else { 80. });
        let mut who = None;
        if blade {
            self.slash = 0.34;
            self.trigger.lowers();
            self.next_cut();
        } else {
            if self.ammo[self.round] <= 0 {
                self.say("EMPTY   /   [NEXT ROUND] TO CYCLE");
                self.poise.clicks();
                return;
            }
            self.ammo[self.round] -= 1;
            self.poise.fires();
            self.poise.drum += 1.;
        }
        self.cool = match blade {
            // The launcher is not ready any sooner because of a cut in between.
            true => cuts::BEAT.max(self.cool),
            false if self.has(Upgrade::Cycle) => 0.28,
            false => 0.55,
        };
        self.menace = 8.;
        self.block = false;
        self.sounds
            .push(if blade { Cue::Cut(self.poise.cuts.now.stroke) } else { Cue::Vector });
        self.noise.push((
            e,
            match (blade, self.has(Upgrade::Suppressor)) {
                (true, _) => 3.,
                (false, true) => 5.,
                _ => 11.,
            },
        ));
        if self.cloak > 0. && !self.has(Upgrade::VeilStrike) && !blade {
            // A muzzle flash gives the position away and burns up the veil.
            self.cloak = self.cloak.min(0.6);
        }
        // Dropping onto someone reaches a little farther.
        let diving = self.b.v.1 < -3.;
        for (i, g) in self.guards.iter().enumerate() {
            if !g.up() {
                continue;
            }
            let v = g.b.p + Y * g.size().1 - e;
            let mut s = self.struck(i, e, d);
            // Whoever sits is half inside the solid of their chair, and that covers nobody.
            let sits = seats::sits(g.motion.act) && (v.len() < 3.5 || s < 80.);
            let chair = |b: &Block| b.overlaps(bounds(g.b.p, HUMAN)) && b.h.0.max(b.h.2) < 0.9;
            let open: Option<Vec<Block>> = sits.then(|| w.iter().filter(|b| !chair(b)).copied().collect());
            let (w, t_here) = open.as_ref().map_or((&w, t), |o| (o, if who.is_none() { wall(o, e, d).min(if blade { 2.7 } else { 80. }) } else { t }));
            // The blade is generous: anyone in front and in reach counts.
            if blade && v.unit().dot(d) > 0.63 && visible(w, e, g.b.p + Y) {
                s = s.min((v.len() - if diving { 0.9 } else { 0. }).max(0.))
            }
            if s < t_here {
                t = s;
                who = Some(i)
            }
        }
        self.exterminate(e, d, t, blade);
        self.puncture(e, d, t);
        self.sever(e, d, t, blade);
        if !blade {
            self.plink(e, d, t);
        }
        let p = e + d * (t - 0.07);
        if blade {
            match who {
                Some(i) => {
                    self.cut_meets(cuts::Met::Flesh, t);
                    self.poise.cuts.wet = !matches!(self.guards[i].role, Role::Drone | Role::Turret);
                    self.blade_hit(i, d);
                    self.cut_jolts(i);
                    // Where the edge gets to them, on the side that is turned this way.
                    let g = &self.guards[i];
                    let chest = g.b.p + Y * (g.size().1 * 1.45);
                    self.poise.cuts.spot = chest + (self.eye() - chest).unit() * 0.22;
                }
                None => self.cut_scenery(&w, e, d, t),
            }
            return;
        }
        // The trail starts at the wrist and meets the line of sight at the target.
        let (from, to) = (self.muzzle(), e + d * t);
        for j in 0..40 {
            self.fx
                .push((from.mix(to, j as f32 / 40.), O, 0.13, 0xffcf86))
        }
        if self.round == LURE {
            if t < 80. {
                self.plant_lure(&w, e, d, t, who);
            }
            return;
        }
        if self.round >= TAG {
            return self.special(e, d, t, who);
        }
        // Whatever solid thing stopped the round.
        let solid = (who.is_none() && t < 80.)
            .then(|| w.iter().position(|b| (b.ray(e, d) - t).abs() < 0.001))
            .flatten();
        for b in &mut self.boxes {
            if (bounds(b.p, BOX).ray(e, d) - t).abs() < 0.02 {
                b.v = d * 7. + Y * 3.
            }
        }
        match self.round {
            EMP => return self.pulse(e, d, t, p),
            BLAST => return self.blast(p, false),
            SHOCK => {
                // Water carries the charge to everyone standing in it.
                if let Some(k) = self.pool_at(p).or_else(|| self.pool_at(p + d * 0.3)) {
                    self.charge(k);
                }
                // So does a floor under a sprinkler.
                self.electrify(who.map_or(p, |i| self.guards[i].b.p), 0.4);
                self.sounds.push(Cue::Spark(p));
            }
            _ => {}
        }
        if let Some(i) = solid {
            self.impact(i, e + d * t, d);
            // A round shatters the camera it hits, too.
            if self.round == 0 && self.has(Upgrade::Ricochet) && w[i].kind != Kind::Glass {
                self.ricochet(&w[i], e + d * t, d);
            }
        }
        for c in &mut self.cams {
            let to = c.p - e;
            // From the wrist nobody aims better than by a hand's width. Through the lens the
            // round goes where the middle points and nowhere else.
            let close = if self.optic > 0.5 { (to - d * to.dot(d)).len() < 0.24 } else { to.unit().dot(d) > 0.9996 - 0.004 / to.len().max(1.) };
            if close && to.dot(d) > 0. && to.len() < t + 0.5 {
                c.dead = true;
                self.sounds.push(Cue::Spark(c.p));
            }
        }
        if let Some(i) = who {
            self.round_hit(i, d);
        }
    }

    /// A spike comes off the wall `hit` at `p`. It finds the nearest opponent it
    /// can reach from there, or else flies on like light off a mirror.
    fn ricochet(&mut self, hit: &Block, p: V, d: V) {
        let n = face_of(hit, p);
        let p = p + n * 0.06;
        let next = (0..self.guards.len())
            .filter(|&i| {
                let g = &self.guards[i];
                let to = g.b.p + Y * g.size().1 - p;
                g.up() && g.hostile() && to.len() < 14. && to.dot(n) > 0. && clear(&self.w, p, p + to)
            })
            .min_by(|a, b| {
                let far = |i: usize| (self.guards[i].b.p - p).len();
                far(*a).total_cmp(&far(*b))
            });
        let to = match next {
            Some(i) => self.guards[i].b.p + Y * self.guards[i].size().1 - p,
            None => (d - n * (2. * d.dot(n))) * wall(&self.w, p, d - n * (2. * d.dot(n))).min(8.),
        };
        for j in 0..24 {
            self.fx.push((p + to * (j as f32 / 24.), O, 0.16, 0xffcf86));
        }
        self.sounds.push(Cue::Spark(p));
        if let Some(i) = next {
            self.round_hit(i, to.unit());
        }
    }
    /// The electromagnetic round: disables electronics around the impact.
    fn pulse(&mut self, e: V, d: V, t: f32, p: V) {
        for c in &mut self.cams {
            let near = (c.p - p).len() < 8.;
            // Through the lens the round goes where the middle points and nowhere else.
            let straight = self.optic <= 0.5 && (c.p - e).unit().dot(d) > 0.993;
            let direct = straight && (c.p - e).len() < t + 1.;
            if near || direct {
                c.off = 9999.;
                c.mine = 0.;
            }
        }
        for g in &mut self.guards {
            if (g.b.p - p).len() < 8. && g.up() {
                // Machines drop out of the air. Helmets and weapons jam.
                if g.machine() {
                    g.stun = 14.;
                } else if g.role == Role::Hunter {
                    // More machine than man, as it turns out.
                    g.stun = 7.;
                    g.keen = false;
                } else if g.role == Role::Protector {
                    // Empty coils: no field, no jumps.
                    (g.coil, g.bare) = (14., 14.);
                    g.stun = 1.4;
                    g.motion.flicker = 0.8;
                } else if g.role != Role::Warden {
                    g.fire = 10.;
                    g.alert = 0.;
                }
            }
        }
        for i in 0..level().devices.len() {
            let dev = level().devices[i];
            if dev.kind == Gadget::Breaker && (dev.p - p).len() < 3. {
                self.switch(dev.circuit, false, dev.p);
            }
        }
        self.drain(p, 6.);
        self.demagnetise(p, 7.);
        self.silence_radios(p, 7.);
        self.shock(p - d * 0.1, O, shock::Blow::Pulse);
        self.sounds.push(Cue::Spark(p));
        self.say("EMP   /   CIRCUITS JAMMED");
    }

    /// Stick a noise maker to whatever was hit.
    fn plant_lure(&mut self, w: &[Block], e: V, d: V, t: f32, who: Option<usize>) {
        // The impact ring lies parallel to the hit face, including
        // on vertical cargo panels. Resolve the closest slab plane.
        let hit = who
            .map(|i| bounds(self.guards[i].b.p, self.guards[i].size()))
            .or_else(|| w.iter().copied().find(|b| (b.ray(e, d) - t).abs() < 0.001));
        let Some(hit) = hit else { return };
        let normal = face_of(&hit, e + d * t);
        let p = e + d * t + normal * 0.045;
        let anchor = self
            .boxes
            .iter()
            .enumerate()
            .find(|(_, b)| (bounds(b.p, BOX).ray(e, d) - t).abs() < 0.001)
            .map(|(i, b)| (i, p - b.p));
        self.lures.push(Lure {
            point: p,
            normal,
            anchor,
            remaining: 3,
            timer: 0.,
        });
    }

    /// Does this attack catch the victim off guard?
    fn unaware(&self, i: usize) -> bool {
        let g = &self.guards[i];
        g.alert < 0.85
            || self.cloak > 0.
            || self.b.v.1 < -3.
            || g.stun > 0.
            || g.face.dot((self.eye() - g.b.p).flat()) < 0.
    }
    pub fn blade_hit(&mut self, i: usize, d: V) {
        let silent = self.unaware(i);
        if self.warded(i) {
            self.cut_meets(cuts::Met::Steel, 0.);
            return;
        }
        let g = &self.guards[i];
        // Heavy armour only opens from behind, when dazed or from above with
        // the matching upgrade.
        let front = g.face.dot((self.eye() - g.b.p).flat()) > 0.;
        let plated = g.role == Role::Enforcer
            && front
            && g.stun <= 0.
            && !(self.b.v.1 < -3. && self.has(Upgrade::Terminal));
        // Steel on steel, or steel in flesh.
        self.sounds.push(Cue::Struck(plated || self.guards[i].machine()));
        if plated {
            self.cut_meets(cuts::Met::Steel, 0.);
            self.guards[i].alert = 1.;
            self.guards[i].known = self.b.p;
            self.say("ARMORED   /   PARRY OR GET BEHIND");
            return;
        }
        // Landing on somebody cushions the fall.
        if self.b.v.1 < -3. {
            self.b.v.1 = 1.5;
        }
        if self.cloak > 0. && !self.has(Upgrade::VeilStrike) {
            self.cloak = self.cloak.min(1.5);
        }
        let (damage, push) = (if silent { 4 } else { 1 }, d * 4. + Y * 2.);
        if self.poise.cuts.due && self.poise.swing == 0. {
            // The cut has only just begun. What it does to the body waits for the edge.
            let g = &self.guards[i];
            self.poise.cuts.owed = Some(cuts::Owed { who: i, push, bleeds: g.hp > 0 && !g.machine(), dead: g.hp <= damage });
            self.batter(i, damage, O, true);
        } else {
            self.strike(i, damage, push, true);
        }
        self.report_hit(i, silent);
        self.harvest(i);
    }
    /// A blade that hits no one still cuts glass, grilles and barrels.
    pub fn cut_scenery(&mut self, w: &[Block], e: V, d: V, t: f32) {
        let hit = w.iter().position(|b| (b.ray(e, d) - t).abs() < 0.001);
        self.jolt(e + d * t, 0.6);
        if let Some(i) = hit.filter(|&i| i < self.w.len()) {
            if matches!(self.w[i].kind, Kind::Glass | Kind::Vent) {
                self.shatter(i, self.slit(e + d * t, d));
            } else {
                self.cut_meets(cuts::Met::Steel, t);
            }
            if self.has(Upgrade::Monofilament) {
                self.cut_bolts(i, e + d * t);
            }
        }
    }
    /// The finest edge there is goes through the bolts of a locked door.
    fn cut_bolts(&mut self, block: usize, at: V) {
        let Some(door) = self.doors.iter_mut().find(|d| d.block == block) else { return };
        match door.lock {
            Lock::Staff | Lock::Cell => {
                (door.lock, door.ours) = (Lock::Free, true);
                door.hold = 4.;
                self.sounds.push(Cue::Spark(at));
                self.noise.push((at, 14.));
                self.say("BOLTS CUT");
            }
            Lock::Sealed => self.say("TOO THICK TO CUT"),
            _ => {}
        }
    }
    /// The Capacitor Edge turns a kill into Flux.
    pub fn harvest(&mut self, i: usize) {
        if self.guards[i].hp <= 0 && self.has(Upgrade::Edge) {
            self.energy = (self.energy + 20.).min(100.);
        }
    }
    /// Effect of an ordinary round on a character.
    fn round_hit(&mut self, i: usize, d: V) {
        // Current does not care about the Protector's field.
        if self.round != SHOCK && self.warded(i) {
            return;
        }
        let g = &self.guards[i];
        let front = g.face.dot(d) < 0.;
        match self.round {
            SEDATIVE if g.machine() => self.say("NO EFFECT"),
            // Voss and heavy armour resist one dart while alert.
            SEDATIVE if g.boss && g.alert >= 0.85 && !self.exposed => {
                let g = &mut self.guards[i];
                g.fire = 5.;
                g.alert = 0.;
                self.say("RESISTED   /   TRY AGAIN WHILE HE IS CALM");
            }
            SEDATIVE => self.subdue(i),
            SHOCK => {
                let g = &mut self.guards[i];
                g.stun = if g.role == Role::Warden { 1.5 } else { 4.5 };
                g.aim = 0.;
                self.say("SHOCKED   /   STRIKE NOW");
            }
            _ => {
                if g.role == Role::Enforcer && front && g.stun <= 0. {
                    self.guards[i].alert = 1.;
                    self.guards[i].known = self.b.p;
                    self.say("ARMORED   /   USE BLAST, SHOCK OR FLANK");
                    return;
                }
                self.strike(i, 1, d * 4. + Y * 2., true);
                self.report_hit(i, false);
            }
        }
    }
    pub fn report_hit(&mut self, i: usize, silent: bool) {
        let g = &self.guards[i];
        let text = if g.hp > 0 {
            "ARMOR HIT"
        } else if g.boss {
            "VOSS DOWN   /   REACH EXTRACTION"
        } else if g.civilian() {
            "CIVILIAN KILLED"
        } else if g.machine() {
            "DESTROYED"
        } else if silent {
            "SILENT KILL"
        } else {
            "GUARD DOWN"
        };
        self.say(text)
    }
    /// Start a sleeper hold on someone close who is looking the other way.
    pub fn choke(&mut self) {
        if self.pressed(false) {
            return;
        }
        if self.grab.is_some() || self.carry.is_some() || self.pounce.is_some() || self.haul.is_some() || self.hurry() || self.intent() {
            return;
        }
        if self.pounce(false) || self.haul_down(false) {
            return;
        }
        match self.holdable() {
            // Knocked over and still on the floor: there is nobody to hold, one blow does it.
            Some(i) if self.limp(i).is_some() => {
                self.sounds.push(Cue::Contact);
                self.subdue(i);
            }
            Some(i) => {
                let heavy = matches!(self.guards[i].role, Role::Enforcer | Role::Warden | Role::Protector);
                self.grab = Some((i, if heavy { 2.4 } else { 1.5 } * self.mercy_grip()));
                self.guards[i].path.clear();
                self.sounds.push(Cue::Seize);
            }
            None => self.say("GET BEHIND SOMEONE TO SUBDUE THEM"),
        }
    }
    /// Whoever could be taken from behind right now.
    pub fn holdable(&self) -> Option<usize> {
        let e = self.eye();
        let d = self.dir();
        (0..self.guards.len())
            .filter(|&i| {
                let g = &self.guards[i];
                let to = g.b.p + Y * 1.2 - e;
                let behind = g.face.dot((self.b.p - g.b.p).flat().unit()) < 0.2;
                g.up()
                    && !g.machine()
                    && to.len() < 2.2
                    && to.unit().dot(d) > 0.6
                    && (behind || g.stun > 0. || self.cloak > 0.)
            })
            .min_by(|a, b| {
                let far = |i: usize| (self.guards[i].b.p - self.b.p).len();
                far(*a).total_cmp(&far(*b))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The solid of a chair is larger than what is seen of it, and whoever sits is inside it.
    #[test]
    fn a_chair_covers_nobody_who_sits_in_it_and_a_wall_still_does() {
        let mut tried = 0;
        for (blade, far) in [(true, 1.3), (false, 1.3), (false, 1.9)] {
            let here = Game::new();
            for i in (0..here.guards.len()).filter(|&i| seats::sits(here.guards[i].motion.act) && here.guards[i].up()) {
                let mut g = Game::new();
                g.menu = false;
                let (p, f) = (g.guards[i].b.p, g.guards[i].face.flat().unit());
                g.b = body(p + f * far + Y * 0.02);
                // Not where a desk or a wall stands in between.
                let free = |g: &Game| !g.scene().iter().any(|b| !b.overlaps(bounds(p, HUMAN)) && (b.overlaps(bounds(g.b.p, HUMAN)) || b.ray(g.b.p + Y, f * -1.) < far));
                if !free(&g) { continue }
                let aim = |g: &mut Game| {
                    let d = (p + Y * 0.95 - g.eye()).unit();
                    (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
                };
                aim(&mut g);
                g.attack(blade);
                assert!((0..g.guards.len()).any(|k| g.guards[k].hp < here.guards[k].hp), "{blade} {i} at {p:?}");
                tried += 1;
                // The same with a thin wall in between.
                let mut g = Game::new();
                g.menu = false;
                g.b = body(p + f * far + Y * 0.02);
                aim(&mut g);
                let east = f.0.abs() > f.2.abs();
                let half = V(if east { 0.03 } else { 2. }, 2., if east { 2. } else { 0.03 });
                g.w.push(Block::new(p + f * (far * 0.7) + Y, half));
                g.attack(blade);
                assert_eq!(g.guards[i].hp, here.guards[i].hp, "{blade} {i} through a wall at {p:?}");
            }
        }
        assert!(tried > 6, "{tried}");
    }
}

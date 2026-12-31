//! The machinery of the district: power, doors, lifts, cameras, glass, fuel,
//! fire and water, plus everything the player can do with the USE key.
//!
//! These systems do not know about each other's special cases. They meet through
//! shared facts: a circuit is live or dead, a solid exists or is gone, a noise
//! was made. Cutting the generator therefore darkens rooms, blinds cameras,
//! stops lifts and releases magnetic locks without any code for that situation.
use super::*;

/// How close the player must be to use something.
pub const REACH: f32 = 2.5;

/// Something the USE key would act on, with its index where there are several.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    Take(usize),
    Door(usize),
    Device(usize),
    /// Turn the wheel of a steam valve.
    Valve(usize),
    /// Put out one of the fires in hearth.rs.
    Douse(usize),
    /// Set off the alarm of a parked car (motor.rs).
    Kick(usize),
    /// Buy a drink, or kick the machine (vending.rs).
    Vend(usize),
    /// Take a bottle or a can.
    Grasp(usize),
    /// Hold the bottle in the hand into a flame, set off an extinguisher (blaze.rs),
    /// or pull a fire alarm (sprinkle.rs).
    Light,
    Spray(usize),
    Ring(usize),
    /// Pick up an unconscious or dead character.
    Lift(usize),
    /// Put down the body being carried.
    Drop,
    /// Free a test subject.
    Free(usize),
    /// Cut the unconscious Voss off from his network. The nonlethal ending.
    Sever,
    Extract,
    /// Put an eye to the spyglass in the penthouse (spyglass.rs).
    Spy,
    /// Pry off the grille of a crawlspace.
    Vent(usize),
    /// Put a shoulder to a crate that stands in the way (latch.rs).
    Shove(usize),
    /// Sit down at the grand piano (piano.rs), or step up to the arcade machine (cabinet.rs).
    Play,
    Arcade,
    /// Turn the dial of a radio (radio.rs).
    Tune(usize),
}

/// Farther apart than this (metres, from feet to feet) nobody holds anybody by the throat.
const GRIP: f32 = 2.4;

impl Game {
    // --- power and light ----------------------------------------------------

    /// Is there electricity? The street and Lethe House do not depend on the
    /// generator below the tower.
    pub fn live(&self, c: Circuit) -> bool {
        self.power[c as usize] && (self.generator || matches!(c, Circuit::Street | Circuit::Homes))
    }
    /// Is this lamp shining?
    pub fn lit(&self, lamp: usize) -> bool {
        let l = &level().lamps[lamp];
        if l.flicker == level::FLAME {
            return !self.doused(lamp);
        }
        if l.flicker == level::SIGNAL {
            return self.signalling(lamp);
        }
        !self.dark[lamp] && self.live(l.circuit)
    }
    /// Flip a breaker, or break it. Also used by guards who repair it.
    pub fn switch(&mut self, c: Circuit, on: bool, at: V) {
        if self.power[c as usize] != on {
            self.power[c as usize] = on;
            self.outage[c as usize] = 0.;
            self.sounds.push(Cue::Breaker(at, on));
            self.noise.push((at, 9.));
        }
    }
    /// Brightness at a point, 0 pitch black to 1 fully lit. Guards need longer
    /// to recognise someone in the dark.
    pub fn light_at(&self, p: V, scene: &[Block]) -> f32 {
        (self.lamplight(p, scene) + self.torchlight(p, scene) * 0.85).min(1.)
    }
    /// The same without anybody's flashlight: lamps, fires and the night sky.
    pub fn lamplight(&self, p: V, scene: &[Block]) -> f32 {
        let l = level();
        let open = self.zone_at(p).map_or(1., |z| z.open);
        let mut sum = 0.05 + 0.19 * open;
        for (i, lamp) in l.lamps.iter().enumerate() {
            let inside = Zone { name: "", min: lamp.min, max: lamp.max, echo: 0., open: 0. };
            let d = (lamp.p - p).len();
            if d >= lamp.reach || !inside.holds(p) || !self.lit(i) {
                continue;
            }
            // Bright near the lamp, fading out smoothly at its reach.
            let fall = 1. - d / lamp.reach;
            if visible(scene, lamp.p - Y * 0.15, p) {
                sum += lamp.power * fall * fall * 1.6 * lamp.towards(p);
            }
        }
        sum += self
            .fires
            .iter()
            .map(|f| (1. - f.gap(p) / 6.5).max(0.) * f.vigor())
            .sum::<f32>();
        // A burning bottle in the hand is a torch, and everybody sees who carries it.
        if self.held.is_some_and(|b| b.lit > 0.) {
            sum += 0.7 * (1. - (self.eye() - p).len() / 6.).max(0.);
        }
        sum += self.arc_light(p);
        sum.min(1.)
    }
    pub fn zone_at(&self, p: V) -> Option<&'static Zone> {
        level().zones.iter().find(|z| z.holds(p))
    }
    /// What the ground under a point sounds like.
    pub fn floor_at(&self, p: V) -> Floor {
        if self.pool_at(p).is_some() || self.bell > 0. && self.soaked(p) > 0.2 {
            return Floor::Water;
        }
        let q = p - Y * 0.1;
        match self.w.iter().find(|b| b.holds(q)).map(|b| b.kind) {
            Some(Kind::Carpet | Kind::Wood | Kind::Planter) => Floor::Carpet,
            Some(
                Kind::Steel | Kind::Grid | Kind::Lift | Kind::Stack | Kind::Machine
                | Kind::Beam | Kind::Tray | Kind::Fitting,
            ) => {
                Floor::Metal
            }
            Some(Kind::Duct) => Floor::Duct,
            Some(Kind::Glass) => Floor::Glass,
            _ => Floor::Stone,
        }
    }
    /// Index of the pool this point is standing in.
    pub fn pool_at(&self, p: V) -> Option<usize> {
        level().pools.iter().position(|(a, b)| {
            p.0 > a.0 && p.0 < b.0 && p.2 > a.2 && p.2 < b.2 && p.1 >= a.1 - 0.05 && p.1 < b.1
        })
    }

    // --- machines -----------------------------------------------------------

    /// Move doors and lifts, and keep track of blackouts.
    pub fn machines(&mut self, dt: f32) {
        for c in Circuit::ALL {
            let dead = !self.live(*c);
            let t = &mut self.outage[*c as usize];
            *t = if dead { *t + dt } else { 0. };
        }
        for i in 0..self.lifts.len() {
            self.move_lift(i, dt);
        }
        for i in 0..self.doors.len() {
            self.move_door(i, dt);
        }
        self.loads(dt);
    }

    fn move_lift(&mut self, i: usize, dt: f32) {
        if !self.live(self.lifts[i].circuit) {
            self.settle_cab(i, dt);
            return;
        }
        let lift = &mut self.lifts[i];
        let slab = self.w[lift.block];
        let goal = lift.stops[lift.goal];
        let gap = goal - slab.top();
        if gap.abs() < 0.001 {
            if lift.auto {
                lift.wait -= dt;
                if lift.wait <= 0. {
                    lift.goal = (lift.goal + 1) % lift.stops.len();
                    lift.wait = 5.;
                }
            }
            return;
        }
        let speed = if lift.auto { 1.1 } else { 3.4 };
        let dy = gap.clamp(-speed * dt, speed * dt);
        if (gap - dy).abs() < 0.001 && !lift.auto {
            self.sounds.push(Cue::Lift(slab.p, false));
        }
        self.carry_cab(i, dy);
    }

    /// Move the platform, and whatever stands on it.
    pub fn carry_cab(&mut self, i: usize, dy: f32) {
        let lift = &self.lifts[i];
        let slab = self.w[lift.block];
        let rides = |b: &Body| {
            (b.p.1 - slab.top()).abs() < 0.12
                && (b.p.0 - slab.p.0).abs() < slab.h.0 + 0.2
                && (b.p.2 - slab.p.2).abs() < slab.h.2 + 0.2
        };
        self.w[lift.block].p.1 += dy;
        for b in [&mut self.b]
            .into_iter()
            .chain(&mut self.boxes)
            .chain(self.guards.iter_mut().map(|g| &mut g.b))
        {
            if rides(b) {
                b.p.1 += dy;
            }
        }
    }

    /// Is the lift cab waiting behind this door?
    fn cab_here(&self, door: &Door) -> bool {
        self.lifts.first().is_some_and(|l| {
            let floor = door.shut.p.1 - door.shut.h.1;
            (self.w[l.block].top() - floor).abs() < 0.02
        })
    }

    /// May this character open that lock?
    pub fn cleared(role: Role, lock: Lock) -> bool {
        match lock {
            Lock::Free => true,
            Lock::Staff => !matches!(role, Role::Civilian | Role::Subject),
            Lock::Sealed => matches!(role, Role::Voss | Role::Warden | Role::Protector),
            Lock::Cell | Lock::Shaft => false,
        }
    }

    pub fn move_door(&mut self, i: usize, dt: f32) {
        let door = &self.doors[i];
        let shut = door.shut;
        let floor = shut.p.1 - shut.h.1;
        // Staff walk up and the door opens. The same goes for a waiting cab.
        let mut wanted = door.lock == Lock::Shaft && self.cab_here(door);
        wanted |= self.guards.iter().any(|g| {
            let d = g.b.p - shut.p;
            // From inside everybody gets out (latch.rs), from outside clearance counts.
            g.up()
                && !g.machine()
                && d.flat().len() < 1.5 + shut.h.0.max(shut.h.2) * 0.5
                && (g.b.p.1 - floor).abs() < 1.2
                && (Self::cleared(g.role, door.lock) || door.lets_out(g))
                && (!g.path.is_empty() || door.open > 0.)
        });
        let live = self.live(door.circuit);
        let held = !self.foam.is_empty() && self.foamed(&self.w[door.block]);
        let door = &mut self.doors[i];
        if held {
            door.hold = 0.;
            return;
        }
        if wanted {
            door.hold = door.hold.max(0.7);
        }
        door.hold = (door.hold - dt).max(0.);
        // Without power a door can still be pushed, slowly.
        let speed = if live { 2.6 } else { 1.1 };
        let opening = door.hold > 0.;
        let before = door.open;
        let mut open = (door.open + if opening { speed } else { -speed } * dt).clamp(0., 1.);
        if open < before {
            // Never close on somebody.
            let blocked = |b: &Body, h: V| bounds(b.p, h).overlaps(shut);
            if blocked(&self.b, LOW)
                || self.guards.iter().any(|g| blocked(&g.b, HUMAN))
                || self.boxes.iter().any(|b| blocked(b, BOX))
            {
                open = before;
                door.hold = 0.4;
            }
        }
        if before == 0. && wanted {
            door.ours = false;
        }
        // Colleagues walk through doors all day long, and nobody looks up. A door that the
        // player has opened is another matter, and so is a lift that brings them.
        let odd = door.ours || door.lock == Lock::Shaft && (self.b.p - shut.p).len() < 3.5;
        if before == 0. && open > 0. || before == 1. && open < 1. {
            self.sounds.push(Cue::Door(shut.p, opening));
            if odd {
                self.noise.push((shut.p, 3.));
            }
        }
        door.open = open;
        self.w[door.block].p = shut.p + door.slide * open;
    }

    /// Open a door for the player, or say why not.
    pub fn push_door(&mut self, i: usize) {
        let door = &self.doors[i];
        if self.foamed(&self.w[door.block]) {
            self.say("STUCK IN FOAM");
            self.sounds.push(Cue::Denied);
            return;
        }
        let live = self.live(door.circuit);
        // Magnetic locks let go when the power fails.
        let allowed = match door.lock {
            Lock::Free => true,
            Lock::Staff => self.card || !live,
            Lock::Cell | Lock::Sealed => !live,
            Lock::Shaft => false,
        } || self.unlatched(door);
        if door.open > 0.5 {
            self.doors[i].hold = 0.;
        } else if allowed || door.hold > 0. {
            // A customer who comes in through an open door is what that door is for.
            let odd = door.lock != Lock::Free || self.standing() != guest::Standing::Guest;
            (self.doors[i].hold, self.doors[i].ours) = (4., odd);
            if odd {
                self.noise.push((self.doors[i].shut.p, 4.));
            }
        } else {
            let reason = match door.lock {
                Lock::Staff => "LOCKED   /   STAFF CARD, HACK OR POWER CUT",
                Lock::Cell => "CELL LOCKED   /   USE THE TERMINAL",
                Lock::Shaft => "CALL THE LIFT FIRST",
                _ => "SEALED   /   HACK OR POWER CUT",
            };
            self.say(reason);
            self.sounds.push(Cue::Denied);
        }
    }

    // --- cameras ------------------------------------------------------------

    /// Current direction of a sweeping camera.
    pub fn cam_dir(&self, i: usize) -> V {
        let c = &self.cams[i];
        let turn = (self.clock * 0.55 + i as f32 * 1.7).sin() * 0.6;
        let (s, k) = turn.sin_cos();
        V(
            c.face.0 * k - c.face.2 * s,
            c.face.1,
            c.face.0 * s + c.face.2 * k,
        )
    }
    pub fn cam_live(&self, i: usize) -> bool {
        let c = &self.cams[i];
        !c.dead && c.off <= 0. && self.live(c.circuit)
    }
    /// Cameras look for the player and raise the alarm.
    pub fn watch(&mut self, dt: f32, scene: &[Block]) {
        self.alarm = (self.alarm - dt).max(0.);
        let eye = self.eye();
        for i in 0..self.cams.len() {
            self.cams[i].off = (self.cams[i].off - dt).max(0.);
            let to = eye - self.cams[i].p;
            let reach = if self.crouch { 8. } else { 11.5 };
            let seen = self.cam_live(i)
                && self.cloak <= 0.
                && !self.cheats.unseen
                && !self.tolerated()
                && to.len() < reach
                && self.cam_dir(i).dot(to.unit()) > 0.74
                && visible(scene, self.cams[i].p, eye)
                && !self.fogged(self.cams[i].p, eye);
            // The very first camera of a mission is slow to make up its mind (tips.rs).
            let patient = self.first_lens(i, seen);
            let c = &mut self.cams[i];
            let before = c.see;
            // Recognition takes about one second up close and three far away.
            let rate = (1.2 - 0.85 * to.len() / reach) * patient;
            c.see = (c.see + if seen { dt * rate } else { -dt * 0.4 }).clamp(0., 1.);
            if c.see >= 1. && before < 1. {
                let p = c.p;
                self.sounds.push(Cue::Alarm(p));
                self.raise(self.b.p, p);
            }
        }
    }

    // --- glass, fuel, fire and water ----------------------------------------

    /// Blow up one of the static fuel barrels.
    pub fn ignite(&mut self, prop: usize) {
        if !self.props[prop] || PROPS[prop].0 != Prop::Barrel {
            return;
        }
        self.props[prop] = false;
        let p = PROPS[prop].1 + Y * 0.45;
        if let Some(b) = self
            .w
            .iter_mut()
            .find(|b| b.kind == Kind::Prop && (b.p - p).len() < 0.1)
        {
            *b = Block::GONE;
        }
        self.spill(PROPS[prop].1, 0.95, 9.);
        self.explode(p, 5.5);
    }
    /// Electrify a pool for a few seconds.
    pub fn charge(&mut self, pool: usize) {
        self.charged[pool] = 5.;
        let (a, b) = level().pools[pool];
        self.sounds.push(Cue::Spark((a + b) * 0.5));
    }
    /// Electrified water shocks whoever stands in it. Fire is in blaze.rs.
    pub fn hazards(&mut self, dt: f32) {
        for t in &mut self.charged {
            *t = (*t - dt).max(0.);
        }
        for i in 0..self.charged.len() {
            if self.charged[i] <= 0. {
                continue;
            }
            if self.pool_at(self.b.p) == Some(i) {
                self.wounded(dt * 24., None);
            }
            for g in 0..self.guards.len() {
                if self.guards[g].up() && self.pool_at(self.guards[g].b.p) == Some(i) {
                    self.guards[g].stun = 2.5;
                    self.guards[g].aim = 0.;
                }
            }
            if self.beat.is_multiple_of(4) {
                let (a, b) = level().pools[i];
                let u = chance(self.beat);
                let v = chance(self.beat + 9);
                let p = V(a.0 + (b.0 - a.0) * u, b.1, a.2 + (b.2 - a.2) * v);
                self.fx.push((p, Y * 1.5, 0.2, 0x9fe8ff));
            }
        }
    }

    /// Lures stuck to crates move with them, and pulse three times.
    pub fn lure_pulses(&mut self, delta: f32) {
        for lure in &mut self.lures {
            if let Some((i, offset)) = lure.anchor {
                lure.point = self.boxes[i].p + offset;
            }
            lure.timer -= delta;
            if lure.timer <= 0. && lure.remaining > 0 {
                lure.remaining -= 1;
                lure.timer += PULSE_INTERVAL;
                self.noise.push((lure.point, 14.));
                self.sounds.push(Cue::Lure(lure.point));
            }
        }
        self.lures.retain(|l| l.remaining > 0 || l.timer > 0.);
    }

    // --- the USE key --------------------------------------------------------

    /// The best thing to use right now. Closer to the crosshair wins; distance
    /// breaks ties. Items within reach work even without aiming at them.
    pub fn target_use(&self) -> Option<Use> {
        // Both hands are full (finisher.rs).
        if self.at_play() || self.staged() || self.slays() || self.pounce.is_some() {
            return None;
        }
        if self.fate != Fate::Active && (self.b.p - EXIT).len() < 2.6 {
            return Some(Use::Extract);
        }
        let eye = self.eye();
        let dir = self.dir();
        let mut best = None;
        let mut score = f32::MAX;
        // `aimed` is how directly the player must look at it (a cosine).
        let mut offer = |what: Use, at: V, reach: f32, aimed: f32| {
            let to = at - eye;
            let feet = (at - self.b.p).len();
            if feet.min(to.len()) > reach || to.unit().dot(dir) < aimed {
                return;
            }
            // An empty bottle or a crate never gets in the way of anything that matters.
            let trifle = match what {
                Use::Grasp(_) => 0.4,
                Use::Shove(i) => if self.jams(i) { -1. } else { 0.4 },
                _ => 0.,
            };
            let s = (1. - to.unit().dot(dir)) * 2. + feet * 0.15 + trifle;
            if s < score {
                score = s;
                best = Some(what);
            }
        };
        let things = &level().things;
        for (i, l) in self.loot.iter().enumerate() {
            offer(Use::Take(i), l.p, REACH, -1.);
        }
        for (i, (p, out)) in steam::VALVES.iter().enumerate() {
            if self.ready(i) {
                offer(Use::Valve(i), *p + *out * 0.1, 1.8, 0.86);
            }
        }
        for (i, p) in hearth::HEARTHS.iter().enumerate() {
            if self.burning(i) {
                offer(Use::Douse(i), *p + Y * hearth::RIM, 1.9, 0.84);
            }
        }
        for i in 0..motor::CARS.len() {
            if self.touchy(i) {
                offer(Use::Kick(i), self.flank(i), 1.5, 0.80);
            }
        }
        for (n, unit) in vending::machines().enumerate() {
            if self.stocked(n) {
                offer(Use::Vend(n), vending::front(unit), 1.7, 0.86);
            }
        }
        if self.flame_at_hand() {
            offer(Use::Light, eye + dir * 0.6, 3., -1.);
        }
        for (n, &i) in blaze::extinguishers().iter().enumerate() {
            if !self.spent[n] {
                offer(Use::Spray(n), things[i].bounds().p, 1.8, 0.93);
            }
        }
        for (n, &i) in sprinkle::buttons().iter().enumerate() {
            if self.bell <= 0. {
                offer(Use::Ring(n), things[i].bounds().p, 1.8, 0.93);
            }
        }
        if self.can_spy() {
            offer(Use::Spy, Game::spyglass_at(), 1.7, 0.8);
        }
        if self.playable() {
            offer(Use::Play, piano::FOOT + V(-0.1, piano::HEIGHT, 0.), 1.9, 0.72);
        }
        if self.can_play_moth() {
            offer(Use::Arcade, cabinet::GLASS, 1.7, 0.80);
        }
        for i in 0..self.radios.len() {
            if (radio::heart(i) - eye).len() < 2.6 && self.tunable(i) {
                offer(Use::Tune(i), radio::heart(i), 1.9, 0.90);
            }
        }
        for (i, p) in self.offers() {
            offer(Use::Grasp(i), p, 1.7, 0.95);
        }
        for (i, d) in level().devices.iter().enumerate() {
            offer(Use::Device(i), d.p, 2., 0.72);
        }
        for (i, d) in self.doors.iter().enumerate() {
            // Aim at the closest point of the door, not its centre.
            let q = eye + dir * (d.shut.p - eye).len().min(2.4);
            let c = d.shut.p;
            let h = d.shut.h;
            let near = V(
                q.0.clamp(c.0 - h.0, c.0 + h.0),
                q.1.clamp(c.1 - h.1, c.1 + h.1),
                q.2.clamp(c.2 - h.2, c.2 + h.2),
            );
            offer(Use::Door(i), near, 2.2, 0.8);
        }
        for (i, b) in self.w.iter().enumerate() {
            if b.kind == Kind::Vent {
                offer(Use::Vent(i), b.p, 1.8, 0.6);
            }
        }
        for (i, b) in self.boxes.iter().enumerate() {
            if (b.p - self.b.p).flat().len() < latch::ARM {
                offer(Use::Shove(i), b.p + Y * BOX.1, 1.8, 0.86);
            }
        }
        for (i, g) in self.guards.iter().enumerate() {
            if g.up() && g.role == Role::Subject && !g.freed {
                offer(Use::Free(i), g.b.p + Y, 2.4, 0.75);
            } else if !g.up() && !g.machine() && self.carry.is_none() && self.limp(i).is_none_or(|l| l.from.is_none()) {
                let severable = i == 0 && g.hp > 0 && self.exposed;
                let what = if severable { Use::Sever } else { Use::Lift(i) };
                offer(what, g.b.p + Y * 0.3, 2.2, 0.55);
            }
        }
        if best.is_none() && (self.carry.is_some() || self.held.is_some()) {
            return Some(Use::Drop);
        }
        best
    }
    /// Text for the on-screen prompt.
    pub fn use_label(&self, what: Use) -> String {
        let l = level();
        match what {
            Use::Take(i) => match self.loot[i].item {
                Item::Credits => "CREDITS",
                Item::Intel => "INTEL",
                Item::Supplies => "SUPPLIES",
                Item::Shard => "NEURAL SHARD",
                Item::Card => "STAFF CARD",
                Item::Pass => "APPOINTMENT CARD",
                Item::Cell => "FLUX CELL",
                Item::Ammo => "ROUNDS",
                Item::Evidence => "EVIDENCE",
                Item::Note => "READ",
                Item::Blueprint => "BLUEPRINT",
            }
            .into(),
            Use::Door(i) if self.doors[i].open <= 0.5 && self.behind_lock(i) => "EMERGENCY RELEASE".into(),
            Use::Door(i) => if self.doors[i].open > 0.5 { "CLOSE" } else { "OPEN" }.into(),
            Use::Device(i) => {
                let d = &l.devices[i];
                match d.kind {
                    Gadget::Breaker => format!(
                        "{} POWER {}",
                        d.circuit.name(),
                        if self.power[d.circuit as usize] { "OFF" } else { "ON" }
                    ),
                    Gadget::Generator => {
                        if self.generator { "SHUT DOWN GENERATOR" } else { "START GENERATOR" }.into()
                    }
                    Gadget::Surveillance => "DISABLE CAMERAS".into(),
                    Gadget::Cells => "RELEASE CELLS".into(),
                    Gadget::Broadcast => "BROADCAST EVIDENCE".into(),
                    Gadget::Lift => {
                        if self.in_cab() { "LIFT UP   [CROUCH]+[USE] DOWN" } else { "CALL LIFT" }.into()
                    }
                    Gadget::Files => "READ".into(),
                    Gadget::Kennel => "PULL THE PLUG".into(),
                    Gadget::Ledger if self.forgiven => "NOTHING OWED".into(),
                    Gadget::Ledger => "WIPE THE RENT LEDGER".into(),
                }
            }
            Use::Valve(_) => "OPEN STEAM VALVE".into(),
            Use::Douse(_) => "PUT OUT THE FIRE".into(),
            Use::Kick(_) => "KICK THE CAR".into(),
            Use::Vend(n) if self.thirsty(n) => format!("BUY A DRINK   {} CR", vending::PRICE),
            Use::Vend(_) => "KICK THE MACHINE".into(),
            Use::Grasp(i) => format!("TAKE {}", self.bits[i].kind.name()),
            Use::Light => "LIGHT THE BOTTLE".into(),
            Use::Spray(_) => "SET OFF EXTINGUISHER".into(),
            Use::Ring(_) => "PULL FIRE ALARM".into(),
            Use::Lift(i) => format!(
                "CARRY {}",
                if self.guards[i].hp > 0 { "SLEEPER" } else { "BODY" }
            ),
            Use::Drop => "PUT DOWN".into(),
            Use::Free(_) => "FREE SUBJECT".into(),
            Use::Sever => "SEVER NEURAL LINK".into(),
            Use::Extract => "EXTRACT".into(),
            Use::Vent(_) => "PRY OPEN".into(),
            Use::Shove(_) => "SHOVE".into(),
            Use::Play => "PLAY THE PIANO".into(),
            Use::Spy => "LOOK THROUGH THE SPYGLASS".into(),
            Use::Arcade => "PLAY MOTH".into(),
            Use::Tune(i) => self.dial_hint(i).into(),
        }
    }
    /// Is the player standing in the main lift?
    fn in_cab(&self) -> bool {
        let slab = self.w[self.lifts[0].block];
        (self.b.p.1 - slab.top()).abs() < 0.3
            && (self.b.p.0 - slab.p.0).abs() < slab.h.0
            && (self.b.p.2 - slab.p.2).abs() < slab.h.2
    }
    pub fn interact(&mut self) {
        let Some(what) = self.target_use() else {
            return;
        };
        match what {
            Use::Take(i) => self.take(i),
            Use::Door(i) => self.push_door(i),
            Use::Device(i) => self.operate(i),
            Use::Valve(i) => self.unscrew(i),
            Use::Douse(i) => self.douse(i),
            Use::Kick(i) => {
                let at = self.flank(i);
                self.sounds.push(Cue::Crash(at, 0.25));
                self.startle(at, 0.2);
            }
            Use::Vend(n) => self.vend(n),
            Use::Grasp(i) => self.grasp(i),
            Use::Light => self.light_up(),
            Use::Spray(n) => self.powder_burst(n),
            Use::Ring(n) => {
                self.ring(level().things[sprinkle::buttons()[n]].bounds().p);
                self.say("FIRE ALARM   /   STAFF DOORS UNLOCKED");
            }
            Use::Lift(i) => {
                self.put_down();
                self.carry = Some(i);
                self.let_drop(i);
                self.guards[i].path.clear();
                self.recall(i);
                self.say("CARRYING   /   [FIRE] TO THROW   [USE] TO PUT DOWN");
            }
            Use::Drop => {
                self.put_down();
                if let Some(i) = self.carry.take() {
                    self.lay_down(i);
                    self.bind(i);
                    self.sounds.push(Cue::Body(self.guards[i].b.p));
                    self.noise.push((self.b.p, 4.));
                }
            }
            Use::Free(i) => self.rescue(i),
            Use::Sever => {
                self.fate = Fate::Severed;
                self.sounds.push(Cue::Objective);
                self.say("VOSS SEVERED   /   REACH EXTRACTION");
            }
            Use::Extract => {
                self.board();
                self.sounds.push(Cue::Objective);
            }
            Use::Vent(i) => self.shatter(i, shards::Blow::new(self.w[i].p, O, 0.)),
            Use::Shove(i) => self.shove(i),
            Use::Play => self.sit_down(),
            Use::Spy => self.spy(),
            Use::Arcade => self.step_up(),
            Use::Tune(i) => self.turn_dial(i),
        }
    }
    /// Carry a body along, and finish a sleeper hold.
    pub fn hold(&mut self, dt: f32) {
        if let Some(i) = self.carry {
            let back = self.dir().flat().unit() * 0.45;
            let g = &mut self.guards[i];
            g.b.p = self.b.p + Y * 0.55 - back;
            g.b.v = self.b.v;
        }
        // Whoever dies in the grip, of a stray shot for example, falls down like all the others.
        self.grab = self.grab.filter(|(i, _)| self.guards[*i].up());
        // Nobody is held at arm's length and longer: a Glitch, or anything else that carries one
        // of the two away, opens the grip. Whoever was in it knows very well what that was.
        if let Some((i, _)) = self.grab.filter(|(i, _)| (self.guards[*i].b.p - self.b.p).len() > GRIP) {
            self.grab = None;
            if !self.cheats.unseen {
                let at = self.guards[i].b.p;
                let g = &mut self.guards[i];
                (g.alert, g.known) = (g.alert.max(0.9), at - g.face * 1.2);
                self.speak(i, Bark::Pain);
            }
        }
        if let Some((i, left)) = self.grab {
            let g = &mut self.guards[i];
            g.motion.set(Act::Stagger);
            g.stun = 0.3;
            if left - dt <= 0. {
                self.grab = None;
                self.subdue(i);
            } else {
                self.grab = Some((i, left - dt));
            }
        }
    }

    pub fn take(&mut self, i: usize) {
        let l = self.loot.remove(i);
        self.sounds.push(Cue::Pickup);
        match l.item {
            Item::Credits => {
                self.credits += 50;
                self.say("+50 CREDITS   /   [UPGRADES] TO UPGRADE");
            }
            Item::Shard => {
                self.shards += 1;
                self.say("NEURAL SHARD   /   [UPGRADES] TO UPGRADE");
            }
            Item::Intel => {
                self.clues += 1;
                self.credits += 25;
                self.say(INTEL[(self.clues - 1).min(2)]);
                match self.clues {
                    1 => self.located = true,
                    2 => {
                        for c in self.cams.iter_mut().filter(|c| c.circuit == Circuit::Street) {
                            c.off = 9999.;
                        }
                    }
                    _ => self.guards[0].hp = self.guards[0].hp.min(1),
                }
            }
            Item::Supplies => {
                self.hp = self.vitality();
                let bonus = if self.has(Upgrade::Capacity) { 5 } else { 3 };
                for a in &mut self.ammo {
                    *a += bonus;
                }
                self.say("RESUPPLIED   /   HEALTH RESTORED");
            }
            Item::Ammo => {
                let bonus = if self.has(Upgrade::Capacity) { 4 } else { 2 };
                for a in &mut self.ammo {
                    *a += bonus;
                }
                self.ammo[0] += bonus * 2;
                self.say("LAUNCHER ROUNDS");
            }
            Item::Card => {
                self.card = true;
                self.say("STAFF CARD   /   OPENS STAFF DOORS");
            }
            Item::Pass => {
                self.pass = guest::Pass::Valid;
                self.patience = guest::PATIENCE;
                self.sounds.push(Cue::Objective);
                self.say("APPOINTMENT 02:40   /   WALK IN LIKE A CUSTOMER");
            }
            Item::Cell => {
                self.energy = 100.;
                self.say("FLUX RESTORED");
            }
            Item::Evidence => {
                self.evidence[l.id] = true;
                let n = self.evidence.iter().filter(|e| **e).count();
                self.sounds.push(Cue::Objective);
                self.say(&format!("{}   /   EVIDENCE {n} OF 3", EVIDENCE[l.id]));
            }
            Item::Blueprint => {
                self.plans += 1;
                self.sounds.push(Cue::Objective);
                self.say("BLUEPRINT   /   ONE WEAPON MODIFICATION");
            }
            Item::Note => {
                self.fold_now();
                self.reading = Some(l.id);
                self.notes.push(l.id);
                if l.id == NOTE_VOSS_ROUTINE {
                    self.located = true;
                }
            }
        }
    }

    fn operate(&mut self, i: usize) {
        let d = level().devices[i];
        // Everything except the breakers themselves needs electricity.
        let manual = matches!(d.kind, Gadget::Breaker | Gadget::Generator);
        if !manual && !self.live(d.circuit) {
            self.say("NO POWER");
            self.sounds.push(Cue::Denied);
            return;
        }
        match d.kind {
            Gadget::Breaker => {
                let on = !self.power[d.circuit as usize];
                self.switch(d.circuit, on, d.p);
            }
            Gadget::Generator => {
                self.generator = !self.generator;
                self.sounds.push(Cue::Breaker(d.p, self.generator));
                self.noise.push((d.p, 20.));
                self.say(if self.generator {
                    "GENERATOR RUNNING"
                } else {
                    "BUILDING DARK   /   MAGNETIC LOCKS RELEASED"
                });
            }
            Gadget::Surveillance => {
                for c in &mut self.cams {
                    c.off = 99999.;
                }
                self.sounds.push(Cue::Switch);
                self.say("SURVEILLANCE NETWORK OFFLINE");
            }
            Gadget::Cells => {
                for door in &mut self.doors {
                    if door.lock == Lock::Cell {
                        // For good. They stand open, and whoever closes one opens it again.
                        (door.lock, door.hold, door.ours) = (Lock::Free, latch::FOR_GOOD, true);
                    }
                }
                self.sounds.push(Cue::Switch);
                self.say("HOLDING CELLS RELEASED");
            }
            Gadget::Broadcast => self.broadcast(),
            Gadget::Lift => self.call_lift(d),
            Gadget::Files => {}
            Gadget::Kennel => self.unplug(),
            Gadget::Ledger => self.forgive(),
        }
    }
    fn call_lift(&mut self, d: Device) {
        let riding = self.in_cab();
        let down = self.crouch;
        let lift = &mut self.lifts[d.id];
        let last = lift.stops.len() - 1;
        // From inside, go one storey. From outside, come to this storey.
        lift.goal = if riding {
            if down {
                lift.goal.saturating_sub(1)
            } else {
                (lift.goal + 1).min(last)
            }
        } else {
            (0..=last)
                .min_by(|a, b| {
                    let far = |i: usize| (lift.stops[i] + 1.3 - d.p.1).abs();
                    far(*a).total_cmp(&far(*b))
                })
                .unwrap()
        };
        self.sounds.push(Cue::Lift(d.p, true));
        self.noise.push((d.p, 7.));
    }
    fn rescue(&mut self, i: usize) {
        let g = &mut self.guards[i];
        g.freed = true;
        g.mind = Mind::Flee;
        g.since = 0.;
        // Head for the station, where nobody asks for papers.
        g.goal = V(-28., UNDER, -20.);
        g.path = level().nav.path(g.b.p, g.goal).unwrap_or_default();
        g.path.reverse();
        self.tally.rescued += 1;
        self.sounds.push(Cue::Objective);
        self.say("SUBJECT FREED");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::arena;

    #[test]
    fn a_glitch_opens_the_grip_and_whoever_was_held_does_not_fall_asleep_alone() {
        let mut g = arena();
        let (p, f) = (g.guards[1].b.p, g.guards[1].face);
        g.b = body(p - f * 1.1);
        g.yaw = f.0.atan2(-f.2);
        g.energy = 100.;
        g.key(10);
        assert!(g.grab.is_some_and(|(i, _)| i == 1));
        (0..20).for_each(|_| g.tick(1. / 120., &[0; 512]));
        assert!(g.grab.is_some());
        g.yaw += std::f32::consts::PI;
        g.power(0);
        assert!((g.b.p - p).len() > 4., "{:?}", g.b.p);
        (0..300).for_each(|_| g.tick(1. / 120., &[0; 512]));
        assert!(g.grab.is_none() && g.guards[1].up() && g.guards[1].mind != Mind::Routine, "{:?}", g.guards[1].mind);
    }
}

//! The five cybernetic powers and every upgrade.
//!
//! All powers draw on Flux (`energy`, 0..100), which refills on its own.
use super::*;

data! {
    /// Order matters: `UPGRADES` below lists the same entries in the same order,
    /// and the first five can be bought with the keys 1 to 5.
    #[derive(PartialOrd)]
    enum Upgrade {
        Range, SlowLong, WireLong, Force, VeilLong,
        DoubleGlitch, Momentum, Suspend, Silent, Terminal, Afterimage,
        SlowDeep, Reflex, Puppet, Launch, Pull, VeilStrike,
        Vitality, Fleet, Cushion, Strength, SoftStep, AirStep, Capacity, Suppressor,
        Cycle, Ricochet, Edge, Monofilament,
    }
}
/// How an upgrade is presented and paid for.
pub struct Offer {
    pub group: &'static str,
    pub name: &'static str,
    pub effect: &'static str,
    pub credits: i32,
    pub shards: i32,
    /// Blueprints, which only the weapon modifications need.
    pub plans: i32,
}
const fn offer(
    group: &'static str,
    name: &'static str,
    effect: &'static str,
    credits: i32,
    shards: i32,
) -> Offer {
    Offer { group, name, effect, credits, shards, plans: 0 }
}
/// Something built from a blueprint.
const fn plan(group: &'static str, name: &'static str, effect: &'static str) -> Offer {
    Offer { group, name, effect, credits: 50, shards: 0, plans: 1 }
}
pub const UPGRADES: [Offer; 29] = [
    offer("GLITCH", "EXTENDED RANGE", "11 m becomes 17 m", 50, 0),
    offer("OVERCLOCK", "LONG BURST", "5 s becomes 9 s", 50, 0),
    offer("GHOSTWIRE", "ROOT ACCESS", "Hacks, and hijacked eyes, are permanent", 50, 0),
    offer("IMPULSE", "AMPLIFIER", "60 percent more force", 50, 0),
    offer("BLACKOUT", "DEEP VEIL", "5 s becomes 10 s", 50, 0),
    offer("GLITCH", "DOUBLE GLITCH", "Second jump at half cost", 0, 1),
    offer("GLITCH", "MOMENTUM INJECTION", "Arrive at speed", 0, 1),
    offer("GLITCH", "SUSPENDED EXECUTION", "Time crawls while aiming in air", 0, 2),
    offer("GLITCH", "SILENT RECONSTRUCTION", "Arrive without a sound", 0, 1),
    offer("GLITCH", "TERMINAL VELOCITY", "Aerial kills ignore armor", 0, 2),
    offer("GLITCH", "AFTERIMAGE", "Leaves a decoy behind", 0, 2),
    offer("OVERCLOCK", "NEAR ZERO", "The world almost stops", 0, 2),
    offer("OVERCLOCK", "REFLEX", "Starts itself before a fatal hit", 0, 1),
    offer("GHOSTWIRE", "PUPPET", "Guards fight for you", 0, 2),
    offer("IMPULSE", "SELF PROPULSION", "Aim down to launch yourself", 0, 1),
    offer("IMPULSE", "INVERTED", "Crouch to pull instead", 0, 1),
    offer("BLACKOUT", "SHROUDED STRIKE", "Attacks do not break the veil", 0, 2),
    offer("BODY", "VITALITY", "150 health", 100, 0),
    offer("BODY", "FLEET", "12 percent faster", 100, 0),
    offer("BODY", "CUSHION", "Survive longer falls", 100, 0),
    offer("BODY", "STRENGTH", "Carry bodies at full speed", 50, 0),
    offer("BODY", "SOFT STEP", "Quieter steps and landings", 100, 0),
    offer("BODY", "AIR STEP", "Hold [JUMP] to jump again in midair", 50, 0),
    offer("VECTOR", "CAPACITY", "More rounds from supplies", 50, 0),
    offer("VECTOR", "SUPPRESSOR", "Shots are hard to hear", 100, 0),
    plan("VECTOR", "RAPID CYCLE", "Half the wait between shots"),
    plan("VECTOR", "RICOCHET", "Spikes bounce once, towards a guard"),
    plan("RAZOR", "CAPACITOR EDGE", "A kill with the blade gives 20 Flux"),
    plan("RAZOR", "MONOFILAMENT", "Cuts the bolts of locked doors. Loud"),
];
/// Flux cost of each power, in the order of their keys.
const COST: [f32; 5] = [22., 38., 18., 28., 42.];
/// Seconds a hijacked camera works for the player.
const HIJACK: f32 = 22.;

impl Game {
    pub fn has(&self, u: Upgrade) -> bool {
        self.owned[u as usize]
    }
    /// Maximum health.
    pub fn vitality(&self) -> f32 {
        if self.has(Upgrade::Vitality) {
            150.
        } else {
            100.
        }
    }
    /// How fast the world runs compared with the player.
    pub fn world_rate(&self) -> f32 {
        if self.slow <= 0. {
            1.
        } else if self.has(Upgrade::SlowDeep) {
            0.07
        } else {
            0.22
        }
    }
    /// Flux that a power takes, in the order of the number keys.
    pub fn cost(&self, i: usize) -> f32 {
        if i == 0 { self.glitch_cost() } else { COST[i] }
    }
    /// What the next Glitch costs.
    pub fn glitch_cost(&self) -> f32 {
        if self.chain > 0. && self.has(Upgrade::DoubleGlitch) {
            COST[0] * 0.5
        } else {
            COST[0]
        }
    }

    // --- upgrade screen -----------------------------------------------------

    /// Keys while the upgrade screen is open.
    pub fn browse(&mut self, k: i32) {
        let n = UPGRADES.len();
        match k {
            // Up, down (arrows or W/S). The list is shown in two columns.
            82 | 26 => self.cursor = (self.cursor + n - 1) % n,
            81 | 22 => self.cursor = (self.cursor + 1) % n,
            // The left column may be one longer than the right one.
            79 | 80 | 4 | 7 => {
                let half = n.div_ceil(2);
                self.cursor = if self.cursor < half { (self.cursor + half).min(n - 1) } else { self.cursor - half };
            }
            40 | 44 | 8 => self.buy(self.cursor),
            30..=34 => self.buy((k - 30) as usize),
            _ => {}
        }
    }
    pub fn affords(&self, o: &Offer) -> bool {
        self.credits >= o.credits && self.shards >= o.shards && self.plans >= o.plans
    }
    pub fn buy(&mut self, i: usize) {
        let o = &UPGRADES[i];
        if self.owned[i] {
            return;
        }
        if !self.affords(o) {
            self.sounds.push(Cue::Denied);
            return;
        }
        self.credits -= o.credits;
        self.shards -= o.shards;
        self.plans -= o.plans;
        self.owned[i] = true;
        if i == Upgrade::Vitality as usize {
            self.hp = self.vitality();
        }
        self.sounds.push(Cue::Switch);
    }

    // --- all powers ---------------------------------------------------------

    /// Use power 0..4 if there is enough Flux.
    pub fn power(&mut self, i: usize) {
        if self.pounce.is_some() || self.hurry() {
            return;
        }
        let cost = self.cost(i);
        if self.energy < cost {
            self.say("LOW CHARGE");
            return;
        }
        let e = self.eye();
        let cue = match i {
            0 => {
                if !self.glitch() {
                    return;
                }
                // The discount applies to every second jump, not to all of them.
                self.chain = if self.chain > 0. { 0. } else { 1.6 };
                // Arriving somewhere gives the second jump back.
                (self.leapt, self.stepped) = (false, false);
                Cue::Glitch
            }
            1 => {
                self.slow = if self.has(Upgrade::SlowLong) { 9. } else { 5. };
                Cue::Overclock(true)
            }
            2 => {
                if !self.ghostwire() {
                    return;
                }
                Cue::Power
            }
            3 => {
                let launch = self.has(Upgrade::Launch) && self.pitch < -0.85;
                if launch {
                    self.b.v.1 = 13.;
                    self.b.v = self.b.v + self.dir().flat().unit() * 3.;
                    self.b.ground = false;
                    self.jump_grace = 0.;
                    self.noise.push((self.b.p, 12.));
                    self.shock(e, self.dir(), shock::Blow::Push);
                } else {
                    self.blast(e, true);
                }
                // The launch off the floor always pushes.
                Cue::Well(!launch && self.has(Upgrade::Pull) && self.crouch)
            }
            _ => {
                self.cloak = if self.has(Upgrade::VeilLong) { 10. } else { 5. };
                Cue::Blackout(true)
            }
        };
        self.sounds.push(cue);
        self.poise.cast = 0.;
        self.poise.power = i;
        self.poise.inward = self.waves.last().is_some_and(|w| w.kind == shock::Blow::Pull);
        self.energy -= cost;
    }

    /// Hack the device or enemy closest to the crosshair.
    fn ghostwire(&mut self) -> bool {
        let e = self.eye();
        let d = self.shot();
        let w = self.scene();
        let long = self.has(Upgrade::WireLong);
        // Candidates: how centred they are, and what they are.
        enum Prey {
            Cam(usize),
            Guard(usize),
            Door(usize),
            Device(usize),
        }
        let mut best: Option<(f32, Prey)> = None;
        let mut offer = |at: V, prey: Prey, reach: f32, solid: bool| {
            let to = at - e;
            let score = to.unit().dot(d);
            // A door or wall panel is itself solid, so test just in front of it.
            let seen = if solid {
                wall(&w, e, to.unit()) > to.len() - 0.45
            } else {
                visible(&w, e, at)
            };
            if to.len() < reach && score > 0.965 && seen && best.as_ref().is_none_or(|b| score > b.0)
            {
                best = Some((score, prey));
            }
        };
        for (i, c) in self.cams.iter().enumerate() {
            if !c.dead {
                offer(c.p, Prey::Cam(i), 45., false);
            }
        }
        for (i, g) in self.guards.iter().enumerate() {
            let puppet = self.has(Upgrade::Puppet)
                && g.hostile()
                && !matches!(g.role, Role::Warden | Role::Technician | Role::Protector);
            if g.up() && (g.machine() || puppet) {
                offer(g.b.p + Y * (g.size().1), Prey::Guard(i), 30., false);
            }
        }
        for (i, door) in self.doors.iter().enumerate() {
            if door.lock != Lock::Free && door.lock != Lock::Shaft {
                offer(door.shut.p, Prey::Door(i), 20., true);
            }
        }
        for (i, dev) in level().devices.iter().enumerate() {
            if matches!(dev.kind, Gadget::Breaker | Gadget::Generator) {
                offer(dev.p, Prey::Device(i), 20., true);
            }
        }
        match best {
            Some((_, Prey::Cam(i))) => {
                if self.cams[i].mine > 0. {
                    // Already ours: look through it, free of charge.
                    self.enter_feed(i);
                    return false;
                }
                let time = if long { 9999. } else { HIJACK };
                self.cams[i].off = self.cams[i].off.max(time);
                self.cams[i].mine = time;
                let origin = self.cams[i].p;
                // Its signal jams the helmets of guards in view.
                for g in &mut self.guards {
                    if (g.b.p - origin).len() < 14.
                        && !matches!(g.role, Role::Warden | Role::Protector)
                        && g.hostile()
                        && visible(&w, origin, g.b.p + Y)
                    {
                        g.alert = 0.;
                        g.fire = 6.;
                    }
                }
                self.say("CAMERA HIJACKED   /   IT WATCHES FOR YOU   /   [GHOSTWIRE] AGAIN FOR ITS PICTURE");
            }
            Some((_, Prey::Guard(i))) => {
                let g = &mut self.guards[i];
                g.turned = if g.machine() && long { 9999. } else { 18. };
                g.alert = 0.;
                g.mind = Mind::Routine;
                g.path.clear();
                self.say("PUPPET   /   FIGHTING FOR YOU");
            }
            Some((_, Prey::Door(i))) => {
                self.doors[i].hold = if long { 9999. } else { 8. };
                self.say("LOCK OVERRIDDEN");
            }
            Some((_, Prey::Device(i))) => {
                let dev = level().devices[i];
                if dev.kind == Gadget::Generator {
                    self.generator = !self.generator;
                    self.sounds.push(Cue::Breaker(dev.p, self.generator));
                } else {
                    let on = !self.power[dev.circuit as usize];
                    self.switch(dev.circuit, on, dev.p);
                }
                self.say(&format!("{} BREAKER THROWN", dev.circuit.name()));
            }
            None => {
                self.say("AIM AT A CAMERA, LOCK, BREAKER OR DRONE");
                return false;
            }
        }
        true
    }
    /// Switch the view to a hijacked camera.
    fn enter_feed(&mut self, i: usize) {
        if self.remote.is_none() {
            self.gaze = Some((self.yaw, self.pitch));
        }
        self.remote = Some(i);
        self.tuned = 0.;
        let d = self.cam_dir(i);
        self.yaw = d.0.atan2(-d.2);
        self.pitch = d.1.asin();
        self.aim = false;
        self.sounds.push(Cue::Lens);
        self.say("CAMERA FEED   /   [USE] TO LEAVE, [GHOSTWIRE] TO HOP");
    }
    /// From one camera feed, jump to another camera in view.
    pub fn hop(&mut self) {
        let Some(from) = self.remote else { return };
        let (o, d, w) = (self.cams[from].p, self.dir(), self.scene());
        let next = (0..self.cams.len())
            .filter(|&i| {
                let to = self.cams[i].p - o;
                i != from
                    && !self.cams[i].dead
                    && self.live(self.cams[i].circuit)
                    && to.unit().dot(d) > 0.95
                    && visible(&w, o, self.cams[i].p)
            })
            .max_by(|a, b| {
                let score = |i: usize| (self.cams[i].p - o).unit().dot(d);
                score(*a).total_cmp(&score(*b))
            });
        let Some(i) = next else {
            self.say("NO OTHER CAMERA IN VIEW");
            return;
        };
        if self.energy < COST[2] {
            self.say("LOW CHARGE");
            return;
        }
        self.energy -= COST[2];
        self.cams[i].off = self.cams[i].off.max(HIJACK);
        self.cams[i].mine = self.cams[i].mine.max(HIJACK);
        self.enter_feed(i);
    }
    /// Mark guards that the active camera feed is looking at.
    pub fn scout(&mut self, scene: &[Block]) {
        let Some(i) = self.remote else { return };
        let (o, d) = (self.camera(), self.dir());
        for j in 0..self.guards.len() {
            let g = &self.guards[j];
            let to = g.b.p + Y - o;
            if g.up() && to.len() < 40. && to.unit().dot(d) > 0.75 && visible(scene, o, g.b.p + Y) {
                self.guards[j].marked = 30.;
                if j == 0 {
                    self.located = true;
                }
            }
        }
        // The feed ends with the hijack, the power or the camera.
        if !self.cam_ours(i) {
            self.remote = None;
            self.say("SIGNAL LOST");
        }
    }

    // --- force --------------------------------------------------------------

    /// Push things away from `p`. With `push` it is Impulse: a cone along the
    /// aim. Otherwise it is an explosion in all directions.
    pub fn blast(&mut self, p: V, push: bool) {
        if !push {
            self.explode(p, 5.);
            return;
        }
        let w = self.w.clone();
        let d = self.shot();
        let power = if self.has(Upgrade::Force) { 1.6 } else { 1. };
        let pull = self.has(Upgrade::Pull) && self.crouch;
        // Velocity given to something standing at `a`, zero if out of reach.
        let kick = |a: V| {
            let v = a + Y * 0.8 - p;
            let caught = v.len() < 9. * power && v.unit().dot(d) > 0.63;
            if !caught || !clear(&w, p, a + Y * 0.8) {
                O
            } else if pull {
                v.unit() * -9. + Y * 4.
            } else {
                (d * 16. + Y * 7.) * power
            }
        };
        for i in 0..self.guards.len() {
            let k = kick(self.guards[i].b.p);
            if k == O {
                continue;
            }
            // Enforcers are too heavy, Wardens are shielded.
            let braced = matches!(self.guards[i].role, Role::Enforcer | Role::Warden);
            self.guards[i].stun = self.guards[i].stun.max(1.2);
            self.guards[i].b.v = if braced { k * 0.3 } else { k };
            self.guards[i].b.ground = false;
            if !pull && !braced {
                self.strike(i, 1, k, true);
            }
        }
        for b in &mut self.boxes {
            b.v = b.v + kick(b.p) * 1.4
        }
        self.sweep_up(kick);
        self.buffet(p, 0., kick);
        if !pull {
            // So do fires go out.
            for (i, at) in hearth::HEARTHS.iter().enumerate() {
                if kick(*at + Y * (hearth::RIM - 0.4)) != O {
                    self.douse(i);
                }
            }
            // Cars do not move, but they notice.
            let far = wall(&w, p, d);
            if far < 9. * power {
                self.startle(p + d * far, 0.8);
            }
            // Panes in the cone burst. Test each one's nearest point.
            for i in 0..self.w.len() {
                let b = self.w[i];
                if matches!(b.kind, Kind::Glass | Kind::Vent) {
                    let v = b.p - p;
                    if v.len() < 6. * power && v.unit().dot(d) > 0.55 {
                        self.shatter(i);
                    }
                }
            }
        }
        self.noise.push((p, 12.));
        self.shock(p, d, if pull { shock::Blow::Pull } else { shock::Blow::Push });
        for i in 0..26 {
            let a = i as f32 * 2.4;
            let spread = V(a.sin(), a.cos() * 0.7, (a * 3.).sin()) * 8.;
            self.fx.push((p, spread + d * if pull { -4. } else { 18. }, 0.38, 0x1f5a5c));
        }
    }
    /// Explosion: hurts, throws, breaks glass and ignites fuel within `r`.
    pub fn explode(&mut self, p: V, r: f32) {
        let w = self.w.clone();
        // Lift the test point off surfaces so the floor does not shield anyone.
        let o = p + Y * 0.15;
        let push = |a: V| {
            let v = a + Y * 0.8 - p;
            if v.len() < r && visible(&w, o, a + Y * 0.8) {
                v.unit() * 11. + Y * 6.
            } else {
                O
            }
        };
        for i in 0..self.guards.len() {
            let k = push(self.guards[i].b.p);
            if k != O {
                self.guards[i].b.v = k;
                self.strike(i, 3, k, true);
            }
        }
        for b in &mut self.boxes {
            b.v = b.v + push(b.p) * 1.4
        }
        self.sweep_up(push);
        self.buffet(p, 2.2, push);
        let to = self.eye() - p;
        if to.len() < 4. {
            self.b.v = self.b.v + to.unit() * 10.;
            self.wounded(32., None);
        }
        self.shatter_near(p, r * 0.9);
        self.jolt(p, r * 0.7);
        self.scorch(p, r);
        for c in 0..self.cams.len() {
            if (self.cams[c].p - p).len() < r * 0.8 {
                self.cams[c].dead = true;
            }
        }
        for i in 0..PROPS.len() {
            if (PROPS[i].1 + Y * 0.45 - p).len() < r * 0.6 {
                self.ignite(i);
            }
        }
        for i in 0..40 {
            let a = i as f32 * 2.4;
            let v = V(a.sin(), a.cos() * 0.7, (a * 3.).sin()) * 8.;
            self.fx.push((p, v, 0.38, 0xff7733));
        }
        self.shock(p, O, shock::Blow::Fire);
        self.sounds.push(Cue::Blast(p));
        self.noise.push((p, 26.));
    }
}

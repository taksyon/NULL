//! One simulation step, and everything the player's own body does.
//!
//! `tick` is the heart of the game. Its order matters: doors and lifts move first,
//! then the player, then characters (who react to the noises made so far), then
//! projectiles. The world can run slower than the player: while Overclock
//! is active, `delta` (world time) is smaller than `dt` (player time).
use super::*;

/// Seconds of real time between two steps of the world.
pub const STEP: f64 = 1. / 120.;

impl Game {
    pub fn new() -> Self {
        let l = level();
        // Turn every entry of the cast list into a living character.
        let mut guards = l
            .cast
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let post = &s.route[0];
                Guard {
                    role: s.role,
                    look: s.look,
                    spawn: i,
                    gait: Gait::default(),
                    motion: Motion::default(),
                    b: body(post.p),
                    home: post.p,
                    face: post.face,
                    focus: post.p,
                    attention: 0.,
                    hp: s.role.stats().hp,
                    alert: 0.,
                    boss: i == 0,
                    sleep: false,
                    fire: 0.,
                    aim: 0.,
                    mind: Mind::Routine,
                    since: 0.,
                    sees: false,
                    lost: 99.,
                    known: O,
                    blinked: false,
                    leg: 0,
                    // Spread the first departures so patrols do not march in step.
                    wait: post.wait * (0.3 + 0.7 * chance(i as u32)),
                    path: Vec::new(),
                    goal: post.p,
                    repath: 0.,
                    stuck: 0.,
                    checked: 0,
                    task: None,
                    stun: 0.,
                    turned: 0.,
                    glued: 0.,
                    marked: 0.,
                    found: false,
                    missed: false,
                    recalled: false,
                    hush: 0.,
                    report: 0.,
                    freed: false,
                    dormant: s.role == Role::Hunter,
                    scent: 0,
                    keen: false,
                    coil: 0.,
                    phase: 0.,
                    bare: 0.,
                    volts: 0.,
                    torch: 0.,
                    seated: 0.,
                    tilt: 0.,
                    gloom: false,
                    drill: false,
                    aloft: None,
                    cover: 0.,
                    duty: teamwork::Duty::default(),
                }
            })
            .collect::<Vec<_>>();
        // For trying things out: `--rich` starts with enough to install every upgrade.
        let rich = std::env::args().any(|a| a == "--rich") as i32;
        // Whoever has a chair is already on it.
        for g in &mut guards {
            if let Some(seat) = l.seats.iter().find(|s| s.post == g.home) {
                (g.b.p, g.face, g.seated) = (seat.p, seat.face, 1.);
                g.motion.set(l.cast[g.spawn].route[0].act);
            }
        }
        // Worked out once, and not in the middle of the first fight.
        teamwork::gates();
        Self {
            w: l.w.clone(),
            boxes: l.boxes.iter().map(|p| body(*p)).collect(),
            doors: l.doors.clone(),
            lifts: l.lifts.clone(),
            cams: l.cams.clone(),
            loot: l.loot.clone(),
            power: vec![true; Circuit::ALL.len()],
            generator: true,
            outage: vec![0.; Circuit::ALL.len()],
            dark: vec![false; l.lamps.len()],
            ways: 0,
            changes: Vec::new(),
            team: teamwork::Team::default(),
            props: vec![true; PROPS.len()],
            lures: Vec::new(),
            steam: vec![0.; steam::VALVES.len()],
            embers: vec![0.; hearth::HEARTHS.len()],
            motors: vec![motor::Motor::FULL; motor::CARS.len()],
            automats: vec![vending::Automat::NEW; vending::machines().count()],
            radios: radio::tuned(),
            slings: loads::hang(l),
            pass: guest::Pass::Missing,
            patience: guest::PATIENCE,
            bits: toss::lay_out(l),
            held: None,
            bolts: Vec::new(),
            fires: Vec::new(),
            singe: vec![0.; blaze::fuels().len()],
            scars: Vec::new(),
            mist: Vec::new(),
            powder: Vec::new(),
            spent: vec![false; blaze::extinguishers().len()],
            nozzles: vec![sprinkle::Nozzle::default(); sprinkle::heads().len()],
            bell: 0.,
            bell_at: O,
            charged: vec![0.; l.pools.len()],
            guards,
            alarm: 0.,
            heat: 0,
            rollcall: 50.,
            trail: Vec::new(),
            washed: false,
            gait: Gait::default(),
            motion: Motion::default(),
            poise: Poise::default(),
            b: body(START),
            yaw: 0.,
            pitch: 0.295,
            third: false,
            boom: Boom::default(),
            crouch: false,
            sneak: false,
            ran: false,
            low: 0.,
            slide: 0.,
            regain: 0.,
            owed: V(0., 0., 0.),
            wake: Vec::new(),
            glide: glide::Glide::default(),
            foothold: Default::default(),
            lean: 0.,
            duck: 0.,
            mantle: None,
            climber: pipes::Climber::default(),
            ledge: holds::Ledge::default(),
            jump_grace: 0.,
            jump_buffer: 0.,
            jumping: false,
            stale: false,
            leapt: false,
            dashed: false,
            knelt: false,
            dug: 0.,
            stepped: false,
            tread: 0.,
            hp: 100.,
            energy: 100.,
            credits: 3000 * rich,
            shards: 40 * rich,
            plans: 9 * rich,
            card: false,
            clues: 0,
            evidence: [false; 3],
            owned: vec![false; Upgrade::ALL.len()],
            ammo: [12, 6, 4, 3, 4, 4, 3, 3, 4, 100],
            picked: 0.,
            hushed: false,
            nodding: 1.,
            blinks: 0,
            foam: Vec::new(),
            pings: Vec::new(),
            grapple: Default::default(),
            oculus: Default::default(),
            optic: 0.,
            trigger: Default::default(),
            round: 0,
            slow: 0.,
            cloak: 0.,
            chain: 0.,
            warp: (O, 0.),
            rift: Rift::default(),
            arc: Arc::default(),
            glints: Vec::new(),
            burns: Vec::new(),
            veil: Veil::default(),
            cipher: Cipher::default(),
            waves: Vec::new(),
            decoy: None,
            sights: Vec::new(),
            turn: 0,
            tuned: 0.,
            gaze: None,
            glimmer: glimmer::Glimmer::default(),
            remote: None,
            piano: piano::Piano::default(),
            spyglass: Default::default(),
            cabinet: cabinet::Cabinet::default(),
            block: false,
            parry: 0.,
            grab: None,
            pounce: None,
            leap: 0.,
            plunge: plunge::Plunge::default(),
            haul: None,
            smear: stains::Smear::default(),
            finish: None,
            assassin: assassin::Assassin::default(),
            carry: None,
            windup: None,
            limps: Vec::new(),
            light: 0.5,
            mingled: false,
            menace: 0.,
            clock: 0.,
            msg: String::new(),
            timer: 0.,
            cool: 0.,
            hit: 0.,
            flash: 0.,
            slash: 0.,
            menu: true,
            shop: false,
            won: false,
            leaving: 0.,
            aim: false,
            cursor: 0,
            reading: None,
            notes: Vec::new(),
            journal: false,
            speech: Vec::new(),
            chat: None,
            rats: vermin::litter(),
            lull: 5.,
            told: Vec::new(),
            on_air: None,
            hints: Vec::new(),
            fx: Vec::new(),
            stains: Vec::new(),
            spurts: Vec::new(),
            breaks: Vec::new(),
            heap: shards::Heap::default(),
            sounds: Vec::new(),
            noise: Vec::new(),
            fate: Fate::Active,
            exposed: false,
            forgiven: false,
            located: false,
            tally: Tally { tested: rich > 0, ..Tally::default() },
            mercy: Default::default(),
            tips: Default::default(),
            cheats: Cheats::default(),
            beat: 0,
        }
    }

    // --- where the player is and looks -------------------------------------

    /// Unit vector of the view direction. Yaw 0 looks north.
    pub fn dir(&self) -> V {
        V(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        )
    }
    pub fn right(&self) -> V {
        V(self.yaw.cos(), 0., self.yaw.sin())
    }
    pub fn eye(&self) -> V {
        self.leaving_eye(self.spy_eye(self.ear()))
    }
    /// Where the head is. The eyes can be elsewhere for a while (spyglass.rs), the ears never are.
    pub fn ear(&self) -> V {
        // On stairs the eyes rise evenly although the body jumps from tread to tread.
        let height = 1.62 - 0.62 * self.low + self.motion.trail;
        let usual = self.unbowed(height) - Y * self.duck;
        self.leaning_eye(self.seated_eye(self.slay_eye(self.staged_eye(usual))))
    }
    /// The eyes as high as the body wants them, whatever is above.
    fn unbowed(&self, height: f32) -> V {
        self.b.p + Y * (height - 0.07 * self.lean.abs()) + self.right() * (self.lean * 0.5)
    }
    /// Collision size. Crouching and sliding make the player shorter.
    pub fn stance(&self) -> V {
        if self.crouch || self.slide > 0. {
            LOW
        } else {
            HUMAN
        }
    }
    /// Every solid including crates. Crates come last (see `cargo_step`).
    pub fn scene(&self) -> Vec<Block> {
        let mut a = Vec::with_capacity(self.w.len() + self.boxes.len());
        a.extend_from_slice(&self.w);
        a.extend(self.boxes.iter().map(|b| bounds(b.p, BOX)));
        a
    }
    /// Show a line of text at the bottom of the screen.
    pub fn say(&mut self, m: &str) {
        self.msg = m.into();
        self.timer = 3.5
    }

    // --- time --------------------------------------------------------------

    /// Run as many fixed steps as fit into the elapsed real time. The rest is
    /// carried over, so results do not depend on the frame rate.
    /// `before` sees the game before every step (between.rs).
    pub fn advance(&mut self, remainder: &mut f64, elapsed: f64, keys: &[u8], mut before: impl FnMut(&Self)) {
        // A test function changes the speed of time. Slower means smaller steps, which
        // stays smooth, and faster means more of them. Normally the rate is 1.
        let rate = self.cheats.rate();
        *remainder += elapsed.min(0.1) * rate.max(1.);
        while *remainder >= STEP {
            before(self);
            self.tick((STEP * rate.min(1.)) as f32, keys);
            *remainder -= STEP;
        }
    }
    /// True while a screen covers the game and time stands still.
    pub fn frozen(&self) -> bool {
        self.menu || self.shop || self.away() || self.hp <= 0. || self.reading.is_some()
    }
    /// Advance the whole game by `dt` seconds. `keys` holds one byte per
    /// keyboard key (SDL scancode), non-zero while it is held.
    pub fn tick(&mut self, dt: f32, keys: &[u8]) {
        // After USE on the pad only the way out goes on (departure.rs). Nobody can spoil it any more.
        if self.frozen() || self.depart(dt) {
            return;
        }
        self.beat = self.beat.wrapping_add(1);
        // Whoever plays the piano has no hands left for anything else (piano.rs).
        self.recital(dt);
        self.spying(dt);
        // Nor does whoever stands at the arcade machine (cabinet.rs).
        self.at_the_machine(dt, keys);
        let still = [0; 512];
        let keys = if self.at_play() { &still } else { keys };
        for t in [
            &mut self.flash,
            &mut self.slash,
            &mut self.hit,
            &mut self.cool,
            &mut self.timer,
            &mut self.cloak,
            &mut self.slow,
            &mut self.chain,
            &mut self.menace,
            &mut self.parry,
            &mut self.warp.1,
        ] {
            *t = (*t - dt).max(0.)
        }
        self.veil.follow(self.cloak, self.poise.swing <= self.poise.shot, dt);
        self.cipher.follow(self.aim, self.yaw, self.pitch, self.b.p, dt);
        if self.poise.cuts.asked && self.blade_waits() <= 0. && !self.trigger.pulled() {
            self.poise.cuts.asked = false;
            self.attack(true);
        }
        self.tally.time += dt;
        self.take_note();
        if self.rift.step(dt) {
            self.sounds.push(Cue::Rift);
        }
        // Suspended Execution slows everything, the player included, while
        // Glitch is being aimed in midair.
        let hang = self.aim && !self.b.ground && !self.holding() && self.has(Upgrade::Suspend) && self.energy > 1.;
        if hang {
            self.energy -= dt * 14.;
        }
        let dt = if hang { dt * 0.25 } else { dt };
        // When the player lands on somebody, the world stands still for a moment (finisher.rs).
        let dt = dt * self.stretch(dt);
        self.close_fist(dt);
        let delta = dt * self.world_rate();
        self.clock += delta;
        self.doze(delta);
        self.tips(dt);
        self.energy = (self.energy + dt * 9.).min(100.);

        let mut w = self.scene();
        let crashes = cargo_step(&mut self.boxes, &mut w, delta);
        for (at, radius) in crashes {
            self.sounds.push(Cue::Crash(at, (radius / 15.).min(1.)));
            self.noise.push((at, radius));
            if radius > 6. {
                self.startle(at, 0.7);
            }
        }
        self.cheating(dt);
        let flying = self.cheats.fly.then_some(self.b.p);
        self.machines(delta);
        // Doors and lifts moved, so rebuild the list the bodies collide with.
        let w = self.scene();
        if let Some(p) = flying {
            // Lifts and hanging loads push nobody who flies through walls.
            self.b.p = p;
            self.soar(dt, keys, &w);
        } else {
            self.walk(dt, keys, &w);
        }
        // The body from outside follows the slide here and not in `walk`: whoever flies, or gets
        // past walking any other way, still has to come up out of a slide (glide.rs).
        self.glide.follow(self.slide > 0., self.slide_comes(keys, &w), self.crouch, dt);
        // The same for the legs that find their run again, and for the mist left behind.
        self.regain = (self.regain - dt).max(0.);
        self.wake_drifts(dt);
        self.swing(dt);
        self.look_closer(dt, keys);
        self.arcing(dt, keys, &w);
        self.lure_pulses(delta);
        self.hold(dt);
        self.winding(dt, keys);
        self.hauling(dt);
        self.watch(delta, &w);
        self.overwatch(delta, &w);
        self.glimmer(dt, &w);
        self.vermin(delta);
        self.scent();
        self.release();
        self.minds(delta, &w);
        self.panic_button(delta);
        self.finishing(dt);
        self.slaying(dt);
        self.torches(delta);
        self.projectiles(delta, &w);
        self.clatter(delta, &w);
        self.droop(delta, &w);
        self.hazards(delta);
        self.blaze(delta);
        self.sprinkle(delta);
        self.vent(delta);
        self.tend(delta);
        self.honk(delta);
        self.dispense(delta);
        self.hear_radios(delta);
        self.receive(delta);
        self.leftovers(delta);
        self.picked = (self.picked - dt).max(0.);
        self.chatter(dt, delta);

        for (p, v, t, _) in &mut self.fx {
            *p = *p + *v * dt;
            *t -= dt
        }
        self.fx.retain(|f| f.2 > 0.);
        self.seep(delta);
        self.splinter(delta);
        self.spread(dt);
        for s in &mut self.speech {
            s.2 -= dt;
        }
        self.speech.retain(|s| s.2 > 0.);
        if self.hp <= 0. {
            self.remote = None;
            self.drop_line();
            self.fold_now();
        }
    }

    // --- movement ----------------------------------------------------------

    fn walk(&mut self, dt: f32, keys: &[u8], w: &[Block]) {
        // Watching through a camera leaves the body standing still.
        let away = self.remote.is_some() || self.grab.is_some() || self.pounce.is_some()
            || (keys[26] | keys[22] | keys[4] | keys[7] == 0 && self.staged()) || self.hurry()
            || (keys[26] | keys[22] | keys[4] | keys[7] == 0 && self.slays()) || self.intent();
        let key = |k: usize| !away && keys[k] != 0;
        let (forward, back, left, right) = (key(26), key(22), key(4), key(7));
        // Behind the lens in the mask one walks, and goes on walking until SPRINT is pressed anew.
        let sprint = key(225) && !self.oculus.walks();
        // A Space that closed a document or a camera feed is not a jump as well.
        self.stale &= keys[44] != 0;
        let jump = key(44) && !self.stale;
        let mut fresh = (jump && !self.jumping || self.jump_buffer > 0.) && !away;
        // Also while the hands are busy, or a key held since before would count as new.
        self.jumping = keys[44] != 0 && !self.stale;

        // Two ways to crouch: `sneak` stays until the key is pressed again, 224 and
        // 6 only count while they are held. Breaking into a run ends the first.
        // Only somebody who is down has to ask for room, all others are standing.
        let down = self.crouch || self.sneak || self.slide > 0.;
        let room = !down || !w.iter().any(|b| b.overlaps(bounds(self.b.p, HUMAN)));
        let run = sprint && (forward || back || left || right);
        if run && !self.ran && self.slide <= 0. && room {
            self.sneak = false;
        }
        // Without headroom the wish to run is kept until there is some.
        self.ran = run && (self.ran || !self.sneak);
        // Looking through a camera, the body stays the way it was.
        let watching = self.remote.is_some() && self.crouch;
        // An assassination is done standing, and afterwards the player crouches again.
        let low = (key(224) || key(6) || self.sneak || watching || self.staged() && self.floored()) && !self.slays();

        let f = self.dir().flat().unit();
        let side = V(-f.2, 0., f.0);
        // Stand up only where there is headroom.
        let was = self.crouch;
        // Nor does anybody run their forehead into a beam: the head goes down in front of it.
        // Whoever jumps wants to get on top of it instead.
        let along = f * (forward as i32 - back as i32) as f32 + side * (right as i32 - left as i32) as f32;
        let stoops = self.b.ground && !away && !jump && headroom::stoop(w, self.b.p, along.unit());
        self.crouch = low || (self.crouch || self.slide > 0.) && !room || stoops;
        // With a knee on a ledge (holds.rs) the eyes have to be quick, or they would run
        // ahead of the hands. Over somebody on the floor (plunge.rs) there is time.
        // Right before landing on somebody the body folds up at once.
        let (kneels, folds) = (self.kneeling(), self.folded());
        self.low += (((self.crouch || self.slide > 0.) as u8 as f32).max(kneels).max(self.kneel()).max(folds) - self.low)
            * (dt * if kneels.max(folds) > self.low { 28. } else { 14. }).min(1.);

        // A sprint jump keeps the speed of the sprint with the knees drawn up, for as long as
        // SPRINT is held: it is on its way into a slide (skid.rs), not into a crouch.
        let tucked = self.dashed && !self.b.ground && sprint;
        let mut pace: f32 = if self.crouch && !tucked {
            2.3
        } else if self.block {
            3.
        } else if sprint {
            8.
        } else {
            5.
        };
        if self.oculus.steady() {
            pace = pace.min(optic::STROLL);
        }
        if self.has(Upgrade::Fleet) {
            pace *= 1.12;
        }
        if self.carry.is_some() && !self.has(Upgrade::Strength) {
            pace = pace.min(3.2);
        }
        let wet = self.pool_at(self.b.p).is_some();
        if wet {
            pace *= 0.75;
        }
        if self.foam.iter().any(|(p, _)| (*p - self.b.p).flat().len() < rounds::PATCH && (p.1 - self.b.p.1).abs() < 0.4) {
            pace *= 0.4;
        }
        // The falling cut ends on one knee, not in a run.
        pace *= 1. - 0.7 * self.kneel();
        let wish = (f * ((forward as i32 - back as i32) as f32)
            + side * ((right as i32 - left as i32) as f32))
            .unit()
            * pace;

        // Crouching at a sprint becomes a slide: keep the speed, lose control.
        // The speed that counts is the one the legs would have by now without their soft start
        // after a slide (`owed`, skid.rs): so slides chain as early as they always did, and
        // the next one begins as fast.
        let speed = self.b.v.flat().len();
        let fast = self.slide_speed();
        // Coming down from a sprint jump with CROUCH, SPRINT and forward all held is a slide as
        // well, a little less of one. The landing decides, so a CROUCH pressed in the very step
        // of it is the same slide and no full one.
        let lands = self.b.ground && self.lands_sliding(low && sprint && forward);
        // CROUCH pressed anew in a slide ends it: the player wants to be crouched now, not at
        // the end of the ride. (The key that stays, SNEAK, does the same where it is read.)
        // The key itself counts, not the crouch: a slide begun with the key that stays is
        // crouched already.
        let pressed = key(224) || key(6);
        let settles = pressed && !self.knelt && self.slide > 0.;
        self.knelt = pressed;
        self.dug = (self.dug - dt).max(0.);
        if settles {
            self.dig_in();
        }
        if (low && !was || lands) && !settles && self.b.ground && fast.len() > skid::FAST && self.slide <= 0. {
            let part = if lands { skid::LANDING } else { 1. };
            (self.regain, self.owed) = (0., V(0., 0., 0.));
            self.slide = skid::LASTS * part;
            // A slide right after one that was ended by the key has no push of its own.
            let push = if self.dug > 0. { 0. } else { skid::PUSH };
            let begun = fast + fast.unit() * push;
            self.b.v = Y * self.b.v.1 + begun * part;
            self.skid_begins();
            self.noise.push((self.b.p, 5.));
        }
        // Back on the ground the jump is over, whatever became of it.
        self.dashed &= !self.b.ground;
        if self.slide > 0. {
            self.slide -= dt;
            self.b.v = self.b.v - self.b.v.flat() * (dt * 0.9);
            if speed < skid::SLOWEST || !self.b.ground && self.slide < 0.4 {
                self.slide = 0.;
            }
            // Spray, dust and the boot that ends it: nothing of that is a rule (skid.rs).
            self.skid(dt);
            if self.slide <= 0. {
                self.skid_ends();
            }
            // Out of the slide: on the run again with SPRINT held, else crouched.
            if self.slide <= 0. && run {
                self.sneak = false;
            }
            // The soft start belongs to a slide that ran out at speed. One that a wall
            // stopped leaves somebody standing, who starts to run as from any standstill.
            if skid::SOFT_START && self.slide <= 0. && self.b.ground && speed >= skid::SLOWEST {
                self.regain = skid::REGAIN;
            }
        } else {
            // Approach the wanted velocity quickly on the ground, gently in air.
            // A leap at somebody steers itself (pounce.rs).
            let k = (dt * if self.pounce.is_some() { 0. } else if let Some(k) = self.grapple.drift() { k } else if self.b.ground { 24. } else if self.climber.pause > 0. { 1.5 } else { 7. }).min(1.);
            let push = (wish - self.b.v.flat()) * k;
            let soft = self.found_legs(push, wish, dt);
            self.owed = self.owes(push, soft, k);
            self.b.v = self.b.v + soft;
        }

        // Forgive a jump pressed slightly before landing (buffer) or slightly
        // after running off an edge (grace).
        self.jump_grace = if self.b.ground {
            0.08
        } else {
            (self.jump_grace - dt).max(0.)
        };
        if self.b.ground {
            (self.leapt, self.stepped) = (false, false);
        }
        if (jump || self.jump_buffer > 0.) && self.jump_grace > 0. && !away {
            // A jump stands up as well.
            if self.sneak && room {
                (self.sneak, self.crouch) = (false, false);
            }
            self.leapt = jump;
            // A sprint jump: fast enough for a slide, with SPRINT and forward held. Out of a
            // slide it is one too, and from a crouched walk never.
            self.dashed = sprint && forward && speed > skid::FAST && self.carry.is_none();
            // One press, one jump. Just past an edge it would count for both.
            fresh = false;
            self.jump_grace = 0.;
            self.jump_buffer = 0.;
            // Only the picture: the head gathers and lurches (headwork.rs `nod_leap`).
            self.poise.leaps(speed);
            self.slide = 0.;
            self.b.v.1 = 7.7;
        } else {
            self.jump_buffer = (self.jump_buffer - dt).max(0.);
        }

        // Lean, stopping short of walls.
        let mut lean = (key(27) as i32 - key(29) as i32) as f32;
        if lean != 0. {
            let from = self.b.p + Y * (1.5 - 0.55 * self.low);
            lean *= headroom::beside(w, from, self.right() * lean);
        }
        self.lean += (lean - self.lean) * (dt * 11.).min(1.);

        // Climbing a pipe or a ladder replaces everything below (pipes.rs).
        let start = self.b;
        let hung = self.holding();
        let scaling = self.scale(dt, forward as i32 - back as i32, jump, (low, low && !was), w);

        // Climbing: hold forward and jump against a ledge.
        if self.mantle.is_none()
            && !scaling
            && forward
            && jump
            && !self.crouch
            && !self.b.ground
            && self.carry.is_none()
            && self.b.v.1 >= -9.
        {
            // A jump that will clear the edge by itself is left alone.
            self.mantle = mantle_goal(self.b.p, f, w).filter(|(goal, _)| self.needs_hands(goal.1 - self.b.p.1));
            if let Some((goal, _)) = self.mantle {
                self.sounds.push(Cue::Mantle);
                self.grab_ledge(goal, f, w);
            } else {
                self.reach_ahead(f, w);
            }
        }
        match self.mantle {
            // Pulling up into a low space folds the body on the way.
            Some((_, true)) => self.crouch = true,
            // Pressing crouch lets go.
            _ if low => self.mantle = None,
            // Over a rail with a duct right above it: knees up and head down. The
            // body straightens by itself as soon as there is room again.
            Some((goal, false)) => {
                let over = V(self.b.p.0, goal.1, self.b.p.2);
                self.crouch |= [over, goal].iter().any(|p| w.iter().any(|b| b.overlaps(bounds(*p, HUMAN))));
            }
            _ => {}
        }
        if self.b.v.flat().len() > 9. {
            self.mantle = None;
        }
        if hung || self.holding() {
            // Pushing off from a pipe or a rope is a jump of its own, and the hands
            // gave the second one back.
            (self.leapt, self.stepped, self.dashed) = (false, false, false);
        } else {
            self.air_step(f, wish, (jump, fresh && !self.b.ground), w);
        }
        self.grappling(dt, f, wish, (fresh, low && !was), w);
        // On a line it is no jump any more.
        self.dashed &= !self.grapple.pulls();
        self.lurk(dt, wish);
        self.dive(dt);
        self.ride(dt);
        self.stalk(dt);
        let before = if scaling { start } else { self.b };
        let size = self.stance();
        if scaling {
            // Already moved.
        } else if let Some((goal, _)) = self.mantle {
            let d = goal - self.b.p;
            // Use ordinary axis collision even during the climb. A moving crate
            // can interrupt the animation, and a lost support leads to a fall.
            self.b.v = self.pull_up(d, dt) + Y * (22. * dt);
            let impact = step(&mut self.b, size, w, dt);
            if impact.is_some() || (goal - self.b.p).len() < 0.002 {
                self.mantle = None;
                // Up there it goes straight on for those who keep running.
                self.b.v = if forward && impact.is_none() { f * 2.6 } else { O };
                self.jump_buffer = 0.;
                if impact.is_none() {
                    self.arrive();
                }
            }
        } else {
            let local = near(w, self.b.p, size, 0.8);
            stride(&mut self.b, size, &local, dt);
            if self.slide <= 0. {
                shoulder(&mut self.b, size, wish, &local, dt);
            }
            self.hold_feet(before, keys, w, dt);
        }
        let eye = self.unbowed(1.62 - 0.62 * self.low + self.motion.trail);
        self.duck = headroom::duck(&near(w, self.b.p, HUMAN, 0.9), self.b.p, eye);
        let moved = self.b.p - before.p;
        self.gait.advance(moved, f, self.b.ground, self.crouch, dt);
        self.perform(moved, dt);
        self.cut_lands();
        self.mind_the_hands(dt);
        self.landing(before);
        self.touchdown(dt);
        self.weigh(before);
        self.footsteps(moved, sprint, wet);
        // Anything below the undercity is the open drop between towers.
        if self.b.p.1 < -14. {
            if self.cheats.god {
                self.catch_fall();
            } else {
                self.hp = 0.
            }
        }
        // Light changes slowly. Ten updates a second are plenty.
        if self.beat.is_multiple_of(12) {
            self.light = self.light_at(self.b.p + Y, w);
            self.mingled = self.among_people();
        }
    }

    /// AIR STEP, an upgrade: one more jump in midair. Holding the jump key through
    /// a jump does it at the top, pressing it again does it at once. `wish` is
    /// where the player wants to go, `f` where they look. The two switches: the
    /// key is held, and it has just been pressed in midair.
    fn air_step(&mut self, f: V, wish: V, (held, fresh): (bool, bool), w: &[Block]) {
        // How fast it goes up from a standstill. With the height of the first
        // jump this makes about 1.7 times as high.
        const LIFT: f32 = 6.45;
        self.leapt &= held;
        if self.mantle.is_some() || self.grapple.pulls() {
            (self.leapt, self.stepped) = (false, false);
            return;
        }
        let laden = self.carry.is_some() && !self.has(Upgrade::Strength);
        let ready = self.has(Upgrade::AirStep) && !self.stepped && !self.b.ground && self.jump_grace <= 0.;
        if !ready || laden || self.remote.is_some() || self.grab.is_some() || self.pounce.is_some() {
            return;
        }
        let up = self.b.v.1;
        let alone = self.leapt && !self.aim && (-6.0..=0.5).contains(&up);
        if !fresh && !alone {
            return;
        }
        let local = near(w, self.b.p, HUMAN, 5.);
        let climbing = held && wish.dot(f) > 0.;
        if fresh {
            // Right above the ground this is the next ordinary jump, a bit early.
            let soon = bounds(self.b.p + Y * (up * 0.07), self.stance());
            if up < 0. && local.iter().any(|b| b.overlaps(soon)) {
                return;
            }
            // Already at a ledge: the hands are on their way.
            if climbing && mantle_goal(self.b.p, f, &local).is_some() {
                return;
            }
        } else if climbing && self.ledge_ahead(f, &local) {
            return;
        }
        // The same height whenever it happens on the way up. In a long fall it
        // only brakes: nobody steps out of a drop of thirty metres.
        self.b.v.1 = if up > 0. { (up * up + LIFT * LIFT).sqrt() } else { (up + LIFT + 9.).min(LIFT) };
        let flat = self.b.v.flat() + wish.unit() * 1.6;
        self.b.v = Y * self.b.v.1 + flat.unit() * flat.len().min(9.);
        (self.leapt, self.stepped, self.jump_buffer) = (false, true, 0.);
        if self.sneak && !local.iter().any(|b| b.overlaps(bounds(self.b.p, HUMAN))) {
            self.sneak = false;
        }
        self.poise.tuck = 0.;
        self.sounds.push(Cue::Boost);
        self.noise.push((self.b.p, if self.has(Upgrade::SoftStep) { 2. } else { 4. }));
        // A ring of light under the boots that is blown outwards and down.
        for i in 0..22 {
            let a = i as f32 * std::f32::consts::TAU / 22.;
            let out = V(a.sin(), 0., a.cos());
            let r = |k: u32| chance(self.beat.wrapping_mul(31).wrapping_add(i * 7 + k));
            let drift = self.b.v.flat() * 0.35;
            self.fx.push((self.b.p + out * 0.2 + Y * 0.04, out * (2.6 + r(1)) - Y * (0.7 + r(2)) + drift, 0.24 + 0.12 * r(3), 0x67fff1));
        }
    }
    /// Whether flying on like this ends at a ledge that the hands can reach.
    fn ledge_ahead(&self, f: V, local: &[Block]) -> bool {
        let mut b = self.b;
        for _ in 0..16 {
            if mantle_goal(b.p, f, local).is_some_and(|(goal, _)| goal.1 > self.b.p.1 - 0.35) {
                return true;
            }
            // Keep pushing forwards after touching a wall.
            b.v = b.v + f * 0.6;
            step(&mut b, HUMAN, local, 1. / 30.);
            if b.ground {
                return false;
            }
        }
        false
    }

    /// Sound and injury from touching down.
    fn landing(&mut self, before: Body) {
        let speed = -before.v.1;
        if !self.b.ground || before.ground || speed < 4. {
            return;
        }
        let floor = self.floor_at(self.b.p);
        let mut loud = ((speed - 4.) / 16.).clamp(0.1, 1.);
        if self.has(Upgrade::SoftStep) {
            loud *= 0.5;
        }
        self.sounds.push(Cue::Land(floor, loud));
        let far = self.crunch(loud * 14., true);
        self.noise.push((self.b.p, far));
        self.startle(self.b.p, 0.25);
        // Falls up to about nine metres are safe. Water breaks any fall.
        // What a leap has added to the fall (plunge.rs) does no harm.
        let safe = if self.has(Upgrade::Cushion) { 27. } else { 20. } + self.plunge.haste;
        if speed > safe && floor != Floor::Water {
            self.wounded((speed - safe) * 6., None);
        }
    }
    /// Footstep sounds, and the noise guards can hear.
    fn footsteps(&mut self, moved: V, sprint: bool, wet: bool) {
        if !self.b.ground || self.slide > 0. {
            return;
        }
        self.tread += moved.flat().len();
        if self.tread < if sprint { 2.3 } else { 1.6 } {
            return;
        }
        self.tread = 0.;
        let floor = self.floor_at(self.b.p);
        let mut radius: f32 = if self.crouch {
            1.2
        } else if sprint {
            10.
        } else {
            4.5
        };
        radius *= match floor {
            Floor::Carpet => 0.5,
            Floor::Metal | Floor::Duct => 1.3,
            Floor::Water => 1.5,
            _ => 1.,
        };
        if self.has(Upgrade::SoftStep) {
            radius *= 0.45;
        }
        self.sounds.push(Cue::Step(floor, (radius / 11.).clamp(0.08, 1.)));
        if wet {
            self.sounds.push(Cue::Splash(self.b.p));
        }
        self.kick_up(sprint);
        let radius = self.crunch(radius, sprint);
        self.noise.push((self.b.p, radius));
    }

    // --- keys --------------------------------------------------------------

    /// React to a key press (SDL scancode).
    pub fn key(&mut self, k: i32) {
        // 21 (R) restarts, but only from the pause menu or after the mission ended.
        if k == 21 && (self.menu || self.won || self.hp <= 0.) {
            let cheats = self.cheats.after_restart();
            *self = Self::new();
            self.cheats = cheats;
            self.menu = false;
            return;
        }
        if self.won || self.hp <= 0. {
            return;
        }
        // Any of the usual keys closes a document.
        if self.reading.is_some() {
            if matches!(k, 8 | 40 | 41 | 44) {
                self.reading = None;
                self.stale = k == 44;
            }
            return;
        }
        if self.spyglass.on() && !self.menu {
            return self.spy_key();
        }
        if self.piano.seated && !self.menu {
            return self.piano_key(k);
        }
        if self.cabinet.held && !self.menu {
            return self.cabinet_key(k);
        }
        if k == 41 || self.menu && k == 40 {
            self.menu = !self.menu;
            self.fold_now();
            self.shop = false;
            self.aim = false;
            return;
        }
        if self.menu {
            return;
        }
        if k == 43 {
            self.shop = !self.shop;
            self.fold_now();
            self.aim = false;
            return;
        }
        if self.shop {
            self.browse(k);
            return;
        }
        // Leave a camera feed with USE or JUMP. GHOSTWIRE hops onwards.
        if self.remote.is_some() {
            match k {
                8 | 44 => {
                    self.remote = None;
                    self.stale = k == 44;
                }
                32 => self.hop(),
                _ => {}
            }
            return;
        }
        match k {
            20 => self.cycle(1),
            30..=34 => self.power((k - 30) as usize),
            44 => self.jump_buffer = 0.1,
            // In a slide the key asks for the crouch at once instead of taking it back.
            keys::SNEAK if self.slide > 0. => {
                self.sneak = true;
                self.dig_in();
            }
            keys::SNEAK => self.sneak = !self.sneak,
            25 => self.third = !self.third,
            5 => self.swap_shoulder(),
            8 => {
                self.poise.cuts.asked = false;
                self.interact()
            }
            9 => {
                // A moment too early: the next cut begins as soon as the rules allow it.
                let wait = self.blade_waits();
                self.poise.cuts.asked = wait > 0. && wait <= cuts::EAGER || self.after_the_shot();
                self.attack(true)
            }
            10 => {
                self.poise.cuts.asked = false;
                self.choke()
            }
            13 => self.journal = !self.journal,
            _ => {}
        }
    }
    /// Select another launcher round.
    pub fn cycle(&mut self, by: i32) {
        if self.at_piano() {
            return self.octave(-by);
        }
        if self.at_cabinet() {
            return;
        }
        self.hurry_shot();
        let n = AMMO.len() as i32;
        self.round = (self.round as i32 + by).rem_euclid(n) as usize;
        self.picked = 1.8;
        self.poise.drum = (self.poise.drum + by as f32).clamp(-3., 3.);
        self.poise.dial = (self.poise.dial + by as f32).clamp(-3., 3.);
        self.sounds.push(Cue::Flick);
    }
}

#[cfg(test)]
mod landing {
    use super::*;

    /// What guards could hear of a sprint jump, step by step from the moment the boots come
    /// down: each noise with its reach in metres. `air` is held in the air, `after` from
    /// the landing on. Only `walk` runs here, because a whole step hands the noises to the
    /// guards and forgets them.
    fn noises(air: &[usize], after: &[usize]) -> Vec<Vec<f32>> {
        let mut g = Game::new();
        (g.menu, g.hushed, g.yaw, g.pitch) = (false, true, 0., 0.);
        let w = g.scene();
        let walk = |g: &mut Game, keys: &[usize]| {
            let mut all = [0; 512];
            keys.iter().for_each(|&k| all[k] = 1);
            g.walk(1. / 120., &all, &w);
            std::mem::take(&mut g.noise).iter().map(|n| n.1).collect::<Vec<f32>>()
        };
        for _ in 0..120 {
            walk(&mut g, &[26, 225]);
        }
        for _ in 0..12 {
            walk(&mut g, &[26, 225, 44]);
        }
        assert!(!g.b.ground && g.dashed);
        let mut heard = vec![];
        for _ in 0..200 {
            let down = g.b.ground || !heard.is_empty();
            let noise = walk(&mut g, if down { after } else { air });
            if g.b.ground || down {
                heard.push(noise);
            }
        }
        heard.truncate(3);
        heard
    }

    #[test]
    fn guards_hear_a_landing_slide_as_the_landing_it_is_and_the_slide_it_is_and_nothing_else() {
        let plain = noises(&[26, 225], &[26, 225]);
        let slide = noises(&[26, 225, 224], &[26, 225, 224]);
        // The landing: one noise, as far as that of any sprint jump.
        assert!(plain[0].len() == 1 && plain[0][0] > 2. && plain[0][0] < 5., "{plain:?}");
        assert_eq!(slide[0], plain[0]);
        // One step later the slide: five metres, as from the ground.
        assert_eq!(slide[1], vec![5.], "{slide:?}");
        assert!(slide[2].is_empty() && plain[1].is_empty(), "{slide:?} {plain:?}");
    }
}

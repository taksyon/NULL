//! Characters: what they notice, what they conclude and what they do about it.
//!
//! Every tick each conscious character goes through the same three stages.
//!
//! 1. `perceive` gathers evidence: is the player in view, was there a noise, is
//!    there a body on the floor? Seeing the player fills the `alert` meter. How
//!    fast depends on distance, light, posture, movement and viewing angle.
//! 2. `decide` turns evidence into a state of mind (`Mind`), e.g. a noise leads
//!    to `Suspicious`, then to `Investigate`, then back to `Routine`. After an alarm
//!    it leads to `Search` instead: from then on nobody believes in rats.
//! 3. `behave` acts on it: walk a patrol, search a room, shoot, run away.
//!
//! Characters only know what they perceived or were told. `known` is the last
//! position they believe the player had, and it goes stale like real knowledge.
use super::*;

/// Losing the player. Guards fight on for the first of these times, in seconds, and until they
/// have reached the last place where they saw them, but no longer than the second.
const CHASE: (f32, f32) = (2.5, 9.);
/// Then they look into so many places, one more for every degree of `Game::heat`, look around for
/// LOOK seconds at each, and go back to work: about half a minute after the last glimpse.
const SPOTS: usize = 5;
const LOOK: f32 = 1.6;
/// The end of a search in any case, in seconds. Six places take less, so this only counts for
/// long ways. For a longer hunt raise it together with SPOTS.
const GIVE_UP: f32 = 45.;
/// How much faster than on patrol they walk from place to place.
const HURRY: f32 = 1.8;
/// So many ways are worked out in one step of the simulation, for everybody together. An alarm
/// sends thirty people off at once, and all their ways in the same step were a hitch that one
/// could feel. Now the last of them starts a quarter of a second after the first.
const WAYS: i32 = 1;
/// How long somebody unarmed may stand there before they have to know where to run, in seconds.
const DAZE: f32 = 0.9;
/// The same for the director, who has only one place to go.
pub(crate) const START: f32 = 0.55;

/// Fixed properties of a role.
pub struct Stats {
    pub hp: i32,
    /// Speeds in metres per second.
    pub walk: f32,
    pub run: f32,
    /// How far this character sees indoors, in metres.
    pub sight: f32,
    /// Shooting distance. 0 for the unarmed.
    pub range: f32,
    /// Seconds of visible aiming before a shot, and pause after it.
    pub windup: f32,
    pub pause: f32,
    pub damage: f32,
}
/// The pace to strive for when somebody who moves at `v` wants to walk at `speed`. Nobody walks
/// at full pace from the first moment on: it takes half a second, and the first step with it.
/// Whoever runs does not care.
pub fn setting_off(speed: f32, v: V) -> f32 {
    if speed > 3. { speed } else { speed.min(v.flat().len() + 0.33) }
}

impl Role {
    pub fn stats(self) -> Stats {
        let s = |hp, walk, run, sight, range, windup, pause, damage| Stats {
            hp,
            walk,
            run,
            sight,
            range,
            windup,
            pause,
            damage,
        };
        match self {
            Role::Voss => s(3, 1.25, 4.6, 14., 0., 0., 0., 0.),
            Role::Guard => s(1, 1.35, 4.4, 17., 18., 0.55, 1.1, 11.),
            // Slow, armoured from the front, dangerous up close.
            Role::Enforcer => s(4, 1.15, 5.2, 14., 9., 0.8, 2.6, 14.),
            Role::Marksman => s(1, 1.2, 3.8, 34., 45., 1.35, 2.2, 38.),
            Role::Technician => s(1, 1.3, 4.6, 12., 0., 0., 0., 0.),
            // Ignores Blackout nearby and shrugs off jamming.
            Role::Warden => s(4, 1.3, 5., 20., 20., 0.45, 0.8, 13.),
            // Nose first: poor eyes, long claws, fast. See hunter.rs.
            Role::Hunter => s(3, 1.7, 6.4, 10., 0., 0., 0., 0.),
            // Never shoots. He comes to you. See protector.rs.
            Role::Protector => s(3, 1.3, 5.4, 21., 0., 0., 0., 0.),
            Role::Drone => s(1, 1.9, 4.2, 15., 12., 0.7, 1.5, 7.),
            Role::Turret => s(2, 0., 0., 18., 22., 0.9, 0.28, 6.),
            _ => s(1, 1.2, 4.4, 12., 0., 0., 0., 0.),
        }
    }
}

impl Game {
    /// Update every character. `scene` holds all solids including crates.
    pub fn minds(&mut self, dt: f32, scene: &[Block]) {
        let mut noise = std::mem::take(&mut self.noise);
        if self.cheats.unseen {
            // Test function: what comes from the player themselves makes no sound. Lures
            // and thrown bottles still do.
            let p = self.b.p;
            noise.retain(|n| (n.0 - p).len() > 2.5);
        }
        // Thunder covers other sounds, except deep down in the station.
        let din = storm::din(self.clock);
        for (_, radius) in noise.iter_mut().filter(|n| n.0.1 > -3.) {
            *radius *= 1. - 0.65 * din;
        }
        // Next to a hissing valve or a loud radio nobody hears a footstep.
        for (at, radius) in noise.iter_mut().filter(|n| n.1 < 10.) {
            if self.hissing(*at) || self.drowned(*at) {
                *radius *= 0.35;
            }
        }
        self.ways = WAYS;
        self.muster(dt);
        for i in 0..self.guards.len() {
            let g = &mut self.guards[i];
            g.since += dt;
            for t in [
                &mut g.attention,
                &mut g.repath,
                &mut g.stun,
                &mut g.turned,
                &mut g.marked,
                &mut g.hush,
            ] {
                *t = (*t - dt).max(0.);
            }
            g.fire -= dt;
            if self.carry == Some(i) {
                g.motion.set(Act::Fall);
                continue;
            }
            // Without strength there is nothing to decide (heave.rs).
            if let Some(l) = self.limp(i) {
                if l.rise <= 0. {
                    let g = &mut self.guards[i];
                    g.motion.set(Act::Fall);
                    // Facing the way they do: hips and feet remember it (tread.rs), and would
                    // spin round in the first picture of the fall.
                    g.motion.advance(O, g.face, dt);
                }
                continue;
            }
            if self.guards[i].role == Role::Protector {
                self.coils(i, dt);
            }
            if self.guards[i].dormant && self.guards[i].up() {
                self.guards[i].motion.set(Act::Idle);
            } else if self.guards[i].up() {
                self.perceive(i, dt, scene, &noise);
                self.decide(i, dt);
                self.behave(i, dt, scene);
            } else {
                self.guards[i].motion.set(Act::Fall);
            }
            self.umbrella(i, dt);
            self.move_body(i, dt, scene);
        }
        self.staffing(dt);
    }

    // --- 1. perception ------------------------------------------------------

    /// How quickly this character recognises the player: the share of `Guard::alert`, from 0 to
    /// 1, that is filled per second. 0 means not visible at all.
    pub fn notice(&self, i: usize, scene: &[Block]) -> f32 {
        if self.cheats.unseen {
            return 0.;
        }
        let g = &self.guards[i];
        let head = g.head();
        // A hologram left by Glitch is as convincing as the real thing.
        let (eye, real) = match self.decoy {
            Some((p, _)) if visible(scene, head, p + Y * 1.4) => (p + Y * 1.4, false),
            // The head, not the far end of a spyglass (spyglass.rs).
            _ => (self.ear(), true),
        };
        // Customers come and go at all hours.
        if real && self.waved_through(i) {
            return 0.;
        }
        let diff = eye - head;
        let dist = diff.len();
        // Blackout fools eyes. Wardens have better ones, and the Retriever a nose.
        let near = match g.role {
            Role::Warden => 5.,
            Role::Hunter => 2.6,
            _ => 0.,
        };
        if real && self.cloak > 0. && dist >= near {
            return 0.;
        }
        // Heavy rain swallows shapes in the open.
        let open = self.zone_at(g.b.p).map_or(1., |z| z.open);
        let mut range = g.role.stats().sight * (1. - 0.36 * open);
        if real && self.crouch {
            range *= 0.7;
        }
        let hunting = matches!(g.mind, Mind::Combat | Mind::Search);
        if hunting {
            range *= 1.7;
        }
        if dist > range {
            return 0.;
        }
        // Field of view: clear ahead, vague at the edges, nothing behind.
        // Anyone feels a person standing right next to them.
        let front = g.face.dot(diff.flat().unit());
        if front < if hunting { 0. } else { 0.25 } && dist > 1.3 {
            return 0.;
        }
        // People watch what is in front of them, not the ceiling. The steeper
        // the player is above, the more it takes to be noticed there: nothing
        // short of an alarm makes anyone search the rafters, unless they saw
        // the player vanish. Machines have no such habits.
        let steep = diff.1 / dist.max(0.1);
        if real && !g.machine() {
            let limit = match g.mind {
                // Along the beam of the flashlight, while it goes over the rafters.
                _ if g.blinked || self.combing(i, diff) => 0.95,
                Mind::Combat | Mind::Search => 0.62,
                Mind::Suspicious | Mind::Investigate => 0.5,
                _ => 0.34,
            };
            if steep > limit {
                return 0.;
            }
        }
        // Either the head or the body has to be exposed.
        let chest = if real { self.b.p + Y * 0.5 } else { eye };
        // Washing on a line hides whoever is behind it.
        let open = |at: V| visible(scene, head, at) && !veiled(head, at) && !self.fogged(head, at);
        if !open(eye) && !open(chest) {
            return 0.;
        }
        if hunting {
            // Someone in a fight knows whom to look for. A search is different:
            // in the dark, outside the flashlight's beam, the player still has
            // a moment to slip away.
            if real && self.combing(i, diff) {
                return vigil::DAZZLED;
            }
            let hidden = real && g.mind == Mind::Search && (dist > 5. && self.light < 0.3 || self.mingled);
            return if hidden { 1.1 } else { 4. };
        }
        let near = 1. - dist / range;
        let mut rate = 0.22 + 3. * near * near.sqrt();
        if real {
            rate *= if g.role == Role::Hunter { 1. } else { 0.3 + 0.7 * self.light };
            rate *= if self.crouch { 0.55 } else { 1. };
            let speed = self.b.v.flat().len();
            rate *= if speed > 6. {
                1.4
            } else if speed < 0.5 {
                0.75
            } else {
                1.
            };
        }
        if front < 0.6 {
            rate *= 0.45;
        }
        if g.boss && g.mind == Mind::Routine && g.motion.act.absorbing() {
            // Over his papers, with a book, or far out in the city.
            rate *= 0.6;
        }
        // One more hood in the crowd.
        if real && self.mingled {
            rate *= 0.3;
        }
        if real && steep > 0.15 && !g.machine() {
            rate *= 0.4;
        }
        rate * (1. + 0.2 * self.heat as f32)
    }

    fn perceive(&mut self, i: usize, dt: f32, scene: &[Block], noise: &[(V, f32)]) {
        let g = &self.guards[i];
        if g.stun > 0. || g.turned > 0. || g.freed {
            let g = &mut self.guards[i];
            g.sees = false;
            g.lost += dt;
            return;
        }
        if self.cheats.unseen {
            // Test function: a blow, a shot or a trail tells nobody about the player either.
            if g.mind == Mind::Combat {
                self.think(i, Mind::Routine);
            }
            self.guards[i].alert = 0.;
        }
        let g = &self.guards[i];
        let dist = (self.b.p - g.b.p).len();
        // Ordinary people only panic about someone who is openly dangerous, or
        // who has no business in the closed floors.
        let bystander = !g.hostile() && !g.boss;
        // In Lethe House people come and go. And once its debts are gone, nobody
        // there has seen anything at all.
        let tenant = level::homes::inside(g.b.p) && !g.hostile();
        if tenant && self.forgiven {
            self.guards[i].sees = false;
            return;
        }
        let trespass = g.b.p.1 > 2. && !tenant && g.role != Role::Subject && dist < 6.;
        let rate = if bystander && self.menace <= 0. && !trespass {
            0.
        } else {
            self.notice(i, scene) * if bystander && self.menace <= 0. { 0.4 } else { 1. }
        };
        let target = match self.decoy {
            Some((p, _)) if rate > 0. => p,
            _ => self.b.p,
        };
        let g = &mut self.guards[i];
        g.sees = rate > 0.;
        if g.sees {
            g.known = target;
            g.focus = target + Y * 1.4;
            g.attention = 3.;
            g.lost = 0.;
            g.alert = (g.alert + rate * dt).min(1.);
        } else {
            g.lost += dt;
            if g.mind != Mind::Combat {
                g.alert = (g.alert - 0.4 * dt).max(0.);
            }
        }

        // Hearing. Walls muffle, and Blackout does not hide sounds.
        let head = g.head();
        if !g.sees && g.alert < 0.5 && !g.machine() {
            // A house with visitors is full of steps. Whoever lets the customer pass does not turn
            // round for the sound of his walking. Running, sneaking or anything louder is another matter.
            let guest = self.standing() == guest::Standing::Guest && self.waved_through(i);
            for &(at, radius) in noise {
                if guest && radius < 8. && (at - self.b.p).len() < 0.1 {
                    continue;
                }
                // Close by one hears it through any wall, far away not at all. Only in between it
                // matters whether something is in the way, and that is slow to find out.
                let far = (at - head).len();
                if far < radius * 0.35 || far < radius && visible(&self.w, head, at) {
                    let g = &mut self.guards[i];
                    g.focus = at;
                    g.attention = 2.4;
                    if g.mind == Mind::Routine || g.mind == Mind::Errand && radius > 10. {
                        self.think(i, Mind::Suspicious);
                    } else if g.mind == Mind::Search || g.mind == Mind::Investigate {
                        g.known = at;
                    }
                    // Shots and explosions make bystanders run.
                    if !self.guards[i].hostile() && radius >= 17. {
                        self.panic(i, at);
                    }
                }
            }
        }

        // Bodies. A few checks per second are enough.
        if !(self.beat + i as u32 * 7).is_multiple_of(30) || self.guards[i].role == Role::Subject {
            return;
        }
        self.wonder(i, scene);
        let (face, head) = (self.guards[i].face, self.guards[i].head());
        let body = (0..self.guards.len()).find(|&j| {
            let b = &self.guards[j];
            let to = b.b.p + Y * 0.3 - head;
            j != i
                && !b.up()
                && !b.found
                && !b.machine()
                && self.carry != Some(j)
                && to.len() < 13.
                && (face.dot(to.flat().unit()) > 0.3 || to.len() < 2.5)
                && visible(scene, head, b.b.p + Y * 0.3)
        });
        if let Some(j) = body {
            self.guards[j].found = true;
            self.tally.found += 1;
            let at = self.guards[j].b.p;
            if self.guards[i].hostile() {
                self.speak(i, Bark::BodyFound);
                // In the middle of a fight the others need him more than the one on the floor.
                if !self.on_duty(i) {
                    self.guards[i].known = at;
                    self.think(i, Mind::Search);
                }
                self.heat = (self.heat + 1).min(3);
            } else {
                self.panic(i, at);
            }
        }
    }

    // --- 2. decisions -------------------------------------------------------

    /// Change someone's mind. Resets the timers that belong to a state.
    pub fn think(&mut self, i: usize, mind: Mind) {
        let g = &mut self.guards[i];
        if g.mind == mind {
            return;
        }
        g.mind = mind;
        g.since = 0.;
        g.checked = 0;
        (g.aloft, g.cover) = (None, 0.);
        g.path.clear();
        g.repath = 0.;
        g.aim = 0.;
        if matches!(mind, Mind::Search | Mind::Investigate) {
            // What was left of the time at his post is no time spent looking.
            g.wait = 0.;
        }
        if mind != Mind::Errand {
            g.task = None;
        }
        if mind != Mind::Combat {
            g.duty = teamwork::Duty::default();
        }
        if mind == Mind::Routine {
            g.drill = false;
        }
    }

    fn decide(&mut self, i: usize, dt: f32) {
        let g = &self.guards[i];
        if g.stun > 0. || g.turned > 0. || g.freed || g.mind == Mind::Cower && self.retained(i) {
            return;
        }
        if g.alert >= 1. && g.mind != Mind::Combat && (g.drill || !matches!(g.mind, Mind::Flee | Mind::Cower)) {
            if g.hostile() {
                self.spot(i);
            } else {
                let at = g.known;
                self.panic(i, at);
            }
            return;
        }
        match self.guards[i].mind {
            Mind::Routine | Mind::Errand => {
                if self.guards[i].alert > 0.35 {
                    self.think(i, Mind::Suspicious);
                    self.speak(i, Bark::Curious);
                }
            }
            Mind::Suspicious => {
                let g = &self.guards[i];
                if g.since > 1.3 && g.hostile() && !g.machine() {
                    // Go and look, unless it is unreachable or far away. Something on a beam or
                    // under the ceiling is looked at from below.
                    let at = self.underneath(g.focus);
                    let g = &self.guards[i];
                    let near = (at - g.b.p).len() < 28.;
                    if near && level().nav.connected(g.b.p, at) {
                        self.think(i, Mind::Investigate);
                        self.guards[i].known = at;
                        self.speak(i, Bark::Investigate);
                        return;
                    }
                }
                let g = &self.guards[i];
                if g.attention <= 0. && g.alert < 0.2 {
                    self.think(i, Mind::Routine);
                }
            }
            Mind::Combat => {
                // Report the fight once, unless the guard is silenced first.
                let g = &mut self.guards[i];
                if g.report > 0. {
                    g.report -= dt;
                    if g.report <= 0. {
                        let (at, from) = (g.known, g.b.p);
                        self.speak(i, Bark::Report);
                        self.raise(at, from);
                    }
                }
                let g = &self.guards[i];
                if g.lost > CHASE.0 && (g.path.is_empty() && !self.on_duty(i) || g.lost > CHASE.1) {
                    self.speak(i, Bark::Lost);
                    self.think(i, Mind::Search);
                    self.guards[i].alert = 0.6;
                }
            }
            Mind::Flee => {
                if self.guards[i].path.is_empty() && self.guards[i].since > DAZE {
                    self.think(i, Mind::Cower);
                }
            }
            Mind::Cower => {
                // Calm down once things have been quiet for a while.
                let g = &self.guards[i];
                if g.drill && self.bell <= 0. && g.since > 5. + (i % 7) as f32 {
                    // False alarm. Back to work, one after the other.
                    return self.think(i, Mind::Routine);
                }
                if g.since > 28. && self.alarm <= 0. && g.lost > 15. {
                    self.guards[i].alert = 0.;
                    self.think(i, Mind::Routine);
                }
            }
            Mind::Investigate | Mind::Search => {}
        }
    }

    /// The player has been recognised.
    fn spot(&mut self, i: usize) {
        self.think(i, Mind::Combat);
        self.revoke();
        self.guards[i].report = 2.4;
        self.tally.spotted += 1;
        self.speak(i, Bark::Spotted);
        // A shout brings anyone close by.
        let (at, from) = (self.guards[i].known, self.guards[i].b.p);
        for j in 0..self.guards.len() {
            let g = &self.guards[j];
            let near = (g.b.p - from).len() < 16. && (g.b.p.1 - from.1).abs() < 3.;
            if j != i && near && g.up() && g.hostile() && g.turned <= 0. {
                if matches!(g.mind, Mind::Routine | Mind::Suspicious | Mind::Errand) {
                    self.think(j, Mind::Investigate);
                }
                let g = &mut self.guards[j];
                g.known = at;
                g.alert = g.alert.max(0.6);
            }
        }
    }

    /// Sound the alarm: the player was seen at `at`, reported from `from`.
    pub fn raise(&mut self, at: V, from: V) {
        self.revoke();
        if self.alarm <= 0. {
            self.heat = (self.heat + 1).min(3);
            self.tally.alarms += 1;
            self.sounds.push(Cue::Alarm(from));
        }
        self.alarm = 22.;
        // Dispatch the nearest guards who can actually walk there.
        let mut squad: Vec<usize> = (0..self.guards.len())
            .filter(|&j| {
                let g = &self.guards[j];
                g.up()
                    && g.hostile()
                    && g.turned <= 0.
                    && g.role != Role::Turret
                    && g.role != Role::Technician
                    && matches!(g.mind, Mind::Routine | Mind::Suspicious | Mind::Errand)
                    // An alarm elsewhere is somebody else's job for the Protector.
                    && (g.b.p - at).len() < if g.role == Role::Protector { 12. } else { 45. }
                    && (g.role == Role::Drone || level().nav.connected(g.b.p, at))
            })
            .collect();
        squad.sort_by(|a, b| {
            let far = |j: usize| (self.guards[j].b.p - at).len();
            far(*a).total_cmp(&far(*b))
        });
        for j in squad.into_iter().take(3 + self.heat as usize) {
            self.think(j, Mind::Investigate);
            self.guards[j].known = at;
        }
        // Voss does not wait to find out.
        if self.guards[0].up() && (self.guards[0].b.p - at).len() < 40. {
            self.panic(0, at);
        }
    }

    /// An unarmed character runs from `danger` and tells the nearest guard.
    pub fn panic(&mut self, i: usize, danger: V) {
        let g = &self.guards[i];
        // Somebody who only left because of the bell can still be frightened.
        if !g.up() || matches!(g.mind, Mind::Flee | Mind::Cower) && !g.drill || g.freed {
            return;
        }
        let here = g.b.p;
        let boss = g.boss;
        if std::mem::take(&mut self.guards[i].drill) {
            self.think(i, Mind::Routine);
        }
        self.think(i, Mind::Flee);
        (self.guards[i].lost, self.guards[i].focus) = (0., danger);
        if boss {
            self.run_away(i);
            self.outcry();
        } else {
            // In a crowd a few scream and the rest just run.
            let voices = self.guards.iter().filter(|o| o.mind == Mind::Flee && o.since < 1.5 && (o.b.p - here).len() < 25.);
            if voices.count() <= 4 {
                self.speak(i, Bark::Scream);
                self.noise.push((here + Y, 14.));
            }
        }
    }

    /// How long somebody stands there startled before they run, in seconds. A crowd does not
    /// start in the same instant, and forty ways at once would be a hitch in the picture.
    fn startled(&self, i: usize) -> f32 {
        if self.guards[i].boss { 0. } else { 0.05 + 0.3 * chance(i as u32 * 31) }
    }
    /// Voss has a safe room. Everyone else picks the spot nearby that is farthest from what
    /// frightened them.
    fn run_away(&mut self, i: usize) {
        let g = &self.guards[i];
        let (here, danger, nav) = (g.b.p, g.focus, &level().nav);
        let refuge = if g.boss {
            Some(SAFE_ROOM)
        } else {
            let away = |p: &V| (*p - danger).len();
            nav.ring(here, 6., 16., 26.).into_iter().max_by(|a, b| away(a).total_cmp(&away(b)))
        };
        if let Some(to) = refuge {
            let mut path = nav.path(here, to).unwrap_or_default();
            path.reverse();
            (self.guards[i].path, self.guards[i].goal) = (path, to);
        }
    }

    // --- 3. behaviour -------------------------------------------------------

    fn behave(&mut self, i: usize, dt: f32, scene: &[Block]) {
        let g = &self.guards[i];
        if g.stun > 0. {
            self.guards[i].motion.set(Act::Stagger);
            // No feet on the ground, no braking.
            if self.guards[i].b.ground || self.guards[i].machine() {
                self.halt(i, dt);
            }
            return;
        }
        if g.turned > 0. {
            self.fight_for_player(i, dt, scene);
            return;
        }
        let stats = g.role.stats();
        if g.role == Role::Hunter
            && matches!(g.mind, Mind::Routine | Mind::Investigate | Mind::Search)
            && self.track(i, dt)
        {
            return;
        }
        if matches!(self.guards[i].mind, Mind::Routine | Mind::Investigate | Mind::Search) && self.quench(i, dt) {
            return;
        }
        let g = &self.guards[i];
        match g.mind {
            Mind::Routine => {
                if g.role != Role::Protector || !self.escort(i, dt) {
                    self.patrol(i, dt);
                }
            }
            Mind::Suspicious => {
                let to = g.focus - g.b.p;
                self.halt(i, dt);
                self.turn(i, to, dt, 7.);
                self.guards[i].motion.set(Act::Alert);
            }
            Mind::Investigate => {
                let goal = g.known;
                if self.go(i, goal, stats.walk * 1.5, dt) {
                    // Arrived: look left and right for a moment.
                    self.glance(i, dt);
                    self.understand(i);
                    let g = &mut self.guards[i];
                    g.wait += dt;
                    if g.wait > 3.2 {
                        g.wait = 0.;
                        let mind = if self.heat > 0 { Mind::Search } else { Mind::Routine };
                        if mind == Mind::Routine {
                            self.speak(i, Bark::AllClear);
                        }
                        self.think(i, mind);
                    }
                } else {
                    self.guards[i].wait = 0.;
                }
            }
            Mind::Search => self.search(i, dt),
            Mind::Errand => self.repair(i, dt),
            Mind::Combat => {
                if g.role != Role::Protector || !self.blink(i, dt, scene) {
                    self.fight(i, dt);
                }
            }
            Mind::Flee if !g.drill && !g.boss && !g.freed && g.path.is_empty() && g.since < DAZE => {
                let (late, to) = (g.since >= self.startled(i) && self.ways > 0, (g.focus - g.b.p).flat());
                self.halt(i, dt);
                self.turn(i, to.unit(), dt, 7.);
                self.guards[i].motion.set(Act::Alert);
                if late {
                    self.ways -= 1;
                    self.run_away(i);
                }
            }
            // He was somewhere else with his thoughts. A start, and only then the legs.
            Mind::Flee if g.boss && !g.drill && g.since < START => {
                let to = (g.focus - g.b.p).flat();
                self.halt(i, dt);
                self.turn(i, to.unit(), dt, 9.);
                self.guards[i].motion.set(Act::Alert);
            }
            Mind::Flee => {
                let goal = g.goal;
                let speed = if g.drill { stats.walk * 1.35 } else { stats.run };
                self.go(i, goal, speed, dt);
            }
            Mind::Cower => {
                self.halt(i, dt);
                let calm = self.retained(i) || self.guards[i].drill;
                self.guards[i]
                    .motion
                    .set(if calm { Act::Idle } else { Act::Cower });
            }
        }
    }

    /// Come to a stop.
    pub fn halt(&mut self, i: usize, dt: f32) {
        let v = &mut self.guards[i].b.v;
        *v = *v - v.flat() * (dt * 10.).min(1.);
    }
    /// Turn towards a direction at `rate` radians per second.
    pub fn turn(&mut self, i: usize, to: V, dt: f32, rate: f32) {
        let g = &mut self.guards[i];
        let to = to.flat();
        if to.len() < 0.02 {
            return;
        }
        let want = to.0.atan2(to.2);
        let have = g.face.0.atan2(g.face.2);
        // Shortest way round, in -pi..pi.
        let gap = (want - have + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        // Whoever has no reason to hurry takes the time that a body needs (footwork.rs).
        let rate = if g.mind == Mind::Routine { g.motion.tread.unhurried(gap, rate, dt) } else { rate };
        let a = have + gap.clamp(-rate * dt, rate * dt);
        g.face = V(a.sin(), 0., a.cos());
    }
    /// Look around while standing.
    fn glance(&mut self, i: usize, dt: f32) {
        let g = &self.guards[i];
        let a = g.home.0 + (g.since * 0.9).sin() * 1.3 + g.known.2;
        self.turn(i, V(a.sin(), 0., a.cos()), dt, 2.2);
        self.halt(i, dt);
        self.guards[i].motion.set(Act::Alert);
    }

    /// Walk or fly to a place. Returns true once there, or as close as possible.
    pub fn go(&mut self, i: usize, goal: V, speed: f32, dt: f32) -> bool {
        if self.guards[i].role == Role::Drone {
            return self.fly(i, goal, speed, dt);
        }
        let flames = if self.fires.is_empty() { Vec::new() } else { self.flames() };
        let g = &mut self.guards[i];
        let far = (goal - g.b.p).flat().len();
        if far < 0.45 && (goal.1 - g.b.p.1).abs() < 1.5 {
            g.path.clear();
            self.halt(i, dt);
            return true;
        }
        // Plan a route when there is none, or when the goal moved.
        let moved = (g.goal - goal).len() > 1.2;
        let due = (g.path.is_empty() || moved) && g.repath <= 0.;
        if due && self.ways <= 0 && g.path.is_empty() {
            // Others think faster. It is his turn in one of the next steps.
            self.halt(i, dt);
            return false;
        }
        if due && self.ways > 0 {
            self.ways -= 1;
            g.repath = 0.7;
            g.goal = goal;
            // Around a fire if there is a way, or else up to it. The same for crates that
            // lie in the street: the map only knows what never moves. A post may be right
            // beside a crate: then the berth ends where the post is, or there would be no way
            // to it but the straight one, and whoever takes that walks against the crate for
            // the rest of the night.
            let nav = &level().nav;
            let mut shun = flames.clone();
            let berth = |c: &Body| (c.p - goal).flat().len().min(0.95);
            shun.extend(self.boxes.iter().filter(|c| c.v.len() < 0.2 && berth(c) > 0.8).map(|c| (c.p, berth(c))));
            let around = if shun.is_empty() { None } else { nav.path_around(g.b.p, goal, &shun) };
            let mut path = around.or_else(|| nav.path(g.b.p, goal)).unwrap_or_default();
            path.reverse();
            g.path = path;
            if g.path.is_empty() {
                self.halt(i, dt);
                return true;
            }
        }
        while let Some(p) = g.path.last() {
            let d = *p - g.b.p;
            if d.flat().len() >= 0.3 || d.1.abs() >= 1.2 {
                break;
            }
            // Whoever turns a hand's breadth too early walks against the frame of the door, so
            // the last bit counts where the next stretch is not free yet from here.
            let ahead = g.path.len().checked_sub(2).map(|k| g.path[k]);
            if d.flat().len() > 0.1 && speed < 3. && g.stuck < 0.25 && ahead.is_some_and(|q| !level().nav.walkable(g.b.p, q)) {
                break;
            }
            g.path.pop();
        }
        let Some(&next) = g.path.last() else {
            self.halt(i, dt);
            // Out of waypoints: arrived, unless a new plan is still due.
            return !moved;
        };
        let dir = (next - g.b.p).flat().unit();
        if self.fires.iter().any(|f| f.gap(g.b.p + dir * 0.9 + Y * 0.4) < 0.4 && f.vigor() > 0.2) {
            // Nobody walks into flames. Wait, and look for another way.
            g.path.clear();
            g.repath = 1.1;
            g.stuck = 0.;
            self.halt(i, dt);
            self.turn(i, dir, dt, 6.);
            self.guards[i].motion.set(Act::Alert);
            return false;
        }
        // Whoever is only walking comes to a stand within the last steps, not at a line.
        let speed = if speed < 3. && g.path.len() == 1 { speed.min(0.45 + (far - 0.45).max(0.) * 1.6) } else { speed };
        // Whoever stands and has to go the other way turns round first, and then sets off.
        if speed < 3. && g.mind == Mind::Routine && g.motion.speed < 0.3 && footwork::recorded() {
            let gap = footwork::between(g.face.0.atan2(g.face.2), dir.0.atan2(dir.2));
            if g.motion.tread.turning() || g.motion.tread.manner > 0 && gap.abs() > footwork::LEAST {
                if !matches!(g.motion.act, Act::Alert | Act::Talk) {
                    g.motion.set(Act::Idle);
                }
                self.halt(i, dt);
                self.turn(i, dir, dt, 5.);
                return false;
            }
        }
        // The feet want to know where that will be (tread.rs).
        if speed < 3. && g.path.len() == 1 {
            g.motion.tread.left = (far - 0.40).max(0.01);
        }
        // Nobody strolls up a flight of stairs as fast as along a corridor.
        // And whoever has to turn round first does that before they walk off.
        let front = ((dir.dot(g.face.flat().unit()) + 0.3) / 0.9).clamp(0., 1.);
        let speed = if speed < 3. { speed * (1. - 0.36 * g.motion.tread.steep) * (0.3 + 0.7 * front) } else { speed };
        // Whoever has been on the way for a while keeps pushing. Setting off again and again, they
        // would come to a stand wherever a shoulder rubs along a corner or along somebody else.
        let long = if matches!(g.motion.act, Act::Walk | Act::Run | Act::Prowl) { g.motion.time - 0.5 } else { 0. };
        let pace = setting_off(speed, g.b.v).max(speed.min(long * 2.));
        let gap = dir * pace - g.b.v.flat();
        g.b.v = g.b.v + gap * (dt * 9.).min(1.);
        // Standing still while trying to walk: sidestep and plan again.
        if g.motion.speed < speed * 0.25 {
            g.stuck += dt;
        } else {
            g.stuck = 0.;
        }
        if g.stuck > 0.6 {
            g.stuck = 0.;
            g.repath = 0.;
            g.path.clear();
            let side = if chance(self.beat + i as u32) > 0.5 { 1. } else { -1. };
            g.b.v = V(dir.2 * side, 0., -dir.0 * side) * 2.;
        }
        g.motion.set(match g.role {
            // Bent low over the trail, upright only for the kill.
            Role::Hunter if speed < 5. => Act::Prowl,
            _ if speed > 3. => Act::Run,
            _ => Act::Walk,
        });
        self.turn(i, dir, dt, if speed > 3. { 9. } else { 5. });
        false
    }
    /// Drones ignore the floor and take the straight line.
    fn fly(&mut self, i: usize, goal: V, speed: f32, dt: f32) -> bool {
        let g = &mut self.guards[i];
        let to = goal - g.b.p;
        if to.len() < 0.6 {
            g.b.v = g.b.v - g.b.v * (dt * 3.).min(1.);
            return true;
        }
        g.b.v = g.b.v + (to.unit() * speed - g.b.v) * (dt * 2.5).min(1.);
        self.turn(i, to, dt, 2.5);
        // Give up on places it cannot reach.
        let g = &mut self.guards[i];
        g.stuck = if g.b.v.len() < 0.3 { g.stuck + dt } else { 0. };
        g.stuck > 1.5
    }

    /// Stand still and talk to somebody. Work goes on meanwhile.
    fn gossip(&mut self, i: usize, other: usize, speaking: bool, dt: f32) {
        self.halt(i, dt);
        if matches!(self.guards[i].motion.act, Act::Work | Act::Cower | Act::Sit | Act::Desk | Act::Write) {
            return;
        }
        // Whoever has no partner is talking to themselves, or to the player.
        let to = if self.addressed() { self.b.p } else { self.guards[other].b.p } - self.guards[i].b.p;
        self.turn(i, to, dt, 2.6);
        self.guards[i].motion.set(if speaking { Act::Talk } else { Act::Idle });
    }

    /// Follow the daily route.
    fn patrol(&mut self, i: usize, dt: f32) {
        if self.guards[i].seated > 0. {
            return;
        }
        if let Some((other, speaking)) = self.partner(i) {
            return self.gossip(i, other, speaking, dt);
        }
        if self.pass == guest::Pass::Valid && self.minding(i) {
            self.halt(i, dt);
            let to = self.b.p - self.guards[i].b.p;
            self.turn(i, to, dt, 5.);
            return self.guards[i].motion.set(Act::Alert);
        }
        let g = &self.guards[i];
        let route = &level().cast[g.spawn].route;
        let post = route[g.leg % route.len()];
        // Guards keep the pace of their orders, everybody else has one of their own.
        let usual = if g.civilian() { tread::ease(g.look, (i % 255) as u8 + 1) } else { g.role.stats().walk };
        let speed = usual * if self.heat > 1 { 1.25 } else { 1. };
        // Someone with a single post stays at home, wherever that is.
        let to = if route.len() == 1 { g.home } else { post.p };
        if !self.go(i, to, speed, dt) {
            return;
        }
        self.turn(i, post.face, dt, 3.);
        let g = &mut self.guards[i];
        let off = (post.p - g.b.p).flat();
        if post.act.absorbing() && g.motion.act != post.act && off.len() > 0.05 && g.stuck < 1.5 {
            // Close enough is not enough for whoever wants to reach for something there: the
            // last half metre in short steps. If somebody is in the way, then from here.
            g.stuck += dt;
            g.b.v = off.unit() * (off.len() * 3.).clamp(0.2, 0.7);
            g.motion.tread.left = (off.len() - 0.03).max(0.01);
            g.motion.set(Act::Walk);
            return;
        }
        g.motion.set(post.act);
        g.wait -= dt;
        if g.wait <= 0. {
            self.next_post(i);
        }
    }
    /// It is time for the next place of the round.
    pub fn next_post(&mut self, i: usize) {
        let g = &mut self.guards[i];
        let route = &level().cast[g.spawn].route;
        g.leg = (g.leg + 1) % route.len();
        // Nobody keeps exactly the same time twice, except where one thing has to be put down
        // before the next one can begin.
        let post = &route[g.leg];
        g.wait = post.act.span().unwrap_or(post.wait * (0.8 + 0.4 * chance(self.beat + i as u32)));
        g.path.clear();
    }

    /// Check hiding places around the last known position.
    fn search(&mut self, i: usize, dt: f32) {
        let g = &self.guards[i];
        let (known, blinked, checked) = (g.known, g.blinked, g.checked);
        if g.since < 2.9 && g.hush <= 0. && g.lost < g.since + CHASE.1 {
            // The call over the radio was still going on when the player got away. A line that
            // could be said at once lasts longer than this, so nobody says it twice.
            self.speak(i, Bark::Lost);
        }
        let g = &self.guards[i];
        // Two of them see more, and need fewer places.
        let spots = SPOTS + self.heat as usize - self.partnered(i).is_some() as usize;
        if checked >= spots || g.since > GIVE_UP {
            let g = &mut self.guards[i];
            g.blinked = false;
            g.alert = 0.;
            self.speak(i, Bark::AllClear);
            self.think(i, Mind::Routine);
            return;
        }
        if self.helps(i, dt) {
            return;
        }
        if checked > 0 && self.cover(i, dt) {
            return;
        }
        let undecided = checked > 0 && self.guards[i].wait <= 0. && self.guards[i].path.is_empty() && self.guards[i].repath <= 0.;
        if undecided && self.ways <= 0 {
            return self.halt(i, dt);
        }
        // First the place itself, then others nearby. The choice is random but
        // repeatable. After a Glitch, higher places are searched first.
        let goal = if checked == 0 {
            known
        } else if self.guards[i].role == Role::Drone {
            known + V((checked as f32 * 2.4).sin() * 7., 3., (checked as f32 * 2.4).cos() * 7.)
        } else if undecided {
            let far = 6. + checked as f32 * 2.5;
            // Up in the air or behind a railing there is no floor to start from. Then they look
            // around where they are standing.
            let from = if level().nav.nearest(known).is_some() { known } else { self.guards[i].b.p };
            let mut ring = level().nav.ring(from, 3., far, far * if blinked { 3. } else { 1.6 });
            // Nobody hides where a crate stands.
            ring.retain(|q| self.boxes.iter().all(|c| (c.p - *q).flat().len() > 1. || (c.p.1 - q.1).abs() > 1.5));
            // And where a colleague is looking already, nobody needs a second one.
            let taken = self.sought(i);
            let alone = |q: &V| taken.iter().all(|t| (*t - *q).len() > vigil::APART);
            if ring.iter().any(alone) {
                ring.retain(alone);
            }
            let pick = |q: &V| {
                let luck = chance((q.0 * 31. + q.2 * 17.) as i32 as u32 ^ (i * 97 + checked) as u32);
                luck + if blinked { (q.1 - known.1).clamp(0., 6.) * 0.3 } else { 0. }
            };
            match ring.into_iter().max_by(|a, b| pick(a).total_cmp(&pick(b))) {
                Some(p) => p,
                None => known,
            }
        } else {
            self.guards[i].goal
        };
        let speed = self.guards[i].role.stats().walk * HURRY;
        if self.go(i, goal, speed, dt) {
            if self.guards[i].wait <= 0. {
                self.guards[i].aloft = self.rafters(i);
            }
            let up = self.comb(i, dt);
            if !up {
                self.glance(i, dt);
            }
            let g = &mut self.guards[i];
            g.wait += dt;
            if g.wait > if up { vigil::COMB } else { LOOK } {
                g.wait = 0.;
                (g.aloft, g.cover) = (None, 0.);
                g.checked += 1;
                g.path.clear();
                g.repath = 0.;
                if checked == 1 {
                    self.speak(i, Bark::Search);
                }
                if self.team.off || !self.teams_up(i) {
                    self.wake_colleague(i);
                }
            }
        } else {
            self.guards[i].wait = 0.;
        }
    }
    /// Shake a sleeping colleague awake.
    fn wake_colleague(&mut self, i: usize) {
        let here = self.guards[i].b.p;
        let sleeper = (0..self.guards.len()).find(|&j| {
            let g = &self.guards[j];
            g.sleep && g.hp > 0 && g.role != Role::Hunter && (g.b.p - here).len() < 2. && self.carry != Some(j)
        });
        if let Some(j) = sleeper {
            self.wake_up(j, here);
        }
    }
    pub fn wake_up(&mut self, j: usize, here: V) {
        let g = &mut self.guards[j];
        g.sleep = false;
        g.found = false;
        g.alert = 0.4;
        g.stun = 1.5;
        g.known = here;
        self.think(j, Mind::Search);
    }

    /// Walk to a dead breaker and restore it.
    fn repair(&mut self, i: usize, dt: f32) {
        let Some(c) = self.guards[i].task else {
            self.think(i, Mind::Routine);
            return;
        };
        if self.live(c) {
            self.speak(i, Bark::AllClear);
            self.think(i, Mind::Routine);
            return;
        }
        // With the generator off, that is where the fault is.
        let kind = if self.power[c as usize] { Gadget::Generator } else { Gadget::Breaker };
        let Some(d) = level()
            .devices
            .iter()
            .find(|d| d.kind == kind && (kind == Gadget::Generator || d.circuit == c))
        else {
            self.think(i, Mind::Routine);
            return;
        };
        let nav = &level().nav;
        let Some(n) = nav.nearest(d.p - Y * 1.2) else {
            self.think(i, Mind::Routine);
            return;
        };
        let speed = self.guards[i].role.stats().run * 0.7;
        if !self.go(i, nav.nodes[n], speed, dt) {
            return;
        }
        let to = d.p - self.guards[i].b.p;
        self.turn(i, to, dt, 6.);
        let g = &mut self.guards[i];
        g.motion.set(Act::Repair);
        g.wait += dt;
        if g.wait > 4. {
            g.wait = 0.;
            if kind == Gadget::Generator {
                self.generator = true;
                self.sounds.push(Cue::Breaker(d.p, true));
            } else {
                self.switch(c, true, d.p);
            }
        }
    }

    /// Building routine: send someone to fix blackouts, and call the roll.
    fn staffing(&mut self, dt: f32) {
        if !self.beat.is_multiple_of(60) {
            return;
        }
        for &c in Circuit::ALL {
            // People take a moment to realise it is not just a flicker.
            if self.outage[c as usize] < 7. || self.guards.iter().any(|g| g.up() && g.task == Some(c)) {
                continue;
            }
            // One person can deal with the generator for everyone.
            let shared = !self.generator && self.guards.iter().any(|g| g.up() && g.task.is_some());
            let Some(d) = level()
                .devices
                .iter()
                .find(|d| d.kind == Gadget::Breaker && d.circuit == c)
            else {
                continue;
            };
            if shared {
                continue;
            }
            let who = (0..self.guards.len())
                .filter(|&j| {
                    let g = &self.guards[j];
                    g.up()
                        && g.mind == Mind::Routine
                        && matches!(g.role, Role::Technician | Role::Guard)
                        && level().nav.connected(g.b.p, d.p - Y * 1.2)
                })
                .min_by(|a, b| {
                    // Technicians come first, even from farther away.
                    let cost = |j: usize| {
                        let g = &self.guards[j];
                        (g.b.p - d.p).len() + if g.role == Role::Technician { 0. } else { 25. }
                    };
                    cost(*a).total_cmp(&cost(*b))
                });
            if let Some(j) = who {
                self.think(j, Mind::Errand);
                self.guards[j].task = Some(c);
                self.guards[j].wait = 0.;
                self.speak(j, Bark::PowerOut);
            }
        }
        // Roll call by radio. Someone goes to look for whoever does not answer.
        self.rollcall -= dt * 60.;
        if self.rollcall > 0. {
            return;
        }
        self.rollcall = 40.;
        let silent = self.guards.iter().position(|g| {
            !g.up() && g.hostile() && !g.machine() && !g.found && !g.missed
        });
        let Some(k) = silent else { return };
        self.guards[k].missed = true;
        let post = self.guards[k].home;
        let who = (0..self.guards.len())
            .filter(|&j| {
                let g = &self.guards[j];
                g.up()
                    && g.hostile()
                    && !g.machine()
                    && g.mind == Mind::Routine
                    && level().nav.connected(g.b.p, post)
            })
            .min_by(|a, b| {
                let far = |j: usize| (self.guards[j].b.p - post).len();
                far(*a).total_cmp(&far(*b))
            });
        if let Some(j) = who {
            self.speak(j, Bark::Missing);
            self.think(j, Mind::Investigate);
            self.guards[j].known = post;
        }
    }

    // --- fighting -----------------------------------------------------------

    fn fight(&mut self, i: usize, dt: f32) {
        let g = &self.guards[i];
        let stats = g.role.stats();
        let to = self.b.p - g.b.p;
        let dist = to.len();
        let reach = 1.9;
        let melee = matches!(g.role, Role::Enforcer | Role::Guard | Role::Warden | Role::Hunter | Role::Protector);
        // Up close, everyone who can swings a baton. Enforcers prefer it.
        if g.sees && melee && (dist < reach || g.aim > 0. && g.motion.act == Act::Strike) {
            self.turn(i, to, dt, 8.);
            self.halt(i, dt);
            let g = &mut self.guards[i];
            if g.fire <= 0. {
                g.motion.set(Act::Strike);
                g.aim += dt;
                let windup = drill::windup(g.role);
                if g.aim > windup {
                    g.aim = 0.;
                    g.fire = 1.3;
                    if dist < reach + 0.4 {
                        let heavy = g.role == Role::Enforcer;
                        let damage = match g.role {
                            Role::Enforcer => 34.,
                            Role::Hunter | Role::Protector => 24.,
                            _ => 16.,
                        };
                        self.enemy_blow(i, damage, heavy);
                    }
                }
            } else {
                g.motion.set(Act::Alert);
            }
            return;
        }
        // What was agreed on comes before what everybody would do alone (teamwork.rs).
        if self.play_part(i, dt) {
            return;
        }
        let g = &self.guards[i];
        let stays = matches!(g.duty.part, teamwork::Part::Hold | teamwork::Part::Exit);
        let shoot = g.sees && stats.range > 0. && dist < stats.range;
        // Enforcers close in as long as there is a way to get to the player.
        let rush = g.role == Role::Enforcer && !stays && level().nav.connected(g.b.p, self.b.p);
        if shoot && !(rush && dist > 4.) {
            self.turn(i, to, dt, 7.);
            // Sidestep between shots instead of standing like a target. Never
            // step where the floor ends.
            let g = &self.guards[i];
            let phase = ((g.since * 0.45 + i as f32 * 0.37).fract() * 3.) as i32 - 1;
            let side = V(g.face.2, 0., -g.face.0) * phase as f32;
            let steady = g.aim > 0. || phase == 0 || g.machine();
            if !steady && level().nav.walkable(g.b.p, g.b.p + side * 0.8) {
                let g = &mut self.guards[i];
                g.b.v = g.b.v + (side * 1.6 - g.b.v.flat()) * (dt * 8.).min(1.);
                g.motion.set(Act::Walk);
            } else {
                self.halt(i, dt);
                self.guards[i].motion.set(Act::Aim);
            }
            // Nobody shoots a colleague in the back. A step aside first.
            let blocked = self.guards[i].fire <= 0. && self.in_the_way(i, self.eye() - Y * 0.25);
            let pause = stats.pause * self.rhythm(i);
            let g = &mut self.guards[i];
            if blocked {
                (g.aim, g.fire) = (0., 0.25);
            }
            if g.fire <= 0. {
                g.aim += dt;
                if g.aim > stats.windup {
                    g.aim = 0.;
                    g.fire = pause;
                    self.enemy_shot(i, self.eye() - Y * 0.25, stats.damage, false);
                }
            }
            return;
        }
        self.guards[i].aim = 0.;
        if unarmed(self.guards[i].role) {
            // A technician with a wrench would rather fetch help.
            let at = self.guards[i].known;
            self.panic(i, at);
            return;
        }
        let goal = self.guards[i].known;
        if self.go(i, goal, stats.run, dt) {
            self.glance(i, dt);
        }
    }

    /// A hacked character attacks its own side.
    fn fight_for_player(&mut self, i: usize, dt: f32, scene: &[Block]) {
        let g = &self.guards[i];
        let head = g.head();
        let foe = (0..self.guards.len())
            .filter(|&j| {
                let o = &self.guards[j];
                j != i
                    && o.up()
                    && o.hostile()
                    && o.turned <= 0.
                    && (o.b.p - g.b.p).len() < 22.
                    && visible(scene, head, o.b.p + Y)
            })
            .min_by(|a, b| {
                let far = |j: usize| (self.guards[j].b.p - head).len();
                far(*a).total_cmp(&far(*b))
            });
        let Some(j) = foe else {
            self.patrol(i, dt);
            return;
        };
        let at = self.guards[j].b.p + Y;
        self.turn(i, at - head, dt, 7.);
        self.halt(i, dt);
        let stats = self.guards[i].role.stats();
        let g = &mut self.guards[i];
        g.motion.set(Act::Aim);
        if g.fire <= 0. {
            g.aim += dt;
            if g.aim > stats.windup.max(0.4) {
                g.aim = 0.;
                g.fire = stats.pause.max(0.5);
                self.enemy_shot(i, at, stats.damage, true);
            }
        }
    }

    // --- bodies and voices --------------------------------------------------

    /// Physics for one character, conscious or not.
    pub fn move_body(&mut self, i: usize, dt: f32, scene: &[Block]) {
        if self.sit(i, dt) {
            return;
        }
        // Keep people from standing inside each other.
        if self.guards[i].up() {
            let p = self.guards[i].b.p;
            let mut push = O;
            for (j, o) in self.guards.iter().enumerate() {
                let d = (p - o.b.p).flat();
                if j != i && o.up() && d.len() < 0.62 && (p.1 - o.b.p.1).abs() < 1. {
                    push = push + (d + X * 0.01).unit() * (0.62 - d.len());
                }
            }
            self.guards[i].b.v = self.guards[i].b.v + push * (dt * 60.);
        }
        if !self.fires.is_empty() && self.guards[i].up() && !self.guards[i].machine() && self.guards[i].b.ground {
            let push = self.shy(self.guards[i].b.p);
            self.guards[i].b.v = self.guards[i].b.v + push * (dt * 12.);
        }
        let g = &mut self.guards[i];
        if g.glued > 0. && g.up() {
            g.b.v = Y * g.b.v.1.min(0.);
        }
        // Bolted to the floor, broken or not.
        if g.role == Role::Turret {
            g.b.v = Y * g.b.v.1.min(0.);
        }
        let size = g.size();
        // Nothing to compute for someone standing still on solid ground. Check
        // now and then in case the floor disappeared.
        let still = g.b.ground && g.b.v.len() < 0.01 && !(self.beat + i as u32).is_multiple_of(20);
        let before = g.b.p;
        let fall = g.b.v.1;
        if !still {
            let w = near(scene, g.b.p, size, 0.9);
            if g.role == Role::Drone && g.up() && g.stun <= 0. {
                sweep(&mut g.b, size, &w, dt);
            } else if g.role != Role::Turret || g.hp <= 0 {
                stride(&mut g.b, size, &w, dt);
            }
        }
        let g = &mut self.guards[i];
        let moved = g.b.p - before;
        g.gait.advance(moved, g.face, g.b.ground, false, dt);
        self.bear(i);
        let g = &mut self.guards[i];
        // Footsteps give patrols away through walls and around corners.
        let steps = |t: f32| (t / 0.75) as i32;
        let old = steps(g.motion.travel);
        g.motion.tread.suit(g.look, (i % 255) as u8 + 1);
        g.motion.advance(moved, g.face, dt);
        if g.motion.tread.manner > 0 && g.up() {
            g.motion.tread.settle(&level().nav, g.b.p, moved.1, dt);
        }
        // Heard when the foot is seen to land, as far as people have feet that are watched.
        let tread = &g.motion.tread;
        let step = if tread.hold > 0.5 { tread.landed && g.motion.speed > 0.4 } else { steps(g.motion.travel) != old };
        let loud = g.up() && !g.machine() && step;
        let (at, ground, down) = (g.b.p, g.b.ground, !g.up());
        if ground {
            let drag = if down { 8. } else { 1. };
            let v = &mut self.guards[i].b.v;
            *v = *v - v.flat() * (dt * drag).min(1.);
        }
        // Nobody keeps their footing on top of the light column in the atrium.
        if ground && (self.beat + i as u32).is_multiple_of(2) {
            let column = scene.iter().find(|b| b.kind == Kind::Core && (b.top() - at.1).abs() < 0.1);
            if let Some(c) = column.filter(|c| (at - c.p).flat().len() < c.h.0 * 2.) {
                let off = ((at - c.p).flat() + X * 0.01).unit();
                self.guards[i].b.p = at + off * (dt * 4.);
            }
        }
        if loud && (at - self.b.p).len() < 24. {
            let floor = self.floor_at(at);
            self.sounds.push(Cue::GuardStep(at, floor));
            self.crunch_at(at);
        }
        // Falls kill, and heavy landings are heard.
        if ground && fall < -13. {
            self.sounds.push(Cue::Body(at));
            self.noise.push((at, 9.));
            // Glass gives way under a falling body.
            self.shatter_near(at, 0.4, 6.);
            self.strike(i, 9, O, false);
        }
        if at.1 < -14. && self.guards[i].hp > 0 {
            self.strike(i, 9, O, false);
        }
        // Crates in flight.
        if self.guards[i].hp > 0 {
            let hit = self
                .boxes
                .iter()
                .find(|b| b.v.len() > 5. && (b.p - at).len() < 1.6)
                .map(|b| b.v);
            if let Some(v) = hit {
                self.strike(i, 9, v, true);
            }
        }
    }

    /// Say something, if this character has not just spoken.
    pub fn speak(&mut self, i: usize, bark: Bark) {
        let g = &mut self.guards[i];
        if g.hush > 0. || g.machine() {
            return;
        }
        g.hush = 3.;
        let at = g.head();
        if g.role == Role::Protector {
            // Nobody has ever heard him say a word.
            return;
        }
        if g.role == Role::Hunter {
            // It has no words left.
            self.sounds.push(if bark == Bark::Spotted { Cue::Howl(at) } else { Cue::Snarl(at) });
            return;
        }
        self.sounds.push(Cue::Bark(at, bark));
        if (at - self.b.p).len() < 26. {
            let options = bark_text(bark);
            let line = options[(self.beat as usize / 7 + i) % options.len()];
            self.speech.push((at, line.into(), 2.6));
        }
    }
}

/// Where Voss hides during an alarm.
pub const SAFE_ROOM: V = V(8., 25., -61.);

fn unarmed(role: Role) -> bool {
    role.stats().range == 0. && !matches!(role, Role::Hunter | Role::Protector)
}

/// Subtitles. They describe the meaning, not the exact words of the recording.
fn bark_text(b: Bark) -> &'static [&'static str] {
    match b {
        Bark::Curious => &["Huh?", "Did you see that?", "Someone there?"],
        Bark::Investigate => &["Checking it out.", "I'll take a look."],
        Bark::Spotted => &["Contact!", "Intruder!", "There!"],
        Bark::Lost => &["Lost visual.", "Where did they go?"],
        Bark::Search => &["Search the area.", "Could be anywhere. Look up."],
        Bark::AllClear => &["All clear.", "Nothing here."],
        Bark::BodyFound => &["Man down!", "We have a body!"],
        Bark::Missing => &["Unit not responding. Checking.", "Roll call is short. Going to look."],
        Bark::PowerOut => &["Power's out. I'm on it.", "Who killed the lights?"],
        Bark::Pain => &["Agh!"],
        Bark::Scream => &["Help!", "They have a blade!"],
        Bark::Left => &["Go left! I've got this side!", "Round the left! I'm holding here!"],
        Bark::Right => &["Go right! I've got this side!", "Round the right! I'm holding here!"],
        Bark::Stairs => &["Take the stairs! I'm holding here!", "Go round by the stairs!"],
        Bark::Exit => &["Covering the door.", "Watching the exit."],
        Bark::Push => &["Moving up.", "Going in. Cover me!"],
        Bark::Hold => &["Hold. Hold.", "In position."],
        Bark::Go => &["Now! Move in!", "Go, go, go!"],
        Bark::Shifts => &["They're moving!", "On the move! Watch it!"],
        Bark::Alone => &["I'm alone here! I need people!", "It's just me! Send somebody!"],
        Bark::Room => &["You go in. I'll watch the door.", "I've got the door. Go ahead."],
        Bark::Call => &["Talk to me. You still there?", "Everybody still with me?"],
        Bark::Here => &["Still here.", "Right here. Nothing yet."],
        Bark::Silent => &["No answer. Something's wrong.", "He's not answering. I'm going over there."],
        Bark::Wake => &["Come on. On your feet.", "He's breathing. Cover me."],
        Bark::Report => &["Control, we have an intruder!", "All units, converge!"],
    }
}

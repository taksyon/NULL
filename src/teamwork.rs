//! Guards as a team: one holds the player's last place under his aim, one comes round by another
//! way, one waits at the door that the player would leave by. And afterwards they search together.
//!
//! Everything here can be heard and seen before it matters. Nobody sets off before it was called
//! out, whoever comes round waits for the shout, and "left" is really the left of whoever says it.
//! So a player who listens knows which side is still open.
//!
//! - **The plan.** `Game::muster` looks ten times a second who fights and knows of each other.
//!   Two to five of them share the parts ([`Part`]). When one falls or the player is somewhere else,
//!   the parts are given out anew.
//! - **The parts.** `Game::play_part` is what somebody does who has one, for as long as he does not
//!   have to defend himself. Shooting and blows stay in ai.rs.
//! - **What they know.** Only `Guard::known`, and what somebody calls out: a plan is made for the
//!   place that was shouted, not for the one where the player is by now.
//! - **The search.** They call each other and notice who does not answer, one watches the door
//!   while the other goes in, and whoever finds a sleeping colleague kneels down and wakes him.
//!
//! Machines, the Protector, the Retriever and Voss have no part in it.
use super::*;
use std::sync::OnceLock;

/// More than so many do not fit into one plan. Whoever is left over fights as he likes.
const MANY: usize = 5;
/// A shout is heard by colleagues within so many metres, and through one ceiling at most.
const SHOUT: f32 = 18.;
/// So long everybody first looks for himself, in seconds, before somebody has a plan.
const BREATH: f32 = 1.3;
/// Two of them go after the player on their own for longer. While one of only two goes round nobody
/// is on the player's heels, and in a measurement running away became too easy.
const DUO: f32 = 2.8;
/// The same after one of them fell.
const SHOCK: f32 = 0.9;
/// When the player is so many metres from where the plan was made for, it takes a new one,
/// but not more often than once in so many seconds.
const ELSEWHERE: f32 = 7.;
const PATIENCE: f32 = 5.;
/// Between a call and the first step of whoever it is about. This is the player's head start.
const CALLED: f32 = 0.55;
/// A way round may be so long, in metres. Nobody waits longer for a colleague.
const DETOUR: f32 = 34.;
/// It has to arrive from another side than the one from which the player is held: the
/// cosine of the angle between the two, seen from the player.
const ASIDE: f32 = 0.64;
/// Half as wide as the street that is kept free between a muzzle and its target, in metres.
const LANE: f32 = 1.5;
/// Whoever is at his corner waits at most so long for the others, in seconds.
const TOGETHER: f32 = 2.2;
/// How far from the player's last place a door can be that is worth a guard.
const DOORS: (f32, f32) = (4., 17.);
/// Closer than this everybody defends himself, whatever his part is.
const NEAR: f32 = 5.;
/// The one who holds has a firm stand and nothing else to do: his pauses are shorter by this
/// factor. Those of the others are longer, because they watch out for each other. Together it
/// makes a team about as dangerous as the same people were one by one (src/duel.rs).
const STEADY: f32 = 0.75;
const HEEDFUL: f32 = 1.1;
/// Seconds that somebody stays at his door after the player is lost.
const STAYS: f32 = 8.;
/// Whoever is alone waits so long in his cover before he looks for the player again.
const WAITS: f32 = 5.;
/// Between two calls to the others during a search, in seconds, and when a missing answer
/// is one.
const ROLL: f32 = 14.;
const SILENCE: f32 = 3.6;
/// How long it takes to wake somebody, in seconds, and how far away he may lie.
const SHAKE: f32 = 2.4;
const FINDS: f32 = 3.;
/// Watching a door for somebody who is behind it takes at most so long, in seconds.
const DOORWAY: f32 = 5.;

data! {
    /// What somebody does for the others.
    #[derive(Default)]
    enum Part {
        #[default] Free,
        /// Keeps the player's last place under his aim.
        Hold,
        /// Comes round by another way.
        Round,
        /// Waits at a way out.
        Exit,
        /// Goes straight in, beside the line of fire of the others.
        Push,
        /// The only one left: back to colleagues or into cover.
        Back,
        /// In a search: at the door while the other one is inside.
        Watch,
        /// Kneels beside a colleague who sleeps.
        Wake,
    }
}
data! {
    /// How far somebody has got with his part.
    #[derive(Default)]
    enum Stage { #[default] Told, Going, Ready, Closing }
}
data! {
    /// What an arm says without a word.
    #[derive(Default)]
    enum Sign { #[default] Point, Halt }
}
data! {
    /// One person's part in the plan.
    #[derive(Default)]
    struct Duty {
        part: Part,
        stage: Stage,
        /// Seconds in this stage.
        since: f32,
        /// Already called out.
        said: bool,
        /// Where to wait: the last corner, the door, the cover.
        post: V,
        /// The rest of the way from there, next point last.
        rest: Vec<V>,
        /// A hand signal: which, for how many more seconds, and towards what.
        sign: Sign,
        shown: f32,
        toward: V,
    }
}
data! {
    /// What they know of each other. There is one player, so there is one team.
    #[derive(Default)]
    struct Team {
        /// Who is in the plan.
        who: Vec<usize>,
        /// Seconds until the parts are given out, below zero: seconds since then.
        due: f32,
        /// The place that was called out, and the seconds since anybody saw the player.
        told: V,
        lost: f32,
        /// Somebody came to the place, and nobody was there.
        empty: bool,
        /// During a search: who takes part, and where they were heard last.
        pals: Vec<(usize, V)>,
        /// Seconds until somebody calls the others.
        roll: f32,
        /// Who has called, and how long ago.
        ask: Option<(usize, f32)>,
        /// The last call, and how long nobody repeats it.
        word: usize,
        still: f32,
        /// Everybody for himself, as it was before. Only the comparison in duel.rs asks for that.
        off: bool,
    }
}

/// Every door, and both ends of every flight of stairs: where somebody has to pass who wants to
/// get away.
pub fn gates() -> &'static [V] {
    static GATES: OnceLock<Vec<V>> = OnceLock::new();
    GATES.get_or_init(|| {
        let l = level();
        let foot = |d: &Door| d.shut.p - Y * d.shut.h.1;
        let mut all: Vec<V> = l.doors.iter().filter(|d| d.lock != Lock::Shaft && d.lock != Lock::Cell).map(foot).collect();
        all.extend(l.nav.landings());
        all.retain(|p| l.nav.nearest(*p).is_some_and(|n| (l.nav.nodes[n] - *p).flat().len() < 1.3));
        all
    })
}
/// Points along a way, a good metre apart, with the number of the corner that comes next.
fn walked(from: V, way: &[V]) -> Vec<(V, usize)> {
    let mut at = from;
    let mut out = Vec::new();
    for (k, p) in way.iter().enumerate() {
        let n = ((*p - at).len() / 1.3).ceil().max(1.) as i32;
        out.extend((1..=n).map(|i| (at + (*p - at) * (i as f32 / n as f32), k)));
        at = *p;
    }
    out
}
/// Distance on the floor from `p` to the straight line between two points, and how far along it is, 0..1.
fn beside(p: V, a: V, b: V) -> (f32, f32) {
    let (d, to) = ((b - a).flat(), (p - a).flat());
    let t = (to.dot(d) / d.dot(d).max(1e-4)).clamp(0., 1.);
    ((to - d * t).len(), t)
}

impl Game {
    /// Has words, a weapon and colleagues.
    pub fn teams_up(&self, i: usize) -> bool {
        let g = &self.guards[i];
        i > 0 && g.up() && g.hostile() && g.turned <= 0. && !g.freed && matches!(g.role, Role::Guard | Role::Enforcer | Role::Marksman | Role::Warden)
    }
    /// Has something better to do in a fight than to run to the player's last place.
    pub fn on_duty(&self, i: usize) -> bool {
        matches!(self.guards[i].duty.part, Part::Hold | Part::Round | Part::Exit | Part::Push | Part::Back)
    }
    /// Has breath for another word. Whoever is about to announce something waits for this, at most
    /// a second: a plan that nobody heard would not be fair.
    fn free(&self, i: usize) -> bool {
        self.guards[i].hush < 2.2
    }
    /// A call that may follow closely on another one by the same person.
    fn call(&mut self, i: usize, bark: Bark) {
        // The same word by two people at once is one that nobody understands.
        if self.team.word == bark as usize && self.team.still > 0. {
            return;
        }
        if self.free(i) {
            self.guards[i].hush = 0.;
            self.speak(i, bark);
            (self.team.word, self.team.still) = (bark as usize, 1.3);
        }
    }
    fn signal(&mut self, i: usize, sign: Sign, at: V, long: f32) {
        let d = &mut self.guards[i].duty;
        (d.sign, d.toward, d.shown) = (sign, at, long);
    }
    fn assign(&mut self, i: usize, part: Part) {
        let told = self.team.told;
        if self.guards[i].mind != Mind::Combat {
            self.think(i, Mind::Combat);
            self.guards[i].report = 0.;
        }
        let lost = self.team.lost;
        let g = &mut self.guards[i];
        (g.known, g.lost) = (told, g.lost.min(lost));
        (g.aim, g.repath) = (0., 0.);
        g.path.clear();
        g.duty = Duty { part, sign: g.duty.sign, shown: g.duty.shown, toward: g.duty.toward, ..Duty::default() };
    }
    fn enters(&mut self, i: usize, stage: Stage) {
        (self.guards[i].duty.stage, self.guards[i].duty.since) = (stage, 0.);
    }
    fn holder(&self) -> Option<usize> {
        self.team.who.iter().copied().find(|&i| self.guards[i].duty.part == Part::Hold && self.guards[i].up())
    }

    // --- the plan -----------------------------------------------------------

    /// Once per step, before anybody thinks for himself.
    pub fn muster(&mut self, dt: f32) {
        if self.team.off {
            return;
        }
        self.team.due -= dt;
        self.team.roll -= dt;
        self.team.still -= dt;
        if let Some(ask) = &mut self.team.ask {
            ask.1 += dt;
        }
        for g in &mut self.guards {
            g.duty.since += dt;
            g.duty.shown = (g.duty.shown - dt).max(0.);
        }
        if !self.beat.is_multiple_of(12) {
            return;
        }
        // Whoever saw the player last knows best.
        let fights = |g: &Self, i: usize| g.guards[i].mind == Mind::Combat && g.teams_up(i);
        let lead = (0..self.guards.len()).filter(|&i| fights(self, i)).min_by(|&a, &b| self.guards[a].lost.total_cmp(&self.guards[b].lost));
        let Some(lead) = lead else {
            self.disband();
            return self.company();
        };
        (self.team.ask, self.team.lost) = (None, self.guards[lead].lost);
        let (known, lost) = (self.guards[lead].known, self.guards[lead].lost);
        // Everybody who fights, and whoever heard a shout and is on his way.
        let hears = |g: &Self, i: usize| {
            let here = g.guards[i].b.p;
            matches!(g.guards[i].mind, Mind::Investigate | Mind::Search | Mind::Suspicious)
                && (0..g.guards.len()).any(|j| {
                    let o = &g.guards[j];
                    j != i && fights(g, j) && o.since > 1. && o.lost < 4. && (o.b.p - here).len() < SHOUT && (o.b.p.1 - here.1).abs() < 5.5
                })
        };
        let far = |g: &Self, i: usize| (g.guards[i].b.p - known).len();
        let mut who: Vec<usize> = (0..self.guards.len()).filter(|&i| self.teams_up(i) && far(self, i) < 40. && (fights(self, i) || hears(self, i)) && level().nav.connected(self.guards[i].b.p, known)).collect();
        who.sort_by(|&a, &b| far(self, a).total_cmp(&far(self, b)));
        who.truncate(MANY);
        who.sort();
        let before = std::mem::take(&mut self.team.who);
        let fell = before.iter().any(|&i| !self.guards[i].up());
        for &i in before.iter().filter(|i| !who.contains(i)) {
            self.guards[i].duty = Duty::default();
        }
        self.team.who = who.clone();
        if who.len() < 2 {
            if let (true, Some(&i)) = (fell && before.len() > 1, who.first()) {
                self.team.told = known;
                self.assign(i, Part::Back);
            }
            return;
        }
        for &i in &who {
            // Over the radio everybody hears whether somebody has the player in view, but not
            // where that is. For this somebody has to call it out.
            if self.on_duty(i) || self.guards[i].duty.stage == Stage::Closing {
                self.guards[i].lost = self.guards[i].lost.min(lost);
            }
        }
        if before.len() < 2 {
            (self.team.due, self.team.empty, self.team.told) = ((if who.len() == 2 { DUO } else { BREATH } - self.guards[lead].since).max(0.3), false, known);
        } else if fell {
            self.team.due = SHOCK;
            who.iter().for_each(|&i| self.guards[i].duty = Duty::default());
        }
        let planned = who.iter().any(|&i| self.on_duty(i) && self.guards[i].duty.part != Part::Back);
        if !planned && self.team.due <= 0. {
            self.team.told = known;
            self.share_out(&who);
        } else if planned {
            if who.iter().any(|&i| !self.on_duty(i)) && self.team.due < -2. {
                // Somebody new has heard it.
                let new: Vec<usize> = who.iter().copied().filter(|&i| !self.on_duty(i) && !self.guards[i].sees && self.guards[i].duty.stage == Stage::Told).collect();
                new.into_iter().for_each(|i| self.assign(i, Part::Exit));
            }
            let elsewhere = (known - self.team.told).len() > ELSEWHERE;
            let comes = who.iter().any(|&i| matches!(self.guards[i].duty.part, Part::Round | Part::Push));
            if lost < 0.3 && self.team.due < -PATIENCE && (elsewhere || !comes && self.team.due < -PATIENCE * 1.6) {
                self.team.told = known;
                if elsewhere {
                    self.call(lead, Bark::Shifts);
                }
                self.share_out(&who);
            }
            self.give_the_word(&who);
        }
        let over = lost > 2.5 && self.team.empty || lost > 8.8;
        if over && self.team.who.iter().any(|&i| self.on_duty(i)) {
            self.lose();
        }
    }

    /// Who does what.
    fn share_out(&mut self, who: &[usize]) {
        (self.team.due, self.team.empty) = (0., false);
        let told = self.team.told;
        let score = |i: usize| {
            let g = &self.guards[i];
            let line = visible(&self.w, g.head(), told + Y * 1.1);
            let role = match g.role {
                Role::Marksman => -9.,
                Role::Enforcer => 7.,
                _ => 0.,
            };
            role - 6. * g.sees as u8 as f32 - 4. * line as u8 as f32 - 3. * (g.duty.part == Part::Hold) as u8 as f32 + (g.b.p - told).len() * 0.2
        };
        let scores: Vec<(f32, usize)> = who.iter().map(|&i| (score(i), i)).collect();
        let hold = scores.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
        let mut rest: Vec<usize> = who.iter().copied().filter(|&i| i != hold).collect();
        // The one with the armour goes in first, and nobody with a long rifle does.
        let order = |i: usize| match self.guards[i].role {
            Role::Enforcer => -20.,
            Role::Marksman => 40.,
            _ => 0.,
        } + (self.guards[i].b.p - told).len();
        rest.sort_by(|&a, &b| order(a).total_cmp(&order(b)));
        self.assign(hold, Part::Hold);
        for (k, i) in rest.into_iter().enumerate() {
            self.assign(i, if k % 2 == 0 { Part::Round } else { Part::Exit });
        }
    }

    /// When those who come round are at their corners, somebody shouts, and then they come.
    fn give_the_word(&mut self, who: &[usize]) {
        let stage = |i: &usize| (self.guards[*i].duty.part == Part::Round).then_some(self.guards[*i].duty.stage);
        let ready: Vec<usize> = who.iter().copied().filter(|i| stage(i) == Some(Stage::Ready)).collect();
        let late = who.iter().any(|i| matches!(stage(i), Some(Stage::Told | Stage::Going)));
        let waited = ready.iter().map(|&i| self.guards[i].duty.since).fold(0., f32::max);
        if ready.is_empty() || waited < 0.45 || late && waited < TOGETHER {
            return;
        }
        let voice = self.holder().unwrap_or(ready[0]);
        if !self.free(voice) {
            return;
        }
        let known = (0..who.len()).map(|k| &self.guards[who[k]]).min_by(|a, b| a.lost.total_cmp(&b.lost)).map_or(self.team.told, |g| g.known);
        self.team.told = known;
        self.call(voice, Bark::Go);
        for i in ready {
            self.enters(i, Stage::Closing);
            self.guards[i].known = known;
        }
        // The other half of the signal: a shot at the corner behind which the player was.
        let g = &self.guards[voice];
        let at = known + Y * 1.1;
        if g.duty.part == Part::Hold && !g.sees && g.duty.stage == Stage::Ready && g.role.stats().range > (at - g.b.p).len() && !self.in_the_way(voice, at) {
            let (damage, pause) = (g.role.stats().damage, g.role.stats().pause);
            self.guards[voice].fire = pause;
            self.enemy_shot(voice, at, damage, false);
        }
    }

    /// Nobody there any more. From now on they search, and whoever is at a door stays a while.
    fn lose(&mut self) {
        let voice = self.holder().or(self.team.who.first().copied());
        let who = std::mem::take(&mut self.team.who);
        for (k, &i) in who.iter().enumerate() {
            let stays = self.guards[i].duty.part == Part::Exit && self.guards[i].duty.stage == Stage::Ready;
            let post = self.guards[i].duty.post;
            if Some(i) == voice {
                self.call(i, Bark::Lost);
            }
            self.think(i, Mind::Search);
            let g = &mut self.guards[i];
            (g.alert, g.hush) = (0.6, g.hush.max(3.));
            // One goes to the place itself, the others start with the rooms around it.
            g.checked = (k > 0) as usize;
            if stays {
                g.duty = Duty { part: Part::Exit, stage: Stage::Ready, said: true, post, ..Duty::default() };
            }
        }
    }
    fn disband(&mut self) {
        for i in std::mem::take(&mut self.team.who) {
            if self.guards[i].mind == Mind::Combat {
                self.guards[i].duty = Duty::default();
            }
        }
    }

    // --- the parts ----------------------------------------------------------

    /// Do what the plan says. False if there is no plan, or something more urgent: then
    /// ai.rs goes on with shooting, or with running after the player.
    pub fn play_part(&mut self, i: usize, dt: f32) -> bool {
        let g = &self.guards[i];
        let (part, stage, since, sees) = (g.duty.part, g.duty.stage, g.duty.since, g.sees);
        let close = (self.b.p - g.b.p).len();
        if sees && close < NEAR {
            return false;
        }
        let stats = g.role.stats();
        match part {
            Part::Free | Part::Watch | Part::Wake => false,
            Part::Hold => {
                if sees {
                    self.guards[i].path.clear();
                    return false;
                }
                let (known, near) = (g.known, (g.known - g.b.p).len() < 3.5);
                if (self.beat + i as u32).is_multiple_of(12) || stage == Stage::Told {
                    let line = near || visible(&self.w, g.head(), known + Y * 1.1);
                    self.guards[i].duty.stage = if line { Stage::Ready } else { Stage::Going };
                }
                // While the other one comes in from the side, he follows up. Of only two he does so as
                // soon as the player is out of sight, or it would be too easy to run away from them.
                let two = self.team.who.len() == 2 && self.team.lost > 0.6;
                let follows = !near && (two || self.team.who.iter().any(|&j| {
                    let d = &self.guards[j].duty;
                    d.part == Part::Round && d.stage == Stage::Closing && d.since > 0.6
                }));
                if self.guards[i].duty.stage == Stage::Ready && !follows {
                    self.aims_at(i, known, dt);
                } else if self.queues(i, dt) || !self.go(i, known, if two { stats.run * 0.85 } else { stats.walk * 1.9 }, dt) {
                } else {
                    self.guards[i].duty.stage = Stage::Ready;
                }
                true
            }
            Part::Round => match stage {
                Stage::Told => {
                    if self.guards[i].duty.said {
                        // The call is out. A moment later he goes.
                        if since > CALLED {
                            self.enters(i, Stage::Going);
                        }
                    } else if self.ways > 0 && self.free(self.holder().unwrap_or(i)) {
                        self.ways -= 1;
                        self.way_round(i);
                    }
                    !sees && self.aims_at(i, self.guards[i].known, dt)
                }
                Stage::Going => {
                    // In sight of the player he keeps running: that is what the others are for. But if
                    // he is the only one who still sees them, he is the one who has to shoot.
                    if sees && self.only_eyes(i) {
                        return false;
                    }
                    let post = self.guards[i].duty.post;
                    if !self.queues(i, dt) && self.go(i, post, stats.run, dt) || since > 9. {
                        self.enters(i, Stage::Ready);
                        self.signal(i, Sign::Halt, post, 1.4);
                        self.call(i, Bark::Hold);
                    }
                    true
                }
                Stage::Ready => {
                    if sees {
                        return false;
                    }
                    let known = self.guards[i].known;
                    self.halt(i, dt);
                    self.turn(i, known - self.guards[i].b.p, dt, 6.);
                    self.guards[i].motion.set(Act::Alert);
                    true
                }
                Stage::Closing => {
                    if sees {
                        return false;
                    }
                    if since < 0.35 {
                        self.halt(i, dt);
                        return true;
                    }
                    let rest = std::mem::take(&mut self.guards[i].duty.rest);
                    let known = self.guards[i].known;
                    if let Some(end) = rest.first().copied().filter(|p| (*p - known).len() < 2.) {
                        let g = &mut self.guards[i];
                        (g.path, g.goal, g.repath) = (rest, end, 0.7);
                    }
                    self.closes_in(i, stats.run, dt)
                }
            },
            Part::Push => {
                if stage == Stage::Told {
                    if !self.guards[i].duty.said && self.free(i) {
                        (self.guards[i].duty.said, self.guards[i].duty.since) = (true, 0.);
                        self.call(i, Bark::Push);
                    } else if self.guards[i].duty.said && since > CALLED + 0.4 {
                        self.enters(i, Stage::Closing);
                    }
                    return !sees && self.aims_at(i, self.guards[i].known, dt);
                }
                if sees {
                    return false;
                }
                self.closes_in(i, if self.guards[i].role == Role::Enforcer { stats.run } else { stats.walk * 2. }, dt)
            }
            Part::Exit => match stage {
                Stage::Told => {
                    if !self.guards[i].duty.said {
                        // One after the other, and the second one at the second door.
                        let first = self.team.who.iter().filter(|&&j| j < i && self.guards[j].duty.part == Part::Exit).count();
                        if since > 1. + 1.4 * first as f32 && self.ways > 0 && self.free(i) {
                            self.ways -= 1;
                            self.way_to_a_door(i);
                        }
                    } else if since > CALLED {
                        self.enters(i, Stage::Going);
                    }
                    !sees && self.aims_at(i, self.guards[i].known, dt)
                }
                Stage::Going | Stage::Closing => {
                    if sees && self.only_eyes(i) {
                        return false;
                    }
                    let post = self.guards[i].duty.post;
                    if !self.queues(i, dt) && self.go(i, post, stats.run, dt) || since > 9. {
                        self.enters(i, Stage::Ready);
                    }
                    true
                }
                Stage::Ready => !sees && self.aims_at(i, self.guards[i].known, dt),
            },
            Part::Back => match stage {
                Stage::Told => {
                    // "Man down!" comes first, if he has seen it.
                    let ready = since > 0.4 && self.free(i) || since > 1.5;
                    if ready {
                        self.call(i, Bark::Alone);
                        // And somebody answers: the radio is still there.
                        self.guards[i].report = 1.4;
                    }
                    if ready && self.ways > 0 {
                        self.ways -= 1;
                        self.way_back(i);
                        self.enters(i, Stage::Going);
                    }
                    !sees && self.aims_at(i, self.guards[i].known, dt)
                }
                Stage::Going | Stage::Closing => {
                    let post = self.guards[i].duty.post;
                    if self.go(i, post, stats.run, dt) || since > 9. {
                        self.enters(i, Stage::Ready);
                        self.told_by(i);
                    }
                    true
                }
                Stage::Ready => {
                    if since > WAITS {
                        self.guards[i].duty = Duty::default();
                    }
                    !sees && self.aims_at(i, self.guards[i].known, dt)
                }
            },
        }
    }
    /// Stand still with the weapon at a place. Always true.
    fn aims_at(&mut self, i: usize, at: V, dt: f32) -> bool {
        let to = at - self.guards[i].b.p;
        self.halt(i, dt);
        self.turn(i, to, dt, 7.);
        self.guards[i].motion.set(Act::Aim);
        self.guards[i].aim = 0.;
        true
    }
    /// The last bit, up to where the player was.
    fn closes_in(&mut self, i: usize, speed: f32, dt: f32) -> bool {
        let known = self.guards[i].known;
        if self.queues(i, dt) {
            return true;
        }
        let there = (known - self.guards[i].b.p).flat().len() < 1.6 && (known.1 - self.guards[i].b.p.1).abs() < 1.5;
        if there || self.go(i, known, speed, dt) {
            // He is through with it, which is not the same as never having had a part.
            self.guards[i].duty = Duty { stage: Stage::Closing, ..Duty::default() };
            self.team.empty = true;
        }
        true
    }
    /// Let whoever is closer to a door go through it first. Only as long as he moves, or two who
    /// are polite would stand there all night.
    fn queues(&mut self, i: usize, dt: f32) -> bool {
        let g = &self.guards[i];
        let here = g.b.p;
        let gate = gates().iter().find(|p| (p.1 - here.1).abs() < 1. && (**p - here).flat().len() < 2.4 && (**p - here).flat().dot(g.face) > 0.4);
        let Some(&gate) = gate else { return false };
        let mine = (gate - here).flat().len();
        let first = (0..self.guards.len()).any(|j| {
            let o = &self.guards[j];
            j != i && o.up() && !o.path.is_empty() && o.b.v.flat().len() > 0.6 && (o.b.p.1 - here.1).abs() < 1.
                && (o.b.p - gate).flat().len() < mine.min(1.5) && (o.b.p - here).flat().len() < 1.5
        });
        if first {
            self.halt(i, dt);
        }
        first
    }
    /// Is a colleague between this guard and what he aims at, or right behind it?
    pub fn in_the_way(&self, i: usize, at: V) -> bool {
        let from = self.guards[i].head();
        let to = at + (at - from).unit() * 1.5;
        !self.team.off && self.teams_up(i) && self.guards.iter().enumerate().any(|(j, o)| {
            let (gap, t) = beside(o.b.p, from, to);
            let high = from.1 + (to.1 - from.1) * t - o.b.p.1;
            j != i && o.up() && o.hostile() && o.turned <= 0. && t > 0.02 && gap < 0.45 && (-0.2..2.).contains(&high)
        })
    }
    /// Nobody else in the plan has the player in view.
    fn only_eyes(&self, i: usize) -> bool {
        self.team.who.iter().all(|&j| j == i || !self.guards[j].sees || !self.guards[j].up())
    }
    /// How long somebody in a plan waits between two shots, against somebody who fights alone.
    pub fn rhythm(&self, i: usize) -> f32 {
        match self.guards[i].duty.part {
            _ if self.team.off || !self.team.who.contains(&i) || self.team.who.len() < 2 => 1.,
            Part::Hold => STEADY,
            _ => HEEDFUL,
        }
    }

    // --- the ways -----------------------------------------------------------

    /// What no way of a plan leads through: the line of fire of whoever holds, doors
    /// that stay shut for him, crates and fire.
    fn keep_out(&self, i: usize) -> Vec<(V, f32)> {
        let told = self.team.told;
        let mut out = Vec::new();
        if let Some(h) = self.holder().filter(|h| *h != i) {
            let from = self.guards[h].b.p;
            let far = (told - from).flat().len();
            let n = ((far - 3.) / 1.4).max(0.) as i32;
            out.extend((1..=n).map(|k| (from + (told - from) * (k as f32 * 1.4 / far), LANE)));
        }
        let role = self.guards[i].role;
        out.extend(self.doors.iter().filter(|d| d.open < 0.5 && !Self::cleared(role, d.lock)).map(|d| (d.shut.p - Y * d.shut.h.1, 0.9)));
        out.extend(self.boxes.iter().filter(|c| c.v.len() < 0.2).map(|c| (c.p, 0.95)));
        if !self.fires.is_empty() {
            out.extend(self.flames());
        }
        out
    }
    fn way_round(&mut self, i: usize) {
        let here = self.guards[i].b.p;
        let told = self.team.told;
        let mut shun = self.keep_out(i);
        // The second one takes another way than the first.
        for &j in self.team.who.iter().filter(|&&j| j != i) {
            let d = &self.guards[j].duty;
            if d.part == Part::Round && d.said {
                shun.extend(walked(d.post, &d.rest.iter().rev().copied().collect::<Vec<_>>()).into_iter().map(|p| (p.0, 1.8)).chain([(d.post, 1.8)]).filter(|p| (p.0 - told).len() > 3.5));
            }
        }
        let from = self.holder().map_or(here, |h| self.guards[h].b.p);
        let nav = &level().nav;
        let front = |p: V| (p - told).flat().unit().dot((from - told).flat().unit());
        // First the shortest way that keeps out of the line of fire. In a building that is often
        // another door. If it ends in front of the same muzzle, then a place at the player's side,
        // or behind their back, comes first. One try in each step.
        let tried = self.guards[i].duty.rest.clone();
        let way = if tried.is_empty() {
            nav.path_within(here, told, &shun, DETOUR)
        } else {
            let mut all: Vec<V> = nav.beside(told, 6).into_iter()
                .filter(|q| (3.8..6.5).contains(&(*q - told).flat().len()) && front(*q) < ASIDE - 0.2 && tried.iter().all(|t| (*t - *q).len() > 2.5)).collect();
            let far = |q: &V| (*q - here).len();
            all.sort_by(|a, b| far(a).total_cmp(&far(b)));
            let side = all.into_iter().take(30).find(|q| nav.walkable(*q, told));
            let Some(side) = side.filter(|_| tried.len() < 4) else {
                // There is only one way in.
                let pushes = self.team.who.iter().any(|&j| self.guards[j].duty.part == Part::Push);
                return self.assign(i, if pushes { Part::Exit } else { Part::Push });
            };
            self.guards[i].duty.rest.push(side);
            // Not across the player on the way there.
            shun.push((told, 3.2));
            nav.path_within(here, side, &shun, DETOUR).map(|mut w| {
                w.push(told);
                w
            })
        };
        if tried.is_empty() {
            self.guards[i].duty.rest.push(told);
        }
        let points = way.as_ref().map_or(Vec::new(), |w| walked(here, w));
        // Where he comes from in the end, and where the player is held from.
        let last = points.iter().rev().find(|p| (p.0 - told).flat().len() > 3.5).map(|p| p.0);
        let Some(way) = way.filter(|_| last.is_some_and(|p| front(p) < ASIDE)) else { return };
        // The last corner before the player could see him, or eight metres before the end.
        let left = |k: usize| (points.len() - 1 - k) as f32 * 1.2;
        let hidden = |k: &usize| left(*k) > 2.5 && !visible(&self.w, points[*k].0 + Y * 1.45, told + Y * 1.1);
        let corner = (0..points.len()).rev().step_by(2).take(8).find(hidden);
        let corner = corner.unwrap_or_else(|| (0..points.len()).rev().find(|&k| left(k) > 7.).unwrap_or(0));
        let (post, next) = points[corner];
        let mut first: Vec<V> = way[..next].iter().copied().chain([post]).collect();
        let mut rest: Vec<V> = way[next..].to_vec();
        first.reverse();
        rest.reverse();
        // Which side is that for the one who shouts?
        let high = points.iter().map(|p| (p.0.1 - told.1).abs()).fold(0., f32::max);
        let ahead = (told - from).flat().unit();
        let right = points.iter().map(|p| (p.0 - from).dot(V(-ahead.2, 0., ahead.0))).sum::<f32>();
        let bark = if high > 2.4 { Bark::Stairs } else if right > 0. { Bark::Right } else { Bark::Left };
        let g = &mut self.guards[i];
        (g.path, g.goal, g.repath) = (first, post, 0.7);
        (g.duty.post, g.duty.rest, g.duty.said, g.duty.since) = (post, rest, true, 0.);
        let voice = self.holder().unwrap_or(i);
        let half = points[points.len() / 2].0;
        self.call(voice, bark);
        self.signal(voice, Sign::Point, half + Y * 1.3, 1.1);
    }

    fn way_to_a_door(&mut self, i: usize) {
        let here = self.guards[i].b.p;
        let told = self.team.told;
        let nav = &level().nav;
        let from = self.holder().map_or(here, |h| self.guards[h].b.p);
        let back = (from - told).flat().unit();
        let taken: Vec<V> = self.team.who.iter().filter(|&&j| j != i && self.guards[j].duty.part == Part::Exit && self.guards[j].duty.said).map(|&j| self.guards[j].duty.post).collect();
        let refused = self.guards[i].duty.rest.clone();
        let score = |p: &V| {
            let behind = (*p - told).flat().unit().dot(back).max(0.);
            (*p - here).len() + 0.6 * (*p - told).len() + 9. * behind
        };
        let gate = gates().iter()
            .filter(|p| (DOORS.0..DOORS.1).contains(&(**p - told).flat().len()) && (p.1 - told.1).abs() < 3. && (**p - here).len() < 24.)
            .filter(|p| refused.iter().all(|r| (*r - **p).len() > 0.5))
            .filter(|p| taken.iter().all(|t| (*t - **p).len() > 5.) && nav.connected(**p, told))
            .min_by(|a, b| score(a).total_cmp(&score(b)));
        // Beside it and not in it, so that colleagues get through, and with the opening in view.
        let post = gate.and_then(|gate| {
            let at = |q: &V| (*q - *gate).flat().len();
            nav.beside(*gate, 3).into_iter().filter(|q| (1.5..3.4).contains(&at(q)) && nav.walkable(*q, *gate) && (*q - told).flat().len() > 3.)
                .min_by(|a, b| ((*a - here).len() + at(a)).total_cmp(&((*b - here).len() + at(b))))
        });
        let mut shun = self.keep_out(i);
        shun.push((told, 3.5));
        let way = post.and_then(|post| nav.path_within(here, post, &shun, DETOUR));
        let (Some(post), Some(mut way)) = (post, way) else {
            if let Some(gate) = gate.filter(|_| refused.len() < 2) {
                // The next one, in the next step.
                self.guards[i].duty.rest.push(*gate);
                return;
            }
            // No door worth it: a second pair of eyes on the same place.
            return self.assign(i, Part::Hold);
        };
        way.reverse();
        let g = &mut self.guards[i];
        (g.path, g.goal, g.repath) = (way, post, 0.7);
        (g.duty.post, g.duty.said, g.duty.since) = (post, true, 0.);
        g.duty.rest.clear();
        self.call(i, Bark::Exit);
    }

    /// To the next colleague who does not know yet, or else behind something.
    fn way_back(&mut self, i: usize) {
        let g = &self.guards[i];
        let (here, known) = (g.b.p, g.known);
        let nav = &level().nav;
        // Not past the player.
        let open = |p: V| beside(known, here, p).0 > 2.5;
        let friend = (0..self.guards.len())
            .filter(|&j| j != i && self.teams_up(j) && nav.connected(self.guards[j].b.p, here))
            .map(|j| self.guards[j].b.p)
            .filter(|p| (*p - here).len() < 35. && (p.1 - here.1).abs() < 6. && open(*p))
            .min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len()));
        let post = friend.or_else(|| {
            let ring = nav.ring(here, 4., 13., 20.);
            let step = (ring.len() / 14).max(1);
            ring.into_iter().step_by(step).filter(|p| open(*p) && !visible(&self.w, known + Y * 1.4, *p + Y * 1.2))
                .max_by(|a, b| (*a - known).len().total_cmp(&(*b - known).len()))
        });
        self.guards[i].duty.post = post.unwrap_or(here);
        self.guards[i].path.clear();
        self.guards[i].repath = 0.;
    }
    /// Whoever comes running from a lost fight tells everybody he meets.
    fn told_by(&mut self, i: usize) {
        let (here, known) = (self.guards[i].b.p, self.guards[i].known);
        for j in 0..self.guards.len() {
            let g = &self.guards[j];
            if j != i && self.teams_up(j) && (g.b.p - here).len() < 8. && matches!(g.mind, Mind::Routine | Mind::Suspicious | Mind::Errand) {
                self.think(j, Mind::Investigate);
                self.guards[j].known = known;
            }
        }
    }

    // --- the search ---------------------------------------------------------

    /// Those who search keep in touch.
    fn company(&mut self) {
        let hunts = |g: &Self, i: usize| g.guards[i].mind == Mind::Search && g.teams_up(i);
        let who: Vec<usize> = (0..self.guards.len()).filter(|&i| hunts(self, i)).collect();
        if who.is_empty() {
            (self.team.pals, self.team.ask, self.team.roll) = (Vec::new(), None, ROLL * 0.6);
            return;
        }
        let near = |g: &Self, p: V| who.iter().any(|&j| (g.guards[j].b.p - p).len() < 26.);
        for &i in &who {
            let at = self.guards[i].b.p;
            match self.team.pals.iter_mut().find(|p| p.0 == i) {
                Some(p) => p.1 = at,
                None => self.team.pals.push((i, at)),
            }
        }
        // Whoever went back to work or was found is missed by nobody.
        let mut pals = std::mem::take(&mut self.team.pals);
        pals.retain(|&(i, at)| near(self, at) && (hunts(self, i) || !self.guards[i].up() && !self.guards[i].found));
        self.team.pals = pals;
        let Some((caller, t)) = self.team.ask else {
            if self.team.roll <= 0. && self.team.pals.len() > 1 {
                self.team.roll = ROLL;
                // Somebody who has not just said something else.
                let free: Vec<usize> = who.iter().copied().filter(|&i| self.guards[i].hush < 1.).collect();
                let Some(&caller) = free.get((self.beat / 1200) as usize % free.len().max(1)) else {
                    self.team.roll = 0.5;
                    return;
                };
                self.team.ask = Some((caller, 0.));
                self.call(caller, Bark::Call);
            }
            return;
        };
        if !hunts(self, caller) {
            // Now somebody else has to wonder.
            self.team.ask = None;
            self.team.roll = self.team.roll.min(3.);
            return;
        }
        // Two of them answer, one after the other.
        let step = 0.1;
        for (k, when) in [1.7, 2.7].into_iter().enumerate() {
            if t >= when && t < when + step {
                if let Some(&(j, _)) = self.team.pals.iter().filter(|p| p.0 != caller && hunts(self, p.0)).nth(k) {
                    self.call(j, Bark::Here);
                }
            }
        }
        if t > SILENCE {
            self.team.ask = None;
            let missing = self.team.pals.iter().copied().find(|p| !self.guards[p.0].up());
            if let Some((j, at)) = missing {
                self.team.pals.retain(|p| p.0 != j);
                self.guards[j].missed = true;
                self.call(caller, Bark::Silent);
                self.signal(caller, Sign::Point, at + Y, 1.2);
                let g = &mut self.guards[caller];
                (g.known, g.checked, g.since, g.wait, g.repath) = (at, 0, 3., 0., 0.);
                g.path.clear();
                g.duty.part = Part::Free;
            }
        }
    }
    /// Where the others are looking already.
    pub fn sought(&self, i: usize) -> Vec<V> {
        let here = self.guards[i].b.p;
        let partner = self.partnered(i);
        (0..self.guards.len()).filter(|&j| j != i && (partner == Some(j) || !self.team.off && self.teams_up(j) && self.guards[j].mind == Mind::Search && (self.guards[j].b.p - here).len() < 26.)).map(|j| self.guards[j].goal).collect()
    }
    /// Before the next place of a search: something to do for a colleague? True if so.
    pub fn helps(&mut self, i: usize, dt: f32) -> bool {
        if self.team.off || !self.teams_up(i) {
            return false;
        }
        let d = &self.guards[i].duty;
        if d.part == Part::Exit {
            if d.since > STAYS {
                self.guards[i].duty.part = Part::Free;
                return false;
            }
            return self.aims_at(i, self.guards[i].known, dt);
        }
        self.wakes(i, dt)
    }
    /// Kneel beside a colleague who sleeps, until he is awake.
    fn wakes(&mut self, i: usize, dt: f32) -> bool {
        let here = self.guards[i].b.p;
        let busy = self.guards[i].duty.part == Part::Wake;
        if !busy && !(self.beat + i as u32).is_multiple_of(20) {
            return false;
        }
        let sleeper = (0..self.guards.len()).find(|&j| {
            let g = &self.guards[j];
            let way = g.b.p - here;
            g.sleep && g.hp > 0 && !g.machine() && g.hostile() && g.role != Role::Hunter && self.carry != Some(j) && way.flat().len() < FINDS && way.1.abs() < 1.
                && (busy || visible(&self.w, self.guards[i].head(), g.b.p + Y * 0.4) && level().nav.connected(here, g.b.p))
                // One is enough.
                && !(0..self.guards.len()).any(|k| k != i && self.guards[k].up() && self.guards[k].duty.part == Part::Wake && (self.guards[k].duty.post - g.b.p).len() < 1.5)
        });
        let Some(j) = sleeper else {
            if busy {
                self.guards[i].duty = Duty::default();
            }
            return false;
        };
        let at = self.guards[j].b.p;
        if !busy {
            self.guards[i].path.clear();
            self.guards[i].repath = 0.;
            self.guards[i].duty = Duty { part: Part::Wake, post: at, ..Duty::default() };
        }
        let d = &self.guards[i].duty;
        if d.stage == Stage::Told {
            let near = (at - here).flat().len() < 1.05;
            if !near && d.since < 4. && !self.go(i, at, self.guards[i].role.stats().walk * 1.6, dt) {
                return true;
            }
            self.enters(i, Stage::Ready);
            self.call(i, Bark::Wake);
        }
        self.halt(i, dt);
        self.turn(i, at - here, dt, 6.);
        self.guards[i].motion.set(Act::Alert);
        if self.guards[i].duty.since > SHAKE {
            self.guards[i].duty = Duty::default();
            self.wake_up(j, here);
        }
        true
    }

    /// Two who search together, and the next place of `j` is behind a door: `i` says so, goes to
    /// the door and stays there. True while that lasts. Called at the start of his cover and
    /// as long as it goes on.
    pub fn doorway(&mut self, i: usize, j: usize, dt: f32) -> bool {
        if self.team.off || !self.teams_up(i) {
            return false;
        }
        let here = self.guards[i].b.p;
        if self.guards[i].duty.part != Part::Watch {
            if self.guards[i].cover > 0. || self.guards[j].path.is_empty() {
                return false;
            }
            let o = &self.guards[j];
            let mut line = vec![o.b.p];
            line.extend(o.path.iter().rev());
            let near = |p: V| line.windows(2).any(|l| beside(p, l[0], l[1]).0 < 1.);
            let gate = gates().iter().copied().filter(|p| (p.1 - here.1).abs() < 0.6 && (*p - here).flat().len() < 11. && (*p - o.b.p).flat().len() > 0.7 && near(*p))
                .min_by(|a, b| (*a - o.b.p).len().total_cmp(&(*b - o.b.p).len()));
            let goal = o.path[0];
            let Some(gate) = gate else {
                // The same room. A hand is enough.
                self.signal(i, Sign::Point, goal + Y * 1.2, 1.);
                return false;
            };
            let nav = &level().nav;
            let post = nav.beside(gate, 3).into_iter()
                .filter(|q| (1.4..3.2).contains(&(*q - gate).flat().len()) && !near(*q) && nav.walkable(*q, gate))
                .min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len())).unwrap_or(here);
            self.guards[i].duty = Duty { part: Part::Watch, post, rest: vec![gate], ..Duty::default() };
            self.signal(i, Sign::Point, gate + Y * 1.2, 1.1);
            self.call(i, Bark::Room);
        }
        let d = &self.guards[i].duty;
        let gate = d.rest.first().copied().unwrap_or(here);
        if d.since > DOORWAY || d.since > 1.5 && self.guards[j].path.is_empty() {
            let g = &mut self.guards[i];
            g.duty = Duty::default();
            g.path.clear();
            // Not for the same leg again.
            g.cover = 99.;
            return false;
        }
        let post = d.post;
        let there = (post - here).flat().len() < 0.5;
        if d.since < 0.5 || there || self.go(i, post, self.guards[i].role.stats().walk * 1.5, dt) {
            self.halt(i, dt);
            self.turn(i, gate - here, dt, 5.);
            self.guards[i].motion.set(Act::Alert);
        }
        true
    }

    // --- how it looks -------------------------------------------------------

    /// What a part asks of the body, over what the mind does (drill.rs). Only for the eye.
    pub fn posture(&self, i: usize, w: &mut drill::Wits) {
        let g = &self.guards[i];
        let d = &g.duty;
        let head = g.head();
        let still = d.stage == Stage::Ready;
        match d.part {
            Part::Hold | Part::Exit | Part::Back if still && !g.sees => {
                // Not a look here and there: the muzzle is where the player will come out.
                (w.mood, w.look, w.keen, w.scan) = (drill::Mood::Fight, Some(g.known + Y * 1.2 - head), 1., false);
            }
            Part::Round if still && !g.sees => {
                (w.mood, w.look, w.keen, w.scan) = (drill::Mood::Seek, Some(g.known + Y * 1.2 - head), 1., false);
            }
            Part::Wake if still => {
                (w.mood, w.look, w.keen, w.scan) = (drill::Mood::Calm, Some(d.post - head), 1., false);
                w.kneel = 1.;
                w.sign = Some((Sign::Point, d.post + Y * 0.25 - head));
            }
            _ => {}
        }
        if d.shown > 0. {
            w.sign = Some((d.sign, d.toward - head));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_doors_and_stairs_on_every_storey() {
        let all = gates();
        for (floor, name) in [(0.3, "lobby"), (5., "offices"), (10., "labs"), (15., "archive"), (20., "gardens"), (25., "penthouse")] {
            let here: Vec<V> = all.iter().copied().filter(|p| (p.1 - floor).abs() < 0.4 && p.2 < -33. && p.0.abs() < 21.).collect();
            println!("{name}: {here:.0?}");
            assert!(here.len() >= 4, "{name}: {here:?}");
        }
        assert!(all.len() < 260, "{}", all.len());
    }

    const DT: f32 = 1. / 120.;
    fn parts(g: &Game) -> Vec<Part> {
        g.team.who.iter().map(|&i| g.guards[i].duty.part).collect()
    }
    /// Everybody knows where the player is, who stands still and cannot die.
    fn alarm(place: usize, n: usize, seed: u32) -> (Game, Vec<usize>) {
        let mut g = crate::duel::meeting(place, n, seed);
        g.team.off = false;
        g.cheats.god = true;
        let who: Vec<usize> = (1..g.guards.len()).filter(|&i| g.guards[i].b.p.1 > -20.).collect();
        let at = g.b.p;
        for &i in &who {
            g.think(i, Mind::Combat);
            (g.guards[i].alert, g.guards[i].known, g.guards[i].lost) = (1., at, 0.);
        }
        (g, who)
    }
    fn step(g: &mut Game) -> Vec<Bark> {
        g.tick(DT, &[0; 512]);
        std::mem::take(&mut g.sounds).into_iter().filter_map(|c| if let Cue::Bark(_, b) = c { Some(b) } else { None }).collect()
    }

    /// In every kind of place, for many beginnings: one holds, whoever comes round was announced
    /// and waits for the shout, and nobody shoots through a colleague.
    #[test]
    fn a_fight_is_shared_out_and_every_part_is_called_out_first() {
        let (mut fights, mut held, mut round, mut doors, mut pushed, mut words) = (0, 0, 0, 0, 0, 0);
        for place in 0..8 {
            for seed in 0..2 {
                let (mut g, who) = alarm(place, 3, seed);
                fights += 1;
                let mut seen: Vec<Part> = Vec::new();
                let (mut side, mut go, mut home) = (false, false, vec![O; g.guards.len()]);
                for k in 0..12 * 120 {
                    if k == 120 {
                        g.cloak = 99.;
                    }
                    let bolts = g.bolts.len();
                    let barks = step(&mut g);
                    side |= barks.iter().any(|b| matches!(b, Bark::Left | Bark::Right | Bark::Stairs));
                    go |= barks.contains(&Bark::Go);
                    for b in g.bolts.iter().skip(bolts).filter(|b| !b.friendly) {
                        let shot = |j: &usize| *j != b.owner && g.guards[*j].up() && beside(g.guards[*j].b.p, b.p, g.b.p) < (0.3, 0.98) && beside(g.guards[*j].b.p, b.p, g.b.p).1 > 0.05;
                        let hit = who.iter().find(|j| shot(j) && (g.guards[**j].b.p.1 - b.p.1).abs() < 1.7);
                        assert!(hit.is_none(), "place {place} seed {seed}: {} shoots through {hit:?}", b.owner);
                    }
                    for &i in &who {
                        let d = &g.guards[i].duty;
                        if !seen.contains(&d.part) {
                            seen.push(d.part);
                        }
                        if d.part == Part::Round && d.stage == Stage::Told {
                            home[i] = g.guards[i].b.p;
                        }
                        if d.part == Part::Round && d.stage == Stage::Going {
                            assert!(side, "place {place} seed {seed}: {i} sets off without a word");
                        }
                        if d.part == Part::Round && d.stage == Stage::Closing {
                            assert!(go, "place {place} seed {seed}: {i} comes in without a word");
                        }
                    }
                }
                if !seen.contains(&Part::Hold) {
                    println!("place {place} seed {seed}: no plan");
                }
                held += seen.contains(&Part::Hold) as i32;
                round += side as i32;
                doors += seen.contains(&Part::Exit) as i32;
                pushed += seen.contains(&Part::Push) as i32;
                words += go as i32;
                assert!(who.iter().all(|&i| g.guards[i].mind != Mind::Combat || g.guards[i].sees), "place {place} seed {seed}: they fight on against nobody");
            }
        }
        println!("{fights} fights: held {held}, round {round}, doors {doors}, pushed {pushed}, shouts {words}");
        assert!(held == fights && round * 2 > fights && doors * 2 > fights, "{fights} fights: held {held}, round {round}, doors {doors}, pushed {pushed}, shouts {words}");
    }

    #[test]
    fn when_the_one_who_holds_falls_somebody_else_does_it() {
        let (mut g, who) = alarm(0, 3, 1);
        (0..240).for_each(|_| drop(step(&mut g)));
        let holder = g.holder().expect("nobody holds");
        g.strike(holder, 99, O, false);
        (0..180).for_each(|_| drop(step(&mut g)));
        let next = g.holder().expect("nobody took over");
        assert!(next != holder && who.contains(&next) && parts(&g).len() == 2, "{:?}", parts(&g));
    }

    #[test]
    fn whoever_is_left_alone_calls_for_help_and_does_not_come_closer() {
        for seed in 0..6 {
            let (mut g, who) = alarm(1, 2, seed);
            (0..200).for_each(|_| drop(step(&mut g)));
            g.cloak = 99.;
            let known = g.guards[who[1]].known;
            let before_team = g.team.who.clone();
            g.strike(who[0], 99, O, false);
            let before = (g.guards[who[1]].b.p - known).len();
            let (mut called, mut nearest) = (false, 99f32);
            for _ in 0..4 * 120 {
                called |= step(&mut g).contains(&Bark::Alone);
                nearest = nearest.min((g.guards[who[1]].b.p - known).len());
            }
            assert!(called, "seed {seed}: {:?} {:?} team {:?}", g.guards[who[1]].mind, g.guards[who[1]].duty.part, before_team);
            assert!(nearest > before.min(4.) - 1., "seed {seed}: from {before} to {nearest}");
            assert!(g.alarm > 0., "seed {seed}: nobody has heard him");
        }
    }

    #[test]
    fn one_guard_alone_fights_as_ever() {
        let (mut g, who) = alarm(0, 1, 3);
        for _ in 0..5 * 120 {
            step(&mut g);
            assert_eq!(g.guards[who[0]].duty.part, Part::Free);
        }
    }

    /// The plan is for the place where the player was seen, wherever they are by now.
    #[test]
    fn nobody_knows_where_the_player_went_after_a_blackout() {
        let (mut g, who) = alarm(0, 3, 2);
        (0..60).for_each(|_| drop(step(&mut g)));
        g.cloak = 99.;
        let was = g.guards[who[0]].known;
        g.b = body(V(0., 0.02, 8.));
        for _ in 0..6 * 120 {
            step(&mut g);
            for &i in who.iter().filter(|&&i| g.guards[i].mind == Mind::Combat) {
                assert!((g.guards[i].known - was).len() < 3., "{:?}", g.guards[i].known);
            }
        }
    }

    /// Two who search, and a third who was put to sleep a room away.
    #[test]
    fn a_missing_answer_is_noticed_and_the_sleeper_is_woken_up_on_ones_knees() {
        let (mut g, who) = alarm(0, 3, 4);
        g.toggle_unseen();
        for &i in &who {
            g.guards[i].known = V(0., 0.3, -42.);
            g.think(i, Mind::Search);
            g.guards[i].checked = 1;
        }
        (0..60).for_each(|_| drop(step(&mut g)));
        g.guards[who[1]].sleep = true;
        let (mut barks, mut knelt) = (Vec::new(), 0.);
        for _ in 0..60 * 120 {
            barks.extend(step(&mut g));
            let waking = who.iter().any(|&i| g.guards[i].duty.part == Part::Wake && g.guards[i].duty.stage == Stage::Ready);
            knelt += waking as u8 as f32 * DT;
            if g.guards[who[1]].up() {
                break;
            }
        }
        assert!(g.guards[who[1]].up(), "nobody woke him: {barks:?}");
        assert!(barks.contains(&Bark::Call) || barks.contains(&Bark::BodyFound), "{barks:?}");
        assert!((SHAKE - 0.3..SHAKE + 0.5).contains(&knelt), "{knelt} s on his knees");
    }

    #[test]
    fn of_two_who_search_one_stays_at_the_door_while_the_other_goes_in() {
        let (mut said, mut stood) = (0, 0);
        for place in 0..5 {
            let (mut g, who) = alarm(place, 2, 1);
            g.toggle_unseen();
            let here = g.b.p;
            for &i in &who {
                let to = level().nav.ring(here, 0., 4., 6.)[i % 5];
                (g.guards[i].b, g.guards[i].known) = (body(to + Y * 0.02), here);
                g.think(i, Mind::Search);
                g.guards[i].checked = 1;
            }
            for _ in 0..35 * 120 {
                said += step(&mut g).contains(&Bark::Room) as i32;
                stood += who.iter().any(|&i| g.guards[i].duty.part == Part::Watch && g.guards[i].b.v.len() < 0.2) as i32;
            }
            assert!(who.iter().all(|&i| g.guards[i].duty.since < 60.));
        }
        println!("{said} times, {} s at doors", stood as f32 * DT);
        assert!(said >= 2 && stood > 2 * 120, "{said} times, {stood} steps at doors");
    }
}

//! People talking: conversations to overhear, Wren on the radio, and what
//! sleeping people remember.
//!
//! All lines are in `assets/script.txt`, which explains its own format. The sound
//! for each line is in the sound bank under the name of its section and number,
//! and a line lasts exactly as long as its recording.
//!
//! None of this is needed to finish the mission, but all of it helps: people who
//! are busy talking look at each other and not at the door, conversations give
//! away where things are, and so do the memories of somebody put to sleep. The
//! dead remember nothing.
use super::*;
use crate::level::homes;
use std::sync::OnceLock;

/// How close the player must be to follow a conversation.
const EARSHOT: f32 = 15.;
/// Seconds a revealed thing stays marked.
const RECALL: f32 = 45.;

data! {
    /// Something a conversation or a memory can give away.
    enum Secret {
        Voss, Generator, Breaker, Vent, Card, Pass, Evidence, Shard, Supplies, Credits, Note, Ledger,
    }
}
impl Secret {
    /// Name on the marker.
    pub fn label(self) -> &'static str {
        match self {
            Self::Voss => "VOSS",
            Self::Generator => "GENERATOR",
            Self::Breaker => "BREAKER",
            Self::Vent => "LOOSE GRILLE",
            Self::Card => "STAFF CARD",
            Self::Pass => "APPOINTMENT CARD",
            Self::Evidence => "EVIDENCE",
            Self::Shard => "SHARD",
            Self::Supplies => "SUPPLIES",
            Self::Credits => "CREDITS",
            Self::Note => "DOCUMENT",
            Self::Ledger => "RENT LEDGER",
        }
    }
}
data! {
    /// A thing marked for the player, and for how long.
    struct Hint { what: Secret, p: V, left: f32 }
}
data! {
    /// A conversation in progress. `cast` holds the people in the order in which
    /// the script names them.
    struct Chat { scene: usize, line: usize, left: f32, cast: Vec<usize> }
}

/// One spoken line.
pub struct Line {
    /// Which of the scene's people says it.
    who: usize,
    /// Its recording in the sound bank.
    clip: &'static str,
    /// Subtitle, with the name of the speaker in front.
    text: String,
    /// Seconds.
    time: f32,
}
/// Who can play a part: a role, and man or woman where that matters. Voices
/// without a body (Wren, memories) have no role.
type Part = (Option<Role>, Option<bool>);
pub struct Scene {
    name: &'static str,
    /// Middle and radius. Scenes without a place happen wherever people meet.
    place: Option<(V, f32)>,
    cast: Vec<Part>,
    pub lines: Vec<Line>,
    shows: Option<Secret>,
}

/// The whole script, read once.
pub fn script() -> &'static [Scene] {
    static SCRIPT: OnceLock<Vec<Scene>> = OnceLock::new();
    SCRIPT.get_or_init(|| read(include_str!("../assets/script.txt")))
}
fn bad<T>(line: &str) -> T {
    panic!("script.txt: {line}")
}
/// Mistakes in the script end the program with the line in question. The tests
/// read it too, so they never reach a player.
fn read(text: &'static str) -> Vec<Scene> {
    let mut out: Vec<Scene> = Vec::new();
    let mut names: Vec<Option<String>> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with("voice ") {
            continue;
        }
        if let Some((name, place)) = line.strip_prefix('[').and_then(|l| l.split_once(']')) {
            let n: Vec<f32> = place.split([' ', '/']).filter_map(|n| n.parse().ok()).collect();
            let place = n.get(3).map(|r| (V(n[0], n[1], n[2]), *r));
            names.clear();
            out.push(Scene { name, place, cast: Vec::new(), lines: Vec::new(), shows: None });
            continue;
        }
        let s = out.last_mut().unwrap_or_else(|| bad(line));
        if let Some(what) = line.strip_prefix("shows ") {
            s.shows = Secret::ALL.iter().copied().find(|k| format!("{k:?}") == what);
            s.shows.unwrap_or_else(|| bad(line));
        } else if line[1..].starts_with(" = ") {
            let mut words = line[4..].splitn(3, ' ');
            let role = words.next().unwrap_or_else(|| bad(line));
            // What the subtitle calls them, where the role is not good enough.
            names.push(words.nth(1).map(str::to_uppercase));
            let (role, body) = role.split_once('/').unwrap_or((role, ""));
            let woman = match body {
                "f" => Some(true),
                "m" => Some(false),
                _ => None,
            };
            s.cast.push((Role::ALL.iter().copied().find(|r| format!("{r:?}") == role), woman));
        } else {
            let who = (line.as_bytes()[0] - b'a') as usize;
            let clip = format!("{}_{}", s.name.replace('.', "_"), s.lines.len());
            let clip: &'static str = clip.leak();
            let name = match s.cast[who].0 {
                _ if names[who].is_some() => names[who].clone().unwrap(),
                Some(role) => format!("{role:?}"),
                None if s.name.starts_with("call") => "Wren".into(),
                None if s.name.starts_with("echo") => "Memory".into(),
                None => "Voss Neural".into(),
            };
            s.lines.push(Line {
                who,
                clip,
                text: format!("{}: {}", name.to_uppercase(), &line[3..]),
                time: audio::length(clip),
            });
        }
    }
    out
}
pub fn scene(name: &str) -> usize {
    script().iter().position(|s| s.name == name).unwrap_or_else(|| panic!("no scene {name}"))
}
/// The same choice of bodies as in `actor.rs`.
pub fn woman(look: Look) -> bool {
    match look {
        Look::Executive(n) | Look::Scientist(n) => n % 2 == 1,
        Look::Civilian(n) => n % 3 == 1,
        Look::Subject(_) => true,
        _ => false,
    }
}

impl Game {
    /// Let Wren believe she has said everything, for tests and pictures.
    pub fn no_radio(&mut self) {
        self.on_air = None;
        self.told.extend((0..script().len()).filter(|&n| !script()[n].name.starts_with("talk")));
    }
    /// Everything in this file, once per tick. `delta` is the time that passes in
    /// the world, `dt` the time that passes for the player.
    pub fn chatter(&mut self, dt: f32, delta: f32) {
        self.radio(dt);
        self.converse(delta);
        // Marked things stay marked until they are taken, switched off or old.
        let mut hints = std::mem::take(&mut self.hints);
        hints.retain_mut(|h| {
            h.left -= dt;
            let still = self.nearest(h.what, h.p).filter(|p| h.what == Secret::Voss || (*p - h.p).len() < 0.1);
            h.p = still.unwrap_or(h.p);
            h.left > 0. && still.is_some()
        });
        self.hints = hints;
    }

    /// Say one line of the script at a place, or right at the player's ear.
    fn say_line(&mut self, scene: usize, line: usize, at: Option<V>) -> f32 {
        let l = &script()[scene].lines[line];
        self.sounds.push(Cue::Say(at, l.clip));
        self.speech.push((at.unwrap_or(self.b.p), l.text.clone(), l.time + 0.4));
        l.time
    }
    /// Break off a line, in sound and in writing.
    fn cut_line(&mut self, scene: usize, line: usize) {
        let l = &script()[scene].lines[line];
        self.sounds.push(Cue::Hush(l.clip));
        self.speech.retain(|s| s.1 != l.text);
    }

    // --- conversations ----------------------------------------------------

    /// Nothing on this character's mind but the job.
    pub fn at_ease(&self, i: usize) -> bool {
        let g = &self.guards[i];
        g.up() && g.mind == Mind::Routine && g.stun <= 0. && g.turned <= 0. && g.alert < 0.3 && !g.freed
    }
    /// Who this character is talking to, and whether it is their turn to speak.
    /// People who talk to themselves are their own partner.
    pub fn partner(&self, i: usize) -> Option<(usize, bool)> {
        let chat = self.chat.as_ref()?;
        let me = chat.cast.iter().position(|&j| j == i)?;
        let who = script()[chat.scene].lines[chat.line].who;
        let other = chat.cast.iter().copied().find(|&j| j != i).unwrap_or(i);
        Some((other, who == me))
    }

    /// Is somebody speaking to the player?
    pub fn addressed(&self) -> bool {
        self.chat.as_ref().is_some_and(|c| script()[c.scene].name.starts_with("guest"))
    }

    fn converse(&mut self, delta: f32) {
        let Some(mut chat) = self.chat.take() else {
            self.lull -= delta;
            if self.lull <= 0. && self.on_air.is_none() && self.beat.is_multiple_of(30) {
                self.chat = self.meet();
                if let Some(c) = self.chat.clone() {
                    self.next_line(c);
                }
            }
            return;
        };
        let s = &script()[chat.scene];
        let first = self.guards[chat.cast[0]].b.p;
        // Somebody who shouts "fire" is anything but at ease.
        let shout = s.name.starts_with("aside");
        let together = chat.cast.iter().all(|&i| {
            (if shout { self.guards[i].up() } else { self.at_ease(i) }) && (self.guards[i].b.p - first).len() < 12.
        });
        if !together {
            // Somebody fell, left, or noticed something.
            self.cut_line(chat.scene, chat.line);
            // The rest can be heard later, unless most of it was said.
            if chat.line * 2 >= s.lines.len() {
                self.told.push(chat.scene);
            }
            self.lull = 8.;
            return;
        }
        chat.left -= delta;
        // Of these scenes, one line at a time is enough (guest.rs).
        let single = matches!(s.name, "guest.passing" | "guest.odd" | "guest.astray" | "aside.car" | "aside.blaze" | "aside.smoke");
        if chat.left > 0. {
            self.chat = Some(chat);
        } else if single {
            self.lull = self.lull.max(2.);
        } else if chat.line + 1 < s.lines.len() {
            chat.line += 1;
            self.next_line(chat);
        } else {
            self.told.push(chat.scene);
            self.lull = 14.;
            // Only somebody who listened learns anything from it.
            if (first - self.b.p).len() < EARSHOT + 4. {
                if let Some(what) = s.shows {
                    self.reveal(what, first);
                }
            }
        }
    }
    pub fn next_line(&mut self, mut chat: Chat) {
        let who = chat.cast[script()[chat.scene].lines[chat.line].who];
        let head = self.guards[who].head();
        chat.left = self.say_line(chat.scene, chat.line, Some(head)) + 0.45;
        self.chat = Some(chat);
    }
    /// Look for people within earshot who have something left to say.
    fn meet(&self) -> Option<Chat> {
        if self.alarm > 0. {
            return None;
        }
        let ear = self.ear();
        let near: Vec<usize> = (0..self.guards.len())
            .filter(|&i| {
                let to = self.guards[i].head() - ear;
                to.len() < EARSHOT && to.1.abs() < 4. && self.at_ease(i) && self.carry != Some(i)
            })
            .collect();
        if near.is_empty() {
            return None;
        }
        let plays = |i: usize, (role, body): Part, place: Option<(V, f32)>| {
            let g = &self.guards[i];
            Some(g.role) == role
                && body.is_none_or(|b| b == woman(g.look))
                && place.is_none_or(|(p, r)| (g.b.p - p).len() < r)
        };
        for (n, s) in script().iter().enumerate() {
            if !s.name.starts_with("talk") || self.told.contains(&n) {
                continue;
            }
            for &a in near.iter().filter(|&&i| plays(i, s.cast[0], s.place)) {
                let cast = match s.cast.get(1) {
                    None => vec![a],
                    Some(part) => {
                        // Without a fixed place, people have to pass close by.
                        let reach = if s.place.is_some() { 12. } else { 3.6 };
                        let apart = |j: usize| (self.guards[j].b.p - self.guards[a].b.p).len();
                        let b = near
                            .iter()
                            .copied()
                            .filter(|&j| j != a && plays(j, *part, s.place) && apart(j) < reach)
                            .min_by(|i, j| apart(*i).total_cmp(&apart(*j)));
                        match b {
                            Some(b) => vec![a, b],
                            None => continue,
                        }
                    }
                };
                // Through one wall is fine, through a ceiling is not.
                if self.muffle(ear, self.guards[a].head()) < 0.7 {
                    return Some(Chat { scene: n, line: 0, left: 0., cast });
                }
            }
        }
        None
    }
    /// Voss sees who has come for him.
    pub fn outcry(&mut self) {
        let n = scene(if self.exposed { "cry.exposed" } else { "cry.voss" });
        let lines = script()[n].lines.len();
        let at = self.guards[0].head();
        if self.guards[0].hush <= 0. && (at - self.b.p).len() < 30. {
            self.guards[0].hush = 6.;
            self.say_line(n, self.beat as usize / 7 % lines, Some(at));
        }
    }

    // --- Wren -------------------------------------------------------------

    /// Voss has something to say about who plays his piano (piano.rs).
    pub fn remark(&mut self, name: &str) {
        if self.guards[0].hush <= 0. {
            self.guards[0].hush = 5.;
            self.say_line(scene(name), 0, Some(self.guards[0].head()));
        }
    }
    /// Wren comments on what happens, each thing once.
    fn radio(&mut self, dt: f32) {
        if let Some((n, line, left)) = self.on_air {
            self.on_air = if left > dt {
                Some((n, line, left - dt))
            } else if line + 1 < script()[n].lines.len() {
                Some((n, line + 1, self.say_line(n, line + 1, None) + 0.5))
            } else {
                self.lull = self.lull.max(3.);
                None
            };
            return;
        }
        if !self.beat.is_multiple_of(30) {
            return;
        }
        let p = self.b.p;
        let proof = self.evidence.iter().filter(|e| **e).count();
        let voss = self.guards.first().is_some_and(|v| {
            let to = v.head() - self.eye();
            v.boss && v.up() && to.len() < 32. && to.unit().dot(self.dir()) > 0.95 && visible(&self.w, self.eye(), v.head())
        });
        let hunter = self.guards.iter().find(|h| h.role == Role::Hunter && h.up());
        let loose = hunter.is_some_and(|h| !h.dormant);
        let pod = hunter.is_some_and(|h| {
            h.dormant && (h.b.p - p).len() < 7. && visible(&self.w, self.eye(), h.head())
        });
        let shadow = self.guards.iter().any(|s| {
            let to = s.head() - self.eye();
            s.role == Role::Protector && s.up() && to.len() < 26. && to.unit().dot(self.dir()) > 0.93 && visible(&self.w, self.eye(), s.head())
        });
        // The most urgent comes first. The flag tells whether it may interrupt.
        let news = [
            ("call.killed", self.fate == Fate::Killed, true),
            ("call.severed", self.fate == Fate::Severed, true),
            ("call.alarm", self.alarm > 0., true),
            ("call.hunter", self.heat >= 3 && loose, true),
            ("call.blink", self.blinks > 0, true),
            ("call.hurt", self.hp < 30., true),
            ("call.tune", self.remembers(), true),
            ("call.start", self.clock > 2.5, true),
            ("call.exposed", self.exposed, true),
            ("pa.sorry", self.exposed && p.2 < -34. && p.1 > -1., false),
            ("call.null", self.notes.contains(&NOTE_NULL), false),
            ("call.voss", voss, false),
            ("call.piano", self.piano.notes >= 14, false),
            ("call.pass", self.pass == guest::Pass::Valid, true),
            ("call.protector", shadow, false),
            ("call.pod", pod, false),
            ("call.thunder", self.clock > 30. && p.1 > -1. && storm::din(self.clock) > 0.45, false),
            ("call.proofs", proof == 3 && !self.exposed, false),
            ("call.proof", proof > 0 && proof < 3, false),
            ("call.civilian", self.tally.civilians > 0, false),
            ("call.freed", self.tally.rescued > 0, false),
            ("call.dark", !self.generator, false),
            ("call.under", p.1 < -3., false),
            ("call.ledger", self.forgiven, false),
            ("call.home", homes::flats().any(|f| (f.level, f.cell) == homes::HOME && f.holds(p)), false),
            ("call.cable", self.tempting().is_some(), false),
            ("call.crane", p.1 > homes::JIB - 0.5 && p.0 > 27. && p.0 < 42. && p.2 < -30., false),
            ("call.lethe", homes::inside(p) && p.1 < homes::ROOF && p.0 > 44.5, false),
            ("call.inside", p.2 < -35. && p.1 > -1. && p.0.abs() < 17.5 && self.zone_at(p).is_some_and(|z| z.open < 0.5), false),
        ];
        for (name, now, urgent) in news {
            let n = scene(name);
            let hushed = self.hushed && name.starts_with("call.");
            if !now || hushed || self.told.contains(&n) {
                continue;
            }
            if let Some(chat) = self.chat.take_if(|_| urgent) {
                self.cut_line(chat.scene, chat.line);
            }
            if self.chat.is_none() {
                self.told.push(n);
                self.on_air = Some((n, 0, self.say_line(n, 0, None) + 0.5));
            }
            return;
        }
    }

    // --- memories ----------------------------------------------------------

    /// Where the nearest thing of a kind is right now. Floors count extra: what is
    /// next door is closer than what is overhead.
    fn nearest(&self, what: Secret, from: V) -> Option<V> {
        let far = |p: &V| (*p - from).flat().len() + (p.1 - from.1).abs() * 4.;
        let best = |list: &mut dyn Iterator<Item = V>| list.min_by(|a, b| far(a).total_cmp(&far(b)));
        let loot = |item: Item| best(&mut self.loot.iter().filter(|l| l.item == item).map(|l| l.p));
        let l = level();
        match what {
            Secret::Voss => (self.fate == Fate::Active).then(|| self.guards[0].b.p + Y),
            Secret::Generator => best(
                &mut l.devices.iter().filter(|d| d.kind == Gadget::Generator && self.generator).map(|d| d.p),
            ),
            Secret::Breaker => best(
                &mut l.devices.iter().filter(|d| d.kind == Gadget::Breaker && self.live(d.circuit)).map(|d| d.p),
            ),
            Secret::Vent => best(&mut self.w.iter().filter(|b| b.kind == Kind::Vent && b.h.1 > 0.05).map(|b| b.p)),
            Secret::Card => loot(Item::Card).filter(|_| !self.card),
            Secret::Pass => loot(Item::Pass),
            Secret::Evidence => loot(Item::Evidence),
            Secret::Shard => loot(Item::Shard),
            Secret::Supplies => loot(Item::Supplies),
            Secret::Credits => loot(Item::Credits),
            Secret::Note => loot(Item::Note),
            Secret::Ledger => (!self.forgiven).then_some(homes::LEDGER),
        }
    }
    /// Mark the nearest thing of a kind for the player.
    fn reveal(&mut self, what: Secret, from: V) {
        if what == Secret::Voss {
            self.located = true;
        } else if let Some(p) = self.nearest(what, from) {
            self.hints.retain(|h| (h.p - p).len() > 0.1);
            self.hints.push(Hint { what, p, left: RECALL });
        }
    }
    /// Catch what goes through somebody's mind as they fall asleep. In 2189 that
    /// takes an implant and a hand on the neck. It works once with everybody.
    pub fn recall(&mut self, i: usize) {
        use Secret::*;
        let g = &mut self.guards[i];
        if g.recalled || g.hp <= 0 || g.machine() {
            return;
        }
        g.recalled = true;
        let (role, from, woman) = (g.role, g.b.p, woman(g.look));
        // What people know depends on what they do here.
        let knows: &[Secret] = match role {
            Role::Voss | Role::Subject => &[],
            Role::Technician => &[Breaker, Vent, Shard, Supplies],
            Role::Scientist => &[Evidence, Shard, Supplies, Note],
            Role::Warden | Role::Protector => &[Evidence, Shard, Breaker],
            Role::Civilian => &[Ledger, Credits, Note, Shard, Card],
            _ => &[Card, Supplies, Vent, Breaker, Credits, Shard],
        };
        // Different people remember different things. Nobody remembers other storeys.
        let n = self.tally.subdued as usize + i;
        let found = (0..knows.len()).map(|k| knows[(n + k) % knows.len()]).find(|&what| {
            let near = |p: V| (p - from).flat().len() < 34. && (p.1 - from.1).abs() < 4.5;
            self.nearest(what, from).is_some_and(near) && !self.hints.iter().any(|h| h.what == what)
        });
        let name = match found {
            Some(what) => format!("echo.{what:?}"),
            None if role == Role::Voss => "echo.Voss".into(),
            None => if woman { "echo.life" } else { "echo.other" }.into(),
        };
        let s = scene(&name);
        let line = n % script()[s].lines.len();
        self.say_line(s, line, None);
        if let Some(what) = found {
            self.reveal(what, from);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    #[test]
    fn the_script_is_complete() {
        let s = script();
        assert!(s.iter().filter(|s| s.name.starts_with("talk")).count() > 15);
        for s in s {
            assert!(!s.lines.is_empty() && !s.cast.is_empty(), "{}", s.name);
            for l in &s.lines {
                assert!(l.who < s.cast.len(), "{}", s.name);
                assert!(l.text.len() < 120 && l.time > 0.4 && l.time < 9., "{} {}", l.time, l.text);
            }
            // Conversations need real people, and people who can be there.
            if s.name.starts_with("talk") {
                for (role, body) in &s.cast {
                    let fits = |c: &Spawn| {
                        Some(c.role) == *role
                            && body.is_none_or(|b| b == woman(c.look))
                            && s.place.is_none_or(|(p, r)| c.route.iter().any(|q| (q.p - p).len() < r))
                    };
                    assert!(level().cast.iter().any(fits), "nobody can play {role:?} in {}", s.name);
                }
            }
        }
        // Every secret that a memory can give away has its line.
        for what in Secret::ALL {
            if !matches!(what, Secret::Generator | Secret::Pass) {
                scene(&format!("echo.{what:?}"));
            }
        }
    }
    /// Two guards who meet stop to talk, and stop talking when one falls.
    #[test]
    fn conversations_start_and_break_off() {
        let mut g = arena();
        let mut second = g.guards[1].clone();
        second.b.p = V(2.5, 0., 0.);
        second.home = second.b.p;
        g.guards.push(second);
        // Listening from behind a wall.
        g.w.push(Block::new(V(0., 2., 4.), V(9., 2., 0.2)));
        g.b.p = V(0., 0., 7.);
        g.no_radio();
        g.lull = 0.;
        run(&mut g, 1.5);
        let chat = g.chat.as_ref().expect("they have a lot to say");
        assert_eq!(chat.cast.len(), 2);
        assert!(g.sounds.iter().any(|s| matches!(s, Cue::Say(Some(_), _))));
        assert!(g.speech.iter().any(|s| s.1.starts_with("GUARD: ")));
        let toward = (g.guards[2].b.p - g.guards[1].b.p).unit();
        assert!(g.guards[1].face.dot(toward) > 0.8, "they face each other");
        g.subdue(1);
        run(&mut g, 0.1);
        assert!(g.chat.is_none());
        assert!(g.sounds.iter().any(|s| matches!(s, Cue::Hush(_))));
        assert!(!g.speech.iter().any(|s| s.1.starts_with("GUARD: ")));
    }
    /// A whole conversation about the generator marks the generator.
    #[test]
    fn eavesdropping_pays_off() {
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(-9., -6., -40.);
        g.cloak = 1000.;
        g.no_radio();
        let mut heard = false;
        for _ in 0..90 {
            run(&mut g, 1.);
            g.hp = 100.;
            g.cloak = 1000.;
            heard |= g.chat.as_ref().is_some_and(|c| script()[c.scene].name == "talk.generator");
            if g.hints.iter().any(|h| h.what == Secret::Generator) {
                break;
            }
        }
        assert!(heard, "they never met");
        assert!(g.hints.iter().any(|h| h.what == Secret::Generator));
        // Shutting it down makes the marker pointless.
        g.generator = false;
        run(&mut g, 0.1);
        assert!(g.hints.is_empty());
    }
    /// Sleepers give away something real nearby, once. The dead do not.
    #[test]
    fn sleepers_remember_and_the_dead_do_not() {
        let mut g = Game::new();
        g.menu = false;
        let who = (0..g.guards.len()).find(|&i| g.guards[i].role == Role::Guard && g.guards[i].b.p.2 < -40. && g.guards[i].b.p.1 > 0.).unwrap();
        // From afar, nothing is learned. It takes a touch.
        g.subdue(who);
        assert!(g.hints.is_empty() && !g.guards[who].recalled);
        g.guards[who].sleep = false;
        g.b.p = g.guards[who].b.p + X;
        g.subdue(who);
        assert_eq!(g.hints.len(), 1);
        assert!((g.hints[0].p - g.guards[who].b.p).flat().len() < 34.);
        assert!(g.speech.iter().any(|s| s.1.starts_with("MEMORY: ")));
        g.recall(who);
        assert_eq!(g.hints.len(), 1);
        let other = (0..g.guards.len()).find(|&i| i != who && g.guards[i].role == Role::Guard).unwrap();
        g.strike(other, 99, O, false);
        g.recall(other);
        assert_eq!(g.hints.len(), 1);
    }
}

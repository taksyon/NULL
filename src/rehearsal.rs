//! `--play`: the game played by a script, to find out what happens without a hand on the
//! mouse and without compiling anything.
//!
//! `dev/play "W+SHIFT 1.2, SPACE .2, X"` sends real key presses the same way as the
//! keyboard and the mouse, at 60 pictures per second. After every step one line tells where
//! the player is, what is going on and what was heard. Steps are separated by commas:
//!
//! ```text
//!   W+SHIFT 1.5      hold keys for so many seconds, with the names of the README:
//!                    letters, digits, SPACE SHIFT CTRL ALT TAB ENTER ESC F1..F4,
//!                    LMB MMB RMB M4 M5 for the mouse
//!   X                tap a key
//!   wait 0.5         press nothing
//!   look 90 -10      turn the head at once: degrees to the right of north, degrees up
//!   turn 90 -10 0.4  the same within 0.4 seconds, as a hand on the mouse would. Keys
//!                    can be added: turn 90 -10 0.4 W+SHIFT
//!   wheel 3 SHIFT    turn the mouse wheel three notches up, one in each picture, with these
//!                    keys held. wheel -1 is one down. SHIFT 1 afterwards keeps SHIFT down
//!   at 0 0 19        stand there: x to the east, height of the feet, z to the south
//!   place LOBBY      one of the places on the page TESTING, by the start of its name
//!   way 0 5 -40      can a guard walk from here to there? If not, how far do they get?
//!   alone            nobody but Voss, who is upstairs, and all cameras dead
//!   fresh            the mission begins anew, as if nothing had happened (test functions too)
//!   cut, roll        for dev/record: leave out what follows, keep what follows. The music
//!                    of the film goes on over a cut as if there had been none
//!   guard 3          a guard three metres ahead, or in front of the wall there, who stands
//!                    and looks away until something happens. guard 3 me: looks here. The
//!                    report always tells what he is doing, however far away
//!   round ARC        choose a round of the launcher
//!   rich             all upgrades, all rounds
//!   god, unseen, endless, calm     test functions; calm is FLASHES OFF
//!   fov 100          the field of view from the options page, 56 to 100
//!   photo            one picture of this moment
//!   film 0.05 8      eight pictures from now on, 0.05 s apart, while the script goes on
//!   stalk guard 3 90     from now on the pictures show the closest guard from three metres away,
//!                    90 degrees to the right of where he looks at this moment, and go along
//!                    with him while the player stays where he is. Any word from his role or
//!                    his mood will do, or his number. A fourth number: how high the eyes are.
//!                    stalk off: back to the eyes of the player
//!   noise 3 0 -40 9  something is heard there, nine metres far
//!   who 20           every armed character within 20 m: where, which way they look, what they
//!                    think, and in brackets how much of the player they have recognised
//!   eyes             every report tells how fast the view moved and turned, and its hardest
//!                    jolt: what changed most from one picture to the next, and when
//! ```
//!
//! Without photo and film no window and no graphics card are needed. With them every
//! picture before is drawn too, so averaging and effects look exactly as they do in play.
//!
//! `--blueprint` prints the level as text. `dev/plan` turns that into floor plans.
use super::*;

/// Length of one picture.
const FRAME: f32 = 1. / 60.;
/// Keys that are neither letters nor digits, with SDL's numbers for them.
const NAMES: [(&str, i32); 16] = [
    ("SPACE", 44), ("SHIFT", 225), ("CTRL", 224), ("ALT", 226), ("TAB", 43), ("ENTER", 40), ("ESC", 41),
    ("F1", 58), ("F2", 59), ("F3", 60), ("F4", 61),
    ("LMB", keys::MOUSE + 1), ("MMB", keys::MOUSE + 2), ("RMB", keys::MOUSE + 3), ("M4", keys::MOUSE + 4), ("M5", keys::MOUSE + 5),
];

/// One step of a script.
#[derive(Debug, PartialEq)]
enum Step {
    /// Hold these inputs for so many seconds.
    Hold(Vec<i32>, f32),
    /// Turn the head to these degrees within so many seconds, holding these inputs.
    Turn(f32, f32, f32, Vec<i32>),
    /// Turn the wheel so many notches up, holding these inputs.
    Wheel(i32, Vec<i32>),
    At(V),
    Place(usize),
    Way(V),
    Alone,
    /// Begin the mission anew: nothing of what happened so far is left.
    Fresh,
    /// A recording keeps what follows (true) or leaves it out (false).
    Roll(bool),
    /// Metres ahead of the player, and whether they look at the player.
    Guard(f32, bool),
    Round(usize),
    Rich,
    /// The man on top is dealt with: the way out is open.
    Sever,
    God,
    Unseen,
    Endless,
    Calm,
    Fov(f32),
    /// Pictures: seconds between two, how many.
    Film(f32, usize),
    /// Name everybody who is armed within so many metres in every report from now on.
    Who(f32),
    /// Tell in every report from now on how the camera moved.
    Eyes,
    /// Whom the pictures show, from how far, from which side, from how high.
    Stalk(String, V),
    Noise(V, f32),
}

/// The number of an input for its name.
fn input(name: &str) -> Result<i32, String> {
    let name = name.to_uppercase();
    if let Some((_, k)) = NAMES.iter().find(|(n, _)| *n == name) {
        return Ok(*k);
    }
    match name.as_bytes() {
        [c @ b'A'..=b'Z'] => Ok(4 + (c - b'A') as i32),
        [b'0'] => Ok(39),
        [c @ b'1'..=b'9'] => Ok(30 + (c - b'1') as i32),
        _ => Err(format!("no key is called {name}. Letters, digits, {}", NAMES.map(|n| n.0).join(" "))),
    }
}

/// Take a script apart. The text of every step is kept for the report.
fn parse(script: &str) -> Result<Vec<(String, Step)>, String> {
    let mut list = Vec::new();
    for text in script.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let words: Vec<&str> = text.split_whitespace().collect();
        let number = |i: usize| -> Result<f32, String> {
            let word = words.get(i).ok_or(format!("\"{text}\" needs one more number"))?;
            word.parse().map_err(|_| format!("\"{word}\" in \"{text}\" should be a number"))
        };
        let held = |s: &str| s.split('+').map(input).collect::<Result<Vec<_>, _>>();
        let step = match words[0].to_lowercase().as_str() {
            "wait" => Step::Hold(Vec::new(), number(1)?),
            "look" => Step::Turn(number(1)?, number(2)?, 0., Vec::new()),
            "turn" => Step::Turn(number(1)?, number(2)?, number(3)?, words.get(4).map_or(Ok(Vec::new()), |s| held(s))?),
            "wheel" => Step::Wheel(number(1)? as i32, words.get(2).map_or(Ok(Vec::new()), |s| held(s))?),
            "at" => Step::At(V(number(1)?, number(2)?, number(3)?)),
            "place" => {
                let name = words[1..].join(" ").to_uppercase();
                let places = crate::cheats::PLACES;
                let found = places.iter().position(|p| p.0.starts_with(&name)).or_else(|| places.iter().position(|p| p.0.contains(&name)));
                Step::Place(found.ok_or_else(|| format!("no place {name}. There are: {}", places.iter().map(|p| p.0).collect::<Vec<_>>().join("; ")))?)
            }
            "way" => Step::Way(V(number(1)?, number(2)?, number(3)?)),
            "alone" => Step::Alone,
            "fresh" => Step::Fresh,
            "cut" => Step::Roll(false),
            "roll" => Step::Roll(true),
            "guard" => Step::Guard(number(1)?, words.get(2) == Some(&"me")),
            "round" => {
                let name = words.get(1).copied().unwrap_or("").to_uppercase();
                Step::Round(AMMO.iter().position(|a| *a == name).ok_or_else(|| format!("no round {name}. There are: {}", AMMO.join(" ")))?)
            }
            "rich" => Step::Rich,
            "sever" => Step::Sever,
            "god" => Step::God,
            "unseen" => Step::Unseen,
            "endless" => Step::Endless,
            "calm" => Step::Calm,
            "fov" => Step::Fov(number(1)?.clamp(56., 100.)),
            "photo" => Step::Film(0., 1),
            "who" => Step::Who(number(1)?),
            "eyes" => Step::Eyes,
            "stalk" => {
                let or = |i: usize, usual: f32| words.get(i).map_or(Ok(usual), |_| number(i));
                Step::Stalk(words.get(1).unwrap_or(&"guard").to_lowercase(), V(or(3, 90.)?.to_radians(), or(4, 1.4)?, or(2, 3.)?))
            }
            "noise" => Step::Noise(V(number(1)?, number(2)?, number(3)?), number(4)?),
            "film" => Step::Film(number(1)?, number(2)? as usize),
            _ => Step::Hold(held(words[0])?, if words.len() > 1 { number(1)? } else { 0.05 }),
        };
        list.push((text.to_string(), step));
    }
    Ok(list)
}

/// What takes a picture: gets the mission, the player's settings and, if it is to be kept,
/// its name.
type Camera<'a> = &'a mut dyn FnMut(&Game, &View, Option<(V, f32, f32)>, Option<String>);

/// Somebody whom the pictures go along with.
struct Stalked {
    who: usize,
    /// The direction from him to the eyes in the world, how high they are, and how far away.
    side: f32,
    high: f32,
    far: f32,
    /// Where the eyes are. They follow softly, or nobody could see how smoothly he walks.
    eye: V,
    mid: V,
}
impl Stalked {
    /// The place of the eyes, yaw and pitch.
    fn lens(&mut self, g: &Game, scene: &[Block]) -> (V, f32, f32) {
        let mid = g.guards[self.who].b.p + Y * 1.0;
        let fresh = self.eye == O;
        self.mid = if fresh { mid } else { self.mid + (mid - self.mid) * 0.35 };
        // The nearest direction from which nothing is in the way.
        let mut best = (f32::MIN, mid);
        for k in 0..16 {
            let turn = [1., -1.][k % 2] * k.div_ceil(2) as f32 * 0.35;
            let way = V((self.side + turn).sin() * self.far, self.high - 1., (self.side + turn).cos() * self.far);
            let free = (wall(scene, mid, way.unit()) - 0.25).min(way.len());
            // The shoes have to be seen as well.
            let low = mid - Y * 0.75;
            let shoes = (wall(scene, low, (mid + way.unit() * free - low).unit()) / free.max(0.1)).min(1.);
            let worth = free * (0.4 + 0.6 * shoes) - 0.25 * turn.abs();
            if worth > best.0 + if k == 0 { 0. } else { 0.1 } {
                best = (worth, mid + way.unit() * free.max(0.4));
            }
        }
        self.eye = if fresh || (self.eye - best.1).len() > 2.5 { best.1 } else { self.eye + (best.1 - self.eye) * 0.12 };
        let d = (self.mid - self.eye).unit();
        (self.eye, d.0.atan2(-d.2), d.1.asin())
    }
}

/// The mission while the script runs. The long random games of stress.rs use it as well.
pub(super) struct Rehearsal<'a> {
    pub(super) g: Game,
    pub(super) view: View,
    remainder: f64,
    /// Inputs that are down.
    down: Vec<i32>,
    time: f32,
    /// What was heard since the last report, and how often.
    heard: Vec<(String, usize)>,
    /// When the next picture is due, seconds between two, how many are left.
    film: (f32, f32, usize),
    /// The guard of the step `guard`, and where he looks as long as nothing happens.
    sentry: Option<(usize, V)>,
    /// The same one, for the report, whatever happens to him.
    placed: Option<usize>,
    /// From how far away the report names everybody who is armed.
    who: f32,
    eyes: Option<Eyes>,
    stalked: Option<Stalked>,
    /// Nobody like that was there yet.
    wanted: Option<(String, V)>,
    camera: Option<Camera<'a>>,
    /// The sound of every picture, when the play is recorded (`NULL_RECORD`).
    tape: Option<Tape>,
}

/// What a player would hear, mixed picture by picture instead of by the clock, so that it fits
/// the pictures to the sample.
struct Tape {
    mixer: crate::audio::Mixer,
    /// Left and right in turn, 44100 frames a second.
    sound: Vec<f32>,
}

impl Tape {
    /// One picture's worth of sound: what happened in it, and where the player is now.
    fn hear(&mut self, g: &Game, cues: &[Cue], settings: &crate::settings::Settings) {
        let (ear, scene) = (g.ear(), g.ambience(false));
        let listener = crate::audio::Listener { ear, yaw: scene.yaw };
        self.mixer.speech = settings.voices as f32 / 8.;
        for &cue in cues {
            self.mixer.play(cue, &listener, cue.at().map_or(0., |p| g.muffle(ear, p)));
        }
        let from = self.sound.len();
        self.sound.resize(from + 44100 / 60 * 2, 0.);
        self.mixer.mix(&mut self.sound[from..], settings.effects as f32 / 10., settings.music as f32 / 10., &scene);
    }
    /// A WAV file: a short header, then 16 bits for each ear.
    fn save(&self, path: &str) {
        let bytes: Vec<u8> = self.sound.iter().flat_map(|x| ((x.clamp(-1., 1.) * 32767.) as i16).to_le_bytes()).collect();
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + bytes.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        wav.extend(44100u32.to_le_bytes());
        wav.extend(176400u32.to_le_bytes());
        wav.extend(b"\x04\0\x10\0data");
        wav.extend((bytes.len() as u32).to_le_bytes());
        wav.extend(bytes);
        std::fs::write(path, wav).unwrap();
    }
}

/// What the camera did since the last report. A jolt lasts one picture: nobody finds it on a
/// page of pictures, and everybody feels it.
#[derive(Default)]
struct Eyes {
    /// Place and turn (yaw, pitch and roll in degrees) in the last picture, and how fast
    /// both changed.
    last: Option<(V, V)>,
    pace: [V; 2],
    /// The highest speeds, and the largest change of speed between two pictures with its time.
    fast: [f32; 2],
    jolt: [(f32, f32); 2],
}

impl Eyes {
    fn watch(&mut self, (p, yaw, pitch, roll): (V, f32, f32, f32), time: f32) {
        let turn = V(yaw.to_degrees(), pitch.to_degrees(), roll.to_degrees());
        let Some((q, before)) = self.last.replace((p, turn)) else {
            self.pace = [O; 2];
            return;
        };
        let mut by = turn - before;
        by.0 = (by.0 + 540.).rem_euclid(360.) - 180.;
        by.2 = (by.2 + 540.).rem_euclid(360.) - 180.;
        for (k, step) in [p - q, by].into_iter().enumerate() {
            let pace = step * (1. / FRAME);
            let jolt = (pace - std::mem::replace(&mut self.pace[k], pace)).len();
            self.fast[k] = self.fast[k].max(pace.len());
            if jolt > self.jolt[k].0 {
                self.jolt[k] = (jolt, time);
            }
        }
    }
    fn tell(&mut self) -> String {
        let ([v, w], [(a, at), (b, bt)]) = (std::mem::take(&mut self.fast), std::mem::take(&mut self.jolt));
        format!("\n            eyes: at most {v:.1} m/s, jolt {a:.1} at {at:.2} s; turning at most {w:.0} degrees/s, jolt {b:.0} at {bt:.2} s")
    }
}

impl Rehearsal<'_> {
    pub(super) fn new() -> Self {
        let mut g = Game::new();
        g.menu = false;
        g.hushed = true;
        Self { g, view: View::default(), remainder: 0., down: Vec::new(), time: 0., heard: Vec::new(), film: (0., 0., 0), sentry: None, placed: None, who: 0., eyes: None, stalked: None, wanted: None, camera: None, tape: None }
    }
    /// Press what is new and let go of what is no longer held, like the event loop of `run`.
    pub(super) fn hands(&mut self, held: &[i32]) {
        let live = !self.g.frozen();
        for k in self.down.clone().into_iter().filter(|k| !held.contains(k)) {
            match k - keys::MOUSE {
                button @ 1.. => self.view.button(&mut self.g, button, false, live),
                _ => {
                    self.g.lift_finger(k);
                    release(&mut self.g, self.view.settings.keys.meaning(k), live)
                }
            }
        }
        for &k in held.iter().filter(|k| !self.down.contains(k)) {
            match k {
                58..=61 => self.g.cheat_key(k - 58),
                _ if k > keys::MOUSE => self.view.button(&mut self.g, k - keys::MOUSE, true, live),
                _ => {
                    let code = self.view.settings.keys.heard(k, &self.g);
                    press(&mut self.g, code, live)
                }
            }
        }
        self.down = held.to_vec();
    }
    /// One picture's worth of time.
    pub(super) fn frame(&mut self) {
        self.view.wait(&mut self.g, FRAME);
        let (mut keyboard, mut mouse) = ([0u8; 512], 0u32);
        for &k in &self.down {
            if k > keys::MOUSE { mouse |= 1 << (k - keys::MOUSE - 1) } else { keyboard[k as usize] = 1 }
        }
        let held = self.view.settings.keys.held(&keyboard, mouse);
        self.g.nodding = self.view.settings.nodding as f32 / 100.;
        self.g.boom.length = self.view.settings.distance;
        if !self.g.frozen() {
            self.g.advance(&mut self.remainder, FRAME as f64, &held, |_| {});
        } else if self.g.hp <= 0. && !self.g.menu {
            self.g.collapse(FRAME);
        }
        if let Some((i, face)) = self.sentry {
            let b = &mut self.g.guards[i];
            if b.mind == Mind::Routine && b.hp > 0 && !b.sleep { b.face = face } else { self.sentry = None }
        }
        self.time += FRAME;
        self.find();
        if let Some(e) = &mut self.eyes {
            e.watch(self.g.sight(), self.time);
        }
        let cues = std::mem::take(&mut self.g.sounds);
        if let Some(tape) = self.tape.as_mut().filter(|_| rolling()) {
            tape.hear(&self.g, &cues, &self.view.settings);
        }
        for cue in cues {
            // Only the name. Of a call, also what it says.
            let text = format!("{cue:?}");
            let name = match cue {
                Cue::Bark(_, line) => format!("{line:?}!"),
                _ => text.split('(').next().unwrap_or("").to_string(),
            };
            match self.heard.iter_mut().find(|h| h.0 == name) {
                Some(h) => h.1 += 1,
                None => self.heard.push((name, 1)),
            }
        }
        if let Some(camera) = &mut self.camera {
            let (next, step, left) = &mut self.film;
            let keep = *left > 0 && self.time >= *next - FRAME * 0.5;
            if keep {
                *left -= 1;
                *next += *step;
            }
            let scene = if self.stalked.is_some() { self.g.scene() } else { Vec::new() };
            let lens = self.stalked.as_mut().map(|s| s.lens(&self.g, &scene));
            camera(&self.g, &self.view, lens, keep.then(|| format!("play-{:05.2}s", self.time)));
        }
    }
    /// Look for the one whom the pictures should show.
    fn find(&mut self) {
        let Some((name, how)) = &self.wanted else { return };
        let g = &self.g;
        let known = |b: &Guard| format!("{:?} {:?} {:?} {:?} {}", b.role, b.mind, b.look, b.motion.act, if b.motion.speed < 0.3 { "waits" } else { "goes" }).to_lowercase();
        let far = |i: &usize| (g.guards[*i].b.p - g.b.p).len();
        let who = name.parse::<usize>().ok().filter(|&i| i < g.guards.len()).or_else(|| {
            let all = (0..g.guards.len()).filter(|&i| g.guards[i].up() && !g.guards[i].machine() && !g.guards[i].dormant && name.split('+').all(|n| known(&g.guards[i]).contains(n)));
            all.min_by(|a, b| far(a).total_cmp(&far(b)))
        });
        if let Some(who) = who {
            let f = g.guards[who].face;
            self.stalked = Some(Stalked { who, side: f.0.atan2(f.2) - how.0, high: how.1, far: how.2, eye: O, mid: O });
            self.wanted = None;
        }
    }
    fn act(&mut self, step: &Step) {
        match step {
            Step::Hold(held, seconds) => {
                self.hands(held);
                for _ in 0..(seconds / FRAME).round().max(1.) as usize {
                    self.frame();
                }
            }
            Step::Turn(yaw, pitch, seconds, held) => {
                let (from, up) = (self.g.yaw, self.g.pitch);
                // The short way round.
                let by = (yaw.to_radians() - from + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let rise = pitch.to_radians().clamp(-1.52, 1.52) - up;
                self.hands(held);
                let count = (seconds / FRAME).round() as usize;
                // A hand on the mouse starts and stops softly. It only adds to where the
                // view is, because a scene or a blow may be moving the head as well.
                let mut done = 0.;
                for i in 1..=count {
                    let t = i as f32 / count as f32;
                    let t = t * t * (3. - 2. * t);
                    self.g.yaw += by * (t - done);
                    self.g.pitch = (self.g.pitch + rise * (t - done)).clamp(-1.52, 1.52);
                    done = t;
                    self.frame();
                }
                if count == 0 {
                    (self.g.yaw, self.g.pitch) = (from + by, up + rise);
                }
            }
            Step::Wheel(notches, held) => {
                self.hands(held);
                // The game has to see the keys before the wheel turns, as with a real hand.
                self.frame();
                for _ in 0..notches.abs() {
                    if !self.g.frozen() {
                        self.g.wheel(notches.signum());
                    }
                    self.frame();
                }
            }
            Step::At(p) => {
                self.g.drop_everything();
                (self.g.b.p, self.g.b.v) = (*p, O);
            }
            Step::Place(i) => self.g.teleport(*i),
            Step::Way(goal) => {
                let (nav, from) = (&level().nav, self.g.b.p);
                let words = match (nav.path(from, *goal), nav.closest(from, *goal)) {
                    (Some(way), _) => {
                        let far: f32 = way.iter().scan(from, |at, p| Some((*p - std::mem::replace(at, *p)).len())).sum();
                        format!("GUARDS WALK THERE IN {far:.0} M")
                    }
                    (None, Some(p)) => format!("NO WAY FOR GUARDS. THEY GET TO {:.0} {:.1} {:.0}", p.0, p.1, p.2),
                    (None, None) => "GUARDS CANNOT STAND HERE".to_string(),
                };
                self.g.say(&words);
            }
            Step::Fresh => {
                self.hands(&[]);
                self.g = Game::new();
                (self.g.menu, self.g.hushed) = (false, true);
                (self.remainder, self.sentry, self.placed, self.stalked, self.wanted) = (0., None, None, None, None);
            }
            Step::Roll(on) => ROLLING.store(*on, std::sync::atomic::Ordering::Relaxed),
            Step::Alone => {
                self.g.guards.truncate(1);
                self.g.cams.iter_mut().for_each(|c| c.dead = true);
                (self.sentry, self.placed) = (None, None);
            }
            Step::Guard(ahead, here) => {
                let (f, p) = (self.g.dir().flat().unit(), self.g.b.p);
                // Not into a wall, which would push them out again on this side.
                let room = wall(&self.g.scene(), p + Y, f) - 0.45;
                // One more guard, of those who have a single post and don't walk around.
                let still = level().cast.iter().position(|s| s.role == Role::Guard && s.route.len() == 1);
                let mut b = Game::new().guards.swap_remove(still.unwrap_or(1));
                b.b.p = p + f * ahead.min(room);
                b.home = b.b.p;
                b.face = if *here { f * -1. } else { f };
                self.sentry = Some((self.g.guards.len(), b.face));
                self.placed = Some(self.g.guards.len());
                self.g.guards.push(b);
            }
            Step::Round(i) => self.g.round = *i,
            Step::Sever => self.g.fate = Fate::Severed,
            Step::Rich => {
                if self.g.owned.iter().any(|o| !o) {
                    self.g.all_upgrades();
                }
                self.g.refill();
            }
            Step::God => self.g.toggle_god(),
            Step::Unseen => self.g.toggle_unseen(),
            Step::Endless => self.g.toggle_endless(),
            Step::Calm => self.view.settings.flashes = false,
            Step::Fov(degrees) => self.view.settings.fov = *degrees,
            Step::Film(step, count) => {
                self.film = (self.time + FRAME, *step, *count);
                // One picture is of this moment. A film goes on during the next steps.
                if *count == 1 {
                    self.frame();
                }
            }
            Step::Who(far) => self.who = *far,
            Step::Eyes => self.eyes = Some(Eyes::default()),
            Step::Noise(p, far) => self.g.noise.push((*p, *far)),
            Step::Stalk(name, how) => {
                (self.wanted, self.stalked) = (Some((name.clone(), *how)).filter(|w| w.0 != "off"), None);
                self.find();
            }
        }
    }
    /// Every armed character within so many metres, in one line each.
    fn crowd(&self, far: f32) -> String {
        let g = &self.g;
        let armed = |b: &&Guard| !matches!(b.role, Role::Civilian | Role::Voss) && b.hp > 0 && !b.sleep && (b.b.p - g.b.p).len() < far;
        g.guards.iter().filter(armed).map(|b| {
            let (p, way) = (b.b.p, b.face.0.atan2(-b.face.2).to_degrees().rem_euclid(360.));
            format!("\n            {:?} at {:.1} {:.1} {:.1} looks {way:.0}, {:.1} m away, {} [{:.0} %]", b.role, p.0, p.1, p.2, (p - g.b.p).len(), format!("{:?}", b.mind).to_lowercase(), b.alert * 100.)
        }).collect()
    }
    /// One line about how things stand.
    fn report(&mut self, text: &str) -> String {
        let g = &self.g;
        let mut state = vec![if g.b.ground { "ground" } else { "air" }.to_string()];
        for (on, word) in [
            (g.crouch, "crouched"),
            (g.slide > 0., "sliding"),
            (g.mantle.is_some(), "on a ledge"),
            (g.climber.on.is_some(), "climbing"),
            (g.climber.line.is_some(), "riding a rope"),
            (g.aim, "aiming"),
            (g.block, "blocking"),
            (g.plunge.armed.is_some(), "blade raised"),
            (g.pounce.is_some(), "leaping at somebody"),
            (g.finish.is_some() && g.rolling().is_none(), "drop kill"),
            (g.rolling().is_some(), "rolling over with somebody"),
            (g.grab.is_some(), "choking somebody"),
            (g.carry.is_some(), "carrying a body"),
            (g.held.is_some(), "holding a thing"),
            (g.arc.on > 0., "arc burning"),
            (g.cloak > 0., "veiled"),
            (g.slow > 0., "overclocked"),
            (g.remote.is_some(), "watching a camera"),
            (g.piano.seated, "at the piano"),
            (g.cabinet.held, "at the arcade machine"),
            (g.cheats.fly, "flying"),
            (g.third, "third person"),
            (g.menu, "MENU"),
            (g.shop, "UPGRADE SCREEN"),
            (g.reading.is_some(), "READING"),
            (g.won, "WON"),
            (g.hp <= 0., "DEAD"),
        ] {
            if on {
                state.push(word.to_string());
            }
        }
        // Whoever is close, dead or alive, and the guard of the script wherever he is.
        let far = |b: &Guard| (b.b.p - g.b.p).len();
        let near = (0..g.guards.len()).filter(|&i| far(&g.guards[i]) < 12.).min_by(|&a, &b| far(&g.guards[a]).total_cmp(&far(&g.guards[b])));
        let own = self.placed.filter(|&i| i < g.guards.len() && near != Some(i));
        for b in near.into_iter().chain(own).map(|i| &g.guards[i]) {
            let far = far(b);
            let how = if b.hp <= 0 { "dead".to_string() } else if b.sleep { "asleep".to_string() } else { format!("{:?}", b.mind).to_lowercase() };
            state.push(format!("{:?} {far:.1} m {how}", b.role));
        }
        if let Some(b) = self.stalked.as_ref().and_then(|s| Some((s.who, g.guards.get(s.who)?))) {
            let (i, b) = b;
            state.push(format!("watching {i}: {:?} at {:.1} {:.1} {:.1} {:?} {:?} {:.1} m/s", b.look, b.b.p.0, b.b.p.1, b.b.p.2, b.mind, b.motion.act, b.motion.speed));
        }
        if g.optic > 0. {
            state.push(format!("lens {:.1}x", g.oculus.power()));
        }
        let heard = std::mem::take(&mut self.heard).into_iter().map(|(name, n)| if n > 1 { format!("{name} x{n}") } else { name }).collect::<Vec<_>>();
        let g = &self.g;
        let speed = g.b.v.flat().len();
        let mut line = format!(
            "{:6.2} s  {text:22}  at {:.1} {:.1} {:.1}  look {:.0} {:.0}  {speed:.1} m/s  {}  hp {:.0} flux {:.0}",
            self.time, g.b.p.0, g.b.p.1, g.b.p.2, g.yaw.to_degrees().rem_euclid(360.), g.pitch.to_degrees(), state.join(", "), g.hp, g.energy,
        );
        if g.timer > 0. && !g.msg.is_empty() {
            line += &format!("  \"{}\"", self.view.settings.keys.spell(&g.msg));
        }
        if let Some(tip) = g.tips.line() {
            line += &format!("  hint \"{}\"", self.view.settings.keys.spell(tip));
        }
        if !heard.is_empty() {
            line += &format!("  heard {}", heard.join(", "));
        }
        line + &self.crowd(self.who) + &self.eyes.as_mut().map(Eyes::tell).unwrap_or_default()
    }
    /// The whole script. Returns the report.
    pub(super) fn run(&mut self, script: &str) -> Result<Vec<String>, String> {
        let steps = parse(script)?;
        let mut lines = Vec::new();
        for (text, step) in &steps {
            // To be put somewhere else is no movement.
            if let Some(e) = self.eyes.as_mut().filter(|_| matches!(step, Step::At(_) | Step::Place(_) | Step::Turn(_, _, 0., _))) {
                e.last = None;
            }
            self.act(step);
            // Preparations need no line of their own.
            if matches!(step, Step::Hold(..) | Step::Turn(..) | Step::Way(_)) {
                lines.push(self.report(text));
            }
        }
        // Let the film run out.
        self.hands(&[]);
        while self.camera.is_some() && self.film.2 > 0 {
            self.frame();
        }
        Ok(lines)
    }
}

/// `--blueprint`: everything the level consists of, one line each, for `dev/plan`. Solids
/// come first: kind, lowest corner, highest corner.
pub(super) fn blueprint() -> bool {
    let here = std::env::args().any(|a| a == "--blueprint");
    if here {
        let l = level();
        let at = |p: V| format!("{:.2} {:.2} {:.2}", p.0, p.1, p.2);
        for b in l.w.iter().filter(|b| b.p.1 > -500.) {
            println!("solid {} {} {:?}", at(b.p - b.h), at(b.p + b.h), b.kind);
        }
        l.boxes.iter().for_each(|p| println!("crate {}", at(*p)));
        l.zones.iter().for_each(|z| println!("zone {} {} {}", at(z.min), at(z.max), z.name));
        l.doors.iter().enumerate().for_each(|(i, d)| println!("door {} {i} {:?}", at(d.shut.p), d.lock));
        l.devices.iter().for_each(|d| println!("device {} {:?}", at(d.p), d.kind));
        l.loot.iter().for_each(|i| println!("loot {} {:?}", at(i.p), i.item));
        l.cams.iter().for_each(|c| println!("camera {}", at(c.p)));
        l.lamps.iter().for_each(|x| println!("lamp {} {:06x} {:?} {} {}", at(x.p), x.color, x.form, x.power, x.flicker));
        for (i, s) in l.cast.iter().enumerate() {
            s.route.iter().for_each(|p| println!("post {} {:?}{i}", at(p.p), s.role));
        }
        for (i, r) in pipes::ROUTES.iter().enumerate() {
            println!("climb {} {:?}{i} up to {}", at(r.foot + r.out * 0.3), r.make, r.top);
        }
        lines::LINES.iter().for_each(|(a, b)| println!("rope {} down to {}", at(*a), at(*b)));
        steam::VALVES.iter().for_each(|(p, _)| println!("valve {}", at(*p)));
        l.nav.regions().for_each(|(p, region)| println!("node {} {region}", at(p)));
    }
    here
}

/// The script from the surroundings of the program.
fn script() -> String {
    std::env::var("NULL_PLAY").unwrap_or_default()
}
/// Whether a recording keeps the present picture and its sound. The steps `cut` and `roll` change it.
static ROLLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
fn rolling() -> bool {
    ROLLING.load(std::sync::atomic::Ordering::Relaxed)
}
/// `NULL_RECORD=FOLDER`: keep every picture and the sound, for a film of the whole play. `dev/record` does it.
fn record() -> Option<String> {
    std::env::var("NULL_RECORD").ok().filter(|folder| !folder.is_empty())
}
/// Does the script ask for pictures?
fn pictures() -> bool {
    record().is_some() || script().split(',').any(|s| ["photo", "film"].contains(&s.split_whitespace().next().unwrap_or("")))
}
/// Was the program started for this, and can it do without a window? Then play.
pub(super) fn plain() -> bool {
    let here = std::env::args().any(|a| a == "--play") && !pictures();
    if here {
        match Rehearsal::new().run(&script()) {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(why) => println!("{why}"),
        }
    }
    here
}
/// The same with pictures: tour-play-<seconds>.rgba in the current folder.
pub(super) unsafe fn capture(win: Ptr, id: u32, model: u32, post: u32, scene: &Scene) {
    let (mut w, mut h) = (0, 0);
    SDL_GL_GetDrawableSize(win, &mut w, &mut h);
    let mut targets = Targets::default();
    // A recording is one long file of pictures, each w * h * 4 bytes, lowest row first. It may
    // be a pipe with somebody at the other end who makes a film of it.
    let mut reel = record().map(|folder| {
        std::fs::write(format!("{folder}/size.txt"), format!("{w}x{h}")).unwrap();
        (std::fs::File::create(format!("{folder}/video.rgba")).unwrap(), vec![0u8; (w * h * 4) as usize])
    });
    let mut camera = |g: &Game, view: &View, lens: Option<(V, f32, f32)>, keep: Option<String>| {
        // Other eyes than the player's have no hands in front of them.
        (targets.lens, targets.photo, targets.lively) = (lens, lens.is_some(), true);
        draw(&mut targets, g, view, w, h, id, post, model, scene);
        if let Some(name) = keep {
            assert_eq!(glGetError(), 0, "GL error at {name}");
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
            std::fs::write(format!("tour-{name}.rgba"), pixels).unwrap();
        }
        if let Some((file, pixels)) = reel.as_mut().filter(|_| rolling()) {
            glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
            std::io::Write::write_all(file, pixels).unwrap();
        }
        SDL_GL_SwapWindow(win);
    };
    let mut player = Rehearsal::new();
    player.camera = Some(&mut camera);
    player.tape = record().map(|_| Tape { mixer: Default::default(), sound: Vec::new() });
    match player.run(&script()) {
        Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
        Err(why) => println!("{why}"),
    }
    if let (Some(tape), Some(folder)) = (&player.tape, record()) {
        tape.save(&format!("{folder}/sound.wav"));
    }
}

/// Whatever comes next in the script, even without taking any time, is not in it yet.
#[test]
fn a_photo_shows_the_moment_at_which_it_was_asked_for() {
    let mut seen = Vec::new();
    let mut camera = |g: &Game, _: &View, _: Option<(V, f32, f32)>, keep: Option<String>| {
        if keep.is_some() {
            seen.push(g.yaw.to_degrees().round());
        }
    };
    let mut r = Rehearsal::new();
    r.camera = Some(&mut camera);
    r.run("look 30 0, wait .1, photo, look 90 0, wait .1, photo, place LOBBY").unwrap();
    drop(r);
    assert_eq!(seen, [30., 90.]);
}
#[test]
fn a_script_turns_the_wheel_with_and_without_a_key() {
    let mut r = Rehearsal::new();
    let lines = r.run("alone, wheel 2 SHIFT, SHIFT .8, wait .8, wheel -1").unwrap();
    assert!(lines[0].contains("lens 3.0x") && !lines[1].contains("lens"), "{lines:#?}");
    assert!(r.g.round == 1 && r.g.optic == 0.);
}
#[test]
fn a_script_measures_the_camera() {
    let mut r = Rehearsal::new();
    let lines = r.run("alone, eyes, look 90 0, wait 1, W 1").unwrap();
    // Turned at once by the script, then nothing but breath, then the first step.
    let speed = |l: &String| l.split("at most ").nth(1).unwrap().split(' ').next().unwrap().parse::<f32>().unwrap();
    assert!(speed(&lines[1]) < 0.5 && (2. ..9.).contains(&speed(&lines[2])), "{lines:#?}");
    assert!(lines[1].contains("turning at most 0 degrees"), "{lines:#?}");
}
#[test]
fn a_script_plays_like_a_person() {
    // Out of the start towards the tower, with a jump on the way.
    let mut r = Rehearsal::new();
    let lines = r.run("alone, W+SHIFT 1, SPACE+W .1, W .8, look 90 0, wait .2").unwrap();
    assert_eq!(lines.len(), 5);
    assert!(r.g.b.p.2 < START.2 - 5., "{lines:#?}");
    assert!(lines[0].contains("Step") && lines[1].contains("air") && lines[2].contains("Land"), "{lines:#?}");
    assert!((r.g.yaw.to_degrees() - 90.).abs() < 0.1);
    // The mouse: the right button aims a Glitch, letting go of it jumps.
    let before = r.g.b.p;
    let lines = r.run("look 0 0, RMB .5, wait .3").unwrap();
    assert!(lines[1].contains("aiming") && lines[2].contains("Glitch"), "{lines:#?}");
    assert!((r.g.b.p - before).len() > 5.);
    // The blade from behind.
    let lines = r.run("at 0 0 10, wait .1, guard 1.6, look 0 0, X, wait .5").unwrap();
    assert!(lines[2].contains("dead") && lines[2].contains("Whoosh"), "{lines:#?}");
    // Mistakes are explained.
    assert!(parse("W+SHFT 1").unwrap_err().contains("SHFT"));
    assert!(parse("at 1 2").unwrap_err().contains("one more number"));
    assert!(parse("place nowhere").unwrap_err().contains("LOBBY"));
    assert_eq!(parse("RMB 0.5, film .1 3").unwrap()[1].1, Step::Film(0.1, 3));
}

//! Playing the grand piano in the penthouse: sitting down, which key is which note, and who listens.
//!
//! At the instrument the computer keyboard becomes a piano. It is made for that: the keys
//! of every row stand half a key to the side of the row below, just as black keys stand between white
//! ones. So the lowest row and the one with Q are white keys, and the rows above them are the black
//! keys, wherever a piano has one. Positions count, not letters, so it works on every layout.
//!
//! This file only knows which keys are down and how hard they were struck. audio/piano.rs
//! turns that into sound, rooms/grand.rs shows it. Whoever plays is heard, and
//! somebody will come to see who it is. Being found out or hurt ends the concert.
use super::*;
use audio::Touch;
use pianist::Hand;
use std::f32::consts::FRAC_PI_2;

/// The front edge of the keyboard on the floor, in the middle. The player sits in the east and looks
/// west, so the high notes are in the north.
pub const FOOT: V = V(-6.8, 25., -44.25);
/// Where the sound comes from: the strings.
pub const HEART: V = V(-7.7, 25.95, -44.25);
/// Height of the white keys, and half the length of the whole row.
pub const HEIGHT: f32 = 0.720;
pub const HALF: f32 = 0.67;
/// Eyes of somebody who sits there and leans forward a little, and how far they look down.
const EYES: V = V(-6.42, 26.25, -44.25);
const DOWN: f32 = -0.46;
/// Seconds to sit down.
const SIT: f32 = 0.9;
/// The song on the music stand, as numbers of keys. It counts from any key.
pub const TUNE: [u8; 9] = [64, 67, 69, 71, 69, 67, 64, 62, 64];
/// How hard the keys are struck: softly, normally, with force.
const FORCES: [(f32, &str); 3] = [(0.36, "SOFT"), (0.62, "MEDIUM"), (0.92, "LOUD")];
/// Leaving: the key that is F on most keyboards, and Escape. Between D and G a piano has no black key.
const LEAVE: [i32; 2] = [9, 41];
/// How far playing carries, by force, and how often somebody can notice it. A bait carries 14 metres.
const CARRIES: [f32; 3] = [7., 11., 15.];
const PAUSE: f32 = 2.4;
/// Until then the weapons have been put away, on the way down as on the way up. Whose hands play is
/// left to the player: they never show on the keys.
pub const HANDS: f32 = 0.34;
/// Keys on the computer that have been turned into numbers above this belong to the piano (keys.rs).
pub const OWN: i32 = 1000;

/// Fingers on keys: the key of the computer, and the note it began. No save file needs that.
#[derive(Clone, Default)]
pub struct Fingers(Vec<(i32, u8)>);
impl Store for Fingers {
    fn put(&self, _: &mut Vec<u8>) {}
    fn get(_: &mut &[u8]) -> Option<Self> {
        Some(Self::default())
    }
    fn shape(out: &mut String) {
        out.push_str("Fingers");
    }
}

data! {
    /// The player at the piano, and what was played.
    struct Piano {
        seated: bool,
        /// From standing, 0, to sitting, 1.
        lean: f32,
        /// Where the player looked before, and whether from behind.
        gaze: (f32, f32),
        third: bool,
        /// Health at the last look. Less of it ends the concert.
        hp: f32,
        fingers: Fingers,
    /// The left and the right hand on the keys (pianist.rs).
    hands: [Hand; 2],
        pedal: bool,
        /// How far every key is down, from the lowest: 0 to 1.
        down: Vec<f32>,
        /// The note of the leftmost white key in the lowest row, and how hard keys are struck.
        base: i32,
        force: usize,
        /// Seconds since one of these two was changed, so that the display can show it.
        changed: f32,
        /// Notes so far, and the last few of them.
        notes: u32,
        recent: Vec<u8>,
        /// Seconds until playing can be noticed again.
        lull: f32,
        /// Seconds since the song was played, if it ever was. And whether Voss said something to
        /// the first notes, and to the song.
        known: Option<f32>,
        voss: (bool, bool),
    }
}

impl Default for Piano {
    fn default() -> Self {
        Self {
            seated: false,
            lean: 0.,
            gaze: (0., 0.),
            third: false,
            hp: 0.,
            fingers: Fingers::default(),
            hands: pianist::ready(48),
            pedal: false,
            down: vec![0.; 88],
            base: 48,
            force: 1,
            changed: 9.,
            notes: 0,
            recent: Vec::new(),
            lull: 0.,
            known: None,
            voss: (false, false),
        }
    }
}

/// The note of a key on the computer, counted from the leftmost one in the lowest row.
pub fn note(scancode: i32) -> Option<i32> {
    Some(match scancode {
        // European keyboards have one more key down there.
        100 => -1,
        // Z X C V B N M , . / and above them S D, G H J, L ;
        29 => 0, 22 => 1, 27 => 2, 7 => 3, 6 => 4, 25 => 5, 10 => 6, 5 => 7, 11 => 8, 17 => 9, 13 => 10, 16 => 11,
        54 => 12, 15 => 13, 55 => 14, 51 => 15, 56 => 16,
        // Q W E R T Y U I O P [ ] and above them 2 3, 5 6 7, 9 0, =
        20 => 12, 31 => 13, 26 => 14, 32 => 15, 8 => 16, 21 => 17, 34 => 18, 23 => 19, 35 => 20, 28 => 21, 36 => 22, 24 => 23,
        12 => 24, 38 => 25, 18 => 26, 39 => 27, 19 => 28, 47 => 29, 46 => 30, 48 => 31,
        _ => return None,
    })
}

pub fn black(key: u8) -> bool {
    matches!(key % 12, 1 | 3 | 6 | 8 | 10)
}

/// How far a key lies to the right of the middle, for whoever plays. Black keys do not stand exactly
/// between two white ones, or there would be no room for fingers.
pub fn beside(key: u8) -> f32 {
    let wide = 2. * HALF / 52.;
    let whites = (21..key).filter(|k| !black(*k)).count() as f32;
    let off = match key % 12 {
        1 | 6 => -0.13,
        3 | 10 => 0.13,
        8 => 0.,
        _ => 0.5,
    };
    (whites + off) * wide - HALF
}

impl Piano {
    /// The computer's keys with the notes they play now, for the display.
    pub fn labels(&self) -> impl Iterator<Item = (i32, u8)> + '_ {
        // Two keys play the same notes where the rows overlap. The upper row has the label.
        let of = |code: i32| note(code).map(|n| (code, self.base + n));
        let lower = [29, 22, 27, 7, 6, 25, 10, 5, 11, 17, 13, 16].into_iter();
        let upper = [20, 31, 26, 32, 8, 21, 34, 23, 35, 28, 36, 24, 12, 38, 18, 39, 19, 47, 46, 48];
        lower.chain(upper).filter_map(of).filter(|(_, n)| (21..=108).contains(n)).map(|(c, n)| (c, n as u8))
    }
    pub fn touch(&self) -> &'static str {
        FORCES[self.force.min(2)].1
    }
    /// How clearly the names of the keys are shown: until the player has found the way around, and
    /// whenever the octave changes.
    pub fn guidance(&self) -> f32 {
        let begin = 1. - (self.notes as f32 - 40.) / 20.;
        (begin.max(3.5 - self.changed)).clamp(0., 1.) * ((self.lean - 0.7) / 0.3).clamp(0., 1.)
    }
}

impl Game {
    /// Is the piano all there is at the moment? Also while sitting down and getting up.
    pub fn at_piano(&self) -> bool {
        self.piano.seated || self.piano.lean > 0.
    }

    /// Has somebody found the player? Then there is no time for music.
    pub fn hunted(&self) -> bool {
        self.guards.iter().any(|g| g.up() && g.hostile() && g.turned <= 0. && g.mind == Mind::Combat && (g.b.p - self.b.p).len() < 40.)
    }

    /// The keys are offered to empty hands.
    pub fn playable(&self) -> bool {
        !self.at_play() && self.carry.is_none() && self.held.is_none() && self.b.ground
    }

    pub fn sit_down(&mut self) {
        if self.hunted() {
            return self.say("NOT NOW   /   SOMEBODY IS AFTER YOU");
        }
        let p = &mut self.piano;
        (p.seated, p.gaze, p.third, p.hp) = (true, (self.yaw, self.pitch), self.third, self.hp);
        (p.changed, p.pedal) = (9., false);
        p.fingers.0.clear();
        p.hands = pianist::ready(p.base);
        self.third = false;
        self.hands_down();
        self.sounds.push(Cue::Creak(FOOT + X * 0.5 + Y * 0.45));
    }
    /// The hands let go of everything, because something else needs them for a while.
    pub fn hands_down(&mut self) {
        (self.aim, self.block, self.sneak, self.slide) = (false, false, false, 0.);
        self.jump_buffer = 0.;
        self.timer = 0.;
        self.arc_out();
        self.drop_line();
        self.fold_now();
    }

    pub fn stand_up(&mut self) {
        if !self.piano.seated {
            return;
        }
        self.piano.seated = false;
        self.third = self.piano.third;
        self.piano.fingers.0.clear();
        self.piano.pedal = false;
        self.sounds.push(Cue::Piano(HEART, Touch::Off));
        // The Space that held the pedal is no jump.
        self.stale = true;
    }

    /// A key while the player sits there. Keys of the computer come with [`OWN`] added, thumb
    /// buttons with their usual meaning.
    pub fn piano_key(&mut self, code: i32) {
        let k = code - OWN;
        if LEAVE.contains(&k) || code == 8 {
            return self.stand_up();
        }
        match k {
            44 => {
                self.piano.pedal = true;
                self.sounds.push(Cue::Piano(HEART, Touch::Pedal(true)));
            }
            79 => self.octave(1),
            80 => self.octave(-1),
            81 | 82 => {
                let p = &mut self.piano;
                p.force = (p.force as i32 + if k == 82 { 1 } else { -1 }).clamp(0, 2) as usize;
                p.changed = p.changed.max(3.5);
            }
            _ => {
                if let Some(n) = note(k) {
                    self.hammer(k, self.piano.base + n);
                }
            }
        }
    }

    pub fn octave(&mut self, by: i32) {
        let p = &mut self.piano;
        let base = (p.base + 12 * by.signum()).clamp(12, 84);
        if base != p.base {
            (p.base, p.changed) = (base, 0.);
            // The hands move over, and what they still hold stays down without them.
            for (hand, new) in p.hands.iter_mut().zip(pianist::ready(base)) {
                (hand.to, hand.holds) = (new.to, [false; 5]);
            }
        }
    }

    fn hammer(&mut self, code: i32, key: i32) {
        if !(21..=108).contains(&key) || self.piano.lean < 0.4 {
            return;
        }
        let key = key as u8;
        // No two notes are alike under a real hand, and the lower row accompanies the upper one.
        let force = FORCES[self.piano.force.min(2)].0 + (chance(self.beat ^ self.piano.notes << 9) - 0.5) * 0.07
            - if note(code).is_some_and(|n| n < 12) { 0.05 } else { 0. };
        self.sounds.push(Cue::Piano(HEART, Touch::Down(key, force)));
        let p = &mut self.piano;
        p.fingers.0.push((code, key));
        let hand = pianist::hand_of(code);
        p.hands[hand].strike(key, [-1., 1.][hand]);
        p.notes += 1;
        p.recent.push(key);
        if p.recent.len() > TUNE.len() {
            p.recent.remove(0);
        }
        // The same steps up and down, beginning on any key.
        let same = p.recent.len() == TUNE.len() && p.recent.iter().zip(TUNE).all(|(a, b)| *a as i32 - b as i32 == p.recent[0] as i32 - TUNE[0] as i32);
        if same && p.known.is_none() {
            p.known = Some(0.);
        }
        if p.lull <= 0. {
            p.lull = PAUSE;
            self.noise.push((HEART, CARRIES[self.piano.force.min(2)]));
        }
    }

    /// A key of the computer came up again. Does nothing unless it began a note.
    pub fn lift_finger(&mut self, k: i32) {
        if k == 44 && self.piano.pedal {
            self.piano.pedal = false;
            self.sounds.push(Cue::Piano(HEART, Touch::Pedal(false)));
        }
        let p = &mut self.piano;
        let Some(i) = p.fingers.0.iter().position(|f| f.0 == k) else { return };
        let (_, key) = p.fingers.0.remove(i);
        // Two keys can hold the same note.
        if !p.fingers.0.iter().any(|f| f.1 == key) {
            self.sounds.push(Cue::Piano(HEART, Touch::Up(key)));
        }
        self.piano.hands[pianist::hand_of(k)].lift(key);
    }

    /// One step: the body sits down or gets up, the keys move, and those who listen have their say.
    pub fn recital(&mut self, dt: f32) {
        if self.piano.seated && (self.hp < self.piano.hp - 0.01 || self.hunted() || (self.b.p - FOOT).len() > 4.) {
            self.stand_up();
            self.say("THE CONCERT IS OVER");
        }
        self.piano.hp = self.hp;
        if self.piano.known.is_some() || self.piano.notes > 0 {
            self.applause(dt);
        }
        if !self.at_piano() {
            return;
        }
        let p = &mut self.piano;
        p.lean = (p.lean + if p.seated { dt } else { -dt * 1.4 } / SIT).clamp(0., 1.);
        p.changed += dt;
        pianist::advance(&mut p.hands, dt);
        for (i, d) in p.down.iter_mut().enumerate() {
            let held = p.fingers.0.iter().any(|f| f.1 as usize == i + 21);
            *d = if held { *d + dt / 0.030 } else { *d - dt / 0.070 }.clamp(0., 1.);
        }
        if p.seated {
            // The way west that is shorter from where the player looked.
            let round = std::f32::consts::TAU;
            let west = p.gaze.0 + (-FRAC_PI_2 - p.gaze.0 + round / 2.).rem_euclid(round) - round / 2.;
            if p.lean < 1. {
                let t = ease(p.lean);
                self.yaw = p.gaze.0 + (west - p.gaze.0) * t;
                self.pitch = p.gaze.1 + (DOWN - p.gaze.1) * t;
            } else {
                self.yaw = self.yaw.clamp(west - 1.2, west + 1.2);
                self.pitch = self.pitch.clamp(-1.05, 0.7);
            }
        }
    }

    /// Voss and Wren, each once to the first notes and once to the song. The song also gives
    /// something back.
    fn applause(&mut self, dt: f32) {
        self.piano.lull = (self.piano.lull - dt).max(0.);
        let before = self.piano.known;
        let now = before.map(|t| t + dt);
        self.piano.known = now;
        let passes = |at: f32| before.is_some_and(|t| t < at) && now.is_some_and(|t| t >= at);
        if passes(1.4) {
            self.shards += 1;
            self.sounds.push(Cue::Pickup);
            self.say("NEURAL SHARD   /   SOMETHING THAT WAS YOURS");
        }
        let near = self.guards.first().is_some_and(|v| {
            v.boss && v.up() && v.mind != Mind::Combat && (v.b.p - HEART).len() < 28. && (v.b.p.1 - FOOT.1).abs() < 2.
        });
        if near && passes(2.2) {
            self.piano.voss = (true, true);
            self.remark("cry.tune");
        } else if near && self.piano.notes >= 8 && !self.piano.voss.0 && before.is_none() {
            self.piano.voss.0 = true;
            self.remark("cry.piano");
        }
    }

    /// Wren waits until Voss has said what he has to say.
    pub fn remembers(&self) -> bool {
        self.piano.known.is_some_and(|t| t > if self.piano.voss.1 { 7.5 } else { 3. })
    }

    /// How far the hands and what they hold have been lowered, in metres.
    pub fn sunk(&self) -> f32 {
        0.75 * ease((if self.piano.lean > HANDS { 0. } else { self.piano.lean / HANDS }).max(self.cabinet.lean / 0.6).min(1.))
    }

    /// The eyes on the way to the keys, blended with where they would be otherwise.
    pub fn seated_eye(&self, usual: V) -> V {
        usual + (EYES - usual) * ease(self.piano.lean)
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1. / 120.;

    /// The player in front of the keys, alone in the penthouse.
    fn stage() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.hushed = true;
        g.guards.truncate(1);
        g.guards[0].b.p = V(0., 0.3, -40.);
        g.b.p = FOOT + X * 0.75;
        (g.yaw, g.pitch) = (-FRAC_PI_2, -0.5);
        wait(&mut g, 0.3);
        g.sounds.clear();
        g
    }
    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / STEP) as usize {
            g.tick(STEP, &[0; 512]);
        }
    }
    /// Press and let go as the event loop does it.
    fn tap(g: &mut Game, k: i32) {
        let code = keys::Keys::default().heard(k, g);
        g.key(code);
        wait(g, 0.1);
        g.lift_finger(k);
        wait(g, 0.05);
    }
    fn seated() -> Game {
        let mut g = stage();
        assert!(matches!(g.target_use(), Some(world::Use::Play)), "nothing to play");
        g.key(8);
        wait(&mut g, 1.2);
        assert!(g.piano.seated && g.piano.lean == 1.);
        g
    }
    fn struck(g: &Game) -> Vec<u8> {
        g.sounds.iter().filter_map(|c| if let Cue::Piano(_, Touch::Down(k, _)) = c { Some(*k) } else { None }).collect()
    }

    #[test]
    fn the_rows_of_the_keyboard_are_a_piano() {
        let mut g = seated();
        let eye = g.eye();
        assert!((eye - EYES).len() < 0.01);
        // Z S X, Q 2 W, and P [ at the right end.
        for k in [29, 22, 27, 20, 31, 26, 19, 47, 48] {
            tap(&mut g, k);
        }
        assert_eq!(struck(&g), [48, 49, 50, 60, 61, 62, 76, 77, 79]);
        // White keys sound white and black ones black.
        for k in [29, 27, 6, 25, 5, 17, 16, 54, 55, 56, 20, 26, 8, 21, 23, 28, 24, 12, 18, 19, 47, 48] {
            assert!(!black((48 + note(k).unwrap()) as u8));
        }
        for k in [22, 7, 10, 11, 13, 15, 51, 31, 32, 34, 35, 36, 38, 39, 46] {
            assert!(black((48 + note(k).unwrap()) as u8));
        }
        // None of that did anything else.
        assert!((g.eye() - eye).len() < 0.01 && !g.shop && !g.menu && !g.third && !g.journal && g.round == 0);
    }

    #[test]
    fn the_keys_are_spread_evenly_and_black_ones_lie_between_their_neighbours() {
        for k in 21..=108u8 {
            assert!(beside(k).abs() < HALF, "{k}");
            if k > 21 {
                assert!(beside(k) > beside(k - 1), "{k}");
            }
        }
        assert!((beside(21) + beside(108)).abs() < 1e-4);
    }

    #[test]
    fn several_notes_sound_together_and_each_ends_with_its_own_key() {
        let mut g = seated();
        for k in [29, 6, 5, 8] {
            g.key(OWN + k);
        }
        wait(&mut g, 0.1);
        assert_eq!(g.piano.down.iter().filter(|d| **d == 1.).count(), 4);
        // A pedal, then a higher octave: a held key still ends the note that it began.
        g.octave(1);
        g.sounds.clear();
        g.lift_finger(6);
        assert_eq!(g.sounds, [Cue::Piano(HEART, Touch::Up(52))]);
        g.key(OWN + 44);
        g.lift_finger(44);
        assert_eq!(g.sounds[1..], [Cue::Piano(HEART, Touch::Pedal(true)), Cue::Piano(HEART, Touch::Pedal(false))]);
    }

    #[test]
    fn escape_and_f_lead_back_to_the_game_and_not_into_the_menu() {
        for k in LEAVE {
            let mut g = seated();
            let from = g.b.p;
            tap(&mut g, k);
            assert!(!g.piano.seated && !g.menu);
            assert_eq!(g.sounds.last(), Some(&Cue::Piano(HEART, Touch::Off)));
            wait(&mut g, 1.);
            assert!(!g.at_piano() && (g.b.p - from).len() < 0.05 && g.eye().1 > EYES.1 + 0.2);
            // From now on both keys have their usual meaning again.
            g.key(41);
            assert!(g.menu);
        }
    }

    #[test]
    fn a_wound_or_a_pursuer_ends_the_concert() {
        let mut g = seated();
        g.wounded(5., None);
        wait(&mut g, 0.05);
        assert!(!g.piano.seated);
        let mut g = seated();
        g.guards.push(Game::new().guards.into_iter().find(|v| v.role == Role::Guard).unwrap());
        g.guards[1].b.p = g.b.p + X * 5.;
        g.guards[1].mind = Mind::Combat;
        wait(&mut g, 0.05);
        assert!(!g.piano.seated);
        wait(&mut g, 1.);
        g.guards[1].mind = Mind::Combat;
        g.sit_down();
        assert!(!g.piano.seated, "no time for music");
    }

    #[test]
    fn playing_is_heard_but_not_with_every_note() {
        let mut g = seated();
        let mut noises = 0;
        for i in 0..40 {
            g.key(OWN + 29);
            noises += g.noise.iter().filter(|n| n.0 == HEART).count();
            g.lift_finger(29);
            wait(&mut g, 0.1);
            assert!(i > 0 || noises == 1);
        }
        assert!((2..=3).contains(&noises), "{noises}");
    }

    #[test]
    fn the_song_gives_something_back_once_in_any_octave() {
        let mut g = seated();
        let had = g.shards;
        // E G A B A G E D E on the upper row.
        for round in 0..2 {
            for k in [8, 23, 28, 24, 28, 23, 8, 26, 8] {
                tap(&mut g, k);
            }
            wait(&mut g, 2.);
            assert_eq!(g.shards, had + 1, "round {round}");
            g.octave(-1);
        }
        assert!(!g.remembers() || g.piano.known.unwrap() > 3.);
    }

    #[test]
    fn a_concert_is_saved_and_goes_on_without_stuck_keys() {
        let mut g = seated();
        g.key(OWN + 29);
        g.key(OWN + 44);
        wait(&mut g, 0.1);
        // As the quicksave does it.
        g.sounds.clear();
        let bytes = store::encode(&g);
        let mut back: Game = store::decode(&bytes).unwrap();
        assert!(back.piano.seated && back.piano.lean == 1. && back.piano.notes == 1);
        wait(&mut back, 0.2);
        assert!(back.piano.down.iter().all(|d| *d == 0.));
        tap(&mut back, 9);
        wait(&mut back, 1.);
        assert!(!back.at_piano());
    }
}

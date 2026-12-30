//! The clock of a Glitch. The body arrives at once; what the player sees takes a
//! little longer and runs in four beats:
//!
//! 1. **Tearing.** The picture falls apart, in one of nine ways (`TEARS`).
//! 2. **Data.** The world shows what it is made of, while the camera flies: rows of
//!    debts as a rule, sometimes something else (`WORLDS`).
//! 3. **Somebody looks back.** Voss's program shows itself for a few pictures:
//!    an eye, a face, a word, a hand on the glass, a room with a chair in it ...
//! 4. **Reassembly.** The new place is put together from the middle outwards, in one
//!    of eight ways (`JOINS`).
//!
//! Who shows up is dealt like cards: everybody comes once before anybody comes twice.
//!
//! Three things reach beyond a single jump:
//! - **Attention** (`heed`). Jumps in quick succession wake the program up, rest lets it
//!   doze off again. The more awake it is, the closer and the redder it comes, and its
//!   words are about what the player has just done.
//! - **The walker.** The outline of Voss stands far off in the data and is one step
//!   closer at every jump. When he arrives, he is the visitor. Then he starts again.
//! - **Aftershocks.** For three seconds after a landing something small may be wrong in
//!   the world: a sign with another word, a block of wall that comes too late.
//!
//! This file only keeps time and picks. nightmare.rs, nightmare.glsl and visitors.glsl
//! draw. The rules of the game never look at any of this.
use super::*;

/// Seconds from the press until the last trace is gone.
pub const LENGTH: f32 = 0.42;
/// The middle of the picture is whole again from here on.
pub const LANDING: f32 = 0.165;
/// Seconds from the press after which no aftershock begins any more.
pub const QUIET: f32 = 3.3;
/// How long an echo of the player stays at the place that was left (mist.rs).
pub const ECHO: f32 = 1.15;

/// Who shows up in the third beat. The numbers are those in visitors.glsl.
pub mod who {
    pub const EYE: u32 = 0;
    pub const WORD: u32 = 2;
    pub const CROWD: u32 = 3;
    pub const SELF: u32 = 6;
    pub const PULSE: u32 = 8;
    pub const LEDGER: u32 = 9;
    pub const EYES: u32 = 10;
    /// Everybody below this number is dealt out in turn.
    pub const DECK: u32 = 13;
    /// Voss himself. He comes when the walker has arrived, and only then.
    pub const VOSS: u32 = 13;
}
/// Ways to fall apart: 0 blocks, 1 melting columns, 2 blocks of the old picture that
/// drift on, 3 a tube that lost its hold, 4 mirrors, 5 a tunnel of old pictures, 6 wire
/// drawn twice, 7 four colours, 8 paper that is folded open.
pub const TEARS: u32 = 9;
/// Ways to come together: 0 blocks, 1 columns that rise, 2 the tube catches the picture,
/// 3 paper folded flat, 4 coarse dots that get finer, 5 frames inside frames, 6 mirrors
/// that swing back, 7 wire that fills with substance.
pub const JOINS: u32 = 8;

/// What the world turns out to be made of: 0 the ledger, 1 a cloud of points, 2 slices
/// like on a map with lines of height, 3 nothing but writing.
pub const WORLDS: u32 = 4;

/// What the program has to say. `#` is how many jumps came in a row, `%` how many there
/// have been in this mission.
pub const WORDS: [&str; 20] = [
    "DEBT", "REMEMBER", "NOT YOURS", "YOU OWE", "WAKE UP", "STAY", "I SEE YOU", "RETURN IT",
    // From here on it talks about what the player has just done.
    "AGAIN", "THAT WAS #", "WE CAN SEE THE ROOF", "HE SAW THAT", "WE SEE IN THE DARK", "NOTHING UNDER YOU",
    "HIGHER", "WE COUNTED %", "SLOW DOWN", "BLOOD ON YOUR SLEEVE", "BEHIND YOU", "KEEP GOING",
];
/// So many of them can be said at any time.
const PLAIN: u32 = 8;
/// Two jumps count as quick succession if there are fewer seconds between them.
const HASTE: f32 = 4.;
/// Seconds of rest from full attention to none.
const DOZE: f32 = 32.;
/// The walker: metres he is away at first, metres per step, and where he has arrived.
const FAR: f32 = 30.;
const STEP: f32 = 0.78;
const NEAR: f32 = 2.4;

/// What the program can see of a jump.
#[derive(Default, Clone, Copy)]
pub struct Deed {
    /// Metres gained in height.
    pub up: f32,
    /// Out in the open and high above the street.
    pub roof: bool,
    /// Somebody was watching.
    pub seen: bool,
    /// It ends in midair, or in the dark.
    pub air: bool,
    pub dark: bool,
    pub killed: bool,
}

/// Something small that is wrong in the world for a blink.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slip {
    /// One block of a wall or of the floor shows the wrong picture.
    Block,
    /// A piece of the sky is late.
    Sky,
    /// Lamps show scan lines.
    Lamps,
    /// Somebody turns into a wire frame.
    Person,
    /// A sign says something else.
    Sign,
    /// The display writes a line in the wrong alphabet and corrects itself.
    Display,
}

data! {
    /// The last Glitch, as far as the eye is concerned.
    struct Rift {
        /// Seconds since the press. Stops counting at 9, when everything is long over.
        age: f32,
        /// A different number for every jump, so that no two look the same.
        seed: u32,
        /// Who shows up (see `who`), and which of the words.
        visitor: u32,
        word: u32,
        /// How the picture falls apart and how it comes together.
        tear: u32,
        join: u32,
        /// What the world is made of in between.
        world: u32,
        /// One bit for everybody who has been dealt since the cards were shuffled last,
        /// and the same for the ways to fall apart.
        dealt: u32,
        used: u32,
        /// How awake the program is, 0 to 1.
        heed: f32,
        /// Jumps in quick succession, and all jumps of this mission.
        streak: u32,
        jumps: u32,
        /// Where the feet arrive, where they were, and which way the body looked.
        at: V,
        from: V,
        yaw: f32,
        /// It was crouched there.
        squat: bool,
    }
}
impl Default for Rift {
    fn default() -> Self {
        Self {
            age: 9.,
            seed: 0,
            visitor: 0,
            word: 0,
            tear: 0,
            join: 0,
            world: 0,
            dealt: 0,
            used: 0,
            heed: 0.,
            streak: 0,
            jumps: 0,
            at: O,
            from: O,
            yaw: 0.,
            squat: false,
        }
    }
}
/// Take one of `n` cards that is not among those already `out`, and never the `last` one
/// again. When all of them are out, shuffle.
fn deal(out: &mut u32, last: u32, n: u32, luck: f32) -> u32 {
    for _ in 0..2 {
        let left: Vec<u32> = (0..n).filter(|i| *out & 1 << i == 0 && *i != last).collect();
        if let Some(&card) = left.get((luck * left.len() as f32) as usize).or(left.last()) {
            *out |= 1 << card;
            return card;
        }
        *out = 0;
    }
    0
}
/// Small numbers are spoken.
fn spoken(n: u32) -> String {
    const NAMES: [&str; 13] = [
        "NONE", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE", "TEN", "ELEVEN", "TWELVE",
    ];
    NAMES.get(n as usize).map_or_else(|| n.to_string(), |s| s.to_string())
}
/// Break a message into two lines of similar length, if it's too long for one.
pub fn lines(s: &str) -> (&str, &str) {
    if s.len() <= 9 {
        return (s, "");
    }
    s.match_indices(' ')
        .map(|(i, _)| (&s[..i], &s[i + 1..]))
        .min_by_key(|(a, b)| a.len().max(b.len()))
        .unwrap_or((s, ""))
}

impl Rift {
    /// Start over. Nobody and nothing comes twice in a row.
    pub fn open(&mut self, seed: u32, at: V, deed: Deed) {
        let luck = |k: u32| chance(seed.wrapping_add(k));
        // Attention: every jump is noticed, a hurried one much more.
        let haste = (1. - self.age / HASTE).clamp(0., 1.);
        self.streak = if haste > 0. { self.streak + 1 } else { 1 };
        self.heed = (self.heed + 0.05 + 0.165 * haste).min(1.);
        self.jumps += 1;
        // The way everybody knows stays the most frequent one. The others are dealt out.
        let last = self.tear;
        self.tear = if last != 0 && luck(41) < 0.42 {
            0
        } else {
            1 + deal(&mut self.used, last.wrapping_sub(1), TEARS - 1, luck(43))
        };
        // Half of the time it comes together the way it fell apart.
        let join = if luck(47) < 0.5 { [0, 1, 0, 2, 6, 5, 7, 4, 3][self.tear as usize] } else { (luck(53) * JOINS as f32) as u32 % JOINS };
        self.join = if join == self.join { (join + 1 + (luck(59) * 6.9) as u32) % JOINS } else { join };
        // Beneath the usual way lies the usual world more often than not. None of the
        // others comes twice in a row.
        let world = if luck(67) < if self.tear == 0 { 0.6 } else { 0.3 } { 0 } else { 1 + (luck(73) * (WORLDS - 1) as f32) as u32 % (WORLDS - 1) };
        self.world = if world != 0 && world == self.world { world % (WORLDS - 1) + 1 } else { world };
        // An attentive program likes to talk.
        let talk = self.heed > 0.45 && self.visitor != who::WORD && luck(61) < 0.3;
        self.visitor = if self.walker() <= NEAR {
            who::VOSS
        } else if talk {
            who::WORD
        } else {
            deal(&mut self.dealt, self.visitor, who::DECK, luck(11))
        };
        self.word = self.choose(deed, luck(23), luck(29));
        self.seed = seed;
        self.at = at;
        self.age = 0.;
    }
    /// Which of the words fits. The one of the last jump is never repeated.
    fn choose(&self, deed: Deed, luck: f32, talk: f32) -> u32 {
        let fits = |word: u32| match word {
            8 => self.streak >= 2,
            9 => (3..=12).contains(&self.streak),
            10 => deed.roof,
            11 => deed.seen,
            12 => deed.dark && !deed.roof,
            13 => deed.air,
            14 => deed.up > 2.5,
            15 => self.jumps >= 13,
            16 => self.streak >= 4,
            17 => deed.killed,
            18 => self.heed > 0.75 && !deed.seen,
            19 => self.heed > 0.6,
            _ => word < PLAIN,
        };
        let known = PLAIN..WORDS.len() as u32;
        let about = if self.heed > 0.3 && talk < 0.35 + self.heed { known } else { 0..PLAIN };
        let list: Vec<u32> = about.filter(|w| *w != self.word && fits(*w)).collect();
        let list = if list.is_empty() { (0..PLAIN).filter(|w| *w != self.word).collect() } else { list };
        list[(luck * list.len() as f32) as usize % list.len()]
    }
    /// The word of this jump, with the numbers filled in.
    pub fn says(&self) -> String {
        WORDS[self.word as usize % WORDS.len()]
            .replace('#', &spoken(self.streak))
            .replace('%', &spoken(self.jumps))
    }
    /// How many metres in front of the player the walker stands.
    pub fn walker(&self) -> f32 {
        let steps = ((FAR - NEAR) / STEP).ceil() as u32 + 1;
        FAR - STEP * (self.jumps % steps) as f32
    }
    /// Is there anything to see on the whole picture?
    pub fn active(&self) -> bool {
        self.age < LENGTH
    }
    /// Move on. True in the one step in which the world comes back together.
    pub fn step(&mut self, dt: f32) -> bool {
        self.heed = (self.heed - dt / DOZE).max(0.);
        let before = self.age;
        self.age = (self.age + dt).min(9.);
        before < LANDING && self.age >= LANDING
    }
    /// What is wrong in the world right now, how strongly (0 to 1), and a number that is
    /// different for every such moment. The calm version lasts longer, but fades.
    pub fn slip(&self, calm: bool) -> Option<(Slip, f32, u32)> {
        if self.active() || self.age > QUIET + 1. {
            return None;
        }
        // One to three moments after a jump, more of them the more awake the program is.
        let count = 1 + (chance(self.seed.wrapping_add(71)) * (1.2 + 1.8 * self.heed)) as u32;
        (0..count.min(3)).find_map(|i| {
            let luck = |k: u32| chance(self.seed.wrapping_mul(31).wrapping_add(i * 97 + k));
            use Slip::*;
            // The display is slower, because it has to be read.
            let kind = [Block, Sky, Lamps, Person, Sign, Display, Block, Sign][(luck(1) * 8.) as usize % 8];
            let begin = LENGTH + 0.14 + (i as f32 + luck(2)) * (QUIET - LENGTH - 0.2) / count as f32;
            let long = match (kind, calm) {
                (Display, _) => 0.7,
                (Sign, false) => 0.10 + 0.09 * luck(3),
                (_, false) => 0.035 + 0.05 * luck(3),
                (_, true) => 0.6,
            };
            let t = (self.age - begin) / long;
            if !(0. ..1.).contains(&t) {
                return None;
            }
            // The display counts down instead: the rest of it that is still wrong.
            let strength = if kind == Display { 1. - t } else if calm { (t * std::f32::consts::PI).sin() * 0.6 } else { 1. };
            Some((kind, strength, self.seed.wrapping_add(i * 7)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One arrival per jump, everything over in time, and always somebody else.
    #[test]
    fn every_jump_lands_once_and_shows_somebody_new() {
        let mut r = Rift::default();
        assert!(!r.active() && !r.step(0.01));
        for i in 0..200 {
            let old = r.clone();
            r.open(i * 77, O, Deed { seen: i % 3 == 0, up: (i % 7) as f32, ..Deed::default() });
            assert!(r.visitor != old.visitor && r.visitor <= who::VOSS);
            assert!(r.word != old.word && (r.word as usize) < WORDS.len());
            assert!(r.tear != old.tear && r.tear < TEARS);
            assert!(r.join != old.join && r.join < JOINS);
            assert!((r.world == 0 || r.world != old.world) && r.world < WORLDS);
            let landings = (0..60).filter(|_| r.step(1. / 120.)).count();
            assert!(landings == 1 && !r.active());
        }
    }

    /// Everybody has been there before anybody comes back, and the way of falling apart
    /// that everybody knows stays the most frequent one.
    #[test]
    fn visitors_are_dealt_like_cards() {
        let mut r = Rift::default();
        let (mut seen, mut ways, mut worlds) = ([0; 14], [0; TEARS as usize], [0; WORLDS as usize]);
        for i in 0..400 {
            r.age = 9.;
            r.heed = 0.;
            r.open(i * 131 + 5, O, Deed::default());
            seen[r.visitor as usize] += 1;
            ways[r.tear as usize] += 1;
            worlds[r.world as usize] += 1;
        }
        let (few, many) = (seen[..13].iter().min().unwrap(), seen[..13].iter().max().unwrap());
        assert!(many - few <= 3, "{seen:?}");
        assert!((5..12).contains(&seen[13]), "Voss came {} times", seen[13]);
        assert!(ways.iter().all(|n| *n > 15) && ways[0] == *ways.iter().max().unwrap(), "{ways:?}");
        assert!(worlds.iter().all(|n| *n > 50) && worlds[0] == *worlds.iter().max().unwrap(), "{worlds:?}");
    }

    /// Haste wakes the program up, rest puts it back to sleep.
    #[test]
    fn haste_is_noticed_and_rest_forgotten() {
        let jump = |r: &mut Rift, i: u32, pause: f32| {
            r.open(i * 7 + 1, O, Deed::default());
            for _ in 0..(pause * 120.) as u32 {
                r.step(1. / 120.);
            }
        };
        let (mut hasty, mut slow) = (Rift::default(), Rift::default());
        for i in 0..5 {
            jump(&mut hasty, i, 0.5);
            jump(&mut slow, i, 8.);
        }
        assert!(hasty.heed > 0.7 && hasty.streak == 5, "{} {}", hasty.heed, hasty.streak);
        assert!(slow.heed < 0.1 && slow.streak == 1);
        (0..40 * 120).for_each(|_| _ = hasty.step(1. / 120.));
        assert_eq!(hasty.heed, 0.);
    }

    /// The walker comes closer with every jump, never by more than a step.
    #[test]
    fn the_walker_comes_closer() {
        let mut r = Rift::default();
        let mut last = r.walker();
        for i in 0..35 {
            r.open(i, O, Deed::default());
            assert!(r.walker() < last && last - r.walker() < 0.8 && r.walker() > NEAR);
            last = r.walker();
        }
        // The next jump brings him here.
        r.open(99, O, Deed::default());
        assert_eq!(r.visitor, who::VOSS);
    }

    /// Messages fit on the sheet of letters, in two lines of at most twelve.
    #[test]
    fn every_message_fits_on_two_lines() {
        for word in 0..WORDS.len() as u32 {
            let r = Rift { word, streak: 12, jumps: 1387, ..Rift::default() };
            let all = r.says();
            let (a, b) = lines(&all);
            assert!(a.len().max(b.len()) <= 12 && all.len() <= 24, "{all}");
            assert!(all.bytes().all(|c| c == b' ' || c.is_ascii_uppercase() || c.is_ascii_digit()));
        }
    }

    /// Aftershocks are rare, short and over in time.
    #[test]
    fn aftershocks_are_rare() {
        let (mut wrong, mut all, mut kinds) = (0, 0, Vec::new());
        for seed in 0..200 {
            let mut r = Rift::default();
            r.open(seed * 7 + 1, O, Deed::default());
            while r.age < 8. {
                r.step(1. / 60.);
                all += (r.age < QUIET) as u32;
                if let Some((kind, strength, _)) = r.slip(false) {
                    assert!(!r.active() && (strength == 1. || kind == Slip::Display) && r.age < QUIET + 0.8);
                    wrong += 1;
                    if !kinds.contains(&kind) {
                        kinds.push(kind);
                    }
                }
            }
        }
        assert_eq!(kinds.len(), 6);
        assert!(wrong > 0 && wrong * 8 < all, "{wrong} of {all}");
    }

    /// The camera leaves softly, never turns back and ends at the body.
    #[test]
    fn the_flight_is_smooth_and_ends_at_the_body() {
        let mut g = Game::new();
        g.menu = false;
        g.pitch = 0.;
        let start = g.eye();
        assert!(g.glitch());
        assert!((g.eye() + g.warp.0 - start).len() < 0.01);
        let mut last = g.lag();
        assert!(last > 0.99);
        for _ in 0..30 {
            g.tick(1. / 120., &[0; 512]);
            assert!(g.lag() <= last && last - g.lag() < 0.13, "{last} {}", g.lag());
            last = g.lag();
        }
        assert_eq!(last, 0.);
    }
}

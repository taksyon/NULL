//! Which key does what.
//!
//! The rest of the game only knows the usual keys: `game.rs` looks for the number
//! of W to walk forwards. This table sits between the keyboard and the game and
//! translates, so a player who moved "forward" to the arrow key sends the game a W.
//! That keeps every rule, test and replay independent of what somebody prefers.
//!
//! Numbers below [`MOUSE`] are SDL scancodes, which describe a place on the
//! keyboard rather than a letter. Mouse buttons follow after it.
use super::Game;
use std::ffi::{c_char, CStr};

/// Mouse button `b` counts as input `MOUSE + b`. 1 left, 2 middle, 3 right, and
/// most mice have a 4 and a 5 by the thumb. Some have a dozen more.
pub const MOUSE: i32 = 300;
/// A thumb button that is held down for a moment is an input of its own,
/// `LONG + b`. That way two buttons are enough for four powers.
pub const LONG: i32 = 400;
/// SDL tells apart this many mouse buttons.
const BUTTONS: i32 = 31;
/// Seconds until a press counts as holding.
pub const PATIENCE: f32 = 0.22;

/// Whether an input is a mouse button beyond the usual three, tapped or held.
fn thumb(input: i32) -> bool {
    (MOUSE + 4..=MOUSE + BUTTONS).contains(&input) || long(input)
}
fn long(input: i32) -> bool {
    (LONG + 4..=LONG + BUTTONS).contains(&input)
}
/// The five powers. They happen in an instant, so only they can wait for a tap
/// to end or a hold to last. Everything else needs to know at once.
fn power(code: i32) -> bool {
    (30..=34).contains(&code)
}

/// The game's own numbers for things that are not plain key presses.
pub const FIRE: i32 = MOUSE + 1;
pub const BLOCK: i32 = MOUSE + 2;
pub const BLOCK_TOO: i32 = 226;
pub const AIM: i32 = MOUSE + 3;

/// Something the player can do: its name, the game's number for it, the key it
/// is on when the game is new, and a line of help.
///
/// The number is what the rules look for. It is where the key was in the first
/// version and never changes, so rules, tests and replays do not care where the
/// key is today.
pub struct Action(pub &'static str, pub i32, i32, pub &'static str);

/// Every action that can be moved to another key, in the order of the menu.
pub const ACTIONS: [Action; 33] = [
    Action("FORWARD", 26, 26, "WALK. IN THE MENUS THE ARROWS AND WASD ALWAYS WORK"),
    Action("BACK", 22, 22, "WALK BACKWARDS"),
    Action("LEFT", 4, 4, "STEP LEFT"),
    Action("RIGHT", 7, 7, "STEP RIGHT"),
    Action("JUMP", 44, 44, "HOLD IT WHILE MOVING FORWARD TO CLIMB A LEDGE"),
    Action("SPRINT", 225, 225, "FAST AND LOUD. CROUCH WHILE SPRINTING TO SLIDE"),
    Action("CROUCH", SNEAK, 6, "PRESS TO CROUCH, PRESS AGAIN TO STAND"),
    Action("CROUCH, HOLD", 224, 224, "CROUCHED FOR AS LONG AS YOU HOLD IT"),
    Action("LEAN LEFT", 29, 20, "LOOK AROUND A CORNER"),
    Action("LEAN RIGHT", 27, 8, "LOOK AROUND A CORNER"),
    Action("USE", 8, 9, "DOORS, SWITCHES, LOOT, PEOPLE. HOLD IT AND TURN THE WHEEL TO LOOK CLOSER"),
    Action("BLADE", 9, 27, "STRIKE. FROM BEHIND OR ABOVE IT KILLS AT ONCE"),
    Action("SUBDUE", 10, 10, "FROM BEHIND: CHOKE. FROM ABOVE: KNOCK OUT"),
    Action("FIRE", FIRE, FIRE, "THE LAUNCHER ON YOUR WRIST"),
    Action("NEXT ROUND", 20, 21, "THE MOUSE WHEEL DOES THIS IN BOTH DIRECTIONS, UNLESS USE IS HELD"),
    Action("AIM GLITCH", AIM, AIM, "HOLD TO CHOOSE A PLACE, LET GO TO BE THERE"),
    Action("BLOCK", BLOCK, BLOCK, "HOLD TO BLOCK. TAP JUST BEFORE A BLOW TO PARRY"),
    Action("BLOCK, TOO", BLOCK_TOO, BLOCK_TOO, "A SECOND KEY FOR THE SAME THING"),
    Action("UPGRADES", 43, 43, "SPEND CREDITS AND SHARDS"),
    Action("OBJECTIVES", 13, 13, "WHAT THERE IS TO DO"),
    Action("CAMERA", 25, 23, "FIRST OR THIRD PERSON"),
    Action("SHOULDER", 5, 5, "IN THIRD PERSON: LOOK OVER THE OTHER SHOULDER"),
    Action("GLITCH", 30, 30, "JUMP THROUGH SPACE AT ONCE, WITHOUT AIMING"),
    Action("OVERCLOCK", 31, 31, "SLOW THE WORLD DOWN"),
    Action("GHOSTWIRE", 32, 32, "HACK WHAT YOU LOOK AT"),
    Action("IMPULSE", 33, 33, "A SHOVE THAT THROWS PEOPLE AND BREAKS GLASS"),
    Action("BLACKOUT", 34, 34, "FADE FROM SIGHT"),
    Action("OVERCLOCK, MOUSE", 31, MOUSE + 4, "SLOW THE WORLD DOWN, WITH A THUMB BUTTON. TAP OR HOLD"),
    Action("GHOSTWIRE, MOUSE", 32, LONG + 4, "HACK WHAT YOU LOOK AT, WITH A THUMB BUTTON. TAP OR HOLD"),
    Action("IMPULSE, MOUSE", 33, MOUSE + 5, "A SHOVE, WITH A THUMB BUTTON. TAP OR HOLD"),
    Action("BLACKOUT, MOUSE", 34, LONG + 5, "FADE FROM SIGHT, WITH A THUMB BUTTON. TAP OR HOLD"),
    Action("GHOSTWIRE, EXTRA", 32, MOUSE + 6, "FOR A MOUSE WITH MORE THAN TWO THUMB BUTTONS"),
    Action("BLACKOUT, EXTRA", 34, MOUSE + 7, "FOR A MOUSE WITH MORE THAN TWO THUMB BUTTONS"),
];
/// The crouch that stays until the key is pressed again. As a held key the game
/// takes the same number for an ordinary crouch.
pub const SNEAK: i32 = 6;
/// Where [`Keys::held`] tells that the key for [`SNEAK`] is down. Only somebody who
/// flies (cheats.rs) wants to know: it takes them down.
pub const DUCK: usize = 500;
/// From here on the list holds second inputs for the powers. They take only
/// thumb buttons, and may be left without one.
const SPARE: usize = 27;

/// The player's choice of inputs.
#[derive(Clone, PartialEq, Debug)]
pub struct Keys {
    /// The input for each action in [`ACTIONS`]. 0 is none.
    now: [i32; ACTIONS.len()],
    /// What those inputs are called, for prompts.
    names: Vec<String>,
}

impl Default for Keys {
    fn default() -> Self {
        let mut keys = Self { now: [0; ACTIONS.len()], names: vec![String::new(); ACTIONS.len()] };
        for (i, a) in ACTIONS.iter().enumerate() {
            keys.put(i, a.2);
        }
        keys
    }
}

impl Keys {
    fn put(&mut self, action: usize, input: i32) {
        self.now[action] = input;
        self.names[action] = name(input);
    }
    /// Whether an action could live with an input.
    fn fits(action: usize, input: i32) -> bool {
        if action >= SPARE {
            return input == 0 || thumb(input);
        }
        (4..=231).contains(&input) && !matches!(input, 41 | 58..=69)
            || (MOUSE + 1..=MOUSE + BUTTONS).contains(&input)
            || long(input) && power(ACTIONS[action].1)
    }
    /// Give an action a new input. If another action had it, the two swap, so
    /// nothing is ever left without a key. Escape and the F keys are not for sale.
    /// Only the second inputs of the powers simply lose theirs.
    pub fn bind(&mut self, action: usize, input: i32) -> bool {
        if input == 0 || action >= ACTIONS.len() || !Self::fits(action, input) {
            return false;
        }
        let old = self.now[action];
        if let Some(other) = self.now.iter().position(|k| *k == input).filter(|o| *o != action) {
            if Self::fits(other, old) {
                self.put(other, old);
            } else if other >= SPARE {
                self.put(other, 0);
            } else {
                return false;
            }
        }
        self.put(action, input);
        true
    }
    /// Whether an action can also sit on holding a thumb button.
    pub fn can_wait(action: usize) -> bool {
        ACTIONS.get(action).is_some_and(|a| power(a.1))
    }
    /// What an input means to the game. A key that lost its job means nothing.
    pub fn meaning(&self, input: i32) -> i32 {
        match self.now.iter().position(|k| *k == input && input != 0) {
            Some(i) => ACTIONS[i].1,
            // Keys without a job, like the arrows, go through as they are. Numbers
            // that the game would take for an action do not.
            None if ACTIONS.iter().any(|a| a.1 == input) || input == 21 => 0,
            None => input,
        }
    }
    /// What a key on the keyboard means at this moment. Some screens listen to
    /// fixed keys, whatever the player has put on them.
    pub fn heard(&self, input: i32, g: &Game) -> i32 {
        let code = self.meaning(input);
        if g.won || g.hp <= 0. {
            // R starts again, also while it stands for the next round in play.
            return input;
        }
        if g.reading.is_some() {
            // E, Enter, Escape and Space close a document, and so does USE.
            return if matches!(input, 8 | 40 | 41 | 44) { input } else { code };
        }
        // Every key belongs to the piano, by its place (piano.rs).
        if g.piano.seated && !g.shop {
            return super::piano::OWN + input;
        }
        // Arrows, WASD, Enter, Space and the numbers in the upgrade screen.
        let fixed = matches!(input, 79..=82 | 4 | 7 | 22 | 26 | 30..=34 | 40 | 44);
        if g.shop && code != 43 && fixed {
            return input;
        }
        code
    }
    /// Which keys the game should see as held down. `mouse` has one bit for every
    /// button, starting with the left.
    pub fn held(&self, keyboard: &[u8], mouse: u32) -> [u8; 512] {
        let mut out = [0; 512];
        for (now, action) in self.now.iter().zip(&ACTIONS) {
            // Powers act once, when they are pressed.
            if *now == 0 || power(action.1) {
                continue;
            }
            let down = if *now > MOUSE {
                mouse >> (now - MOUSE - 1) & 1 == 1
            } else {
                keyboard.get(*now as usize).is_some_and(|k| *k != 0)
            };
            // The lasting crouch also acts once. As a held key it only leaves a note.
            out[if action.1 == SNEAK { DUCK } else { action.1 as usize }] |= down as u8;
        }
        out
    }
    /// The name of the key for an action.
    pub fn name(&self, action: usize) -> &str {
        &self.names[action]
    }
    /// The thumb button for a power: which one, and whether to hold it.
    pub fn thumb(&self, code: i32) -> Option<(i32, bool)> {
        let found = self.now.iter().zip(&ACTIONS).find(|(now, a)| a.1 == code && thumb(**now));
        found.map(|(now, _)| if long(*now) { (now - LONG, true) } else { (now - MOUSE, false) })
    }
    /// Fill in a text for the screen: "[USE] TO LEAVE" becomes "F TO LEAVE".
    pub fn spell(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (action, name) in ACTIONS.iter().zip(&self.names) {
            if !out.contains('[') {
                break;
            }
            out = out.replace(&format!("[{}]", action.0), name);
        }
        out
    }
    /// One line per action that was moved, for the options file.
    pub fn write(&self) -> String {
        let moved = self.now.iter().zip(&ACTIONS).filter(|(now, a)| **now != a.2);
        moved.map(|(now, a)| format!("key {now} {}\n", a.0)).collect()
    }
    /// Read back what follows the word "key" on such a line.
    pub fn read(&mut self, line: &str) {
        let Some((input, action)) = line.split_once(' ') else { return };
        // This one had another name in the first version.
        let action = if action.trim() == "CROUCH, TOO" { "CROUCH, HOLD" } else { action.trim() };
        let action = ACTIONS.iter().position(|a| a.0 == action);
        let (Ok(input), Some(action)) = (input.parse(), action) else { return };
        if !Self::fits(action, input) {
            return;
        }
        // Whoever has it now gets another one on a later line. See `mend`.
        if let Some(other) = self.now.iter().position(|k| *k == input && input != 0) {
            self.put(other, self.now[action]);
        }
        self.put(action, input);
    }
    /// After the whole file. A file from before the thumb buttons can have taken one
    /// away from a power, which then does without. A file that somebody edited by
    /// hand can leave an action on an input that it can not use. Then everything
    /// goes back to normal.
    pub fn mend(&mut self) {
        for i in SPARE..ACTIONS.len() {
            if !Self::fits(i, self.now[i]) {
                self.put(i, 0);
            }
        }
        if (0..ACTIONS.len()).any(|i| !Self::fits(i, self.now[i])) {
            *self = Self::default();
        }
    }
}

/// A thumb button that is down and has not decided yet between tap and hold.
#[derive(Default)]
pub struct Thumb {
    /// Which button, and for how many seconds.
    down: Option<(i32, f32)>,
}
impl Thumb {
    /// A mouse button went down. Returns what happens at once, if anything.
    pub fn press(&mut self, button: i32, keys: &Keys) -> Option<i32> {
        let (tap, hold) = (keys.meaning(MOUSE + button), keys.meaning(LONG + button));
        if !power(hold) {
            return Some(tap);
        }
        // Two meanings: wait and see. What is no power never waits.
        self.down = Some((button, 0.));
        (!power(tap)).then_some(tap)
    }
    /// Another thumb button goes down while one is still undecided. That makes the
    /// first one a tap. Firing or aiming meanwhile changes nothing.
    pub fn overtaken(&mut self, button: i32, keys: &Keys) -> Option<i32> {
        if !power(keys.meaning(LONG + button)) {
            return None;
        }
        let (first, _) = self.down.take_if(|d| d.0 != button)?;
        Some(keys.meaning(MOUSE + first)).filter(|c| power(*c))
    }
    /// The button came up again. A short press was a tap.
    pub fn release(&mut self, button: i32, keys: &Keys) -> Option<i32> {
        self.down.take_if(|d| d.0 == button)?;
        Some(keys.meaning(MOUSE + button)).filter(|c| power(*c))
    }
    /// Time goes by. Returns the power of a button that was held long enough.
    pub fn pass(&mut self, seconds: f32, keys: &Keys) -> Option<i32> {
        let (button, time) = self.down.as_mut()?;
        *time += seconds;
        if *time < PATIENCE {
            return None;
        }
        let code = keys.meaning(LONG + *button);
        self.down = None;
        Some(code)
    }
    /// A menu opened, or the like.
    pub fn forget(&mut self) {
        self.down = None;
    }
    /// Which power is on its way, and how far, 0 to 1. Very short presses are
    /// left out, so that a tap does not flicker.
    pub fn progress(&self, keys: &Keys) -> Option<(i32, f32)> {
        let (button, time) = self.down?;
        (time > 0.05).then(|| (keys.meaning(LONG + button), (time / PATIENCE).min(1.)))
    }
    /// The controls page asks for a button: `LONG + b` or `MOUSE + b`, once it is
    /// clear which. Starts with `ask`, ends with `pass_ask` or `release_ask`.
    pub fn ask(&mut self, button: i32) {
        self.down = Some((button, 0.));
    }
    pub fn pass_ask(&mut self, seconds: f32) -> Option<i32> {
        let (button, time) = self.down.as_mut()?;
        *time += seconds;
        let input = LONG + *button;
        // A little longer than in play. Nobody should get this by accident.
        if *time < PATIENCE * 1.6 {
            return None;
        }
        self.down = None;
        Some(input)
    }
    pub fn release_ask(&mut self, button: i32) -> Option<i32> {
        self.down.take_if(|d| d.0 == button).map(|d| MOUSE + d.0)
    }
}

extern "C" {
    fn SDL_GetKeyFromScancode(code: i32) -> i32;
    fn SDL_GetKeyName(key: i32) -> *const c_char;
}

/// What is printed on a key, in capitals, on the player's own keyboard layout.
pub fn name(input: i32) -> String {
    if input == 0 {
        return "-".into();
    }
    if long(input) {
        return format!("HOLD MOUSE {}", input - LONG);
    }
    match input - MOUSE {
        1 => return "LEFT MOUSE".into(),
        2 => return "MIDDLE MOUSE".into(),
        3 => return "RIGHT MOUSE".into(),
        n if n > 3 => return format!("MOUSE {n}"),
        _ => {}
    }
    // SAFETY: SDL returns a valid string for any number, empty if it has no name.
    // It stays valid until the next call, and it is copied right here.
    let said = unsafe { CStr::from_ptr(SDL_GetKeyName(SDL_GetKeyFromScancode(input))) };
    let said = said.to_string_lossy().to_uppercase();
    // The game's own font has no accents.
    if said.is_empty() || !said.bytes().all(|b| (b' '..=b'~').contains(&b)) {
        return format!("KEY {input}");
    }
    said.replace("LEFT ", "L ").replace("RIGHT ", "R ")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn find(name: &str) -> usize {
        ACTIONS.iter().position(|a| a.0 == name).unwrap()
    }

    /// The input an action has in a new game.
    fn usual(name: &str) -> i32 {
        ACTIONS[find(name)].2
    }

    #[test]
    fn usual_keys_reach_the_game_as_its_own_numbers() {
        let keys = Keys::default();
        for a in &ACTIONS {
            assert_eq!(keys.meaning(a.2), a.1, "{}", a.0);
        }
        // F uses, X cuts, Q and E lean, R changes the round, T the camera.
        let real = [(9, 8), (27, 9), (20, 29), (8, 27), (21, 20), (23, 25), (6, SNEAK), (224, 224)];
        for (key, code) in real {
            assert_eq!(keys.meaning(key), code);
        }
        // Keys without a job, like the arrows in a list, pass as well. The old
        // places of an action no longer do anything.
        assert_eq!((keys.meaning(82), keys.meaning(25), keys.meaning(29)), (82, 0, 0));
        assert_eq!(keys.write(), "");
        assert_eq!(keys.spell("[USE]  /  OPEN   [JUMP] [CROUCH, HOLD]"), "F  /  OPEN   SPACE L CTRL");
        // No input serves two actions, and no name appears twice.
        for (i, a) in ACTIONS.iter().enumerate() {
            assert!(ACTIONS[..i].iter().all(|b| b.2 != a.2 && b.0 != a.0));
            assert_eq!(i >= SPARE, thumb(a.2));
        }
    }

    #[test]
    fn moved_keys_swap_and_survive_the_file() {
        let mut keys = Keys::default();
        // Use on R, then forward on the thumb button, then use where blade was.
        assert!(keys.bind(find("USE"), 21));
        assert!(keys.bind(find("FORWARD"), MOUSE + 4));
        assert_eq!((keys.meaning(21), keys.meaning(9), keys.meaning(MOUSE + 4), keys.meaning(26)), (8, 20, 26, 0));
        // The power that was on the thumb button still has its number key.
        assert_eq!((keys.thumb(31), keys.meaning(31)), (None, 31));
        assert!(keys.bind(find("USE"), 27));
        assert_eq!((keys.meaning(27), keys.meaning(21)), (8, 9));
        assert!(!keys.bind(find("USE"), 41) && !keys.bind(find("USE"), 62) && !keys.bind(find("USE"), LONG + 6));
        let mut keyboard = [0; 512];
        keyboard[26] = 1;
        assert_eq!(keys.held(&keyboard, 0)[26], 0);
        assert_eq!(keys.held(&[0; 512], 0b1000)[26], 1);
        let mut again = reread(&keys);
        assert_eq!(again, keys);
        again.read("nonsense");
        again.read("99999 USE");
        again.mend();
        assert_eq!(again, keys);
    }
    fn reread(keys: &Keys) -> Keys {
        let mut again = Keys::default();
        for line in keys.write().lines() {
            again.read(line.strip_prefix("key ").unwrap());
        }
        again.mend();
        again
    }

    /// The blade was on V until X became free. Files only hold what was moved, so a file from
    /// then can have something else on X, or something on V where the blade used to be.
    #[test]
    fn a_file_from_when_the_blade_was_on_v_leaves_every_action_a_key() {
        for lines in [&["27 CAMERA"][..], &["25 USE", "9 BLADE"], &["25 CAMERA", "23 BLADE"], &["27 BLADE"], &["27 USE", "25 LEAN LEFT"]] {
            let mut keys = Keys::default();
            lines.iter().for_each(|l| keys.read(l));
            keys.mend();
            for line in lines {
                let (input, action) = line.split_once(' ').unwrap();
                assert_eq!(keys.now[find(action)], input.parse::<i32>().unwrap(), "{lines:?}");
            }
            for (i, now) in keys.now[..SPARE].iter().enumerate() {
                assert!(*now != 0 && !keys.now[..i].contains(now), "{lines:?}: {}", ACTIONS[i].0);
            }
        }
    }

    /// Whatever somebody does in the menu: every action keeps an input it can use,
    /// none has two, and the file brings all of it back.
    #[test]
    fn no_way_of_moving_keys_breaks_anything() {
        let (mut keys, mut dice) = (Keys::default(), 7u32);
        for _ in 0..4000 {
            let mut roll = |n: u32| {
                dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
                ((dice >> 12) % n) as i32
            };
            let input = [4 + roll(60), MOUSE + 1 + roll(16), LONG + 4 + roll(12)][roll(3) as usize];
            keys.bind(roll(ACTIONS.len() as u32) as usize, input);
            for (i, k) in keys.now.iter().enumerate() {
                assert!(Keys::fits(i, *k) && (*k != 0 || i >= SPARE));
                assert!(*k == 0 || !keys.now[..i].contains(k));
            }
            assert_eq!(reread(&keys), keys);
        }
    }

    #[test]
    fn files_of_the_first_version_still_load() {
        let mut keys = Keys::default();
        for line in ["30 CROUCH, TOO", "224 GLITCH", "304 USE"] {
            keys.read(line);
        }
        keys.mend();
        assert_eq!((keys.meaning(30), keys.meaning(224), keys.meaning(MOUSE + 4)), (224, 30, 8));
        // Nonsense by hand: two actions that want the same, one left with nothing.
        let mut odd = Keys::default();
        for line in ["404 GHOSTWIRE", "0 GHOSTWIRE, MOUSE", "0 USE", "404 JUMP"] {
            odd.read(line);
        }
        odd.mend();
        assert!((0..ACTIONS.len()).all(|i| Keys::fits(i, odd.now[i])));
    }

    #[test]
    fn two_thumb_buttons_are_enough_for_four_powers() {
        let (keys, mut thumb) = (Keys::default(), Thumb::default());
        for (button, tap, hold) in [(4, 31, 32), (5, 33, 34)] {
            // A tap acts when the button comes up, and only once.
            assert_eq!(thumb.press(button, &keys), None);
            assert_eq!(thumb.pass(0.1, &keys), None);
            assert_eq!(thumb.progress(&keys).map(|p| p.0), Some(hold));
            assert_eq!(thumb.release(button, &keys), Some(tap));
            assert_eq!(thumb.release(button, &keys), None);
            // Holding acts as soon as the time is up, and letting go adds nothing.
            assert_eq!(thumb.press(button, &keys), None);
            assert_eq!(thumb.pass(0.2, &keys), None);
            assert_eq!(thumb.pass(0.03, &keys), Some(hold));
            assert_eq!(thumb.pass(1., &keys), None);
            assert_eq!(thumb.release(button, &keys), None);
        }
        // More buttons act at once, and so does the rest of the mouse.
        for (button, code) in [(6, 32), (7, 34), (1, FIRE), (3, AIM), (2, BLOCK)] {
            assert_eq!(thumb.press(button, &keys), Some(code));
            assert_eq!(thumb.release(button, &keys), None);
        }
        // Without anything to hold for, a tap does not wait either.
        let mut one = Keys::default();
        assert!(one.bind(find("GHOSTWIRE, MOUSE"), MOUSE + 12));
        assert_eq!((thumb.press(4, &one), thumb.press(12, &one)), (Some(31), Some(32)));
        assert_eq!((one.thumb(32), keys.thumb(32), keys.thumb(33)), (Some((12, false)), Some((4, true)), Some((5, false))));
        // Jumping on the same button does not wait for the power behind it.
        assert!(one.bind(find("GHOSTWIRE, MOUSE"), LONG + 4) && one.bind(find("JUMP"), MOUSE + 4));
        assert_eq!(thumb.press(4, &one), Some(44));
        assert_eq!(thumb.release(4, &one), None);
    }

    #[test]
    fn fixed_keys_work_on_every_screen() {
        let keys = Keys::default();
        let mut g = Game::new();
        g.menu = false;
        // In play R is the next round.
        g.key(keys.heard(21, &g));
        assert_eq!((g.round, g.hp > 0.), (1, true));
        // A document closes with F, E, Space, Enter and Escape.
        for key in [usual("USE"), 8, 44, 40, 41] {
            g.reading = Some(0);
            g.key(keys.heard(key, &g));
            assert!(g.reading.is_none() && !g.menu, "{key}");
        }
        // Upgrades: arrows, WASD, Enter, and F like everywhere else.
        g.key(keys.heard(43, &g));
        g.credits = 100;
        g.key(keys.heard(81, &g));
        g.key(keys.heard(22, &g));
        assert_eq!(g.cursor, 2);
        g.key(keys.heard(usual("USE"), &g));
        g.key(keys.heard(26, &g));
        g.key(keys.heard(40, &g));
        assert!(g.owned[2] && g.owned[1]);
        g.key(keys.heard(43, &g));
        assert!(!g.shop);
        // A camera feed ends with F or Space.
        for key in [usual("USE"), 44] {
            g.remote = Some(0);
            g.key(keys.heard(key, &g));
            assert!(g.remote.is_none());
        }
        // After death R starts again, and Q does not.
        g.hp = 0.;
        g.key(keys.heard(20, &g));
        assert!(g.hp <= 0.);
        g.key(keys.heard(21, &g));
        assert!(g.hp > 0. && !g.menu);
    }
}

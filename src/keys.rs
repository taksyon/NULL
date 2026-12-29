//! Which key does what.
//!
//! The rest of the game only knows the usual keys: `game.rs` looks for the number
//! of W to walk forwards. This table sits between the keyboard and the game and
//! translates, so a player who moved "forward" to the arrow key sends the game a W.
//! That keeps every rule, test and replay independent of what somebody prefers.
//!
//! Numbers below [`MOUSE`] are SDL scancodes, which describe a place on the
//! keyboard rather than a letter. Mouse buttons follow after it.
use std::ffi::{c_char, CStr};

/// Mouse button `b` counts as input `MOUSE + b`. 1 left, 2 middle, 3 right, and
/// most mice have a 4 and a 5 by the thumb.
pub const MOUSE: i32 = 300;

/// The game's own numbers for things that are not plain key presses.
pub const FIRE: i32 = MOUSE + 1;
pub const BLOCK: i32 = MOUSE + 2;
pub const BLOCK_TOO: i32 = 226;
pub const AIM: i32 = MOUSE + 3;

/// Something the player can do: its name, its usual input, and a line of help.
pub struct Action(pub &'static str, i32, pub &'static str);

/// Every action that can be moved to another key, in the order of the menu.
pub const ACTIONS: [Action; 27] = [
    Action("FORWARD", 26, "WALK. IN THE MENUS THE ARROWS AND WASD ALWAYS WORK"),
    Action("BACK", 22, "WALK BACKWARDS"),
    Action("LEFT", 4, "STEP LEFT"),
    Action("RIGHT", 7, "STEP RIGHT"),
    Action("JUMP", 44, "HOLD IT WHILE MOVING FORWARD TO CLIMB A LEDGE"),
    Action("SPRINT", 225, "FAST AND LOUD. CROUCH WHILE SPRINTING TO SLIDE"),
    Action("CROUCH", 6, "QUIET, AND HARD TO SEE"),
    Action("CROUCH, TOO", 224, "A SECOND KEY FOR THE SAME THING"),
    Action("LEAN LEFT", 29, "LOOK AROUND A CORNER"),
    Action("LEAN RIGHT", 27, "LOOK AROUND A CORNER"),
    Action("USE", 8, "DOORS, SWITCHES, LOOT. PICKS UP CRATES AND PEOPLE"),
    Action("BLADE", 9, "STRIKE. FROM BEHIND OR ABOVE IT KILLS AT ONCE"),
    Action("SUBDUE", 10, "FROM BEHIND: CHOKE. FROM ABOVE: KNOCK OUT"),
    Action("FIRE", FIRE, "THE LAUNCHER ON YOUR WRIST"),
    Action("NEXT ROUND", 20, "THE MOUSE WHEEL DOES THIS IN BOTH DIRECTIONS"),
    Action("AIM GLITCH", AIM, "HOLD TO CHOOSE A PLACE, LET GO TO BE THERE"),
    Action("BLOCK", BLOCK, "HOLD TO BLOCK. TAP JUST BEFORE A BLOW TO PARRY"),
    Action("BLOCK, TOO", BLOCK_TOO, "A SECOND KEY FOR THE SAME THING"),
    Action("GLITCH", 30, "JUMP THROUGH SPACE AT ONCE, WITHOUT AIMING"),
    Action("OVERCLOCK", 31, "SLOW THE WORLD DOWN"),
    Action("GHOSTWIRE", 32, "HACK WHAT YOU LOOK AT"),
    Action("IMPULSE", 33, "A SHOVE THAT THROWS PEOPLE AND BREAKS GLASS"),
    Action("BLACKOUT", 34, "FADE FROM SIGHT"),
    Action("UPGRADES", 43, "SPEND CREDITS AND SHARDS"),
    Action("OBJECTIVES", 13, "WHAT THERE IS TO DO"),
    Action("CAMERA", 25, "FIRST OR THIRD PERSON"),
    Action("SHOULDER", 5, "IN THIRD PERSON: LOOK OVER THE OTHER SHOULDER"),
];

/// The player's choice of inputs.
#[derive(Clone, PartialEq, Debug)]
pub struct Keys {
    /// The input for each action in [`ACTIONS`].
    now: [i32; ACTIONS.len()],
    /// What those inputs are called, for prompts.
    names: Vec<String>,
}

impl Default for Keys {
    fn default() -> Self {
        let mut keys = Self { now: [0; ACTIONS.len()], names: vec![String::new(); ACTIONS.len()] };
        for (i, a) in ACTIONS.iter().enumerate() {
            keys.put(i, a.1);
        }
        keys
    }
}

impl Keys {
    fn put(&mut self, action: usize, input: i32) {
        self.now[action] = input;
        self.names[action] = name(input);
    }
    /// Give an action a new input. If another action had it, the two swap, so
    /// nothing is ever left without a key. Escape and the F keys are not for sale.
    pub fn bind(&mut self, action: usize, input: i32) -> bool {
        let good = (4..=231).contains(&input) && !matches!(input, 41 | 58..=69)
            || (MOUSE + 1..=MOUSE + 5).contains(&input);
        if !good || action >= ACTIONS.len() {
            return false;
        }
        if let Some(other) = self.now.iter().position(|k| *k == input) {
            let old = self.now[action];
            self.put(other, old);
        }
        self.put(action, input);
        true
    }
    /// What an input means to the game. A key that lost its job means nothing.
    pub fn meaning(&self, input: i32) -> i32 {
        match self.now.iter().position(|k| *k == input) {
            Some(i) => ACTIONS[i].1,
            None if ACTIONS.iter().any(|a| a.1 == input) => 0,
            None => input,
        }
    }
    /// Which keys the game should see as held down. `mouse` has one bit for every
    /// button, starting with the left.
    pub fn held(&self, keyboard: &[u8], mouse: u32) -> [u8; 512] {
        let mut out = [0; 512];
        for (now, action) in self.now.iter().zip(&ACTIONS) {
            let down = if *now > MOUSE {
                mouse >> (now - MOUSE - 1) & 1 == 1
            } else {
                keyboard.get(*now as usize).is_some_and(|k| *k != 0)
            };
            out[action.1 as usize] = down as u8;
        }
        out
    }
    /// The name of the key for an action.
    pub fn name(&self, action: usize) -> &str {
        &self.names[action]
    }
    /// Fill in a text for the screen: "[USE] TO LEAVE" becomes "E TO LEAVE".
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
        let moved = self.now.iter().zip(&ACTIONS).filter(|(now, a)| **now != a.1);
        moved.map(|(now, a)| format!("key {now} {}\n", a.0)).collect()
    }
    /// Read back what follows the word "key" on such a line.
    pub fn read(&mut self, line: &str) {
        let Some((input, action)) = line.split_once(' ') else { return };
        let action = ACTIONS.iter().position(|a| a.0 == action.trim());
        if let (Ok(input), Some(action)) = (input.parse(), action) {
            self.bind(action, input);
        }
    }
}

extern "C" {
    fn SDL_GetKeyFromScancode(code: i32) -> i32;
    fn SDL_GetKeyName(key: i32) -> *const c_char;
}

/// What is printed on a key, in capitals, on the player's own keyboard layout.
fn name(input: i32) -> String {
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

    #[test]
    fn usual_keys_pass_straight_through() {
        let keys = Keys::default();
        for a in &ACTIONS {
            assert_eq!(keys.meaning(a.1), a.1);
        }
        // Keys without a job, like the arrows in a list, pass as well.
        assert_eq!(keys.meaning(82), 82);
        assert_eq!(keys.write(), "");
        assert_eq!(keys.spell("[USE]  /  OPEN   [JUMP]"), "E  /  OPEN   SPACE");
        // No input serves two actions.
        for (i, a) in ACTIONS.iter().enumerate() {
            assert!(ACTIONS[..i].iter().all(|b| b.1 != a.1 && b.0 != a.0));
        }
    }

    #[test]
    fn moved_keys_swap_and_survive_the_file() {
        let mut keys = Keys::default();
        // Use on R, then forward on the thumb button, then use where blade was.
        assert!(keys.bind(find("USE"), 21));
        assert!(keys.bind(find("FORWARD"), MOUSE + 4));
        assert_eq!((keys.meaning(21), keys.meaning(8), keys.meaning(MOUSE + 4), keys.meaning(26)), (8, 0, 26, 0));
        assert!(keys.bind(find("USE"), 9));
        assert_eq!((keys.meaning(9), keys.meaning(21)), (8, 9));
        assert!(!keys.bind(find("USE"), 41) && !keys.bind(find("USE"), 62));
        let mut keyboard = [0; 512];
        keyboard[26] = 1;
        assert_eq!(keys.held(&keyboard, 0)[26], 0);
        assert_eq!(keys.held(&[0; 512], 0b1000)[26], 1);
        let mut again = Keys::default();
        for line in keys.write().lines() {
            again.read(line.strip_prefix("key ").unwrap());
        }
        assert_eq!(again, keys);
        again.read("nonsense");
        again.read("99999 USE");
        assert_eq!(again, keys);
    }
}

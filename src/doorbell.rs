//! Starts the game the way a player does, and says whether it opens: `--start`, for `dev/start`.
//!
//! Photographs, scripts and measurements all begin without the picture that says how far the
//! start is, and without the title. Once a mistake sat in exactly that part. Every test passed,
//! every photograph was fine, and nobody could play.
//!
//! So this presses the keys a player would press, through the same queue the keyboard uses, and
//! looks at what the window shows: the title, a new game, a save, and the way back into it.
use super::*;

extern "C" {
    fn SDL_PushEvent(e: *mut u64) -> i32;
}

/// When, scancode, what follows: F8, Return, F5, F8. The first one finds no save, or one that an
/// older version has left behind. Both must do no harm.
const PRESSES: [(u32, i32, &str); 4] =
    [(15, 65, "a load too early"), (30, 40, "a new game"), (70, 62, "a save"), (90, 65, "a load")];
/// Pictures until the end.
const LAST: u32 = 130;

pub(super) struct Doorbell {
    pictures: u32,
}

impl Doorbell {
    /// Only if somebody asked for it.
    pub fn wanted() -> Option<Self> {
        std::env::args().any(|a| a == "--start").then_some(Self { pictures: 0 })
    }
    /// Before each picture. True when everything has been seen.
    pub unsafe fn ring(&mut self, size: (i32, i32), g: &Game, begun: bool) -> bool {
        assert_eq!(glGetError(), 0, "picture {} of a normal start", self.pictures);
        self.pictures += 1;
        for (when, key, what) in PRESSES {
            if self.pictures == when {
                println!("{}: {what}, {}", self.pictures, self.shown(size));
                press(key);
            }
        }
        if self.pictures == PRESSES[0].0 + 10 {
            println!("{}: \"{}\"", self.pictures, g.msg);
        }
        if self.pictures == PRESSES[1].0 + 10 {
            assert!(begun && !g.menu, "RETURN on the title does not start a new game");
        }
        if self.pictures < LAST {
            return false;
        }
        assert!(!g.menu && g.hp > 0., "the game does not go on after a save and a load");
        println!("{}: the end, {}, \"{}\"", self.pictures, self.shown(size), g.msg);
        println!("STARTED");
        true
    }
    /// How bright the window is. Stops the game if there is nothing to see.
    unsafe fn shown(&self, (w, h): (i32, i32)) -> String {
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, rgba.as_mut_ptr() as Ptr);
        let sum: u64 = rgba.chunks_exact(4).map(|p| p[0] as u64 + p[1] as u64 + p[2] as u64).sum();
        let mean = sum as f32 / (w * h * 3) as f32;
        assert!((3. ..160.).contains(&mean), "picture {} is empty: brightness {mean:.1}", self.pictures);
        format!("brightness {mean:.1} of 255")
    }
}
/// Down and up again, as SDL would report it.
unsafe fn press(key: i32) {
    for down in [true, false] {
        let mut event = [0u64; 8];
        let bytes = std::slice::from_raw_parts_mut(event.as_mut_ptr() as *mut u8, 64);
        bytes[..4].copy_from_slice(&if down { 768i32 } else { 769 }.to_ne_bytes());
        bytes[12] = down as u8;
        bytes[16..20].copy_from_slice(&key.to_ne_bytes());
        assert_eq!(SDL_PushEvent(event.as_mut_ptr()), 1, "SDL takes no key");
    }
}

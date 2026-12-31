//! Windows: the drawing functions are fetched by name once the window is there, the better of two
//! graphics cards is asked for, and a crash leaves a note beside the program.
//!
//! On Linux the drawing library hands out every function by name when the program is loaded.
//! The one of Windows knows only those of 1997; shaders, frame buffers and the rest belong to the
//! card's driver and can be asked for only after a window with a drawing context exists. So
//! build.rs turns every drawing function that the source names into a jump through the table
//! below, and `fetch` fills it. Nothing else in the source has to know.
use std::ffi::c_void;

include!(concat!(env!("OUT_DIR"), "/gl.rs"));

/// Where each jump goes. The jumps in gl.rs know this name.
#[no_mangle]
static mut null_gl_table: [usize; NAMES.len()] = [0; NAMES.len()];

// A laptop with two graphics cards starts a program on the weak one unless the program carries
// these two numbers where the drivers look for them.
#[no_mangle]
#[used]
pub static NvOptimusEnablement: u32 = 1;
#[no_mangle]
#[used]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;
std::arch::global_asm!(
    ".section .drectve",
    ".ascii \" -export:NvOptimusEnablement,data -export:AmdPowerXpressRequestHighPerformance,data\"",
    ".text",
);

extern "C" {
    fn SDL_GL_GetProcAddress(name: *const u8) -> *const c_void;
    fn SDL_ShowSimpleMessageBox(flags: u32, title: *const u8, message: *const u8, window: *const c_void) -> i32;
}

/// Fill the table. Has to run after the drawing context exists and before anything is drawn.
/// A function that the driver does not have goes to `absent`, so that a card that is too old
/// ends with a sentence instead of a jump to nowhere.
pub fn fetch() {
    let mut missing = Vec::new();
    for (n, name) in NAMES.iter().enumerate() {
        // SAFETY: the name ends with a zero, and nothing draws before this has run.
        unsafe {
            let found = SDL_GL_GetProcAddress(name.as_ptr()) as usize;
            null_gl_table[n] = if found == 0 { absent as *const () as usize } else { found };
            if found == 0 {
                missing.push(name.trim_end_matches('\0'));
            }
        }
    }
    if !missing.is_empty() {
        note(&format!("This graphics driver lacks: {}\n", missing.join(", ")));
    }
}

extern "C" fn absent() {
    panic!("The graphics driver lacks a function that NULL needs (see null-log.txt). A newer driver may help.");
}

/// A line into null-log.txt beside the program: a Windows program with a window has nowhere
/// else to say anything.
pub fn note(text: &str) {
    use std::io::Write;
    let Ok(program) = std::env::current_exe() else { return };
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(program.with_file_name("null-log.txt")) {
        let _ = file.write_all(text.as_bytes());
    }
}

/// Whoever plays a build from a friend has no terminal. So what went wrong is written down and
/// shown in a box before the program ends.
pub fn tell_about_crashes() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |what| {
        let text = format!("{what}\n");
        note(&text);
        let shown = format!("{text}\nThis was also written to null-log.txt beside the program.\0");
        // SAFETY: both texts end with a zero; SDL allows this call at any time, without a window.
        unsafe {
            SDL_ShowSimpleMessageBox(0x10, "NULL has stopped\0".as_ptr(), shown.as_ptr(), std::ptr::null());
        }
        usual(what);
    }));
}

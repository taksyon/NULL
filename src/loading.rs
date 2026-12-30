//! From the start of the program to its first picture: the shaders go to the graphics driver all
//! at once, and a quiet picture says how far everything is.
//!
//! The driver translates every shader for the card it finds. It remembers the result, so that
//! takes long only the first time and after an update: longer than the rest of the start.
//! [`order`] hands over everything large before anything else happens. The driver then works on
//! several of them side by side while the processor builds the level, and whoever needs a
//! program gets it from [`program`].
//!
//! `NULL_START=1 ./play.sh` writes down how long every part of the start took.
use super::*;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    time::Duration,
};

extern "C" {
    fn SDL_GL_GetProcAddress(name: *const u8) -> *const c_void;
    fn SDL_GL_ExtensionSupported(name: *const u8) -> i32;
    fn SDL_PumpEvents();
    fn glActiveTexture(unit: u32);
    fn glBindAttribLocation(program: u32, slot: u32, name: *const u8);
    /// Microseconds that all threads of the program have worked so far.
    fn clock() -> i64;
}
/// Has the driver finished a program? Asking anything else would wait for it.
const COMPLETION: u32 = 0x91B1;
const CURRENT_PROGRAM: u32 = 0x8B8D;
const ACTIVE_TEXTURE: u32 = 0x84E0;
/// Vertex shader of everything that covers the whole picture.
pub(super) const COVER: &str = "#version 120\nvoid main(){gl_Position=vec4(gl_Vertex.xy,0.,1.);}";

/// The parts of the start: how long each takes compared to the others, and what the picture
/// says meanwhile.
const PARTS: [(&str, f32, &str); 9] = [
    ("game", 0.3, "THE DISTRICT"),
    ("people", 0.5, "EVERYBODY IN IT"),
    ("materials", 0.3, "STONE, STEEL AND RUST"),
    ("building", 1.0, "WALLS AND STAIRS"),
    ("light", 3.0, "THE LIGHT OF EVERY LAMP"),
    ("shapes", 1.2, "WHAT IT LOOKS LIKE FROM AFAR"),
    ("city", 0.6, "THE TOWERS AROUND"),
    ("furniture", 1.2, "FURNITURE"),
    ("effects", 0.2, "WHAT IS LEFT OF REALITY"),
];

/// A program that the driver is working on.
struct Order {
    program: u32,
    shaders: [u32; 2],
    /// Nobody asks for it before the first picture.
    later: bool,
}
thread_local! {
    /// What was ordered and not yet asked for, by its text.
    static ORDERS: RefCell<HashMap<String, Order>> = RefCell::default();
    /// How many were ordered at the beginning.
    static ORDERED: Cell<usize> = const { Cell::new(0) };
    /// The driver tells whether it is done.
    static TELLS: Cell<bool> = const { Cell::new(false) };
    /// The window to draw in. None while nobody watches, and while the picture is being drawn.
    static WINDOW: Cell<Option<Ptr>> = const { Cell::new(None) };
    /// How much of the parts is done, and what is being worked on.
    static DONE: Cell<f32> = const { Cell::new(0.) };
    static LINE: Cell<&'static str> = const { Cell::new("") };
}

/// `window`: where to show the picture, if there is somebody to see it.
pub(super) unsafe fn begin(window: Option<Ptr>) {
    WINDOW.set(window);
    for (name, extension) in [
        (c"glMaxShaderCompilerThreadsKHR", c"GL_KHR_parallel_shader_compile"),
        (c"glMaxShaderCompilerThreadsARB", c"GL_ARB_parallel_shader_compile"),
    ] {
        let there = SDL_GL_ExtensionSupported(extension.as_ptr().cast()) != 0;
        let threads = SDL_GL_GetProcAddress(name.as_ptr().cast());
        if there && !threads.is_null() {
            // As many threads as it likes.
            std::mem::transmute::<*const c_void, extern "C" fn(u32)>(threads)(u32::MAX);
            return TELLS.set(true);
        }
    }
}
/// Hand over everything that takes the driver long, most of it first. `glitch` is false for the
/// low quality, which does without those effects.
pub(super) unsafe fn order(imported: bool, glitch: bool) {
    let light = |vertex: &str, fragment: &str| (vertex.to_string(), lit(fragment));
    let mut all = vec![
        hall::text(),
        light(include_str!("litter.vert"), include_str!("litter.frag")),
        panes::text(),
        light(include_str!("city.vert"), include_str!("city.frag")),
        light(include_str!("car.vert"), include_str!("car.frag")),
        light(include_str!("road.vert"), include_str!("road.frag")),
        light(include_str!("traffic.vert"), include_str!("traffic.frag")),
        light(include_str!("neon.vert"), include_str!("neon.frag")),
        light(include_str!("world.vert"), include_str!("metal.frag")),
        light(include_str!("world.vert"), include_str!("wet.frag")),
        light(include_str!("world.vert"), include_str!("heaven.frag")),
        light(include_str!("world.vert"), include_str!("prop.frag")),
        splatter::text(),
        halos::text(),
    ];
    all.extend(splinters::texts());
    let mut later = Vec::new();
    if glitch {
        all.extend(nightmare::texts().map(|f| light(include_str!("world.vert"), &f)));
        later.push(light(include_str!("world.vert"), include_str!("air.frag")));
        later.push((COVER.into(), include_str!("steady.frag").into()));
        later.push(puddle::text());
    }
    if imported {
        let (vertex, fragment) = actor::text();
        hand_over(&vertex, &fragment, &actor::INPUTS.map(|i| i.0), false);
    }
    for (vertex, fragment) in all {
        hand_over(&vertex, &fragment, &[], false);
    }
    for (vertex, fragment) in later {
        hand_over(&vertex, &fragment, &[], true);
    }
    ORDERED.set(ORDERS.with_borrow(|o| o.len()));
}
/// Give a program to the driver without asking what became of it. `inputs`: names of what the
/// vertex shader reads, for programs that share one list of corners and need them in this order.
unsafe fn hand_over(vertex: &str, fragment: &str, inputs: &[&[u8]], later: bool) {
    let program = glCreateProgram();
    let shaders = [(35633, vertex), (35632, fragment)].map(|(kind, text)| {
        let shader = glCreateShader(kind);
        let text = CString::new(altered(text)).unwrap();
        glShaderSource(shader, 1, &text.as_ptr(), std::ptr::null());
        glCompileShader(shader);
        glAttachShader(program, shader);
        shader
    });
    for (slot, name) in inputs.iter().enumerate() {
        glBindAttribLocation(program, slot as u32, name.as_ptr());
    }
    glLinkProgram(program);
    ORDERS.with_borrow_mut(|o| o.insert([vertex, fragment].concat(), Order { program, shaders, later }));
}
/// The finished program for these texts. Stops the game if the driver found a mistake.
pub(super) unsafe fn program(vertex: &str, fragment: &str, inputs: &[&[u8]]) -> u32 {
    let text = [vertex, fragment].concat();
    if !ORDERS.with_borrow(|o| o.contains_key(&text)) {
        hand_over(vertex, fragment, inputs, false);
    }
    let Order { program, shaders, .. } = ORDERS.with_borrow_mut(|o| o.remove(&text)).unwrap();
    // While the driver is busy, the window goes on answering.
    while TELLS.get() && WINDOW.get().is_some() && !finished(program) {
        show();
        std::thread::sleep(Duration::from_millis(15));
    }
    let mut log = [0; 2048];
    for shader in shaders {
        glGetShaderInfoLog(shader, 2048, std::ptr::null_mut(), log.as_mut_ptr());
        if log[0] != 0 {
            eprintln!("{:?}", CStr::from_ptr(log.as_ptr()))
        }
    }
    let mut ok = 0;
    glGetProgramiv(program, 35714, &mut ok);
    glGetProgramInfoLog(program, 2048, std::ptr::null_mut(), log.as_mut_ptr());
    assert_eq!(ok, 1, "shader does not link: {:?}", CStr::from_ptr(log.as_ptr()));
    program
}
unsafe fn finished(program: u32) -> bool {
    let mut done = 1;
    glGetProgramiv(program, COMPLETION, &mut done);
    done != 0
}

/// Do one part of the start, and say so.
pub(super) fn part<T>(name: &'static str, work: impl FnOnce() -> T) -> T {
    let (from, worked) = (Instant::now(), unsafe { clock() });
    let known = PARTS.iter().find(|p| p.0 == name);
    if let Some((.., line)) = known {
        LINE.set(line);
        unsafe { show() };
    }
    let done = work();
    if let Some((_, long, _)) = known {
        DONE.set(DONE.get() + long);
    }
    if std::env::var_os("NULL_START").is_some() {
        let worked = (unsafe { clock() } - worked) as f64 * 1e-6;
        println!("start  {name:<14}{:7.2} s {worked:7.2} s of work", from.elapsed().as_secs_f64());
    }
    done
}
/// Everything is there except for what the first picture needs. Wait for that as well, as long
/// as there is something to look at.
pub(super) unsafe fn end() {
    while TELLS.get() && WINDOW.get().is_some() && waiting() > 0 {
        show();
        std::thread::sleep(Duration::from_millis(15));
    }
    WINDOW.set(None);
    ORDERS.with_borrow(|o| {
        for (text, _) in o.iter().filter(|(_, o)| !o.later) {
            let what = text.lines().find(|l| l.starts_with("//")).unwrap_or("");
            eprintln!("loading.rs ordered a shader that nobody uses: {what}");
        }
    });
}
/// How many programs the driver still works on.
fn waiting() -> usize {
    ORDERS.with_borrow(|o| o.values().filter(|o| TELLS.get() && unsafe { !finished(o.program) }).count())
}
/// How far the start is, 0..1. The translated shaders count as a third of it.
fn progress() -> f32 {
    let all: f32 = PARTS.iter().map(|p| p.1).sum();
    let ready = 1. - waiting() as f32 / ORDERED.get().max(1) as f32;
    DONE.get() / all * 0.67 + ready * 0.33
}
unsafe fn show() {
    // Taken out while it draws: the letters have a shader of their own to wait for.
    let Some(window) = WINDOW.take() else { return };
    // Whoever is interrupted by this picture goes on as if nothing had happened, for example
    // with telling a program where its textures are. That went wrong once: the values went to
    // the wrong program, and the game stopped before it had begun.
    let (mut program, mut unit) = (0, 0);
    glGetIntegerv(CURRENT_PROGRAM, &mut program);
    glGetIntegerv(ACTIVE_TEXTURE, &mut unit);
    let (mut w, mut h) = (0, 0);
    SDL_GL_GetDrawableSize(window, &mut w, &mut h);
    paint(w, h, progress(), LINE.get());
    glUseProgram(program as u32);
    glActiveTexture(unit as u32);
    SDL_GL_SwapWindow(window);
    SDL_PumpEvents();
    WINDOW.set(Some(window));
}
/// The title as in the menu that comes next, and a bar where its first line will be.
pub(super) unsafe fn paint(w: i32, h: i32, share: f32, line: &str) {
    glViewport(0, 0, w, h);
    glUseProgram(0);
    glDisable(2929);
    glClearColor(0.012, 0.024, 0.043, 1.);
    glClear(0x4100);
    glMatrixMode(5889);
    glLoadIdentity();
    glOrtho(0., 720. * w as f64 / h.max(1) as f64, 720., 0., -1., 1.);
    glMatrixMode(5888);
    glLoadIdentity();
    glEnable(3042);
    glBlendFunc(770, 771);
    letters::begin();
    glBegin(7);
    hud::heading("MISSION 01   /   A DEBT OF MEMORY   /   2189");
    rect(56., 292., 372., 3., STEEL, 0.6);
    rect(56., 292., 372. * share.clamp(0., 1.), 3., ICE, 1.);
    letters::text(57., 312., line, 1.6, 0x8fa3b8);
    glEnd();
    letters::finish();
    glDisable(3042);
    glEnable(2929);
}

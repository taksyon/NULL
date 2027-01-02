//! The window, what the keys and the mouse do, and the order in which a picture is drawn.
//!
//! [`run`] is the main loop: collect input, let `Game::advance` do its fixed steps, draw,
//! feed the speakers. [`draw`] makes one picture. It reads the mission and never changes it.
//!
//! The order in `draw`, for whoever wants to add something:
//!
//! 1. Shadow maps: moon (light.rs), flashlights (beams.rs), bodies on themselves (ownshade.rs)
//!    and the flash of the moment (flashshade.rs), then the road's mirror picture
//!    (puddle.rs) and the nearest mirror (looking_glass.rs).
//! 2. The world: walls (hall.rs), street, props, litter, blood, city, sky, neon signs.
//! 3. Things, marks and rats, contact shadows, then people and the player's own body.
//! 4. Glass and smoke, which one looks through.
//! 5. The arms in front of the eyes, on a cleared depth and with a lens of their own.
//! 6. `settle` averages this picture with the ones before (steady.rs). Whatever glows,
//!    flickers or flies comes after it, in [`fast`], in the rain and in [`muzzle`]: averaged, it
//!    would leave a trail. In LOW nothing is averaged, and they are drawn in between.
//! 7. lens.frag: exposure, glow, haze, the pictures of the powers. Then edges and grain
//!    (post.rs), and on top the display (hud.rs).
//!
//! The files below that belong to drawing are children of this one, so they share its
//! declarations of OpenGL.
use super::*;
#[path = "actor.rs"]
mod actor;
#[path = "nightmare.rs"]
mod nightmare;
#[path = "lowrift.rs"]
mod lowrift;
#[path = "gravity.rs"]
mod gravity;
#[path = "gore.rs"]
mod gore;
#[path = "armor.rs"]
mod armor;
// The player's blade and launcher.
#[path = "arsenal.rs"]
mod arsenal;
// The launcher on the player's wrist.
#[path = "launcher.rs"]
mod launcher;
#[path = "geometry.rs"]
mod geometry;
#[path = "fittings.rs"]
mod fittings;
#[path = "hangs.rs"]
mod hangs;
// Thin rods once more, thicker and paler, for low quality.
#[path = "farlines.rs"]
mod farlines;
// Searches for places where the eyes are inside of what is drawn.
#[cfg(test)]
#[path = "blindspots.rs"]
mod blindspots;
// The ducts of airways.rs.
#[path = "sheetmetal.rs"]
mod sheetmetal;
#[path = "outfit.rs"]
mod outfit;
// Housings, cables and glass of all lamps.
#[path = "fixtures.rs"]
mod fixtures;
// The light of whatever glows without being a lamp.
#[path = "gleam.rs"]
mod gleam;
// Rounded boards, cushions, turned legs, cables: tools for building furniture.
#[path = "carpenter.rs"]
mod carpenter;
#[path = "prints.rs"]
mod prints;
#[path = "prints_map.rs"]
mod prints_map;
// What the rooms of the tower look like, one file per storey.
#[path = "rooms/looks.rs"]
mod looks;
// The loads on cables of loads.rs.
#[path = "rigging.rs"]
mod rigging;
// Shadows and bounced light, computed at start-up.
#[path = "bake.rs"]
mod bake;
#[path = "kept.rs"]
mod kept;
// Where people walk and what they touch.
#[path = "traces.rs"]
mod traces;
// Sharp photographs of floors and walls, and the dirt on them.
#[path = "skins.rs"]
mod skins;
#[path = "hall.rs"]
mod hall;
// Walls behind other walls are not painted.
#[path = "hidden.rs"]
mod hidden;
// Nor is anything asked about what stands behind a blank wall.
#[path = "behind.rs"]
mod behind;
#[path = "storeys.rs"]
mod storeys;
#[path = "lamps.rs"]
mod lamps;
#[path = "shades.rs"]
mod shades;
#[path = "ownshade.rs"]
mod ownshade;
#[path = "flashshade.rs"]
mod flashshade;
// Where boots and crates touch the floor.
#[path = "contact.rs"]
mod contact;
#[path = "light.rs"]
mod light;
// The haze around lamps.
#[path = "murk.rs"]
mod murk;
// Measures how long the parts of a picture take.
#[path = "meter.rs"]
mod meter;
// How many pixels are drawn, so that the picture is fluent.
#[path = "pace.rs"]
mod pace;
// How the arms moved since the last picture.
#[path = "wrists.rs"]
mod wrists;
#[path = "skin.rs"]
mod skin;
#[path = "stage.rs"]
mod stage;
// People seen through walls.
#[path = "sights.rs"]
mod sights;
// The hint on what Ghostwire could take.
#[path = "glow.rs"]
mod glow;
#[path = "beacon.rs"]
mod beacon;
#[path = "portrait.rs"]
mod portrait;
#[path = "tour.rs"]
mod tour;
// The game played by a script, for checks.
#[path = "rehearsal.rs"]
mod rehearsal;
// Hours of random play, to find what breaks.
#[cfg(test)]
#[path = "stress.rs"]
mod stress;
// Whole missions, from the first step to the way out.
#[cfg(test)]
#[path = "missions.rs"]
mod missions;
#[cfg(test)]
#[path = "honest.rs"]
mod honest;
#[cfg(test)]
#[path = "doubts.rs"]
mod doubts;
#[cfg(test)]
#[path = "doubts16.rs"]
mod doubts16;
#[cfg(test)]
#[path = "landslide.rs"]
mod landslide;
#[cfg(test)]
#[path = "doubts17.rs"]
mod doubts17;
#[cfg(test)]
#[path = "doubts18.rs"]
mod doubts18;
#[cfg(test)]
#[path = "doubts19.rs"]
mod doubts19;
#[cfg(test)]
#[path = "doubts20.rs"]
mod doubts20;
#[cfg(test)]
#[path = "doubts21.rs"]
mod doubts21;
#[cfg(test)]
#[path = "doubts22.rs"]
mod doubts22;
#[cfg(test)]
#[path = "newcomer.rs"]
mod newcomer;
#[path = "title.rs"]
mod title;
use geometry::{Batch, Mesh};
#[path = "mesh.rs"]
mod mesh;
use mesh::*;
#[path = "district.rs"]
mod district;
#[path = "breeze.rs"]
mod breeze;
#[path = "stacks.rs"]
mod stacks;
#[path = "stencil.rs"]
mod stencil;
#[path = "tenement.rs"]
mod tenement;
#[path = "westfront.rs"]
mod westfront;
#[path = "eastfront.rs"]
mod eastfront;
#[path = "midfront.rs"]
mod midfront;
// The city around the platform: towers, low roofs, and the light between them.
#[path = "city.rs"]
mod city;
#[path = "skyline.rs"]
mod skyline;
#[path = "roofing.rs"]
mod roofing;
#[path = "rooftops.rs"]
mod rooftops;
#[path = "cityglow.rs"]
mod cityglow;
#[path = "halos.rs"]
mod halos;
#[path = "ledwall.rs"]
mod ledwall;
// Cars, trains, birds, warning lights and steam out there.
#[path = "traffic.rs"]
mod traffic;
#[path = "downpour.rs"]
mod downpour;
#[path = "beams.rs"]
mod beams;
// Furniture, tools and rubbish, and what the walls hide of it.
#[path = "litter.rs"]
mod litter;
#[path = "screens.rs"]
mod screens;
#[path = "splatter.rs"]
mod splatter;
// The mist and dust of a slide.
#[path = "wake.rs"]
mod wake;
// Broken glass.
#[path = "splinters.rs"]
mod splinters;
#[path = "looking_glass.rs"]
mod looking_glass;
#[path = "frames.rs"]
mod frames;
#[path = "panes.rs"]
mod panes;
#[path = "outlook.rs"]
mod outlook;
#[path = "enamel.rs"]
mod enamel;
#[path = "mirrored.rs"]
mod mirrored;
#[path = "marker.rs"]
mod marker;
// The player during Blackout.
#[path = "hologram.rs"]
mod hologram;
#[path = "streak.rs"]
mod streak;
#[path = "neon.rs"]
mod neon;
#[path = "flames.rs"]
mod flames;
#[path = "plumes.rs"]
mod plumes;
#[path = "blasts.rs"]
mod blasts;
#[path = "arclight.rs"]
pub(crate) mod arclight;
// The line of the grapple.
#[path = "tether.rs"]
mod tether;
// The lens in the mask, and how near things look through it.
#[path = "oculus.rs"]
mod oculus;
#[path = "closer.rs"]
mod closer;
#[path = "fixings.rs"]
mod fixings;
#[path = "wiring.rs"]
mod wiring;
// The pipes and ladders of pipes.rs.
#[path = "rungs.rs"]
mod rungs;
#[path = "scraps.rs"]
mod scraps;
#[path = "pickups.rs"]
mod pickups;
#[path = "echo.rs"]
mod echo;
// Thin things stay calm while the camera moves.
#[path = "steady.rs"]
mod steady;
#[path = "post.rs"]
mod post;
#[path = "props.rs"]
mod props;
// Which picture sits where on the graphics card.
#[path = "slots.rs"]
mod slots;
#[path = "surface.rs"]
mod surface;
// What the wet streets mirror.
#[path = "puddle.rs"]
mod puddle;
#[path = "paving.rs"]
mod paving;
#[path = "garage.rs"]
mod garage;
#[path = "backstreet.rs"]
mod backstreet;
#[path = "ironwork.rs"]
mod ironwork;
#[path = "slender.rs"]
mod slender;
#[path = "signwriter.rs"]
mod signwriter;
#[path = "freight.rs"]
mod freight;
#[path = "hud.rs"]
mod hud;
// Text of the overlay.
// From the start of the program to its first picture.
#[path = "doorbell.rs"]
mod doorbell;
#[path = "loading.rs"]
mod loading;
#[path = "letters.rs"]
mod letters;
use letters::{measure, text};
use crate::settings::Settings;
use std::ffi::{c_void, CStr, CString};
type Ptr = *mut c_void;
#[repr(C)]
struct Audio {
    freq: i32,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: usize,
    data: usize,
}
extern "C" {
    fn SDL_Init(flags: u32) -> i32;
    fn SDL_InitSubSystem(flags: u32) -> i32;
    fn SDL_OpenAudioDevice(
        name: Ptr,
        capture: i32,
        want: *const Audio,
        got: Ptr,
        flags: i32,
    ) -> u32;
    fn SDL_PauseAudioDevice(device: u32, pause: i32);
    fn SDL_GetError() -> *const i8;
    fn SDL_CreateWindow(name: *const u8, x: i32, y: i32, w: i32, h: i32, flags: u32) -> Ptr;
    fn SDL_GL_SetAttribute(attr: i32, value: i32) -> i32;
    fn glGetIntegerv(name: u32, value: *mut i32);
    fn SDL_GL_CreateContext(win: Ptr) -> Ptr;
    fn SDL_GL_SetSwapInterval(i: i32) -> i32;
    fn SDL_GL_SwapWindow(win: Ptr);
    fn SDL_GetWindowSize(win: Ptr, w: *mut i32, h: *mut i32);
    fn SDL_GL_GetDrawableSize(win: Ptr, w: *mut i32, h: *mut i32);
    fn SDL_PollEvent(e: *mut u64) -> i32;
    fn SDL_GetKeyboardState(num: *mut i32) -> *const u8;
    fn SDL_GetMouseState(x: *mut i32, y: *mut i32) -> u32;
    fn SDL_SetRelativeMouseMode(v: i32) -> i32;
    fn SDL_SetWindowFullscreen(win: Ptr, v: u32) -> i32;
    fn glTexCoord3f(x: f32, y: f32, z: f32);
    fn glBindTexture(k: u32, id: u32);
    fn glTexParameteri(k: u32, p: u32, v: i32);
    fn glCopyTexImage2D(k: u32, l: i32, f: u32, x: i32, y: i32, w: i32, h: i32, b: i32);
    fn glCopyTexSubImage2D(k: u32, l: i32, dx: i32, dy: i32, x: i32, y: i32, w: i32, h: i32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glClear(bits: u32);
    fn glDepthFunc(test: u32);
    fn glDepthMask(enabled: u8);
    fn glEnable(k: u32);
    fn glDisable(k: u32);
    fn glBlendFunc(a: u32, b: u32);
    fn glBegin(mode: u32);
    fn glEnd();
    fn glVertex3f(x: f32, y: f32, z: f32);
    fn glNormal3f(x: f32, y: f32, z: f32);
    fn glColor4f(r: f32, g: f32, b: f32, a: f32);
    fn glMatrixMode(m: u32);
    fn glLoadIdentity();
    fn glPushMatrix();
    fn glPopMatrix();
    fn glTranslatef(x: f32, y: f32, z: f32);
    fn glRotatef(a: f32, x: f32, y: f32, z: f32);
    fn glOrtho(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
    fn glFrustum(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
    fn glMultMatrixf(m: *const f32);
    fn glNewList(id: u32, mode: u32);
    fn glEndList();
    fn glFinish();
    fn glGetError() -> u32;
    fn glGetString(k: u32) -> *const i8;
    fn glCallList(id: u32);
    fn glCreateShader(k: u32) -> u32;
    fn glShaderSource(id: u32, n: i32, s: *const *const i8, len: *const i32);
    fn glCompileShader(id: u32);
    fn glGetShaderInfoLog(id: u32, size: i32, n: *mut i32, buf: *mut i8);
    fn glCreateProgram() -> u32;
    fn glAttachShader(id: u32, s: u32);
    fn glLinkProgram(id: u32);
    fn glGetProgramInfoLog(id: u32, size: i32, length: *mut i32, log: *mut i8);
    fn glGetProgramiv(id: u32, k: u32, v: *mut i32);
    fn glUseProgram(id: u32);
    #[link_name = "glGetUniformLocation"]
    fn ask_for_uniform(id: u32, s: *const u8) -> i32;
    fn glUniform2f(i: i32, x: f32, y: f32);
    fn glUniform3f(i: i32, x: f32, y: f32, z: f32);
    fn glReadPixels(x: i32, y: i32, w: i32, h: i32, fmt: u32, ty: u32, ptr: Ptr);
}
const ICE: u32 = 0x67fff1;
const GOLD: u32 = 0xffbd63;
const RED: u32 = 0xff425e;
const WHITE: u32 = 0xe2f3ff;
const INK: u32 = 0x07101b;
const STEEL: u32 = 0x394557;
const PINK: u32 = 0xff3680;
/// Lights on the launcher, one colour for each kind of round.
const ROUND_COLORS: [u32; AMMO.len()] =
    [GOLD, ICE, 0x906fff, RED, LURE_COLOR, 0xfff36b, 0xff8a5c, GLUE_COLOR, 0xdfe8f0, 0xb9c4ff];
/// Insert the shared shadow, lighting and haze code into a fragment shader.
fn lit(fragment: &str) -> String {
    let light = concat!(
        include_str!("shadow.glsl"),
        "\n",
        include_str!("storm.glsl"),
        include_str!("lighting.glsl")
    );
    fragment
        .replace("// SHARED_LIGHT", light)
        .replace("// SHARED_HAZE", concat!(include_str!("storm.glsl"), include_str!("haze.glsl")))
        .replace("// CITY_AIR", include_str!("cityair.glsl"))
        .replace("// LED_WALL", include_str!("ledwall.glsl"))
        .replace("// SHARED_TORCH", include_str!("torch.glsl"))
        .replace("// SHARED_OWN", include_str!("ownshade.glsl"))
        .replace("// SHARED_SHADES", include_str!("shades.glsl"))
        .replace("// SHARED_VEIL", include_str!("veil.glsl"))
        .replace("// SHARED_LAMPGLASS", include_str!("lampglass.glsl"))
        .replace("// SHARED_NIGHTMARE", include_str!("nightmare.glsl"))
        .replace("// SHARED_VISITORS", include_str!("visitors.glsl"))
        .replace("// SHARED_AFTERSHOCK", include_str!("aftershock.glsl"))
        .replace("// SHARED_INK", include_str!("glitchink.glsl"))
        .replace("// SHARED_WATER", include_str!("water.glsl"))
        .replace("// SHARED_FEED", include_str!("feed.glsl"))
        .replace("// SHARED_SCAN", include_str!("scan.glsl"))
        .replace("// SHARED_SUIT", include_str!("suit.glsl"))
        .replace("// SHARED_GASH", include_str!("gash.glsl"))
        .replace("// SHARED_CRIMSON", include_str!("crimson.glsl"))
        .replace("// SHARED_GRAVITY", include_str!("gravity.glsl"))
        .replace("// SHARED_GORE", include_str!("gore.glsl"))
}
/// Where a program keeps one of its settings. The driver compares names to find out, and
/// many places ask in every picture, so the answers are remembered. Programs are made
/// once and never thrown away.
#[allow(non_snake_case)]
unsafe fn glGetUniformLocation(id: u32, name: *const u8) -> i32 {
    thread_local!(static KNOWN: std::cell::RefCell<std::collections::HashMap<u64, i32>> = std::cell::RefCell::default());
    let mix = |sum: u64, b: &u8| (sum ^ *b as u64).wrapping_mul(0x100_0000_01b3);
    let key = CStr::from_ptr(name.cast()).to_bytes().iter().fold(0xcbf2_9ce4_8422_2325 ^ ((id as u64) << 32), mix);
    KNOWN.with_borrow_mut(|k| *k.entry(key).or_insert_with(|| ask_for_uniform(id, name)))
}
unsafe fn shader(fragment: &str) -> u32 {
    compile(include_str!("world.vert"), &lit(fragment))
}
/// What does a part of a shader cost? To find out without building the game anew, start it with
/// NULL_SHADER='text => other text', one exchange per line. Every shader with that text gets it.
fn altered(src: &str) -> String {
    let wishes = std::env::var("NULL_SHADER").unwrap_or_default();
    let pairs = wishes.lines().filter_map(|l| l.split_once(" => "));
    pairs.fold(src.to_string(), |src, (old, new)| src.replace(old, &new.replace("\\n", "\n")))
}
unsafe fn compile(vertex: &str, fragment: &str) -> u32 {
    loading::program(vertex, fragment, &[])
}
unsafe fn color(c: u32, a: f32) {
    glColor4f(
        (c >> 16) as f32 / 255.,
        ((c >> 8) & 255) as f32 / 255.,
        (c & 255) as f32 / 255.,
        a,
    )
}
unsafe fn vertex(p: V) {
    glVertex3f(p.0, p.1, p.2)
}
unsafe fn quad(p: V, u: V, v: V) {
    vertex(p);
    vertex(p + u);
    vertex(p + u + v);
    vertex(p + v)
}
fn cube(batch: &mut Batch, p: V, size: V, c: u32) {
    batch.color(c, 1.);
    box_faces(batch, p, size)
}
fn box_faces(batch: &mut Batch, p: V, size: V) {
    let h = size * 0.5;
    for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for s in [-1., 1.] {
            let a = n * s;
            batch.normal(a.0, a.1, a.2);
            batch.quad(
                p - h + n * ((s + 1.) * h.dot(n)),
                u * size.dot(u),
                v * size.dot(v),
            )
        }
    }
}
fn rand(i: i32) -> f32 {
    let x = (i as f32 * 73.273).sin() * 3571.13;
    x.fract().abs()
}
fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'A' => [126, 9, 9, 9, 126],
        b'B' => [127, 73, 73, 73, 54],
        b'C' => [62, 65, 65, 65, 34],
        b'D' => [127, 65, 65, 34, 28],
        b'E' => [127, 73, 73, 73, 65],
        b'F' => [127, 9, 9, 9, 1],
        b'G' => [62, 65, 73, 73, 122],
        b'H' => [127, 8, 8, 8, 127],
        b'I' => [65, 65, 127, 65, 65],
        b'J' => [32, 64, 65, 63, 1],
        b'K' => [127, 8, 20, 34, 65],
        b'L' => [127, 64, 64, 64, 64],
        b'M' => [127, 2, 12, 2, 127],
        b'N' => [127, 4, 8, 16, 127],
        b'O' => [62, 65, 65, 65, 62],
        b'P' => [127, 9, 9, 9, 6],
        b'Q' => [62, 65, 81, 33, 94],
        b'R' => [127, 9, 25, 41, 70],
        b'S' => [38, 73, 73, 73, 50],
        b'T' => [1, 1, 127, 1, 1],
        b'U' => [63, 64, 64, 64, 63],
        b'V' => [31, 32, 64, 32, 31],
        b'W' => [127, 32, 24, 32, 127],
        b'X' => [99, 20, 8, 20, 99],
        b'Y' => [3, 4, 120, 4, 3],
        b'Z' => [97, 81, 73, 69, 67],
        b'0' => [62, 81, 73, 69, 62],
        b'1' => [0, 66, 127, 64, 0],
        b'2' => [98, 81, 73, 73, 70],
        b'3' => [34, 65, 73, 73, 54],
        b'4' => [24, 20, 18, 127, 16],
        b'5' => [39, 69, 69, 69, 57],
        b'6' => [62, 73, 73, 73, 50],
        b'7' => [1, 113, 9, 5, 3],
        b'8' => [54, 73, 73, 73, 54],
        b'9' => [38, 73, 73, 73, 62],
        b'/' => [96, 16, 8, 4, 3],
        b'-' => [8; 5],
        b'+' => [8, 8, 62, 8, 8],
        b'.' => [0, 96, 96, 0, 0],
        b'>' => [0, 65, 34, 20, 8],
        b',' => [0, 80, 48, 0, 0],
        b'\'' => [0, 5, 3, 0, 0],
        b':' => [0, 54, 54, 0, 0],
        b'?' => [2, 1, 81, 9, 6],
        b'!' => [0, 0, 95, 0, 0],
        _ => [0; 5],
    }
}
fn glyphs(p: V, s: &str, z: f32, dy: f32, mut pixel: impl FnMut(V, V, V)) {
    for (i, ch) in s.bytes().enumerate() {
        for (j, b) in glyph(ch).iter().enumerate() {
            for k in 0..7 {
                if b & (1 << k) != 0 {
                    pixel(
                        p + X * ((i * 6 + j) as f32 * z) + Y * (k as f32 * dy),
                        X * z * 1.01,
                        Y * dy * 1.01,
                    )
                }
            }
        }
    }
}
fn sign(batch: &mut Batch, p: V, s: &str, z: f32, c: u32) {
    batch.color(c, 1.);
    batch.normal(0., 0., 1.);
    glyphs(p, s, z, -z, |p, u, v| batch.quad(p, u, v));
}
unsafe fn rect(x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    color(c, a);
    quad(V(x, y, 0.), X * w, Y * h)
}
const LURE_COLOR: u32 = 0x6dff92;
/// Glow of a pickup, so its use can be told from across a room.
fn item_color(item: Item) -> u32 {
    match item {
        Item::Credits => GOLD,
        Item::Intel | Item::Evidence => ICE,
        Item::Note => 0xf0f4ff,
        Item::Shard => 0xff4fd0,
        Item::Card => 0xffffff,
        Item::Pass => 0xffd9a0,
        Item::Cell => 0x4f8dff,
        Item::Supplies => 0xff6078,
        Item::Ammo => 0x8d69ff,
        Item::Blueprint => 0x7fd8ff,
    }
}
unsafe fn limb(mesh: &Mesh, origin: V, axis: V) {
    glPushMatrix();
    glTranslatef(origin.0, origin.1, origin.2);
    let radial = axis.flat().len();
    if radial > 0.00001 {
        glRotatef(
            radial.atan2(-axis.1).to_degrees(),
            -axis.2 / radial,
            0.,
            axis.0 / radial,
        );
    }
    mesh.draw();
    glPopMatrix();
}
unsafe fn human(scene: &Scene, p: V, f: V, c: u32, dead: bool, gait: Gait) {
    glPushMatrix();
    glTranslatef(p.0, p.1, p.2);
    glRotatef(f.0.atan2(f.2).to_degrees(), 0., 1., 0.);
    if dead {
        glTranslatef(0., 0.23, -0.8);
        glRotatef(90., 1., 0., 0.)
    }
    let gait = if dead { Gait::default() } else { gait };
    let walk = if let Some(patrol) = scene.patrol.as_ref().filter(|_| c == RED) {
        let upper = patrol.draw(gait);
        glTranslatef(upper.shift.0, 0.87 + upper.shift.1, upper.shift.2);
        glRotatef(upper.yaw, 0., 1., 0.);
        glRotatef(upper.roll, 0., 0., 1.);
        glTranslatef(0., -0.87, 0.);
        upper.swing
    } else {
        for (side, thigh) in [(-1., &scene.thighs[0]), (1., &scene.thighs[1])] {
            let leg = gait.leg(side);
            limb(thigh, leg.hip, leg.knee - leg.hip);
            limb(&scene.shin, leg.knee, leg.ankle - leg.knee);
            limb(&scene.boot, leg.ankle, O);
        }
        glTranslatef(0., -gait.drop(), 0.);
        gait.leg(1.).ankle.2 * 0.65
    };
    let pose = (walk / 0.028 + 6.).round().clamp(0., 12.) as usize;
    let style = if c == RED {
        0
    } else if c == GOLD {
        1
    } else {
        2
    };
    scene.torsos[style].draw();
    scene.arms[pose].draw();
    glPopMatrix()
}
/// Tangent of half the hands' own vertical field of view. They keep it, so that widening
/// the picture does not stretch them. SIZE OF YOUR HANDS in the options changes it.
const SLOPE: f64 = 0.58;
#[derive(Default)]
struct Targets {
    /// Characters drawn in both the shadow and main pass.
    actors: Vec<stage::Actor>,
    /// Which of them are behind walls.
    lookout: stage::Lookout,
    /// The player's body as posed for this frame. See hero.rs.
    figure: actor::hero::Figure,
    /// Take the picture from here (position, yaw, pitch) instead of from the
    /// player's own camera, for portraits of the player.
    lens: Option<(V, f32, f32)>,
    /// Keep `actors` as set up by a capture or benchmark, instead of filling it
    /// from the mission every frame.
    staged: bool,
    /// Leave out the first-person weapons and HUD, for character captures.
    photo: bool,
    /// Get used to the light at once instead of over a second, for single pictures.
    sharp_eyes: bool,
    /// Average with the pictures before even so, as play does.
    lively: bool,
    /// Low quality showed a Glitch with the data of the world in this picture (lowrift.rs).
    torn: bool,
    skip_shadows: bool,
    effects: geometry::Stream,
    passes: light::Passes,
    /// The last picture, for reflections.
    echo: echo::Echo,
    /// The average of the last pictures, for calm edges.
    steady: steady::Steady,
    beams: beams::Beams,
    /// Shadows of arms on chests, chins on necks.
    own: ownshade::OwnShades,
    /// What the wet streets mirror.
    puddle: puddle::Puddle,
    /// The mirror in view.
    glass: looking_glass::LookingGlass,
    /// What the most important window mirrors.
    mirrored: mirrored::Mirrored,
    /// The electric arc in this picture.
    strokes: arclight::Strokes,
    tether: tether::Line,
    /// The player during Blackout.
    veil: hologram::Hologram,
    /// Broken glass in this picture.
    piles: splinters::Piles,
}
struct Scene {
    legacy: bool,
    /// What draws the electric arc.
    arc: arclight::ArcLight,
    tether: tether::Tether,
    oculus: oculus::Glass,
    /// Headquarters, streets and undercity.
    hall: hall::Hall,
    /// Lamp uniforms of the three older programs.
    road: lamps::Slots,
    paving: paving::Road,
    metal: lamps::Slots,
    people: Option<lamps::Slots>,
    rain: downpour::Downpour,
    cargo: Mesh,
    pickups: pickups::Pickups,
    trinkets: pickups::Trinkets,
    /// Weapons of the simple first-person view, for use without asset files.
    blade: Mesh,
    bracer: Mesh,
    launchers: [Mesh; AMMO.len()],
    /// The same weapons as the skinned player carries.
    razor: [Mesh; 3],
    vector: launcher::Launcher,
    torsos: [Mesh; 3],
    arms: [Mesh; 13],
    patrol: Option<skin::Patrol>,
    cast: Option<actor::Cast>,
    thighs: [Mesh; 2],
    shin: Mesh,
    boot: Mesh,
    shadow: u32,
    reflection: u32,
    /// Everything beyond the edge of the platform.
    outside: city::City,
    /// The glass of all windows.
    panes: panes::Panes,
    neon: neon::Neon,
    heaven: u32,
    props: Option<props::Props>,
    litter: litter::Litter,
    garage: garage::Garage,
    splatter: splatter::Splatter,
    splinters: splinters::Splinters,
    marker: marker::Marker,
    contact: contact::Contact,
    streak: streak::Streak,
}
/// A patch of hardened foam: a heap of lumps that shrinks when it gets old.
fn foam(batch: &mut Batch, p: V, left: f32) {
    let seed = (p.0 * 91.).abs() as u32 + (p.2 * 57.).abs() as u32;
    let age = (left / 4.).clamp(0., 1.);
    for i in 0..44 {
        let at = |k: u32| chance(seed + i * 7 + k);
        // Denser in the middle, and flatter towards the edge.
        let far = rounds::PATCH * at(0).powf(0.7);
        let (s, c) = (at(1) * std::f32::consts::TAU).sin_cos();
        let r = (0.05 + 0.13 * at(2)) * (1.2 - 0.65 * far) * age;
        let shade = [0x8f8663, 0x7d7452, 0xa39a76][i as usize % 3];
        oval(batch, p + V(s * far, r * 0.25, c * far), V(r, r * 0.8, r), shade);
    }
}
impl Scene {
    /// The limbs of a person as they are posed in this picture, for arcs that crawl over
    /// them. Machines have a plain rod.
    fn limbs(&self, g: &Game, who: Option<usize>, actors: &[stage::Actor]) -> Vec<shades::Rod> {
        let Some(v) = who.and_then(|i| g.guards.get(i)) else { return Vec::new() };
        let near = actors.iter().find(|a| (a.p - v.b.p).len() < 0.05);
        match (&self.cast, near) {
            (Some(cast), Some(a)) if stage::is_person(v) => {
                let mut rods = cast.rods(a);
                if a.motion.act == Act::Fall && v.look.armed() {
                    // The last two are the weapon, and that has been dropped.
                    rods.truncate(rods.len().saturating_sub(2));
                }
                rods
            }
            _ => {
                let (a, b, thick) = v.axis();
                vec![[(a, thick), (b, thick)]]
            }
        }
    }
    /// Clouds behind everything else: one sheet across the view, just in front
    /// of the far plane.
    unsafe fn heaven(&self, g: &Game, camera: &hall::Camera, plain: bool) {
        let eye = camera.eye;
        glUseProgram(self.heaven);
        let find = |name: &[u8]| glGetUniformLocation(self.heaven, name.as_ptr());
        glUniform3f(find(b"eye\0"), eye.0, eye.1, eye.2);
        glUniform3f(find(b"weather\0"), g.clock, plain as u8 as f32, 0.);
        halos::Halos::frame(self.heaven, 1.);
        glDepthMask(0);
        let (f, r, up) = (camera.forward, camera.right, camera.up());
        let (u, v) = (r * (camera.wide * 490.), up * (camera.tall * 490.));
        glBegin(7);
        quad(eye + f * 240. - u * 0.5 - v * 0.5, u, v);
        glEnd();
        glDepthMask(1);
    }
}
/// Something was pressed. `code` is the usual input for what it means, see keys.rs.
/// `live` is false while a menu or a document is open.
fn press(g: &mut Game, code: i32, live: bool) {
    match code {
        keys::FIRE | keys::AIM | keys::BLOCK | keys::BLOCK_TOO if live && g.spyglass.on() => g.spy_key(),
        keys::FIRE | keys::AIM | keys::BLOCK | keys::BLOCK_TOO if !live || g.remote.is_some() || g.at_play() => {}
        keys::FIRE => g.fire(),
        keys::AIM => g.aim = true,
        keys::BLOCK | keys::BLOCK_TOO => g.guard_up(true),
        _ => g.key(code),
    }
}
/// Something was let go of. Only a few actions care.
fn release(g: &mut Game, code: i32, live: bool) {
    match code {
        keys::BLOCK | keys::BLOCK_TOO => g.guard_up(false),
        keys::AIM if g.aim => {
            g.aim = false;
            if live {
                g.power(0)
            }
        }
        _ => {}
    }
}

/// Player-facing display state that is not part of the mission itself.
#[derive(Default)]
struct View {
    settings: Settings,
    ui: hud::Ui,
    /// A thumb button on its way from a tap to a hold.
    thumb: keys::Thumb,
    /// Chooses how many pixels are drawn, for the option AUTO.
    pace: pace::Pace,
    /// The best results of all missions.
    debrief: hud::debrief::Records,
}
impl View {
    /// Tangent of half the vertical field of view: how far the picture spreads
    /// up and down per metre of distance.
    fn slope(&self) -> f32 {
        (self.settings.fov.to_radians() * 0.5).tan()
    }
    /// A mouse button went down or came up during play.
    fn button(&mut self, g: &mut Game, button: i32, down: bool, live: bool) {
        let keys = &self.settings.keys;
        if down {
            // Two thumb buttons in quick succession: the first one was a tap.
            if let Some(code) = self.thumb.overtaken(button, keys) {
                press(g, code, live);
            }
            if let Some(code) = self.thumb.press(button, keys) {
                press(g, code, live);
            }
            return;
        }
        match self.thumb.release(button, keys) {
            Some(code) if live => press(g, code, live),
            _ => release(g, keys.meaning(keys::MOUSE + button), live),
        }
    }
    /// Time goes by for a thumb button that is held down. Screens that stop the
    /// game also make it forget the button.
    fn wait(&mut self, g: &mut Game, seconds: f32) {
        if g.frozen() {
            self.thumb.forget();
        } else if let Some(code) = self.thumb.pass(seconds, &self.settings.keys) {
            press(g, code, true);
        }
    }
}
#[test]
fn mouse_buttons_reach_the_powers() {
    let (mut g, mut view) = (Game::new(), View::default());
    g.menu = false;
    let frame = 1. / 60.;
    // Tap 4: Overclock, when the button comes up.
    view.button(&mut g, 4, true, true);
    view.wait(&mut g, frame);
    assert_eq!(g.slow, 0.);
    view.button(&mut g, 4, false, true);
    assert!(g.slow > 0. && g.cloak == 0.);
    // Hold 5: Blackout, while it is still down, and no Impulse afterwards.
    g.energy = 100.;
    view.button(&mut g, 5, true, true);
    for _ in 0..20 {
        view.wait(&mut g, frame);
    }
    assert!(g.cloak > 0.);
    let left = g.energy;
    view.button(&mut g, 5, false, true);
    assert_eq!((g.energy, g.waves.len()), (left, 0));
    // Tap 5: Impulse.
    g.energy = 100.;
    view.button(&mut g, 5, true, true);
    view.button(&mut g, 5, false, true);
    assert!(g.energy < 100. && !g.waves.is_empty());
    // A menu in between forgets the button.
    g.energy = 100.;
    view.button(&mut g, 5, true, true);
    g.menu = true;
    view.wait(&mut g, frame);
    g.menu = false;
    view.wait(&mut g, 1.);
    view.button(&mut g, 5, false, true);
    assert_eq!(g.energy, 100.);
    // Button 4 and right after it button 5: the first one is not lost.
    (g.slow, g.energy) = (0., 100.);
    view.button(&mut g, 4, true, true);
    view.button(&mut g, 5, true, true);
    assert!(g.slow > 0.);
    view.button(&mut g, 4, false, true);
    let waves = g.waves.len();
    view.button(&mut g, 5, false, true);
    assert_eq!(g.waves.len(), waves + 1);
    // The right button still aims.
    view.button(&mut g, 3, true, true);
    assert!(g.aim);
    view.button(&mut g, 3, false, true);
    assert!(!g.aim);
}

// Match glFrustum below. Test a conservative bounding sphere so shoulders,
// guns and prone bodies remain visible when the actor origin leaves the frame.
fn actor_visible(offset: V, forward: V, right: V, aspect: f32, slope: f32) -> bool {
    const RADIUS: f32 = 1.2;
    let depth = offset.dot(forward);
    if depth < 0.05 - RADIUS || depth > 250. + RADIUS {
        return false;
    }
    let up = V(
        -forward.1 * right.2,
        forward.0 * right.2 - forward.2 * right.0,
        forward.1 * right.0,
    );
    let inside = |axis: V, slope: f32| {
        offset.dot(axis).abs() <= depth * slope + RADIUS * (1. + slope * slope).sqrt()
    };
    inside(right, slope * aspect) && inside(up, slope)
}
#[test]
fn guard_visibility_includes_silhouettes_at_frame_edges() {
    let view = |p: V| actor_visible(p, Z * (-1.), X, 1., 0.76);
    assert!(view(V(8., 0., -10.)));
    assert!(view(V(0., -8., -10.)));
    assert!(!view(V(10., 0., -10.)));
    assert!(!view(V(0., 12., -10.)));
    assert!(!view(Z * 2.));
    assert!(actor_visible(X * 10., X, Z, 1.6, 0.76));
    assert!(actor_visible(Y * 10., Y, X, 1.6, 0.76));
}
/// The first-person weapons without asset files: rigid models that sway together.
unsafe fn simple_hands(scene: &Scene, g: &Game, here: &lamps::Light) {
    scene.metal.set(g, here);
    glPushMatrix();
    // A quick diagonal cut and slower recovery. Keep the camera and
    // crosshair stable while the weapons follow opposite arms.
    let sway = g.gait.sway() * if g.aim { 0.2 } else { 1. };
    let t = (1. - g.slash / 0.34).clamp(0., 1.);
    let u = if t < 0.33 { t / 0.33 } else { (1. - t) / 0.67 };
    let cut = u * u * (3. - 2. * u);
    glTranslatef(
        0.415 + sway.0 - 0.51 * cut,
        -0.398 + sway.1 + 0.16 * cut,
        -0.64 + sway.2 - 0.12 * cut,
    );
    let roll = 6. + 67. * cut;
    let pitch = -29. + 11. * cut;
    glRotatef(roll, 0., 0., 1.);
    glRotatef(pitch, 1., 0., 0.);
    scene.blade.draw();
    // Anchor the bracer at the wrist while the blade rolls in the grip.
    glTranslatef(WRIST.0, WRIST.1, WRIST.2);
    glRotatef(-pitch, 1., 0., 0.);
    glRotatef(-roll, 0., 0., 1.);
    scene.bracer.draw();
    glPopMatrix();
    let recoil = if g.slash > 0. {
        0.
    } else {
        (g.cool - 0.4).max(0.) * 0.5
    };
    glTranslatef(
        -0.43 - sway.0,
        -0.39 + sway.1 - 0.09 * cut,
        -0.71 - sway.2 + recoil,
    );
    glRotatef(-14., 0., 1., 0.);
    scene.launchers[g.round].draw();
    glLoadIdentity();
}
/// About where the launcher of the simple hands ends, or that of the simple body: which
/// way its left side, its top and its front look, and where it is. For the electric arc.
/// `seen`: the body is seen from outside.
fn simple_launcher(g: &Game, camera: &hall::Camera, seen: bool) -> [f32; 16] {
    let (right, up, ahead) = if seen { (g.right(), Y, g.dir().flat().unit()) } else { (camera.right, camera.up(), camera.forward) };
    let p = if seen { g.b.p + Y * 1.12 - right * 0.33 + ahead * 0.38 } else { camera.eye - right * 0.31 - up * 0.34 + ahead * 0.95 };
    let (x, y, z) = (right * -1., up, ahead);
    [x.0, x.1, x.2, 0., y.0, y.1, y.2, 0., z.0, z.1, z.2, 0., p.0, p.1, p.2, 1.]
}
unsafe fn draw(
    targets: &mut Targets,
    g: &Game,
    view: &View,
    w: i32,
    h: i32,
    id: u32,
    post: u32,
    model: u32,
    scene: &Scene,
) {
    meter::mark("prepare");
    let aspect = w as f32 / h as f32;
    // The scene can be drawn smaller than the window. steady.rs then makes a picture in full
    // size out of the last ones, and in LOW a small one is stretched at the end.
    let window = (w, h);
    let single = (targets.photo || targets.sharp_eyes) && !targets.lively;
    let shrink = view.share(post != 0, single);
    let (w, h) = ((w * shrink / 100).max(2), (h * shrink / 100).max(2));
    // The size of whatever is drawn after the averaging.
    let large = if post != 0 { window } else { (w, h) };
    targets.passes.large = large;
    // The view widens for an instant during a Glitch, like a gulp of air, and on the way
    // down onto somebody.
    headwork::calm(!view.settings.flashes);
    let slope = view.slope() * (1. + 0.22 * g.gulp() + gore::gulp(g) + 0.13 * g.grapple.rush + g.lunge()) / g.oculus.power();
    closer::set(g.oculus.power());
    // Half height of the picture on the near plane, 5 cm in front of the eye.
    let b = 0.05 * slope as f64;
    let a = aspect as f64 * b;
    // Is the player's own body in the picture?
    let seen = g.body_in_view() || targets.lens.is_some() || g.remote.is_some();
    // The packed people replace the simple bodies. With --procedural there is no
    // cast, so everyone falls back to human().
    if scene.cast.is_some() && !targets.staged {
        targets.actors = stage::people(g, seen);
    }
    let (e, yaw, pitch, roll) = targets.lens.map_or_else(|| g.sight(), |(e, yaw, pitch)| (e, yaw, pitch, 0.));
    lamps::flash(g, e, !view.settings.flashes);
    blasts::bent(post != 0);
    splatter::show(view.settings.blood);
    let camera = hall::Camera::new(e, yaw, pitch, aspect, slope).rolled(roll);
    // The player's own body: skinned if its files are there. One pose serves the
    // shadow and the main pass.
    let own = scene.cast.as_ref().filter(|c| c.has_player());
    if let Some(cast) = own {
        cast.pose_player(g, &mut targets.figure);
    }
    shades::prepare(g, e, &targets.actors, scene.cast.as_ref(), &targets.figure);
    targets.veil.begin(g, view, post == 0, [scene.cast.as_ref().map_or(model, |c| c.program()), model]);
    // Is the player's body in the picture, from outside or by looking down at it? As a
    // hologram it flickers, so it cannot be averaged with the pictures before.
    // Whoever hangs over the player's shoulder becomes one, too, and is drawn with it.
    let burden = g.veil.any() && g.carry.is_some();
    let itself = own.is_some() && (seen || !targets.photo && (g.sees_own_body() || burden));
    let late = post != 0 && g.veil.any();
    let mut frame = Frame {
        camera,
        size: (w, h),
        plain: post == 0,
        calm: !view.settings.flashes,
        seen: seen && own.is_some(),
        clasp: 0.,
        lens: 0.,
        arc: None,
    };
    let (forward, right) = (camera.forward, camera.right);
    // Every picture is taken from a slightly different place within one pixel.
    // Everybody's place, and as the last one the player's own.
    let places = targets.actors.iter().map(|a| a.p).chain([g.b.p]);
    let nudge = targets.steady.nudge(post != 0 && !single, shrink, places);
    targets.echo.grain = targets.steady.grain();
    // The same shift as a part of the picture's half width and height.
    let nudge = (2. * nudge.0 as f64 / w as f64, 2. * nudge.1 as f64 / h as f64);
    let world = |nudge: (f64, f64)| {
        let (x, y) = (a * nudge.0, b * nudge.1);
        glMatrixMode(5889);
        glLoadIdentity();
        glFrustum(x - a, x + a, y - b, y + b, 0.05, 250.);
        glMatrixMode(5888);
        glLoadIdentity();
        glRotatef(roll.to_degrees(), 0., 0., 1.);
        glRotatef(-pitch.to_degrees(), 1., 0., 0.);
        glRotatef(yaw.to_degrees(), 0., 1., 0.);
        glTranslatef(-e.0, -e.1, -e.2);
    };
    let focus = light::focus(e, forward);
    let skip = targets.skip_shadows;
    targets.passes.focus = focus;
    meter::mark("sun shadows");
    if post != 0 {
        targets.passes.start(scene, g, &targets.actors, &targets.figure, &camera, w, h, skip);
    }
    meter::mark("flashlights");
    // Flashlights: draw their shadow maps, then tell everyone who shades surfaces.
    targets.beams.prepare(g, &camera, &mut targets.effects, scene.legacy);
    let hands = !g.third && !g.menu && !targets.photo && g.remote.is_none() && g.cabinet.lean < 0.6;
    // Without the files of the arms, simple hands appear.
    let armed = hands && g.optic < 0.97 && scene.people.is_some() && own.is_some_and(|c| c.has_arms());
    if post != 0 {
        meter::mark("own shadows");
        let solid = !g.veil.any();
        let bodies = ownshade::Bodies { actors: &targets.actors, figure: &mut targets.figure, arms: armed && solid, body: itself && seen && solid, gone: !solid };
        targets.own.prepare(bodies, scene, g, &camera, &mut targets.effects, single);
    }
    let lit = [scene.hall.program(), scene.litter.program, scene.splatter.program, scene.panes.program, scene.paving.program];
    for program in [Some(id), Some(model)]
        .into_iter()
        .chain(lit.map(Some))
        .chain(scene.garage.programs().map(Some))
        .chain([scene.props.as_ref().map(|p| p.program), scene.cast.as_ref().map(|c| c.program())])
        .flatten()
    {
        targets.beams.feed(program);
    }
    light::configure(scene.outside.program(), false, skip, focus);
    light::configure(scene.neon.program, false, skip, focus);
    light::configure(scene.litter.program, false, skip, focus);
    light::configure(scene.splatter.program, false, skip, focus);
    if let Some(props) = &scene.props {
        light::configure(props.program, false, skip, focus);
    }
    storm::shine(g.clock, !view.settings.flashes);
    if post == 0 && shrink < 100 {
        targets.passes.small(w, h);
    }
    glViewport(0, 0, w, h);
    glClearColor(0.03, 0.02, 0.03, 1.);
    glClear(16640);
    if post == 0 {
        lowrift::world(g);
    }
    world(nudge);
    glEnable(2929);
    glDisable(3042);
    glUseProgram(id);
    glUniform3f(glGetUniformLocation(id, b"eye\0".as_ptr()), e.0, e.1, e.2);
    glUniform3f(
        glGetUniformLocation(id, b"weather\0".as_ptr()),
        g.clock,
        0.,
        0.,
    );
    glUseProgram(scene.reflection);
    glUniform3f(
        glGetUniformLocation(scene.reflection, b"weather\0".as_ptr()),
        g.clock,
        0.,
        0.,
    );
    glUseProgram(id);
    meter::mark("road mirror");
    // Only worth it when the street can be in the picture.
    let wet = post != 0 && pitch < 0.66 && e.1 > 0. && lamps::at(g, e).shelter < 0.5 && scene.hall.road_in_view(&camera);
    scene.splatter.pond(w, h, wet);
    light::configure(scene.outside.program(), post != 0, skip, focus);
    light::configure(scene.neon.program, post != 0, skip, focus);
    light::configure(scene.paving.program, post != 0, skip, focus);
    for program in scene.garage.programs() {
        light::configure(program, post != 0, skip, focus);
    }
    light::configure(scene.litter.program, post != 0, skip, focus);
    light::configure(scene.splatter.program, post != 0, skip, focus);
    if let Some(props) = &scene.props {
        light::configure(props.program, post != 0, skip, focus);
    }
    if let Some(cast) = &scene.cast {
        light::configure(cast.program(), post != 0, skip, focus);
    }
    light::configure(scene.hall.program(), post != 0, skip, focus);
    light::configure(scene.panes.program, post != 0, skip, focus);
    light::configure(model, post != 0, skip, focus);
    glUniform3f(
        glGetUniformLocation(model, b"cameraPos\0".as_ptr()),
        e.0,
        e.1,
        e.2,
    );
    glUniform3f(
        glGetUniformLocation(model, b"cameraAngles\0".as_ptr()),
        yaw,
        pitch,
        roll,
    );
    targets.echo.feed(scene.hall.program(), false);
    targets.echo.feed(scene.splatter.program, post != 0);
    if wet {
        targets.puddle.reflect(scene, g, &targets.echo, &camera, (w, h));
    }
    meter::mark("looking glass");
    // The room as the nearest mirror shows it, then on to the real one.
    targets.glass.look(scene, g, &camera, &targets.actors, &targets.figure, &mut targets.effects, model, &mut targets.veil);
    if post != 0 {
        scene.garage.look_around(scene, g, &camera, &mut targets.effects);
        meter::mark("window mirror");
        let now = mirrored::Now { single, size: (w, h), metal: model, angles: V(yaw, pitch, roll), skip, focus };
        meter::hold(true);
        targets.mirrored.look(scene, g, &camera, now, &targets.actors, &targets.figure, &mut targets.effects, &mut targets.veil);
        meter::hold(false);
        targets.passes.world();
        targets.echo.feed(scene.hall.program(), true);
    } else {
        targets.passes.plain(shrink < 100);
    }
    glViewport(0, 0, w, h);
    light::configure(id, post != 0, skip, focus);
    // The original street carries its lamps inside its shader.
    scene.road.set(g, &lamps::Light::default());
    meter::mark("walls");
    scene.hall.draw(g, &camera, hall::Eye::Player, &mut targets.effects);
    meter::mark("streets");
    glUseProgram(id);
    if e.1 > -3. {
        scene.paving.draw(g, &scene.hall, &camera, (w, h, wet));
        glUseProgram(id);
        glTexCoord3f(0., 0., 0.);
    }
    meter::mark("props");
    props::draw(scene.props.as_ref(), g, &camera);
    meter::mark("litter");
    scene.litter.draw(g, &camera, &mut targets.effects, scene.legacy);
    scene.garage.draw(g, &camera, &scene.litter, post != 0);
    meter::mark("blood");
    scene.splatter.draw(g, &camera, post == 0);
    meter::mark("city");
    if !camera.buried() {
        scene.outside.draw(g, &camera, hall::Eye::Player);
        if post == 0 {
            scene.outside.wires(g, &camera);
        }
    }
    scene.heaven(g, &camera, post == 0);
    // After everything the signs hang on or stand in front of.
    scene.neon.draw(g, e, post != 0);
    meter::mark("things");
    scene.pickups.draw(g, &camera, &scene.metal);
    scene.trinkets.draw(g, &camera, &scene.metal);
    targets.glass.draw();
    let modelled = scene.cast.as_ref().zip(scene.people.as_ref()).is_some_and(|(c, slots)| c.machines(g, &camera, slots));
    // Markers and pickups are lit like the place the camera is in.
    let here = lamps::at(g, e);
    scene.road.set(g, &here);
    let batch = &mut targets.effects.batch;
    pickups::glints(batch, g, &camera);
    pickups::arc(batch, g, &camera);
    pickups::landing(batch, g, &camera);
    let mut housings = Vec::new();
    for (i, cam) in g.cams.iter().enumerate() {
        let p = &cam.p;
        if modelled || !camera.sees(*p, 1.2) {
            continue;
        }
        let live = g.cam_live(i);
        // A rod from the ceiling, the housing, and a light that tells its state.
        let ahead = cam.face.flat().unit();
        let (joint, back) = (*p + Y * 0.10, ahead * -0.2);
        tube(batch, joint + back, *p + back + Y * 0.42, 0.03, 0.03, STEEL, 10);
        tube(batch, *p + back + Y * 0.36, *p + back + Y * 0.42, 0.05, 0.12, STEEL, 16);
        // A dead camera hangs its head.
        let tilt = if cam.dead { 0.95 } else { -cam.face.unit().1.asin() * 0.6 + 0.12 };
        let glow = if live { V(0.11, 0.035, 0.035) } else if g.cam_ours(i) { V(0.02, 0.10, 0.12) } else { V(0.03, 0.03, 0.03) };
        housings.push((joint + back, ahead.0.atan2(ahead.2), tilt, glow));
        // The ring around the lens tells its state from across a room.
        let along = ahead * tilt.cos() - Y * tilt.sin();
        let up = ahead * tilt.sin() + Y * tilt.cos();
        let lens = joint + back + along * 0.545 + up * 0.03;
        tube(batch, lens, lens + along * 0.03, 0.088, 0.088, if live { RED } else if g.cam_ours(i) { ICE } else { INK }, 20);
        tube(batch, lens + along * 0.02, lens + along * 0.034, 0.066, 0.066, INK, 20);
        // Its back is dark, or it would look like a lamp from behind.
        tube(batch, lens - along * 0.012, lens + along * 0.004, 0.091, 0.091, INK, 20);
    }
    for lure in &g.lures {
        oval(batch, lure.point, V(0.052, 0.052, 0.052), LURE_COLOR);
        let progress = 1. - lure.timer / PULSE_INTERVAL;
        if progress < 0.65 {
            let (right, up) = if lure.normal.1 != 0. {
                (X, Z)
            } else if lure.normal.0 != 0. {
                (Z, Y)
            } else {
                (X, Y)
            };
            district::ring(
                batch,
                lure.point,
                right,
                up,
                0.08 + progress * 0.74,
                0.018,
                LURE_COLOR,
                28,
            );
        }
    }
    for (p, left) in &g.pings {
        // A listening post: one slow ring for every pulse.
        oval(batch, *p, V(0.045, 0.045, 0.045), ROUND_COLORS[TAG]);
        let t = 1. - (left / rounds::PULSE).fract();
        district::ring(batch, *p, X, Z, 0.1 + t * 1.1, 0.012 * (1. - t) + 0.002, ROUND_COLORS[TAG], 32);
    }
    for (p, left) in &g.foam {
        foam(batch, *p, *left);
    }
    if g.fate != Fate::Active {
        cube(batch, EXIT, V(2., 0.06, 2.), ICE)
    }
    // Ask once per frame. The marker and the HUD show the same answer.
    let reach = if g.aim { g.reach() } else { None };
    targets.effects.flush(scene.legacy);
    for r in g.rats.iter().filter(|r| r.hidden <= 0. && (r.p - camera.eye).len() < 24.) {
        // Bounding along, or sitting up to sniff. The dead lie on their backs.
        let (lift, tilt) = if r.dead {
            (0.05, std::f32::consts::PI)
        } else if r.pace > 0. {
            (0.006 * r.legs.sin().abs(), 0.13 * r.legs.sin())
        } else {
            (0., -0.1 - 0.12 * (g.clock * 2.1 + r.luck as f32).sin().max(0.))
        };
        scene.litter.show(g, &camera, clutter::Piece::Rat, r.p + Y * lift, r.turn, tilt, O);
    }
    scene.litter.show(g, &camera, clutter::Piece::Duck, vermin::duck(g.clock), g.clock * 0.07, 0.04 * (g.clock * 1.3).sin(), O);
    for (i, (p, turn, tilt, light)) in housings.into_iter().enumerate() {
        scene.litter.rim(glow::rim(g, i));
        scene.litter.show(g, &camera, clutter::Piece::Camera, p, turn, tilt, light);
    }
    scene.litter.rim(O);
    glUseProgram(id);
    scene.contact.draw(&mut targets.effects, scene.legacy, g, &camera, targets.actors.is_empty());
    scene.metal.set(g, &here);
    for (i, b) in g.guards.iter().enumerate() {
        // Drones and turrets belong to hall.rs.
        if scene.cast.is_some() || !stage::is_person(b) {
            continue;
        }
        // Whoever is being assassinated has no life left, but stands until the player lets go.
        let held = g.assassin.now.is_some_and(|s| s.victim == i && !s.loose);
        let prone = b.sleep || b.hp <= 0 && !held;
        let center = b.b.p + Y * if prone { 0.23 } else { 0.9 };
        if !actor_visible(center - e, forward, right, aspect, slope) {
            continue;
        }
        human(
            scene,
            b.b.p,
            b.face,
            if b.boss { GOLD } else { RED },
            prone,
            b.gait,
        )
    }
    if seen && own.is_none() {
        human(scene, g.b.p, g.dir().flat(), ICE, false, g.gait)
    }
    meter::mark("people");
    glEnable(3042);
    sights::behind(g, scene.cast.as_ref(), &camera, post == 0);
    glDisable(3042);
    if let (Some(cast), Some(slots)) = (&scene.cast, &scene.people) {
        targets.lookout.look(g, e, &targets.actors);
        // Whoever lies on the player's shoulder disappears under the same veil.
        let taken = g.veil.any() && itself;
        cast.weather(g.clock, 1.);
        for (i, a) in targets.actors.iter().enumerate().filter(|(_, a)| !a.hidden && !(taken && a.slung())) {
            let far = (a.p - e).len();
            // Whoever hangs over the shoulder is next to the eyes, not ahead of them.
            if closer::looks(far) < 90. && targets.lookout.sees(i) && (far < 2.2 || actor_visible(a.p + Y * 0.9 - e, forward, right, aspect, slope)) {
                slots.set(g, &lamps::at(g, a.p + Y * 1.1));
                targets.steady.tag(post != 0);
                cast.number(targets.steady.number(i));
                cast.wounded(if splatter::shown() { a.wound } else { [0.; 4] });
                targets.own.wear(cast.program(), Some(ownshade::Who::Actor(i)));
                cast.draw(a.look, &a.motion, a.p, a.facing, e, false);
            }
        }
        targets.own.wear(cast.program(), None);
        cast.wounded([0.; 4]);
        for at in cast.drinks(e).into_iter().filter(|at| actor_visible(*at - e, forward, right, aspect, slope)) {
            slots.set(g, &lamps::at(g, at));
            targets.steady.tag(post != 0);
            cast.number(1.);
            let director = targets.actors.iter().find(|a| a.look == motion::Look::Voss);
            cast.draw_drinks(director.map(|a| &a.motion), e, at);
        }
        if itself && !late {
            targets.steady.tag(post != 0);
            cast.number(targets.steady.number(targets.actors.len()));
            own_body(targets, scene, g, &frame);
        }
        targets.steady.tag(post == 0);
        cast.number(1.);
    }
    sights::over(g, scene.cast.as_ref(), &camera, post == 0);
    glow::draw(g, &camera, post == 0);
    if let Some(cast) = &scene.cast {
        cast.halos(g, &camera, post == 0);
    }
    if post == 0 {
        scene.rain.draw(g, &camera, h, true);
        leaks(g, e, view);
    }
    glEnable(3042);
    meter::mark("glass, smoke");
    targets.piles.plan(&scene.splinters, g, &camera, large.1, post != 0, &scene.panes);
    if targets.piles.any() {
        for p in scene.splinters.programs() {
            targets.beams.feed(p);
            light::configure(p, post != 0, skip, focus);
            targets.echo.feed(p, post != 0);
        }
        targets.piles.still(&scene.splinters, g, &camera);
    }
    scene.hall.pools(g, &camera, &mut targets.effects);
    scene.panes.draw(g, &camera, &scene.hall, (w, h), &targets.mirrored, post == 0, &mut targets.effects);
    scene.hall.steam(g, &camera, &mut targets.effects);
    if post == 0 {
        scene.hall.hazy(g, &camera, &mut targets.effects);
    }
    // The electric arc and its sparks. In first person the part near the eye is drawn with
    // the hands. `slim` is their lens.
    let slim = SLOPE as f32 * 100. / view.settings.hands.max(1) as f32;
    let burning = g.round == ARC && g.held.is_none() || g.grapple.out() || g.arc.on > 0. || !g.glints.is_empty()
        || g.burns.iter().any(|b| b.hot > 0.03) || g.charged.iter().any(|t| *t > 0.);
    frame.arc = (burning && !scene.legacy).then(|| {
        match own {
            Some(cast) if armed => cast.aim_launcher(g, &mut targets.figure, e),
            // Seen from outside, the launcher is on the body that has just been drawn.
            Some(_) if !hands => {}
            _ => targets.figure.launcher = simple_launcher(g, &camera, seen),
        }
        let nozzle = arclight::Nozzle::new(&targets.figure.launcher, &camera, if armed { slope / slim } else { 1. });
        let limbs = [g.arc.who, g.arc.side].map(|i| scene.limbs(g, i, &targets.actors));
        targets.strokes.plan(g, &camera, large, nozzle, !view.settings.flashes, &limbs);
        targets.tether.plan(g, &camera, large, nozzle.at, nozzle.out, !view.settings.flashes);
        if armed { arclight::Part::Far } else { arclight::Part::Whole }
    });
    if post == 0 {
        fast(targets, scene, g, &frame, reach.as_ref());
    }
    glDisable(3042);
    // Seen from outside it belongs to the world, so before the depth starts anew for the arms.
    if g.third && post == 0 && g.wields() {
        smear(targets, scene, g, &frame, true);
    }
    meter::mark("hands");
    // Hands on a victim have to go behind and into them, so for a drop assassination
    // the arms share the depth and, little by little, the lens of the world.
    // The same for hands on a rung or a ledge, or around a throat.
    let clasp = if targets.photo { 0. } else { g.clasp().max(g.slaughter()).max(g.on_the_wall()).max((g.piano.lean > piano::HANDS) as u8 as f32).max((g.poise.grab - 0.02) / 0.98) };
    if clasp > 0. {
    } else if post != 0 {
        targets.passes.hands();
    } else if !lowrift::hands(g) {
        glClear(256);
    }
    glLoadIdentity();
    // The arms keep their own field of view, so that widening the picture does
    // not stretch them. SIZE OF YOUR HANDS in the options changes it.
    let spread = slim as f64;
    frame.clasp = clasp;
    frame.lens = slim + (slope - slim) * clasp;
    let arms = |nudge: (f64, f64)| {
        glMatrixMode(5889);
        glLoadIdentity();
        let (near, far) = if clasp > 0. { (0.05, 250.) } else { (0.03, 8.) };
        let tall = near * (spread + (slope as f64 - spread) * clasp as f64);
        let wide = tall * aspect as f64;
        let (x, y) = (wide * nudge.0, tall * nudge.1);
        glFrustum(x - wide, x + wide, y - tall, y + tall, near, far);
        glMatrixMode(5888);
        glLoadIdentity();
        // Out of the way of the lens in the mask: down, and a little closer to the body.
        let away = g.optic * g.optic * (3. - 2. * g.optic);
        glTranslatef(0., -0.42 * away, 0.10 * away);
        glRotatef(roll.to_degrees(), 0., 0., 1.);
        glRotatef(-pitch.to_degrees(), 1., 0., 0.);
        glRotatef(yaw.to_degrees(), 0., 1., 0.);
        glTranslatef(-e.0, -e.1 - g.sunk(), -e.2);
    };
    // The simple ones cannot play.
    if hands && !armed && g.optic < 0.97 && g.piano.lean < piano::HANDS {
        simple_hands(scene, g, &here);
    }
    if armed && !late {
        arms(nudge);
        own_arms(targets, scene, g, &frame, &here);
        let away = g.optic * g.optic * (3. - 2. * g.optic);
        let sunk = V(0., -0.42 * away, 0.10 * away);
        targets.steady.arms = Some(wrists::Pose { parts: targets.figure.parts, camera: hall::Camera { eye: e + Y * g.sunk(), ..camera }, sunk, lens: frame.lens });
        glLoadIdentity();
    }
    if armed && post == 0 {
        arms(nudge);
        muzzle(targets, scene, g, &frame);
        glLoadIdentity();
    }
    glUseProgram(0);
    glDisable(2929);
    glMatrixMode(5889);
    glLoadIdentity();
    meter::mark("brightness");
    if post != 0 {
        targets.passes.settle(g, &mut targets.steady, &targets.beams, camera, here.shelter);
        // Every drop is somewhere else in the next picture, so rain cannot be averaged.
        // The same goes for a hologram that flickers.
        meter::mark("rain, light, hologram");
        world((0., 0.));
        frame.size = large;
        glEnable(2929);
        if itself && late {
            own_body(targets, scene, g, &frame);
        }
        scene.rain.draw(g, &camera, large.1, false);
        leaks(g, e, view);
        fast(targets, scene, g, &frame, reach.as_ref());
        if g.third && g.wields() {
            smear(targets, scene, g, &frame, true);
        }
        if armed {
            if clasp <= 0. {
                targets.passes.hands();
            }
            arms((0., 0.));
            if late {
                glDisable(3042);
                own_arms(targets, scene, g, &frame, &here);
            }
            muzzle(targets, scene, g, &frame);
        }
        glDisable(3042);
        glDisable(2929);
        glMatrixMode(5888);
        glLoadIdentity();
        glMatrixMode(5889);
        glLoadIdentity();
        let post = nightmare::program(post, g, view.settings.flashes);
        targets.passes.resolve(post, g.clock, single);
        targets.beams.lens(post, &camera, here.shelter);
        glUniform3f(
            glGetUniformLocation(post, b"lens\0".as_ptr()),
            large.0 as f32,
            large.1 as f32,
            g.flash,
        );
        nightmare::tell(post, g, large, &camera, view.settings.flashes);
        gravity::tell(post, g, &camera, !view.settings.flashes);
        gore::tell(post, g, &camera, view.settings.flashes);
        hud::feed::tell(post, g, !view.settings.flashes, aspect);
        glUniform3f(
            glGetUniformLocation(post, b"view\0".as_ptr()),
            slope,
            0.,
            0.,
        );
        meter::mark("lens");
        glBegin(7);
        quad(V(-1., -1., 0.), X * 2., Y * 2.);
        glEnd();
        glUseProgram(0);
        meter::mark("echo, edges");
        targets.passes.keep(&mut targets.echo, camera);
        targets.passes.finish(window, g.clock);
    } else {
        // A Glitch in LOW: the data of the world, over the picture as it is.
        let torn = lowrift::draw(g, large, &camera, slope, view.settings.flashes);
        targets.torn = torn;
        if shrink < 100 {
            glUseProgram(0);
            targets.passes.stretch(window, g.clock);
        }
    }
    if targets.photo {
        return;
    }
    meter::mark("display");
    scene.oculus.draw(g, window, post == 0, !view.settings.flashes);
    // Flat overlay: 720 units high, origin in the top left corner.
    let width = 720. * aspect;
    glOrtho(0., width as f64, 720., 0., -1., 1.);
    glMatrixMode(5888);
    // Most of the HUD is see-through.
    glEnable(3042);
    glBlendFunc(770, 771);
    if post == 0 {
        if !targets.torn {
            nightmare::slices(g, window, width, view.settings.flashes);
        }
        gore::plain(g, &camera, window, width, view.settings.flashes);
    }
    // The display in the player's eye stumbles along with the picture.
    let jolt = nightmare::jolt(g, view.settings.flashes);
    glTranslatef(jolt.0, jolt.1, 0.);
    hud::draw(g, view, width, slope, reach);
    glDisable(3042);
}
/// What the functions below have to know about the picture that is being drawn.
#[derive(Clone, Copy)]
struct Frame {
    camera: hall::Camera,
    size: (i32, i32),
    /// Low quality: no averaging, no glow, and smaller flashes for that.
    plain: bool,
    /// For eyes that cannot take flashes.
    calm: bool,
    /// The player's body is seen from outside.
    seen: bool,
    /// How far the arms reach into the world, on a victim, and half the height of what
    /// their lens shows at a distance of one metre.
    clasp: f32,
    lens: f32,
    /// Which part of the electric arc is drawn with the world, if there is one.
    arc: Option<arclight::Part>,
}
/// The player's own body, from outside or by looking down at it. During Blackout it is a
/// hologram (hologram.rs).
unsafe fn own_body(targets: &mut Targets, scene: &Scene, g: &Game, f: &Frame) {
    let (Some(cast), Some(slots)) = (&scene.cast, &scene.people) else { return };
    let (eye, light) = (f.camera.eye, lamps::at(g, g.b.p + Y * 1.1));
    let part = if f.seen { hologram::Part::Body } else { hologram::Part::Below };
    glDisable(3042);
    targets.veil.lift(part, &f.camera, &targets.figure.rods(), targets.figure.fists(), f.size.0, f.size.1);
    slots.set(g, &light);
    if f.seen {
        targets.own.wear(cast.program(), Some(ownshade::Who::Player));
        cast.draw_player(&targets.figure, eye, false);
        targets.own.wear(cast.program(), None);
        scene.metal.set(g, &light);
        if let Some(b) = g.grasped() {
            scene.trinkets.in_hand(b, &targets.figure.hand);
            scene.metal.set(g, &light);
        }
        glPushMatrix();
        glMultMatrixf(targets.figure.launcher.as_ptr());
        scene.vector.shine(g, &mut targets.effects, scene.legacy, f.calm);
        scene.tether.seated(g, &mut targets.effects, scene.legacy);
        glPopMatrix();
    } else if g.sees_own_body() {
        cast.draw_own_body(g, &targets.figure, eye);
    }
    for a in targets.actors.iter().filter(|a| g.veil.any() && a.slung()) {
        slots.set(g, &lamps::at(g, a.p + Y * 1.1));
        cast.draw(a.look, &a.motion, a.p, a.facing, eye, false);
    }
    targets.veil.lay();
}
/// The arms in front of the camera with all they hold. Their lens is set already. `here`
/// is the light at the player's eyes.
unsafe fn own_arms(targets: &mut Targets, scene: &Scene, g: &Game, f: &Frame, here: &lamps::Light) {
    let (Some(cast), Some(slots)) = (&scene.cast, &scene.people) else { return };
    let camera = &f.camera;
    if g.arc.on > 0. {
        // From a little above and before it, where the bright beginning of the arc is.
        lamps::arc_from(arclight::tip(&targets.figure.launcher) + camera.up() * 0.10 + camera.forward * 0.02);
    }
    targets.veil.lift(hologram::Part::Arms(f.clasp > 0.), camera, &[], targets.figure.hands(), f.size.0, f.size.1);
    slots.set(g, here);
    targets.own.wear(cast.program(), Some(ownshade::Who::Player));
    cast.draw_arms(g, &mut targets.figure, camera.eye);
    targets.own.wear(cast.program(), None);
    scene.metal.set(g, here);
    targets.own.wear(scene.metal.program(), Some(ownshade::Who::Player));
    if let Some(b) = g.grasped() {
        scene.trinkets.in_hand(b, &targets.figure.blade);
        scene.metal.set(g, here);
    } else if g.wields() {
        glPushMatrix();
        glMultMatrixf(targets.figure.blade.as_ptr());
        // The option BLOOD hides it here, too.
        scene.streak.redden(if splatter::shown() { g.poise.cuts.red(g.poise.swing).max(g.smear.blade()) } else { 0. });
        // Flipped at a sprint, the steel catches the light for a few pictures.
        scene.streak.gleam(actor::hero::arms::glint(g.poise.grip), f.plain || f.calm);
        // Fresh in the hand, its parts are still sliding out.
        for (part, back) in scene.razor.iter().zip(targets.figure.folded()) {
            glTranslatef(0., -back, 0.);
            part.draw();
            glTranslatef(0., back, 0.);
        }
        glPopMatrix();
        scene.streak.redden(0.);
        scene.streak.gleam((0., 0.), true);
    }
    glPushMatrix();
    glMultMatrixf(targets.figure.launcher.as_ptr());
    // Its three directions are the columns of the matrix, so this is down for it.
    let m = &targets.figure.launcher;
    let down = V(-m[1], -m[5], -m[9]);
    scene.vector.draw(g, down, &mut targets.effects, scene.legacy, f.calm);
    scene.tether.seated(g, &mut targets.effects, scene.legacy);
    glPopMatrix();
    targets.own.wear(scene.metal.program(), None);
    glUseProgram(scene.metal.program());
    targets.veil.lay();
}
/// What glows and never stays the same: flames, shots, sparks and the place where a
/// Glitch would end.
unsafe fn fast(targets: &mut Targets, scene: &Scene, g: &Game, f: &Frame, reach: Option<&Reach>) {
    let camera = &f.camera;
    meter::mark("spray");
    scene.splatter.spray(g, camera, &mut targets.effects, f.plain);
    targets.piles.flying(&scene.splinters, g, camera);
    meter::mark("traffic");
    scene.outside.life(g, camera, f.plain);
    meter::mark("glowing");
    scene.hall.glowing(g, camera, &mut targets.effects);
    if f.seen {
        if g.grasped().is_some_and(|b| b.lit > 0.) {
            scene.hall.wick(g, camera, pickups::rag(&targets.figure.hand), &mut targets.effects);
        }
        glPushMatrix();
        glMultMatrixf(targets.figure.launcher.as_ptr());
        scene.metal.set(g, &lamps::at(g, g.b.p + Y * 1.1));
        scene.vector.heat(g, &mut targets.effects, scene.legacy, f.calm);
        blaze_of_a_shot(scene, g, f);
        glPopMatrix();
    }
    scene.tether.marks(g, camera, &mut targets.effects);
    if let Some(part) = f.arc {
        scene.tether.draw_claw(scene, g, &targets.tether, camera, !f.plain, f.calm, &mut targets.effects);
        scene.tether.draw(&targets.tether, camera, (camera.wide, camera.tall), f.size, part, !f.plain, &mut targets.effects);
        scene.arc.draw(&targets.strokes, camera, (camera.wide, camera.tall), f.size, part, !f.plain, &mut targets.effects);
        glBlendFunc(1, 771);
    }
    // Over everything else, or steam and dust would swallow it.
    meter::mark("marker");
    let behind = if f.plain { 0 } else { targets.steady.picture() };
    scene.marker.burst(&mut targets.effects, scene, g, f, behind);
    if let Some(i) = g.doomed() {
        scene.marker.prey(&mut targets.effects, scene, g, f, g.guards[i].b.p, behind);
    }
    if let Some(r) = reach {
        scene.marker.draw(&mut targets.effects, scene, g, r, f, behind);
    }
}
/// The smear behind the edge of a cut, in front of the player's own eyes or seen from outside.
unsafe fn smear(targets: &mut Targets, scene: &Scene, g: &Game, f: &Frame, outside: bool) {
    // The smear behind the edge reflects as much light as falls on the player. The
    // blade of a hologram leaves hardly any.
    let light = V(0.62, 0.80, 1.) * ((0.16 + 0.60 * g.light) * (1. - 0.85 * g.veil.gone()) * if f.calm { 0.5 } else { 1. });
    // Steel that comes out of somebody drags red threads.
    let red = if splatter::shown() { g.poise.cuts.red(g.poise.swing) * 0.6 } else { 0. };
    let light = V(light.0, light.1 * (1. - red), light.2 * (1. - red));
    scene.streak.draw(&mut targets.effects, scene.legacy, if outside { &targets.figure.wake } else { &targets.figure.streak }, light, f.plain, f.calm);
}
/// What burns and flashes at the player's own hands: a bottle, the hot parts of the
/// launcher, the beginning of the electric arc and the flash of a shot. The last one is
/// over after three or four pictures. It is smaller when there is no glow around it, and
/// for eyes that cannot take flashes.
unsafe fn muzzle(targets: &mut Targets, scene: &Scene, g: &Game, f: &Frame) {
    let camera = &f.camera;
    if g.grasped().is_some_and(|b| b.lit > 0.) {
        scene.hall.wick(g, camera, pickups::rag(&targets.figure.blade), &mut targets.effects);
    }
    if g.wields() {
        smear(targets, scene, g, f, false);
    }
    if f.arc.is_some() {
        let lens = (f.lens * f.size.0 as f32 / f.size.1 as f32, f.lens);
        scene.tether.draw(&targets.tether, camera, lens, f.size, arclight::Part::Near, !f.plain, &mut targets.effects);
        scene.arc.draw(&targets.strokes, camera, lens, f.size, arclight::Part::Near, !f.plain, &mut targets.effects);
        glBlendFunc(770, 771);
        glDisable(3042);
    }
    scene.metal.set(g, &lamps::at(g, camera.eye));
    glMultMatrixf(targets.figure.launcher.as_ptr());
    scene.vector.heat(g, &mut targets.effects, scene.legacy, f.calm);
    blaze_of_a_shot(scene, g, f);
}
/// The flash at the mouth of the launcher, whoever looks at it. It is added to the picture, at
/// the place of the launcher that is set.
unsafe fn blaze_of_a_shot(scene: &Scene, g: &Game, f: &Frame) {
    let burn = 1. - g.poise.fired / 0.055;
    if burn > 0. {
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        scene.vector.flash((0.7 + 1.5 * burn) * if f.calm || f.plain { 0.5 } else { 1. });
        glDepthMask(1);
        glBlendFunc(770, 771);
        glDisable(3042);
    }
}
/// Rain that comes in where glass is gone: short lines. All other rain is in downpour.rs.
unsafe fn leaks(g: &Game, e: V, view: &View) {
    let drops = splinters::leaks(g, e);
    if drops.is_empty() {
        return;
    }
    glEnable(2929);
    glEnable(3042);
    glUseProgram(0);
    glBlendFunc(770, 771);
    glDepthMask(0);
    glBegin(1);
    // Lightning catches every drop.
    let flash = storm::Strike::latest(g.clock).map_or(0., |s| s.flash(g.clock, !view.settings.flashes));
    color(0xb5dcff, 0.18 + 0.4 * flash);
    for p in drops {
        vertex(p);
        vertex(p + V(0.02, 0.2, 0.));
    }
    glEnd();
    glDepthMask(1);
}
/// Every viewpoint indoors for a while: where is a picture expensive, and is it the place or
/// only the jump to it?
unsafe fn places(win: Ptr, id: u32, model: u32, post: u32, scene: &Scene, targets: &mut Targets, view: &View, rooms: &[(V, V)]) {
    let mut g = Game::new();
    g.menu = false;
    let (mut w, mut h) = (0, 0);
    SDL_GL_GetDrawableSize(win, &mut w, &mut h);
    // The picture right after the jump, the fastest of those after it, and its processor part.
    let mut all = Vec::new();
    for (n, (eye, look_at)) in rooms.iter().enumerate() {
        tour::stand(&mut g, *eye, *look_at);
        let (mut first, mut best, mut own) = (0., f32::MAX, f32::MAX);
        for i in 0..24 {
            // Reflections fade in, and guards out of sight are looked for in turns.
            g.clock += 1. / 60.;
            let start = Instant::now();
            draw(targets, &g, view, w, h, id, post, model, scene);
            let work = start.elapsed().as_secs_f32() * 1000.;
            glFinish();
            let took = start.elapsed().as_secs_f32() * 1000.;
            if i == 0 {
                first = took;
            } else {
                (best, own) = (best.min(took), own.min(work));
            }
        }
        // The very first one loads what everybody needs.
        if n > 0 {
            all.push((best, first, own, *eye, *look_at));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let half = &all[all.len() / 2];
    println!("PLACES {w}x{h}  {} places  median {:.2} ms, of that {:.2} until everything is ordered", all.len(), half.0, half.2);
    for (best, first, own, e, l) in &all[..all.len().min(16)] {
        println!("{best:6.2} ms (ordered after {own:5.2}, first {first:6.2})  at={:.1},{:.1},{:.1},{:.1},{:.1},{:.1}", e.0, e.1, e.2, l.0, l.1, l.2);
    }
    all.sort_by(|a, b| (b.1 - b.0).total_cmp(&(a.1 - a.0)));
    for (best, first, _, e, l) in &all[..all.len().min(6)] {
        println!("after a jump {first:6.2} instead of {best:.2} ms  at={:.1},{:.1},{:.1},{:.1},{:.1},{:.1}", e.0, e.1, e.2, l.0, l.1, l.2);
    }
}
unsafe fn benchmark(win: Ptr, id: u32, model: u32, post: u32, scene: &Scene, quick: bool) {
    let gpu = CStr::from_ptr(glGetString(7937)).to_string_lossy();
    println!("NULL 0.2  |  {gpu}");
    let mut bits = 0;
    glGetIntegerv(0x0D56, &mut bits);
    println!("Depth {bits} bits");
    if let Ok(expected) = std::env::var("NULL_RENDERER") {
        assert!(
            gpu.to_lowercase().contains(&expected.to_lowercase()),
            "expected {expected}, got {gpu}"
        );
    }
    let mut g = Game::new();
    g.menu = false;
    let view = View::default();
    let mut targets = Targets::default();
    if std::env::args().any(|a| a == "--crowd") {
        targets.staged = true;
        targets.actors = stage::crowd();
    }
    let present = !std::env::args().any(|a| a == "--no-swap");
    if !present {
        println!("Diagnostic only / presentation disabled");
    }
    let n = if quick { 12 } else { 240 };
    let mut variants = vec![("FULL", post)];
    if post != 0 && std::env::args().any(|arg| arg == "--profile-passes") {
        let no_ao = shader(&include_str!("lens.frag").replacen(
            "#version 120",
            "#version 120\n#define NO_AO",
            1,
        ));
        variants.extend([("NO_AO", no_ao), ("NO_SHADOWS", post)]);
    }
    variants.push(("LOW", 0));
    // Interiors with everyone in them, a new viewpoint every few frames.
    let rooms = tour::rooms();
    if post != 0 {
        variants.push(("ROOMS", post));
    }
    // --only=FULL,ROOMS leaves out the others.
    if let Some(only) = std::env::args().find_map(|a| a.strip_prefix("--only=").map(str::to_string)) {
        // Spinning on the spot, a full circle in 48 pictures: finds hiccups that come from
        // things turning up all at once. Only when asked for by name.
        variants.push(("TURN", post));
        variants.retain(|v| only.split(',').any(|o| o == v.0));
    }
    // --only=PLACES stays at every one of them for a while and names the most expensive.
    if std::env::args().any(|a| a == "--only=PLACES") {
        return places(win, id, model, post, scene, &mut targets, &view, &rooms);
    }
    for (label, mode) in variants {
        if label == "ROOMS" {
            g = Game::new();
            g.menu = false;
        }
        targets.skip_shadows = label == "NO_SHADOWS";
        let measured = std::env::args().any(|arg| arg == "--profile-passes");
        meter::switch(measured);
        let mut samples = Vec::new();
        let mut render_ms = 0.;
        let (mut w, mut h) = (0, 0);
        for i in 0..n + 6 {
            let mut event = [0u64; 8];
            while SDL_PollEvent(event.as_mut_ptr()) != 0 {
                if event[0] as u32 == 256 {
                    return;
                }
            }
            let before = (w, h);
            SDL_GL_GetDrawableSize(win, &mut w, &mut h);
            assert!(i == 0 || (w, h) == before, "benchmark drawable resized");
            let frame = (i as i32 - 6).max(0) as f32 / n as f32;
            g.clock = if i == 1 { 0.4 } else { frame * 10. };
            g.third = frame >= 0.5 && frame < 0.75;
            g.b.p = if frame < 0.75 { START } else { V(-9., 12., 1.) };
            g.pitch = if frame < 0.75 {
                0.06 + 0.27 * (g.clock * 1.5).cos()
            } else {
                -0.37
            };
            g.yaw = if frame < 0.75 {
                0.51 * g.clock.sin()
            } else {
                0.87 + 0.27 * g.clock.sin()
            };
            if label == "ROOMS" {
                g.third = false;
                let (eye, look_at) = rooms[(i.max(6) - 6) * rooms.len() / n % rooms.len()];
                tour::stand(&mut g, eye, look_at);
            }
            if label == "TURN" {
                let places = [START, V(-9., 12., 1.), V(0., 20.2, -40.), V(20., 26., -50.), V(0., 1., -20.)];
                (g.third, g.pitch) = (false, -0.1);
                g.b.p = places[(i.max(6) - 6) * places.len() / n % places.len()];
                g.yaw = i as f32 * std::f32::consts::TAU / 48.;
            }
            let start = Instant::now();
            if i == 6 {
                meter::switch(measured);
            }
            draw(&mut targets, &g, &view, w, h, id, mode, model, scene);
            glFinish();
            assert_eq!(glGetError(), 0, "GL benchmark error");
            meter::collect();
            // Validate the hidden drawable during warmup, outside all timed samples.
            if i == 1 {
                let mut rgba = vec![0u8; (w * h * 4) as usize];
                glReadPixels(0, 0, w, h, 6408, 5121, rgba.as_mut_ptr() as Ptr);
                assert_eq!(glGetError(), 0, "benchmark readback failed");
                let bright = rgba
                    .chunks_exact(4)
                    .filter(|p| p[0] > 180 || p[1] > 180 || p[2] > 180)
                    .count();
                // Keep the picture before judging it, so a failure can be looked at.
                let limit = rgba.len() / 8;
                if label == "FULL" {
                    if let Some(path) = std::env::var_os("NULL_BENCH_FRAME") {
                        std::fs::write(path, rgba).unwrap();
                    }
                }
                assert!(
                    bright > 1000 && bright < limit,
                    "unexpected blank benchmark frame: {label}, {bright} bright pixels"
                );
            }
            let drawn = start.elapsed().as_secs_f32() * 1000.;
            if present {
                SDL_GL_SwapWindow(win);
            }
            if i >= 6 {
                render_ms += drawn;
                samples.push(start.elapsed().as_secs_f32() * 1000.)
            }
        }
        // The three places of the walk, each for itself: the street seen with one's own eyes,
        // from behind the body, and from a ledge above.
        let of = |part: &[f32]| part.iter().sum::<f32>() / part.len().max(1) as f32;
        let (eyes, body, ledge) = (of(&samples[..n / 2]), of(&samples[n / 2..n * 3 / 4]), of(&samples[n * 3 / 4..]));
        samples.sort_by(f32::total_cmp);
        meter::report(label);
        if label != "ROOMS" && label != "TURN" {
            println!("{label}  eyes {eyes:.2} ms, from behind {body:.2} ms, from above {ledge:.2} ms");
        }
        println!(
            "{}  {w}x{h}  {n} frames  {:.1} FPS  median {:.2} ms  p95 {:.2} ms",
            label,
            1000. * n as f32 / samples.iter().sum::<f32>(),
            samples[n / 2],
            samples[n * 95 / 100]
        );
        if label == "TURN" {
            println!("{label} slowest pictures {:.2?} ms", &samples[n - 5..]);
        }
        println!(
            "{} mean draw {:.3} ms swap {:.3} ms",
            label,
            render_ms / n as f32,
            (samples.iter().sum::<f32>() - render_ms) / n as f32
        );
        if post == 0 {
            break;
        }
    }
}
unsafe fn open_audio() -> u32 {
    let nil = std::ptr::null_mut();

    SDL_OpenAudioDevice(
        nil,
        0,
        &Audio {
            freq: 44100,
            format: 0x8120,
            channels: 2,
            silence: 0,
            samples: 512,
            padding: 0,
            size: 0,
            callback: 0,
            data: 0,
        },
        nil,
        0,
    )
}

// Exercise the actual mixer and SDL output without a display or a mission.
unsafe fn sound_check() {
    use audio::{Ambience, Bark, Floor, Frame, Speaker};
    assert_eq!(SDL_Init(16), 0);
    let device = open_audio();
    assert_ne!(
        device,
        0,
        "{}",
        CStr::from_ptr(SDL_GetError()).to_string_lossy()
    );
    SDL_PauseAudioDevice(device, 0);
    let speaker = Speaker::new(device);
    let guard = V(4., 0., -5.);
    for (i, cue) in [
        Cue::Glitch,
        Cue::Rift,
        Cue::Vector,
        Cue::Razor,
        Cue::Razor,
        Cue::Guard(X * 3.),
        Cue::Guard(X * (-3.)),
        Cue::Lure(Z * 3.),
        Cue::Step(Floor::Stone, 0.6),
        Cue::Step(Floor::Metal, 0.6),
        Cue::Bark(guard, Bark::Curious),
        Cue::Glass(V(-3., 1., -4.), glazing::Make::Plain, 0.),
        Cue::Bark(guard, Bark::Spotted),
        Cue::Blast(V(-8., 0., -8.)),
        Cue::Objective,
    ]
    .into_iter()
    .enumerate()
    {
        let mut cues = vec![(cue, 0.)];
        if i == 4 {
            cues.push((Cue::Struck(false), 0.));
        }
        speaker.send(Frame {
            cues,
            voices: 1.,
            effects: 0.8,
            music: 0.8,
            scene: Ambience {
                tension: (i as f32 - 7.).max(0.) / 7.,
                ..Default::default()
            },
        });
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
}
pub fn run() {
    unsafe {
        if std::env::args().any(|arg| arg == "--sound-check") {
            return sound_check();
        }
        // A script plays the game (rehearsal.rs), without a window if it wants no pictures.
        if rehearsal::blueprint() || rehearsal::plain() {
            return;
        }
        let bench = std::env::args().any(|s| s == "--benchmark");
        let details = std::env::args().any(|s| s == "--details");
        let preview = std::env::args().any(|s| s == "--capture");
        let err = || CStr::from_ptr(SDL_GetError()).to_string_lossy();
        assert_eq!(SDL_Init(32), 0, "{}", err());
        // Thin facade trim and fan housings fight at range with a 16-bit depth buffer.
        const SDL_GL_DEPTH_SIZE: i32 = 6;
        assert_eq!(SDL_GL_SetAttribute(SDL_GL_DEPTH_SIZE, 24), 0, "{}", err());
        // Hidden, fixed drawable keeps tiling window managers out of benchmark sizing.
        // Any other size with --size=3840x2160.
        let size = std::env::args().find_map(|a| {
            let (w, h) = a.strip_prefix("--size=")?.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        });
        let (width, height, flags) = if let Some((w, h)) = size {
            (w, h, 2 | 8)
        } else if bench {
            (2560, 1600, 2 | 8)
        } else if std::env::args().any(|s| s == "--large") {
            // Pictures for checks (tour.rs) in the size of a real screen.
            (2560, 1440, 2 | 8)
        } else {
            (1280, 720, 34)
        };
        let win = SDL_CreateWindow(
            b"NULL\0".as_ptr(),
            0x2fff0000,
            0x2fff0000,
            width,
            height,
            flags,
        );
        assert!(!win.is_null(), "{}", err());
        assert!(!SDL_GL_CreateContext(win).is_null(), "{}", err());
        // Windows hands out most drawing functions only now (windows.rs).
        #[cfg(windows)]
        crate::windows::fetch();
        // The picture meanwhile must not wait for the screen.
        SDL_GL_SetSwapInterval(0);
        let offscreen = ["--benchmark", "--tour", "--cast", "--play", "--capture"].iter().any(|s| std::env::args().any(|a| a == *s));
        loading::begin((!offscreen).then_some(win));
        let device = if !bench && !preview && SDL_InitSubSystem(16) == 0 {
            open_audio()
        } else {
            0
        };
        // The speaker mixes on its own thread, so a slow frame can't be heard.
        let speaker = (device != 0).then(|| {
            SDL_PauseAudioDevice(device, 0);
            audio::Speaker::new(device)
        });
        let imported = !std::env::args().any(|s| s == "--procedural") && {
            let there = assets::complete();
            if !there {
                println!("The packed models and textures are missing (assets/packed).");
                println!("NULL starts in its plain look. ./get-assets.sh fetches the full one.");
            }
            there
        };
        let low = std::env::args().any(|s| s == "--low");
        loading::order(imported, !low);
        if imported {
            assets::early(assets::furnishing().chain(actor::files()));
        }
        let mut g = loading::part("game", Game::new);
        let legacy = std::env::args().any(|s| s == "--legacy-geometry");
        // First whatever only keeps the processor busy, while the driver works on the shaders.
        let mut hall = loading::part("walls", || hall::Hall::load(legacy, imported));
        let mut signs = std::mem::take(&mut hall.signs);
        let outside = loading::part("city", || city::City::load(legacy, &hall.looks, &mut signs));
        nightmare::signs(&signs);
        let id = shader(include_str!("wet.frag"));
        // Uniforms can only be set while their program is current.
        glUseProgram(id);
        surface::sampler(id, "lightmap", hall::LIGHTMAP as i32);
        glUseProgram(0);
        let model = shader(include_str!("metal.frag"));
        let cast = imported.then(|| loading::part("people", || actor::Cast::load()));
        let heaven = shader(include_str!("heaven.frag"));
        outside.tell(heaven);
        surface::sampler(heaven, "wear", 1);
        let rain = downpour::Downpour::load(legacy);
        outside.tell(rain.program());
        glUseProgram(0);
        let scene = Scene {
            legacy,
            outside,
            heaven,
            neon: loading::part("signs", || neon::Neon::load(legacy, &signs)),
            panes: loading::part("glass", || panes::Panes::load(legacy, &signs, &hall)),
            hall,
            litter: loading::part("furniture", || litter::Litter::load(legacy, imported)),
            garage: loading::part("cars", || garage::Garage::load(legacy, imported && assets::has("extra-street.ncl"))),
            splatter: loading::part("blood", || splatter::Splatter::load(legacy)),
            splinters: loading::part("splinters", || splinters::Splinters::load()),
            road: lamps::Slots::find(id),
            paving: loading::part("streets", || paving::Road::load(imported)),
            metal: lamps::Slots::find(model),
            people: cast.as_ref().map(|c| lamps::Slots::find(c.program())),
            rain,
            props: imported.then(|| loading::part("props", || props::load(legacy))),
            shadow: compile(
                &include_str!("world.vert").replacen(
                    "#version 120",
                    concat!(
                        "#version 120\n#define SUN_PASS\n",
                        include_str!("shadow.glsl")
                    ),
                    1,
                ),
                "#version 120\nvoid main(){}",
            ),
            reflection: shader(include_str!("reflection.frag")),
            cargo: Mesh::build(legacy, freight::outline),
            pickups: loading::part("loot", || pickups::Pickups::load(legacy)),
            trinkets: loading::part("trinkets", || pickups::Trinkets::load(legacy)),
            blade: Mesh::build(legacy, blade),
            bracer: Mesh::build(legacy, bracer),
            launchers: ROUND_COLORS
                .map(|c| Mesh::build(legacy, |b| launcher(b, c))),
            razor: std::array::from_fn(|i| Mesh::build(legacy, |b| arsenal::razor_part(b, i))),
            vector: launcher::Launcher::load(legacy, ROUND_COLORS),
            torsos: [RED, GOLD, ICE].map(|c| Mesh::build(legacy, |b| torso(b, c))),
            arms: std::array::from_fn(|i| {
                Mesh::build(legacy, |b| arms(b, (i as f32 - 6.) * 0.028))
            }),
            patrol: imported.then(|| loading::part("own body", || skin::Patrol::load(legacy))),
            cast,
            marker: loading::part("marker", || marker::Marker::load()),
            arc: arclight::ArcLight::new(),
            tether: tether::Tether::new(legacy),
            oculus: oculus::Glass::load(),
            contact: contact::Contact::load(),
            streak: streak::Streak::load(model),
            thighs: [-1., 1.].map(|side| Mesh::build(legacy, |b| thigh(b, side))),
            shin: Mesh::build(legacy, shin),
            boot: Mesh::build(legacy, boot),
        };
        surface::texture(id, model, imported);
        let post = if low {
            loading::part("effects", || lowrift::load());
            0
        } else {
            loading::part("effects", || nightmare::load())
        };
        assets::enough();
        loading::end();
        SDL_GL_SetSwapInterval(if bench { 0 } else { 1 });
        glBindTexture(3553, 1);
        glTexParameteri(3553, 10241, 9729);
        glTexParameteri(3553, 10242, 33071);
        glTexParameteri(3553, 10243, 33071);
        if bench {
            benchmark(
                win,
                id,
                model,
                post,
                &scene,
                std::env::args().any(|s| s == "--quick"),
            );
            return;
        }
        if std::env::args().any(|s| s == "--tour") {
            return tour::capture(win, id, model, post, &scene);
        }
        if std::env::args().any(|s| s == "--cast") {
            return stage::capture(win, id, model, post, &scene);
        }
        if std::env::args().any(|s| s == "--play") {
            return rehearsal::capture(win, id, model, post, &scene);
        }
        let mut targets = Targets::default();
        let mut title: Option<title::Title> = None;
        let mut between = Between::default();
        let mut remainder = 0.;
        let mut last = Instant::now();
        let mut view = View { settings: Settings::load(), ..View::default() };
        let mut locked = false;
        let mut full = false;
        let mut frame = 0;
        let mut doorbell = doorbell::Doorbell::wanted();
        loop {
            let mut ev = [0u64; 8];
            while SDL_PollEvent(ev.as_mut_ptr()) != 0 {
                let bytes = std::slice::from_raw_parts(ev.as_ptr() as *const u8, 64);
                let int = |i: usize| i32::from_ne_bytes(bytes[i..i + 4].try_into().unwrap());
                // Numbers are SDL2 event types and scancodes.
                match int(0) {
                    256 => return,
                    // Losing focus pauses the game.
                    512 if bytes[12] == 13 => {
                        g.menu = true;
                        g.aim = false;
                        g.shop = false
                    }
                    // Key down, ignoring automatic repeats.
                    768 if bytes[13] == 0 => {
                        let k = int(16);
                        match k {
                            // Waiting for the new key of an action. Takes anything.
                            _ if g.menu && view.ui.waiting() => {
                                view.ui.answer(k, &mut view.settings);
                                view.settings.save();
                            }
                            // F6 narrower, F7 wider.
                            63 | 64 => {
                                view.settings.widen(if k == 64 { 1 } else { -1 });
                                g.say(&format!("FIELD OF VIEW   /   {}", view.settings.line(0).1));
                                view.settings.save();
                            }
                            // F9 quieter, F10 louder, F11 fullscreen.
                            66 | 67 => {
                                let by = if k == 67 { 1 } else { -1 };
                                view.settings.effects = (view.settings.effects + by).clamp(0, 10);
                                g.say(&format!("VOLUME   /   {}", view.settings.effects * 10));
                                g.sounds.push(Cue::Switch);
                                view.settings.save();
                            }
                            68 => {
                                full = !full;
                                SDL_SetWindowFullscreen(win, if full { 4097 } else { 0 });
                            }
                            62 if view.ui.started => g.quicksave(),
                            65 => {
                                g.quickload();
                                view.ui.entered(&g);
                            }
                            // F1 to F4: test functions, see cheats.rs.
                            58..=61 if view.ui.started => {
                                g.cheat_key(k - 58);
                                view.ui.told = true;
                            }
                            _ if g.menu => match view.ui.key(k, &mut g, &mut view.settings) {
                                hud::Request::Quit => return,
                                hud::Request::Apply => view.settings.save(),
                                hud::Request::Nothing => {}
                            },
                            _ => {
                                let code = view.settings.keys.heard(k, &g);
                                press(&mut g, code, locked)
                            }
                        }
                    }
                    // A thumb button for a power: tapped or held? The answer comes when
                    // it is let go, or after the event loop when it was held.
                    1025 if g.menu && !preview && view.ui.waiting() => {
                        let button = bytes[16] as i32;
                        if button > 3 && view.ui.can_wait() {
                            view.thumb.ask(button);
                        } else {
                            view.ui.answer(keys::MOUSE + button, &mut view.settings);
                            view.settings.save();
                        }
                    }
                    1026 if g.menu && view.ui.waiting() => {
                        if let Some(input) = view.thumb.release_ask(bytes[16] as i32) {
                            view.ui.answer(input, &mut view.settings);
                            view.settings.save();
                        }
                    }
                    // The mouse in a menu. The left button works like Enter, and the
                    // right one goes back or turns an option down.
                    1024 | 1025 if g.menu && !preview => {
                        let (mut w, mut h) = (1, 1);
                        SDL_GetWindowSize(win, &mut w, &mut h);
                        let scale = 720. / h.max(1) as f32;
                        let on = view.ui.point(int(20) as f32 * scale, int(24) as f32 * scale);
                        let k = match (int(0), bytes[16]) {
                            (1025, 1) if on => 40,
                            (1025, 3) => if on && view.ui.page == hud::Page::Options { 80 } else { 41 },
                            _ => 0,
                        };
                        // Nothing to go back to before the mission has begun.
                        let first = k == 41 && view.ui.page == hud::Page::Main;
                        if k != 0 && !first {
                            match view.ui.key(k, &mut g, &mut view.settings) {
                                hud::Request::Quit => return,
                                hud::Request::Apply => view.settings.save(),
                                hud::Request::Nothing => {}
                            }
                        }
                    }
                    // The mouse in the upgrade screen: point, and click to install.
                    1024 | 1025 if g.shop && !preview => {
                        let (mut w, mut h) = (1, 1);
                        SDL_GetWindowSize(win, &mut w, &mut h);
                        let scale = 720. / h.max(1) as f32;
                        let at = (int(20) as f32 * scale, int(24) as f32 * scale);
                        let on = hud::point_shop(at, w as f32 * scale);
                        if let Some(i) = on {
                            g.cursor = i;
                        }
                        match (int(0), bytes[16]) {
                            (1025, 1) if on.is_some() => g.key(40),
                            (1025, 3) => g.shop = false,
                            _ => {}
                        }
                    }
                    // Mouse movement.
                    1024 if locked => {
                        let set = &view.settings;
                        // Through the lens the same hand moves the picture just as far.
                        let pace = 0.0023 * set.mouse / g.oculus.power();
                        let up = if set.invert { -1. } else { 1. };
                        g.yaw += int(28) as f32 * pace;
                        g.pitch = (g.pitch - int(32) as f32 * pace * up).clamp(-1.52, 1.52)
                    }
                    // Mouse buttons: 1 left, 2 middle, 3 right, and more by the thumb.
                    1025 if locked => {
                        view.button(&mut g, bytes[16] as i32, true, true)
                    }
                    // USE can be on the mouse as well, and closes a document from there.
                    1025 if g.reading.is_some() && !g.menu && !preview => {
                        press(&mut g, view.settings.keys.meaning(keys::MOUSE + bytes[16] as i32), false)
                    }
                    1026 => {
                        view.button(&mut g, bytes[16] as i32, false, locked)
                    }
                    // Wheel: next or previous round, or the lens in the mask while SPRINT is down.
                    1027 if locked => g.wheel(int(20).signum()),
                    769 => {
                        g.lift_finger(int(16));
                        release(&mut g, view.settings.keys.meaning(int(16)), locked)
                    }
                    _ => {}
                }
            }
            // A thumb button that is held down long enough.
            let passed = last.elapsed().as_secs_f32().min(0.1);
            if g.menu && view.ui.waiting() {
                if let Some(input) = view.thumb.pass_ask(passed) {
                    view.ui.answer(input, &mut view.settings);
                    view.settings.save();
                }
            } else {
                view.wait(&mut g, passed);
            }
            view.debrief.follow(&g);
            let active = !preview && !g.frozen();
            if active != locked {
                locked = active;
                // A Space that chose something in a menu does not jump as well.
                g.stale |= active;
                g.arc_out();
                SDL_SetRelativeMouseMode(locked as i32);
            }
            let mut n = 0;
            let ptr = SDL_GetKeyboardState(&mut n);
            let keyboard = std::slice::from_raw_parts(ptr, n as usize);
            let buttons = SDL_GetMouseState(std::ptr::null_mut(), std::ptr::null_mut());
            let keys = view.settings.keys.held(keyboard, buttons);
            g.hushed = !view.settings.wren;
            g.nodding = view.settings.nodding as f32 / 100.;
            g.boom.length = view.settings.distance;
            let now = Instant::now();
            if active {
                between.advance(&mut g, &mut remainder, (now - last).as_secs_f64(), &keys);
            } else {
                remainder = 0.;
                between.forget();
                if g.hp <= 0. && !g.menu {
                    g.collapse((now - last).as_secs_f32().min(0.05));
                }
            }
            let since = (now - last).as_secs_f64();
            last = now;
            if let Some(speaker) = &speaker {
                let ear = g.ear();
                let cues = std::mem::take(&mut g.sounds)
                    .into_iter()
                    // Nobody hears drops fall that are not shown.
                    .filter(|cue| view.settings.blood || !matches!(cue, audio::Cue::Spatter(..)))
                    .map(|cue| (cue, cue.at().map_or(0., |p| g.muffle(ear, p))))
                    .collect();
                speaker.send(audio::Frame {
                    cues,
                    effects: view.settings.effects as f32 / 10.,
                    // The usual setting of 8 leaves voices as they were mixed.
                    voices: view.settings.voices as f32 / 8.,
                    music: view.settings.music as f32 / 10.,
                    scene: g.ambience(!active),
                });
            } else {
                g.sounds.clear();
            }
            let (mut w, mut h) = (0, 0);
            SDL_GL_GetDrawableSize(win, &mut w, &mut h);
            if w < 2 || h < 2 {
                std::thread::sleep(std::time::Duration::from_millis(60));
                continue;
            }
            if doorbell.as_mut().is_some_and(|d| d.ring((w, h), &g, view.ui.started)) {
                return;
            }
            if preview {
                g.menu = frame == 0;
                g.third = frame == 2;
                g.clock = frame as f32 * 0.125;
                if (15..=16).contains(&frame) {
                    g = Game::new();
                    g.menu = false;
                    g.b.p = V(0., 0., 14.5);
                    g.yaw = std::f32::consts::FRAC_PI_2;
                    g.pitch = if frame == 15 { -0.15 } else { 0.25 };
                    g.aim = true;
                    let preview = g.reach().expect("wall preview");
                    assert_eq!(preview.ground, frame == 15);
                }
                if frame == 17 {
                    g = Game::new();
                    g.menu = false;
                    g.b.p = V(-4.55, 0., 7.28);
                    g.cloak = 1.;
                    g.yaw = -0.14;
                    g.pitch = -0.30;
                    for _ in 0..30 {
                        g.tick(1. / 120., &[0; 512]);
                    }
                }
                if (10..=14).contains(&frame) {
                    g = Game::new();
                    g.menu = false;
                    g.third = frame < 13;
                    g.pitch = -0.13;
                    if frame == 14 {
                        g.round = LURE;
                        g.pitch = -0.32;
                        g.attack(false);
                    }
                    let mut keys = [0; 512];
                    keys[26] = (frame != 14) as u8;
                    keys[6] = (frame == 11) as u8;
                    for i in 0..45 {
                        keys[44] = (frame == 12 && i == 20) as u8;
                        if frame == 13 && i == 38 {
                            g.attack(true);
                        }
                        g.tick(1. / 120., &keys);
                    }
                }
                if frame == 3 {
                    g.pitch = -0.21;
                    g.yaw = 0.22;
                }
                if frame == 4 {
                    g.b.p = V(-9., 12., 1.);
                    g.yaw = 0.88;
                    g.pitch = -0.32;
                }
                if frame == 6 {
                    g.b.p = START;
                    g.pitch = 0.295;
                    g.yaw = 0.;
                    g.aim = true;
                }
                if frame == 7 {
                    g.aim = false;
                    g.b.p = V(-4.65, 0., 6.35);
                    g.yaw = -0.16;
                    g.pitch = -0.26;
                }
                if frame == 9 {
                    g.b.p = V(-2.42, 0., 15.09);
                    g.yaw = -0.34;
                    g.pitch = -0.694;
                }
                if frame == 8 {
                    g.b.p = V(2.82, 0., 17.48);
                    g.yaw = -0.5;
                    g.pitch = -0.51;
                }
                if frame == 5 {
                    g.b.p = V(1., 20., -14.8);
                    g.yaw = -0.27;
                    g.pitch = -0.14;
                }
            }
            let post = if view.settings.quality { post } else { 0 };
            if g.menu && !view.ui.started && !preview {
                // The title screen has its own cast and camera.
                let title = title.get_or_insert_with(|| title::Title::new(0));
                title.advance(since);
                let (lens, fov) = title.lens();
                view.ui.dark = title.dark();
                targets.lens = Some(lens);
                // While somebody tries out the field of view, show what it does.
                let trying = if view.ui.page == hud::Page::Options { view.settings.spread() } else { 1. };
                let fov = 2. * ((fov.to_radians() * 0.5).tan() * trying).atan().to_degrees();
                let own = std::mem::replace(&mut view.settings.fov, fov);
                // The scene behind the title is a mission of its own. What LOAD QUICKSAVE has to
                // say, that there is no save for this version, belongs to the real one.
                let mut shown = title.frame();
                (shown.msg, shown.timer) = (g.msg.clone(), g.timer);
                draw(&mut targets, &shown, &view, w, h, id, post, model, &scene);
                view.settings.fov = own;
                SDL_GL_SwapWindow(win);
                continue;
            }
            if title.take().is_some() {
                targets = Targets::default();
            }
            view.pace.begin(win, &view.settings, post != 0);
            // The time since the last step shows as well, or fast displays stutter.
            between.show(&mut g, (remainder / game::STEP) as f32);
            draw(&mut targets, &g, &view, w, h, id, post, model, &scene);
            between.hide(&mut g);
            view.pace.end();
            if preview {
                assert_eq!(glGetError(), 0, "GL capture error");
                let mut pixels = vec![0u8; (w * h * 4) as usize];
                glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
                std::fs::write(format!("frame{frame}.rgba"), pixels).unwrap();
                frame += 1;
                if frame == if details { 18 } else { 7 } {
                    return;
                }
            }
            SDL_GL_SwapWindow(win);
        }
    }
}

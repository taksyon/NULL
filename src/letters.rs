//! Text on the flat overlay, in a real typeface at any size.
//!
//! `tools/pack_font.py` stores for every pixel how far away the edge of a letter
//! is. The shader below draws the edge from that, always sharp, with a faint dark
//! rim that keeps words readable on top of neon signs. Signs in the world keep
//! the pixel letters in render.rs, which look like what they are: cheap displays.
use super::*;
use std::sync::OnceLock;

extern "C" {
    fn glPixelStorei(name: u32, value: i32);
    fn glTexImage2D(k: u32, level: i32, stored: i32, w: i32, h: i32, border: i32, format: u32, kind: u32, data: *const u8);
}

struct Letter {
    /// Left, top, right and bottom in the picture.
    area: [f32; 4],
    /// Offset from the pen to the right and upwards, then the step to the next.
    pen: [f32; 3],
}
struct Font {
    program: u32,
    /// All letters of the medium face from space to `~`, then of the bold one.
    letters: Vec<Letter>,
    /// Width of one pixel of the picture, and its height.
    size: (f32, f32),
}
static FONT: OnceLock<Option<Font>> = OnceLock::new();

const LETTERS: usize = 95;
/// GL name of the picture.
const PICTURE: u32 = slots::LETTERS.name;
/// Letter size per unit of the old 5x7 letters. Capitals are 7 units high.
const EM: f32 = 11.;
/// Pixels per em in the picture (SIZE in pack_font.py).
const SOURCE: f32 = 60.;
/// Capitals only look better with a little air in between.
const AIR: f32 = 0.028;

const VERTEX: &str = "#version 120
varying vec2 uv; varying vec4 ink;
void main(){uv=gl_MultiTexCoord0.xy;ink=gl_Color;gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;}";
const FRAGMENT: &str = "#version 120
uniform sampler2D font;
varying vec2 uv; varying vec4 ink;
void main(){
    // Boxes and bars share the shader, marked by a coordinate outside the picture.
    if(uv.x<-.5){gl_FragColor=ink;return;}
    float d=texture2D(font,uv).r;
    float soft=max(fwidth(d)*.75,.004);
    float body=smoothstep(.5-soft,.5+soft,d);
    // The rim: wide on small text, narrow on headings, none around dark letters.
    float rim=smoothstep(mix(.36,.12,clamp(soft*7.,0.,1.)),.5,d)*.6;
    float all=max(body,rim*step(.3,max(ink.r,max(ink.g,ink.b))));
    gl_FragColor=vec4(ink.rgb*body/max(all,.001),all*ink.a);
}";

/// Read the file and send the picture to the graphics card.
unsafe fn load() -> Option<Font> {
    let data = crate::assets::find("font.nfn").filter(|d| d.starts_with(b"NFN1"))?;
    let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
    let real = |at: usize| f32::from_bits(word(at) as u32);
    let (w, h, faces) = (word(4), word(8), word(12));
    let table = 16;
    let picture = table + faces * LETTERS * 28;
    assert!(faces == 2 && data.len() == picture + w * h, "font.nfn is damaged");
    let letters = (0..faces * LETTERS)
        .map(|i| {
            let n = |k: usize| real(table + i * 28 + k * 4);
            Letter { area: [n(0), n(1), n(2), n(3)], pen: [n(4), n(5), n(6)] }
        })
        .collect();
    glBindTexture(3553, PICTURE);
    glPixelStorei(0x0CF5, 1);
    // One channel, linear filtering, no repetition.
    for (name, value) in [(10241, 9729), (10240, 9729), (10242, 0x812F), (10243, 0x812F)] {
        glTexParameteri(3553, name, value);
    }
    glTexImage2D(3553, 0, 0x1909, w as i32, h as i32, 0, 0x1909, 5121, data[picture..].as_ptr());
    glPixelStorei(0x0CF5, 4);
    glBindTexture(3553, 0);
    Some(Font { program: compile(VERTEX, FRAGMENT), letters, size: (w as f32, h as f32) })
}

/// Get ready to draw the overlay. Everything drawn until [`finish`] may mix text
/// with plain shapes.
pub(super) unsafe fn begin() {
    if let Some(font) = FONT.get_or_init(|| load()) {
        glUseProgram(font.program);
        glBindTexture(3553, PICTURE);
    }
    glTexCoord3f(-1., -1., 0.);
}
pub(super) unsafe fn finish() {
    glUseProgram(0);
    glBindTexture(3553, 0);
}

/// Letters of a line with the distance each one starts from its beginning, in em.
fn layout<'a>(font: &'a Font, s: &'a str, z: f32) -> impl Iterator<Item = (f32, &'a Letter)> {
    // Headings are bold.
    let face = if z > 2.25 { LETTERS } else { 0 };
    let mut x = 0.;
    s.bytes().map(move |c| {
        let c = (c as usize).wrapping_sub(32);
        let letter = &font.letters[face + if c < LETTERS { c } else { 0 }];
        let at = x;
        x += letter.pen[2] + AIR;
        (at, letter)
    })
}
/// Width of a line of text on the virtual screen.
pub(super) fn measure(s: &str, z: f32) -> f32 {
    match FONT.get() {
        Some(Some(font)) => layout(font, s, z).last().map_or(0., |(x, l)| (x + l.pen[2]) * z * EM),
        // The pixel letters stand in where the file is missing.
        _ => s.len() as f32 * 6. * z,
    }
}
/// Write a line. `y` is the upper edge of its capital letters, which are about
/// 7 * `z` high.
pub(super) unsafe fn text(x: f32, y: f32, s: &str, z: f32, c: u32) {
    faded(x, y, s, z, c, 1.);
}
/// The same, as strong as `a` says: for a line that comes and goes softly.
pub(super) unsafe fn faded(x: f32, y: f32, s: &str, z: f32, c: u32, a: f32) {
    color(c, a);
    let Some(Some(font)) = FONT.get() else {
        glyphs(V(x, y, 0.), s, z, z, |p, u, v| quad(p, u, v));
        return;
    };
    let em = z * EM;
    // The capitals of this face are 0.7 em high. Centre them on the old ones.
    let base = y + 3.5 * z + 0.35 * em;
    for (at, l) in layout(font, s, z) {
        let [u0, v0, u1, v1] = l.area;
        if u1 <= u0 {
            continue;
        }
        let (left, top) = (x + (at + l.pen[0]) * em, base - l.pen[1] * em);
        let scale = em / SOURCE;
        let (right, bottom) = (left + (u1 - u0) * font.size.0 * scale, top + (v1 - v0) * font.size.1 * scale);
        for (px, py, u, v) in [(left, top, u0, v0), (right, top, u1, v0), (right, bottom, u1, v1), (left, bottom, u0, v1)] {
            glTexCoord3f(u, v, 0.);
            vertex(V(px, py, 0.));
        }
    }
    glTexCoord3f(-1., -1., 0.);
}

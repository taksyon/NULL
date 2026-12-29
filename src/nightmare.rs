//! Glitch, as the whole screen sees it: the picture falls apart into data and is put
//! together again at the other end. rift.rs keeps the time and picks who shows up,
//! nightmare.glsl draws it, this file hands over what the drawing needs: a copy of
//! the last picture before the jump, a small sheet of coarse letters, and numbers.
//!
//! Low quality has no lens.frag. There, `slices` cuts up the finished picture
//! instead: a simpler version of the same four beats.
use super::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
extern "C" {
    fn glActiveTexture(unit: u32);
    fn glUniform1fv(loc: i32, count: i32, data: *const f32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glTexCoord2f(x: f32, y: f32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
}
/// Fixed texture names, like the other textures of the renderer, and their units.
const OLD: u32 = 930;
const LETTERS: u32 = 931;
const OLD_UNIT: u32 = 30;
const LETTERS_UNIT: u32 = 31;
/// The letters on the sheet, in this order, 6 x 8 pixels each.
const SHEET: &[u8; 40] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ?!-/";
/// Longest word the shader takes.
const MOST: usize = 12;
/// The jump whose old picture has been kept. 0 is none.
static KEPT: AtomicU32 = AtomicU32::new(0);

/// Keep what is in the current target as the old picture.
unsafe fn keep(w: i32, h: i32) {
    glBindTexture(3553, OLD);
    glCopyTexImage2D(3553, 0, 0x8051, 0, 0, w, h, 0);
    for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
        glTexParameteri(3553, key, value);
    }
}
/// Paint the sheet of letters. Needed once per run of the program.
unsafe fn sheet() {
    let mut dots = vec![0u8; 256 * 8];
    for (i, c) in SHEET.iter().enumerate() {
        for (x, column) in glyph(*c).iter().enumerate() {
            for y in 0..7 {
                if column & (1 << y) != 0 {
                    dots[y * 256 + i * 6 + x] = 255;
                }
            }
        }
    }
    glBindTexture(3553, LETTERS);
    for (key, value) in [(10240, 9728), (10241, 9728), (10242, 33071), (10243, 33071)] {
        glTexParameteri(3553, key, value);
    }
    glTexImage2D(3553, 0, 0x8040, 256, 8, 0, 6409, 5121, dots.as_ptr());
}

/// Hand over this frame's numbers. `post` is the program of lens.frag, in use, and
/// its target still holds the picture of the frame before.
pub(super) unsafe fn tell(post: u32, g: &Game, size: (i32, i32), flashes: bool) {
    let r = &g.rift;
    // Nothing stays torn behind a menu, where time stands still.
    let on = r.active() && !g.frozen();
    let find = |name: &[u8]| glGetUniformLocation(post, name.as_ptr());
    // The graphics card wants every kind of texture on its own unit, always.
    surface::sampler(post, "riftOld", OLD_UNIT as i32);
    surface::sampler(post, "riftLetters", LETTERS_UNIT as i32);
    let seed = chance(r.seed);
    let calm = !flashes as u8 as f32;
    let now = [if on { r.age } else { -1. }, seed, calm, r.visitor as f32];
    glUniform4fv(find(b"rift\0"), 1, &now);
    if !on {
        KEPT.store(0, Relaxed);
        return;
    }
    glUniform3f(find(b"riftFeet\0"), r.at.0, r.at.1, r.at.2);
    let word = rift::WORDS[r.word as usize % rift::WORDS.len()].as_bytes();
    let mut letters = [-1f32; MOST];
    for (to, c) in letters.iter_mut().zip(word) {
        *to = SHEET.iter().position(|s| s == c).map_or(-1., |i| i as f32);
    }
    glUniform1fv(find(b"riftWord\0"), MOST as i32, letters.as_ptr());
    glUniform2f(find(b"riftSize\0"), word.len() as f32, 0.);
    glActiveTexture(33984 + OLD_UNIT);
    if KEPT.swap(r.seed.max(1), Relaxed) != r.seed.max(1) {
        keep(size.0, size.1);
        glActiveTexture(33984 + LETTERS_UNIT);
        sheet();
    }
    glActiveTexture(33984 + OLD_UNIT);
    glBindTexture(3553, OLD);
    glActiveTexture(33984 + LETTERS_UNIT);
    glBindTexture(3553, LETTERS);
    glActiveTexture(33984);
}

/// How far the flat display is knocked aside right now, in its own units. Steps
/// 30 times a second and is still again before the player has to aim.
pub(super) fn jolt(g: &Game, flashes: bool) -> V {
    let r = &g.rift;
    let left = 1. - r.age / rift::LANDING;
    if !flashes || left <= 0. || g.frozen() {
        return O;
    }
    let k = r.seed.wrapping_add((r.age * 30.) as u32 * 17);
    V((chance(k) - 0.5) * 34. * left, (chance(k.wrapping_add(5)) - 0.5) * 8. * left, 0.)
}

/// The simple version for low quality: cut the finished picture into slices, push
/// them sideways and tint them. `width` is that of the flat overlay, 720 units high.
pub(super) unsafe fn slices(g: &Game, window: (i32, i32), width: f32, flashes: bool) {
    let r = &g.rift;
    if !r.active() || g.frozen() {
        return;
    }
    let t = r.age;
    // New places for the slices 40 times a second, or 10 times in the calm version.
    let turn = (t * if flashes { 40. } else { 10. }) as u32;
    let dice = |i: u32, k: u32| chance(r.seed.wrapping_add(turn * 131 + i * 17 + k * 7));
    keep(window.0, window.1);
    // 1 while the picture is torn, fading once the world comes back.
    let torn = (t / 0.04).min(1.) * (1. - (t - rift::LANDING) / 0.13).clamp(0., 1.);
    // Start from black and put the picture back in slices.
    glBegin(7);
    rect(0., 0., width, 720., 0x000000, 1.);
    glEnd();
    glEnable(3553);
    glBlendFunc(1, 1); // add to what is there
    glBegin(7);
    let (mut top, mut i) = (0., 0);
    while top < 720. {
        i += 1;
        let tall = (8. + 72. * dice(i, 0) * dice(i, 1)).min(720. - top);
        // The middle of the picture comes home first.
        let far = ((top + tall / 2. - 360.) / 360.).abs();
        let home = ((t - rift::LANDING - 0.06 * far) / 0.05).clamp(0., 1.);
        let away = torn * (1. - home);
        let slip = (dice(i, 2) - 0.5) * 0.3 * away * if flashes { 1. } else { 0.4 };
        // Some slices lose their colours and turn into cold or red data.
        let odd = away > 0.3 && dice(i, 3) > 0.62;
        let tint = if !odd { 0xffffff } else if dice(i, 4) > 0.75 { 0xff2870 } else { 0x30ffc8 };
        // One pass per colour channel, each a little further along.
        for (k, channel) in [0xff0000, 0x00ff00, 0x0000ff].into_iter().enumerate() {
            color(tint & channel, 1.);
            let u = slip + (k as f32 - 1.) * 0.012 * torn;
            let (v0, v1) = (1. - top / 720., 1. - (top + tall) / 720.);
            for (x, y, v) in [(0., top, v0), (1., top, v0), (1., top + tall, v1), (0., top + tall, v1)] {
                glTexCoord2f(x + u, v);
                vertex(V(x * width, y, 0.));
            }
        }
        top += tall;
    }
    glEnd();
    glDisable(3553);
    glBlendFunc(770, 771);
    glBegin(7);
    // Thin dark lines, as on an old screen.
    for y in (0..720).step_by(4) {
        rect(0., y as f32, width, 1.5, 0x000000, 0.5 * (1. - t / rift::LENGTH));
    }
    // The program has something to say.
    if (0.09..rift::LANDING).contains(&t) {
        let word = rift::WORDS[r.word as usize % rift::WORDS.len()];
        let z = (width * 0.8 / (word.len() as f32 * 6.)).min(34.);
        let long = word.len() as f32 * 6. * z;
        let at = V((width - long) / 2., 360. - 3.5 * z, 0.);
        // Dimmer behind, so that the letters stand out.
        rect(0., at.1 - 2. * z, width, 11. * z, 0x000000, 0.45);
        // Its slices do not quite meet, and red and blue have come apart. A cell of the
        // coarse letters is as high as one slice.
        let push = |y: f32| {
            let slice = ((y - at.1) / z).floor() as i32 as u32;
            (dice(slice, 9) - 0.5) * z * if flashes { 0.75 } else { 0.4 }
        };
        let (hot, cold, pale) = if flashes { (0.8, 0.6, 0.9) } else { (0.5, 0.35, 0.4) };
        for (aside, c, a) in [(-0.28, 0xff1450, hot), (0.28, 0x10a0b0, cold), (0., 0xffc8d8, pale)] {
            color(c, a);
            glyphs(at, word, z, z, |p, u, v| {
                let p = p + X * (push(p.1 + v.1 * 0.5) + aside * z);
                quad(p, u, v * 0.42);
                quad(p + v * 0.5, u, v * 0.32);
            });
        }
    }
    glEnd();
}

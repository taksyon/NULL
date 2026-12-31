//! Glitch, as the whole screen sees it: the picture falls apart into data and is put
//! together again at the other end. rift.rs keeps the time and picks who shows up,
//! nightmare.glsl and visitors.glsl draw it, aftershock.glsl what is left behind. This
//! file hands over what the drawing needs: a copy of the last picture before the jump,
//! a small sheet of coarse letters with everything there is to say, and numbers.
//!
//! All of that is a lot for a graphics card to carry around, so there are two versions
//! of lens.frag. The one with Glitch in it is used only while there is something to see.
//!
//! Low quality has no lens.frag. There the part of it that is Glitch runs over the
//! finished picture by itself (lowrift.rs). `slices` cuts that picture up instead, a much
//! simpler version of the same four beats, and is only left for a card without that program.
use super::*;
use rift::{who, Slip};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::OnceLock;
extern "C" {
    fn glActiveTexture(unit: u32);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glTexCoord2f(x: f32, y: f32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
}
/// Fixed texture names, like the other textures of the renderer, and their units.
const OLD: u32 = slots::NIGHTMARE.name;
const LETTERS: u32 = OLD + 1;
const OLD_UNIT: u32 = slots::NIGHTMARE.unit;
const LETTERS_UNIT: u32 = OLD_UNIT + 1;
/// The letters in the first row of the sheet, in this order, 6 x 8 pixels each.
const SHEET: &[u8; 40] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ?!-/";
/// Rows of the sheet and letters in each. After the alphabet come the message, its two
/// lines, the eight names of the ledger (the last one is the player's) and three wrong
/// words for signs, a short one, a longer one and a long one. nightmare.glsl counts on
/// this order.
const ROWS: usize = 16;
const COLUMNS: usize = 42;
const DEBTORS: [&str; 8] =
    ["OKAFOR T", "LINDQVIST", "MARSH E", "HALLORAN", "SATO K", "VARGA D", "WREN", "NULL"];
/// What a sign says when nobody is meant to be looking: for short signs, for longer ones
/// and for long ones.
const WRONG: [[&str; 5]; 3] = [
    ["OWED", "NULL", "WHO", "STAY", "PAY"],
    ["LEAVE", "NOBODY", "WAKE UP", "RUN NOW", "RETURN"],
    ["BEHIND YOU", "HE KNOWS YOU", "DO NOT LOOK", "NOBODY HERE", "YOU LEFT ME"],
];
/// The first row of those words.
const WRONG_ROW: usize = 12;
/// The jump whose old picture has been kept. 0 is none.
static KEPT: AtomicU32 = AtomicU32::new(0);
/// The version of lens.frag with Glitch in it, and the one for what stays behind.
static AWAKE: AtomicU32 = AtomicU32::new(0);
static AFTER: AtomicU32 = AtomicU32::new(0);
/// How many of these two have been used for a picture already, see `program`.
static WARM: AtomicU32 = AtomicU32::new(0);
/// All signs of the level.
static SIGNS: OnceLock<Vec<neon::Hung>> = OnceLock::new();

/// Build all versions of lens.frag. Returns the usual one, without Glitch.
pub(super) unsafe fn load() -> u32 {
    let [awake, after, asleep] = texts().map(|t| shader(&t));
    AWAKE.store(awake, Relaxed);
    AFTER.store(after, Relaxed);
    asleep
}
/// The three versions of lens.frag: with Glitch in it, with what stays behind, and without.
pub(super) fn texts() -> [String; 3] {
    ["", "#define NM_AFTER\n", "#define NM_ASLEEP\n"].map(|what| include_str!("lens.frag").replacen("#version 120\n", &format!("#version 120\n{what}"), 1))
}
/// Remember where the signs hang.
pub(super) fn signs(all: &[neon::Hung]) {
    _ = SIGNS.set(all.to_vec());
}
/// Which version of lens.frag this picture needs. Many drivers finish a program only
/// when it is used for the first time, and that takes a moment. So the first two pictures
/// of all are drawn with the versions for Glitch, which then look like the usual one, and
/// the first jump does not stumble.
pub(super) fn program(usual: u32, g: &Game, flashes: bool) -> u32 {
    let ours = wanted(g, flashes);
    if ours != 0 {
        return ours;
    }
    match WARM.fetch_add(1, Relaxed) {
        0 => AWAKE.load(Relaxed),
        1 => AFTER.load(Relaxed),
        _ => {
            WARM.store(2, Relaxed);
            usual
        }
    }
}
/// The version with Glitch in it that there is something to see for, or 0.
fn wanted(g: &Game, flashes: bool) -> u32 {
    let slip = g.rift.slip(!flashes).is_some_and(|(kind, ..)| kind != Slip::Display);
    match () {
        _ if g.frozen() => 0,
        _ if g.rift.active() => AWAKE.load(Relaxed),
        _ if slip => AFTER.load(Relaxed),
        _ => 0,
    }
}

/// No jump is on: the next one has to keep its own old picture, even with the same seed.
/// Low quality says so, because it only comes to `tell` during a jump.
pub(super) fn forget() {
    KEPT.store(0, Relaxed);
}
/// Keep what is in the current target as the old picture.
pub(super) unsafe fn keep(w: i32, h: i32) {
    glBindTexture(3553, OLD);
    glCopyTexImage2D(3553, 0, 0x8051, 0, 0, w, h, 0);
    for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
        glTexParameteri(3553, key, value);
    }
}
/// The rows of the sheet for this jump.
fn written(r: &Rift) -> [String; ROWS] {
    let mut rows: [String; ROWS] = Default::default();
    let all = r.says();
    let (a, b) = rift::lines(&all);
    rows[0] = SHEET.iter().map(|c| *c as char).collect();
    (rows[2], rows[3]) = (a.into(), b.into());
    rows[1] = all;
    for (row, name) in rows[4..].iter_mut().zip(DEBTORS) {
        *row = name.into();
    }
    for (row, words) in rows[WRONG_ROW..].iter_mut().zip(WRONG) {
        *row = words[(chance(r.seed.wrapping_add(83)) * words.len() as f32) as usize % words.len()].into();
    }
    rows
}
/// The row with the word that fills a sign best that is `long` times as wide as high.
fn fitting(rows: &[String; ROWS], long: f32) -> usize {
    // A letter with its gap is about 0.7 times as wide as high.
    let off = |row: &usize| (rows[*row].len() as f32 * 0.7 / long).ln().abs();
    (WRONG_ROW..WRONG_ROW + WRONG.len()).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap_or(WRONG_ROW)
}
/// Paint the sheet of letters, once per jump.
unsafe fn sheet(rows: &[String; ROWS]) {
    let mut dots = vec![0u8; 256 * 8 * ROWS];
    for (row, text) in rows.iter().enumerate() {
        for (i, c) in text.bytes().take(COLUMNS).enumerate() {
            for (x, column) in glyph(c).iter().enumerate() {
                for y in (0..7).filter(|y| column & (1 << y) != 0) {
                    dots[(row * 8 + y) * 256 + i * 6 + x] = 255;
                }
            }
        }
    }
    glBindTexture(3553, LETTERS);
    for (key, value) in [(10240, 9728), (10241, 9728), (10242, 33071), (10243, 33071)] {
        glTexParameteri(3553, key, value);
    }
    glTexImage2D(3553, 0, 0x8040, 256, 8 * ROWS as i32, 0, 6409, 5121, dots.as_ptr());
}

/// Hand over this frame's numbers. `post` is the program that `program` chose, in use,
/// and its target still holds the picture of the frame before.
pub(super) unsafe fn tell(post: u32, g: &Game, size: (i32, i32), camera: &hall::Camera, flashes: bool) {
    let r = &g.rift;
    let find = |name: &[u8]| glGetUniformLocation(post, name.as_ptr());
    let four = |name: &[u8], v: [f32; 4]| glUniform4fv(find(name), 1, &v);
    // The graphics card wants every kind of texture on its own unit, always.
    surface::sampler(post, "riftOld", OLD_UNIT as i32);
    surface::sampler(post, "riftLetters", LETTERS_UNIT as i32);
    // Nothing stays torn behind a menu, where time stands still.
    // In low quality there is no such version of the lens, but a program of its own.
    let on = wanted(g, flashes) != 0 || lowrift::on(g);
    let calm = !flashes as u8 as f32;
    four(b"rift\0", [if on { r.age } else { -1. }, chance(r.seed), calm, r.visitor as f32]);
    if r.age > rift::QUIET + 1. {
        KEPT.store(0, Relaxed);
    }
    if !on {
        return;
    }
    glUniform1f(find(b"riftWorld\0"), r.world as f32);
    glUniform3f(find(b"riftFeet\0"), r.at.0, r.at.1, r.at.2);
    four(b"riftMood\0", [r.tear as f32, r.join as f32, r.heed, r.walker()]);
    let rows = written(r);
    // The body in third person: its middle in the picture, and half its height there.
    let mut body = [0.; 4];
    if g.body_in_view() && r.active() {
        let to = g.b.p + g.warp.0 * g.lag() + Y * 0.9 - camera.eye;
        let z = to.dot(camera.forward).max(0.5);
        let at = |axis: V, slope: f32| to.dot(axis) / (z * slope * 2.) + 0.5;
        body = [at(camera.right, camera.wide), at(camera.up(), camera.tall), 0.95 / (z * camera.tall * 2.), 1.];
    }
    four(b"riftBody\0", body);
    let slip = r.slip(!flashes);
    let (mut kind, mut power, mut row) = (-1., 0., WRONG_ROW);
    if let Some((what, strength, number)) = slip {
        (kind, power) = (what as u8 as f32, strength);
        let target = match what {
            Slip::Person => somebody(g, camera).map(|p| ([p.0, p.1, p.2, 0.92], [0.; 4], 0)),
            Slip::Sign => SIGNS.get().and_then(|all| sign_in_view(g, all, camera)),
            // There has to be some sky, too.
            Slip::Sky if camera.forward.1 < -0.15 || here(g) < 0.5 => None,
            _ => Some(([0.; 4], [0.; 4], 0)),
        };
        // Nobody, no sign or no sky in the picture: then a block of wall has to do.
        let (spot, along, tint) = target.unwrap_or_else(|| {
            kind = 0.;
            ([0.; 4], [0.; 4], 0)
        });
        if kind == Slip::Sign as u8 as f32 {
            row = fitting(&rows, along[3] / spot[3].max(0.01));
        }
        four(b"riftSpot\0", spot);
        four(b"riftAlong\0", along);
        let part = |shift: u32| (tint >> shift & 255) as f32 / 255.;
        glUniform3f(find(b"riftTint\0"), part(16), part(8), part(0));
        four(b"riftSlip\0", [kind, power, chance(number), rows[row].len() as f32]);
    } else {
        four(b"riftSlip\0", [kind, power, 0., 0.]);
    }
    four(b"riftSize\0", [rows[1].len() as f32, rows[2].len() as f32, rows[3].len() as f32, row as f32]);
    glActiveTexture(33984 + OLD_UNIT);
    if KEPT.swap(r.seed.max(1), Relaxed) != r.seed.max(1) {
        keep(size.0, size.1);
        glActiveTexture(33984 + LETTERS_UNIT);
        sheet(&rows);
    }
    glActiveTexture(33984 + OLD_UNIT);
    glBindTexture(3553, OLD);
    glActiveTexture(33984 + LETTERS_UNIT);
    glBindTexture(3553, LETTERS);
    glActiveTexture(33984);
}

/// How open to the sky the place is where the player stands, 0 to 1.
fn here(g: &Game) -> f32 {
    g.zone_at(g.b.p + Y * 0.5).map_or(1., |z| z.open)
}
/// Is this place in the picture, away from the crosshair and not behind a wall?
fn in_sight(g: &Game, camera: &hall::Camera, p: V) -> bool {
    let to = p - camera.eye;
    let z = to.dot(camera.forward);
    let (x, y) = (to.dot(camera.right) / z, to.dot(camera.up()) / z);
    z > 1. && x.abs() < camera.wide * 0.95 && y.abs() < camera.tall * 0.95
        && x.hypot(y) > camera.tall * 0.3
        && wall(&g.w, camera.eye, to.unit()) > to.len() - 0.7
}
/// The feet of the nearest person this can happen to.
fn somebody(g: &Game, camera: &hall::Camera) -> Option<V> {
    g.guards
        .iter()
        .filter(|b| b.up())
        .map(|b| b.b.p)
        .filter(|p| (3. ..32.).contains(&(*p - camera.eye).len()) && in_sight(g, camera, *p + Y))
        .min_by(|a, b| (*a - camera.eye).len().total_cmp(&(*b - camera.eye).len()))
}
/// The sign that looks largest from here: middle and half height, direction and half
/// width, colour.
fn sign_in_view(g: &Game, all: &[neon::Hung], camera: &hall::Camera) -> Option<([f32; 4], [f32; 4], u32)> {
    let size = |s: &neon::Hung| {
        let shape = neon::find(&s.name)?;
        let to = s.mid - camera.eye;
        let facing = -to.unit().dot(V(-s.right.2, 0., s.right.0));
        let (w, h) = (shape.wide * s.row * 0.5, shape.tall * s.row * 0.5);
        // Upright signs have no room for a word.
        let fits = facing > 0.25 && g.live(s.circuit) && w > h * 1.5 && h / to.len() > 0.006 && to.len() < 90.;
        fits.then_some((w * h * facing / to.dot(to), w, h))
    };
    let mut found: Vec<_> = all.iter().filter_map(|s| Some((s, size(s)?))).collect();
    found.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    // Looking for walls in between is work, so the largest come first and few are asked.
    let (s, (_, w, h)) = found.into_iter().take(12).find(|(s, _)| in_sight(g, camera, s.mid))?;
    Some(([s.mid.0, s.mid.1, s.mid.2, h], [s.right.0, 0., s.right.2, w], s.colors.0))
}

/// A line of the display. After a jump it may come out in the wrong alphabet at first.
pub(super) unsafe fn caption(g: &Game, x: f32, y: f32, s: &str, z: f32, c: u32, flashes: bool, line: u32) {
    let slip = g.rift.slip(!flashes).filter(|(kind, _, n)| *kind == Slip::Display && n % 2 == line);
    let Some((_, left, number)) = slip.filter(|_| s.is_ascii() && !g.frozen()) else {
        return text(x, y, s, z, c);
    };
    // It is corrected from the left to the right.
    let good = ((1. - left) * 1.35 * s.len() as f32) as usize;
    let good = good.min(s.len());
    text(x, y, &s[..good], z, c);
    let mut at = x + measure(&s[..good], z);
    let turn = (g.rift.age * if flashes { 24. } else { 3. }) as u32;
    let thick = z * 0.95;
    for (i, letter) in s.bytes().enumerate().skip(good) {
        let wide = z * 4.6;
        if letter != b' ' {
            // Letters nobody can read: a stem or two, some bars, a dot. The last ones move.
            let steady = if i > good + 2 { 0 } else { turn };
            let luck = |k: u32| chance(number.wrapping_add(i as u32 * 61 + k + steady * 977));
            let high = z * 7.;
            rect(at + if luck(1) < 0.6 { 0. } else { wide * 0.6 }, y, thick, high, c, 1.);
            for bar in 0..3 {
                if luck(2 + bar) < 0.62 {
                    let from = if luck(8 + bar) < 0.3 { wide * 0.35 } else { 0. };
                    rect(at + from, y + bar as f32 * (high - thick) / 2., wide * 0.95 - from, thick, c, 1.);
                }
            }
            if luck(6) < 0.45 {
                rect(at + wide * 0.75, y + high * luck(7) * 0.6, thick, high * 0.4, c, 1.);
            }
        }
        at += wide + z * 1.5;
    }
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
/// them about and tint them. `width` is that of the flat overlay, 720 units high.
pub(super) unsafe fn slices(g: &Game, window: (i32, i32), width: f32, flashes: bool) {
    let r = &g.rift;
    if !r.active() || g.frozen() {
        return;
    }
    let t = r.age;
    // New places for the slices 40 times a second, or 10 times in the calm version.
    let turn = (t * if flashes { 40. } else { 10. }) as u32;
    let dice = |i: u32, k: u32| chance(r.seed.wrapping_add(turn * 131 + i * 17 + k * 7));
    let mild = if flashes { 1. } else { 0.4 };
    keep(window.0, window.1);
    // 1 while the picture is torn, fading once the world comes back.
    let torn = (t / 0.04).min(1.) * (1. - (t - rift::LANDING) / 0.13).clamp(0., 1.);
    // Some of the ways to fall apart have a simple version of their own.
    let hidden = t < rift::LANDING;
    let columns = r.tear == 1;
    let rolling = r.tear == 3 && hidden && flashes;
    let mirrored = r.tear == 4 && hidden;
    // Start from black and put the picture back in slices.
    glBegin(7);
    rect(0., 0., width, 720., 0x000000, 1.);
    glEnd();
    glEnable(3553);
    glBlendFunc(1, 1); // add to what is there
    glBegin(7);
    // Slices lie across the picture, or stand upright where it melts. `long` is the
    // direction in which they follow each other.
    let long = if columns { width } else { 720. };
    let (mut top, mut i) = (0., 0);
    while top < long {
        i += 1;
        let tall = if columns { 5. + 26. * dice(i, 0) } else { 8. + 72. * dice(i, 0) * dice(i, 1) };
        let tall = tall.min(long - top);
        // The middle of the picture comes home first.
        let far = ((top + tall / 2. - long / 2.) / (long / 2.)).abs();
        let home = ((t - rift::LANDING - 0.06 * far) / 0.05).clamp(0., 1.);
        let away = torn * (1. - home);
        // Melting columns keep their dice, or they would only flicker.
        let luck = |k: u32| if columns { chance(r.seed.wrapping_add(i * 17 + k * 7)) } else { dice(i, k) };
        let slip = (luck(2) - 0.5) * 0.3 * away * mild;
        // Some slices lose their colours and turn into cold or red data.
        let odd = away > 0.3 && luck(3) > 0.62;
        let tint = if !odd { 0xffffff } else if luck(4) > 0.75 - 0.4 * r.heed { 0xff2870 } else { 0x30ffc8 };
        // One pass per colour channel, each a little further along.
        for (k, channel) in [0xff0000, 0x00ff00, 0x0000ff].into_iter().enumerate() {
            color(tint & channel, 1.);
            let apart = (k as f32 - 1.) * 0.012 * torn;
            let patch = |x0: f32, y0: f32, x1: f32, y1: f32, [u0, v0, u1, v1]: [f32; 4]| {
                for (x, y, u, v) in [(x0, y0, u0, v0), (x1, y0, u1, v0), (x1, y1, u1, v1), (x0, y1, u0, v1)] {
                    glTexCoord2f(u, v);
                    vertex(V(x * width, y * 720., 0.));
                }
            };
            let (a, b) = (top / long, (top + tall) / long);
            if columns {
                // The column has run down: its upper end is pulled long.
                let run = away * mild * (0.08 + 0.7 * luck(2) * luck(5));
                let (u0, u1) = (a + apart, b + apart);
                patch(a, 0., b, run, [u0, 1., u1, 1. - run * 0.15]);
                patch(a, run, b, 1., [u0, 1. - run * 0.15, u1, run]);
                continue;
            }
            // A tube that lost its hold: the picture runs through, black in between.
            let roll = if rolling { (t / 0.11).powf(1.5) * 2.7 } else { 0. };
            let (v0, v1) = (1. - (a + roll).rem_euclid(1.08), 1. - (a + roll).rem_euclid(1.08) - (b - a));
            if v1 < 0. {
                continue;
            }
            if mirrored {
                let u = slip * 0.3 + apart;
                patch(0., a, 0.5, b, [u, v0, 0.5 + u, v1]);
                patch(0.5, a, 1., b, [0.5 + u, v0, u, v1]);
            } else {
                let lean = if rolling { (0.5 - v0) * 0.3 } else { 0. };
                patch(0., a, 1., b, [slip + apart + lean, v0, 1. + slip + apart + lean, v1]);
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
    if (0.09..rift::LANDING).contains(&t) {
        match r.visitor {
            who::PULSE => pulse(width, flashes),
            who::LEDGER => ledger(r, width, turn, flashes),
            who::EYE | who::EYES => eyes(r, width, flashes),
            who::CROWD | who::SELF | who::VOSS => people(r, width, turn, flashes),
            _ => shout(r, width, turn, flashes),
        }
    }
    glEnd();
}

/// The program has something to say, in one or two lines.
unsafe fn shout(r: &Rift, width: f32, turn: u32, flashes: bool) {
    let dice = |i: u32, k: u32| chance(r.seed.wrapping_add(turn * 131 + i * 17 + k * 7));
    let said = r.says();
    let (first, second) = rift::lines(&said);
    let count = first.len().max(second.len()) as f32 * 6.;
    let rows = if second.is_empty() { 1. } else { 2. };
    let z = (width * 0.8 / count).min(34. / rows + 5. * (rows - 1.));
    // Dimmer behind, so that the letters stand out.
    let high = (9. * rows - 2.) * z;
    rect(0., 360. - high / 2. - 2. * z, width, high + 4. * z, 0x000000, 0.45);
    for (k, word) in [first, second].into_iter().enumerate().filter(|(_, w)| !w.is_empty()) {
        let long = word.len() as f32 * 6. * z;
        let at = V((width - long) / 2., 360. - high / 2. + k as f32 * 9. * z, 0.);
        // Its slices do not quite meet, and red and blue have come apart. A cell of the
        // coarse letters is as high as one slice.
        let push = |y: f32| {
            let slice = ((y - at.1) / z).floor() as i32 as u32;
            (dice(slice, 9 + k as u32) - 0.5) * z * if flashes { 0.75 } else { 0.4 }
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
}
/// Half as wide as somebody in a long coat is `y` metres above the floor.
fn coat(y: f32) -> f32 {
    let head = (0.128f32.powi(2) - (y - 1.72).powi(2)).max(0.).sqrt() / 1.28;
    let neck = if (1.44..1.66).contains(&y) { 0.058 } else { 0. };
    // Shoulders that fall away, arms a little too long, a hem, legs.
    let body = match y {
        y if y > 1.545 => 0.,
        y if y > 1.40 => 0.06 + 0.21 * ((1.545 - y) / 0.145).sqrt(),
        y if y > 0.62 => 0.27 + 0.10 * (1.40 - y),
        y if y > 0.34 => 0.29,
        y if y > 0. => 0.16,
        _ => 0.,
    };
    head.max(neck).max(body)
}
/// People who stand in the red mist and wait, or one of them, much closer.
unsafe fn people(r: &Rift, width: f32, turn: u32, flashes: bool) {
    rect(0., 0., width, 720., 0x05000a, 0.62);
    let (mist, line, pale) = if flashes { (0.055, 0.75, 1.) } else { (0.035, 0.4, 0.5) };
    for i in 0..12 {
        let high = 60. + 46. * i as f32;
        rect(0., 390. - high / 2., width, high, 0xff1450, mist);
    }
    // Where the middle of the picture is, how many pixels a metre is, and the floor.
    let near = 1. + 0.5 * r.heed;
    let all: &[(f32, f32, f32)] = match r.visitor {
        who::CROWD => &[(-0.12, 95., 470.), (0.10, 105., 480.), (-0.27, 150., 530.), (0.26, 165., 545.), (0.43, 260., 660.), (-0.44, 285., 690.)],
        who::SELF => &[(0.06, 270., 690.)],
        _ => &[(0., 560., 1200.)],
    };
    for (n, &(across, metre, floor)) in all.iter().enumerate() {
        let (x, metre) = (width * (0.5 + across), metre * near);
        // As high as before above the horizon when it comes closer.
        let floor = 360. + (floor - 360.) * near;
        const STRIPS: usize = 96;
        let tall = 1.86 * metre / STRIPS as f32;
        for pass in 0..3 {
            for i in 0..STRIPS {
                let half = coat(1.86 * (i as f32 + 0.5) / STRIPS as f32) * metre;
                let y = floor - (i + 1) as f32 * tall;
                if half == 0. || !(-tall..720.).contains(&y) {
                    continue;
                }
                // A few slices of them have slipped.
                let luck = |k: u32| chance(r.seed.wrapping_add((i / 4) as u32 * 31 + n as u32 * 7 + turn * 131 * flashes as u32 + k));
                let x = x + if luck(1) > 0.9 { (luck(2) - 0.5) * 0.3 * metre } else { 0. };
                let (more, c, a) = [(0.05 * metre, 0xff1450, line * 0.35), (0.010 * metre + 1., 0xff4878, line), (0., 0x05000a, 1.)][pass];
                rect(x - half - more, y, (half + more) * 2., tall + 0.5, c, a);
            }
        }
        let size = (0.018 * metre).max(2.);
        for side in [-1., 1.] {
            rect(x + side * 0.043 * metre - size, floor - 1.735 * metre - size * 0.6, size * 2., size * 1.2, 0xffe0e8, pale);
        }
    }
}
/// One eye that fills the picture, or a wall full of them.
unsafe fn eyes(r: &Rift, width: f32, flashes: bool) {
    rect(0., 0., width, 720., 0x05000a, 0.78);
    let dim = if flashes { 0.9 } else { 0.45 };
    // `s` is half as wide as the eye, `open` 0 to 1.
    let one = |x: f32, y: f32, s: f32, open: f32, look: V, a: f32| {
        let lid = 0.40 * s * open;
        let strips = ((lid / 2.5) as i32).clamp(3, 70);
        let tall = 2. * lid / strips as f32;
        for i in 0..strips {
            let up = (i as f32 + 0.5) * tall - lid;
            let half = s * (1. - up.abs() / lid.max(0.01)).max(0.).powf(0.46);
            let top = y + up - tall / 2.;
            rect(x - half - 4., top, half * 2. + 8., tall, 0xff1450, a);
            // Lines of an old screen lie over the white.
            let shade = if i % 2 == 0 { 0.62 } else { 0.42 };
            rect(x - half, top, half * 2., tall, 0x05000a, 1.);
            rect(x - half, top, half * 2., tall, 0xffc8d8, a * shade);
            for (size, c, k) in [(0.30, 0xd01040, 1.), (0.24, 0x70081f, 1.), (0.12, 0x05000a, 1.)] {
                let across = ((size * s).powi(2) - (up - look.1).powi(2)).max(0.).sqrt();
                let (left, right) = ((x + look.0 - across).max(x - half), (x + look.0 + across).min(x + half));
                if across > 0. && right > left {
                    rect(left, top, right - left, tall, c, k);
                }
            }
        }
        let spark = 0.055 * s;
        if open > 0.5 {
            rect(x + look.0 + spark, y + look.1 - spark * 2.4, spark, spark, 0xffe0e8, a);
        }
    };
    if r.visitor == who::EYE {
        return one(width / 2., 360., width * (0.36 + 0.06 * r.heed), 1., O, dim);
    }
    let passed = (r.age - 0.09) / (rift::LANDING - 0.09);
    for row in 0..9 {
        for column in 0..11 {
            let luck = |k: u32| chance(r.seed.wrapping_add(row * 101 + column * 37 + k));
            let x = width * (column as f32 + 0.5 * (row % 2) as f32) / 10.5;
            let y = 80. * row as f32 + 40. + 14. * (luck(1) - 0.5);
            // Each opens at its own moment. All of them look at the player.
            let open = ((passed + 0.35 - luck(2)) * 5.).clamp(0.10, 1.);
            let s = width / 21. * (0.55 + 0.42 * luck(3));
            let to = V(width / 2. - x, 360. - y, 0.) * (0.26 / 360.) * s;
            one(x, y, s, open, V(to.0.clamp(-0.4 * s, 0.4 * s), to.1 * 0.5, 0.), dim * (0.5 + 0.5 * luck(4)));
        }
    }
}
/// A heart that misses a beat, right across the picture.
unsafe fn pulse(width: f32, flashes: bool) {
    rect(0., 0., width, 720., 0x05000a, 0.72);
    let (hot, pale) = if flashes { (0.8, 0.95) } else { (0.4, 0.5) };
    let beat = |x: f32| {
        [0.18, 0.40, 0.86].iter().map(|at| (-((x - at) * 95.).powi(2)).exp() - 0.3 * (-((x - at - 0.018) * 95.).powi(2)).exp()).sum::<f32>()
    };
    const STEPS: i32 = 220;
    for i in 0..STEPS {
        let (a, b) = (i as f32 / STEPS as f32, (i + 1) as f32 / STEPS as f32);
        let (p, q) = (420. - 270. * beat(a), 420. - 270. * beat(b));
        let (high, low) = (p.min(q) - 3., p.max(q) + 3.);
        rect(a * width - 5., high - 5., (b - a) * width + 10., low - high + 10., 0xff1450, hot * 0.3);
        rect(a * width, high, (b - a) * width + 1., low - high, 0xffc8d8, pale);
    }
    color(0xffc8d8, pale);
    glyphs(V(width * 0.62 - 30., 250., 0.), "?", 12., 12., |p, u, v| quad(p, u, v * 0.7));
}
/// What everybody owes. One name has been crossed out.
unsafe fn ledger(r: &Rift, width: f32, turn: u32, flashes: bool) {
    rect(0., 0., width, 720., 0x05000a, 0.78);
    let (dim, bright) = if flashes { (0.75, 0.95) } else { (0.4, 0.5) };
    let z = 7.;
    for (i, name) in DEBTORS.iter().enumerate() {
        let y = 112. + 61. * i as f32;
        let you = i == DEBTORS.len() - 1;
        // The last figures run too fast to be read.
        let figures: String = (0..9u32)
            .map(|k| {
                let step = if k > 3 { turn } else { 1 };
                if you && k < 2 { '9' } else { char::from(b'0' + (chance(r.seed.wrapping_add(i as u32 * 91 + k * 13 + step * 7)) * 9.99) as u8) }
            })
            .collect();
        color(if you { 0xffc8d8 } else { 0xff1450 }, if you { bright } else { dim });
        glyphs(V(width * 0.08, y, 0.), name, z, z, |p, u, v| quad(p, u, v * 0.75));
        glyphs(V(width * 0.55, y, 0.), &figures, z, z, |p, u, v| quad(p, u, v * 0.75));
        if i == 4 {
            rect(width * 0.07, y + 17., width * 0.80, 9., 0xffc8d8, bright);
            rect(width * 0.06, y + 33., width * 0.72, 7., 0xffc8d8, bright);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything the shader reads from the sheet has a letter and a place there.
    #[test]
    fn the_sheet_has_room_for_everything() {
        for seed in 0..60 {
            let r = Rift { seed, word: seed % rift::WORDS.len() as u32, streak: 12, jumps: 999, ..Rift::default() };
            let rows = written(&r);
            assert!(rows.iter().all(|s| s.len() <= COLUMNS && s.is_ascii()));
            assert!(!rows[2].is_empty());
            // Short signs get short words, long ones long words.
            let fits: Vec<_> = [2.5, 4.5, 9.].iter().map(|long| rows[fitting(&rows, *long)].len()).collect();
            assert!(fits[0] <= 4 && fits[1] > 4 && fits[1] < 8 && fits[2] >= 10, "{fits:?}");
            for c in rows.iter().flat_map(|s| s.bytes()).filter(|c| *c != b' ') {
                assert!(glyph(c).iter().any(|b| *b != 0), "no letter for {:?}", c as char);
            }
        }
    }
    /// A person or a sign that slips is in the picture and never under the crosshair.
    #[test]
    fn aftershocks_stay_away_from_the_crosshair() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(2);
        // Nothing in between.
        g.w.clear();
        g.b.p = V(0., 0., 14.);
        let camera = hall::Camera::new(g.eye(), 0., 0., 1.6, 0.75);
        g.guards[1].b.p = g.b.p - Z * 8.;
        assert!(somebody(&g, &camera).is_none(), "right under the crosshair");
        g.guards[1].b.p = g.b.p - Z * 8. + X * 4.;
        assert!(somebody(&g, &camera).is_some());
        g.guards[1].b.p = g.b.p + Z * 8. + X * 4.;
        assert!(somebody(&g, &camera).is_none(), "behind the player");
    }
}

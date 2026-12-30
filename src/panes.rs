//! Draws the glass of all windows: glazing.rs says what stands where, frames.rs what holds it.
//!
//! Glass is seen by what it mirrors. So this file hands to glass.frag what is in front of
//! every window (outlook.rs found that out at the start): the lamps, each of which is a small
//! sharp picture that slides along as one walks by, a blurred picture of the room or the
//! street, and neon signs. The window that matters most has a true picture instead
//! (mirrored.rs).
//!
//! Panes are drawn after everything solid, from far to near. What is behind them is copied
//! first, so that old glass and drops can bend it. Only what nobody can see through, such as
//! the white band and lettering, also gets a distance of its own: otherwise the rain outside
//! would fall in front of it, and steady.rs would smear it when the player moves.
use super::lamps::{self, Light, Slots, LAMPS};
use super::enamel::{self, Ink, WORDS};
use super::outlook::{Outlook, Outlooks, SIGNS};
use super::*;
use crate::glazing::{self, House, Make, Sheet, Window};
use std::cell::Cell;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glUniform1fv(loc: i32, count: i32, data: *const f32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
}
/// Fixed texture names and units of the picture of what is behind the glass, and of how far
/// away everything in it is.
const BEHIND: u32 = slots::BEHIND.name;
const BEHIND_UNIT: u32 = slots::BEHIND.unit;
const DEEP: u32 = slots::DEEP.name;
const DEEP_UNIT: u32 = slots::DEEP.unit;
/// The unit of the pictures of neon.rs.
pub(super) const SIGNS_UNIT: u32 = slots::SIGNS.unit;
/// Further away nobody can tell a pane from the haze.
const FAR: f32 = 85.;
/// Closer than this, glass bends what is behind it.
const NEAR: f32 = 16.;
/// Closer than this, prints and lettering have a distance of their own.
const SOLID: f32 = 11.;
/// What is written on a window: three rows for each word, as glass.frag wants them, and the
/// side from which each is read.
type Written = ([[[f32; 4]; WORDS]; 3], [f32; WORDS]);

/// Where the program keeps its numbers. They are set for dozens of windows in every picture,
/// so nobody should have to look them up by name.
macro_rules! places {
    ($($name:ident)*) => {
        #[allow(non_snake_case)]
        struct Places { $($name: i32),* }
        impl Places {
            unsafe fn find(program: u32) -> Self {
                Self { $($name: glGetUniformLocation(program, concat!(stringify!($name), "\0").as_ptr())),* }
            }
        }
    };
}
places! {
    eye weather facing style wet boxLow boxHigh beyond screen turn lay lampShown signAt signAlong signArea signOne signTwo
    gleamAt gleamOf small seat rear life part worn cut wordAt wordArea wordInk stamp
}

pub(super) struct Panes {
    legacy: bool,
    pub program: u32,
    slots: Slots,
    at: Places,
    /// The chunks of hall.rs that hold the frame of each window. Where they are out of sight,
    /// so is the glass.
    chunks: Vec<Vec<usize>>,
    pub outlooks: Outlooks,
    written: Vec<Written>,
    /// Where the mark of the maker is in the picture of neon.rs.
    stamp: [f32; 4],
    /// Size of the texture behind the glass.
    size: Cell<(i32, i32)>,
}

/// The shaders of glass.
pub(super) fn text() -> (String, String) {
    (include_str!("glass.vert").into(), lit(include_str!("glass.frag")).replace("// SHARED_GLASS", include_str!("glass.glsl")))
}

impl Panes {
    pub unsafe fn load(legacy: bool, signs: &[neon::Hung], hall: &hall::Hall) -> Self {
        let (vertex, fragment) = text();
        let program = compile(&vertex, &fragment);
        glUseProgram(program);
        surface::sampler(program, "wear", 1);
        surface::sampler(program, "signs", SIGNS_UNIT as i32);
        surface::sampler(program, "behind", BEHIND_UNIT as i32);
        surface::sampler(program, "deep", DEEP_UNIT as i32);
        surface::sampler(program, "mirrored", mirrored::UNIT as i32);
        surface::sampler(program, "outlooks", outlook::UNIT as i32);
        let at = Places::find(program);
        let slots = Slots::find(program);
        glUseProgram(0);
        let boxes = hall.boxes();
        let holds = |w: &Window| {
            let (s, h) = (w.sheet, w.sheet.u * w.sheet.w + w.sheet.v * w.sheet.h + w.sheet.n.abs() * 0.05);
            let meets = |(low, high): (V, V)| {
                let (d, r) = (((low + high) * 0.5 - s.p).abs(), (high - low) * 0.5 + h);
                d.0 < r.0 && d.1 < r.1 && d.2 < r.2
            };
            boxes.iter().enumerate().filter(|(_, b)| b.is_some_and(meets)).map(|(i, _)| i).collect()
        };
        let chunks = glazing::windows().iter().map(holds).collect();
        let outlooks = Outlooks::measure(signs, &boxes);
        let written = glazing::windows().iter().map(writing).collect();
        let stamp = neon::find("VOSS").map_or([0.; 4], |s| s.area);
        Self { legacy, program, slots, at, chunks, outlooks, written, stamp, size: Cell::default() }
    }

    /// Keep a copy of a part of the picture as it is now: from `low` to `high`, both from -1 to
    /// 1 across the screen. `wavy`: with the distances, for glass that bends the view.
    unsafe fn copy(&self, (w, h): (i32, i32), low: [f32; 2], high: [f32; 2], wavy: bool) {
        let pixel = |x: f32, all: i32| ((x.clamp(-1., 1.) * 0.5 + 0.5) * all as f32) as i32;
        let (x, y) = (pixel(low[0], w), pixel(low[1], h));
        let (wide, tall) = (pixel(high[0], w) - x, pixel(high[1], h) - y);
        let new = self.size.replace((w, h)) != (w, h);
        for (unit, name, format, kind, filter) in [(BEHIND_UNIT, BEHIND, 0x881a, 6408, 9729), (DEEP_UNIT, DEEP, 0x81a6, 6402, 9728)] {
            glActiveTexture(33984 + unit);
            glBindTexture(3553, name);
            if new {
                for (key, value) in [(10240, filter), (10241, filter), (10242, 33071), (10243, 33071)] {
                    glTexParameteri(3553, key, value);
                }
                glTexImage2D(3553, 0, format, w, h, 0, kind, 5126, std::ptr::null());
            }
            if wavy || name == BEHIND {
                glCopyTexSubImage2D(3553, 0, x, y, x, y, wide, tall);
            }
        }
        glActiveTexture(33984);
    }

    /// All panes in view that are still whole. `plain`: low quality.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, hall: &hall::Hall, size: (i32, i32), mirror: &mirrored::Mirrored, plain: bool, stream: &mut geometry::Stream) {
        let loose = glazing::loose(g);
        let all = glazing::windows().iter().enumerate().map(|(k, w)| (Some(k), w)).chain(loose.iter().map(|w| (None, w)));
        let hidden = |k: Option<usize>| k.is_some_and(|k| !self.chunks[k].is_empty() && self.chunks[k].iter().all(|i| hall.hides(hall::Eye::Player, *i)));
        let mut seen: Vec<(f32, Option<usize>, &Window)> = all
            .map(|(k, w)| (closer::looks(distance(&w.sheet, camera.eye)), k, w))
            .filter(|(d, k, w)| *d < FAR && camera.sees(w.sheet.p, w.sheet.w.hypot(w.sheet.h)) && w.whole(g) && !(*d > 1. && hidden(*k)))
            .collect();
        if seen.is_empty() {
            return;
        }
        seen.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Where glass bends what is behind it. Drops take their picture from further away.
        let (mut low, mut high) = ([1f32; 2], [-1f32; 2]);
        for (_, _, w) in seen.iter().filter(|(d, ..)| !plain && *d < NEAR) {
            let more = if w.rain.0.max(w.rain.1) > 0. { 0.34 } else { 0.03 };
            for (x, y) in mirrored::outline(camera, &w.sheet) {
                low = [low[0].min(x - more), low[1].min(y - more)];
                high = [high[0].max(x + more), high[1].max(y + more)];
            }
        }
        let bends = low[0] < high[0];
        if bends {
            let wavy = seen.iter().any(|(d, _, w)| *d < NEAR && (w.sheet.make != Make::Toughened || w.rain.0.max(w.rain.1) > 0.));
            self.copy(size, low, high, wavy);
        }
        glEnable(3042);
        glBlendFunc(1, 771); // colour is already multiplied by its opacity
        glDepthMask(0);
        glUseProgram(self.program);
        glUniform3f(self.at.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.at.weather, g.clock, 0., 0.);
        glUniform3f(self.at.cut, 0., 0., 0.);
        let part = mirror.part();
        glUniform3f(self.at.part, part[0], part[1], part[2]);
        for (d, k, w) in &seen {
            let share = if plain { 0. } else { mirror.share(&mirrored::Plane::of(w, camera.eye)) };
            glUniform4f(self.at.screen, 1. / size.0 as f32, 1. / size.1 as f32, (bends && *d < NEAR) as u8 as f32, share);
            self.surroundings(g, camera, *k, w, share);
            self.surface(camera, *k, w);
            self.sheets(g, camera, w, stream);
        }
        glDisable(3042);
        glDepthMask(1);
        // Once more, only for the distance of what is printed and written on them.
        let paint = hidden::channels();
        glColorMask(0, 0, 0, 0);
        glUniform3f(self.at.cut, 1., 0., 0.);
        let marked = |k: Option<usize>, w: &Window| enamel::look(w).print > 0. || k.is_some_and(|k| self.written[k].0[0][0][2] > 0.);
        for (_, k, w) in seen.iter().filter(|(d, k, w)| *d < SOLID && w.sheet.make != Make::Wired && marked(*k, w)) {
            self.surface(camera, *k, w);
            self.sheets(g, camera, w, stream);
        }
        hidden::write(paint);
        glUseProgram(0);
    }

    /// What breaks with a pane: the lettering on it, measured from its middle. And where that
    /// middle lies in its window, because the wire in it is one pattern for the whole window.
    pub fn marks(&self, pane: &Block) -> Option<([[[f32; 4]; WORDS]; 3], (f32, f32))> {
        let here = |w: &Window| w.panes.iter().any(|i| level().w[*i].p == pane.p);
        let k = glazing::windows().iter().position(here)?;
        let ([mut at, area, ink], _) = self.written[k];
        let place = Self::place(&glazing::windows()[k], &glazing::sheet(pane));
        for word in at.iter_mut().filter(|a| a[2] > 0.) {
            word[0] -= place.0;
            word[1] -= place.1;
        }
        Some(([at, area, ink], place))
    }
    /// The middle of a pane along its window and above the floor.
    fn place(w: &Window, pane: &glazing::Sheet) -> (f32, f32) {
        let (s, to) = (w.sheet, pane.p - w.sheet.p);
        (to.dot(s.u), if s.n == Y { to.dot(s.v) } else { pane.p.1 - w.floor })
    }

    unsafe fn four(&self, place: i32, v: [f32; 4]) {
        glUniform4f(place, v[0], v[1], v[2], v[3]);
    }
    /// The side on which the eye is: 1 in front, -1 behind.
    fn side(camera: &hall::Camera, w: &Window) -> f32 {
        if (camera.eye - w.sheet.p).dot(w.sheet.n) < 0. { -1. } else { 1. }
    }

    /// What is in front of the window and behind it: lamps, walls and signs. `share`: how much
    /// of the true mirror picture it gets. That one is too small for lamps to be crisp in it,
    /// so they are drawn on top of it, also those far away.
    unsafe fn surroundings(&self, g: &Game, camera: &hall::Camera, k: Option<usize>, w: &Window, share: f32) {
        let s = w.sheet;
        let side = Self::side(camera, w);
        let n = s.n * side;
        let known = |side: f32| k.map(|k| self.outlooks.of(k, side));
        let light = |side: f32| {
            let spot = known(side).and_then(|o| o.light.as_ref());
            spot.map_or_else(|| lamps::at(g, s.p + s.n * (side * 0.6)), |l| l.now(g))
        };
        let far = light(-side);
        // From afar the strongest lamps will do.
        let away = closer::looks(distance(&s, camera.eye));
        let mut all = both(&light(side), &far, &s, n, if away < 9. { if share < 1. { LAMPS } else { 7 } } else if away < 22. { 6 } else { 3 });
        let mut shown = [0f32; LAMPS];
        for (x, i) in shown.iter_mut().zip(&all.lamps) {
            *x = (level().lamps[*i].form != Form::Glow) as u8 as f32;
        }
        if share > 0. {
            // Lamps far down the corridor give this window no light, but one sees them in it.
            let far: Vec<usize> = mirrored::Plane::of(w, camera.eye).lamps(&s, camera.eye).into_iter().take(7).filter(|i| !all.lamps.contains(i)).collect();
            all.lamps.truncate(LAMPS - far.len());
            all.seen.truncate(LAMPS - far.len());
            for i in far {
                shown[all.lamps.len()] = 2.;
                all.lamps.push(i);
                all.seen.push(1.);
            }
        }
        self.slots.set(g, &all);
        glUniform1fv(self.at.lampShown, LAMPS as i32, shown.as_ptr());
        self.four(self.at.beyond, [far.glow.0, far.glow.1, far.glow.2, far.shelter]);
        let (wet, dry) = if side > 0. { (w.rain.1, w.rain.0) } else { (w.rain.0, w.rain.1) };
        let look = enamel::look(w);
        self.four(self.at.wet, [wet, dry, look.mist, look.coat]);
        let three = |place: i32, v: V| glUniform3f(place, v.0, v.1, v.2);
        three(self.at.facing, n);
        let here = known(side);
        let around = V(4., 1.5, 4.);
        three(self.at.boxLow, here.map_or(s.p - around, |o| o.low));
        three(self.at.boxHigh, here.map_or(s.p + around, |o| o.high));
        self.four(self.at.small, k.map_or([0.; 4], |k| self.outlooks.picture(k, side)));
        let from = here.map_or(s.p, |o| o.from);
        self.four(self.at.seat, [from.0, from.1, from.2, here.and_then(|o| o.light.as_ref()).map_or(1., |l| l.alive(g))]);
        self.four(self.at.rear, k.map_or([0.; 4], |k| self.outlooks.picture(k, -side)));
        self.four(self.at.life, [known(-side).and_then(|o| o.light.as_ref()).map_or(1., |l| l.alive(g)), 0., 0., 0.]);
        self.neon(g, here, known(-side));
    }

    /// What the window itself is like.
    unsafe fn surface(&self, camera: &hall::Camera, k: Option<usize>, w: &Window) {
        let s = w.sheet;
        let side = Self::side(camera, w);
        let kind = match s.make {
            Make::Toughened => 0.,
            Make::Plain => 1.,
            Make::Wired => 2.,
        };
        let look = enamel::look(w);
        let joints = matches!(w.house, House::Crown | House::Board) as u8 as f32;
        self.four(self.at.style, [kind, look.print, look.dust, joints]);
        self.four(self.at.lay, [frames::cover(w.house), s.w, s.h, (w.house == House::Station) as u8 as f32]);
        let up = camera.up();
        let lead = |axis: V| [axis.dot(camera.right) * 0.5 / camera.wide, axis.dot(up) * 0.5 / camera.tall];
        let (a, b) = (lead(s.u), lead(s.v));
        self.four(self.at.turn, [a[0], a[1], b[0], b[1]]);
        // The mark of the maker is read from inside.
        let stamp = if enamel::stamped(w) && self.stamp[2] > 0. { enamel::reads(w, if w.rain.0 > 0. { 1. } else { -1. }) } else { 0. };
        self.four(self.at.worn, [look.fingers, look.scratches, stamp, 0.]);
        self.four(self.at.stamp, self.stamp);
        let ([at, area, mut ink], read) = k.map_or(Default::default(), |k| self.written[k]);
        // From behind, a sticker is only paper.
        for (ink, read) in ink.iter_mut().zip(read) {
            if ink[3] > 1.5 && read != side {
                ink[3] = 4.;
            }
        }
        for (place, row) in [(self.at.wordAt, at), (self.at.wordArea, area), (self.at.wordInk, ink)] {
            glUniform4fv(place, WORDS as i32, row.as_ptr());
        }
    }

    unsafe fn sheets(&self, g: &Game, camera: &hall::Camera, w: &Window, stream: &mut geometry::Stream) {
        let s = w.sheet;
        let b = &mut stream.batch;
        // One stands on the upper face of a floor of glass and looks up at its lower one.
        let lift = s.n * (Self::side(camera, w) * w.skin());
        b.color(0xffffff, 1.);
        for (i, pane) in w.panes.iter().filter_map(|i| Some((*i, glazing::sheet(&g.pane(*i)?)))) {
            let place = Self::place(w, &pane);
            // The normal carries the place of the pane in its window, and its number.
            let number = ((i as f32 * 0.6180).fract() * 467.).floor() / 64. + if enamel::cracked(w, i) { 16. } else { 0. };
            b.normal(place.0, place.1, number);
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                b.tag([x * pane.w, y * pane.h, pane.w, pane.h]);
                b.vertex(pane.p + lift + pane.u * (x * pane.w) + pane.v * (y * pane.h));
            }
        }
        stream.flush(self.legacy);
    }

    /// Hand over the signs that can be seen mirrored in a window, and those that shine through
    /// the drops on it.
    unsafe fn neon(&self, g: &Game, side: Option<&Outlook>, behind: Option<&Outlook>) {
        let mut rows = [[[0f32; 4]; SIGNS]; 5];
        for (n, k) in side.iter().flat_map(|o| &o.signs).enumerate() {
            let i = &self.outlooks.signs[*k];
            // The shader stops at the first one without any power.
            let power = if g.live(i.circuit) { i.power.max(1e-4) } else { 1e-4 };
            rows[0][n] = [i.mid.0, i.mid.1, i.mid.2, i.half.0];
            rows[1][n] = [i.right.0, i.right.1, i.right.2, i.half.1];
            rows[2][n] = i.area;
            rows[3][n] = [i.colors.0 .0, i.colors.0 .1, i.colors.0 .2, power];
            rows[4][n] = [i.colors.1 .0, i.colors.1 .1, i.colors.1 .2, 0.];
        }
        let a = &self.at;
        for (place, row) in [a.signAt, a.signAlong, a.signArea, a.signOne, a.signTwo].into_iter().zip(&rows) {
            glUniform4fv(place, SIGNS as i32, row.as_ptr());
        }
        let mut gleam = [[[0f32; 4]; SIGNS]; 2];
        for (n, k) in behind.iter().flat_map(|o| &o.signs).enumerate() {
            let i = &self.outlooks.signs[*k];
            let power = if g.live(i.circuit) { i.power } else { 0. };
            let c = (i.colors.0 + i.colors.1) * (0.5 * power);
            gleam[0][n] = [i.mid.0, i.mid.1, i.mid.2, i.half.0 * i.half.1 * 4.];
            gleam[1][n] = [c.0, c.1, c.2, 0.];
        }
        glUniform4fv(self.at.gleamAt, SIGNS as i32, gleam[0].as_ptr());
        glUniform4fv(self.at.gleamOf, SIGNS as i32, gleam[1].as_ptr());
    }
}

/// The words on a window in the form that glass.frag wants.
fn writing(w: &Window) -> Written {
    let (mut rows, mut read) = ([[[0f32; 4]; WORDS]; 3], [0f32; WORDS]);
    let size = |name: &str| neon::find(name).map(|s| (s.wide, s.tall));
    for (n, word) in enamel::words(w, size).iter().enumerate() {
        let Some(shape) = neon::find(word.name) else { continue };
        let half = |v: f32| (v * 0.5 + shape.margin) * word.row;
        rows[0][n] = [word.mid.0, word.mid.1, half(shape.wide), half(shape.tall)];
        let [left, top, right, bottom] = shape.area;
        rows[1][n] = if enamel::reads(w, word.side) > 0. { [left, top, right, bottom] } else { [right, top, left, bottom] };
        let c = lamps::linear(word.color);
        let ink = match word.ink {
            Ink::Enamel => 0.,
            Ink::Gold => 1.,
            Ink::White => 2.,
            Ink::Dark => 3.,
        };
        rows[2][n] = [c.0, c.1, c.2, ink];
        read[n] = word.side;
    }
    (rows, read)
}

/// How far the nearest place on a sheet is.
fn distance(s: &Sheet, eye: V) -> f32 {
    let to = eye - s.p;
    let (x, y) = (to.dot(s.u), to.dot(s.v));
    let (x, y) = (x - x.clamp(-s.w, s.w), y - y.clamp(-s.h, s.h));
    (x * x + y * y + to.dot(s.n).powi(2)).sqrt()
}

/// One list of the `most` important lamps for both sides of a window. Those on the side of
/// the eye count for more, because one sees them mirrored.
fn both(near: &Light, far: &Light, s: &Sheet, n: V, most: usize) -> Light {
    let mut all: Vec<(f32, usize, f32)> = Vec::new();
    for light in [near, far] {
        for (k, &i) in light.lamps.iter().enumerate() {
            let seen = light.seen.get(k).copied().unwrap_or(1.);
            if seen <= 0. {
                continue;
            }
            if let Some(known) = all.iter_mut().find(|a| a.1 == i) {
                known.2 = known.2.max(seen);
                continue;
            }
            let l = &level().lamps[i];
            let front = (l.p - s.p).dot(n) > 0.;
            let d = distance(s, l.p);
            all.push((l.power * if front { 2. } else { 1. } / (1. + 0.32 * d * d), i, seen));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.truncate(most);
    Light {
        lamps: all.iter().map(|a| a.1).collect(),
        seen: all.iter().map(|a| a.2).collect(),
        glow: near.glow,
        shelter: near.shelter,
        // Without a size nobody looks for people whose shadow could fall on it.
        ..Light::default()
    }
}

//! What is fixed to walls below eye level: switches beside doors, sockets, cable trunking, the
//! rail that keeps trolleys off the paint, and whatever somebody taped up.
//!
//! There is no list of places here either. wiring.rs walks along every wall and hands it over
//! when the pipes near the ceiling are done. Each height is looked at once more: only where the
//! wall is free at that height does it get something, and what has found its place counts as
//! taken for everything after it. A greasy spot beside a door (traces.rs) thus has its switch.
use super::*;
use fittings::{skin::*, storey, Builder};
use scraps::{facet, paper, sheet, soft, Look, PAGES};
use std::f32::consts::TAU;
use wiring::Face;

/// What the walls of one kind of place get.
struct Style {
    /// Colour of sockets and switches.
    plate: u32,
    /// Metres from one socket to the next.
    apart: f32,
    /// How many of a hundred free stretches have paper on them, and which kinds of
    /// `printed` in surfaces.glsl it is.
    notes: f32,
    kinds: &'static [usize],
    /// The same for boards of cork, for trunking along the foot, and for a loose lead.
    board: f32,
    trunk: f32,
    lead: f32,
    /// The rail at the height of a trolley.
    rail: bool,
}
const HOME: Style = Style { plate: 0x6d675a, apart: 6., notes: 0.35, kinds: &[0, 3, 3, 7, 1], board: 0., trunk: 0., lead: 0.5, rail: false };
const CELLAR: Style = Style { plate: 0x4c5054, apart: 7.5, notes: 0.2, kinds: &[1, 0, 1], board: 0., trunk: 0., lead: 0., rail: false };
const LOBBY: Style = Style { plate: 0x2a2d31, apart: 7., notes: 0.06, kinds: &[1], board: 0., trunk: 0., lead: 0., rail: false };
const OFFICE: Style = Style { plate: 0x77756c, apart: 3.8, notes: 0.35, kinds: &[0, 1, 0, 7, 3], board: 0.25, trunk: 0.45, lead: 0.35, rail: false };
const LAB: Style = Style { plate: 0x7d7f7c, apart: 3.6, notes: 0.4, kinds: &[1, 0, 1, 1], board: 0.15, trunk: 0., lead: 0.15, rail: true };
const ARCHIVE: Style = Style { plate: 0x3c4247, apart: 5., notes: 0.2, kinds: &[1, 1, 0], board: 0.10, trunk: 0.5, lead: 0., rail: false };

/// Gardens and the Director's flat get nothing: whoever pays for wood hides the switches.
fn style(p: V) -> Option<&'static Style> {
    // The houses around the start: a works in the west, shops and flats in the east.
    let start = p.2 > -21. && p.1 > 0.;
    if crate::homes::inside(p) || start && (p.0 > 6. || p.1 > 4.) {
        return Some(&HOME);
    }
    if start {
        return Some(&CELLAR);
    }
    match storey(p.1) {
        -1 => Some(&CELLAR),
        0 => Some(&LOBBY),
        1 => Some(&OFFICE),
        2 => Some(&LAB),
        3 => Some(&ARCHIVE),
        _ => None,
    }
}

/// One fitting while it is being drawn: flat pieces around a point of the wall.
struct Kit<'a> {
    f: &'a Face<'a>,
    /// The point: metres along the wall and above the floor.
    at: (f32, f32),
    batch: &'a mut Batch,
}
impl Kit<'_> {
    /// `x` to the right for somebody who looks at the wall, `y` up, `out` towards him.
    fn spot(&self, x: f32, y: f32, out: f32) -> V {
        self.f.point(self.at.0, self.at.1 + y, out) + self.f.right() * x
    }
    /// A plate from `back` to `out` in front of the wall, its edges slanted.
    fn plate(&mut self, (x, y): (f32, f32), (wide, tall): (f32, f32), (back, out): (f32, f32), slant: f32, look: Look) {
        let ring = |w: f32, h: f32, d: f32| [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(s, t)| self.spot(x + s * w * 0.5, y + t * h * 0.5, d));
        let (a, c) = (ring(wide, tall, back), ring(wide - slant * 2., tall - slant * 2., out));
        let b = &mut *self.batch;
        b.color(look.0, look.1);
        facet(b, c, self.f.n);
        let (w, h) = (wide - slant * 2., tall - slant * 2.);
        b.rims([[0., w, 0., h], [w, 0., 0., h], [w, 0., h, 0.], [0., w, h, 0.]]);
        let mid = (a[0] + a[2]) * 0.5;
        for i in 0..4 {
            let j = (i + 1) % 4;
            facet(b, [a[i], a[j], c[j], c[i]], (a[i] + a[j]) * 0.5 - mid);
        }
    }
    /// Something round and flat: a hole, a pin, a lock.
    fn disc(&mut self, (x, y): (f32, f32), r: f32, out: f32, look: Look) {
        let c: [V; 8] = std::array::from_fn(|i| {
            let (s, c) = (TAU * (i as f32 + 0.5) / 8.).sin_cos();
            self.spot(x + r * c, y + r * s, out)
        });
        self.batch.color(look.0, look.1);
        for k in [[0, 1, 2, 3], [0, 3, 4, 7], [4, 5, 6, 7]] {
            facet(self.batch, k.map(|i| c[i]), self.f.n);
        }
    }
    /// Paper with its middle at `x`, `y`. It hangs a little crooked. Tape or a pin holds it.
    fn page(&mut self, (x, y): (f32, f32), size: (f32, f32), look: Look, out: f32, pinned: bool, r: &impl Fn(i32) -> f32) {
        let a = (r(0) + r(1) - 1.) * 0.05;
        let (right, up) = (self.f.right() * a.cos() + Y * a.sin(), Y * a.cos() - self.f.right() * a.sin());
        let mid = self.spot(x, y, out);
        // Paper curls at a lower corner, if nothing holds it there.
        let loose = r(2) < 0.45;
        let from = -TAU * if r(3) < 0.5 { 0.13 } else { 0.37 };
        self.batch.color(look.0, look.1);
        sheet(self.batch, mid, (right, up), size, (if loose { 0.012 + 0.03 * r(4) } else { 0. }, from));
        let front = cross(right, up) * 0.0012;
        if pinned {
            let tint = [0x8a1f1c, 0x274a7a, 0x8c8a82, 0x8a6d1c][(r(5) * 4.) as usize % 4];
            self.disc((x - a * size.1 * 0.45, y + size.1 * 0.45), 0.0045, out + 0.006, soft(tint, 0.4));
            return;
        }
        for (i, (s, t)) in [(-0.5, 0.5), (0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)].into_iter().enumerate() {
            if i > 1 && loose || r(6 + i as i32) < 0.12 {
                continue;
            }
            let p = mid + right * (s * size.0) + up * (t * size.1) + front;
            let turn = if (s > 0.) == (t > 0.) { -0.8 } else { 0.8 } + 0.3 * r(10 + i as i32);
            let (along, across) = ((right * turn.cos() + up * turn.sin()) * 0.026, (up * turn.cos() - right * turn.sin()) * 0.0095);
            self.batch.color(0x87805f, 3.4);
            facet(self.batch, [p - along - across, p + along - across, p + along + across, p - along + across], front);
        }
    }
}

/// Draw something at a point of the wall. All of it shares one place on the lightmap.
fn fix(b: &mut Builder, f: &Face, at: (f32, f32), (wide, tall): (f32, f32), skin: f32, draw: impl FnOnce(&mut Kit)) {
    let size = f.u.abs() * wide + Y * tall + f.n.abs() * 0.1;
    b.round(f.point(at.0, at.1, 0.05), size, skin, |batch| draw(&mut Kit { f, at, batch }));
}

/// Is one end of a stretch the frame of a door?
fn by_door(l: &Level, f: &Face, t: f32) -> bool {
    l.doors.iter().any(|d| {
        let q = d.shut.p - f.point(t, 1.1, 0.);
        q.dot(f.u).abs() < d.shut.h.dot(f.u.abs()) + 0.3 && q.dot(f.n).abs() < 0.5 && q.1.abs() < 1.6
    })
}

/// Everything for one side of one wall, from one end to the other.
pub(super) fn dress(b: &mut Builder, f: &mut Face, l: &Level, span: (f32, f32)) {
    let indoors = |p: V| l.zones.iter().find(|z| z.holds(p)).is_some_and(|z| z.open < 0.5) && style(p).is_some();
    let seed = (f.at * 131. + f.y * 17. + f.n.0 * 23. + f.n.2 * 37.) as i32;
    let at = |f: &Face, t: f32| -> &'static Style { style(f.point(t, 1.1, 0.3)).unwrap_or(&CELLAR) };

    // The rail comes first, because everything else has to keep clear of it.
    for (from, to) in f.free(span, (0.93, 0.16), 1.1, &indoors) {
        let r = |i: i32| rand(seed + (from * 53.) as i32 + i * 7);
        if at(f, from + 0.3).rail && r(0) < 0.9 {
            rail(b, f, (from + 0.02, to - 0.02));
            f.take(((from + to) * 0.5, 0.93), (to - from, 0.14));
        }
    }
    // Switches, one hand's width beside the frame.
    for (from, to) in f.free(span, (1.12, 0.1), 0.45, &indoors) {
        for (end, t) in [(from, from + 0.27), (to, to - 0.27)] {
            let r = |i: i32| rand(seed + (t * 71.) as i32 + i * 7);
            if by_door(l, f, end) && r(0) < 0.8 && f.bare(t, 1.12, (0.18, 0.10)) {
                switch(b, f, (t, 1.12), at(f, t).plate, 1 + (r(1) * 1.4) as i32);
                f.take((t, 1.12), (0.2, 0.12));
            }
        }
    }
    // Along the foot: trunking with the sockets in it, or sockets in the wall and a lead that
    // somebody led along the skirting because they were in the wrong place.
    for (from, to) in f.free(span, (0.24, 0.20), 0.9, &indoors) {
        let r = |i: i32| rand(seed + (from * 97.) as i32 + i * 7);
        let s = at(f, (from + to) * 0.5);
        let trunk = to - from > 2. && r(0) < s.trunk;
        if trunk {
            channel(b, f, (from + 0.05, to - 0.05), s.plate);
        } else if to - from > 1.6 && r(1) < s.lead {
            lead(b, f, (from, to), &r);
        }
        let mut t = from + 0.35 + s.apart * 0.5 * r(2);
        let mut i = 20;
        while t < to - 0.25 {
            i += 9;
            socket(b, f, (t, if trunk { 0.176 } else { 0.30 }), if trunk { 0.040 } else { 0. }, s.plate, &|k| r(i + k));
            t += s.apart * (0.55 + 0.9 * r(i + 8));
        }
        f.take(((from + to) * 0.5, 0.24), (to - from, 0.2));
    }
    // At eye level: paper on tape, a board of cork, a thermostat.
    for (from, to) in f.free(span, (1.56, 0.42), 0.8, &indoors) {
        let r = |i: i32| rand(seed + (from * 61.) as i32 + i * 7);
        let s = at(f, (from + to) * 0.5);
        let long = to - from;
        // Notices hang beside the door, where everybody has to pass.
        let near = |space: f32| match (by_door(l, f, from), by_door(l, f, to)) {
            (true, _) => from + 0.28 + space * 0.5 + 0.5 * r(1),
            (_, true) => to - 0.28 - space * 0.5 - 0.5 * r(1),
            _ => from + space * 0.5 + (long - space).max(0.) * (0.15 + 0.7 * r(1)),
        };
        let mut taken = 0.;
        let t = near(0.98);
        if long > 1.5 && r(2) < s.board && f.bare(t, 1.58, (1., 0.68)) {
            board(b, f, (t, 1.58), &r);
            f.take((t, 1.58), (1., 0.7));
            taken = 1.;
        } else if r(3) < s.notes {
            let count = 1 + (r(4) * r(5) * 4.) as i32;
            let mut t = near(0.26 * count as f32) - 0.13 * (count - 1) as f32;
            for i in 0..count {
                let r = |k: i32| r(40 + i * 23 + k);
                let kind = s.kinds[(r(20) * s.kinds.len() as f32) as usize % s.kinds.len()];
                let size = if kind == 3 || kind == 7 { (0.148, 0.210) } else { (0.210, 0.297) };
                let h = 1.55 + 0.07 * r(21);
                if f.bare(t, h, (size.0 + 0.03, size.1 + 0.04)) {
                    let look = paper(PAGES[(r(22) * 5.) as usize % 5], kind, r(23));
                    fix(b, f, (t, h), size, PLASTER, |k| k.page((0., 0.), size, look, 0.003, false, &r));
                    f.take((t, h), size);
                }
                t += size.0 + 0.03 + 0.09 * r(24);
            }
            taken = 1.;
        }
        let t = from + 0.3 + (long - 0.6) * r(6);
        if taken == 0. && r(7) < 0.14 && f.bare(t, 1.46, (0.16, 0.2)) {
            thermostat(b, f, (t, 1.46), s.plate);
            f.take((t, 1.46), (0.16, 0.2));
        }
    }
    // And a door for the plumber now and then, low or high.
    for h in [0.58, 2.12] {
        for (from, to) in f.free(span, (h, 0.5), 1.4, &indoors) {
            let r = |i: i32| rand(seed + (from * 83. + h * 9.) as i32 + i * 7);
            let t = from + 0.4 + (to - from - 0.8) * r(1);
            if r(0) < 0.11 && storey(f.y + 1.) != 0 {
                panel(b, f, (t, h), 0.32 + 0.1 * (r(2) * 2.99).floor());
                f.take((t, h), (0.6, 0.6));
            }
        }
    }
}

fn switch(b: &mut Builder, f: &Face, at: (f32, f32), tint: u32, gangs: i32) {
    let wide = 0.071 * gangs as f32 + 0.015;
    fix(b, f, at, (wide, 0.086), PLASTER, |k| {
        k.plate((0., 0.), (wide, 0.086), (0., 0.009), 0.003, soft(tint, 0.5));
        for i in 0..gangs {
            let x = (i as f32 - (gangs - 1) as f32 * 0.5) * 0.071;
            k.plate((x, 0.), (0.0575, 0.0575), (0.009, 0.0094), 0., soft(0x17181a, 0.9));
            // One half is pressed in, so the two catch the light differently.
            for (s, out) in [(-1., 0.0120), (1., 0.0142)] {
                k.plate((x + s * 0.0138, 0.), (0.0268, 0.0560), (0.0094, out), 0.0012, soft(tint, 0.42));
            }
        }
    });
}

/// Sockets in a row, `out` in front of the wall. Not all of them are whole.
fn socket(b: &mut Builder, f: &Face, at: (f32, f32), out: f32, tint: u32, r: &impl Fn(i32) -> f32) {
    let gangs = 1 + (r(0) * 2.6) as i32;
    let wide = 0.071 * gangs as f32 + 0.015;
    let tall = if out > 0. { 0.072 } else { 0.086 };
    if !f.bare(at.0, at.1.max(0.24), (wide + 0.04, 0.1)) {
        return;
    }
    let dark = 0x101113;
    fix(b, f, at, (wide, tall), PLASTER, |k| {
        if out == 0. && r(1) < 0.08 {
            // The cover is gone, and nobody has touched the wires since.
            k.plate((0., 0.), (0.066, 0.066), (0., 0.0010), 0., soft(dark, 1.));
            for (i, c) in [0x5a2f1c, 0x24405c, 0x6b6a2c].into_iter().enumerate() {
                let x = -0.012 + 0.012 * i as f32;
                let (p, q) = (k.spot(x, 0.006, 0.), k.spot(x * 1.8, -0.030 + 0.012 * r(2 + i as i32), 0.030));
                tube(k.batch, p, q, 0.0022, 0.0018, c, 5);
            }
            return;
        }
        k.plate((0., 0.), (wide, tall), (out, out + 0.008), 0.003, soft(tint, 0.5));
        for i in 0..gangs {
            let x = (i as f32 - (gangs - 1) as f32 * 0.5) * 0.071;
            let deep = (((tint >> 16 & 255) * 5 / 9) << 16) | (((tint >> 8 & 255) * 5 / 9) << 8) | ((tint & 255) * 5 / 9);
            k.disc((x, 0.), 0.0205, out + 0.0084, soft(deep, 0.7));
            for s in [-1., 1.] {
                k.disc((x + s * 0.0095, 0.), 0.0030, out + 0.0088, soft(dark, 1.));
                k.plate((x, s * 0.0185), (0.006, 0.004), (out + 0.0084, out + 0.0092), 0., soft(0x6b6d6c, 0.4));
            }
        }
        if r(5) < 0.2 {
            // Something is still plugged in. Its lead hangs down and ends under the furniture.
            let x = (gangs - 1) as f32 * 0.0355;
            tube(k.batch, k.spot(x, 0., out + 0.004), k.spot(x, 0., out + 0.040), 0.0185, 0.0150, 0x17181a, 9);
            let foot = 0.006 - k.at.1;
            let way = if r(6) < 0.5 { -1. } else { 1. };
            let path = [(x, 0., out + 0.038), (x, -0.03, out + 0.052), (x + way * 0.01, foot * 0.55, out + 0.05), (x + way * 0.05, foot, out + 0.06), (x + way * 0.16, foot, 0.05), (x + way * 0.30, foot, 0.035)];
            for pair in path.windows(2) {
                let [p, q] = [pair[0], pair[1]].map(|(x, y, o)| k.spot(x, y, o));
                tube(k.batch, p, q, 0.0034, 0.0034, 0x17181a, 5);
            }
        }
    });
}

/// Plastic trunking right above the skirting, in lengths of two metres with a clip over every
/// joint.
fn channel(b: &mut Builder, f: &Face, (from, to): (f32, f32), tint: u32) {
    let parts = ((to - from) / 2.).ceil();
    let long = (to - from) / parts;
    for i in 0..parts as i32 {
        let t = from + (i as f32 + 0.5) * long;
        fix(b, f, (t, 0.176), (long, 0.076), PLASTER, |k| {
            k.plate((0., 0.), (long, 0.076), (0., 0.040), 0.003, soft(tint, 0.6));
            // The lid does not close the whole front.
            for s in [-1., 1.] {
                k.plate((0., s * 0.026), (long, 0.0016), (0.040, 0.0402), 0., soft(0x1c1d1e, 1.));
            }
            k.plate((-long * 0.5 + 0.012, 0.), (0.024, 0.080), (0., 0.0425), 0.0015, soft(tint, 0.5));
        });
    }
}

/// A lead on top of the skirting, held by clips that somebody ran out of.
fn lead(b: &mut Builder, f: &Face, (from, to): (f32, f32), r: &impl Fn(i32) -> f32) {
    let tint = [0x17181a, 0x6f6c62, 0x1f2a3a][(r(10) * 3.) as usize % 3];
    let (from, to) = (from + 0.02, to - 0.02);
    let steps = ((to - from) / 0.7).ceil();
    let at = |i: f32| {
        let sag = if i > 0. && i < steps { 0.010 * r(11 + i as i32) } else { 0. };
        f.point(from + (to - from) * i / steps, 0.150 + sag, 0.0075)
    };
    for i in 0..steps as i32 {
        let (p, q) = (at(i as f32), at(i as f32 + 1.));
        b.round((p + q) * 0.5 + f.n * 0.03, (q - p).abs() + V(0.02, 0.02, 0.02), PLASTER, |batch| {
            let first = batch.count();
            tube(batch, p, q, 0.0036, 0.0036, tint, 5);
            batch.gloss(first, 3.5);
        });
    }
}

/// The rail that keeps beds and trolleys off the wall, as in every hospital.
fn rail(b: &mut Builder, f: &Face, (from, to): (f32, f32)) {
    let parts = ((to - from) / 2.4).ceil();
    let long = (to - from) / parts;
    for i in 0..parts as i32 {
        let t = from + (i as f32 + 0.5) * long;
        fix(b, f, (t, 0.93), (long, 0.13), PLASTER, |k| {
            k.plate((0., 0.), (long - 0.003, 0.128), (0., 0.022), 0.006, soft(0x3c4742, 0.75));
            k.plate((0., 0.), (long - 0.003, 0.092), (0.022, 0.034), 0.010, soft(0x46524c, 0.62));
        });
    }
    // Caps at both ends.
    for t in [from + 0.012, to - 0.012] {
        fix(b, f, (t, 0.93), (0.024, 0.134), PLASTER, |k| k.plate((0., 0.), (0.026, 0.134), (0., 0.038), 0.005, soft(0x2f3834, 0.6)));
    }
}

/// Cork in a frame, and everything that was once important.
fn board(b: &mut Builder, f: &Face, at: (f32, f32), r: &impl Fn(i32) -> f32) {
    let (wide, tall) = (0.92, 0.62);
    fix(b, f, at, (wide, tall), PLASTER, |k| {
        k.plate((0., 0.), (wide - 0.03, tall - 0.03), (0., 0.009), 0., soft(0x57412a, 1.));
        for i in 0..3 + (r(30) * 5.) as i32 {
            let q = |j: i32| r(60 + i * 17 + j);
            let kind = [0, 1, 7, 3, 4, 7, 0][(q(0) * 7.) as usize % 7];
            let size = match kind {
                7 => (0.076, 0.076),
                3 => (0.105, 0.148),
                4 => (0.057, 0.12 + 0.06 * q(1)),
                _ => (0.148, 0.210),
            };
            let (x, y) = ((q(2) - 0.5) * (wide - size.0 - 0.08), (q(3) - 0.5) * (tall - size.1 - 0.08));
            let tint = if kind == 7 { [0x8d7f3a, 0x8a5a4a, 0x5f7d6a][(q(4) * 3.) as usize % 3] } else { PAGES[(q(4) * 5.) as usize % 5] };
            k.page((x, y), size, paper(tint, kind, q(5)), 0.0095 + 0.0011 * i as f32, true, &|j| q(j + 6));
        }
    });
    fix(b, f, at, (wide, tall), PLATE, |k| {
        for s in [-0.5, 0.5] {
            k.plate((0., s * (tall - 0.02)), (wide, 0.022), (0., 0.020), 0.003, (0x5c6063, 0.7));
            k.plate((s * (wide - 0.02), 0.), (0.022, tall - 0.040), (0., 0.0195), 0.003, (0x5c6063, 0.7));
        }
    });
}

fn thermostat(b: &mut Builder, f: &Face, at: (f32, f32), tint: u32) {
    fix(b, f, at, (0.085, 0.115), PLASTER, |k| {
        k.plate((0., 0.), (0.085, 0.115), (0., 0.019), 0.004, soft(tint, 0.5));
        k.plate((0., 0.020), (0.058, 0.034), (0.019, 0.0194), 0., soft(0x0c0f11, 0.12));
        for x in [-0.018, 0.018] {
            k.plate((x, -0.030), (0.016, 0.011), (0.019, 0.0212), 0.0012, soft(tint, 0.6));
        }
    });
}

/// A lid of painted steel with a gap all around and two locks.
fn panel(b: &mut Builder, f: &Face, at: (f32, f32), side: f32) {
    fix(b, f, at, (side, side), PLATE, |k| {
        k.plate((0., 0.), (side + 0.012, side + 0.012), (0., 0.0010), 0., (0x0d0f10, 1.));
        k.plate((0., 0.), (side, side), (0., 0.0060), 0.0025, (0x585d61, 0.95));
        for s in [-1., 1.] {
            let x = s * (side * 0.5 - 0.035);
            k.disc((x, 0.), 0.0105, 0.0066, (0x8a8e90, 0.6));
            k.plate((x, 0.), (0.013, 0.0024), (0.0066, 0.0068), 0., (0x0d0f10, 1.));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_have_switches_and_paper_but_the_penthouse_hides_them() {
        assert!(style(V(0., FLOOR[1] + 1.1, -50.)).is_some());
        assert!(style(V(0., FLOOR[5] + 1.1, -50.)).is_none());
        let l = level();
        let mut b = Builder::new(&l.w);
        wiring::run(&mut b, l);
        // Counted by a mark no other thing on a wall has: printed paper.
        let sheets = |k: i32| {
            let cells = b.cells.iter().filter(|(key, _)| key.1 == k);
            cells.map(|(_, c)| c.batch.corners().filter(|(_, _, tint)| tint[3] > 5.5).count()).sum::<usize>() / 4
        };
        let counts: Vec<usize> = (-1..6).map(sheets).collect();
        assert!(counts[2] > 40 && counts[3] > 40, "{counts:?}");
        assert_eq!(counts[5] + counts[6], 0, "{counts:?}");
    }
}

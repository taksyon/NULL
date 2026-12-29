//! What the climbable things of pipes.rs look like.
//!
//! All of them share one sign, so that a player learns to spot them: steps of bare
//! steel, polished by hands and boots, on something that is otherwise dark and rusty.
//! At the foot there is a band of old yellow paint and, where there is a wall, a thin
//! strip of amber light. Brackets only appear where there is something to screw them to.
//!
//! Every three metres are one piece with its own light.
use super::*;
use crate::lines::LINES;
use crate::holds::{sag, LINK, PEG, RUNG};
use crate::pipes::{Make, Route, OFF, ROUTES};
use fittings::{skin::*, Builder, Paint};
use mesh::tube;
use std::f32::consts::TAU;

/// Bare steel where hands and boots have been, and everything they never touch.
const WORN: u32 = 0xe2dccb;
const IRON: u32 = 0x3b3f42;
const RUST: u32 = 0x57392a;
const FLAKING: u32 = 0x6b4a36;
const YELLOW: u32 = 0xa87a1e;
/// Length of one piece, and the distance between two brackets.
const PIECE: f32 = 3.;
const BRACKET: f32 = 1.5;
/// Half the width of a ladder. How far apart rungs, pegs and links are says holds.rs,
/// because the hands have to find them.
const HALF: f32 = 0.215;

/// A repeatable random number for a place on a route.
fn chance(id: usize, y: f32, k: i32) -> f32 {
    rand(id as i32 * 131 + (y * 20.) as i32 * 7 + k)
}

/// One route while it is being drawn.
struct Work<'a> {
    id: usize,
    r: &'a Route,
    side: V,
    l: &'a Level,
}
impl Work<'_> {
    /// `u` along the wall, at height `y`, `d` in front of the wall.
    fn at(&self, u: f32, y: f32, d: f32) -> V {
        V(self.r.foot.0, y, self.r.foot.2) + self.side * u + self.r.out * d
    }
    /// Is there something behind this height to screw a bracket to?
    fn wall(&self, y: f32) -> bool {
        let p = self.at(0., y, -0.04);
        self.l.w.iter().any(|b| b.holds(p) && !matches!(b.kind, Kind::Glass | Kind::Rail))
    }
}

pub(super) fn build(b: &mut Builder, l: &Level) {
    ropes(b, l);
    for (id, r) in ROUTES.iter().enumerate() {
        let w = Work { id, r, side: V(-r.out.2, 0., r.out.0), l };
        let from = r.foot.1 + 0.04;
        // Ladders stand above the edge to hold on to. The others end below it.
        let to = match r.make {
            Make::Ladder => r.top - 0.02,
            Make::Chain => r.top + 0.02,
            _ => r.top - 0.12,
        };
        let n = ((to - from) / PIECE).ceil().max(1.) as i32;
        let long = (to - from) / n as f32;
        for i in 0..n {
            let (y0, y1) = (from + long * i as f32, from + long * (i + 1) as f32);
            let mid = w.at(0., (y0 + y1) * 0.5, OFF);
            let size = V(0.5, long + 0.1, 0.5);
            b.round(mid, size, PLATE, |batch| {
                match r.make {
                    Make::Pipe => pipe(batch, &w, y0, y1),
                    Make::Bundle => bundle(batch, &w, y0, y1),
                    Make::Ladder => ladder(batch, &w, y0, y1),
                    Make::Chain => chain(batch, &w, y0, y1),
                }
                if i == 0 {
                    paint(batch, &w);
                }
                if i == n - 1 {
                    finish(batch, &w, y1);
                }
            });
        }
        lamp(b, &w);
    }
}

/// The ropes of lines.rs, each between two posts, and sagging not at all: they are
/// tight enough to carry a crate.
fn ropes(b: &mut Builder, l: &Level) {
    for (a, z) in LINES {
        let way = (z - a).unit();
        let n = ((z - a).len() / PIECE).ceil() as i32;
        for i in 0..n {
            let at = |j: i32| a + (z - a) * (j as f32 / n as f32);
            b.rod(at(i), at(i + 1), 0.016, PLATE, 0x8d8a82);
        }
        let back = way.flat().unit();
        for (end, s) in [(a, -1.), (z, 1.)] {
            // The post stands just behind the end, on whatever is below.
            let p = end + back * (0.25 * s);
            let tops = l.w.iter().filter(|k| k.kind != Kind::Glass && (p.0 - k.p.0).abs() < k.h.0 && (p.2 - k.p.2).abs() < k.h.2);
            let floor = tops.map(|k| k.top()).filter(|y| *y < p.1).fold(p.1 - 6., f32::max);
            b.rod(V(p.0, floor, p.2), p + Y * 0.12, 0.055, PLATE, RUST);
            b.rod(p, end, 0.024, PLATE, IRON);
            b.rod(V(p.0, floor, p.2) + back * (0.7 * s), p - Y * 0.5, 0.022, PLATE, IRON);
            b.rod(p - Y * 0.42, p - Y * 0.14, 0.058, PLATE, YELLOW);
            b.brick(V(p.0, floor + 0.01, p.2), V(0.34, 0.03, 0.34), Paint(PLATE, IRON, 0.9));
        }
    }
}

/// Every multiple of `step` above the foot of the route that is between two heights.
fn marks(w: &Work, y0: f32, y1: f32, first: f32, step: f32) -> impl Iterator<Item = (i32, f32)> {
    let from = w.r.foot.1 + first;
    (0..200).map(move |i| (i, from + step * i as f32)).filter(move |(_, y)| *y >= y0 && *y < y1)
}

/// A flat bar from the wall with a clamp around whatever it holds.
fn bracket(batch: &mut Batch, w: &Work, y: f32, r: f32) {
    if !w.wall(y) {
        return;
    }
    tube(batch, w.at(0., y, 0.), w.at(0., y, OFF - r * 0.6), 0.020, 0.020, IRON, 4);
    // Plate on the wall with two bolts.
    tube(batch, w.at(0., y, 0.), w.at(0., y, 0.014), 0.085, 0.085, IRON, 4);
    for s in [-1., 1.] {
        tube(batch, w.at(0., y + s * 0.045, 0.012), w.at(0., y + s * 0.045, 0.028), 0.010, 0.008, FLAKING, 6);
    }
    clamp(batch, w, y, r);
}
fn clamp(batch: &mut Batch, w: &Work, y: f32, r: f32) {
    tube(batch, w.at(0., y - 0.022, OFF), w.at(0., y + 0.022, OFF), r + 0.012, r + 0.012, IRON, 14);
    for s in [-1., 1.] {
        tube(batch, w.at(s * r, y, OFF), w.at(s * (r + 0.045), y, OFF), 0.016, 0.016, IRON, 4);
    }
}
/// Steps on alternating sides: pegs with an upturned end.
fn pegs(batch: &mut Batch, w: &Work, y0: f32, y1: f32, r: f32) {
    for (i, y) in marks(w, y0, y1, PEG.0, PEG.1) {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let droop = (chance(w.id, y, 1) - 0.6) * 0.018;
        let (a, b) = (w.at(s * r * 0.8, y, OFF), w.at(s * (r + 0.135), y + droop, OFF));
        tube(batch, w.at(0., y - 0.016, OFF), w.at(0., y + 0.016, OFF), r + 0.006, r + 0.006, IRON, 12);
        tube(batch, a, b, 0.0125, 0.0125, WORN, 8);
        tube(batch, b - Y * 0.012, b + Y * 0.034, 0.0125, 0.011, IRON, 8);
    }
}

fn pipe(batch: &mut Batch, w: &Work, y0: f32, y1: f32) {
    const R: f32 = 0.058;
    let tint = [RUST, 0x4a4f50, 0x5f4632][w.id % 3];
    tube(batch, w.at(0., y0, OFF), w.at(0., y1, OFF), R, R, tint, 18);
    // Couplings, bolted flanges on every second one, and a patch somebody painted over.
    for (i, y) in marks(w, y0, y1, 1.15, 3.) {
        tube(batch, w.at(0., y - 0.07, OFF), w.at(0., y + 0.07, OFF), R + 0.014, R + 0.014, FLAKING, 18);
        if i % 2 == 0 {
            for s in [-0.018, 0.018] {
                tube(batch, w.at(0., y + s - 0.012, OFF), w.at(0., y + s + 0.012, OFF), R + 0.042, R + 0.042, IRON, 18);
            }
            for k in 0..6 {
                let (s, c) = (k as f32 * TAU / 6.).sin_cos();
                let at = |h: f32| w.at(s * (R + 0.028), y + h, OFF + c * (R + 0.028));
                tube(batch, at(-0.045), at(0.045), 0.008, 0.008, FLAKING, 6);
            }
        }
    }
    for (_, y) in marks(w, y0, y1, 0.75, BRACKET) {
        bracket(batch, w, y, R);
    }
    pegs(batch, w, y0, y1, R);
}

fn bundle(batch: &mut Batch, w: &Work, y0: f32, y1: f32) {
    // Five cables wind around each other. Which one is where depends on the height
    // alone, so the pieces meet.
    let tints = [0x17191c, 0x23282d, 0x3a2420, 0x1c2430, 0x2c2a24];
    let place = |k: usize, y: f32| {
        let turn = k as f32 * TAU / 5. + y * 0.55 + (y * 1.3 + k as f32 * 2.).sin() * 0.25;
        let far = 0.033 + 0.006 * (y * 2.1 + k as f32).sin();
        w.at(turn.sin() * far, y, OFF + turn.cos() * far)
    };
    let n = ((y1 - y0) / 0.3).ceil() as i32;
    for (k, tint) in tints.into_iter().enumerate() {
        let r = [0.026, 0.021, 0.024, 0.017, 0.022][k];
        for i in 0..n {
            let y = |j: i32| y0 + (y1 - y0) * j as f32 / n as f32;
            tube(batch, place(k, y(i)), place(k, y(i + 1) + 0.004), r, r, tint, 7);
        }
    }
    for (i, y) in marks(w, y0, y1, 0.3, 0.5) {
        let tint = if i % 3 == 0 { 0x8a8a80 } else { 0x14161a };
        tube(batch, w.at(0., y - 0.012, OFF), w.at(0., y + 0.012, OFF), 0.066, 0.066, tint, 12);
    }
    for (_, y) in marks(w, y0, y1, 0.75, BRACKET) {
        bracket(batch, w, y, 0.066);
    }
    pegs(batch, w, y0, y1, 0.062);
}

fn ladder(batch: &mut Batch, w: &Work, y0: f32, y1: f32) {
    for s in [-1., 1.] {
        tube(batch, w.at(s * HALF, y0, OFF), w.at(s * HALF, y1 + 0.004, OFF), 0.024, 0.024, RUST, 10);
    }
    for (_, y) in marks(w, y0, y1, RUNG.0, RUNG.1) {
        // Worn in the middle, rusty where it meets the rails. One in a while is bent.
        let sag = sag(w.id, y);
        let mid = w.at(0., y - sag, OFF);
        for s in [-1., 1.] {
            let (a, c) = (w.at(s * HALF, y, OFF), w.at(s * HALF * 0.72, y - sag * 0.4, OFF));
            tube(batch, a, c, 0.0165, 0.0155, FLAKING, 8);
            tube(batch, c, mid, 0.0150, 0.0145, WORN, 8);
        }
    }
    for (_, y) in marks(w, y0, y1, 0.6, BRACKET) {
        if w.wall(y) {
            for s in [-1., 1.] {
                tube(batch, w.at(s * HALF, y, 0.), w.at(s * HALF, y, OFF), 0.016, 0.016, IRON, 4);
                tube(batch, w.at(s * HALF, y, 0.), w.at(s * HALF, y, 0.012), 0.062, 0.062, IRON, 4);
            }
        }
    }
}

fn chain(batch: &mut Batch, w: &Work, y0: f32, y1: f32) {
    for (i, y) in marks(w, y0, y1, 0.02, LINK) {
        let across = if i % 2 == 0 { w.side } else { w.r.out };
        // Every third link has been stood on more than the others.
        let tint = if i % 4 == 0 { WORN } else if i % 4 == 2 { 0x6d5a48 } else { RUST };
        let (low, high) = (w.at(0., y - 0.012, OFF), w.at(0., (y + LINK + 0.012).min(w.r.top + 0.05), OFF));
        let wide = 0.036;
        for s in [-1., 1.] {
            tube(batch, low + across * (s * wide) + Y * 0.03, high + across * (s * wide) - Y * 0.03, 0.0125, 0.0125, tint, 6);
            for end in [low, high] {
                let inner = if end.1 == low.1 { 0.03 } else { -0.03 };
                tube(batch, end, end + across * (s * wide) + Y * inner, 0.0125, 0.0125, tint, 6);
            }
        }
    }
}

/// A band of yellow paint at eye level, half of it worn off.
fn paint(batch: &mut Batch, w: &Work) {
    let y = w.r.foot.1 + 1.36;
    match w.r.make {
        Make::Ladder => {
            for s in [-1., 1.] {
                for (a, z) in [(-0.55, -0.2), (-0.14, 0.12)] {
                    tube(batch, w.at(s * HALF, y + a, OFF), w.at(s * HALF, y + z, OFF), 0.0255, 0.0255, YELLOW, 10);
                }
            }
        }
        Make::Chain => {}
        _ => {
            let r = if w.r.make == Make::Pipe { 0.0595 } else { 0.0685 };
            for (a, z) in [(-0.10, 0.02), (0.05, 0.09)] {
                tube(batch, w.at(0., y + a, OFF), w.at(0., y + z, OFF), r, r, YELLOW, 18);
            }
        }
    }
}

/// The upper end.
fn finish(batch: &mut Batch, w: &Work, y: f32) {
    match w.r.make {
        // The rails rise over the edge and bend down onto the surface behind it.
        Make::Ladder => {
            let tall = if w.r.foot.1 < 0. { 0.55 } else { 0.92 };
            for s in [-1., 1.] {
                let bend = [(0., OFF), (tall - 0.16, OFF), (tall - 0.04, OFF - 0.06), (tall, OFF - 0.18), (tall - 0.05, -0.12), (0.03, -0.14)];
                for pair in bend.windows(2) {
                    let at = |(h, d): (f32, f32)| w.at(s * HALF, y + h, d);
                    tube(batch, at(pair[0]), at(pair[1]), 0.024, 0.024, if pair[0].0 > 0.3 { WORN } else { RUST }, 10);
                }
            }
        }
        // Hooked over the edge.
        Make::Chain => {
            let y = w.r.top + 0.035;
            tube(batch, w.at(0., y - 0.03, OFF), w.at(0., y + 0.02, OFF - 0.08), 0.022, 0.022, IRON, 8);
            tube(batch, w.at(0., y + 0.02, OFF - 0.08), w.at(0., y - 0.01, -0.22), 0.022, 0.022, IRON, 8);
            tube(batch, w.at(-0.09, y - 0.005, -0.2), w.at(0.09, y - 0.005, -0.2), 0.03, 0.03, FLAKING, 8);
        }
        // An elbow back into the wall.
        _ => {
            let (r, tint) = if w.r.make == Make::Pipe { (0.058, FLAKING) } else { (0.060, 0x1c1f23) };
            let bend = [(-0.02, OFF), (0.05, OFF - 0.02), (0.085, OFF - 0.075), (0.09, -0.03)];
            for pair in bend.windows(2) {
                let at = |(h, d): (f32, f32)| w.at(0., y + h, d);
                tube(batch, at(pair[0]), at(pair[1]), r, r, tint, 16);
            }
        }
    }
}

/// A thin strip of amber light on the wall beside the foot.
fn lamp(b: &mut Builder, w: &Work) {
    let y = w.r.foot.1 + 2.15;
    if !w.wall(y) {
        return;
    }
    let turn = |p: V| V((w.side.0 * p.0 + w.r.out.0 * p.2).abs(), p.1, (w.side.2 * p.0 + w.r.out.2 * p.2).abs());
    b.brick(w.at(0.36, y, 0.17), turn(V(0.07, 0.62, 0.10)), Paint(PLATE, 0x1c2025, 0.9));
    b.brick(w.at(0.36, y, 0.223), turn(V(0.03, 0.54, 0.012)), Paint(GLOW, 0xe08a28, 1.6));
    b.rod(w.at(0.36, y + 0.30, 0.15), w.at(0.36, y + 0.75, 0.15), 0.008, PLATE, 0x17191c);
}
